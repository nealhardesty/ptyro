> **Archived, kept for its evidence** (2026-12-23): paths, line numbers and statuses are as they were when it was written.

# Brainstorm: Context Switching & Beefing Up `ptyro` Home

> **Status:** Decisions locked in (`2026-12-10`) — ready to turn into `SPEC.md` / `ROADMAP.md` / `RESEARCH.md` updates and implementation plan
> **Problem:** `ptyro` already wraps and harnesses multiple coding agents cleanly, but switching between 3–10 parallel agents carries heavy mental overhead ("resumption lag"). Home should become a true central **Mission Control** showing what each agent is *actually* trying to accomplish, its steps, what's next, which subagents are running, and what needs your brain right now.

---

## 1. Diagnosis: Why Context Switching Still Hurts Today

`ptyro` already has an unusually strong foundation:
- Background daemon owning live PTYs, git worktrees, profiles, and multi-machine mirrors.
- Hook injection + OSC 7501 + Claude `statusline-relay` (rate limits, context %, cost).
- Incremental transcript tailing for Claude Code, Codex, and Antigravity (`agy`) into `kb.db`.
- An MCP server (`ptyro mcp`) already injected into every agent (`recall`, `recall_read`, `remember`).
- Away-time detection (`HomeState.away`) and usage pace projections (`full ~15m`).

Yet today's Home (`SPEC §26`, `crates/ptyro-core/src/home.rs`) still leaves a big mental-model gap:

1. **Collapsed by project, not by active mission.** A project with 3 parallel agents in 3 worktrees collapses into a single row showing only the single highest-urgency `Thing` (`+2 more` hidden until unfolded).
2. **Raw snippets ≠ situational awareness.** Showing the *first* prompt (stale after the task pivoted 15 turns ago), a transient tool name (`Bash: cargo test (turn 6)`), or the first 160 characters of the last reply forces you to attach and scroll up just to remember *"Wait, what were we trying to finish here, and what's left?"*
3. **Structured progress & subagents are thrown away.** `SessionInfo.children` never appears on Home, and native checklists/plans (`TodoWrite`, `TaskCreate`, `update_plan`, `update_steps`) are ignored by the hook and transcript layers.
4. **No cross-agent awareness.** Individual agents can't tell you when two sessions are editing overlapping files, making conflicting assumptions, or spinning in a test-failure loop burning your 5-hour quota.

---

## 2. Research Summary (`2026-12-10`)

### 2.1 Deep Dive: `willesq/orchestrator` (`orch`) — Agent Management `[V 2026-12-10]`

> Previously examined in `RESEARCH.md` (I1, `2026-11-19`) only for its RAG memory. Checked against `github.com/willesq/orchestrator` (`main`, last pushed `2026-11-30`). **Ideas only, never code.**

`orch` is a Go daemon (`orchd`) + hooks (`orch-hook`) + MCP servers (`rag`, `queue`) + SwiftUI macOS menu-bar/window app (`Orch.app`) built around **headless background tasks** (`claude -p`, `codex exec`) on top of `go-workflows`. It does *not* host interactive terminals.

**Seven strongest agent-management ideas from `orch`:**

