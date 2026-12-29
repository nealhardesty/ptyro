<img src="logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# `--json` output

Every listing and query command takes `--json`. Its output is an interface: field names and types
change only with a note in the release. `crates/ptyro/tests/m5.rs` pins the main shapes with a
snapshot (`crates/ptyro/tests/snapshots/m5__cli-json.snap`); `make snapshots` accepts an intended
change. The others are described here and not pinned, and `ptyro COMMAND --help` says whether a
command takes `--json`.

Conventions:

- **Times** are milliseconds since the Unix epoch (`*_ms`).
- **Optional fields** are `null`, or missing where noted. New fields may be added at any time,
  so ignore the ones you don't know.
- **Ids:**
  - `id` is the full session id;
  - `handle` is the shortest unambiguous suffix at the time of the call;
  - `name` is what people type.
- **Pretty-printed vs. streaming:** `--json` prints one JSON document, usually pretty-printed. The exceptions
  are `events --json`, `events --follow`, `setup`, `install`, `update` and `machine update`, which
  print one compact JSON value per line (NDJSON).
- **Exit codes** don't change with `--json` ([the table](commands.md#exit-codes)).

## Sessions

### `ptyro ls --json` → `[Session]`; `ptyro status S --json` → `{session: Session, explain: [ExplainLine]}`

`Session`:

| Field | Type | Notes |
|---|---|---|
| `id`, `handle`, `name` | string | |
| `kind` | string | `shell`, `command`, `agent`, `script` |
| `argv` | [string] | what runs |
| `cwd`, `live_cwd` | string | `live_cwd`: reported by the shell (OSC 7) or probed |
| `state` | `{t, …}` | `t` is `starting`, `running`, `exited` (`code`, `signal`), `failed` (`error`) or `dormant` |
| `size` | `{cols, rows}` | |
| `pid` | number? | |
| `created_ms`, `ended_ms` | number, number? | |
| `viewers` | number | clients showing it |
| `controller` | string? | client id that sizes it |
| `title` | string? | what people read: its own (`--title`, `rename --title`), else its first prompt, else the window title |
| `window_title` | string? | the window title its program set |
| `foreground` | string? | foreground process name (argv[0] when the kernel's name is a version, like Claude's) |
| `profile` | string | fixed for its lifetime |
| `worktree`, `project`, `workspace` | string? | worktree id, project id, home workspace name |
| `agent` | string? | configured agent name |
| `script` | string? | `setup` or `run:<name>` for script sessions |
| `status` | Status? | the status engine's view (below) |
| `attention` | `{kind, text, since_ms}`? | set when it wants you; `kind` is `blocked`, `errored`, `done`, `idle`, `exited` or `notification` |
| `activity` | string? | `"Bash: cargo test"` |
| `progress` | `{state, percent}`? | OSC 9;4 / 7501 progress |
| `program_status` | `{state, app, at_ms, …}`? | the raw OSC 7501 report |
| `last_command_exit` | number? | shell integration (OSC 133 D) |
| `conversation` | string? | the agent's own conversation id (resume) |
| `children` | [`{id, kind, running}`] | subagents and teammates |
| `dangerous` | bool | started with permission-skipping arguments |
| `prompt_pending` | bool | a `--prompt` waits to be typed |
| `last_prompt_ms` | number? | when ptyro last typed a prompt into it |
| `turns` | number | completed turns: the agent's own turn ends, else working → idle/done (SPEC §9.3b) |
| `last_output_ms` | number? | when its screen last changed |
| `held` | bool, missing when false | its permission prompt is held for an exact answer from any client (M9.5) |
| `task` | string? | the first prompt typed into it, trimmed to 200 characters |
| `last_reply` | string? | the agent's last message once its turn ended, trimmed to 300 characters |
| `command` | `{text?, started_ms, ended_ms?, exit?}`? | a shell's running (no `ended_ms`) or last command, from the shell integration |
| `quick` | bool | its worktree's (or directory's) quick terminal (`ptyro shell`); only present when true |
| `inner_agent` | string? | the adapter of an agent started by hand in this shell, while it's in the foreground (its status is then read off its screen) |

`Status`: `{status, kind?, detail?, confidence, source, since_ms, progress?}`.
- `status` is `unknown`, `starting`, `working`, `blocked`, `idle`, `done` or `error`.
- `kind` is missing when it has no value. For `blocked` it is `permission`, `question` or `auth`;
  for `error` it is `rate_limit`, `auth`, ….
