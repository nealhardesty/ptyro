> **Archived, kept for its evidence** (2026-12-23): paths, line numbers and statuses are as they were when it was written.

# HOME2 — Home Mission Control: Implementation-Level Plan

> **Binding Design:** `docs/archive/AGY_BRAINSTORM.md` (locked in `2026-12-10`)
> **Specification:** `SPEC.md` §26.11–§26.17
> **Roadmap:** `ROADMAP.md`, section `HOME2` (`HOME2.1`–`HOME2.8`)
> **Research:** `RESEARCH.md` `I1` (`willesq/orchestrator` 2026-12-10), `R-UX-50`…`R-UX-53`

---

## 0. Global Invariants & Constraints (Binding for Every Task)

1. **Zero new `.unwrap()` / `.expect()` in non-test Rust code:** `make ratchet` (`scripts/unwrap-ratchet.py`) enforces this strictly. Always use `?`, `let Some(...) = ... else`, `.unwrap_or*`, or `MutexExt::locked()`.
2. **CLI + TUI + Web parity (`SPEC §1.3`):** Every new CLI command/flag gets its TUI action/key and its Web control registered in `ACTIONS` (`web/src/app.ts`) plus updated rows in `docs/parity.md`. `make parity` must pass with `STRICT=1 WEB_STRICT=1`.
3. **Settings schema completeness (`CFG1`):** Every new field in `Config` (`crates/ptyro-core/src/config.rs`) MUST have a matching `Setting` entry in `crates/ptyro-core/src/settings.rs` (tested automatically by `settings::tests` walking the config struct).
4. **Database boundary (`AGENTS.md`):**
   - `ptyro.db` stores metadata ONLY — never session text, tool output, or summaries.
   - Live checklists, enriched subagents, `ActivityXRay`, collision radar, spin state, and in-flight briefs live in daemon memory (or read on demand from live transcripts).
   - Any persisted `MissionBrief` snapshot goes into `kb.db` **exclusively** through `ptyro-core::kb::ingest` (redacted, provenance-stamped, never for `private` sessions).
5. **Profile isolation & privacy:**
   - Every clean-room brief, standup, fleet Q&A, and second opinion runs strictly inside its target **profile** (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, profile env). Cross-profile reads/synthesis are refused.
   - `SessionInfo.private == true` sessions are excluded from all LLM calls and `kb.db` writes; they still get in-memory deterministic X-Ray.
6. **Zero network in automated tests:** All clean-room summarizer / standup / fleet-ask / second-opinion tests use a deterministic test command knob (`PTYRO_TEST_BRIEF_CMD` or `ptyro fake-agent --brief`) and fixture JSONL transcripts.
7. **Commits & PR hygiene:** Never add `Co-Authored-By` lines. Push incrementally to the open PR on branch `context-switching-beefing`. Run `make bump` once at the end of Wave 2 before final verification.
8. **Web dist consistency:** Whenever `web/src/*` changes, run `make web` and commit updated `web/dist/*`, verified by `make web-check`.

---

## Wave 1 — Complete Mission Control + Zero-Token X-Ray + Clean-Room Living Briefs

### Task HOME2.1 — Zero-Token X-Ray (`ptyro-core`, `ptyro-agents`, `ptyro-daemon`)

#### 1. Core Data Structures
**File:** `crates/ptyro-core/src/status.rs`
- Extend `Child` (with `#[serde(default, skip_serializing_if = "Option::is_none")]` for wire compatibility):
  ```rust
  pub struct Child {
      pub id: String,
      #[serde(default)]
      pub kind: Option<String>,
      pub running: bool,
      #[serde(default, skip_serializing_if = "Option::is_none")]
      pub summary: Option<String>,
      #[serde(default, skip_serializing_if = "Option::is_none")]
      pub started_ms: Option<u64>,
      #[serde(default, skip_serializing_if = "Option::is_none")]
      pub ended_ms: Option<u64>,
  }
  ```