| # | Mechanism in `orch` | Why it matters for `ptyro` |
|---|---|---|
| 1 | **Clean-Room Session Summarizer (`session-summarizer`)** | Runs `claude -p --safe-mode --no-session-persistence --tools "" --system-prompt <fixed> --model haiku --output-format json` in a fresh empty directory. Zero `CLAUDE.md`, zero hooks (no recursion!), zero MCP, zero tools → tiny fraction of a cent, ~1–2s, can't mutate anything, doesn't pollute session history. Feeds **head 8 KiB** (original goal) + **tail 48 KiB** (current state), framed as untrusted data, outputting `<250 words`: **Outcome / Decisions / Files & changes / Open items**. `orch` only runs this *after `SessionEnd`*; `ptyro` can run it **live** across sessions. |
| 2 | **Live Activity X-Ray (`GetTaskActivity`) — *"Commands, never descriptions"*** | Tails the last 4 MiB of a running transcript on demand (nothing extra stored), pairing `tool_use` with `tool_result` by `tool_use_id`. Computes counts of commands, reads, edits (with line churn), failures, slow durations, and **risky commands** (`git push`, `git reset --hard`, `gh pr merge`, `rm -rf` pinned with red chips). UI offers `All / Commands / Files / Attention` filters and strips `cd`/`echo` boilerplate to show the real command rather than trusting the agent's prose description. |
| 3 | **Pre-Compact Checkpoint + Ground-Truth Resume Brief** | On `PreCompact`, saves `{last_request, last_reply}`. On `SessionStart(source=compact)`, injects a deterministic brief: `cwd`, branch, uncommitted files, last 3 commits, last request/reply. Directly parallels what humans need when resuming a session after context switching. |
| 4 | **Per-Session Event Streams & Subagent Completions** | `SubagentStop` appends `{kind, source, summary}` (200B, redacted) to `<data>/events/<session>.jsonl`; prompts see unseen entries via a cursor (`## Orchestrator updates`). Verified hook facts: subagent tool calls share parent `session_id` + add `agent_id`/`agent_type`; Codex uses `collaborationspawn_agent` / `collaborationwait_agent`; Claude `SubagentStop` field names drifted (`orch` #158). |
| 5 | **`WatchTasks` Streaming, Honest Liveness & Companion Mode** | Real-time push stream (100ms batching) + 15s lightweight liveness tick (`running` with PID & transcript mtime, `waiting`, or `⚠ stalled`). `Orch.app` offers **Companion Mode (`⌘⇧D`)** (narrow 380pt strip beside your terminal) expanding into an **`AdaptiveSplit`** master-detail layout. |
| 6 | **Specialized Read-Only Meta-Agents (`state-recovery`, `dispatcher`)** | `state-recovery` reconstructs project state after interruptions (git log, uncommitted diff, progress files, smoke tests → status report + next action). `dispatcher` (single-shot Haiku, read-only) classifies tasks, enriches with RAG, checks evidence-weighted model routing, and returns pure JSON (never spawns sub-subagents, which proved unreliable). |
| 7 | **Safe Proposal → Diff Gate → Push & Nonce-Guarded Reviews** | Background agents propose local commits (`PROPOSED: <wt> <sha>`); `orchd` copies to an isolated bare repo and disables Push until the human opens the diff. Adversarial PR review fan-out (`adversarial-reviewer` + `adversarial-qa` + `exploit-finder`) uses a per-run random nonce (`ORCH-VERDICT-BEGIN <nonce>`) so untrusted PR text cannot forge a verdict. |

**Where `ptyro` is structurally ahead of `orch`:**
- Hosts live **interactive** terminals across Linux, macOS, WSL2, SSH, and Web/mobile PWA (not macOS-only headless tasks).
- Native multi-vendor support (`claude`, `codex`, `agy`, `opencode`) + first-class git worktree lifecycle + strict multi-account **Profiles** + multi-machine federation.

### 2.2 Broader 2026 Landscape `[V/S 2026-12-10]`

- **ParallelPilot** (Long et al., Columbia & Microsoft Research, Sep 2026, `arXiv:2609.33113`) `[V]`: Empirical study ($N=16$) defining the **PILOT** supervisory loop (*Planning, Isolating, Logging, Observing, Triaging*). Adding a plan view + per-session run logger + ambient dashboard increased short-task throughput by **+63%** and raised peak concurrent agents by **~1**, by reducing **resumption lag**. Key finding: passive status lights don't restore control—developers need *intent, steps, and low-friction paths back to evidence*.
- **`scasella/claude-flightdeck`** `[S]`: Terminal mod for Claude Code with live **subagent cards/swimlanes**, context-window meters, token costs, and advisor timelines.
- **`wenhanweime/herduck`** (`herdr` derivative) `[S]`: Groups sessions by unit of work and **pins the session's Goal** permanently to the top so neither human nor agent loses sight of the deliverable across compactions and switches.
- **`agent-deck` Conductor** `[S]`: Persistent supervisor session on a 15-minute heartbeat (`HEARTBEAT_RULES.md`) that triages child sessions, auto-answers routine prompts, and escalates true decisions with summaries to Telegram/Slack/mobile.
- **`Agentglass`** & **`amux.io`** `[S]`: Local tool telemetry, token burn alerts, safety holds, self-healing restarts, and mobile-first triage.
- **`justinchuby/flightdeck` & `flightdeckhq/flightdeck`** (`RESEARCH.md` F26/F27) `[V]`: "While you were away" summary banners, approval queues with batch actions, and parent→subagent trees.

---

## 3. Architecture Vision: 4 Composable Layers for `ptyro` Home

### Layer 1 — Zero-Token "X-Ray Vision" (Deterministic, Always On)
Harvest structured state agents *already* emit without spending a single extra token:
- **Unified Native Checklists / Plans:** Intercept and normalize:
  - Claude Code: `TodoWrite`, `TaskCreate`, `TaskUpdate`, `EnterPlanMode`/`ExitPlanMode`, plan files.
  - Codex: `update_plan` tool calls.
  - Antigravity (`agy`): `update_steps` (`pending`/`in_progress`/`done`/`skipped`/`failed`) and brain artifacts.
- **Rich Subagent & Swarm Trees:** Expand `SessionInfo.children` to track `{id, role/kind, task_summary, status, started_ms, finished_ms}` across Claude (`Agent` + `SubagentStart/Stop` + `TeammateIdle`), Codex (`SubagentStart/Stop` + `collaborationspawn_agent`), and `agy` (`invoke_subagent` + `swarm`).
- **Honest Activity X-Ray (inspired by `orch`):** Pair `tool_use` + `tool_result` from the live transcript tail on demand → `All / Commands / Files / Attention` views, failure counts, risky-command chips (`git push`, `rm -rf`, `git reset --hard`), and actual commands rather than prose descriptions.
- **Momentum, Health & Radar:**
  - Context-window % meter (already in Claude's `statusline-relay`).
  - **Spin / Rabbit-Hole Detector:** Repeated failures of the same test/build command or repeated edits to the same file without progress.
  - **File Collision Radar:** Real-time detection when two active worktrees modify overlapping files.
  - **"Since You Last Looked" Delta:** `+N turns · M files (+X -Y) · K commits · J subagents finished` since the human last focused that session.

### Layer 2 — Cooperative Self-Reporting (Near-Zero Overhead via `ptyro mcp`)
Because the running agent *already holds* its full context in working memory:
- **Optional `mission_status` MCP tool** (next to `recall`, `recall_read`, `remember` in `crates/ptyro/src/mcp.rs`): lets an agent explicitly publish `{goal, phase, now, steps, next_for_human, decisions[]}`.
- **Structured Decision Cards:** Instead of guessing questions via regex on a trailing `?` (`home::question`), an agent can push explicit decision options directly onto Home so you can pick `1 / 2 / 3` from the TUI or phone PWA without entering the terminal.

### Layer 3 — "Agents Watching Agents" (Living Briefs & Fleet Chief-of-Staff)
Leverage the powerful agent CLIs already logged in on the machine—with strict `ptyro` guardrails:
1. **Clean-Room Living Session Brief (per session):**
   - Uses `orch`'s locked-down headless CLI invocation (`claude -p --safe-mode --no-session-persistence --tools "" --model haiku`, and fast equivalents for `codex`/`agy`) under the **session's own profile**.
   - Triggered selectively (substantive turn end, blocker, return-from-away, or on-demand—never on every tool call), fed **head + tail + git diffstat + native checklist**.
   - Produces a compact structured **`MissionBrief`**:
     - `goal` (1 line — catches goal drift automatically!)
     - `status_line` (1–2 lines — plain-English ground truth)
     - `steps` (merged with native checklist, or synthesized `done / now / next`)
     - `needs_from_you` (exact decision/blocker)
     - `flags` (`spinning`, `goal_drifted`, `risky_cmd`, `ready_to_review`)
2. **Fleet-Wide Chief-of-Staff / Overwatch (cross-session, per profile):**
   - **On-Return Executive Standup:** Upgrades `away 2h10m: 3 finished, 1 failed` into a crisp 4–6 bullet narrative explaining what actually landed, why things failed, what's waiting, and the best order to triage.
   - **Interactive "Ask Your Fleet" Bar** (Home TUI, Web/phone with dictation, CLI `ptyro brief` / `ptyro ask`): read-only access to all live `MissionBrief`s, activity X-rays, git diffs, and `kb.db` within the active profile (*"Are any two agents making conflicting assumptions?"*, *"Catch me up on `ptyro`"*).
   - **Propose-and-Approve Steering (Optional):** Chief-of-Staff can draft steering replies across multiple sessions for 1-key human review & dispatch—never sending unapproved instructions.
   - **Cross-Vendor 2nd-Opinion Reviewer:** 1-key action on a `REVIEW` card dispatches a different model family (e.g., Codex reviewing Claude's diff, nonce-guarded) to attach a 3-bullet *"Ready to merge? / Risk flags"* verdict directly to the Home card.
   - **Quota-Aware Handoff:** When a session hits high context % or a profile approaches its 5h rate limit (`full ~15m`), generate a clean handoff brief to reboot fresh or switch profiles.

### Layer 4 — Reimagined Home UI: Adaptive Mission Control (CLI + TUI + Web Parity)
- **Active Missions First + Quiet Projects Portfolio** (or 1-key toggle between `Missions` and `Projects`): every active/blocked/reviewing agent gets its own scannable card instead of hiding behind `+N more` under a project row.
- **Adaptive Master-Detail Split** (wide TUI & desktop Web; stacked on narrow terminals & phone PWA):
  - **Left pane:** Ranked missions (`NEEDS DECISION`, `READY TO REVIEW`, `IN FLIGHT`, `LEFT HANGING`, `QUIET PROJECTS`) with pinned Goal, `[███░░] 3/5` progress bar, subagent badges, context %, diffstat, and risk/collision chips.
  - **Right pane (Mission Dossier):** Full Goal & Phase, "Since you last looked", Step Checklist (`✓`/`▸`/`○`), Subagent Tree, Activity X-Ray (`All / Commands / Files / Attention`), and inline controls (`y/n` approve, `1/2/3` answer decision, quick-steer reply without switching panes, peek terminal, `⏎` jump full-screen).
- **In-Pane Re-Entry Strip:** When you *do* jump into a session, a subtle dismissible 1–2 line header/HUD reminds you of the current goal and next step so you never stare blankly at a cursor.

---

## 4. `ptyro`-Specific Guardrails & Invariants

1. **Strict Profile Isolation (`SPEC §10.10`, `§25.9`):** Any summarizer or Overwatch agent runs strictly *inside* one profile—`work` transcripts/diffs never touch a `personal` agent account, and vice versa.
2. **Private Sessions Stay Private (`SPEC §25.7a`):** Private sessions never get sent to an external summarizer or Overwatch; they show deterministic live state only.
3. **Storage Discipline (`AGENTS.md`):** Live telemetry/checklists/subagents live in daemon memory (and `HomeView` wire snapshots); any persisted text/summaries live in `kb.db` via the single ingest choke point (redacted, provenance-stamped)—never in `ptyro.db`.
4. **First-Class Parity & Settings (`SPEC §1.3`, `CFG1`):** All new data lives in `ptyro-core` + daemon protocol so CLI (`ptyro home`, `--json`), TUI, and Web PWA render the exact same truth, and every new toggle/model/trigger choice appears in `crates/ptyro-core/src/settings.rs`.
5. **Quota Respect:** Never burn 5h windows silently; clean-room calls must be fast, minimal-context, bounded, and clearly configurable/toggleable.

---

## 5. Design Decisions (Locked In `2026-12-10`)

1. **Q1 — Home's primary layout** — **DECIDED: Option A (Hybrid — Active Missions on top, Quiet Projects below)**
   - Every live, blocked, reviewing, or hanging **agent** gets its own top-level card in `NEEDS YOU`, `WORKING`, and `LEFT HANGING` (with a 1-key toggle to group by project if desired).
   - **At-a-glance card identity requirement:** Every active mission card must clearly display **project, workspace, worktree/branch, agent/model, profile/machine (when multiple), and a clear summary** right on the card so you never lose track of *which* project and workspace an agent belongs to.
   - **Quiet** projects (nothing active) remain 1 compact row per project at the bottom so dormant repos are never forgotten.
2. **Q2 — How the "Real Goal & Next Steps" are populated** — **DECIDED: Option A to start with (Deterministic X-Ray + Clean-Room Live Summarizer)**
   - Native checklists (`TodoWrite`/`TaskCreate`, `update_plan`, `update_steps`), live subagent trees, git diff, context %, and activity x-ray provide instant, zero-token live state.
   - A clean-room, profile-isolated, no-tools fast-model summarizer (adapted from `orch`'s `--safe-mode --tools "" --no-session-persistence` pattern, across `claude`/`codex`/`agy`) generates the structured **Goal / Summary / Steps / Next Steps / Flags** brief for every session without relying on agent cooperation.
   - Cooperative MCP self-reporting (`mission_status` / Decision Cards) is deferred for later if needed.
3. **Q3 — When the Live Summarizer runs** — **DECIDED: Option A (Smart Automatic + manual refresh + Settings control)**
   - Triggers automatically only at high-value moments:
     1. Substantive turn end (e.g., ≥2 tool calls or >30s, debounced).
     2. Agent transitions to **blocked** on the user.
     3. Return from being away (only for sessions that changed meanwhile).
     4. Manual refresh key on any card.
   - Mid-turn progress is covered continuously for 0 tokens by Layer 1 (native checklists, subagents, live activity).
   - Strictly profile-isolated (session's own profile + fast model), skips `private` sessions, auto-throttles if the profile's usage meter is high (e.g. ≥85%), and configurable in Settings (`auto` / `on_demand` / `off` + model).
4. **Q4 — Scope of "Agents Watching Agents" (Overwatch / Chief-of-Staff)** — **DECIDED: Option B (Read-Only Chief-of-Staff, extensible toward Option C later)**
   - Strictly read-only and strictly per-profile (never writes into sessions or crosses profile walls).
   - Three core capabilities:
     1. **Return-from-Away Executive Standup:** Synthesizes what landed, what failed and why, what's waiting, and recommended triage order after >20m away.
     2. **"Ask Your Fleet" bar on Home** (TUI, Web/phone, CLI `ptyro ask`): Cross-agent Q&A over all live Mission Briefs, git diffs, and `kb.db` (e.g., catch-ups, semantic conflict checks, quick triage).
     3. **1-Key Cross-Vendor Second Opinion:** Dispatches a different agent family (nonce-guarded, read-only) on a finished card to attach a 3-bullet *"Ready to merge? / Risk flags"* verdict directly on Home.
   - Designed cleanly so propose-and-approve steering and fresh-handoff can plug in later if desired.
5. **Q5 — Master-Detail Dossier & Activity X-Ray depth on Home** — **DECIDED: Option A (Adaptive Master-Detail "Mission Dossier" + Activity X-Ray + Inline Triage)**
   - **Wide TUI & Desktop Web:** Split screen—ranked Mission Cards on the left, live Mission Dossier on the right updating immediately as selection moves (`j`/`k`).
   - **Narrow TUI & Phone Web:** Automatically collapses to a clean single column where opening a card shows its Dossier (`AdaptiveSplit` pattern).
   - **Dossier contents:** Project · Workspace · Branch · Agent/Model · Context % · Diffstat; Real Goal & Living Summary; "Since you last looked" delta; Full Step Checklist (`✓`/`▸`/`○`); Subagent Tree; honest **Activity X-Ray** (`All / Commands / Files / Attention` with failures & risky-command chips); any 2nd-Opinion Verdict.
   - **Inline triage without leaving Home:** approve/deny (`y/a/n`), quick steering reply (`r`), live terminal peek (`p`), request 2nd opinion (`v`), and jump full-screen (`⏎`).
6. **Q6 — Phasing / MVP slice** — **DECIDED: Option B (2 Waves)**
   - **Wave 1 — Complete Mission Control + X-Ray + Clean-Room Living Mission Briefs:** Ships the new Hybrid Home layout, Adaptive Master-Detail Dossier, zero-token X-Ray (native checklists, subagent trees, honest Activity X-Ray, collision radar, spin detector, "since you last looked"), inline triage (including Web approvals + quick-steer reply), **and** the Smart Automatic Clean-Room Living Summarizer together—so the very first release delivers real living Goals, Summaries, Steps, and Next Steps on every active card.
   - **Wave 2 — Read-Only Fleet Chief-of-Staff (Overwatch):** Ships the Return-from-Away Executive Standup, the interactive "Ask Your Fleet" bar (TUI, Web/phone, CLI `ptyro ask`), and 1-Key Cross-Vendor Second Opinion (`v`) on finished cards.

---

## 6. Agreed Blueprint & Two-Wave Plan

### 6.1 Target Home Screen Experience (Wide TUI & Desktop Web)

```text
 Home  2 need you · 1 hanging · 3 working   [ws: all]   [m] group by project   [S] refresh briefs
┌───────────────────────────────────────────────┬──────────────────────────────────────────────────┐
│ NEEDS YOU (2)                                 │ MISSION DOSSIER                                  │
│ ▸ ptyro · main / home-v2   claude opus · 58%  │ Project: ptyro   Workspace: main   Profile: work │
│   [answer] Wants Bash: cargo test --workspace │ Worktree: home-v2 (branch: home-v2 · +184 -23)   │
│   Goal: Live Mission Control + Dossier on Home│ Agent: claude (opus 4.6) · ctx 58% · turn 9      │
│   [███░░] 3/5 · ↳ 1 subagent running · 4m     │                                                  │
│                                               │ GOAL                                             │
│   api · work / flaky-test  codex · +84 -12    │ Live Mission Control + Dossier across CLI/TUI/Web│
│   [review] Finished: race fixed in pool drop  │                                                  │
│   Goal: Eliminate connection pool teardown... │ WHERE IT STANDS (updated 4m ago · brief)         │
│   [█████] 4/4 · 18m                           │ Daemon & core types done; blocked running tests. │
│                                               │ Since you looked: +2 turns · 3 files (+92 -11)   │
│ WORKING (2)                                   │                                                  │
│   ptyro · main / web-sync  agy g4 · 22% · ⚡  │ STEPS (3/5)                                      │
│   [working] Now: Reconnect e2e test (turn 4)  │  ✓ Extend HomeView & MissionCard in ptyro-core   │
│   Goal: Re-anchor web scroll after reconnect  │  ✓ Parse TodoWrite / update_plan / update_steps  │
│   [██░░░] 2/5 · ↳ researcher (run), qa (done) │  ▸ Wire daemon live summarizer & activity x-ray  │
│                                               │  ○ Build TUI adaptive master-detail Dossier      │
│   walrus · ops / retry     claude sonnet · 31%│  ○ Build Web Dossier + inline approve/steer      │
│   [working] Running integration suite         │                                                  │
│   Goal: Exponential backoff for uploader      │ SUBAGENTS (1 running, 1 done)                    │
│                                               │  ● researcher — auditing web/src/home.ts (2m)    │
│ LEFT HANGING (1)                              │  ✓ diff-check — verified protocol backwards comp │
│   dotfiles · main / @root                     │                                                  │
│   [commit] 2 files uncommitted (+84 -12) · 3d │ ACTIVITY X-RAY  [All] Commands Files Attention(1)│
│                                               │  ● 14:52  Bash: cargo test --workspace (blocked) │
│ QUIET PROJECTS (2)                            │  ✓ 14:51  Edit: crates/ptyro-daemon/src/home.rs  │
│   blog    ▁▃······  left off: draft post · 9d │  ✗ 14:49  Bash: cargo test -p ptyro-core (fail)  │
│   infra             left off: tailscale  · 3w │                                                  │
├───────────────────────────────────────────────┴──────────────────────────────────────────────────┤
│ work/claude 5h 62% ↻2h10m · 7d 31% ↻3d   work/codex 5h 18% ↻4h05m   agy 5h 12% ↻3h40m            │
│ ⏎ attach  y/a/n answer  r steer  p peek  S refresh brief  [ ] x-ray filter  m view  Esc close    │
└──────────────────────────────────────────────────────────────────────────────────────────────────┘
```

*(On narrow terminals & mobile Web, the split collapses automatically to a single column; selecting a card opens its Dossier, matching `Orch.app`'s `AdaptiveSplit`.)*

### 6.2 Core Data Model Additions (`ptyro-core` + Protocol)

All state stays owned by `ptyro-daemon` and flows through `ptyro-protocol` so CLI, TUI, and Web stay in 100% parity:

- **`MissionCard`** (one per active/blocked/reviewing/hanging agent session; Quiet projects keep `HomeRow`):
  - Identity: `session_id`, `session_name`, `project_id`, `project_name`, `workspace`, `worktree_name`, `branch`, `machine`, `profile`, `agent`, `model`, `context_percent`, `diffstat` (`+N -M`, dirty/unpushed).
  - Urgency: `section`, `next` verb, `attention`, `since_ms`.
  - Living Context: `goal`, `summary`, `next_steps`, `steps: Vec<Step>` (merged native checklist + brief fallback), `brief_at_ms`, `brief_source` (`native` | `summarizer` | `raw`).
  - Live Telemetry: `subagents: Vec<SubagentInfo>` (`id`, `role`, `summary`, `running`, `started_ms`, `ended_ms`), `flags: Vec<MissionFlag>` (`collision(other_session, files)`, `spinning(reason)`, `risky_cmd(cmd)`, `goal_drifted`, `quota_high`), `since_seen` delta (`turns`, `files_changed`, `commits`, `subagents_done`).
- **`ActivityXRay`** (fetched on demand for the selected session in the Dossier, zero extra DB bloat—parsed from the live transcript tail):
  - `counts: { commands, reads, edits, failures, risky }`, `entries: Vec<ActivityStep>` (`at_ms`, `kind`, `command_or_path`, `failed`, `risky`, `duration_ms`, `output_tail`).
- **`Overwatch` (Wave 2):**
  - `StandupBrief` (on-return fleet narrative + ranked triage order, per profile).
  - `Request::FleetAsk { profile, question }` → streaming/structured read-only answer citing sessions & files.
  - `SecondOpinion` (`verdict: ready | caution | issues`, `reviewer_agent`, `bullets: Vec<String>`, `at_ms`, `head_sha`).

### 6.3 Settings Additions (`crates/ptyro-core/src/settings.rs`, TUI + Web Config Panels)

- `home.layout`: `"missions"` (default — Hybrid Active Missions + Quiet Projects) | `"projects"` (classic 1-row-per-project)
- `home.briefs`: `"auto"` (default — Smart Automatic) | `"on_demand"` | `"off"`
- `home.brief_quota_limit`: `85` (percent of 5h window above which auto-briefs pause)
- `home.brief_model.<agent>`: override fast model per agent (defaults: Claude `haiku`, Codex fast/mini, Antigravity `flash`)
- *(Wave 2)* `home.standup`: `"auto"` | `"on_demand"` | `"off"` (Return-from-Away Executive Standup)
- *(Wave 2)* `home.second_opinion_agent`: `"auto"` (cross-vendor default) or specific agent name

### 6.4 Two-Wave Delivery Roadmap

#### Wave 1 — Mission Control Core + X-Ray + Clean-Room Living Briefs
1. **Research & Spec Docs:** Update `RESEARCH.md` (I1 `willesq/orchestrator` agent management + new `R-` entries), `SPEC.md §26`, and `ROADMAP.md`.
2. **Layer 1 Plumbing (Daemon + Adapters + Transcript):**
   - Extract native step checklists (`TodoWrite`/`TaskCreate`/`TaskUpdate`, `update_plan`, `update_steps`).
   - Enrich `Signal::Child` / `SessionInfo.children` with role, prompt summary, and timestamps across Claude, Codex, and `agy`.
   - Build on-demand `ActivityXRay` transcript reader (pairing `tool_use` + `tool_result`, risky command flagging, failure counts, spin detection).
   - Add file-collision radar across sibling worktrees and per-session `last_human_seen_ms` deltas.
3. **Layer 2 Clean-Room Living Summarizer (Daemon):**
   - Profile-isolated headless runner (`claude -p --safe-mode --no-session-persistence --tools ""` + `codex` / `agy` fast equivalents) in an empty temp dir, head 8 KiB + recent tail + git diffstat + native checklist → structured JSON `MissionBrief`.
   - Smart Automatic scheduler (substantive turn end, on block, on return, manual refresh `S`), quota throttle, private-session skip, redacted persistence into `kb.db` via the single ingest path.
4. **Protocol + Core Ranking (`ptyro-core` / `ptyro-protocol`):**
   - Extend `HomeView` with `missions` + `quiet_projects` + `dossier` / `activity` RPCs, keeping backward compatibility.
5. **CLI + TUI + Web Parity + Settings:**
   - CLI: updated `ptyro home` (mission table + `ptyro home <session|project>` dossier + `--json`, `ptyro home --refresh`).
   - TUI: Adaptive Master-Detail Mission Control (Mission Cards with Project/Workspace/Branch/Agent/Model/Summary + live right-hand Dossier + Activity X-Ray filter tabs + inline `y/a/n`, quick-steer `r`, peek `p`, refresh `S`, group toggle `m`).
   - Web PWA: Matching responsive Master-Detail Mission Control (desktop split, phone single-column + dossier view), inline Allow/Deny + quick-steer reply, Activity X-Ray tabs.
   - Settings entries + `docs/parity.md` + `make test` / `make parity` coverage.

#### Wave 2 — Read-Only Fleet Chief-of-Staff (Overwatch)
1. **Return-from-Away Executive Standup:** Per-profile clean-room synthesis triggered when returning after >20m away (or on demand), shown at top of Home.
2. **"Ask Your Fleet" Bar:** Read-only cross-session Q&A over live `MissionCard`s, git diffs, and `kb.db` within the active profile — available in TUI Home, Web Home (great with dictation), and CLI (`ptyro ask "..."`).
3. **1-Key Cross-Vendor Second Opinion (`v`):** Dispatches a read-only reviewer on a different model family (nonce-guarded, bounded diff) and attaches a 3-bullet verdict directly to the Mission Card & Dossier.
4. *(Future / Wave 3 if desired)*: Cooperative MCP `mission_status` / Decision Cards, Propose-and-Approve multi-agent steering, and 1-key Fresh Handoff when context nears 85%+.