- `confidence` is `high`, `medium` or `low`.
- `source` is `process`, `hook`, `sidecar`, `osc7501`, `title`, `screen`, `notification`
  or `heuristic`.

`ExplainLine`: `{at_ms, source, signal, applied, reason}`.

`ls --all --json` returns history entries instead:
`{id, name, kind, argv, cwd, state, created_ms, ended_ms, current}`.

### `ptyro read S --json`

`{session, name, state, status?, turns, view, text}`.
- `view` is `screen` or `scrollback`.
- `state` is one word: the status, else `exited`, `dormant` or the process state.

### `ptyro wait … --json` and `ptyro send … --wait --json` → `[Outcome]`

`{session, name, reached, state, detail?, turns, matched?, waited_ms}`.
- `state` is the session's status where it ended up (`working`, `blocked`, `idle`, `done`,
  `error`, `dormant`, `exited`, …), or `removed`, `matched`, `stalled` or `timeout`.
- `matched` is the text the `--match` regex found.

### `ptyro events --json` (NDJSON, oldest first)

`{session, at_ms, kind, detail}`. The `kind` values and what each `detail` holds:

| `kind` | `detail` |
|---|---|
| `status` | `{from, to, kind, detail, source, confidence}` |
| `hook` | `{adapter, event, tool}` |
| `osc7501` | the report |
| `prompt` | `{chars}` |
| `reply` | `{chars}`: the agent's last message of a turn arrived (Claude `Stop`, Codex `notify`) |
| `answer` | `{decision}` |
| `process`, `rename`, `restart`, `resume` | |

### `ptyro events --follow` (NDJSON, live)

`{at_ms, event}`. `event` is a domain event tagged by `t`:
- sessions: `session_created`, `session_updated`, `session_exited`, `session_restarted` (each
  with `info: Session`) and `session_removed` (`id`);
- `controller_changed`, `bell`, `notification`, `notify`;
- projects and worktrees: `project_updated`/`removed`, `workspace_updated`/`removed`,
  `worktree_updated`/`removed`, `worktree_progress`;
- `alert` (a session wants you: `{session, session_name, at_ms, kind, title, body, workspace?, profile?}`; what a linked machine's daemon delivers), `usage_updated`, `config_reloaded`, `host_load` (`load`: the computer's load average, or null once `[ui] load` is off);
- `kb_updated` (`kinds`: the kinds of the items that changed, like `["session"]`): the
  knowledge base changed: something new can be found by `ptyro recall`, or something went
  (forgotten, expired);
- `kb_progress` (`root`: its id, `name`, `done`, `of`): a folder or project is being read into
  the knowledge base, this far (files and commits); the last one has `done` = `of`;
- `events_lost` (`count`): this stream fell behind and skipped events, so re-read state with
  `ls --json`.

## Agents

- `ptyro usage --json` → `[{profile, agent, windows: [{name, used_percent, resets_at_ms?}], cost_millis?, context_percent?, limited_until_ms?, at_ms}]`

## Home

Not pinned by a snapshot; new fields may be added.

- `ptyro home --json` → `{at_ms, rows, missions?, layout, briefs_mode, standup?, meters, away?, memory, trail?, at_start}`.
  - `rows`: `[{key, project?, name, workspace?, machine?, section, things, live, working, last_ms, week?}]`.
    `section` is `needs`, `hanging`, `working` or `quiet`; each of `things` is `{next, text, at_ms,
    session?, session_name?, worktree?, worktree_name?, item?, left?, key, stamp}`, and `next` says
    what to do (`answer`, `failed`, `review`, `look`, `asked`, `cut_off`, `planned`, `commit`,
    `push`, `stale`, `working`, `limit`, `open`, `left_off`, `nothing`).
  - `missions`: the Mission Cards. A card has `key`, `section`, `next`, `verb`, `text`, `at_ms`, where
    it is (`project_name`, `workspace?`, `worktree_name?`, `branch?`, `machine?`, `profile`), its
    session (`session_id?`, `session_name?`, `agent?`, `model?`, `context_percent?`, `turns`, `live`)
    and its brief (`goal`, `summary`, `steps?`, `next_steps?`, `brief_source`: `native`,
    `summarizer` or `raw`), `flags?`, `subagents?`, `since_seen?` and `second_opinion?`.
  - `meters`: `[{label, profile, agent, machine?, parts: [{text, level}], level, limited_until_ms?}]`;
    `away`: `{since_ms, back_ms, finished, failed, asked, commits}`; `memory`: `on`, `off` or `withheld`.