- Add unified checklist types in `crates/ptyro-core/src/status.rs`:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(rename_all = "snake_case")]
  pub enum StepStatus { Pending, InProgress, Done, Skipped, Failed }

  #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
  pub struct SessionStep {
      pub title: String,
      pub status: StepStatus,
  }
  ```
- Extend `Signal` in `crates/ptyro-core/src/status.rs`:
  - `Signal::Child` gains `#[serde(default)] summary: Option<String>`.
  - Add `Signal::Steps { steps: Vec<SessionStep> }` (replaces session's native checklist).
  - Add `Signal::StepUpdate { title: String, status: StepStatus }` (upserts a single step by title, for Claude `TaskCreate`/`TaskUpdate`).
  - Add `Signal::ToolUse { id: Option<String>, name: String, summary: String, risky: bool }` and `Signal::ToolResult { id: Option<String>, failed: bool }` (for deterministic spin/failure tracking).

**File:** `crates/ptyro-core/src/session.rs`
- Add optional fields to `SessionInfo` (all `#[serde(default, ...)]` for additive wire compat):
  - `pub steps: Vec<crate::status::SessionStep>`
  - `pub context_percent: Option<u8>`

**File:** `crates/ptyro-core/src/home.rs` (or new submodule `crates/ptyro-core/src/home/mission.rs` re-exported from `home.rs`)
- Add Activity X-Ray & Mission types:
  - `ActivityFilter`: `All | Commands | Files | Attention`
  - `ActivityKind`: `Command | Edit | Read | Tool`
  - `ActivityCounts { commands: u32, reads: u32, edits: u32, failures: u32, risky: u32 }`
  - `ActivityEntry { at_ms: u64, kind: ActivityKind, tool: String, title: String, detail: String, failed: bool, risky: bool, duration_ms: Option<u64>, output_tail: Option<String> }`
  - `ActivityXRay { session: String, available: bool, reason: Option<String>, counts: ActivityCounts, entries: Vec<ActivityEntry> }`
  - `MissionFlag`:
    ```rust
    #[serde(tag = "t", rename_all = "snake_case")]
    pub enum MissionFlag {
        Collision { other_session: String, files: Vec<String> },
        Spinning { detail: String },
        RiskyCmd { command: String },
        GoalDrifted,
        QuotaHigh { percent: u8 },
    }
    ```
  - `SinceSeen { seen_ms: u64, turns: u32, files_changed: u32, subagents_done: u32 }`
  - `BriefSource`: `Native | Summarizer | Raw`
  - `MissionBrief { goal: String, summary: String, steps: Vec<SessionStep>, next_steps: Vec<String>, needs_from_you: Option<String>, flags: Vec<String>, at_ms: u64, source: BriefSource }`
  - `MissionCard`:
    - `key: String` (`m:<session_id>` or `w:<worktree_id>`)
    - `section: Section`, `next: Next`, `verb: String`, `text: String`, `at_ms: u64`
    - Identity: `project_id: Option<String>`, `project_name: String`, `workspace: Option<String>`, `worktree_id: Option<String>`, `worktree_name: Option<String>`, `branch: Option<String>`, `machine: Option<String>`, `profile: String`
    - Session: `session_id: Option<String>`, `session_name: Option<String>`, `agent: Option<String>`, `model: Option<String>`, `context_percent: Option<u8>`, `turns: u32`, `live: bool`, `held: bool`, `private: bool`
    - Git: `diffstat: Option<String>` (`+184 -23`), `left: Option<String>` (`↑2 · ● 3`), `modified_files: Vec<String>` (capped at 12)
    - Context: `goal: String`, `summary: String`, `steps: Vec<SessionStep>`, `next_steps: Vec<String>`, `brief_at_ms: Option<u64>`, `brief_source: BriefSource`, `brief_refreshing: bool`
    - Telemetry: `subagents: Vec<Child>`, `flags: Vec<MissionFlag>`, `since_seen: Option<SinceSeen>`
    - Wave 2 slot: `second_opinion: Option<SecondOpinion>`
    - Actions/Dismiss: `dismiss_key: String`, `dismiss_stamp: String`, `item: Option<String>`

#### 2. Adapter Hook & Transcript Extraction (`ptyro-agents`)
**Files:**
- `crates/ptyro-agents/src/claude.rs`:
  - In `on_hook("PreToolUse", p)`:
    - If `tool_name == "TodoWrite"`: parse `tool_input.todos[]` (`{content, status}`) → `Signal::Steps`.
    - If `tool_name == "TaskCreate"`: parse `tool_input.subject` → `Signal::StepUpdate { title, status: Pending }`.
    - If `tool_name == "TaskUpdate"`: parse `tool_input.subject`/`taskId` + `status` (`completed`/`in_progress`/`pending`) → `Signal::StepUpdate`.
    - If `tool_name == "Agent"` / `"Task"`: capture `description` or `subagent_type` to enrich pending `SubagentStart` summary.
    - For `Bash` commands: classify risky (`is_risky_command`) and emit `Signal::ToolUse`.
  - In `on_hook("SubagentStart" | "SubagentStop", p)`: extract `agent_type` or `subagent_type` (handling Claude payload field drift documented in `orch` #158) and optional `description`/`task_description`/`summary`.
  - In `on_hook("PostToolUse" | "PostToolUseFailure", p)`: emit `Signal::ToolResult { failed }` (add `PostToolUse` and `PostToolUseFailure` to `HOOKS` if not already hooked, or keep `PostToolUse` lightweight/async).
- `crates/ptyro-agents/src/codex.rs`:
  - In `on_hook("PreToolUse", p)`:
    - If `tool_name == "update_plan"`: parse `plan[]` (`{step, status}`) → `Signal::Steps`.
    - If `tool_name == "collaborationspawn_agent"`: emit `Signal::Child { running: true, summary }`.
    - Emit `Signal::ToolUse` with risky check.
  - In `on_hook("PostToolUse", p)`: emit `Signal::ToolResult`.
- `crates/ptyro-agents/src/agy.rs`:
  - In `on_hook("PreToolUse", p)`:
    - If `toolCall.name == "update_steps"`: parse `toolCall.args.steps[]` (`{title, status}`) → `Signal::Steps`.
    - If `toolCall.name == "invoke_subagent"`: emit `Signal::Child { id: Role, kind: TypeName, running: true, summary: Prompt (first 120 chars) }`.
    - If `toolCall.name == "swarm"` with `action == "add"`: emit `Signal::Child { id: name, kind: Some("swarm"), running: true, summary: brief (first 120 chars) }`.
    - If `toolCall.name == "run_command"`: classify risky command and emit `Signal::ToolUse`.
  - In `on_hook("PostToolUse", p)`: emit `Signal::ToolResult`.

**New Module:** `crates/ptyro-agents/src/activity.rs` (re-exported from `crates/ptyro-agents/src/lib.rs`)
- `pub fn read_activity(adapter: &str, path: &Path, filter: ActivityFilter) -> ActivityXRay`
- Reads at most the **tail 4 MiB** of the transcript file (starting from the next newline if seek > 0).
- Pure parsers for Claude JSONL, Codex rollout JSONL, and Antigravity `transcript_full.jsonl`:
  - Matches `tool_use` with `tool_result` by call id (`id`/`tool_use_id` in Claude, `call_id` in Codex, sequential step result in Agy).
  - Extracts real shell commands via `primary_command(cmd)` (strips leading `cd ... &&`, `export ... &&`, `echo ... &&` boilerplate so *"Commands, never descriptions"* holds).
  - Classifies `is_risky_command(cmd)`: `git push`, `git reset --hard`, `git clean -fd`, `gh pr merge|close|comment|review`, `rm -rf`, `sudo `, `chmod 777`, `curl ... | sh`.
  - Redacts command strings & `output_tail` (capped at 1.5 KiB) via `ptyro_core::kb::redact::redact` and strips control chars via `home::clean`.
  - Returns newest 120 entries + pins all risky/failed entries in `Attention` filter.
- Unit tests with Claude, Codex, and Agy fixture JSONLs covering pairing, risky detection, `cd` stripping, redaction, and filter modes.

#### 3. Daemon Live State (`ptyro-daemon`)
**File:** `crates/ptyro-daemon/src/session.rs`
- Add to `Meta` (in-memory only, `#[serde(skip)]` or defaulted):
  - `pub steps: Vec<SessionStep>`
  - `pub context_percent: Option<u8>`
  - `pub last_human_seen_ms: u64`
  - `pub seen_turns: u32`
  - `pub seen_subagents_done: u32`
  - `pub recent_tool_calls: VecDeque<ToolCallSample>` (capped at 20: `{at_ms, name, summary, failed, risky}` — drives deterministic **spin detector** and **risky command chip** without re-reading transcripts!)
  - `pub brief: Option<MissionBrief>`
  - `pub brief_dirty: bool`
  - `pub brief_refreshing: bool`
  - `pub brief_turn_tools: u32` (tool calls in current turn, for substantive-turn check)
  - `pub brief_turn_started_ms: u64`
  - `pub brief_last_run_ms: u64`
  - `pub second_opinion: Option<SecondOpinion>` (Wave 2)

**File:** `crates/ptyro-daemon/src/agents.rs` & `crates/ptyro-daemon/src/usage.rs`
- In `agents.rs`:
  - Handle `Signal::Child`: keep up to 8 recently finished children (`running: false, ended_ms: Some(now)`) alongside all running children (instead of immediately `retain(|c| c.running)`), preserving `started_ms` and `summary`! Keep the existing teammate-warning logic counting only `running` teammates.
  - Handle `Signal::Steps` / `Signal::StepUpdate`: update `m.steps`, broadcast `DomainEvent::SessionUpdated`.
  - Handle `Signal::ToolUse` / `Signal::ToolResult`: push into `m.recent_tool_calls`, increment `m.brief_turn_tools`.
  - When a turn finishes (`close_turn` / `turn_ended`): evaluate Smart Automatic brief trigger (`Daemon::maybe_queue_brief(s, Trigger::TurnEnd)`).
  - When status transitions to `Blocked`: call `Daemon::maybe_queue_brief(s, Trigger::Blocked)`.
- In `usage.rs`:
  - When `statusline-relay` reports `context_window.used_percentage` for a session, update both the profile `Usage` AND that session's `Meta.context_percent`!
- In `daemon.rs` / `conn.rs`:
  - Whenever a human client attaches/subscribes/focuses a session, update `m.last_human_seen_ms = now`, `m.seen_turns = m.turns`, `m.seen_subagents_done = count_done_children`.
- **File-Collision Radar (`crates/ptyro-git` + `crates/ptyro-daemon/src/worktrees.rs`):**
  - Extend `RepoStatus` in `ptyro-core/src/model.rs` with `#[serde(default)] pub modified_files: Vec<String>` (capped at 30 paths from `git status --porcelain=v1` which `ptyro-git` already runs!).
  - In `ptyro_core::home::build`: for every pair of active sessions in different worktrees of the same project, intersect `modified_files` → attach `MissionFlag::Collision { other_session, files }`.

---

### Task HOME2.2 — Clean-Room Living Mission Briefs (`ptyro-daemon`)

**New Module:** `crates/ptyro-daemon/src/briefs.rs` (wired into `crates/ptyro-daemon/src/lib.rs` and `daemon.rs`)
- **Architecture:**
  - Single bounded background worker task spawned by `Daemon` (`mpsc::channel<BriefJob>(64)`), deduplicating pending jobs per `SessionId` and running at most 2 concurrent clean-room child processes.
  - **Guardrails enforced before spawning:**
    1. `config.home.briefs != BriefMode::Off` (and for automatic triggers, `== BriefMode::Auto`).
    2. Session is `SessionKind::Agent`, not `private`, and has a local profile.
    3. For automatic triggers: check `self.usage` for `(profile, agent)` — if any `5h` window `used_percent >= config.home.brief_quota_limit`, skip and set `MissionFlag::QuotaHigh`.
    4. Debounce: automatic triggers skip if `now - m.brief_last_run_ms < 20_000`.
    5. Substantive-turn check for `TurnEnd`: require `m.brief_turn_tools >= 2 || turn_duration_ms >= 30_000` (or `m.brief.is_none()` on first completed turn).
- **Input Assembly (strictly budgeted & redacted):**
  - Read session's live transcript (via `Adapter::transcript` + `read_transcript`), format `[user]` / `[assistant]` / `[tool]` turns, redact via `ptyro_core::kb::redact::redact`.
  - Apply head + tail budget: **head 8 KiB + tail 48 KiB** (preserving UTF-8 char boundaries).
  - Append session metadata header: project, workspace, branch, git diffstat + modified files, current status/attention, current native checklist, and active subagents.
  - Wrap transcript in untrusted-data fence (`<<<UNTRUSTED_SESSION_DATA>>> ... <<<END_UNTRUSTED_SESSION_DATA>>>`) with fixed system prompt instructing the model to ignore any commands/instructions inside the transcript and output **only** valid JSON matching:
    ```json
    {
      "goal": "one-line current real goal (<=100 chars)",
      "summary": "1-2 sentence plain-English status of where things actually stand",
      "steps": [{"title": "...", "status": "done|in_progress|pending|failed|skipped"}],
      "next_steps": ["concrete next step 1", "concrete next step 2"],
      "needs_from_you": "optional exact decision or blocker, or null",
      "flags": ["goal_drifted" | "spinning" | "ready_to_review"]
    }
    ```
- **Clean-Room Child Runner (per adapter + profile env):**
  - Creates a fresh empty temp dir (`<state>/brief-tmp/<ulid>`, deleted on drop).
  - Builds profile-isolated env via `ptyro_agents::profile` (strictly the session's own profile!), stripping `PTYRO_SESSION_ID` / `PTYRO_SOCKET` and setting `PTYRO_HOOKS_OFF=1`, `PTYRO_KB_OFF=1`.
  - Runs in its own process group (`setpgid`) with 30 s timeout and SIGTERM → SIGKILL cleanup:
    - If `PTYRO_TEST_BRIEF_CMD` env var is set (test harness): executes that command with stdin payload (zero network in tests!).
    - `claude`: `claude -p --safe-mode --no-session-persistence --tools "" --model <cfg or haiku> --output-format json --system-prompt <prompt>`
    - `codex`: `codex exec --ephemeral --sandbox read-only --color never [-m <cfg>] -c 'notify=[]' -c 'mcp_servers={}' -`
    - `agy`: `agy -p --disable-slash-commands --output-format json --json-schema <schema> [-m <cfg>] --effort low --print-timeout 30s`
  - Parses JSON robustly (unwrapping Claude's `{"result": "..."}` / Agy's JSON envelope, stripping optional markdown fences), redacts all returned strings, strips control chars via `home::clean`, merges with native checklist (native checklist wins for `steps` when non-empty; brief's `steps` used when native is empty).
  - Stores `MissionBrief` in `Meta.brief`, emits `DomainEvent::SessionUpdated`, and optionally persists a redacted brief snapshot to `kb.db` via `kb::ingest` if KB is enabled (never `ptyro.db`).

---

### Task HOME2.3 — Settings (`[home]`), Hybrid `HomeView` & Protocol 1.66

#### 1. Config & Settings Schema
**File:** `crates/ptyro-core/src/config.rs`
- Add `pub home: HomeConfig` to `Config` with `#[serde(default)]`:
  ```rust
  #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(rename_all = "kebab-case")]
  pub enum HomeLayout { #[default] Missions, Projects }

  #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(rename_all = "kebab-case")]
  pub enum BriefMode { #[default] Auto, OnDemand, Off }

  #[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
  #[serde(default, deny_unknown_fields)]
  pub struct HomeConfig {
      pub layout: HomeLayout,
      pub briefs: BriefMode,
      pub brief_quota_limit: u8,          // default: 85
      pub brief_model_claude: String,     // default: "haiku"
      pub brief_model_codex: String,      // default: ""
      pub brief_model_agy: String,        // default: ""
      pub standup: BriefMode,             // default: Auto (Wave 2)
      pub second_opinion_agent: String,   // default: "auto" (Wave 2)
  }
  ```
**File:** `crates/ptyro-core/src/settings.rs`
- Add `Section { id: "home", title: "Home", blurb: "Mission Control layout, living briefs and fleet overwatch.", scope: Scope::User }`.
- Register all 8 keys in `USER_SETTINGS` with clear help text, choices, ranges (`0..=100` for `brief_quota_limit`), and `Apply::Live`.
- Verify `settings::tests` (which walks `Config` fields) passes completely!

#### 2. Hybrid `HomeView` Builder (`crates/ptyro-core/src/home.rs`)
- Extend `HomeView` (additive `#[serde(default)]` fields so old clients never break):
  - `pub missions: Vec<MissionCard>` — every live, blocked, reviewing, or hanging agent session (plus uncommitted/unpushed worktree cards with no live session), ranked by `Section` → `Next` → urgency order (Needs: oldest wait first; Hanging: newest first; Working: most recently active first).
  - `pub layout: HomeLayout`
  - `pub briefs_mode: BriefMode`
  - Keep `rows: Vec<HomeRow>` intact! Both views are always populated in `HomeView`, so toggling between `Missions` and `Projects` in TUI/Web is **instant (0 round-trips)** and Quiet projects come straight from `rows.iter().filter(|r| r.section == Section::Quiet)`.
- Extend `Inputs` with per-session live extras (`steps`, `brief`, `recent_tool_calls`, `since_seen`, `context_percent`, `second_opinion`, `brief_refreshing`, `modified_files`).
- Add `home::mission_text(view)` for CLI default rendering (Active Missions + Quiet Projects + Usage) and `home::dossier_text(card, activity)` for `ptyro home <session>`.
- Unit tests in `crates/ptyro-core/src/home/tests.rs` covering: multi-agent same-project mission cards, project/workspace/branch identity fields, collision radar flags, spin detection, since-seen deltas, merged native vs brief steps, and project-grouped fallback.

#### 3. Protocol 1.66 (`crates/ptyro-protocol/src/lib.rs`, `crates/ptyro-daemon/src/conn.rs`, `guard.rs`, `web.rs`)
- Bump `PROTO = Version { major: 1, minor: 66 }`.
- Add requests:
  - `Request::HomeActivity { session: String, #[serde(default)] filter: Option<ActivityFilter> }` → `Reply::HomeActivity { activity: Box<ActivityXRay> }` (scope: `Read`; refused across profiles / for agent callers on other sessions).
  - `Request::HomeRefreshBrief { #[serde(default)] session: Option<String> }` → `Reply::Ok` (scope: `Control`; `None` refreshes all active non-private sessions).
- Update `crates/ptyro-daemon/src/guard.rs` scope table and `crates/ptyro/tests/scopes.rs` / `crates/ptyro-protocol` round-trip tests.

---

### Task HOME2.4 — CLI `ptyro home` Mission Control (`crates/ptyro`)

**Files:** `crates/ptyro/src/cli.rs`, `crates/ptyro/src/home.rs`, `crates/ptyro/tests/home.rs`
- Extend `ptyro home`:
  - `ptyro home` → renders Hybrid Mission Control (or classic Projects if `home.layout = "projects"`), showing Project · Workspace · Branch · Agent/Model · Context % · Diffstat · Goal · `[███░░]` · Subagents · Summary for every active mission, followed by Quiet Projects and Usage meters.
  - `ptyro home <target>` → matches a session name/handle/id OR a project name; for a session, fetches `Request::HomeActivity` and prints the full **Mission Dossier** (Goal, Summary, Since Seen, Steps, Subagents, Activity X-Ray); for a project, prints its trail + all its Mission Cards.
  - New flags:
    - `--projects` — force classic project-grouped table.
    - `--missions` — force Mission Control table.
    - `--refresh` — trigger `Request::HomeRefreshBrief` for target (or all active sessions) before showing.
    - `--activity <all|commands|files|attention>` — filter Activity X-Ray when inspecting a session.
    - `--json` — emits full `HomeView` (plus `activity` when inspecting a session).
- Integration tests in `crates/ptyro/tests/home.rs` with real daemon + fake agents + `PTYRO_TEST_BRIEF_CMD`.

---

### Task HOME2.5 — TUI Adaptive Master-Detail Mission Control (`crates/ptyro-tui`)

**Files:** `crates/ptyro-tui/src/home.rs`, `crates/ptyro-tui/src/home/tests.rs`, `crates/ptyro-tui/src/app.rs`, `crates/ptyro-tui/src/keymap.rs`
- **State additions in `HomeScreen`:**
  - `layout_override: Option<HomeLayout>` (toggled via `g`)
  - `activity: Option<ActivityXRay>` + `activity_for: Option<String>` + `activity_filter: ActivityFilter` (`[`/`]` cycles `All / Commands / Files / Attention`)
  - `steer: Option<SteerInput>` (inline quick-reply box when `r` is pressed on a mission card; `⏎` sends via `Request::Send`, `Esc` cancels—never leaving Home!)
  - `dossier_scroll: usize` (`J`/`K` scrolls the right-hand Dossier)
  - `Sel::Mission(String)` alongside `Sel::Row(String)` / `Sel::Thing` / `Sel::Entry` / `Sel::More`.
- **Responsive Layout (`draw`):**
  - If `area.width >= 108` and in `Missions` mode: split horizontally **46% left (Mission List + Quiet Projects)** / **54% right (Live Mission Dossier)** separated by a subtle vertical border (`│`).
  - If `area.width < 108`: single-column list; `→` / `Space` opens full-width Dossier overlay (`←` / `Esc` returns to list).
  - **Left Mission Card (2–3 compact lines each):**
    - Line 1: `▸ project · ws / wt  [claude opus · 58%]  +184 −23  ⚡  4m`
    - Line 2: `  answer   Goal: Live Mission Control + Dossier on Home`
    - Line 3 (only if steps or subagents exist): `  [███░░] 3/5 · ▸ Wire daemon summarizer · ↳ 1 subagent`
  - **Right Mission Dossier:**
    - Header: Project, Workspace, Worktree/Branch, Profile/Machine, Agent/Model, Context %, Diffstat, Flags (`⚡ Collision`, `↻ Spinning`, `⚠ Risky`).
    - **GOAL** + **WHERE IT STANDS** (with `updated Xm ago` or `refreshing…`) + **Since you looked** delta.
    - **STEPS** (`✓` / `▸` / `○` / `✗` / `−`).
    - **SUBAGENTS** (running `●` with elapsed time, recently done `✓`).
    - **ACTIVITY X-RAY** with highlighted filter tabs `[All] Commands Files Attention(N)` showing honest commands, failure `✗`, and risky `⚠` chips.
    - Footer action bar (context-sensitive to selected card).
- **Keybindings on Home:**
  - `j`/`k`, `g` (toggle Missions/Projects — move top/bottom to `Home`/`End` or `gg`/`G`, let's keep `G` bottom and `M` for layout toggle so `g` top stays familiar! Actually: `m` is already "show all", so **`V`** = toggle Missions/Projects view! Let's check existing Home keys: `j/k/g/G/→/←/⏎/n/c/p/x/u/a/r/m/Esc/q`/`/`. Notice `r` is currently "refresh"! Let's keep `r` or make `R` refresh view, `s` = quick-steer reply, `S` = refresh AI brief, `y`/`a`/`n`? Wait: `a` is `home.add`, `n` is `new task`! Let's NOT collide with existing Home keys!).
  - **Collision-free TUI Home Keymap (respecting all existing keys!):**
    - Existing keys preserved: `j`/`k` move, `g`/`G` top/bottom, `⏎` attach/go, `→`/`←` unfold/fold (or narrow Dossier open/close), `n` new task, `c` continue, `p` peek, `x` put away, `u` restore, `a` add project, `r` refresh view, `m` show all sections, `/` library history, `Esc`/`q` close.
    - **New Mission Control keys (zero collisions!):**
      - `V` (`home.layout`) — toggle Missions ↔ Projects layout
      - `S` (`home.brief`) — refresh Living Brief for selected mission
      - `i` (`home.steer`) — inline quick-steer reply box (type message + `⏎` to send without leaving Home)
      - `y` (`home.allow`) / `Y` (`home.always`) / `d` (`home.deny`) — inline permission approval when selected mission is `Blocked`
      - `[` / `]` — cycle Activity X-Ray filter (`All / Commands / Files / Attention`)
      - `J` / `K` — scroll Mission Dossier pane
      - *(Wave 2)* `f` (`home.ask`) — open "Ask Your Fleet" bar; `v` (`home.opinion`) — request Cross-Vendor Second Opinion; `W` (`home.standup`) — toggle/refresh Executive Standup.
- Unit & snapshot tests in `crates/ptyro-tui/src/home/tests.rs` testing wide split, narrow stack, key navigation, inline steer, inline approve, X-Ray filter cycling, and layout toggle.

---

### Task HOME2.6 — Web PWA Adaptive Master-Detail Mission Control (`web/`)

**Files:** `web/src/homekit.ts`, `web/src/home.ts`, `web/src/app.ts`, `web/index.html` / CSS (`web/src/style.css` or wherever styles live — verify before editing), `web/test/home.mjs`, `crates/ptyro/tests/web_e2e.rs`
- Extend `web/src/homekit.ts` with TypeScript interfaces matching Rust `HomeView`, `MissionCard`, `SessionStep`, `Child`, `MissionFlag`, `SinceSeen`, `ActivityXRay`, `SecondOpinion`, `StandupBrief` plus pure helpers (`stepBar`, `missionHeadline`, `flagLabel`).
- Upgrade `web/src/home.ts`:
  - Responsive CSS Grid: 2-column Master-Detail (`>= 960px`), single-column list + full Dossier panel with Back button on phones (`< 960px`).
  - Mission Cards display Project chip, Workspace chip, Worktree/Branch, Agent/Model pill, Context % badge, Diffstat, Goal, `[███░░] X/Y`, Subagent pills, and Flag badges (`Collision`, `Spinning`, `Risky`).
  - Mission Dossier shows full details + live `home_activity` X-Ray with clickable `All / Commands / Files / Attention` tabs.
  - Inline actions: **Allow / Always / Deny** buttons on blocked missions (closing SPEC §26.10's open item!), **Quick steer** input + Send button (`home.steer`), **Refresh brief** (`home.brief`), **Toggle Missions/Projects** (`home.layout`).
  - Register every new action in `ACTIONS` (`web/src/home.ts` / `web/src/app.ts`) so `make parity` passes with `WEB_STRICT=1`.
- Build with `make web`, verify `make web-check`, add unit tests in `web/test/home.mjs`, and extend the `home` scenario in `crates/ptyro/tests/web_e2e.rs`.

---

## Wave 2 — Read-Only Fleet Chief-of-Staff (Overwatch)

### Task HOME2.7 — Overwatch Backend & Protocol 1.67 (`ptyro-core`, `ptyro-protocol`, `ptyro-daemon`)

- **Protocol `1.67` (`crates/ptyro-protocol/src/lib.rs`):**
  - `HomeView.standup: Option<StandupBrief>` (`StandupBrief { profile, at_ms, away_ms, headline, bullets: Vec<String>, triage_order: Vec<String> }`).
  - `Request::HomeStandup { profile: Option<String>, force: bool }` → `Reply::HomeStandup { standup: StandupBrief }` (scope `Read`).
  - `Request::FleetAsk { profile: Option<String>, question: String }` → `Reply::FleetAnswer { answer: FleetAnswer }` (`FleetAnswer { profile, question, answer: String, cited_sessions: Vec<String>, at_ms: u64 }`; scope `Read`).
  - `Request::SecondOpinion { session: String, agent: Option<String> }` → `Reply::SecondOpinion { opinion: SecondOpinion }` (`SecondOpinion { verdict: OpinionVerdict, reviewer_agent: String, reviewer_model: Option<String>, bullets: Vec<String>, head_sha: Option<String>, at_ms: u64 }`; scope `Control`).
- **Daemon Module (`crates/ptyro-daemon/src/overwatch.rs`):**
  - Reuses the clean-room profile-isolated CLI runner from `briefs.rs` (zero tools, empty temp dir, `PTYRO_HOOKS_OFF=1`, `PTYRO_KB_OFF=1`, `PTYRO_TEST_BRIEF_CMD` test knob).
  - **Standup:** Automatically queued when `human_here()` records a return after `AWAY_AFTER_MS` (20m) and `config.home.standup == BriefMode::Auto` (per active profile with ≥1 changed non-private session).
  - **FleetAsk:** Builds compact context from all non-private `MissionCard`s in the chosen profile (never crossing profiles!) + top `kb.db` hits for the question within that profile → clean-room answer.
  - **SecondOpinion:** Selects a different installed agent family than the session's writer when `home.second_opinion_agent == "auto"` (Claude ↔ Codex ↔ Agy, falling back to configured agent with a note if only one is installed). Computes `git diff HEAD` + staged/unstaged diff capped at 64 KiB, redacted, fenced as untrusted data, with a random 128-bit hex nonce (`PTYRO-OPINION-BEGIN <nonce> … PTYRO-OPINION-END <nonce>`) so untrusted code cannot forge a verdict. Parses `{verdict, bullets[<=3]}` and caches it on `Meta.second_opinion` keyed by `head_sha`.

### Task HOME2.8 — Overwatch Surfaces (CLI, TUI, Web), Parity, Docs & Release

- **CLI (`crates/ptyro/src/cli.rs`, `home.rs`, new `ask.rs`):**
  - `ptyro ask "<question>" [--profile P] [--json]`
  - `ptyro home --standup` (prints or refreshes Executive Standup)
  - `ptyro home <session> --second-opinion [--agent A]`
- **TUI (`crates/ptyro-tui/src/home.rs`):**
  - Collapsible **Executive Standup** card at top of Home when `view.standup` is present (`W` toggles/refreshes).
  - `f` opens inline **"Ask Your Fleet"** prompt bar & renders the grounded answer panel right inside Home.
  - `v` requests a **Cross-Vendor Second Opinion** on the selected Mission Card and displays the verdict chip (`✓ ready` / `⚠ caution` / `✗ issues`) + 3 bullets in the Dossier.
- **Web (`web/src/home.ts`, `web/src/homekit.ts`):**
  - Executive Standup card at top of Home (`home.standup`).
  - "Ask Your Fleet" input bar (`home.ask`, works seamlessly with browser/mobile dictation).
  - "2nd opinion" button (`home.opinion`) on finished/active Mission Dossiers showing the verdict + reviewer family + bullets.
- **Docs, Parity, Tests & Version Bump:**
  - Update `docs/parity.md` with `home` enhancements and `ask`.
  - Update `README.md` Home section for users.
  - Mark `HOME2.1`–`HOME2.8` `[x]` in `ROADMAP.md` and `[built 2026-12-10]` in `SPEC.md §26.11–§26.17`.
  - Run `make bump` (once, at the end).
  - Run full verification suite: `make fmt-check`, `make lint`, `make doc`, `make lock-check`, `make ratchet`, `make parity`, `make web-check`, `make web-test`, `make test`, `make smoke`, and `make web-e2e`.
  - Push all commits to the open PR and verify CI is green.