- `ptyro home SESSION --json` → `{mission, activity?}`: its card, and `{session, available, reason?,
  counts, entries: [{at_ms, kind, tool, title, detail, failed, risky, duration_ms?, output_tail?,
  subagent?}]}` (`kind` is `command`, `edit`, `read` or `tool`).
- `ptyro home --standup --json` → `{profile, at_ms, away_ms, headline, bullets, triage_order}`.
- `ptyro home SESSION --second-opinion --json` → `{verdict, reviewer_agent, reviewer_model?, bullets, head_sha?, at_ms}`
  (`verdict` is `ready`, `caution` or `issues`).
- `ptyro ask … --json` → `{profile, question, answer, cited_sessions, at_ms}`.

## Projects, workspaces, worktrees, profiles

- `ptyro project ls --json` → `[{id, slug, root, default_branch?, remote_url?, pin?, created_ms, last_used_ms?}]`
- `ptyro project show P --json` → `{project, worktrees, scripts}`
- `ptyro project config P --json` → `{config, origin: {"<dotted key>": "<file>"}, imported: [{tool, file, scripts, notes}]}`
- `ptyro ws ls --json` → `[{id, name, profile, notify, projects: [project id], created_ms}]`
- `ptyro wt ls --json`, `wt status W --json` → Worktree:
  - fields: `{id, project, project_slug, name, path, branch?, base?, is_root, state, locked, profile?, created_ms, last_used_ms?, removed_ms?, status?, title?}` (`title`: what it's for, for people to read);
  - `status` is `{head, branch, upstream?, ahead, behind, base_ahead, base_behind, staged, modified, untracked, conflicts, insertions, deletions, subject, unpushed?, pushed?, at_ms}`. `unpushed` (commits on no remote, for a branch with no upstream) and `pushed` (committed work, all of it pushed, nothing uncommitted) are missing when they do not apply (UX2.2).
- `ptyro wt new … --json` → `{info: Worktree, setup?: Session, agent?: Session, agent_pending, untrusted?, notes}`
- `ptyro gc --json` → `[{worktree: Worktree, reasons: [string]}]`
- `ptyro profile ls --json` → `[{name, label, color?, defined, isolate, dirs: {agent: path}, git_email?, matches: {remotes, paths}, vars}]`
- `ptyro profile env P --json` → `{VAR: value}` (secrets as `<secret:NAME>`)

## Checkpoints (M7)

- `ptyro checkpoint ls --json` → `[{n, session, at_ms, turn, sha, ref, head, files}]`.

## Remote (M9)

- `ptyro pair -n NAME --json` → `{device: DeviceInfo, url, expires_ms, ca, machine, warning, replaces, notes}`.
  `url` always has its port. `warning` is the plain-words warning when the default scope (`full`)
  was used, null when `--scope` was named; `replaces` is the `DeviceInfo` of the existing device
  of that name that opening the link replaces (null otherwise); `notes` are fixes for a `--url`
  whose port doesn't match; `machine` is the computer's short name. `url` carries a
  one-time pairing code in its fragment (`#pair=ptp_…`), not the token: the web app trades it
  for the token (`POST /api/pair` on the web app's server) once, before `expires_ms` (10 minutes).
  `device.pending` is true until then.
- `ptyro devices ls --json` → `[DeviceInfo]`: `{id, name, scope, created_ms, last_seen_ms?,
  last_via?, push, pending}`. `scope` is `read`, `approve`, `control` or `full`; `last_via` is
  the address it last connected from; `push` counts its Web Push subscriptions; `pending`: its
  pairing code hasn't been claimed yet.

- `ptyro web --json` (also `web on`, `web off`) → `{web: {wanted, up, pid, url, listen, access, port, ca_fingerprint, cert, cert_note, since_ms, restarts, last_exit, by_hand, log}, notes}`.
  `cert` is `tailscale`, `ptyro`, `own` or empty. `web on` exits 1 when the server isn't up.
- `ptyro machine ls --json` → `[MachineInfo]`, `machine add … --json` → one: `{name, transport,
  state, since_ms, version, calls_itself, workspaces, hidden, error, fix, added_ms}`. `transport` is
  `{t: "ssh", target}` or `{t: "token", url, fingerprint?}`; `state` is `connecting`, `online`,
  `offline` or `mismatch`.
- `ptyro machine pair --json` → `{code, expires_ms, notes}`.
- `ptyro machine update --json` → a line a machine: `{machine, session}` or `{machine, error}`.

## The knowledge base

Not pinned by the snapshot yet; new fields may be added.

- `ptyro recall … --json` → `[KbHit]`, best first: `{addr, item, idx, uri, kind, part,
  title?, heading?, snippet, at_ms, project?, workspace?, project_name?, workspace_name?,
  profile?, agent?, writer?, machine?, how, score}`. `addr` is what `kb show` takes
  (`k:7f3k/12`). `kind` is
  `session`, `note`, `doc`, `comment`, `code`, `path`, `commit` or `command`; `part`
  what the piece is (`card`, `user`, `assistant`, `tool`, `summary`…). In `snippet` each match
  stands between the characters U+0002 and U+0003. `project` and `workspace` are ids, the
  `_name`s what they are called now. `how` is `words`, `meaning` or `both`. A hit of a linked
  machine has `machine` (its name) and its `addr` under it (`laptop2:k:7f3k/12`); its ids and
  names are that machine's. The list is still only the hits: a machine that didn't answer is
  said on stderr.
- `ptyro kb show REF --json` → `{item: KbListed, chunks: [{seq, item, idx, kind, anchor?,
  heading?, text, meta?, at_ms}], at?, stale}`. `at`: the piece the address named; `stale`: it
  named one the item no longer has.
- `ptyro kb recent --json` → `[KbListed]`, newest first: `{addr, item: {id, uri, kind, title?,
  project?, workspace?, worktree?, branch?, profile?, agent?, model?, session?, writer, files,
  chunks, started_ms?, ended_ms?, ingested_ms?, origin, …}, project_name?, workspace_name?}`.
  `item.session` is the ptyro session it happened in. With `--machine`, each `addr` has the
  machine in front.
- `ptyro kb [status] --json` → `{enabled, sessions, retain_days, error?, path, notes, bytes,
  kinds: [{kind, items, chunks}], vectors, meaning?, roots, forgotten, queued, skipped: [{uri,
  why, at_ms}]}`. Answered when the knowledge base is off too (`enabled: false`). `notes` is
  the notes folder.
- `ptyro kb note … --json` → `{item: KbListed, path}`: the note's item (`item.kind` is `note`,
  `item.uri` is `note://<profile or _all>/<project or _global>/<name>`, `item.writer` is `user`
  or `agent`) and its file.
- `ptyro kb notes --json` → `[KbListed]`, newest first.
- `ptyro kb sync [ROOT…] --json` → `{notes, changed, removed, roots: [KbRootInfo]}`: how many
  notes the folder holds, how many were read again, how many that were kept are gone (all 0
  when roots were named), and the roots as they are after the read.
- `ptyro kb ls --json` → `[KbRootInfo]`: a root's `id`, `name`, `kind` (`project`, `folder`,
  `file`), `path`, `project?`, `project_name?`, `profile?` (absent: every profile's),
  `options` (`include`, `exclude`, `comments?`, `code?`, `commits?`, `once`), `head?` (the
  newest commit read), `state` (`ok`, `syncing`, `missing`, `error`), `error?` (why, or a note
  such as the 50,000-file cap), `added_ms`, `synced_ms?`, and `files`, `commits`, `chunks`,
  `progress?` (`[done, of]` while it is read or waits), `removing?`.
- `ptyro ingest PATH… --json` → `[{root: KbRootInfo, plan}]`, after the read. `plan`:
  `{existing, git, files, documents, sources, comments, code, commits, over?}`.
- `ptyro ingest --history --json` → `{found, known, old, new, places: [{agent, profile,
  dir, found, new}], reading}`.
- `ptyro kb place NAME PROFILE --json` → KbRootInfo.
- `ptyro kb rm ROOT --json` → `{name, items, chunks}`: what was dropped.
- `ptyro kb forget … --json` → `{items, chunks}`: what was deleted (`{"items": 0, "chunks": 0}`
  when `--query` found nothing). With `--session`: `{items, chunks, private: true}`.
- `ptyro uninstall --dry-run --json` has `kb_notes: {path, count, bytes, delete}` when there
  are notes (`delete`: `--delete-notes` was given; otherwise the folder stays).
- A `Session` (`ptyro ls --json`, `ptyro new --json`) has `private`: the knowledge base keeps
  nothing of it. `ptyro shells --json` rows have it too.

## Setup, config and the daemon

- `ptyro doctor --json`, `ptyro profile doctor --json` → `[{section, name, level, text}]`.
  `level` is `ok`, `note`, `warn` or `problem`; any `problem` makes the exit code 1.
- `ptyro about --json` → `{version, protocol, repository, issues, license, build: {commit?, date?, target}, exe?, system, places: [{name, path, exists}], daemon: {running, version?, protocol?, pid?, started_ms?, same?, fix?}, web?: {wanted, up, url?, text: [string]}, tools: [{name, kind, found, text}], report}`. `report` is the whole thing as text, for a bug report; `daemon.same` is `false`, with a `fix`, when the daemon is another version than this ptyro.
- `ptyro daemon status --json` → `{version, proto: {major, minor}, pid, started_ms, sessions, live_sessions, clients, socket, log_dir, generation, upgraded_ms, rolled_back, metrics, alt_digits}` (`alt_digits`: `[shell] alt_digits`, whether Alt-1…9 show the shells); `load: {avg: [1, 5, 15 minutes in hundredths], cpus}` while `[ui] load` is on; inside WSL also `wsl_hold: {holding, pid, since_ms, why_not, last_exit, restarts}` (whether the daemon keeps WSL running; `why_not` says why it doesn't)
  - `generation`: live upgrades since the daemon started; `upgraded_ms`: when the last one happened (or `null`); `rolled_back`: the last upgrade was refused by the new binary and rolled back.
  - `metrics`: `{rss_kib, open_fds, tasks_alive, loop_lag_ms_max, loop_lag_ms_p99, pty_readers, bytes_read, frames_sent, crashes, scrollback_bytes, sessions: [[name, bytes]]}`. Event-loop lag covers the last minute; the totals carry across upgrades.
- `ptyro daemon upgrade --json` → `{from, to, pid, sessions, rolled_back, ms}` once the new image answers (exit 1 if `rolled_back`).
- `ptyro config check --json` → `{path, exists, ok, notes, error?, retired: [{key, removed, why}]}`
  (`retired`: keys of a removed feature the file still sets; ignored, `config unset` removes one)
- `ptyro config show --json` → the effective configuration, defaults filled in.
- `ptyro config list --json` → `{problem, files: [{origin, path, exists}], settings: [Entry], maps:
  [{path, items}], bindings: [Binding]}`. `Entry` is `{key, setting, value, default, shown,
  default_shown, origin, changed, line, member}`; `Binding` is `{name, table, when, key, action,
  default, standing, mine, help, fixed}` (`standing`: `default`, `yours`, `changed` or `unbound`).
  Secrets show as `••••`.
- `ptyro config get KEY --json` → that setting's `Entry` (a key's `Binding`, a prompt's text).
- `ptyro config schema` → `{sections, settings, collections}`, always JSON: every setting with its
  kind, default and help (`--project`: `.ptyro.toml`'s).

## Agents and tools: setup, install, update, login

- `ptyro setup --dry-run --json`, `ptyro install … --dry-run --json` → `{platform, entries: [{id, name,
  kind, label, state, ticked, picked, needed_by, action?, moves?, blocked, doc}]}`. `state` is
  `missing`, `installed`, `outdated`, `other`, `too_old` or `unusable`, and beside it, as the state
  has them, are `version`, `path`, `latest`, `via`, `system`, `prefix`, `store`, `min` and `reason`;
  `action` is `{via, command, admin, update, after, moving?}`.
- Without `--dry-run`, and for `ptyro update --json`: a line an event, tagged `event`: `elevating`
  (`ids`), `started` (`id, name, command, admin`), `line` (`id, text`), `done` (`id, version`),
  `failed` (`id, error, fix, in_use?`), `skipped` and `blocked` (`id, reason, fix`), `logins` (`ids`)
  and last `finished` (`report: {done, failed, skipped, blocked, tools}`).
- `ptyro update --check --json` → `{outdated: [{id, name, program, version, latest, command, via?, admin,
  doc, path?, managed?, move_to?}], ignored: [id], failed: {id: why}, checked}`.
- `ptyro login --json` (only checks) → `[{id, name, state, command, check, note}]`. `state` is
  `logged_in`, `logged_out`, `unconfirmed` or `missing`; exit 1 when one is logged out.
- `ptyro uninstall --dry-run --json` → the plan; without `--dry-run`, with each step's result.

## Exit codes

The same with and without `--json`: the table is in [`commands.md`](commands.md#exit-codes).
