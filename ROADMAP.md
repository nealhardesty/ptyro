<img src="docs/logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# ptyro — Roadmap

This file is the source of truth for **what does not exist yet**. The design behind every item is in
`SPEC.md` (section references like §5.6 point there). When a task ships, tick it here, make sure
`SPEC.md` reflects reality, and make sure `README.md` tells users how to use it.

Conventions:

- Task IDs (`M1.4`) are stable; reference them in commits and PRs (`M1.4: query responder`).
- Every milestone has a **Done when** — a demo-able acceptance test. A milestone is not done until
  that demo works on Linux *and* macOS.
- `[ ]` todo · `[~]` in progress · `[x]` done · `[-]` dropped · `(spike)` = experiment whose result is written back
  into SPEC §20 / §21 before dependent work starts.
- **The CLI, the TUI and the web are all first class** (SPEC §1.3): a task is done when it
  works completely in all three, and its **Done when** demo runs in the TUI. The CLI and the TUI
  are always in parity; the web part lands in the same change, and a missing one is a defect.
- Estimates are rough focused-effort sizes: **S** ≤ 1 day, **M** 2–4 days, **L** 1–2 weeks.

## Overview

| Milestone | Theme | Outcome |
|---|---|---|
| **M0** | Foundations & spikes | Repo skeleton, CI, and the risky assumptions proven |
| **M1** | One session, rock solid | Daemon + PTY + emulator + attach/detach for a single Claude session |
| **M2** | Multiplexer core | Many sessions, TUI shell, scrollback/copy, splits, config |
| **M3** | Projects & worktrees | The workspace model: projects, safe worktrees, scripts, ports, per-workspace profiles (accounts) |
| **M4** | Agent intelligence | Adapters for Claude/Codex/Gemini/OpenCode, status engine, attention, notifications, resume |
| **M5** | Scriptable control plane | CLI/API parity, `--json`, `wait`/`send`/`events`, onboarding, doctor |
| **M6** | Review & ship | Diff inspector, comments → agent, commit/PR/checks via `gh`, integrate (done; removed 2026-11-17 except pair mode and starting from an issue or a PR) |
| **M7** | Orchestration | Fan-out & compare, recipes, gates, `ptyro mcp` for lead agents (done; removed 2026-11-17 except checkpoints) |
| **M8** | Hardening | Live upgrade, recorder/replay, perf, fuzzing, crash safety |
| **M9** | Remote | SSH remote TUI, WebSocket server, PWA/phone client, remote approvals |
| **M10** | Structured sessions | ACP / stream-json / app-server sessions with a native chat view (done; removed as a session kind 2026-11-17, and entirely with chats 2026-12-08: CHAT8) |
| **M11** | Change sets | One coordinated change across several repos: lead + member agents, contract, integration overlay, set checkpoints, merge train (done; removed 2026-11-17) |
| **H1** | Hardening review | ~120 findings of a full code review fixed (security, crashes, correctness, build) (done) |
| **UX1** | Out of the box | From `cd repo && ptyro` to a shipped, cleaned-up worktree by keys alone; sidebar rows that say what's going on (done) |
| **WEB1** | Web parity | The web client does what the CLI and TUI do, and the parity check covers it (done) |
| **CFG1** | One configuration panel | Every option editable in the TUI, on the web and with `ptyro config set`, from one schema; new options must join it (done) |
| **NOTE1** | The scratchpad | One persistent notepad file for everywhere: a key opens it, `PTYRO_SCRATCHPAD` finds it, items become tasks, the web edits it (done; removed 2026-11-17) |
| **UX2** | Found in use | Small things the owner's own scratchpad caught while using ptyro: an About screen, a sidebar that shows a pushed worktree as done (done) |
| **UX3** | Daily flow | Full-sized panels and splits only on request (you choose what fills one: a clone, a shell, any session; the split something new covers is kept), quick new (`C-n`, the worktree's agent; removed 2026-11-17 by mistake, back 2026-11-18), created means shown, `!` a new shell and the quick terminal a worktree's, usage limits in About, and what the pare-down cut by accident back (squash-merged and kept worktrees in clean-up, push after pairing again, the palette's themes; done) |
| **H2** | Second hardening review | A review of the whole codebase by nine independent readers: ~150 findings verified and fixed; locks, the release pipeline and uninstall done; the rest listed here |
| **MM1** | Many machines | Every laptop's agents from one place: other machines' workspaces beside yours in one sidebar, one CLI and one phone app (done 2026-12-18; MM1.D's machine scope is the owner's to decide) |
| **CHAT** | Chat | A quick, general chat on your registered agents: many chats, forks and threads, recent chats in the sidebar and a full searchable history (keyword, then smart), web search out of the box, in every workspace including linked machines' (built 2026-10-29 to 2026-10-30; removed 2026-12-08 by the owner, rarely used: CHAT8) |
| **AGY** | Antigravity, first class | Google's `agy` built in again beside Claude Code and Codex: setup, install, sign-in, updates, launch and resume, status, answers, the knowledge base's tools, transcripts, usage meters and doctor, from a live 1.5.26 (done 2026-12-08) |
| **WIN** | Windows and PowerShell | pwsh sessions as good as bash everywhere; WSL2 checked, bridged and doctored (done). `ptyro.exe` in Windows Terminal and the native daemon on ConPTY were built, then removed 2026-11-18 (owner): on Windows, ptyro runs inside WSL2 (RESEARCH DD3) |
| **SH** | Shells | tmux's windows in ptyro: every workspace gets a SHELLS section of numbered terminals for any command, made with `C-q C-c` and reached with `Alt-1…9`, the numbers stay put, and long commands say when they end (built 2026-11-04) |
| **WEB2** | Real typing on the web | Letters as you type them (also mid-composition), dictation as one paste, the terminal takes the keys, every key exactly once across reconnects, predicted echo on a slow link (done 2026-11-19) |
| **KB** | Knowledge base | One memory for you and your agents: agent sessions, projects' documents, comments, file names and commits, notes and shell commands (what they print only where you ask for it), searched by words and meaning from the CLI, the TUI's Library and the web, and by agents through three tools; `ptyro ingest folder/`; no model call at ingest; pointers offered at a prompt where you switch that on (decided 2026-11-19; the code of every task KB0 to KB5 is built, 2026-11-20, and reviewed, PR #121; open: three things were not run, and the box of KB1 stays unticked for them: a real agent inside the TUI (step 1 of the "Done when" with the real Claude and Codex; KB0.3's flags in an interactive Claude session were run 2026-12-18), the golden set with the real embedding model (KB1.6's `make kb-eval-real`: the model was not on the machine), and anything on Linux by hand (CI runs the tests there); SPEC §25) |
| **HOME** | Home | One look at everything, ranked: what needs you, what was left hanging, what is being worked on and what is quiet, a row a project, with where each was left off (from the knowledge base) and every profile's usage; where a bare `ptyro` and the web app open (done 2026-11-23; the owner's hand check closed 2026-12-18) |
| **HOME2** | Home Mission Control | Solve multi-agent context switching: Hybrid Home (active agent Mission Cards with project, workspace, worktree/branch, agent/model, summary on top; quiet projects below), Adaptive Master-Detail Mission Dossier, zero-token X-Ray (native checklists, subagent trees, honest Activity X-Ray, file-collision radar, spin warnings, "since you last looked"), Smart Automatic Clean-Room Living Mission Briefs (Wave 1), and Read-Only Fleet Chief-of-Staff Overwatch (Return-from-Away Standup, "Ask Your Fleet", 1-key Cross-Vendor Second Opinion; Wave 2) (decided and built 2026-12-10; SPEC §26.11–§26.17) |
| **TABS** | Machine and profile tabs | A strip of tabs over the sidebar, one per machine and profile in use (and `all`), each with what needs you; the sidebar lists the chosen tab's workspaces and the sessions running as its profile; in the TUI, the web and `ptyro ls` (done 2026-11-25) |
| **ASB** | An agent's scrollback | `C-q [` on a full-screen agent (Claude Code, Codex, agy) scrolls back through its conversation, read from its transcript with each tool's output, above the live screen; the same in the web's scrollback and `ptyro read --scrollback` (done 2026-12-11) |
| **KB6** | Repositories, placement and the Library's lens | The Library opens on the profile you are in and switches with one key; a GitHub account's repositories are read, and one is cloned as a project in a step; a checkout is read on its default branch only; an unplaced project is held; files dated by their last commit; a large removal waits (decided and built 2026-12-14) |
| **Backlog** | Later / maybe | Editor, tasks, jj, libghostty, relay, … |

Critical path: **M0 → M1 → M2 → M3 → M4** gives a daily-driver. M5 can interleave with M3/M4.
M6–M10 are largely independent of each other after M5. M11 builds on M6 (PRs) and M7 (runs,
mailbox, `ptyro mcp`); its experiment M11.0 can run as soon as M5 exists. UX1, the owner's top
priority from 2026-10-22, is done (2026-10-23), and so is WEB1 (2026-10-24).

---

## M0 — Foundations & spikes

Goal: de-risk the hard parts before writing the real thing. The spikes lived in `spikes/` and were
promoted into the M1 crates (the `pty-pane` spike became `ptyro-term`, `ptyro-pty` and `ptyro-headless`).

- [x] **M0.1** Cargo workspace skeleton per SPEC §3.3; `rust-toolchain.toml`; shared lints
      (`clippy::pedantic` selectively, `unsafe_code = "deny"` except `ptyro-pty`); `cargo deny`
      config; `LICENSE` (MIT, §21.1) exists, add `license = "MIT"` to each crate. **S**
      *Done 2026-10-20:* 12 crates (stubs except `ptyro --version`), toolchain 1.99.1, `clippy::all`
      (pedantic deferred until there is real code to tune it on), `deny.toml` green, root `Makefile`.
- [~] **M0.2 (spike)** *PTY → alacritty_terminal → ratatui* pipeline: spawn `claude` in a
      `pty-process` PTY, feed `alacritty_terminal`, paint a ratatui pane, forward keys via
      `terminput`. Evaluate: rendering fidelity (Claude, nvim, htop), resize/reflow, kitty keyboard
      (Shift+Enter in Claude), synchronized output, latency feel. Record findings in SPEC §20. **M**
      *[~] 2026-10-20:* the spike worked headless on Linux with Claude, Codex, Gemini, vim
      and htop (docs/compat.md), and with its own TUI dogfooded inside the emulator; findings are in
      SPEC §5.6 and §20.5. **Left:** a human checks how it feels in real terminals
      (now with the real product: `make try CMD=claude`), plus macOS.
- [x] **M0.3 (spike)** Claude hook injection: verify `--plugin-dir` with a generated plugin
      `hooks/hooks.json` is additive to user hooks; compare `--settings` inline hooks merge
      behaviour. Capture real payloads of `SessionStart`, `UserPromptSubmit`, `PermissionRequest`,
      `Notification`, `Stop`, `StopFailure`, `SessionEnd` as fixtures. **S**
      *Done 2026-10-20:* both mechanisms are additive, `--plugin-dir` chosen (SPEC §8.2).
      `--session-id` and resume verified. Fixtures are in `crates/ptyro-agents/tests/fixtures/claude-2.1.304/hooks/`;
      `StopFailure` is not captured yet (it needs a real API failure).
- [x] **M0.4 (spike)** Codex hook/notify injection without touching `~/.codex`: try `-c` inline
      hooks, `--profile` layer, `CODEX_HOME` overlay (+ `auth.json` symlink); confirm hook trust
      behaviour; capture payload fixtures; determine graceful-quit sequence. **S**
      *Done 2026-10-20:* inline `-c` hooks plus inline `hooks.state` trust hashes, which ptyro
      computes (verified bit-for-bit), and `-c projects={…}` to skip the worktree trust dialog
      (SPEC §8.4). `SessionStart`/`UserPromptSubmit` captured. **Follow-up M0.4b:** capture
      `Stop`/`PermissionRequest`/`notify` after `codex login`.
- [x] **M0.5 (spike)** Gemini hook injection via `GEMINI_CLI_SYSTEM_SETTINGS_PATH` merge file;
      confirm `--session-id` + `--resume <uuid>`; capture title strings for Ready/Action
      Required/Working. **S** *Done 2026-10-20:* the system-settings route is impossible (needs
      root-owned dirs); an opt-in linked **extension** works instead (SPEC §8.5). `--session-id`
      verified via hooks; `GEMINI_CLI_HOME` verified. **Follow-up M0.5b:** turn hooks and the
      Action Required/Working titles, once a working API key or Google login is available.
- [x] **M0.6 (spike)** OSC 7501: implement probe reply in the M0.2 spike; confirm Claude reports
      `working/blocked/idle` with `kind`; measure latency vs hooks; confirm ordering rule (7501
      reply before DA1). **S** *Done 2026-10-20:* every state seen; 7501 runs 50–80 ms ahead of
      hooks. This led to a status-fusion fix: most recent wins among high-confidence sources
      (SPEC §9.2).
- [x] **M0.7** CI: GitHub Actions matrix (ubuntu-latest, macos-latest): fmt, clippy, test, deny;
      cache; nightly-free. **S** *Written* (`.github/workflows/ci.yml` → `make check` + cargo-deny).
      *Done 2026-10-23:* `ci` runs green on master on both platforms.
- [x] **M0.8** `docs/compat.md` skeleton (the manual compatibility matrix from SPEC §18.2) and
      `docs/fixtures.md` (how to record `.ptylog` fixtures). **S**
- [x] **M0.9** Decide §21.1 (license: MIT) and §21.2 (prefix: `Ctrl-Space`, configurable; changed to `Ctrl-Q` plus `Ctrl-Space` on 2026-10-22) with the owner. **S**
- [x] **M0.10 (spike, deferred to M3 by the owner)** Multi-account isolation (SPEC §10.10), for each installed agent with two
      real logins side by side on Linux *and* macOS:
      - does the isolation variable (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`, `GEMINI_CLI_HOME`) fully
        separate auth, settings and conversation storage?
      - macOS Keychain entry naming for Claude, and Codex keyring storage: are they per-dir?
      - does Claude's `.claude.json` move into the dir?
      - does ptyro's hook injection (M0.3/M0.4) still work in a non-default dir?
      - which command reports the logged-in account?
      Record the results in SPEC §20. **S**
  **Closed 2026-12-18 (owner):** the profiles it led to are built and checked on Claude (M4.3); the two-real-logins check on each OS is left to everyday use.

**Done when:** the M0.2 spike runs Claude Code interactively inside a ratatui pane well enough to
complete a real task, and spike results for M0.3–M0.6 and M0.10 are written into SPEC §20 with "verified" tags.

---

## M1 — One session, rock solid

Goal: the core loop of a tmux replacement, for exactly one session, with no shortcuts that would
have to be undone later.

**ptyro-pty**
- [x] **M1.1** Spawn with env policy (SPEC §5.1 table, strip `TMUX` & friends), own process group,
      resize, signal-group, wait for exit with status. Unit tests with `/bin/sh -c`. **M**
      *Done:* `ptyro-pty`; env policy also strips parent-Claude markers, `COLUMNS`/`LINES`; tests cover size, env, group kill.
- [x] **M1.2** Foreground-process + cwd probes (Linux `/proc`, macOS `libproc`). **S**
      *Done:* Linux `/proc`, macOS `libproc` (type-checked for aarch64-apple-darwin; runtime-tested on Linux only).

**ptyro-term**
- [x] **M1.3** `Emulator` trait + `AlacrittyEmulator` (feed, resize with reflow, damage, rows,
      cursor, modes, title, drain replies/events). **M**
      *Done:* `snapshot()` for live upgrade is deferred to M8.1.
- [x] **M1.4** Query responder (SPEC §5.6 table) incl. OSC 7501 probe reply and ordering rule. **M**
      *Done:* VT220 DA1, XTVERSION, `CSI 16 t`, XTGETTCAP (TN/Co/RGB), OSC 10/11 with the viewer's real colours.
      Port the spike's sniffer-before-emulator ordering. Add what alacritty lacks (XTVERSION,
      `CSI 16 t`, XTGETTCAP) and override its VT102 DA1 reply.
- [x] **M1.5** Side-channel sniffer: OSC 7501 reports, OSC 9/777/99, OSC 0/2, OSC 7, OSC 133,
      OSC 52, OSC 9;4, BEL — with length caps. Fuzz target. **M**
      *Done:* plus OSC 7 cwd, OSC 133 marks, OSC 9;4 progress (distinguished from OSC 9 notifications). "Fuzz target" is a proptest never-panic test; a `cargo fuzz` target can follow.
- [x] **M1.6** Row-version table + `ScreenFrame` builder (keyframe & delta, style table, wide runs). **M**
      *Done:* content-hashed row versions; property test (20k cases) proves deltas == keyframes.
- [x] **M1.7** Input encoding: keys (xterm + kitty flags + DECCKM/DECKPAM), mouse (SGR/UTF-8/X10
      per mode), bracketed paste with `ESC[201~` stripping, focus events. Table tests. **M**
      *Done:* kitty flags by name, DECCKM, SGR + X10 mouse, paste defence, focus. Not yet: DECKPAM keypad, UTF-8 (1005) mouse.
- [x] **M1.8** Golden-test harness: `.ptylog` fixtures → screen snapshots (`insta`). First fixtures:
      Claude startup, Claude permission prompt, nvim open file, htop, `ls --color`. **M**
      *Done:* fixtures for Claude (fullscreen main screen, permission dialog), Codex, vim, `ls --color`; chunking-independence check. htop skipped (its screen lists your processes).

**ptyro-protocol / ptyro-client**
- [x] **M1.9** Framing + msgpack/json codec, `Hello/Welcome/Reject` handshake, request/response
      correlation, push messages; round-trip tests. **M**
      *Done:* frames self-identify msgpack vs JSON; forward-compatible decoding tested.
- [x] **M1.10** Async client library: connect (with auto-spawn of the daemon and ready-pipe),
      request helpers, frame stream, reconnect with backoff. **M**
      *Done:* readiness by polling the socket instead of a ready pipe (SPEC §4.1); reconnect with backoff lives in the TUI.

**ptyro-daemon**
- [x] **M1.11** Daemon bootstrap: paths (§14.1, `PTYRO_HOME`), lock file, stale-socket probe,
      `0700`/`0600` perms, peer-uid check, `sun_path` length check, logging to file. **M**
      *Done:* also refuses a socket dir owned by another uid; `/tmp` fallback for long paths.
- [x] **M1.12** Session actor: PTY read loop always draining into the emulator, replies written
      back, frame-ready notifications via `watch`. **M**
      *Done.*
- [x] **M1.13** Client hub: subscriptions, per-client pacing (tick + one-unacked-frame), controller
      tracking, sizing policy (§5.8), sync-output holding. **M**
      *Done:* sync-output holding comes free from alacritty's processor (frames never show half a 2026 batch).
- [x] **M1.14** `daemon start|stop|status`, SIGTERM handling, graceful child shutdown (§4.4). **S**
      *Done:* SIGTERM stops sessions gracefully until hibernation exists (M4.12).

**ptyro (binary) / ptyro-tui (minimal)**
- [x] **M1.15** `ptyro new -- <cmd>` (single session), `ptyro attach`, `ptyro attach --raw`,
      `ptyro ls`, `ptyro kill`. **M**
      *Done:* plus `rm`, `rename`, `read`, `send`.
- [x] **M1.16** Minimal TUI: one full-screen pane + status line, prefix key, `prefix d` detach,
      outer-terminal setup/teardown (alt screen, raw mode, kitty enhancement push/pop, mouse,
      bracketed paste, focus reporting) with panic-safe restore. Query the outer terminal's real
      OSC 10/11 colours at start and pass them to the daemon; Codex and Gemini theme from them. **M**
      *Done:* prefix fixed at Ctrl-Space until the key-map engine (M2.5) reads config; OSC 52 forwarding, bell, cursor shape, reconnect.
- [x] **M1.17** Testkit v0: temp daemon harness + `ptyro-fake-agent` (prints colours, alt screen,
      asks a fake y/n prompt, emits OSC 7501). Integration test: spawn → attach → type → detach →
      reattach → screen identical. **M**
      *Done:* `crates/ptyro/tests/e2e.rs`, 12 tests (screen restore, responder, status, env, SIGPIPE, slow client, sizing, addressing, protocol reject, single instance + stale socket, CLI exit codes, SIGTERM, side channels).

*Status 2026-10-20:* every task is done. The demo is automated: attach, type, detach, then reattach
from another terminal at another size with the screen restored, run via `ptyro-headless` and
`e2e.rs`. **Left for the owner:** the same by hand in real terminals, plus macOS CI.

**Done when:** `ptyro new -- claude` starts Claude; you use it normally (incl. Shift+Enter, paste,
resize); `prefix d` detaches; close the terminal; from a *different* terminal emulator,
`ptyro attach` restores the exact screen instantly and Claude never noticed. Same for `nvim` and
`htop`. The fake-agent integration test passes in CI on both OSes.

---

## M2 — Multiplexer core

Goal: a multi-session terminal workspace you could already use instead of tmux for agent work.

- [x] **M2.1** Session registry & addressing (§2.3): ULIDs, short handles, friendly corvid names,
      `@last`, `@focused`, multi-target selectors. **M**
      *Done:* `@focused`, `@all/@live/@exited`, `@working/@blocked/…`, globs, `,` unions; CLI multi-target via `Resolve`. Project-qualified names, `@attention` and `@run:` come with M3, M4 and M7.
- [x] **M2.2** Store v1 (rusqlite + migrations, store actor): sessions, session events, kv. **M**
      *Done:* `ptyro-store` (session, session_event, kv), orphan sessions from earlier runs closed, retention pruning, `ls --all`. The daemon degrades gracefully without the database.
- [x] **M2.3** Config loader: user `config.toml`, validation with precise errors, hot reload,
      `ptyro config path|edit|check|show`. **M**
      *Done:* `[ui] [daemon] [keys] [themes.*]`, precise errors, reserved future sections accepted, directory watch with live reload in daemon and TUI, `config path|check|show|edit`.
- [x] **M2.4** TUI shell: sidebar (sessions list for now), pane header, status bar, focus model
      (terminal vs navigation mode), help overlay generated from the key map. **L**
      *Done:* sidebar, pane headers, status bar with mode badges and clock, sidebar/pane focus, help generated from the live key map (filterable).
- [x] **M2.5** Key map engine: prefix, after-prefix bindings, `global:` bindings, config
      overrides, `prefix prefix` literal. **M**
      *Done:* prefix/global/nav tables, overrides and unbinding, a configurable prefix, prefix-prefix literal; the prefix also escapes any overlay.
- [x] **M2.6** Command palette (`:` / `Ctrl-p`) with fuzzy search (`nucleo`) over all commands. **M**
      *Done:* nucleo-matcher palette: actions (with their keys), sessions and themes.
- [x] **M2.7** Session switching: `j/k`, `1-9`, `/` fuzzy finder, `Tab`. **S**
      *Done*, plus `` ` `` for the previous session in the pane.
- [x] **M2.8** Scrollback: `ReadScrollback` ranges, client cache, mouse wheel, `scrollback_epoch`. **M**
      *Done, design changed:* frozen `ScrollbackDoc` snapshots instead of ranges + epoch (SPEC §5.4); mouse wheel enters copy mode; `read --scrollback`.
- [x] **M2.9** Copy mode: vi motions, search, selection, yank via OSC 52 to the outer terminal
      (tmux-passthrough aware), prompt jumps via OSC 133. **L**
      *Done:* vi motions with counts, words, `/ ? n N` smartcase search, char/line/block selection, `y`/`Y`, OSC 52 (tmux-wrapped), paste buffer (`prefix ]`), prompt jumps `[ ]` via in-grid hyperlink marks (SPEC §5.7), mouse-drag selection.
- [x] **M2.10** Splits: two-to-four panes in the main area (h/v), focus movement, zoom,
      drag-resize; layout saved per workspace view. **L**
      *Done:* up to four panes, `v`/`s` with a picker, `h/l` and Shift-arrows, `z`, `c`, keyboard and drag resize, view persisted in the store.
- [x] **M2.11** Shell sessions (`kind = shell`), command sessions, `ptyro shell-init` snippets for
      OSC 7/133. **M**
      *Done:* shell (`$SHELL -l`) and command sessions; `shell-init bash|zsh|fish` (OSC 7 + 133, inert outside ptyro).
- [x] **M2.12** Exited/dormant session presentation: final screen greyed, exit code, `restart`. **S**
      *Done:* greyed final screen, exit banner, ⏎ or `prefix C-r` restarts in place (same id), `x` removes. Dormant arrives with M4.
- [x] **M2.13** Multiple simultaneous clients: view-only, controller handover, letterbox/crop with
      size badge (§5.8). **M**
      *Done:* `attach --view-only`, take-control (`=`), crop with badge and auto-pan to the cursor.
- [x] **M2.14** Themes: `ptyro-dark`, `ptyro-light`, `high-contrast`; `NO_COLOR`; colour
      downsampling for 256/16-colour outer terminals. **S**
      *Done:* three built-in themes plus user themes, `NO_COLOR`, truecolor/256/16 downsampling of chrome and content, `theme.next` and palette switching.
- [x] **M2.15** Mouse: click-to-focus, wheel scroll, split-border drag, passthrough when the child
      grabbed the mouse. **M**
      *Done:* click-to-focus (sidebar and panes), wheel, divider drag, drag-select, passthrough to mouse-reporting programs.

*Status 2026-10-20:* every task is done. `crates/ptyro/tests/m2.rs` drives the real TUI inside the
headless emulator: splits restored on reattach, copy-mode search and yank and paste, palette,
finder, sidebar, restart, view-only, custom prefix. The daemon side is tested too: selectors,
restart, scrollback documents with prompt marks, views and history across a daemon restart, and
config reload with errors. **Left for the owner:** the demo by hand with real agents (Codex needs
`codex login`), and macOS CI.

**Done when:** you can run 5+ sessions (2 Claude, 1 Codex, nvim, a shell) in one TUI, switch with
keys and the palette, split two side by side, scroll and copy from scrollback, attach a second
terminal as a viewer, detach, and reattach later with layout intact.

---

## M3 — Projects, workspaces & worktrees

Goal: the core workflow — "new idea → new isolated worktree with an agent in it" in two keystrokes,
with zero risk of losing work.

- [x] **M3.1** Store v2: workspace, project, workspace_project, worktree, trust tables, incl.
      profile/notify columns (§14.2). **S**
      *Done:* migration 2 (workspace, project, workspace_project, worktree with a partial unique name index, trust; session gains profile/worktree/project/workspace/agent/script/launch). An in-memory `Registry` writes through, so the store stays optional.
- [x] **M3.2** Projects: `project add|ls|rm|show`, default branch & remote detection, discovery
      scan of `discover.roots` with cache. **M**
      *Done:* `project add|ls|rm|show|config|discover`. The main checkout is found from inside linked worktrees; default branch from `origin/HEAD`; scan of `discover.roots`, cached for an hour; TUI `project.add` picker.
- [x] **M3.3** Workspaces: default `main`, `ws new|ls|rm|rename|add|remove`, saved views,
      workspace switcher in TUI. **M**
      *Done:* `main` always exists; `ws ls|new|set|rm|rename|add|remove`; views saved per workspace with the last one remembered; `C-q w` switcher.
- [x] **M3.4** `ptyro-git`: worktree add (fetch base, new/existing branch, `pull/<n>/head`), lock
      while running, ptyro marker file, `worktree list --porcelain` reconciliation, symlink refusal. **L**
      *Done:* `ptyro-git` (the git CLI, `GIT_OPTIONAL_LOCKS=0`): fetch the base (non-fatal offline), new/existing/remote branch, `pull/N/head`, `--no-track`; lock while sessions run; `ptyro.json` marker; reconciliation (missing, re-adopted); symlink refusal on ptyro-owned path parts.
- [x] **M3.5** Worktree removal safety matrix (§10.8): running sessions, uncommitted, untracked,
      unpushed, stashes; branch keep/delete rules; precise refusal reports. Exhaustive tests. **M**
      *Done:* refuses on running sessions, uncommitted, untracked, unpushed-and-unmerged commits and stashes, with a precise report. `--force` asks; the branch is deleted only if merged or identical to its upstream. Covered by unit tests against real repos plus e2e and TUI tests.
- [x] **M3.6** `.worktreeinclude` (gitignore semantics, matched-and-ignored), `worktree.copy`,
      `worktree.share` with CoW clone / symlink / copy fallbacks. **M**
      *Done:* matching is done by git itself (`ls-files --others --ignored --exclude`, `check-ignore`); `share` clones with CoW, falling back to symlink or copy, and excludes the shared entry so a symlink never counts as untracked work.
- [x] **M3.7** Project config `.ptyro.toml` + `.ptyro.local.toml` layering; agent-executable
      restriction (§13.1). **M**
      *Done:* `.ptyro.toml` deep-merged with `.ptyro.local.toml` (main checkout and worktree); `[agents]`, `[profiles]`, `[ui]`, `[daemon]` and `[keys]` in a repository are errors that name the rule.
- [x] **M3.8** Script runner: setup/run/archive in `script` sessions, process-group stop,
      `run_mode = exclusive`, `after_turn` hook point (wired in M4). **M**
      *Done:* setup/run/archive/after_turn in read-only `script` sessions (`<wt>.<script>`), stopped with TERM then KILL after 5 s; `run_mode = exclusive`; `start_agents = after_setup`; `after_turn` runs via `wt run W after_turn` (automatic in M4).
- [x] **M3.9** Trust flow: fingerprint of `[scripts]`, TUI dialog showing exact script text, CLI
      `project trust`, re-prompt on change. **M**
      *Done:* SHA-256 of the merged `[scripts]`; the TUI dialog shows the full text *before* creating the worktree; `project trust [--yes]`; any change asks again.
- [x] **M3.10** Port blocks (§10.7) + listening-port detection per session shown in sidebar. **M**
      *Done:* first-fit blocks, bind-tested; a listening-port scan every 3 s over each session's process tree (`/proc` on Linux, `lsof` on macOS), shown in the sidebar, header and `ls`.
- [x] **M3.11** Env injection for worktree sessions/scripts (§10.6) incl. optional Conductor
      aliases. **S**
      *Done:* `PTYRO_PROJECT/ROOT_PATH/WORKTREE_PATH/WORKTREE_NAME/BRANCH/PORT/PORT_COUNT`, `[compat] conductor_env`; inherited copies are stripped.
- [x] **M3.12** Sidebar becomes the full tree: workspace → project → worktree → sessions, with
      branch, diffstat, dirty marker, ports. Live repo status via `notify` (debounced). **L**
      *Done:* the tree with folding, branch, `+/−`, dirty marker, state and ports; `notify` per worktree (500 ms) plus 10 s/60 s refresh; pinned profile badges.
- [x] **M3.13** New-session / new-worktree wizard (`n`, `N`), fast path `n ⏎ ⏎`. **M**
      *Done:* `n` (agent, then target; `n ⏎ ⏎` = default agent in a new worktree), `N` (name, then agent). The profile is shown with its reason; the pane follows the agent once setup ends.
- [x] **M3.14** `wt open` editors (§13.2), `nvim` "inside" mode opens as a ptyro session. **S**
      *Done:* `[editors]` plus built-ins (nvim/vim/hx inside, code/zed/cursor outside); `wt open`, `C-q o`.
      Later (2026-11-02): only installed editors are offered (macOS apps count), plus the file manager (`finder`/`files`/`explorer`), the installed terminal apps (macOS and Linux; a window there), and `shell` (`!` in the picker).
- [x] **M3.15** `ptyro gc` (stale worktrees report, interactive cleanup). **S**
      *Done:* `gc [--dry-run]`: gone, merged, unused for `stale_days`; asks for each, never forces.
- [x] **M3.16** Branch name templates + optional auto-rename-from-first-prompt (`wt rename-branch`). **S**
      *Done:* `{name} {user} {date} {slug}` (`{issue}` empty until issues exist); `wt rename-branch` refuses once pushed and can name the branch after the first commit. Naming from the first *prompt* waits for prompt delivery (M4).
- [x] **M3.17** Profiles core (§10.10): `[profiles.*]` schema (user config only), resolution order,
      env construction (managed-var scrub always, credential scrub when isolated; `default` isolated
      once any profile exists), `PTYRO_PROFILE`,
      `agent@profile` syntax, managed dirs under `data/profiles/`. Resume bound to the profile.
      Table-driven tests for every spawn path (TUI, CLI, resume, scripts, MCP). **M**
      *Done:* the schema, resolution order, env construction (`ptyro-agents::profile`), `PTYRO_PROFILE`, `agent@profile`, managed dirs. Restart is bound to its profile. Table-driven tests plus e2e for the CLI, TUI, restart and script paths; MCP arrives in M7.
- [x] **M3.18** Profile secrets: `{ command = [...] }` resolution per spawn, memory-only TTL cache,
      `<secret:NAME>` in the DB, redaction in logs, `profile env` and protocol replies. **S**
      *Done:* `{ command = [...] }` per spawn with a TTL cache, `<secret:NAME>` in the launch record (the test greps the DB and WAL), never logged; `profile env` never resolves secrets.
- [x] **M3.19** Profile CLI: `profile ls|show|new [--adopt]|rm|rename|env|login|sync`,
      `ws new|set --profile`, `project pin|unpin`, `new --profile/--override-pin`. **M**
      *Done:* everything listed, plus `profile detect [--apply]` (the owner's aliases) and `profile doctor`. Config edits use `toml_edit` (comments kept), validate, then `ReloadConfig`.
- [x] **M3.20** Guardrails: `match` rules → pin suggestion on `project add`; spawn-time guard
      (`confirm|refuse|warn`); pin-override confirmation; `share` symlinks that refuse credential
      files. **M**
      *Done:* auto-pin on add when exactly one profile matches (the TUI asks to keep it); guards (`confirm` asks, `refuse`, `warn`); pin-override confirmation (`needs_confirmation`, CLI `--yes`/`--override-pin`); `share` never links credential files.
- [x] **M3.21** Identity in the TUI: profile label and colour in the workspace header, sidebar,
      session header and status bar; optional border tint; the wizard shows the resolved profile and
      why. **S**
      *Done:* `[label]` badges in their colour on the workspace title, project rows, pane headers and status bar; `tint_borders`; the wizard title shows the resolved profile and why.

*Status 2026-10-20:* every task is done. `crates/ptyro/tests/m3.rs` (10 tests) checks against a
real daemon, real git (a bare "remote") and a fake `$HOME`:
- the worktree lifecycle: includes, share, ports, untrusted-then-trusted setup, the §10.6 env,
  locks, re-asking after a script change, every refusal, force with the kept branch, archive,
  and merged removal with branch deletion;
- scripts, exclusive run mode, live status and branch renames;
- listening ports;
- profiles: auto-pin, environment, secrets, guards, pin override, restart, the commit author, the
  SSH key, and secrets kept out of the DB;
- the profile CLI's config edits;
- workspaces, reconciliation and gc;
- editors;
- the TUI: the `n ⏎ ⏎` fast path through trust and setup to the followed agent, the `N` wizard,
  folding, refused removal and the workspace switcher.

**Left for the owner:**
- the Done-when with real Claude accounts: log in with `ptyro profile login work claude`, then
  check `/status` inside;
- a real `git push` with each profile's SSH key;
- macOS (FSEvents watching, the `lsof` port scan, APFS clones).

`make sandbox` gives a throwaway ptyro with a demo repository to try it in.


**Done when:** from a fresh repo you register it, press `N`, and get a new worktree on
`ptyro/<name>` with `.env` copied, setup script run (after trusting it), a port block assigned, and
Claude running in it; you can try to remove a worktree with uncommitted work and ptyro refuses with a
clear explanation; removing a clean merged one deletes it and its branch. With `work` and
`personal` profiles defined, a repo matching `github.com:acme/*` is pinned to `work` on add; a
Claude session there runs under the work account and commits with the work author; a shell in
`personal` pushes with the personal key; spawning `claude@personal` in the work repo asks for
confirmation first.

**Removed (2026-11-17): worktree and project extras, pare-down batch 4.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): ptyro makes, runs and removes worktrees; keeping, pairing,
locking and renaming branches are yours, with git. Gone from every surface (CLI, TUI, web):
archived worktrees (`wt archive`, `restore`, `archive-rm`, `archives`; `worktree.archive`,
`.restore`, `.archive_delete` and the restore picker; the web's `#/archives`; UX1.12's archive half),
pair mode (`wt pair`/`unpair`, M6.7's pair half), `wt lock`/`unlock`, `wt rename-branch` and the
branch named from the first prompt (M3.16's rename half), `project suggest` (UX1.11),
`project line-endings` (WIN6's fix; the doctor's CRLF finding stays and says how to fix it by hand),
`project discover` (the command only: the first run and the project pickers still discover),
`--take-changes` on `new` and `wt new` (UX1.10's "your changes"; it ran `git reset --hard` and
`git clean -fd` on your checkout), quick new (`new --again`, `session.again` on `C-q C-n` and the
sidebar's `C-n`, the web's "+ claude" button; UX3.2, UX3.7; **back 2026-11-18**: the owner hadn't
asked for it to go, so it returned whole, with `project.default_agent`, in protocol 1.50), `after_turn` and
`archive` scripts (M4.14; `setup` and `run` scripts, trust, `wt run` and `.worktreeinclude` stay),
and port blocks with listening-port detection (M3's ports, WIN7's port scan, the sidebar's `:5173`
badges). **Scripts no longer get `PTYRO_PORT`, `PTYRO_PORT_COUNT` or `CONDUCTOR_PORT`:** one that
reads them gets nothing, so `ptyro doctor` (and Health in the TUI and the web) flags a project
whose scripts still name one, with the fix (`${PTYRO_PORT:-3000}`, or the port in the script);
imported Claude Desktop servers run as written. `wt rm`'s refusal now says what would be lost and
offers removing anyway, or committing and pushing first; `gc` offers remove or keep. Protocol 1.45
retires 11 requests; store migration 10 drops the port columns and quick new's memory; retired
keys (SPEC §13.8, now with `*` for any one name): `[ports]`, `ui.show_ports`,
`worktrees.archive_purge_days`, `worktrees.auto_rename_branch`, `agents.*.after_turn`,
`scripts.after_turn`, `scripts.archive`, and `project.default_agent` (only quick new read it; back
with quick new, 2026-11-18).
Existing archives (their refs, `archive-extras/`) and a main checkout still paired are left as
they are: `ptyro doctor` lists them, with the git commands that bring them back. The daemon still
locks a worktree while sessions run in it. RESEARCH: R-WT-03's `autoPort`, R-WT-05's
`--take-changes`, R-WT-06, R-WT-08 (moot), R-WT-09's archiving, R-WT-10, R-UX-35, R-UX-39 and
R-WIN-12's ports marked built and removed.

---

## M4 — Agent intelligence

Goal: ptyro *knows* what every agent is doing and tells you exactly when you're needed.

- [x] **M4.1** `Adapter` trait, capabilities, `LaunchPlan`, integration-file materialization under
      `data/integrations/` (never in user config or worktree). **M**
      *Done:* the synchronous `Adapter` trait (SPEC §8.1) with `Caps`, `LaunchPlan {argv, env, files, conversation, sidecar}`, `on_hook/on_title/on_screen/ready/answer/stop`; files land in `data/integrations/<agent>/<content hash>/`; `adapter = "…"` lets any agent name use any adapter; dangerous args need `dangerous = true` (⚠ badge).
- [x] **M4.2** `ptyro hook` relay: blocking socket client, 500 ms budget, silent-success failure
      mode, no-op without `PTYRO_SESSION_ID`. **S**
      *Done:* `ptyro hook <adapter> <event>` runs before any runtime: blocking `UnixStream`, 500 ms budget, always exit 0 and no stdout, no-op without `PTYRO_SESSION_ID`; Codex `notify` JSON as the last argument with `--chain` to the user's own notify.
- [x] **M4.3** Claude adapter: `--session-id` pre-assign, `-n`, hooks injection (per M0.3 result),
      OSC 7501 mapping, prompt delivery, graceful stop, resume with re-passed flags, multi-account
      via the session's profile (`CLAUDE_CONFIG_DIR`, M3.17). **L**
      *Done:* plugin-dir hooks, `--session-id`, `-n`, the statusline relay, OSC 7501, folder-trust and login recognisers, prompt delivery only into the real input box (Enter as an encoded key event: Claude ignores a bare `\r`), answers `1`/`2`/Esc, stop via Esc → `/exit` → HUP, resume with re-passed flags, per-profile `CLAUDE_CONFIG_DIR`. Checked against real Claude 2.1.304 with `make verify-claude` (trust dialog, delivery, working/blocked/idle from hooks, `ptyro answer`, hibernate, dormant across a daemon restart, resume into the same conversation).
- [x] **M4.4** Status engine (§9): reducer, precedence & staleness rules, persisted transitions,
      `status --explain`. Fixture-driven tests from M0.3–M0.5 payloads. **M**
      *Done:* `engine.rs`: high sources are peers (newest wins; a weaker one within 250 ms is deferred, not dropped), medium after `stale_after`, low last; strong details survive weak refreshes; a 64-entry explain ring (`ptyro status S --explain`, TUI `e`); every transition persisted with its previous confidence and work time. Tests replay the M0 fixtures.
- [x] **M4.5** (R-UX-02) Attention model + "next attention" (`a`) + inbox (`i`) + peek (`p`) with inline
      reply. **L**
      *Done:* attention raised unless the session is watched (focused pane *and* focused terminal, mode 1004); `a` with `attention.scope`; `i` inbox with per-workspace tabs; `p` peek with `y`/`a`/`n` answers and a typed reply; `ptyro answer`.
- [x] **M4.6** Notifier: channels (inbox, bell, OSC 9/777 via controller with tmux passthrough,
      desktop via `notify-rust` feature), per-category/project/session mute, quiet hours,
      coalescing, contextful messages. **M**
      *Done:* inbox always; then gated by `on` kinds, mutes (`ptyro mute` session/project/workspace, `--for`), workspace mode + breakthrough, quiet hours and coalescing (blocked always passes). Channels: OSC 777/9 and bell through each TUI (tmux passthrough), desktop via `notify-send`/`osascript` or `desktop_command` (not `notify-rust`: no new dependency), titles carry the profile label and say what is needed; `ptyro notify test`.
- [x] **M4.7** Codex adapter (per M0.4): notify chaining, hooks, id learning, title fallback,
      resume. **M**
      *Done:* `-c` hooks + `hooks.state` trust (hash golden-tested vs 0.143.0), chained `notify`, worktree trust when the project is trusted, id from `SessionStart`, braille-spinner title, update/trust/"hooks need review" recognisers, answers `y`/`a`/Esc, `/quit`, `codex resume`. Real turns are unverified (the Codex login returns 401), so it stays on hooks rather than M4.19's app-server.
- [x] **M4.8** Gemini adapter (per M0.5): `--session-id`, system-settings hook merge, title
      fallback, resume. **M**
      *Done:* the system-settings route was rejected in M0.5; instead an opt-in linked extension (`ptyro integrations install gemini`), `--session-id`/`--resume`, title fallback; `profile doctor` warns about retired consumer Gemini. Turn hooks unverified (API key 403).
- [x] **M4.9** OpenCode adapter: allocated `--port`, per-session password, SSE subscription,
      `session.status`/`permission.asked` mapping, resume. **M**
      *Done:* `--port`/`--hostname`, random `OPENCODE_SERVER_PASSWORD`, SSE `/event` follower (reconnecting), `session.status`/`permission.*`/`session.error` mapping, answers through `/session/:id/permissions/:id`, `--session` resume. Tested against the fake agent's OpenCode server only (not installed here).
- [x] **M4.10** Generic adapter + activity heuristic with low-confidence display (`◌`). **S**
      *Done:* `generic` trusts OSC 7501 from any program and otherwise uses titles, notifications and the heuristic (only screen-changing output counts), drawn `◌`; `shell` gets working/idle from OSC 133.
- [x] **M4.11** Dormant sessions & resume: reconciliation on daemon start (§7.5),
      `restore_on_start`, focus-to-resume, `ptyro resume`. **M**
      *Done:* `close_orphans` → dormant, `restore_on_start = dormant|resume|none` (resume staggers 3 at a time), `⏎`/focus resumes (`resume_on_focus`), `ptyro resume`; `daemon stop` hibernates resumable agents first.
- [x] **M4.12** Hibernation (`hibernate_after`), guarded by idle + not visible + no child
      processes. **M**
      *Done:* `hibernate_after` tick every 2 s: idle that long, no viewers, conversation known, and the PTY's foreground process is the agent itself; `ptyro hibernate` on demand.
- [x] **M4.13** Pane header "current activity" (`Bash: cargo test`, `Editing src/x.rs`) from
      `PreToolUse`/equivalents; progress bar from OSC 9;4 / OSC 7501 `progress`. **S**
      *Done:* header activity from hooks/7501 `msg`/`PreToolUse` tool summaries and a progress bar from 7501 `progress` / OSC 9;4.
- [x] **M4.14** `after_turn` script execution on turn end (opt-in). **S**
      *Done:* a trusted project's `[scripts] after_turn` runs on Working → Idle with the worktree env; `[agents.<name>] after_turn = false` opts out (trusting the script is the opt-in). Also `worktrees.auto_rename_branch`: an unnamed worktree's branch is renamed from the first prompt.
- [x] **M4.15** `ptyro-fake-agent` gains hook-calling modes for every adapter's payload shape, so
      CI covers all four adapters without real agents. **M**
      *Done:* `fake-agent --as claude|codex|gemini|opencode|antigravity` reads the integration ptyro actually generated (plugin hooks.json, `-c` hooks and notify) and calls it with each adapter's payload shapes; `--as opencode` serves the SSE/permissions API; plus `conformance` for 7501.
- [x] **M4.16** Workspace-scoped attention (§9.6): home workspace per session, `notify =
      all|badge|mute` with `breakthrough`, `attention.scope`, per-workspace inbox tabs, other
      workspaces as status-bar badges, profile label in notification titles. **M**
      *Done:* home workspace per session, `notify = all|badge|mute` with `breakthrough`, `attention.scope`, inbox tabs, `⚑N` badges for other workspaces, profile label in titles.

*Added 2026-10-20 from `RESEARCH.md` (R-ids point to its idea funnel):*

- [x] **M4.17** Usage and quota meters per profile (R-USE-01, promoted from Backlog):
      - Claude: a `ptyro statusline-relay` set as `statusLine.command`. It chains to the user's own
        statusline and forwards `rate_limits.five_hour` / `.seven_day` (`used_percentage`,
        `resets_at`), cost and context % over the hook socket.
      - Codex: a side app-server connection per `CODEX_HOME` on `account/rateLimits/updated`.
      - History via `ccusage --json` when installed.
      - Shown per profile in the status bar and sidebar, with a "rate-limited until T" state. **M**
      *Done:* the statusline relay (chains to the user's `statusLine`), opt-in Codex side app-server (`[agents.codex] usage = true`), `StopFailure(rate_limit)` → "limited until T", `ptyro usage` (+ `ccusage` when installed), sidebar and status-bar meters. Codex meters unverified (401).
- [x] **M4.18** Claude native bridges (R-ORC-01, R-AGT-02). **Spike first.**
      - Learn `CLAUDE_CODE_MESSAGING_SOCKET`/`_TOKEN` from the hook env and deliver NDJSON over the
        socket. Verify the token / own-child rule and `crossSessionInbound`.
      - Ingest the Notification types `agent_needs_input` / `agent_completed`, plus `TeammateIdle`
        and `TaskCompleted`.
      - Read `claude agents --json`.
      - Show Claude agent teams as child rows, and warn when a team shares one worktree.
      - The spike result goes to SPEC §20.1. **M**
      *Done:* Notification types `agent_needs_input`/`agent_completed`/`elicitation_dialog`, `TeammateIdle`, `TaskCompleted` and subagents as `+N` child rows; `claude agents --json` as a medium-confidence cross-check every 15 s when hooks are quiet (fields recorded in SPEC §20.1). **Not done:** socket delivery. The messaging protocol is undocumented and ptyro won't reverse-engineer its token handling, so prompts stay on the PTY until there's a documented interface or your decision. Two or more teammates in one worktree raise a "their edits can collide" notification (corrected 2026-10-20 in M5: this note first said the warning was missing).
- [x] **M4.19** Codex hybrid session (R-ORC-35). **Spike first.**
      - A daemon-owned `codex app-server --listen unix://…`, with `codex --remote unix://…` in the PTY.
      - `thread/status/changed` feeds the status engine; prompts go via `turn/start`/`turn/steer`;
        approvals are answered from the inbox.
      - The spike answers two questions: do approvals reach every client, and do injected turns render
        in the TUI?
      - If it holds, M4.7 uses it and M10.4 shrinks. **M**
      *Done:* spike recorded in SPEC §20.2: the app-server schema and rate-limit/approval methods are verified, but turns and approval routing couldn't be tested (401 despite "Logged in"). Not adopted; M4.7 stays on hooks. Re-run after `codex login`.
- [x] **M4.20** OSC 7501 conformance and interop (R-STA-01).
      - Audit against the current Program Status Protocol revision: ids and subtrees, the 256-record
        LRU, rejecting control characters in base64 fields, record lifetimes across OSC 133 `A` and
        process exit, RIS, suppressing OSC 9;4 on the root record, and notification rate limits.
      - Accept iTerm2 OSC 21337 (low confidence) and herdr `report-agent`.
      - Document precedence (including `applied:false`) and the tuios state-name mapping in SPEC §9.
      - Any 7501 emitter gets confident status in the generic adapter.
      - Conformance fixtures in `ptyro-fake-agent`.
      - An inbound `done` means "finished, results unseen" (idle plus attention), not orchestration
        `Done`. Add `Blocked{Unspecified}` (R-DD-02). **S**
      *Done:* `parse_psp` follows rev 0.4 (whole-report discard, ids/subtrees, `app` inheritance, 256-record LRU, `clear`, record lifetimes across OSC 133 A, exit and RIS, OSC 9;4 suppressed once 7501 is seen, most-urgent effective record); OSC 21337 (low) and `ptyro report` (alias `report-agent`, herdr/tuios state names); precedence and `applied:false` documented in SPEC §9.7; `fake-agent conformance`. Agents' `done` is idle + attention; generic tools' `done` is `Done`, which raises attention too. Blocked without a kind is "has a question".
- [x] **M4.21** Antigravity CLI adapter (R-AGT-01).
      - Gemini CLI was replaced by `agy` for consumer accounts on 2026-06-18, so M4.8 stays thin and
        the effort moves here.
      - Map hooks: `SessionStart`, `PreInvocation` → working, `Stop` with `fullyIdle` → idle. Resume on
        `conversationId`.
      - Spike a blocked signal (no permission hook exists; check OSC 7501).
      - `doctor` warns consumer Gemini users. **M**
      *Done:* `agy` adapter written from its docs (SessionStart, PreInvocation, PreToolUse, Stop with `fullyIdle`), opt-in `ptyro integrations install antigravity`, blocked only via OSC 7501; `doctor` warns consumer Gemini users. Unverified: agy isn't installed here.
- [x] **M4.22** External notification sinks for M4.6 (R-NOT-01): ntfy, Pushover, Slack/Discord
      webhooks, Telegram.
      - Approve/deny action links use signed, single-use, expiring tokens.
      - They are answered by a minimal callback listener (off by default; loopback or tailnet bind),
        which M9.2 later reuses. **M**
      *Done:* ntfy, Pushover, Slack, Discord, Telegram and `command` sinks (secrets via `curl --config -`, never argv), approve/deny links signed with HMAC-SHA256, single-use and expiring, served by the opt-in callback listener (GET shows a page, only POST acts).

*Status 2026-10-20:* every task is done except M4.18's socket delivery (needs your decision) and
M4.19 (spiked, waiting on a Codex login). `crates/ptyro/tests/m4.rs` (8 tests) runs a real daemon
with fake agents speaking each adapter's real integration:
- Claude: plugin hooks, prompt delivery, attention, answers, usage and the explain log (the
  real trust dialog is covered by `make verify-claude`);
- Codex, Gemini, Antigravity and OpenCode, including the OpenCode SSE and permissions API;
- generic, shell and `ptyro report`;
- dormant, resume and restart;
- notifications, sinks and signed links;
- `after_turn` with the branch auto-rename;
- the TUI's `a`, `p` and `i`;
- 7501 conformance and auto-hibernation.

`make verify-claude` checks the Claude adapter against the real Claude Code installed here, with
one tiny turn.

**Left for the owner:**
- `codex login` (the stored token returns 401), then re-check Codex turns, M4.19 and the missing
  fixtures;
- a working Gemini API key;
- installing OpenCode and agy to verify their adapters;
- the M4.18 messaging-socket decision;
- macOS desktop notifications;
- the Done-when with real agents.

**Done when:** with 2 Claude, 1 Codex, 1 Gemini session working in parallel, ptyro shows accurate
working/blocked/idle states within ~1 s of reality, `a` always jumps to the session that needs you,
notifications say *what* is needed, and after a reboot every agent session reappears as dormant and
resumes its conversation on focus.

---

## M5 — Scriptable control plane

Goal: everything the TUI can do, scripts and other agents can do too.

- [x] **M5.1** CLI parity pass against SPEC §12.2; every list/query command has `--json` with
      documented schemas (`docs/cli-json.md`) and snapshot tests. **L**
      *Done:* the §12.2 tree is reconciled both ways (SPEC §12.2 [built M5] lists what was added and what waits for M7–M9). `--json` is on every listing and query, the shapes are documented in `docs/cli-json.md`, and a snapshot of every shape lives in `crates/ptyro/tests/snapshots/m5__cli-json.snap` (`make snapshots`). Protocol 1.4 adds `events_lost`.
- [x] **M5.2** `send` (`--wait-ready`, `--raw`, multi-target), `read --screen|--scrollback`
      (`--plain|--ansi`), `wait --for … --timeout` (`--any|--all`), `events --follow` (NDJSON). **M**
      *Done:* `send S… TEXT` takes several sessions and `--wait-ready`; `--wait` reports how the turn ended (idle, blocked, stalled, exited) and covers R-STA-03, along with the new `turns` counter. `read --screen|--scrollback --plain|--ansi --json`. `wait --for … --timeout --any|--all`, plus `--match REGEX` (R-ORC-22) and `--stall`. `idle` means "after the prompt ptyro last typed", so `new --prompt` + `wait` is safe. `events` shows the persisted history, and `--follow` streams NDJSON. Also `broadcast`, `stop`, and `ls --status/--project/--workspace`.
- [x] **M5.3** Stable exit codes (§12.4). **S**
      *Done:* the codes of SPEC §12.4, plus `wait` → 5 when a session exits first and 7 on timeout or stall, and `doctor` → 1 on a problem. Tested in `m5.rs`, documented in `docs/cli-json.md`.
- [x] **M5.4** Dynamic shell completions (live session/worktree/project names). **S**
      *Done:* `ptyro completions bash|zsh|fish|elvish|powershell` uses clap_complete's dynamic engine (pinned `=4.6.11`). Session, worktree, project and workspace names come live from the daemon (400 ms budget, never starts one); agents, `agent@profile` and profiles come from the config.
- [x] **M5.5** `ptyro init` onboarding wizard (§12.3), including detection and adoption of
      existing multi-account setups per §10.10: alias/function parsing for config-dir variables
      (the owner's setup; golden tests over real-world rc snippets), suffix → profile naming,
      `includeIf` identities, orphan `~/.claude-*` dirs. **M**
      *Done:* `ptyro init [--yes] [--dry-run]`: terminal and agent checks, account detection, preferences, a config written by adding only missing keys, repositories to register, then completions, the service and the tour (offered; `--yes` never edits rc files or installs anything). Detection now handles multi-line functions, fish `set -x`, `${HOME}`, and suffix-less aliases (named after the account dir), with golden tests over real-world rc snippets (`crates/ptyro-agents/tests/fixtures/rc/`).
- [x] **M5.6** `ptyro doctor` + `profile doctor`: agents/versions/auth per profile (logged in as
      whom), leaked managed vars in the daemon env, pins contradicting `match`, terminal caps,
      tmux settings advice, socket perms, git version, hook-integration self-test (spawns fake agent). **M**
      *Done:* `ptyro doctor [--quick] [--json]` and `profile doctor`:
        - logins via each tool's own status command (`claude auth status --json`, `codex login status`, `gh auth status`), never by reading credentials;
        - versions against those verified;
        - account variables leaked into the daemon, and agents missing from the daemon's PATH;
        - pins that contradict `match`; the terminal and kitty keys; tmux advice;
        - socket permissions and git version;
        - the hook self-test, which runs the fake agent through the real Claude, Codex and OpenCode integrations.

        The Codex "hooks need review" screen is now recognised and reported here (part of R-AGT-06; `--repair` is open).
- [x] **M5.7** `daemon install-service` / `uninstall-service` (systemd user unit, launchd agent). **S**
      *Done:* `daemon install-service` / `uninstall-service [--dry-run]`:
        - systemd: the user unit carries this shell's PATH and XDG/PTYRO_HOME, with `KillMode=mixed` (agents hibernate on stop) and `RestartPreventExitStatus=5`;
        - launchd: a plist with `KeepAlive{SuccessfulExit=false}`;
        - nothing is started or stopped behind your back.

        Tested with a fake `systemctl`; the launchd path is unverified (no macOS here).
- [x] **M5.8** `broadcast` to multiple sessions (TUI multi-select with `space` + `b`). **S**
      *Done:* `ptyro broadcast S… TEXT` sends to each session once it's ready, in parallel. In the TUI, Space marks sessions in the sidebar (`◆`) and `b` sends one prompt to all of them.
- [x] **M5.9** `docs/scripting.md` cookbook (shell recipes: overnight batch, "wait for all then
      test", tmux status-line integration via `ptyro ls --json`). **S**
      *Done:* `docs/scripting.md` covers one task start to finish, an overnight batch, wait-for-all-then-test, turn-by-turn `send --wait`, reacting to `events --follow`, a tmux status line and waiting for a dev server. It also has the AGENTS.md/skill snippet that teaches agents the commands (R-ORC-18).
- [x] **M5.10** Read other tools' committed config (R-WT-03, from `RESEARCH.md`).
      - Import as setup/run sources: `.claude/launch.json` (dev servers, `autoPort`),
        `.conductor/settings.toml`, `.superset/config.json`, `.codex/` environments,
        `copilot-setup-steps.yml`, `.cursor/environment.json`.
      - All of it shows in, and is fingerprinted by, the M3.9 trust dialog.
      - `project config --explain` shows where each value came from. **M**
      *Done:* Six readers in `ptyro_core::imports`, one each for Conductor (`.conductor/settings.toml`, `conductor.json`), Superset, Codex environments, Claude's `launch.json` (ports from the worktree's block, `--port` rewritten), Cursor's `environment.json` and Copilot's setup steps (via yaml-rust2).
        - They fill only what `.ptyro.toml` leaves unset.
        - The trust dialog names each script's source file, and the scripts are fingerprinted like ptyro's own.
        - Scripts get the tool's variables (`CONDUCTOR_*`, `SUPERSET_*`, `CODEX_*`).
        - `project config --explain|--json` shows where every value came from; `[project] import = false` turns it off.

        Formats are in SPEC §20.7.

*Status 2026-10-20:* every task is done. `crates/ptyro/tests/m5.rs` (9 tests):
- the Done-when as a real `sh` script, with `events --follow` watching;
- `send`, `wait` (including `--match`, `--any` and `--stall`), `read`, `events`, `broadcast` and `stop`;
- exit codes;
- the `--json` shape snapshot;
- live completions;
- `doctor` with its self-test, and `install-service`;
- `init` against a fake home;
- other tools' config, from trust to the imported setup running with `CONDUCTOR_*`;
- the TUI's broadcast and tour.

Golden rc-file tests and importer unit tests live in their crates.

**Left for the owner:**
- the launchd service on macOS;
- `init` on your real machine (it found no multi-account setup here);
- the imported formats against real projects that use those tools.

**Done when:** a shell script can create a worktree, start Claude with a prompt, wait for it to go
idle, read its final screen, run tests and remove the worktree — using only `ptyro` commands — and
the TUI shows all of it live.

---

## M6 — Review & ship

Goal: close the loop from "agent finished" to "merged", without leaving ptyro.

- [x] **M6.1** Inspector pane framework (`D`), tabs: Diff, Commits, Checks, Ports, Events. **M**
      *Done:* `D` (after the prefix, or in the sidebar) opens the inspector over the panes for the selected or focused worktree, with five tabs (`1`–`5`/`Tab`) and the PR's check summary in its title. `Q` opens the review queue. Sidebar worktree rows show `#7 ✓` / `✗2` / `◌` / `merged`.
- [x] **M6.2** Diff view: file list, unified/side-by-side hunks, syntax highlighting (optional
      `syntect`), against base / upstream / last turn. **L**
      *Done:* the daemon diffs the working tree with `-M` against the base (merge base), the upstream, the last turn (a `git stash create` snapshot at turn start, which touches nothing) or HEAD; untracked files are included and the diff is capped at 20k lines. The view has a file list, unified hunks with old/new numbers, and side by side (`s`). `wt diff --against/--stat/--json` gives the same. **Not done:** syntax highlighting, which was optional; syntect was left out for binary size.
- [x] **M6.3** Line comments on the diff → batched into a prompt sent to the session's agent
      (annotate-the-diff review). **M**
      *Done:* `c` comments on the cursor line (the line's text is kept) and `S` sends all comments to the agent as one numbered `file:line` prompt, delivered once its turn is over. The comments live in the daemon (`review add/ls/rm/send`), so a TUI restart keeps them.
- [x] **M6.4** Commit helper (stage all / pick files, message editor, or "ask the agent to commit"). **M**
      *Done:* `Space` marks files and `C` commits them (or everything) with a message, as the worktree's profile identity. `E` commits in your `$EDITOR` inside ptyro (`git commit --verbose` in a session), and `A` asks the agent to commit. From the CLI: `wt commit -m/--all/-- FILES/--ask-agent` and `wt log`.
- [x] **M6.5** `gh` integration: create (draft) PR, show PR number + check status per worktree in
      sidebar, "fix failing checks" sends failing logs to the agent. **L**
      *Done:* `pr create` pushes under the profile and opens a draft PR (`--ready`); the body is the commit list plus a worktree/session marker (R-GIT-03). The poller (`github.poll`, under the profile's gh account) gives the sidebar its PR number and checks. `pr status/checks` are there too, and `pr fix` (inspector `f`) sends the failing checks' log tails to the agent. Tested against `fake-gh`; gh isn't installed here.
- [x] **M6.6** Create worktree from PR (`--pr 123`) or issue URL (branch name derived). **M**
      *Done:* `wt new --pr N|URL`, `new --pr N|URL` (R-WT-02) and `--issue N|URL`. An issue gives the worktree `issue-N`, the branch `issue-N-<slug>`, and the agent a first prompt from the issue. Also `pr open N|URL`, which finds the worktree from a PR and attaches to its agent.
- [x] **M6.7** Integrate / checkpoint: rebase onto base and fast-forward into a target branch, or
      cherry-pick; "pair mode" checks out the agent branch in the main checkout for IDE/dev-server
      use and restores afterwards (with stash safety). **L**
      *Done:* `wt integrate W [--into B] [--cherry-pick] [--push]`: it refuses while dirty or while an agent is working, rebases onto the target (aborts on conflict), then fast-forwards the target, with `merge --ff-only` where it's checked out or by moving the branch forward. `wt pair W` / `wt unpair W`:
        - **pair:** stash the main checkout's own work, check out the worktree's commit detached, then apply its uncommitted changes and copy its new files;
        - **while paired:** edits made in the main checkout are carried back to the worktree on `--refresh`/`unpair`;
        - **unpair:** restore the original branch and apply and drop exactly that stash.

        Nothing changes if a patch doesn't apply. ("Checkpoint" is read as integrating progress into the target.)
- [x] **M6.8** Events tab: per-session status timeline from `session_event`. **S**
      *Done:* the inspector's Events tab: the worktree's sessions' persisted events as one timeline, with status transitions coloured.
- [x] **M6.9** Review queue (R-ORC-24, from `RESEARCH.md`).
      - One ranked "ready for review" lane across sessions, using verified-done (M7.9), check results,
        diff size, touched files, time/cost and the last message.
      - The evidence bundle opens in the inspector.
      - A `max_unreviewed` policy queues new spawns and fan-outs past the limit.
      - Digest notifications. **M**
      *Done:* `review queue` (TUI `Q`) ranks worktrees whose agent finished a turn you haven't reviewed. The score weighs checks, diff size, files, errors and time waiting; each item has reasons and the agent's last line. The evidence bundle is the inspector. `review done` (or sending comments) counts as reviewed. `review.max_unreviewed` holds new agent spawns in a queue (`Queued` reply; `--unqueued` skips it) and starts them as room appears. A digest notification goes out at most every `review.digest`. Since M7, verified-done counts too: +25 "verified", −25 "claims done; its check fails".
- [x] **M6.10** PR-event loop (R-GIT-01, R-ORC-08). Builds on M6.5.
      - `ptyro watch-pr`, automatic for PRs ptyro opened, polls `gh pr checks` and review threads.
      - New CI failures (with a log tail) and review comments go to the owning session. Delivery is
        only when the agent is idle, and tagged with where it came from.
      - Replies on review threads are marked "via ptyro". Ambiguous comments raise attention instead.
      - `ptyro pr automerge` wraps `gh pr merge --auto`.
      - Escalate to the human after a configurable time. **L**
      *Done:* the poller runs the PR-event loop for watched PRs (ptyro's own, or `pr watch`/`watch-pr`):
        - **baseline:** the first poll is a baseline, so only news is sent;
        - **news:** newly failing checks (with a log tail) and new line comments go to the agent once its turn is over, tagged `[via ptyro: …]`;
        - **questions** raise attention instead;
        - **replies:** `pr reply` ends with "— via ptyro";
        - **merging:** `pr automerge` wraps `gh pr merge --auto`;
        - **escalation** after `github.escalate_after`.

        State persists in the store.

*Status 2026-10-20:* every task is done. Syntax highlighting (optional in M6.2) is left out.
`crates/ptyro/tests/m6.rs` (7 tests):
- the Done-when in the TUI: review in the inspector, two line comments become one prompt, the
  "fix" is committed, a draft PR opens, and its checks go pending → passing in the sidebar;
- diffs (base, head, last turn), commits as the profile identity, integrate and cherry-pick;
- pair mode round-tripping the user's stash and edits;
- PRs and the PR-event loop through `fake-gh`: baseline, failing CI with a log, a line comment
  delivered, a question that raises attention, reply, auto-merge, `pr open`;
- worktrees from issues;
- the review queue: ranking, the `max_unreviewed` hold, the digest;
- the inspector's tabs.

**Left for the owner:**
- install `gh` and check the PR features against a real repository (they follow gh's docs and
  ran only against `fake-gh`);
- pair mode in your IDE with a dev server running.

**Done when:** you review an agent's changes in the inspector, leave two line comments that become
a follow-up prompt, the agent fixes them, you open a draft PR and watch its checks in the sidebar.

**Removed (2026-11-17): pull requests, review, the diff inspector, landing and verified-done,
pare-down batch 3.** Deep, not wide (`docs/review-2026-11/pare-down.md`): ptyro makes and removes
worktrees, and git is the user's. Gone from every surface: `ptyro pr` (create, status, checks, fix,
automerge, watch, reply, open), `watch-pr`, `review` (add, ls, rm, send, queue, done), `verify`,
`wt finish`, `wt integrate`, `wt commit`, `wt log`, `wt diff`, `new --verify` and `--unqueued`; the
TUI's inspector (`D`, every tab), the review queue (`Q`), `worktree.finish` (`F`), `pr.reply`,
`pr.open`, `session.verify`, the session form's verify field, the sidebar's PR badges, `in main`
and `merged`, and the verified-done marks; the web's Changes, Commits and Checks tabs, Finish,
`#/review` (More → Review queue), "Verify when done…" and the new task's "Done when". In the
daemon: the PR poller and the PR-event loop, `review.rs` (what stays, pair mode, is `pair.rs`),
`finish.rs` (archiving stays, as `archive.rs`), the verified-done half of `verify.rs` (the rest is
`checkpoints.rs`), the Stop-hook bounce (Claude's Stop hook timeout is 5 s again), the
`max_unreviewed` hold, `archive_on_merge` and `WorktreeInfo::shipped`. Protocol 1.43 retires 18
requests; store migration 8 deletes the `kv` rows `pr_watches`, `review_comments`, `reviewed` and
`worktrees:integrated`; `[github]`, `[review]`, a repository's `[verify]` and
`worktrees.archive_on_merge` are retired keys (SPEC §13.8); `fake-gh` keeps only `issue view` and
`pr view`; `tests/m6.rs` keeps pair mode and starting from issues and PRs. Kept: `--issue` and
`--pr` on `new` and `wt new` (`gh` is optional, for issues and a PR worktree's title), checkpoints
(`checkpoint.diff` now shows the whole diff in its split), pair mode, archiving. A session's
events, which lived in the inspector, are `session.events` (row menu, palette). RESEARCH:
R-ORC-08, -23, -24, R-GIT-01 and -03 marked built and removed, R-WT-09's `archive_on_merge`
removed; R-GIT-04 to -08, R-ORC-43, -44 and R-DD-10 moot.

---

## M7 — Orchestration

Goal: run many agents on one problem deliberately, and let a lead agent coordinate workers safely.

- [x] **M7.1** Run model + persistence (`run`, `run_message`), `ptyro run ls|show|cancel`.
      Event-sourced (R-ORC-33):
      - An append-only `run_event` table, with projections updated in the same transaction.
      - The recipe source and sha are pinned per run.
      - Attempts record `start_ref`/`end_ref` snapshot refs and the agent's native session id.
      - `on_restart = native_resume|fresh|hold`; `failed` is kept distinct from `crashed`.
      - `ptyro run fork --from <step>` with lineage (`run ls --tree`).
      - Design notes: `RESEARCH.md` §II.3. **L**
      *Done:* runs (`r-7f3a2c`) are event-sourced: an append-only `run_event` log plus the `run` projection, written in one transaction; `RunState::replay` rebuilds the projection from the log. The recipe source and sha are pinned per run. Attempts record the session, the agent's conversation id, the worktree and `start_ref`/`end_ref` (`refs/ptyro/runs/…`, checkpoint commits). `on_restart = native_resume|fresh|hold`; `failed` and `crashed` are distinct. CLI: `run ls [--active] [--tree]`, `show`, `events`, `wait [--gate]`, `cancel`, `retry`, `fork --from STEP [--set]`; forks record lineage. The mail ledger is `run_message` (M7.7). SPEC §15.6.1.
- [x] **M7.2** `ptyro fanout` (§15.2): N worktrees from one base, prompt delivery on ready, wait,
      optional test script per worktree. **M**
      *Done:* `ptyro fanout --agents a,b,c | -n N` builds a recipe with one candidate per agent in `<prefix>-<agent>` worktrees from one base. The prompt goes in once each agent is ready, `--test` ranks them, and `--verify`, `--judge`, `--timeout` and `--wait` are there too. The TUI starts one with `F` in the runs view. SPEC §15.6.4.
- [x] **M7.3** Compare view: side-by-side diffstat/tests/time/last message; pick (merge/cherry-pick/
      PR), discard (safe removal), iterate (follow-up to one/all). **L**
      *Done:* `ptyro compare` and the TUI's compare view (`O` → `c`) show, per candidate: diffstat, tests, time, last message and reasons. **Pick** merges (rebase + fast-forward), cherry-picks, opens a PR, or applies chosen files or hunks; uncommitted work is committed as the profile first. **Discard** goes through the safe removal (`--force` for work that would be lost). **Iterate** sends a follow-up to one or all.
- [x] **M7.4** Recipes (§15.3): TOML schema, validation, DAG executor with `needs`, `wait`, `run`,
      `gate`, timeouts, per-step retry, survival across daemon restart; repo recipes require trust. **L**
      *Done:* the recipe schema v1 (SPEC §15.6.2):
        - step kinds `spawn`, `send`, `run`, `gate`, `apply`, `sleep`, `verify`, plus `loop`;
        - `needs` with `all|any|first_success|all_settled` joins and `cancel_siblings`;
        - `if` conditions (a small non-Turing-complete language) and `{{templates}}`;
        - typed outputs; `timeout {total,start,stall}`; `retry {max,on,not_on,mode,feedback}`; `budget {wall,sessions,attempts}`; `guard {deny_paths,deny_cmds}`.

        `recipe validate` reports every mistake with where. The pure engine (`plan`) is unit-tested. Runs survive a daemon restart, and repo recipes (`.ptyro/recipes/`) need trust. Also `recipe graph` (Mermaid or dot). **Not done:** `guard.max_diff_lines`/`on_trip` are parsed but not enforced; `spawn.mode = "headless"`; the v2 primitives (`foreach`, `expand`, `wait_event`, triggers…).
- [x] **M7.5** Gates: resolve from TUI (inbox entry), CLI, later phone. **S**
      *Done:* gates have stable short ids (`g-7f3a`) and absolute deadlines that survive restarts. They are answered from the CLI (`gate ls/resolve`, idempotent per key), the TUI runs view (`1`–`9`, a note with `n`) and the inbox (opens the run), with notifications and toasts. `on_timeout` is reject, approve, escalate or an option. Agents can never answer one. **Not done:** phone links.
- [x] **M7.6** `ptyro mcp` server (§15.4) with policy limits enforced by the daemon; injection into
      a "lead" session via `--mcp-config`. **L**
      *Done:* `ptyro mcp`, a stdio JSON-RPC MCP server with 16 tools, progress notifications and idempotency keys, injected into `--lead` sessions with `--mcp-config` (Codex: `-c mcp_servers.*`). The daemon enforces the policy (`max_sessions`, `max_spawns`, `agents`, `worktrees`, `destructive`) on every op, and identifies the caller by its process ancestry. Agents shelling out to `ptyro` therefore get the same limits, and no agent answers gates or permission prompts. SPEC §15.6.8.
- [x] **M7.7** Mailbox messaging (typed messages, acks, group addresses `@idle` `@codex` `@all`). **M**
      *Done:* typed messages and group addresses (`@lead @user @all @idle @<agent> @run:<id>`), which expand when sent. The daemon observes the acks itself: queued, delivered (typed into an idle agent, coalesced) and seen (the prompt hook carried the id). Messages are framed as not-from-the-user. Loop safety: ≤50 queued, repeats dropped, ≤4 hops, TTLs. Interrupt mail to a working Claude uses its messaging socket (unverified). Workers' turn ends reach their lead as `worker_done` messages. CLI: `msg send/check/ls/ack`.
- [x] **M7.8** Built-in recipes: `implement-and-review`, `best-of-n`, `test-fixer`, `doc-writer`. **S**
      *Done:* `implement-and-review`, `best-of-n`, `test-fixer`, `doc-writer`, plus `overnight` (M7.12). Each is valid by test, and `implement-and-review` runs end to end with fake agents (the writer, a reviewer from another vendor asking for changes, the follow-up, the gate, integrate).

*Added 2026-10-20 from `RESEARCH.md` Part II (the orchestration deep dive):*

- [x] **M7.9** Verified-done (R-ORC-23).
      - Status splits into `done(claimed)` and `done(verified)`.
      - A `check` is defined per project or per run. The evidence is stored: command, exit code,
        output tail, tree hash.
      - Recipe `done_when = { run, max_bounces }`. For Claude, the Stop hook returns `decision:block`
        with the failures as the reason. For other agents, ptyro sends a follow-up prompt.
      - Needs M4.4. **M**
      *Done:* `new --verify`, `verify S CHECK`, `done_when`, `fanout --verify` and `.ptyro.toml [verify] auto` set a check on a session. Claude is bounced from its Stop hook (`decision:block`), so the turn never ends with failing tests; other agents get a follow-up prompt. Evidence (`command, exit_code, tail, tree`) is kept. The states are pending, checking, passed (done, verified), bounced and failed (done, claimed), shown as sidebar badges `✔ ◌ ↩N ✘`.
- [x] **M7.10** Evidence-ranked compare and a `verify` step (R-ORC-04), extending M7.3.
      - Signals: newly broken tests; a repro test that fails on base and passes after; a cross-test
        matrix; Tree-sitter equivalence clusters; a divergence probe; diff spread; cost and time.
      - An advisory judge: a different agent with a clean context, returning rubric JSON.
      - Lexicographic ranking that shows its reasons, and a "differences between top candidates" view.
      - Pick by hunk.
      - Defaults: N=3, warn above 6, mixed agents. **L**
      *Done:* evidence is gathered per candidate and cached on the run:
        - tests, against the base in a throwaway worktree (so "broke tests" means something);
        - a repro that must fail on the base;
        - a cross-test matrix (one candidate's test files on another's tree);
        - clusters of identical changes, comments and whitespace aside;
        - diff spread, time and verified-done;
        - an advisory judge (`--judge`; a clean directory of diffs, scores 0–10).

        The ranking is lexicographic and shows its reasons. The view warns above 6 candidates and when every candidate is the same agent, and shows the diff between the top two. Pick by hunk with `pick --hunk F:N` and `--path`. **Not done:** Tree-sitter equivalence (the normalized-diff clusters stand in), the divergence probe, and cost as a signal (no trustworthy per-agent cost yet).
- [x] **M7.11** Checkpoints for every session (R-ORC-03).
      - At each turn end and loop iteration, write `refs/ptyro/ckpt/<session>/<n>`: HEAD plus a
        snapshot of uncommitted work, with no user-visible commits.
      - `ptyro checkpoint ls|diff|restore` and `restore --turn N`.
      - Shares code with M11.8. **M**
      *Done:* every agent turn that changed its worktree leaves `refs/ptyro/ckpt/<session>/<n>`: HEAD plus all uncommitted work, written through a private index, so no visible commit and the user's index untouched. 200 are kept per session. `checkpoint ls/diff/restore [--turn N]`; a restore checkpoints the present first and refuses while an agent works. `[orchestration] checkpoints` turns them off.
- [x] **M7.12** `loop` recipe step (R-ORC-25).
      - A fresh session per iteration, with a checkpoint per iteration (M7.11).
      - Stops when the check passes, after N iterations without progress, or when the budget runs out.
      - A built-in `overnight` recipe shows a morning digest on attach. **M**
      *Done:* `loop = { until, max, no_progress }`: a fresh session per iteration in one worktree, with a checkpoint each time. It stops when the check passes, after `no_progress` unchanged iterations, at `max`, or when the budget runs out. The built-in `overnight` recipe ends in a morning gate, and the TUI shows a digest on attach (run updates and waiting gates).
- [x] **M7.13** Collision radar and file leases (R-ORC-11).
      - A live file-overlap matrix across worktrees, plus `git merge-tree --write-tree` predicted
        conflicts. Both agents get a message with the overlapping hunks.
      - Daemon-held leases (`path|glob`, exclusive or shared, ttl, holder), enforced through
        PreToolUse/BeforeTool denials.
      - Generalises the M11.4 fences. **M**
      *Done:* `ptyro radar` lists each live worktree's changes (uncommitted included), the overlapping pairs and the files `git merge-tree --write-tree` predicts would conflict. After each turn, new overlaps message both agents once, with the other side's hunks; fan-out siblings are skipped. Daemon-held leases (`lease claim/release/ls`; path or glob, exclusive or shared, ttl, holder, reason) are enforced through PreToolUse/BeforeTool denials that name the holder and how to ask them. Guards' `deny_paths`/`deny_cmds` use the same path.

**Done when:** `ptyro fanout --agents claude,codex,gemini --prompt-file task.md` produces three
worktrees, you compare them in one view and merge the best; and a lead Claude session using
`ptyro mcp` can spawn two worker sessions, wait for them, and report back — without being able to
exceed its policy limits.


*Status 2026-10-20:* every task is done, with the gaps named above: guard diff limits, headless
spawns and the v2 primitives (M7.4); phone links for gates (M7.5); Tree-sitter equivalence, the
divergence probe and cost (M7.10). `crates/ptyro/tests/m7.rs` (8 tests, every agent a fake):
- the Done-when, part one: a claude/codex/gemini fan-out ranked by evidence (only one passes the
  tests; the base doesn't); the best is merged, the rest discarded only with `--force`, then a
  fork re-ranks;
- the Done-when, part two: a lead Claude using `ptyro mcp` through `--mcp-config` starts two
  workers, waits for them and reports back. A third worker, touching a non-worker, shelling out
  to `ptyro new` and a worker answering a gate are all refused;
- a recipe with a Stop-hook bounce, a check, a skipped step, a gate and `apply`
  (commit + integrate); a guard denies `git push`; checkpoints exist;
- a run surviving a daemon restart mid-gate, and a rejected gate retried;
- leases denying an edit, the radar predicting a conflict and telling both agents, mail
  delivered and seen, a checkpoint restore, and a follow-up bounce for Codex;
- the built-in `implement-and-review` with a Codex reviewer asking for changes;
- a judged fan-out;
- the M7 `--json` shapes (`snapshots/m7__m7-cli-json.snap`).

`make orchestrate-demo` runs a fan-out, a gated recipe and a lead with fake agents. **Needs you:**
real agents. Watch Claude's Stop-hook bounce and the PreToolUse denial on 2.1.x, run Codex with
`-c mcp_servers` as a lead, and try the messaging socket.

**Removed (2026-11-17): orchestration, pare-down batch 2.** The owner went deep, not wide, and
never used it (`docs/review-2026-11/pare-down.md`). Gone from every surface: `ptyro run`,
`recipe`, `gate`, `fanout`, `compare`, `pick`, `discard`, `iterate`, `msg`, `lease` and `radar`;
`new --lead`, `--max-workers` and `--lead-agent`; the TUI's runs view (`O`, now unbound) with its
compare view and gates, and the actions `runs`, `recipe.list/show/run`, `run.fork`,
`session.message`, `session.lead`, `leases` and `radar`, the status bar's gate count and the away
digest; the web's Runs tab (`#/runs`, `#/recipes`, `g r`, now unbound), `#/leases`, `#/radar`,
the session's Message… sheet and "Make it a lead". In the daemon: the run engine (`runs.rs`), the
mailbox with its framing and heartbeats (`mail.rs`), evidence and the judge (`evidence.rs`), lead
MCP injection at launch, the lead policy and `guard_caller`'s allow-list, recipe guards and file
leases in PreToolUse, the radar's after-turn scan, gate notifications and the `gate`/`run`
attention kinds. The `ptyro-run` crate is gone (its `Checkpoint` moved into `ptyro-protocol`).
`ptyro mcp` serves only the chat history tools (a bare `ptyro mcp` included; `--chat` is still
accepted). Protocol 1.42 retires the removed requests (an older client is told what went); store
migration 7 drops `run`, `run_event`, `run_message` and `lease` and deletes recipe trust and the
inbox's gate and run entries; `orchestration.lease_ttl`, `.radar` and `.message_ttl` are retired
keys (SPEC §13.8), and `gate`/`run` in a notification list are ignored. `make orchestrate-demo`,
its script, the `recipe` fuzz target and `tests/m7.rs`/`gates.rs` went too. Left on purpose,
since they are the user's: worktrees, `refs/ptyro/runs/*`, run folders and recipe files. A daemon
with runs in flight hands over to one without: step sessions stay plain sessions. Kept:
checkpoints (`orchestration.checkpoints`, now shown under "Checkpoints"), verified-done (until
batch 3), `broadcast` and the scripting verbs, remote approval of permission prompts. RESEARCH:
R-ORC-02, -04, -05, -11, -25, -32, -33, -34 marked built and removed; R-ORC-06, -07, -27, -29,
-30, -31, -39, -42, -45, -46, -48 and R-RUN-03 moot. SPEC §15 keeps one line per removed part.

---

## M8 — Hardening

Goal: trust it with a week of uninterrupted work.

- [x] **M8.1** Live upgrade via re-exec handoff (§4.5): handoff image format (versioned),
      fd-inheritance, emulator state serialization, client auto-reconnect, rollback path. **L**
      *Done:* `ptyro daemon upgrade [--binary P]`. The daemon parks every PTY reader, flushes,
      writes a versioned image (sessions, masters, status with engine clocks, run identity,
      sidecars, counters) to a memfd, and re-executes itself in place. Each emulator is saved
      whole: both grids, scrollback, cursors, modes, the kitty stack and the title, as compact
      msgpack + zstd, encoded in parallel (10 × 12k lines: 0.25 s + 0.25 s). After the exec, a
      `waitpid` reaper collects children tokio didn't spawn, and a SIGWINCH nudge makes programs
      repaint. A refusing binary rolls back to `state/daemon.prev`. The TUI, `wait`,
      `send --wait` (never typing twice), `run wait` and `events --follow` reconnect; runs carry
      on. Two bugs the soak found are fixed: a request on a dead connection hung forever, and a
      hook's `blocked` was lost to heuristics after the upgrade.
- [x] **M8.2** (R-OBS-03) Recorder (§7.6): ring-buffered `pty.log`, scrollback for exited/dormant sessions
      after restart, `ptyro replay`, `ptyro export --asciicast|--text`. **M**
      *Done:* a framed format with output, resize, keyframe and start records, in a two-file
      ring (`[recorder] max_bytes`, 16 MiB; `0600`). Dormant agents show their last screen after
      a restart. `read --scrollback N` and copy mode's `gg` reach past memory. `replay
      [--speed --max-idle --from]` and `export --format asciicast|text|ptylog`. Recording can be
      turned off globally or per agent (`record = false`). The in-memory default dropped to 5000
      lines.
- [x] **M8.3** Performance pass against SPEC §18.3 budgets; criterion benches (parse throughput,
      frame build, paint); memory profiling of scrollback. **L** Baseline from M1 is in §18.3
      (`make bench`). Open items: parse is at 140–200 MB/s, below the 200 MB/s target, and the
      limit is alacritty itself; a full 200-column 10k-line scrollback costs ≈ 48 MB, so
      consider a compact or compressed history, or a lower default.
      *Done:* `make criterion` (parse, frames, scrollback, handoff image, TUI paint) and `make
      latency` (`ptyro-latency`: key → echo → frame through a real daemon: p50 0.69 ms, p99
      1.0 ms). Paint takes 0.23 ms, and a 200×60 keyframe is 58 KB built in 0.4 ms. Memory: a
      full 10k-line 80-column session is ≈ 19.5 MB, over budget, so the default is now 5000
      lines with the recorder behind it (§7.6). **Still open:** parse throughput is alacritty's
      (no change).
- [x] **M8.4** Fuzzing: side-channel sniffer, protocol decoder, input encoder (`cargo fuzz`, CI
      smoke run). **M**
      *Done:* six targets (sniff, emulator with resizes and image round trips, protocol with
      zstd, input's paste safety, recipes, recordings), shared by `ptyro-fuzz` (stable, CI 20 s
      each, `make fuzz-smoke`) and a cargo-fuzz crate (`make fuzz`, nightly). First long run:
      ≈ 1.05 billion runs, no crash.
- [x] **M8.5** Session actor panic isolation + crash reports (`state/crashes/`), daemon watchdog
      metrics in `daemon status`. **M**
      *Done:* a panic hook writes a report for every panic (newest 50 kept). An emulator that
      panics on some output is replaced by a fresh one; the child keeps running, and you're
      notified, with the bytes in the report. `daemon status` shows RSS, fds, tasks, PTY
      readers, event-loop lag (max and p99 over a minute), bytes, frames, crashes, per-session
      memory and upgrades; the counters carry across upgrades.
- [x] **M8.6** Compatibility sweep: `vttest` sections, full `docs/compat.md` matrix across 6 outer
      terminals + inside tmux. Fix or document every gap. **L**
      *Done (headless half):* `make compat` checks vim, less, htop, top, tmux, zsh, bash, the
      python REPL, man, git's pager and ten vttest screens (cursor, autowrap, VT102 insert and
      delete, DSR, DA1/DA2). All pass. It found and fixed tab cells painting a raw tab into the
      outer terminal. Gaps are documented: DECCOLM, DSR 6 under DECOM, DA3 and DECREQTPARM, all
      alacritty's. **Needs a human:** the outer-terminal grid (Ghostty, kitty, WezTerm,
      Alacritty, iTerm2, Terminal.app, inside tmux).
- [x] **M8.7** Optional `zstd` frame compression (feature-negotiated). **S**
      *Done:* the `"zstd"` feature in Hello/Welcome (`PTYRO_COMPRESS=1`). Frames of 512 bytes or
      more go as zstd frames, which the decoder tells apart by magic, capped at the frame limit.
      Off by default locally; it's for M9.
- [x] **M8.8** Release engineering: tagged builds for linux-x86_64/aarch64, macos-aarch64/x86_64;
      `cargo install`; Homebrew tap; checksums; changelog automation. **M**
      *Done:* `make dist` (a tarball with completions, README, LICENSE and CHANGELOG, plus
      `.sha256`; refuses a tag that doesn't match the version), `make changelog`
      (`CHANGELOG.md` from tags and commit prefixes, milestone bullets kept), `make
      homebrew-formula`, and `release.yml` on `v*` tags (four platforms, `SHA256SUMS`, notes,
      `gh release`, a tap push with `HOMEBREW_TAP_TOKEN`). `cargo install --git` is in the
      README. `make brew-check` installs the formula from a throwaway tap against the built
      tarball (test, strict audit, completions, caveats, bad checksum refused) and runs in the
      release's macOS jobs and CI; the README documents `brew install/upgrade/uninstall`.
      **Needs you:** create the public repo `nealhardesty/homebrew-ptyro` (a README and a
      `Formula/` dir) and the `HOMEBREW_TAP_TOKEN` secret (SPEC §release), then push the first
      tag; check `brew audit --online` once there is a release.

**Done when:** a daemon upgrade during active agent work is invisible to the agents, and a 7-day
soak test (fake agents generating output + real daily use) shows no leaks, no stuck sessions, and
budgets met.

*Status 2026-10-21:* every task is done, except the outer-terminal half of M8.6, which needs a
person at each terminal. `crates/ptyro/tests/m8.rs` (7 tests):
- **The Done-when, part one.** An upgrade in the middle of a fake Claude's turn keeps the pid,
  every session id and screen, and the daemon's identity. The turn's Stop hook lands on the new
  daemon. A `ptyro wait` blocked across it returns `idle`. A ticker never stops. A child exiting
  afterwards is reaped with its code. A second upgrade works too.
- **Rollback.** A refused handoff rolls back, with sessions intact and exit 1.
- **send across an upgrade.** A `send --wait-ready --wait` waiting inside the daemon (the agent
  blocked on a question) is typed exactly once afterwards, and the hook's `blocked` survives.
- **The recorder.** Deep scrollback, text and asciicast export, replay, `0600`/`0700`, and a
  dormant agent's screen after a restart. Recording can be turned off.
- **zstd and health.** A zstd client, and the health metrics.
- **Dead connections.** A request on a dead connection fails at once.

`make soak` passed a 4-minute run: 5 upgrades, 424 turns, flat RSS, fds and tasks, lag p99 4 ms.
Stress-running the suites in parallel found and fixed three older races:
- a fast agent's first hook arriving before its session was registered (signal lost);
- a run's end re-marking a just-succeeded step as cancelled;
- recorder segments starting within the same millisecond going back in time.
**Needs you:**
- the 7-day soak (`make soak DURATION=7d`) and real daily use, which is the second half of the
  Done-when;
- the outer-terminal grid;
- the first tagged release;
- a macOS run of `make check` and an upgrade (CI covers the build and tests).

---

## M9 — Remote

Goal: check on and steer your agents from another machine or your phone, safely.

- [x] **M9.1** (R-REM-01) `ptyro proxy` + `ptyro --remote ssh://host` / `attach --remote` (local TUI, remote
      daemon over SSH stdio). **M**
      *Done:* `--remote [ssh://][user@]host[:port]` (or `PTYRO_REMOTE`) for every command and
      the TUI. ssh runs with BatchMode, finds ptyro in the usual install dirs, and is
      replaceable (`PTYRO_SSH`). Frames are zstd-compressed, the Hello says `via ssh://host`,
      and failures quote ssh's stderr. `ptyro proxy` bridges stdio to the daemon socket. A
      failed remote `ls` is an error, not "no sessions".
- [x] **M9.2** (R-REM-02, R-SEC-02) WebSocket transport (`ptyro serve`), device tokens (`ptyro pair` with terminal QR
      code, `ptyro devices ls|revoke`), hashed storage, audit events for remote input. **L**
      *Done:*
      - `ptyro serve` is a separate process (hyper + tungstenite) with a strict CSP;
        `--tailscale` puts Tailscale HTTPS in front; loopback/Tailscale only unless
        `--insecure`; the daemon can supervise it (`[remote] serve = true`), through upgrades.
      - The browser's Hello is rewritten (kind `web`, `via`); 10 failed logins lock an address
        out.
      - Tokens: 256 bits, SHA-256 stored, constant-time checks. Scopes read < approve <
        control < full are enforced on every request and keystroke; devices never
        resize/control.
      - Revocation closes live connections. Pairing is local only, by QR code (`#pair=`
        fragment). `remote` events record each action on a session.
      - `POST /api/request` serves notification actions.
- [x] **M9.3** (R-REM-03) Web client/PWA (TypeScript): session list + status, inbox, canvas terminal view from
      `ScreenFrame`s, quick reply, mobile layout, install as PWA. **L**
      *Done:* `web/src` (TS, no dependencies) → `web/dist` (committed, embedded;
      `make web`/`web-check`).
      - Session list (blocked first, Allow/Deny on the card), inbox, live canvas at the
        session's size (fit/1:1), reply box, key bar, permission card.
      - A chat view for structured sessions (M10).
      - Manifest, icons, a service worker (offline shell, push, notification actions).
      - Its screen model is checked against `ptyro read` on live frames.
- [x] **M9.4** Web Push notifications for attention events. **M**
      *Done:* VAPID (ES256) plus RFC 8291 encryption, matching the RFC's example byte for
      byte. Delivery goes through curl and follows the notifier's filters; 404/410 drop the
      subscription. `ptyro devices push-test`. An e2e test decrypts delivered pushes like a
      browser.
- [x] **M9.5** Remote approvals (§16.6) for Claude `PermissionRequest` (bounded wait; local key
      always wins). **M**
      *Done:* first verified on Claude 2.1.305 that the dialog shows while the hook runs, that
      a hook decision closes it, and that a local answer wins. With a device paired, the hook is
      held up to `[remote] approval_wait`. Any client's allow/deny lands as an exact decision;
      answering in the dialog releases it. `SessionInfo.held` shows "exact".
- [x] **M9.6** `docs/remote.md`: Tailscale recipe, reverse-proxy TLS recipe, threat model. **S**

**Done when:** from a phone on Tailscale you see that an agent is blocked on a permission prompt,
read the context, approve it, and watch it continue — and no unauthenticated request can reach the
daemon.

*Status 2026-10-21:* every task is done. `crates/ptyro/tests/m9.rs` (6 tests), with the "phone" a
WebSocket client speaking the web app's JSON:
- **The Done-when.** A blocked fake Claude, held for an exact answer, its context and dialog
  read through `serve`, approved, and continuing. Hellos with no token, a wrong token, or
  posing as a TUI are rejected; `/api/request` without a token is 401.
- **Scopes:** read can't type; control can't spawn commands; nobody remote pairs.
- **Revocation:** a goodbye, then rejection. **Lockout:** 429 after 10 failures.
- **`--remote`** through a stand-in ssh, and ssh's error relayed.
- **Web Push:** received, VAPID-signed, decrypted; 410 drops the subscription.
- **The managed `serve`** coming back after an upgrade.
- **The web app's TypeScript screen model** matching `ptyro read` (with Node).

**Needs you:** a real phone over Tailscale (install the app, notifications on iOS/Android), a
reverse-proxy setup, and a real Claude prompt answered from the phone.

---

## M10 — Structured sessions (done; removed 2026-12-08)

**Removed (2026-12-08) with chats (CHAT8):** the `structured` session kind, `ptyro-drive`,
`structured.rs`, `[agents.X] protocol` (a retired key) and `make verify-structured`. What
follows is the record of what was built.

Goal: agents driven over structured protocols, for orchestration-heavy and mobile-first use.

- [x] **M10.1** `structured` session kind and chat-view widget (messages, tool calls, diffs,
      permission requests as interactive cards). **L**
      *Done:* `new|fanout --structured`, recipe `spawn.structured`.
      - The transcript model is `ptyro_core::chat`; drivers are in `ptyro-drive`; the daemon
        glue is `structured.rs`, with status from the protocol, the transcript also rendered
        into the emulator, and a line editor for keys.
      - `ServerMsg::Chat` streams, and `read --chat` dumps the transcript.
      - TUI chat view: cards, diffs, permission card with a/A/d, composer, PageUp/Down, `C-q
        t` for the terminal view. The web app has one too.
      - Live upgrades carry it mid-turn.
- [x] **M10.2** ACP client (stdio JSON-RPC) — Gemini `--acp`, OpenCode, and other ACP agents. **L**
      *Done:* initialize/session/new/load, prompt, updates (messages, thoughts, tool calls with
      content and diffs, plans), request_permission by option kind, cancel. Any agent with
      `protocol = "acp"`. Gemini 0.64 handshake verified live.
- [x] **M10.3** Claude `-p --input-format stream-json --output-format stream-json` driver. **M**
      *Done:* verified on 2.1.305 with a real turn (fixture): partial text, tool_use/result
      with Edit diffs, `can_use_tool` over stdio (`--permission-prompt-tool stdio`), interrupt,
      exact cost per turn.
- [x] **M10.4** Codex `app-server` driver (JSON-RPC, approval requests). **M**
      *Done:* written against the generated 0.143 schema; handshake/thread/start verified live;
      commands, file changes with diffs, plans, approvals (accept/acceptForSession/decline),
      interrupt; a logged-out error shown once, as `auth`.
- [x] **M10.5** OpenCode `serve` HTTP driver. **M**
      *Done:* from the docs (not installed here): sessions, prompt_async, SSE parts, permissions,
      abort, cost. Tested against the fake's server.
- [x] **M10.6** Convert a structured session to interactive (resume the same conversation in the
      agent's TUI) and back where supported. **M**
      *Done:* `ptyro convert S [--to tui|structured] [--force]`: needs the conversation id,
      refuses mid-turn without `--force`, hibernates and resumes in the other mode. The mode
      persists through resume, restart and dormant restore.

**Done when:** fan-out workers can run as structured sessions with full tool-call visibility in the
compare view, and any of them can be "opened" into the native TUI to take over by hand.

*Status 2026-10-21:* every task is done. `crates/ptyro/tests/m10.rs` (5 tests, fakes for all four
protocols):
- **The Done-when.** A structured claude/codex/gemini fan-out; compare shows each candidate's
  tool calls and commands, and Claude's cost; the best is ranked by its test. A candidate is
  converted to its TUI (same conversation), worked by hand, and converted back.
- **Every protocol:** a turn plus an allowed and a denied permission.
- **The chat stream:** streaming text, the draft, keys answering a card, a late subscriber's
  reset.
- **A live upgrade mid-turn** (same pid, transcript whole).
- **Hibernate/resume** staying structured, an agent failing at start with its stderr shown, and
  a read-scope device reading the transcript.

`make verify-structured` passes against the real Claude (a turn, cost, takeover), Codex
(thread) and Gemini (ACP session). **Not yet:** leases and guards for structured sessions (they
ride on hooks); a structured transcript surviving a full daemon restart (not an upgrade).
**Needs you:** OpenCode against a real install, and a real Gemini/Codex turn when logged in.

**Removed (2026-11-17): session extras, pare-down batch 5.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): a session is a terminal running its agent's own UI, named
once and titled freely. Gone from every surface (CLI, TUI, web): structured sessions as a user
feature (`new --structured`, `convert`, `read --chat`, `session.convert`, `view.chat` on `C-q t`,
now unbound, the web's chat view of a session and the new-task sheet's "Chat mode"; M10.1's
session half, M10.6), summaries (`summarize`, `[summaries]`, the sidebar's `≈` line,
`session.summarize`; UX1.3), adopting a hand-started Claude (`adopt`, `session.adopt` on `A`, now
unbound; UX1.4's adopt half: its screen-read status stays, and its sidebar line says "claude by
hand, status off its screen"), `report` (herdr-compatible; a program speaks OSC 7501), `replay`
and `export` with the web's replay player and Earlier sessions page (M8.2's playback: the recorder
stays for deep scrollback and a stopped session's last screen; a `.ptylog` fixture comes from
`ptyro-headless --from-recording`), and `shell-init` as a command (ptyro's own shells integrate by
themselves; it stays hidden, as what `ptyro setup`'s rc file line runs). `retitle`, `wt retitle`
and `chat retitle` merged into `rename` (`--title`; the TUI's `,` with `C-t`, the web's one Rename
sheet with both fields). Several unquoted words after `ptyro` are an unknown command with a
did-you-mean and a tip to quote a task (review finding U-11). **Chats keep the machinery** (until
chats were removed, 2026-12-08: CHAT8)**:**
`ptyro-drive` and `structured.rs` run every chat's engine; `m10.rs` now tests every protocol, a
permission round trip and a live upgrade mid-answer through chats. A dormant session started
structured before the upgrade resumes in its agent's own TUI, in the same conversation; a live
one carried by `daemon upgrade` keeps running. Protocol 1.46; `summaries` is a retired key
(accepted and reported, `chat.title_command` now defaults to the command it had).

---

## M11 — Change sets (multi-repo)

Goal: one coordinated change across several repositories, with a lead agent, one agent per repo,
a contract at the seams, the ability to build against each other's in-progress code, multi-repo
undo, and a ship train that's honest about partial states (SPEC §15.5).

- [x] **M11.0 (experiment)** Run the workflow by hand on two or three real repos of the owner's:
      linked worktrees on one branch, a lead Claude with `--add-dir` per member, member agents
      prompted by the lead through `ptyro send`/`wait`/`read`, a shared `CONTRACT.md`. Record what
      the lead needed, where it went wrong, which messages mattered and how long it took, in SPEC
      §15.5 and §20. Decides the default layout and the message types. **M**
      *Done 2026-10-21:* three toy repos (Go api + Go sdk with `replace ../api` + Node web),
      Sonnet lead, Haiku members, 7 min 47 s, all green, nothing pushed (SPEC §15.7.1). It
      decided: members live side by side in the root (relative-path deps then build against
      siblings); `affects` falls back to section titles; the lead must not commit for members;
      clean member exits aren't failures. It found a bug, fixed: `ptyro answer` couldn't pass
      Claude's folder-trust dialog (§20.1).
- [x] **M11.1** Model: Run kind `changeset`, `changeset_member` table, `CHANGESET.md` generation,
      creation from projects or a template, same-profile check, `depends_on` cycle check, manifest-based
      dependency suggestions. **M**
      *Done:* `ptyro-run/src/changeset.rs` (pure) + `ptyro-daemon/src/changesets.rs`. Members
      live in the run's event-sourced projection instead of a table (one source of truth).
      Manifests read: go.mod, package.json, Cargo.toml, pyproject.toml.
- [x] **M11.2** Linked worktrees: create/remove all members atomically from the user's view
      (rollback on partial failure), per-member base branches, all-or-nothing removal safety. **M**
      *Done:* `<root>/<member>` (`WorktreeSpec.path`), `--base m=ref`; `cs rm` checks every
      member first (`--keep`, `--force`).
- [x] **M11.3** Layouts `lead` / `solo` / `manual`; spawning a lead (cwd = root, read access to
      members) and per-member agents (each project's `default_agent`) with their briefs. **M**
      *Done:* the lead gets `--add-dir` per member and `ptyro mcp` with the set's tools; members
      start when r1 is approved, with the contract in their brief and `$PTYRO_CS`.
- [x] **M11.4** Write fences: `PreToolUse` denials for edits outside a role's allowed paths
      (Claude, Codex), advisory flagging elsewhere, denial reasons fed back to the agent. **M**
      *Done:* verified on the fake Claude and Codex; advisory: member changes made during the
      lead's turn are flagged `out_of_fence`.
- [x] **M11.5** Contract: versioned `CONTRACT.md` revisions in the ledger, the contract gate,
      `contract_revised` propagation by `affects:`, and `cs contract show|edit|diff|history`. **M**
      *Done:* plus `submit`, `revise` (text or unified diff), `approve`/`reject`; affected
      members get an interrupt, the rest a normal message; `diff FILE` exits 1 on drift.
- [x] **M11.6** Status-aware ledger: typed messages, delivery at idle, interrupts, `blocked_on`
      wake-ups, `cs msg` and `cs log --follow`. **L**
      *Done:* plus `cs ready`/`cs blocked`/`cs assign`/`cs ask`; interrupts stop a working
      agent's turn (Esc) and deliver at idle; mail for an exited member resumes it.
- [x] **M11.7** Integration overlay generators (Go, Rust, Node/pnpm, Python, compose), each opt-in
      per member and never committed, plus integration checks and contract checks. **L**
      *Done:* go.work and cargo `[patch]` in the root, node_modules symlinks (installed copy set
      aside), venv `.pth`, git-excluded compose override; `cs overlay … off` restores.
- [x] **M11.8** Set checkpoints: `refs/ptyro/cs/<set>/<n>` per member (HEAD plus snapshot of
      uncommitted work), automatic checkpoints before revisions and land, and `cs restore` with
      loss checks. **M**
- [x] **M11.9** Lockstep git: `cs commit` with `Change-Set` trailers, dependency-ordered resumable
      `cs push`, linked PRs with a live sibling table, and the gated `cs land` merge train. **L**
      *Done:* PR mode waits for CI and merges with `gh`; repos without PRs rebase, fast-forward
      and push; `Change-Set-Members` names the members committed before each one.
- [x] **M11.10** Lead MCP tools (`cs_*`, SPEC §15.5.9), with no push/merge tools by design. **M**
      *Done:* plus `cs_contract_submit` and `cs_log`; the daemon refuses shipping ops from any
      agent.
- [x] **M11.11** (R-ORC-14) TUI: set node in the sidebar, set view with swimlanes (`prefix S`), attention
      roll-up, ledger timeline. **L**
- [x] **M11.12** Templates (`~/.config/ptyro/changesets/*.toml`, trusted hub repos) and
      `cs new --template`. **S**
      *Done:* hub templates are trusted per template (`--trust FP`, or asked on a terminal).
- [x] **M11.13** Failure-mode states and suggested actions (SPEC §15.5.11), with a scripted test
      for each using fake agents and temp repos with bare remotes. **M**
      *Done:* `land_stopped`, `member_conflict`, `member_failed`, `out_of_order`,
      `missing_worktree`, `integration_failed`, `check_failed`, `stale_contract`,
      `out_of_fence`, `no_remote`, `blocked_on`, each with an action.

**Done when:** `ptyro cs new add-user-tier --projects api,sdk,web` starts a lead that drafts a
contract you approve. Three member agents (one of them Codex) implement it, and `sdk` and `web`
build against the unpushed `api` through the overlay. A contract revision reaches exactly the
affected members. You restore a checkpoint after a bad turn, then `cs land` merges the three PRs
in dependency order. Injecting a CI failure in `sdk` stops the train with a precise partial-state
report.

*Status 2026-10-21:* every task is done. `crates/ptyro/tests/m11.rs` (6 tests, fake Claude and
Codex agents, a fake `gh`, temp repos with bare remotes):
- **The Done-when, local.** A three-member set (one member on Codex) with manifest-derived
  order and the node overlay; the lead's contract approved; fences for both agents; `blocked`
  and `ready` waking a member; a revision reaching only the member it affects (as an
  interrupt); a set checkpoint restored across two repos; `cs commit` trailers; `cs land`
  merging all three in order.
- **The Done-when, PRs.** One PR per member with the live sibling table; gates answered from
  the CLI; a CI failure injected in `sdk` stops the train ("Landed: api; not landed: sdk,
  web"); fixed CI resumes it.
- **Failure modes:** a failing check, no remote (resumable push), a failed member agent and its
  recovery, a stale contract, an out-of-order merge, a rebase conflict, creation failing
  halfway (nothing left behind), cycles, hub-template trust.
- **The lead's tools** through `ptyro mcp`, and the set surviving a daemon restart.
- **The TUI:** the sidebar node and the set view's swimlanes, gate and ledger.

**Not yet:** `--from-issue` reads GitHub only; integration checks don't block a `ready` report;
PR tables refresh on `cs pr` and landings, not from the PR poller. **Needs you:** a real
multi-repo set of yours end to end (the experiment used toy repos), and a real `gh` merge train.

**Removed (2026-11-17): change sets, pare-down batch 1.** The owner went deep, not wide, and
never used them (`docs/review-2026-11/pare-down.md`). Gone from every surface: `ptyro cs` (alias
`changeset`) and its subcommands, `cs new --from-issue` included; the TUI's sets view (`S`) and
its `sets.*`/`set.*` actions; the web's Sets tab (`#/sets`, `g e`) and its `set.*` actions; the
daemon's change-set runs, gates, ledger, set checkpoints, write fences, set addressing in mail
and the lead's `cs_*` tools in `ptyro mcp`; templates (`~/.config/ptyro/changesets/`, a hub's
`.ptyro/changesets/`); `Request::Cs`/`Reply::Cs` (protocol 1.41); `make changeset-demo`. A store
migration deletes the change-set runs' rows (with their events and mail) and hub templates'
trust; an old client that sends `cs` is told change sets were removed. Left behind on purpose,
since they are the user's: set worktrees, branches, template files and the `refs/ptyro/cs/*`
refs. Mail, runs, recipes, fan-out, leads and gates stay. Built with it, for every later batch:
**retired keys** (SPEC §13.8), so a removed feature's settings are ignored, not an error, and
`config check`, the doctor and both health views offer `ptyro config unset KEY`. RESEARCH:
R-ORC-14 and R-ORC-12 marked, R-ORC-21 noted. SPEC §10.11, §15.5 and §15.7 keep one line each.

---

## H1 — Hardening from the full code review (2026-10-21)

Goal: everything a full, eight-way code review of the whole tree found (about 120 findings: the
daemon core, orchestration, agents/remote/git, the CLI and `ptyro serve`, the TUI, the emulator
and protocol, the core libraries, the web app and the build) is fixed, or here with a reason.
Each fix has a focused test where one could be written.

- [x] **H1.1 Security.** *Done:*
      - child output can no longer type into its own shell through an XTGETTCAP reply (non-hex
        requests aren't echoed);
      - bracketed paste drops every ESC/CSI (nesting beat the old removal);
      - recipe values in command fields are shell-quoted (`render_shell`);
      - a policy-bound agent gets an allow-list, the hook exemption is by request (a client
        claiming `kind: hook` got none of the policy before), and a session in two runs gets the
        stricter policy;
      - sessions read only their own mail;
      - fences, guards and leases match real paths (`..`, symlinks; the node overlay's links
        reached siblings);
      - answers name their prompt (`Answer.expect`, links, push payloads, held hooks with
        generations), so a stale Allow never approves a newer request;
      - PR comments instruct agents only from owners, members and collaborators;
      - `ptyro serve` keys its lockout on the proxy-added address, caps logins in flight and
        connections, and prunes its failure map;
      - push subscriptions only for the browsers' push services; devices unsubscribe only their
        own; revoke-by-name refuses ambiguity; verify/lead spawns need `full`; `Focus` is ignored
        from devices;
      - ssh targets can't be options, and the remote binary can't escape its quoting;
      - the untracked-file preview doesn't follow symlinks; worktree file copies never write
        through links;
      - the callback key is created 0600 and never from a weak random fallback;
      - git revisions from config are passed after `--end-of-options`.
- [x] **H1.2 Crashes and hangs.** *Done:*
      - a resize to 0 columns or 65535×65535 no longer panics or OOMs the daemon;
      - frames stay under the frame limit (combining marks capped, a byte budget, bounded
        scrollback documents), and style tables are bounded;
      - the meta/term lock-order deadlock on the emulator-panic path is fixed;
      - a failed live upgrade restores everything (fds private, accept loop back, goodbye
        cleared);
      - the exponential glob is now linear;
      - pipe deadlocks fixed (secret commands, `git check-ignore`), and sinks and the roster no
        longer run inline with status;
      - a request or response that can't be decoded is answered instead of hanging;
      - the TUI no longer panics on hint truncation, and its panic hook restores the terminal
        fully;
      - the key-encoding overflow found by the new overflow-checked fuzz profile is fixed;
      - `ptyro mcp` stops with its client;
      - replay speed and recording arithmetic are bounded.
- [x] **H1.3 Correctness.** *Done:*
      - **Daemon and orchestration:**
        - restarts can't orphan a process; names are unique under concurrency; nothing is
          spawned during an upgrade;
        - run and step endings are final (no double "ended"), recovered retries run, and
          gates are never re-asked, time out to a real option, and stop with their run;
        - `cs rm` waits for a train;
        - every signal (hooks, reports and ticks too) goes through the one feed queue, in
          order; hooks wait for theirs;
        - snapshots are written newest-only;
        - review comments stay until delivered;
        - workspace moves are saved and announced; project adds are serialized;
        - checks kill their whole process group, and scratch worktrees are always removed.
      - **Git:**
        - checkpoint restore removes files deleted at the checkpoint and keeps the old HEAD
          reachable;
        - a paused rebase or cherry-pick is never aborted;
        - quoted diff paths, scp remotes with digits and `**/` profile rules are handled;
        - a fresh checkpoint copies the index (no full re-hash).
      - **CLI:**
        - `new --new-wt/--pr/--issue` honours every flag and starts a shell without `--agent`;
        - `send --raw` sends bytes (`SendBytes`);
        - `send S --raw TEXT` parses;
        - `pr checks --json` exit codes, `daemon stop` timeouts, the launchd restart loop and
          `events --session` selectors are fixed.
      - **Web app:** it resubscribes after reconnects and keeps the draft, caret and scroll
        across updates.
      - **TUI:** the selection follows its row, stale replies are dropped, and scrolling, ages
        and the copy-mode anchor are right.
- [x] **H1.4 Build and tests.** *Done:*
      - `make fuzz-smoke` builds with overflow checks and debug assertions (`[profile.fuzz]`);
      - the release workflow uses a supported macOS runner, checks the web build, and re-runs
        cleanly;
      - icon checks compare pixels;
      - the verify scripts can't pass vacuously;
      - test CLIs never autospawn a daemon (`PTYRO_NO_AUTOSPAWN`).
- [x] **H1.5 The rest** (2026-10-21).
      - [x] The grid itself is bounded: a filter in front of alacritty's parser lets at most 16
        zero-width characters through per printed base character. It follows escape state, so an
        escape sequence's bytes neither count nor reset the allowance, and it carries split
        UTF-8 across reads. ASCII and Latin-1 skip the work. Parse throughput stays in the SPEC
        §18 range (141–183 MB/s plain, 83 MB/s SGR-heavy); fuzzed with overflow checks.
      - [x] Parallel permission requests in structured sessions: every driver (Claude, Codex,
        ACP, OpenCode) keeps each open request and answers them in turn, newest first (the one
        the status shows, which becomes blocked again on the next). A cancel, an interrupt or
        an answer given in the agent's own UI removes exactly that request; none is dropped,
        so the agent never hangs on one nobody can answer.
      - [x] Push to self-hosted services: `[remote] push_hosts` (done in H1).
- [x] **H1.6 Pre-release security review: agents, pairing, repository code** (2026-10-21).
      - [x] **M1, agents answering for a person.** Policy or not, an agent can't type into a
        session blocked on a person (`send`, `send --raw` or a client's keystrokes, which now
        pass the same guard), pair or revoke devices, subscribe pushes, trust scripts, recipes
        or templates, or upgrade the daemon to another binary. Callers are placed by ancestry,
        then POSIX session (`getsid`), then (Linux) the exec-time `PTYRO_SESSION_ID`; what
        leaves all three is treated as a plain shell, by choice (SPEC §17). SPEC §17 and
        docs/remote.md now say plainly that this stops mistakes and casual prompt injection,
        not code running as the user.
      - [x] **M2, the pairing link.** `ptyro pair` prints a single-use code that works for 10
        minutes; the web app trades it for the token through `POST /api/pair` (protocol 1.10:
        `Pairing`, `DeviceClaim`). The printed text is worthless once claimed or expired.
        `pair` waits and reports who claimed it; the default scope is `approve`.
      - [x] **M3, repository code outside the sandbox.** Background git runs with
        `core.fsmonitor=false` and no hooks (hooks only for the commit, push, merge, rebase,
        cherry-pick and new worktree the user asks for); diffs skip external diff and
        textconv. SPEC §10.5/§15.6.5 and docs/config.md say that trust pins a command's text,
        not the files it runs, and that scripts, `after_turn` and checks run as the user
        outside any sandbox. Not sandboxed.

---

## UX1 — Out of the box (2026-10-22, top priority)

Goal: someone who has learned nothing gets from `cd myrepo && ptyro` to an agent working in its
own worktree, sees at a glance what every session is doing, and ships and cleans up the work,
without typing a ptyro command or opening the docs. **The TUI is first class** (SPEC §1.3):
every workflow must be complete and discoverable there; the CLI stays complete for scripts and
agents. Ideas come from RESEARCH R-UX-18…28 and R-WT-10, plus the funnel ids named per task.

**Done when:** on a fresh machine with only `claude` installed and no config:
1. `cd myrepo && ptyro` registers the repo (an undo toast says so).
2. `Ctrl-Q n`, type a task, `⏎`: Claude is working in a new worktree named after the task.
3. The sidebar row shows `claude`, the task and the current step. While Claude is blocked, the
   row shows what it wants and the keys that answer it.
4. The worktree's finish flow commits and opens a PR, and once it merges, one key cleans up.

All of it works by keys alone, and `make tui-parity` passes. Linux and macOS.

**Done (2026-10-23).** `tests/ux1.rs` runs the four steps above as written, by keys in a
headless terminal (`ux1_done_when_from_a_fresh_machine_to_a_merged_and_cleaned_up_pr`, ~9 s): a
home with no config and only `claude` on `PATH` (the pretend agent), a repository with a
remote, a fake `gh`; the first run registers the repository, the task box starts the agent in
`fix-typo-greeting`, its blocked row says what it wants and `y/a/n answers`, peek answers it,
`F` → a pull request commits (the agent writes the message) and opens it, the PR merges, and
`F` (the hint's key) cleans up. `make tui-parity` passes. Checked on macOS; CI runs it on Linux.
Closing it out also fixed: an agent session's row names its agent (a wrapper or launcher was
shown by its process name); the auto-registration sweep places a session in a project added
after it looked, and retries a registration that failed (both flaked under load); two archives
of one worktree at once (a PR poll and a refresh both seeing it merge) could list it twice; the
UX1 tests wait for what's on screen, not a clock.

### First class, and seeing what's going on

- [x] **UX1.0 TUI first, enforced** (R-UX-21) — S
  - SPEC §1.3, `AGENTS.md`, README and these conventions say the TUI is first class (done
    2026-10-22 with this milestone).
  - `make tui-parity`, run in CI: it lists the CLI command tree (from clap) and the palette's
    actions and fails on a command with no TUI path unless `docs/tui-parity.md` waives it with a
    reason (e.g. `ptyro hook`, `ptyro proxy`).
  - *Done when:* CI fails on a new CLI command without a TUI action or a waiver.
  - *Done (2026-10-22):* `crates/ptyro/src/parity.rs` walks the clap tree and checks it against
    the table in `docs/tui-parity.md` (an action, `shown:`, `waived:` or `gap: UX1.x`). It runs
    in `make test`; `make tui-parity` lists the 76 gaps left and `STRICT=1` fails on them. UX1
    is finished when `STRICT=1` passes.
- [x] **UX1.23 A removed session's pane shows the next one** (owner, 2026-10-22; high priority)
  — S.
  - **Today:** when the shown session is removed (`x` on an exited session, `X`, `ptyro kill` /
    `rm`), a split closes, but the last pane takes the first not-shown session in tree order,
    or none, and then shows "(empty pane)" (`SessionRemoved` in `crates/ptyro-tui/src/app.rs`).
  - **Instead:** the pane shows the session that came *after* the removed one in the sidebar,
    else the one before. Live sessions come first, nearest first: same worktree, then project,
    then workspace. The sidebar selection and focus follow it.
  - A pane is empty only when the workspace has no sessions left, and then it shows the empty
    state (`n` to start one; the home screen once UX1.19 lands), not a blank.
  - Stopping a live session with `x` leaves it listed as exited. With `[ui] on_stop = "next"`
    (the default) the pane moves on too, and `C-r` / the sidebar bring the exited one back.
  - *Done when:* TUI tests remove the middle, the last and the only session, in one pane and
    in splits, and the pane shows the expected neighbour each time.
  - *Done (2026-10-22):* `neighbour()` and `App::move_on` in `crates/ptyro-tui/src/app.rs`, with
    tests for the ranking, removal, splits and `on_stop`; the empty pane says what to do next
    (SPEC §11.2h).
- [x] **UX1.1 Real program names** (R-UX-20) — S. Claude Code's process is named after its
  version, so the foreground probe shows `2.1.309` (SPEC §20 when verified on Linux). When the
  name looks like a version, or is a known launcher, use argv[0] and the known-agent table, so
  the row says `claude`. `ptyro ls`'s COMMAND column has the same bug. *Done when:* a session
  running Claude shows `claude`, not a version, in the TUI and in `ptyro ls`.
  *Done (2026-10-22):* `ptyro_pty::process_name` reads argv[0] when the kernel's name looks like
  a version (verified against Claude 2.1.291 and 2.1.309 on macOS; SPEC §20.5).
- [x] **UX1.2 Multi-line sidebar rows** (R-UX-20) — M. Line 1 is unchanged: number, status
  glyph, program, and the time in this state. Up to two more lines follow, and only when they
  add something:
  - blocked: what it wants, plus the answering keys (`y allow · n deny`);
  - working: the current step (hook tool summary, turn number);
  - idle or done: the task (the first prompt, trimmed) and the last turn's reply (Claude's
    Stop carries it);
  - a shell: the last command, its exit code and duration (OSC 133).

  `[ui] sidebar_detail = "auto" | "compact" | "full"`. With `auto`, the selected row and blocked
  rows open up and the rest stay compact. Numbering, `j`/`k` and mouse hit-testing follow the
  taller rows. A zoomed sidebar with every row open is the "everything at once" summary view.
  *Done when:* golden screens for each state at each detail level.
  *Done (2026-10-22):* `SessionInfo` gains `task`, `last_reply` and `command` (protocol 1.12);
  `ptyro shell-init` sends the command line with OSC 133 `C` (bash gains `C` at all, from 4.4);
  `ui::sidebar_body` lays out rows for drawing and clicks alike. TUI tests cover each state,
  the three detail levels and clicking a detail line; `tests/ux1.rs` checks the daemon end to
  end (SPEC §11.2h).
- [x] **UX1.3 LLM summaries, opt-in** (R-UX-01; owner approved 2026-10-22) — M, spike first.
  `[summaries] enabled = true` replaces the task and last-reply lines with a short summary of
  the current step.
  - It uses the cheapest model of the session's own agent and **the session's own profile
    account**, so work and personal never cross. Off by default, labelled as a summary, and
    the rule-based lines stay as the fallback.
  - It runs once per finished turn or status change, debounced, cached by turn, and it has a
    per-profile daily cap. The input is the turn's reply and tool summary (or the screen tail
    for generic sessions), with secrets redacted as in the recorder export.
  - **(spike) Stateless call or a resident summariser.** Option A: a one-shot call per turn
    (`claude -p --model <cheapest>`, the Codex/Gemini equivalents) under the profile's env.
    Option B (the owner's idea): a long-lived, cheap, structured "concierge" session per
    profile (M10), fed turn digests, that summarises and can later answer "what's going on?"
    or act as the default lead. Measure the latency, the cost per summary and what context
    gains are worth. Write the result to SPEC §20/§21. Build both behind one `Summarizer` in
    the daemon so B can replace A.
  - *Done when:* with a fake agent and a fake summariser, rows show summaries that update per
    turn. `make verify-claude` checks one real summary.
  - *Done (2026-10-23):* option A, `crates/ptyro-daemon/src/summary.rs`: `[summaries] enabled`,
    `daily_cap` and `command` (default `claude -p --model haiku`). It runs under the session's
    profile, after each finished turn and each new block, one at a time per session, with the
    prompt redacted. `≈` replaces `last` on the row, and the task stays. `session.summarize` and
    `ptyro summarize` make one on demand. Tests: `tests/ux1.rs` (fake agent, fake summariser,
    redaction) and the TUI row test. `make verify-claude` makes a real one: $0.00065, 1–2.5 s
    (SPEC §20.1). **Differs from the plan:**
    - One configurable command, not a `Summarizer` trait. Option B would be a new command or
      mode, and is left open as SPEC §21 question 9.
    - Codex and Gemini sessions are summarised with the same command (Claude's Haiku on that
      profile's account), not with their own agent's cheapest model.
- [x] **UX1.4 Agents started inside a shell session** (R-AGT-09) — M. Typing `claude` in a
  `shell` session leaves it a shell. The sidebar shows the foreground process. Status still
  comes from OSC 133, which reports the whole Claude run as one long **working** command, even
  while Claude waits for you. Proposed fix:
  - When the foreground process (≤ 1 Hz probe, §5) is a known agent, show `zsh › claude ◌` in
    the sidebar. Don't rename the session.
  - While the agent is in the foreground, take status from that adapter's hook-free sources
    instead of OSC 133: titles, screen recognisers and OSC 7501. Mark it low confidence.
  - Go back to OSC 133 when the agent exits.
  - Optionally offer "adopt": restart the session as a managed agent session with `--resume <id>`
    (R-AGT-03), which brings back hooks, hibernation and mail.
  - Looking through `node`/`npx` launchers belongs with detection manifests (R-DD-05).
  - *Done when:* a shell session running a fake Claude shows idle and blocked, not a solid
    working.
  - *Done (2026-10-22):* `inner_agent_tick` in `crates/ptyro-daemon/src/agents.rs`,
    `Adapter::screen_status` (Claude, Codex), `Engine::forget_sources`; adopt for Claude
    (`ptyro adopt`, `A` in the sidebar), resuming the newest transcript. `tests/ux1.rs` runs a
    process really named `claude` through idle, blocked and working, and adopts one (SPEC §8.7).
    Looking through `node`/`npx` launchers is still R-DD-05's.

### Projects and worktrees without setup

- [x] **UX1.5 Auto-register the repo you're in** (R-UX-22; owner chose auto with undo,
  2026-10-22) — S. Running `ptyro` inside a git repository that isn't a project yet just opens a
  shell session, and then `Ctrl-Q N` says "no project here yet". Instead, register it in the
  *current* workspace and toast "registered `myrepo` · `u` undo". A profile pin that `match`
  rules suggest still asks, as today. `ptyro project add` without `--workspace` uses the
  workspace you last used, not always `main`.
  - **The project is always in the sidebar.** Today the tree shows only registered projects,
    so sessions running in an unregistered repo fall under "other sessions", or under nothing
    (seen 2026-10-22: six sessions in `~/dev/ptyro`, no project registered). Any session whose
    cwd is in an unregistered git repo registers that repo too: at spawn, on a live-cwd change
    (OSC 7) and, once, for existing sessions when the daemon starts. A project you undid or
    `project rm`'d is remembered and not registered again.
  - *Done when:* an end-to-end test opens ptyro in a fresh repo and `N` works at once, and a
    session that `cd`s into another repo puts that repo in the sidebar. Undo forgets the
    project.
  - *Done (2026-10-22):* `crates/ptyro-daemon/src/autoreg.rs`; `ProjectRemove{release}` and
    `ProjectAutoAdded`; the TUI's undo through `toast.act` (`C-q u`). `tests/ux1.rs` covers
    spawn, undo, declining, the last-shown workspace and a shell moving into a repo (SPEC
    §10.1). A session already in a project that moves to another repo stays where it is; only
    the new repo is registered.
- [x] **UX1.6 "No project" opens the picker** — S. When `worktree.new` (or anything else that
  needs a project) finds none, open the `project.add` discovery picker directly instead of
  showing a toast that names the palette command. Once you pick a project, carry on with the
  action that asked for it. *Done (2026-10-22):* `N`, `o`, `r`, `R` and `project.trust`, and
  the wizard's "+ add a project…", via `AfterAdd`; `project.add` is bound to `P` (SPEC §11.2h).
- [x] **UX1.9 Prompt-first new task** (R-UX-23, R-UX-01 slugs) — M. `Ctrl-Q n` opens one box:
  "what should it do?".
  - `⏎` creates a worktree, with the name and branch slugged from the prompt (deterministic),
    starts the default agent, and delivers the prompt.
  - `Tab` opens the full wizard (agent, target, name), which gains a prompt step too.
  - An empty `⏎` is today's fast path.
  - The default agent is the configured one, else the only one installed, else the one last
    used in this project.
  - From the shell: `ptyro "fix the flaky test"` does the same and attaches.
  - *Done when:* end-to-end test from keys to a fake agent receiving the prompt.
  - *Done (2026-10-22, with UX1.24):* `Overlay::Task` (preview, Tab name, `C-o` wizard);
    `ptyro "TASK…"`, which registers the repository on the way; `tests/ux1.rs` drives it from
    keys to the agent's prompt (SPEC §11.2h, §12.1). Tab edits the name (UX1.24) and `C-o`
    opens the wizard, instead of Tab opening the wizard.
- [x] **UX1.24 Every new thing has a name and a title** (R-UX-29; owner, 2026-10-22) — M.
  Today agent sessions are named `claude`, `claude-2`…, which says nothing in the sidebar, and
  the name is the only label a session has.
  - **Two fields** (SPEC §2): the **name** is the address (slugged, fixed at creation, changed
    only by rename); the **title** is free text people read (the task, a PR title, later a
    UX1.3 summary) and may change freely. Sessions and worktrees get both; `SessionInfo.title`
    already exists and is unused, and the protocol and store gain the worktree's.
  - **Every create dialog shows the name**: new session, new worktree, workspace and project.
    It is never blank and never required. It is filled with a dimmed suggestion that ⏎ accepts;
    typing replaces it, and the as-typed checks and Tab fix apply as today. In UX1.9's one box
    it is a preview line under the prompt (`→ fix-flaky-test · claude · new worktree`), and Tab
    edits it, so the fast path gains no step.
  - **The suggestion** comes from the best thing known: a slug of the prompt › the PR or issue
    title › the branch › the worktree's name › `<agent>-<corvid>` (`claude-rook`, not
    `claude-2`). It follows the prompt as you type until you edit the name, then stops. The
    title defaults to the prompt (trimmed), else the PR or issue title, else nothing.
  - The sidebar and header show the title when there is one and the name otherwise, with the
    name still visible for typing. UX1.2's detail lines use the title. `ptyro rename` changes
    the name; `ptyro retitle` (and `,` offering both) changes the title. `ptyro new`, `run` and
    `wt new` take `--title`.
  - *Done when:* TUI tests create a session and a worktree from a prompt, from a PR and from
    nothing, and check the suggested name, that ⏎ accepts it, that an edited name stops
    following the prompt, and that the title is shown. `make tui-parity` covers `retitle`.
  - *Done (2026-10-22):* `names::from_text` and `names::corvid`; store v5 (`title` on sessions
    and worktrees); `SessionInfo.title` now the title people read, `window_title` the program's;
    `Retitle{addr, title, worktree}`, `ptyro retitle`, `ptyro wt retitle`, `--title` on `new`
    and `wt new` (`run` takes none: its sessions are scripts); PR and issue worktrees take their
    title. TUI and end-to-end tests cover prompts, nothing typed, suggestions, an edited name,
    retitling and a restart (SPEC §2.1, §11.2h, §14.2).
- [x] **UX1.10 Where work comes from** (R-WT-05) — M. The wizard's target step offers:
  - a pasted GitHub PR or issue URL (→ `--pr` / `--issue`);
  - an existing branch (`--existing`);
  - "take my uncommitted changes": they move from `@root` into the new worktree
    (`ptyro new --take-changes`), stashed safely if anything fails.
  - *Done (2026-10-22):* `WorktreeSpec.take_changes` (a copy at `refs/ptyro/taken/<name>`;
    the main checkout is cleaned only once the changes are in), `Branches`, `work_source` in
    the task box and the wizard. `tests/ux1.rs` moves changes and lists branches (SPEC §10.3).
- [x] **UX1.11 Setup suggestions on first use** (R-WT-10) — S. On a project's first worktree,
  ptyro suggests what it detects:
  - lockfiles suggest a setup script (`pnpm-lock.yaml` → `pnpm install --frozen-lockfile`,
    `uv.lock` → `uv sync`, …);
  - ignored `.env*` files at the root suggest a `.worktreeinclude`.

  The suggestions are shown in the trust dialog and written to the local (uncommitted) project
  config only after a yes. Never on later worktrees. *Done (2026-10-22):*
  `crates/ptyro-daemon/src/suggest.rs`, `ptyro project suggest`, the TUI's dialog before the first
  worktree and `project.suggest`; the CLI asks on a terminal. Written to `.ptyro.local.toml`
  and trusted when they're the only scripts; asked once (SPEC §10.4).
- [x] **UX1.12 Finish and clean up** (R-WT-06, R-WT-09) — M. A worktree's **finish** action
  (row menu and inspector):
  - commit, with the agent asked for the message;
  - then PR or integrate, your choice.

  When its PR merges, the row shows `merged · x clean up`. `x` archives: the branch is
  snapshotted to `refs/ptyro/archive/<wt>` and the worktree removed (`ptyro wt archive` /
  `restore`), instead of only refusing. `gc.archive_on_merge` makes it automatic. *Done when:*
  an end-to-end test goes from finish to merged (fake `gh`) to archived and restored.
  *Done (2026-10-22):* `crates/ptyro-daemon/src/finish.rs`; `ptyro wt finish|archive|restore|
  archives`; `gc` offers archiving; the TUI's `F`, merged `x`, "a: archive instead" and
  `worktree.gc`. The setting is `[worktrees] archive_on_merge` (there's no `[gc]` section).
  `tests/m6.rs` goes from finish to a PR, merged, archived and restored; `tests/ux1.rs` keeps
  uncommitted and untracked work through archive and restore (SPEC §10.8).
  *Added (2026-10-30):* deleting archives, which could only pile up before: `ptyro wt
  archive-rm`, the TUI's `worktree.archive_delete` and `^x` in the restore list, Delete under
  the web's Archived; `[worktrees] archive_purge_days` (default 0) deletes old ones daily. A
  branch goes with its archive only when merged or pushed. `worktree.gc` got `G` and a place in
  the which-key menu (with `sidebar.filter`). The doctor's `worktrees stale` warning is the
  reminder: the TUI's `⚕` and a toast once per attach, the web's Health and `🧹N`. gc now
  measures disk (biggest first), counts squash-merged PRs, keeps locked worktrees, offers
  *keep*, and says "merged" again (its test could never pass). `tests/ux1.rs` deletes a merged
  and an unmerged archive and measures and keeps a stale worktree.
- [x] **UX1.13 Companion shell** (R-UX-03) — S. One key opens a shell in the selected
  worktree, with the same profile environment, split beside the agent. *Done (2026-10-22):*
  `shell.here`, `!` after the prefix or in the sidebar, and in the row menu. (2026-10-26: UX2.3
  shows it as a drawer or a panel of its own.)
- [x] **UX1.25 Quick terminal** (R-UX-30; owner, 2026-10-23) — M. This changes UX1.13's
  companion shell. Today `!` starts a **new** shell, split to the right, every time it's
  pressed, so a few presses leave several shells. Instead:
  - **One per worktree.** `shell.here` brings up the worktree's quick terminal, and starts it
    only if there isn't one. Sessions in the same worktree share it. Outside a worktree (an
    empty pane, the home screen, no project), it belongs to the current directory instead.
    It runs under the worktree's profile, as the companion shell does today.
  - **A drawer at the bottom** of the focused pane, about 30% of its height. `+` / `-` resize
    it, and the size is kept with the view. In a zoomed pane it opens inside the zoom.
  - **One key, three steps** (as VS Code's terminal panel works): hidden → show it and focus
    it; shown but not focused → focus it; focused → hide it, and focus goes back to the pane
    above. Hiding never stops the shell. The daemon owns it, so it outlives a detach.
  - **Keys:** `C-q C-t` and `!` (prefix and sidebar). Ctrl-T alone stays with the program in
    the pane: all four agents bind it (SPEC §20.5), and so do readline and fzf. Anyone who
    wants a global key can bind one in `[keys]` (`"global:…" = "shell.here"`).
  - **In the sidebar** it is a child line of its worktree (`›_ quick shell`, first under it, with the last command
    from UX1.2's OSC 133 line). It has no number, never raises attention and never lands in
    the inbox (R-DD-15's quiet flag, scoped to it). Clicking or ⏎ on that line toggles it the
    same way.
  - **Lifecycle:** after `exit`, the next press starts a fresh one. Archiving or removing the
    worktree stops it with the worktree's sessions. Removing an agent session leaves it alone.
  - **CLI:** `ptyro shell [WORKTREE]` reuses the quick terminal (or starts one) and attaches;
    `--json` prints its address without attaching. `ptyro read` works on it as on any
    session, so an agent can be told "look at the error in my terminal".
  - *Done when:* TUI tests press the key three times (show, hide, show again) and get one
    shell, with the right focus each time. Two sessions in one worktree share the shell, and an
    empty pane gets one in the current directory. It survives a detach and a reattach, a new one
    starts after `exit`, and its row stays quiet while its commands run. `make tui-parity`
    covers `ptyro shell`.
  - *Done (2026-10-23):* `QuickShell` and `SessionInfo.quick` (protocol 1.13),
    `crates/ptyro-daemon/src/quick.rs` and `crates/ptyro-tui/src/quick.rs` (`Drawer`, `Row::Quick`).
    TUI tests cover the three steps, sharing, the no-worktree case, `C-q C-t`, the sidebar line,
    `exit`, zoom, closing the host and the saved view. `tests/ux1.rs` covers finding versus
    starting, quiet attention, removal while busy and at the prompt, `exit`, and `ptyro shell
    --json`/`--read` (SPEC §11.2h, §6.4). **Differs from the plan, or goes further:**
    - `exit` forgets the shell outright (no exited row), so its name is free again and the
      drawer just closes.
    - An agent started in it that blocks still raises attention: quiet, but never silent about
      a question.
    - `ptyro shell --read` prints its screen and never starts one; `--json` prints it.
    - A quick terminal at its prompt doesn't hold up removing, archiving or `archive_on_merge`;
      one running a command does (`Session::busy`).
    - The header names the key that hides it.

### Learn nothing up front

- [x] **UX1.26 Several lines in ptyro's own boxes** (owner, 2026-10-23) — S. In the task box
  (UX1.9), peek's reply and the other text prompts, Enter sends and nothing makes a new line,
  while the agents' panes, `ptyro send` and the web all take several lines (docs/keys.md).
  `Shift+Enter`, `Alt+Enter` and `Ctrl+J` insert a new line. The box grows up to a third of the
  screen and wraps, and the hint line says which key makes a new line. Pasting keeps its new
  lines. Name prompts (rename, a new worktree's name) stay single-line. *Done when:* TUI tests
  type a two-line task with each key, and the agent receives one prompt with both lines.
  *Done (2026-10-23):* the task box, peek's reply and free-text prompts (broadcast, review
  comment, commit message) take a new line from each key, wrap and grow (`ui::edit_rows`), and
  keep a paste's new lines. A paste with a box open used to reach the session behind it. A TUI
  test types with each key; `tests/ux1.rs` types a two-line task and the fake agent
  (`PTYRO_FAKE_PASTE=1`: bracketed paste, as Claude and Codex) gets one prompt. The task box
  test now waits for what's on screen, not a clock (`send_when`), and runs in 3.6 s.
- [x] **UX1.14 Which-key** (R-UX-18) — S. If nothing follows the prefix within
  `[ui] which_key_delay` (400 ms; `0` turns it off), a compact menu of the next keys appears,
  grouped and as bound. Keys typed before it appears work as today. *Done (2026-10-22):*
  `draw_which_key`; the event loop wakes at the deadline (SPEC §11.2h).
- [x] **UX1.15 Row menu** (R-UX-19) — S. `.` in the sidebar, or a right-click, opens every
  action that applies to that row. For a worktree: open a session here, shell, diff, finish,
  PR, pair, run script, open in editor, archive, remove. For a session: peek, rename, restart,
  hibernate, explain, mute. It is the palette filtered to the row, and it shows each key.
  *Done (2026-10-22):* `App::row_actions` (state-aware), right-click; actions of tasks still to
  come (finish, archive, a shell here) join as they land.
- [x] **UX1.16 Context hints** (R-UX-28) — S. The status bar's hints follow the selection:
  blocked → `p answer`, a diff → `D review`, merged → `x clean up`, an exited session →
  `C-r restart`. *Done (2026-10-22):* `App::context_hint`, keys as they work where the focus
  is.
- [x] **UX1.17 Errors offer the fix** (R-UX-27) — S. Audit the ~50 `toast(` calls in
  `crates/ptyro-tui/src/app.rs`: none names a command to type. Each either does the obvious
  thing (UX1.6) or carries a key that does it ("not in a worktree · `N` new one").
  *Done (2026-10-22):* `toast_offer` with `Then::{Run, Send, Edit}` behind `C-q u`; the daemon's
  CLI hints map to actions (`SUGGESTED`); a test fails on any toast that names a command (SPEC
  §11.2h). The copy-mode "set up `ptyro shell-init`" hint becomes UX1.20's offer.
- [x] **UX1.18 The palette searches everything** (R-UX-09) — S. Actions, sessions, worktrees,
  projects, `[scripts.*]` and recipes in one fuzzy list, each with its key, so the palette
  teaches the keys. *Done (2026-10-22):* worktrees, projects and the context worktree's scripts
  (fetched as it opens); recipes join with UX1.21's recipe runner.
- [x] **UX1.19 First run and home in the TUI** (R-UX-25) — M.
  - No config yet: `ptyro` opens `init` as a screen. Found agents, accounts and repos are
    checkboxes, and ⏎ writes the config. CLI `ptyro init` stays as the scripted form.
  - Outside any repo with no sessions: a home screen with recent and discovered repos (⏎ opens
    one, auto-registering it), who needs you, and PRs waiting.
  - *Done (2026-10-22):* `crates/ptyro-tui/src/onboard.rs`; the CLI marks the TUI it opens on
    a first session (`Options::welcome`); `H` and `first.run` any time. A TUI test ticks and
    writes; `tests/ux1.rs` opens a fresh `ptyro` on it once (SPEC §11.2h). The terminal checks
    and shell extras of `ptyro init` are the health badge's (UX1.20).
- [x] **UX1.20 Health badge** (R-UX-24) — M. The doctor's findings appear as a status-bar
  badge, and a key opens them, each with a fix: add the `shell-init` line (after a yes), tmux
  options, an agent not logged in (`profile login`), broken hooks, or a newer installed binary
  ("upgrade the daemon live? `u`"). *Done (2026-10-22):* `crates/ptyro-tui/src/health.rs`: the
  doctor in the background, the TUI's own shell-init check, `M` with a fix per finding, and
  `run_cli` for the daemon's and integrations' commands (SPEC §11.2h).
- [x] **UX1.21 TUI parity gaps** — L, split as UX1.0 lists them. Today (2026-10-22) the TUI
  cannot:
  - run a recipe, or create a change set;
  - run `gc` or archive;
  - restore a checkpoint;
  - `wt pair` / `unpair`;
  - manage profiles or log in;
  - pair a phone (render the QR in an overlay);
  - start `serve`.

  Each gets a palette action and, where it is frequent, a key or a row-menu entry.
  *Done (2026-10-22):* the frequent ones native; the long tail through
  `crates/ptyro-tui/src/cli_actions.rs` (a `ptyro …` template per action, its words from the
  selection, a pick or a question, run in a split). `docs/tui-parity.md` has no gaps, and the
  check is strict by default now (SPEC §11.2h).
- [x] **UX1.22 Interactive tour** (R-UX-26) — S. `ptyro tour` (and the first run's last step)
  does the steps with a fake agent in a throwaway repo: new task, answer a prompt, review the
  diff, finish. It replaces the pages.
  *Done (2026-10-23):* `crates/ptyro/src/tour.rs` runs a ptyro of its own (its own home, your
  `[ui]` and `[keys]`, a demo repository, the fake agent in tour mode) and deletes it after;
  `crates/ptyro-tui/src/tour.rs` is the coach, five steps that move on when done (task, answer,
  review, finish into main, clean up). From a TUI, `help.tour` steps aside for the tour and
  comes back. It needed, and got: integrated worktrees count as shipped (`in main`, `F`/`x`
  clean up; before, only a merged PR did, and `F` on one reopened the finish picker); one-key
  choices in the finish picker; a fake agent that commits when finish asks. `tests/ux1.rs` takes
  the whole tour in a headless terminal in about 6 s, and a stale tour is swept by the next.

### Sidebar

- [x] **UX1.7 Drag to resize the sidebar** — S. SPEC §11 says the sidebar is resizable, but
  today only `[ui] sidebar_width` sets it. Divider drag (M2.15) covers splits between panes
  only. Dragging the sidebar's right edge sets the width, kept within 12–80 and saved with the
  workspace's view like the rest of the layout.
- [x] **UX1.8 Sidebar width keys** — S. With the sidebar focused, `<` / `>` narrow and widen
  it a column at a time. These match the pane-resize keys after the prefix, and both are free
  in the sidebar. They share the 12–80 clamp and the saved view with the drag above.
  *Done (2026-10-22, with UX1.7):* `App::set_sidebar_width` (12–80, the panes keep 21 columns),
  `Drag::Sidebar`, `sidebar.wider` / `sidebar.narrower`; one TUI test covers the drag, the
  clamps and the keys (SPEC §11.2h).

Suggested order: UX1.23 → UX1.0 → UX1.1–1.2 → UX1.4–1.8 → UX1.9, UX1.24, UX1.17 → UX1.14–1.15 → UX1.12 →
UX1.19 → UX1.3 (after its spike) → the rest. Of what's open: UX1.25, UX1.26, then UX1.22 (the
tour can then show the quick terminal).

---

## WEB1 — Web parity (2026-10-23)

Goal: the web client (`ptyro serve`'s PWA, `web/src`) is a first-class client beside the CLI
and the TUI (SPEC §1.3, owner 2026-10-23). Today (M9.3) it lists sessions with their status,
shows a live terminal, sends replies and keys, answers permission prompts, shows the inbox and
structured chats, and takes push notifications. It can't start, stop or restart anything, or
touch worktrees, projects, review and PRs, runs, change sets, profiles or settings. R-UX-31.

**Done (2026-10-24): all of WEB1.** 0 web gaps in `docs/parity.md`, and `make parity` fails on
one. The device needs `--scope full` for the whole app (`control`: answer, type, stop; the pages
that change the machine say so). *Not checked here:* the app on a real phone.

**Done when:** from a phone, with only `ptyro serve` and a paired device, you can do the UX1
demo (start a task in a new worktree, answer it, review its diff, finish it into a PR, clean
up), and `make parity` fails CI on a CLI command with neither a web path nor a waiver.

- [x] **WEB1.0 The parity check covers the web** — S. `docs/tui-parity.md` becomes
  `docs/parity.md` with a web column (`web: <view or button>`, `waived:`, or `gap: WEB1.x`), and
  `make parity` (`make tui-parity` stays as an alias) checks both columns against the command
  tree. Web gaps fail only with `STRICT=1` until WEB1 is done, then always, like UX1.0 did.
  *Done when:* CI lists every web gap, and fails on a new command with no web row.
  *Done (2026-10-23):* `docs/parity.md` (moved from `docs/tui-parity.md`) has a web column; a
  web action is a control registered in `ACTIONS` in `web/src/app.ts` (its tooltip), which
  `crates/ptyro/src/parity.rs` reads, so a cell can't name a control that isn't there. `make
  parity` (in `make test`, so in CI; `make tui-parity` is the same) fails on a command with no
  web cell or a bad one, and prints the web gaps counted by task; `WEB_STRICT=1` fails on them.
- [x] **WEB1.1 Audit** — S. Fill the web column for every command: what the web does today,
  else a gap with the WEB1 task that closes it. Write the result to the table and to this
  milestone.
  *Done (2026-10-23):* 183 commands. The web does 10: `attach` and `read` (a session's live
  screen or chat; its scrollback is a WEB1.2 gap), `list` and `status` (the session list),
  `answer` (Allow, Always, Deny), `send` (the reply box, the key bar), `inbox` and `msg ls`,
  `pair` (this device's half) and `devices push-test` (turning notifications on). 22 are waived
  (another program runs them, or they only make sense on the computer: `serve`, `proxy`,
  `completions`, `shell-init`, `daemon start`, and the TUI's waivers). 151 are gaps, by task
  below. Found on the way: the empty session list says "Start one with `ptyro new` on your
  computer" (WEB1.2 gives it the action instead).
- [x] **WEB1.2 Sessions** — M. New task (the UX1.9 box), new session, stop, kill, restart,
  resume, hibernate, rename, retitle, adopt, summarize, explain, mute; the row menu's actions as
  a session's menu. From the audit (20): `new`, `stop`, `kill`, `restart`, `rm`, `rename`,
  `retitle`, `resume`, `hibernate`, `convert`, `adopt`, `shell`, `summarize`, `broadcast`,
  `events`, `mute`, `msg send`, `verify`, `replay`, `export`; and `read`'s scrollback.
  *Done (2026-10-24):* the web app got a kit (sheets that slide up on a phone, menus, forms,
  caches that re-render as data arrives), a router with a tab bar, and a data model fed by the
  daemon's events. **＋** on the Sessions tab is the new-task sheet (the task, the agent, and
  where: a new worktree from the main branch, a PR, an issue, a branch or your changes; an
  existing worktree; a shell or a command), asking about the project's scripts and a profile
  guard like the TUI does. A session's **⋯** is the row menu: stop, kill, restart, resume,
  hibernate, convert, adopt, rename, title, summarize, why this status, mute, message, verify,
  a shell in its worktree, scrollback (coloured, searchable), events, replay (a canvas player,
  scrubber, 1–8×) and saving the recording; ☑ marks several sessions to type into at once;
  *Earlier sessions* lists what ended. New daemon requests `Agents`, `Replay`, `Export`; the
  welcome carries the device's scope (protocol 1.14, SPEC §6.4). *Found on the way:* `Kill` and
  `Remove` were `full` though the scope's own description said `control`.
- [x] **WEB1.3 Worktrees and projects** — M. The sidebar's tree, a new worktree (from a PR,
  an issue, a branch, your changes), finish, archive, restore, remove, scripts, ports; projects
  add, trust, pin. From the audit (40): `project` (add, discover, suggest, ls, show, rm,
  trust, untrust, config, pin, unpin), `wt` (new, ls, rm, status, pair, unpair, run, open,
  lock, unlock, rename-branch, retitle, finish, archive, restore, archives), `gc`, `ws` (ls,
  new, set, rm, rename, add, remove), `lease ls`, `radar`, `checkpoint` (ls, diff, restore).
  *Done (2026-10-24):* the Projects tab is the sidebar's tree (workspace chips, each project's
  worktrees with changes, PR and sessions, ＋ Task); a project's page (path, remote, pin,
  scripts with a review-then-trust, configuration with where each value comes from,
  suggestions, workspaces, forget); a worktree's page (sessions, status, ⋯: editor, run script,
  pair mode, lock, title, rename branch, archive, remove, which offers to archive instead when
  it holds unsaved work; Finish: a PR or merge into main; Checkpoints), Archived, 🧹 clean-up,
  Workspaces, Leases and the collision Radar. New daemon requests `Editors`, `WorktreeOpen`
  (control), `ProjectConfig`.
- [x] **WEB1.4 Review and ship** — L. The diff inspector (comments to the agent), commit, PR
  and checks, integrate, the review queue. From the audit (19): `wt diff`, `wt log`,
  `wt commit`, `wt integrate`, `review` (add, ls, rm, send, queue, done), `pr` (create,
  status, checks, fix, automerge, watch, reply, open), `watch-pr`.
  *Done (2026-10-24):* a worktree's **Changes** tab is the diff inspector (what to diff against;
  per file and hunk; tap a line to leave a comment that shows under it; one bar to send them to
  the agent as a prompt or clear them; Commit… with the files to pick, or ask the agent to);
  **Commits** (and Merge into main: rebase or cherry-pick, push); **Checks** (the PR, its
  checks with links, open one, fix the failing, auto-merge, watch, reply); More → Review queue,
  with ⎘ to open a PR's worktree or make one on it.
- [x] **WEB1.5 Runs and change sets** — M. Recipes, fan-out compare and pick, gates, change
  sets and their merge train. From the audit (42): `fanout`, `compare`, `pick`, `discard`,
  `iterate`, `run` (ls, show, events, cancel, retry, fork, lead), `recipe` (ls, show, run),
  `gate` (ls, resolve), and every `cs` command but the agents' own (23).
  *Done (2026-10-24):* the Runs tab (open gates on top with their options and a note; runs;
  ＋ a fan-out, a recipe or a lead; 📜 recipes with their variables and source), a run's page
  (steps and why they ended, retry, fork, events, cancel), the compare view (each candidate
  ranked with its tests, judge and reasons; take it by merge, cherry-pick, PR or some files;
  follow up; discard) and the Sets tab (a set's members with what to do about each issue, its
  gates, the contract with its history, diff and an editor that records a revision, approve or
  send back, ledger, checks, checkpoints and restore, overlay, commit, push, PRs, land, add,
  drop, remove). Both poll while open.
- [x] **WEB1.7 TLS by default for `ptyro serve`** (R-REM-11; owner, 2026-10-23) — M. Today
  `serve` speaks plain HTTP on loopback or Tailscale and relies on Tailscale HTTPS or a reverse
  proxy for TLS; any other address needs `--insecure` (tokens in clear).
  - **Default: HTTPS with a certificate ptyro makes.** On first use, a small local CA and a
    server certificate for `localhost`, the loopback addresses, the host name, its LAN
    addresses and its Tailscale name. Kept under `<data>/serve/tls/` (0600) and re-issued when
    the addresses change. `--cert`/`--key` (and `[remote] tls_cert`/`tls_key`) use your own.
  - **Phones trust it once.** Browsers reject a self-signed certificate for PWAs, service
    workers and push. `ptyro pair` offers the CA (a QR code, and a download at `/ca.crt`), and
    `docs/remote.md` covers installing it on iOS and Android. The pairing QR carries the
    certificate's fingerprint, so the page can warn on a mismatch.
  - **Plain HTTP only where TLS ends earlier, or on `--insecure`.** `--tailscale` and
    `trusted_proxy = true` put TLS in front and talk HTTP to `127.0.0.1`, as today.
    `--insecure` is plain HTTP anywhere, with the warning it has now.
  - **`--local`: the local network without Tailscale.** Listen on every interface, but accept
    only peers on loopback, private (RFC 1918, IPv6 ULA) and link-local addresses, over TLS.
    Today that takes `--insecure`. *(Decided 2026-10-23: LAN peers only, loopback and tailnets
    included, always over TLS; plain HTTP stays `--insecure`'s.)*
  - The health badge and `ptyro doctor` flag a certificate that is about to expire, and a
    `serve` running on plain HTTP off loopback.
  - *Done when:* `ptyro serve --local` on a LAN, with the CA installed on a phone, installs the
    PWA and gets push with no browser warning. Tests cover certificate making and renewal, the
    peer filter, and HTTP being refused off loopback without `--insecure`.
  - *Done (2026-10-23):* `crates/ptyro/src/tls.rs` and `serve`: HTTPS by default with a local
    CA (made once, `ca.pem` never changes) and a server certificate it signs (397 days, renewed
    with < 30 days left or a missing name, at start and every 12 h while running), `/ca.crt`,
    `--local` (every interface, local peers only, over TLS), `--cert`/`--key` and `[remote]
    tls_cert`/`tls_key` for your own (re-read every 12 h). Plain HTTP only behind `--tailscale`,
    a detected `tailscale serve` or `trusted_proxy` (and then on loopback only), or with
    `--insecure`. `ptyro pair` points at the running `serve`'s `https://` address
    (`state/serve.json`) and says how to trust the CA, with its SHA-256; `docs/remote.md` has
    the iPhone, Android and desktop steps. `ptyro doctor` and the health badge warn on plain
    HTTP off loopback and on a certificate that wasn't renewed. Tests: certificate making,
    renewal, a lost CA, key modes, the peer filter, names; `tests/m9.rs` speaks real TLS
    (trusted for `localhost` and `127.0.0.1`, refused for another name, `/ca.crt`, plain HTTP
    unanswered, the WebSocket over `wss://`, `pair`'s `https://` link) and serves your own
    certificate. `curl` over this machine's LAN address with `serve --local`, trusting only the
    CA, gets in. **Not checked here:** a real phone installing the PWA and getting push; that's
    the owner's to try. **Dropped:** the pairing QR carrying the fingerprint for the page to
    check, since a page can't see the certificate its own connection uses; `pair` prints the
    fingerprint for you to compare in the phone's certificate details instead.
- [x] **WEB1.6 Settings and health** — M. Profiles and logins, workspaces, the health badge and
  its fixes, the config (validated as `ptyro config edit` does), quit (`app.quit`). From the
  audit (30): `notify test`, `usage`, `integrations` (ls, install, uninstall), `profile` (ls,
  show, new, rm, rename, login, sync, detect, doctor), `devices ls`, `devices revoke`, `pair`
  for another device, `init`, `doctor`, `tour`, `config` (edit, check, show, path), `daemon`
  (stop, restart, status, logs, upgrade, install-service, uninstall-service).
  *Done (2026-10-24):* the More tab: this device (its scope, notifications and a test), Health
  (every `ptyro doctor` check with its fix: log in, edit the config, restart…), Usage meters,
  Devices (list, revoke, pair another with a link and a QR code drawn by `web/src/qr.ts`),
  Profiles (new, find my accounts, log in, sync, check, rename, remove), Configuration (an editor
  checked as `config check` does, applied at once), Integrations, the Daemon (status, logs,
  upgrade, restart, stop, the login service), Set up (the first run: agents, accounts,
  repositories) and the Tour. What a browser can't do itself goes through `POST /api/host`
  (`crates/ptyro/src/host.rs`; `full` devices only), which shares the CLI's own functions
  (`profiles.rs`, `doctor.rs`, `config.rs`). The tour is the real one: a throwaway ptyro with its
  own `serve` on a free local port, opened in a new tab with a coach that follows the same five
  steps and ends by deleting it all; it was walked through for real (task, Allow, diff, merge,
  archive, end). A `full` device may now pair and revoke devices. `ptyro pair` says what the scope
  it made may do. `make parity` now fails on web gaps (`WEB_STRICT=0` only lists them).

- [x] **WEB1.8 A real terminal in the web** — L. (owner 2026-10-24; done 2026-10-24) Today the web draws the
  daemon's screen frames to a canvas (M9.3), so it *shows* a session live, but it can't *drive*
  one: the only input is the reply box (`SendText` + Enter, a line at a time) and a key bar. Make
  the session view a terminal you type in: every key goes to the session as it is pressed
  (the daemon's encoder, so DECCKM, kitty flags and bracketed paste are right), paste, IME, the
  phone's soft keyboard with a modifier row (Esc, Ctrl, Alt, Tab, arrows), mouse (SGR, when
  the app asks), scrollback with touch/wheel scrolling, selection and copy (OSC 52 included),
  a follow-the-cursor/fit mode, and resize that follows the viewport when this device has
  `control` scope. Starts with a spike:
  - *(spike)* **Consume or build?** Candidates: xterm.js (MIT; wants a raw byte stream, which
    the protocol doesn't send the web, and would be a second emulator beside the daemon's),
    a libghostty-vt WASM build (a second emulator, and Zig in the build), and our own: the
    daemon already emulates and sends row deltas, so what's missing is input, scrollback,
    selection and a faster draw loop, not parsing. Lean: **our own**, extending
    `web/src/screen.ts` and the canvas drawer (no dependencies, in keeping with §16.4's embedded,
    zero-third-party app). The spike measures a deltas-only renderer against xterm.js on a phone
    (latency per keystroke, `htop`/`nvim`/Claude redraw, battery) and writes the verdict into SPEC
    §16.4 / §20. Check the idea funnel (RESEARCH.md Part III) first, and add the options there.
  - *Done when:* from a phone, `nvim` and `claude` are usable by keystroke, scrollback and
    selection work, and the web test (`web/test`) types into a real session and compares it with
    `ptyro read`.
  *Done:* **our own**, in `web/src/term.ts` (+ DOM-free `keys.ts`, `grid.ts`): every key as pressed
  through a hidden textarea (soft keyboards, IME, Option-as-Alt, Cmd stays the browser's), a key
  row with sticky Ctrl/Alt/Shift and held-to-repeat arrows, paste, focus events, mouse when the
  program asks (Shift selects), the wheel as arrows in full-screen programs, scrollback with
  momentum over a frozen `ReadScrollback` document, selection (word, line, drag, long-press, edge
  scroll) and copy (wrapped lines joined), OSC 52, find, links, bell, resize-to-screen (devices
  with `control` scope may now take control and size a session, protocol 1.17), only changed rows
  painted. Spike verdict and numbers in SPEC §20.5 (xterm.js and libghostty-vt WASM rejected: a
  second emulator each). Tests: `web/test/term.mjs` (keys, soft keyboards, words, selection, links,
  find) and m9's `the_web_terminal_types_into_a_real_session` (the keys the page sends reach a raw
  session byte for byte; a read-only device can't type; select-all equals `read --scrollback`),
  `a_control_device_may_size_a_session_and_a_watching_one_may_not`. *Not checked:* a real phone's
  soft keyboard and touch gestures (the touch paths are written to the pointer-events and
  `beforeinput` standards and were exercised with a mouse, synthetic wheel events and the
  `type` action, not a finger), xterm.js side by side, battery.
- [x] **WEB1.9 The web server starts with the daemon, as a setting** — S. (owner 2026-10-24; done 2026-10-24)
  `[remote] serve = true` already makes the daemon supervise `ptyro serve --managed` (M9.2, SPEC
  §16.3), but nobody finds it: it is a config key, off by default, with no UI. Make it a setting
  you can turn on (the config panel, CFG1; `ptyro init`'s question; `ptyro daemon start --serve`;
  the web's own settings, WEB1.6), show in `ptyro daemon status` and the health badge whether it
  is up and at what URL, and say what turning it on changes (a listening port; `pair` next).
  *Decision to record:* keep it a supervised child process rather than build it into the
  daemon. The daemon owns every PTY and is local-socket-only by design; the network-facing
  HTTP/TLS code belongs in a process that can crash, restart and be killed for a live upgrade
  without touching a session. The user-visible result is the same ("the web is up when the
  daemon is"). *Done when:* a fresh install answers "yes" to one question and the phone can
  pair after a daemon restart, with no `ptyro serve` typed.
  *Done:* `ptyro web on|off|status` (`--via tailscale|lan|here`, `--pair`), `ptyro daemon start
  --serve`, the `ptyro init` question (never answered by `--yes`), the TUI's `remote.web*` actions
  and the web app's More → Web app all flip `[remote] serve` through one function
  (`config::set_serve`) or the daemon's `Request::Web` (protocol 1.16). The supervisor wakes at
  once; `daemon status`, the doctor and the web page say whether it is up, where, since when, how
  it last ended and whether a by-hand `ptyro serve` holds the port. New key `[remote] tailscale`.
  Tests: `the_web_app_is_a_setting_the_daemon_keeps`, `only_a_full_device_changes_the_web_apps_server`,
  `serving_the_web_app_is_one_setting…`. *Since:* `remote.serve` and `remote.tailscale` are in the CFG1 panel. *Not done:* a QR code on
  the TUI's `remote.web_on` (it prints `ptyro pair` as the next step).

- [x] **WEB1.10 Zoom the web terminal on a phone** — S. (owner 2026-10-29; done 2026-10-29; R-REM-14)
  A wide session fitted to a phone's width is 5 px text, and the only way to change it was Aa →
  Bigger text, a pixel per tap. *Done:* pinch to zoom (continuous, anchored under the fingers,
  pinching in past fitted is fitted), a two-finger tap for fitted ⇄ full size, Ctrl+wheel and a
  trackpad pinch scaled the same way, Safari's gesture events, a size badge, Aa → Size it
  automatically; a new default, *automatic* (fitted while 9 px or more, else 1:1), and a one-time
  hint on touch screens. The box pans itself both ways (`touch-action: none`), so a pinch never
  zooms the page; a tall 1:1 screen scrolls before the history. Client only: nothing on the
  server changes. Tests: `web/test/term.mjs` (fit, automatic, pinch, the drag split) and
  web_e2e's `zoom` (a phone-sized headless Chrome: real two-finger touches zoom in, pan both
  ways, zoom out to fit, two-finger taps, kept after a reload, the page's own scale stays 1).
  *Not checked:* a real iPhone and Android phone by hand.

- [x] **ACC1 Who can reach the web app is one obvious setting** — S. (owner 2026-10-28; done 2026-10-28)
  `[remote]` had five settings that decided where the server listens and how (`listen`,
  `tailscale`, `local`, `insecure`, `trusted_proxy`), and two of them contradicting each other
  (`tailscale` and `local`) made the server exit with an error only its log showed, while
  `curl http://host:7091` said "no port open". The owner's rule: HTTPS always, port 7091 unless
  changed, and a dropdown of `localhost` | `tailscale` | `open`. Now AGENTS.md's Principle of
  Obviousness.
  *Done:* `[remote] access` (a dropdown in the TUI and web panels, a word on the CLI: `ptyro
  config set remote.access`, `ptyro web on --access`, `ptyro serve --access`) and `[remote] port`
  (also in the panels) replace the five. `tailscale` binds loopback and this machine's Tailscale
  addresses only, and picks up Tailscale starting later; `open` binds every interface. Always
  HTTPS (no `--insecure`, no `trusted_proxy`, no `tailscale serve` front: the phone trusts ptyro's
  certificate once). Old files are read as what they meant and rewritten by `ptyro web on`. The
  web app's More → Web app shows who can reach it with a Change button; `ptyro web status`, the
  doctor and the pairing note say it and how to change it. SPEC §16.3 has the details.
  *Not done / by design:* `ptyro serve --loopback-http` (hidden; `PTYRO_LOOPBACK_HTTP=1`) is plain
  HTTP on 127.0.0.1 for the tour and the tests only; a TUI action that asks the three questions
  when turning the server on (the panel's dropdown is the way there).

Suggested order: WEB1.0 → WEB1.1 → WEB1.7 (phones need it) → WEB1.2 → WEB1.3 → WEB1.4 → the
rest (WEB1.8's spike can run any time; WEB1.9 is small and can go first). From WEB1.0 on, every
new feature in any milestone ships with its web part.

---

## CFG1 — One configuration panel (2026-10-24)

Goal: every configuration option can be found and changed from inside ptyro, with no
hand-editing of TOML (owner 2026-10-24). Today `ptyro config edit` opens the file in an editor
(commented, validated on save); the panel is the front door for people who don't want to know
the keys.

**The rule going forward:** a new configuration option isn't done until it is in the panel
(and the web's), like the CLI/TUI/web parity rule (SPEC §1.3). The panel reads the schema, so
the cost of that rule is a description and a type on the key, not UI code.

- [x] **CFG1.0 A schema the panel reads** — M. *Done 2026-10-24.* One description per key in
  `ptyro-core`'s `settings.rs`: section, kind (bool, number with a range, text, path, one of,
  several of, a list, a command, a duration, a size, a time window, a colour, an address, a
  secret, a table), one line of help, when a change applies (`live`, `next`, `restart`),
  advanced or not, and which sink type a field is for. Defaults come from `Config::default()`,
  not a second copy. `ptyro config edit`'s first file is generated from it (every ordinary
  setting, commented out, with its help). A test walks every config struct and fails when a
  field has no entry or an entry has no field; others check each choice loads, each default is a
  choice, and every default typed back gives the same config. Edits are text to text
  (`set|unset|add|remove|rename`), keeping the file's comments and order, validated whole before
  anything is written. SPEC §13.7. Agent commands, env and profile secrets stay in the file
  (`opaque`): the panel opens it at their table.
  - Made true on the way: `daemon.log_level` is read (it never was), live, with `PTYRO_LOG`
    winning; a `[remote]` change starts the supervised web app again with it; `daemon.log_level`
    is validated.
- [x] **CFG1.1 The TUI panel** — L. *Done 2026-10-24.* `C-q C` (not `,`, which renames) and a
  `setting <key>` entry in the palette for every setting. Sections on the left with how many you
  changed, settings on the right with the value, its default, where it comes from (and the line)
  and when a change applies. `/` searches keys, help and values; `m` shows only what you
  changed; `A` the advanced ones. Edit by kind: ⏎ or space toggles a switch; a list of choices
  (the theme shows as you move over it, `Esc` puts it back; the action list for a key binding
  is searchable); a set toggles each choice; numbers step with `+`/`-`; a box checks the value
  against the real parser as you type and stays open with the reason; keys are captured by
  pressing them (`ui.prefix`, a new binding). Agents, themes, editors, key bindings, notification
  services and a repository's run scripts and prompts are added (a service asks for what its
  type needs, and is written whole), renamed and removed; profiles run `profile.new|rename|
  remove` (they set up account folders). `r` resets, `u` undoes. A repository's own sections
  follow yours, saving to `.ptyro.local.toml` or, with `s`, the committed `.ptyro.toml`. A
  setting that needs a daemon restart says so and `!` does it. A config that doesn't load
  still opens, on defaults, with the reason. *Tests:* 22 panel tests, and an end-to-end one that
  drives the real TUI in a terminal: a switch, a choice, a number and a list change, the file
  keeps its comments, and the running daemon uses the new `discover.roots`.
- [x] **CFG1.2 CLI parity** — S. *Done 2026-10-24.* `ptyro config list [section] [--changed]
  [--json]`, `get [--explain]`, `set`, `unset`, `add`, `rm`, `rename`, `schema` (all with
  `--project [name]` and `--shared`), `edit [key]` opens the file at that setting; keys
  complete in the shell; a wrong name says what you probably meant. `parity.md` rows for each.
- [x] **CFG1.3 The web panel** — M. *Done 2026-10-24.* More → Settings: sections (two panes on
  a wide screen), search, Changed and Advanced filters, a repository picker with Mine/Shared,
  and a control for each kind (a switch, a select with what each choice means, a number, a box
  checked as you type, a list one per line, colours with a picker, press-the-keys, sets as
  checkboxes). Add, rename and remove with forms that ask for what a new thing needs; an Undo on
  every change; a banner with Restart now for settings that need it; the raw file one tap away
  and openable at a setting. Host calls `settings.schema|view|apply|restore` (full scope).
  Built once per route and updated in place, so typing survives the app's re-renders. Driven
  in Chrome against a sandbox: a switch, a refused number with its reason, undo, search, an
  agent added, a repository's script written to `.ptyro.local.toml`.

*Not done:* the web panel and the TUI panel weren't tried on a phone or in other terminals than
the test one; secrets typed into the panel are stored as written (use `!program args` to keep
them out of the file).

---

## NOTE1 — The scratchpad (2026-10-24)

Goal: one always-available notepad for ideas and bugs you're working, that survives every
session and restart, opens in your editor in one key, and is plain text that shells and agents
can find (owner 2026-10-24, R-UX-32). The CLI, the TUI and the web are all first class (SPEC §1.3).

**Design.**
- **One file, plain text.** `<data>/scratchpad.md` (`[scratchpad] path` moves it, e.g. into a
  synced folder or a git repo). Markdown, so checkboxes and headings work, but nothing needs
  them. ptyro never owns the only copy: it is a file you can `cat`, `grep` and back up.
- **`PTYRO_SCRATCHPAD`** is set in every session ptyro starts (agents, shells, the quick
  terminal, recipes, scripts), next to `PTYRO_SESSION_ID` (SPEC §5.1 env table). Only `[scratchpad] path`
  moves the file; the variable is never read as an override (a daemon started inside another ptyro
  would adopt that one's pad). Agents are told
  nothing by default; an agent that finds the variable can read the pad, and `ptyro scratchpad
  add` is the polite way to write to it.
- **Never lose a word.** Writes from ptyro are atomic appends or whole-file replaces with a
  revision check; a snapshot is kept before every change from the web or the CLI, and daily
  (`<data>/scratchpad.history/`, 30 days, `[scratchpad] keep`), so `ptyro scratchpad restore`
  undoes a bad merge or an agent's mistake.
- **Editing is the editor's job.** The pad opens in the default editor (`[scratchpad] editor`,
  else the `[editors]` default, else `$VISUAL`/`$EDITOR`, else `nvim`/`vim`/`nano`, whichever is
  found). nvim and vim start with `autoread` so an append from elsewhere appears without a prompt.

- [x] **NOTE1.0 The file, the variable and the CLI** — S. The path, creation on first use with a
  short header explaining itself (`# Scratchpad`, how to add to it), `PTYRO_SCRATCHPAD` in every
  session's environment (and `PTYRO_SCRATCHPAD` honoured as an override of the path), and
  `ptyro scratchpad`:
  - no arguments: open it in the editor (waits, like `git commit`; from a ptyro pane it opens
    the pane, NOTE1.1);
  - `path`, `cat` (`--tail N`), `edit`;
  - `add <text…>` (or stdin: `git diff --stat | ptyro scratchpad add -`): appends a stamped bullet
    — `- [ ] 2026-10-24 14:02 · ptyro/bugs-roadmap-requests · <text>` — with the time, and the
    worktree and session it came from when run inside one (`--no-stamp`, `--section Bugs` to
    append under a heading, created if missing);
  - `todo [--json]`: the open `- [ ]` items, with line numbers; `done <n|text>` ticks one;
  - `log` and `restore [rev]` for the history; `--json` on all of them.
  *Done when:* a test starts a session, finds `PTYRO_SCRATCHPAD` in its environment, appends from
  it, and `cat`s the line back; the file survives a daemon restart and a live upgrade.
- [x] **NOTE1.1 The pane** — M. A key (chosen with `docs/keys.md` in hand; also the palette and
  the home screen) brings up the scratchpad in the editor, **in its own pane like the quick
  terminal** (UX1.25): one editor session for the pad, started once and kept running, so the
  cursor, scroll and undo are exactly where you left them. The same three steps as the quick
  terminal (hidden → show and focus; shown → focus; focused → hide), the same drawer
  (`+` / `-` resize), and it follows you across worktrees and projects, since there is only one.
  `[scratchpad] mode = "drawer" | "popup" | "pane"`: a centred popup over everything (a
  floating window about 80% by 70%, closed with the same key), or a normal pane in the sidebar's
  list. The session is kept out of the sidebar's counts and numbering as quick terminals are.
  If the editor dies, the next press starts it again; if no editor is found, `init`'s
  "found tools" line and the error offer to pick one.
  *Done when:* a TUI test types into the pad, hides it, switches worktree, shows it, and the text
  and cursor are there; killing the editor and pressing the key brings it back.
- [x] **NOTE1.2 Capture from anywhere** — M. The point of a scratchpad is that adding to it takes
  no thought:
  - a one-line **quick add** box (`Ctrl-Q` + the pad key with Shift, or the row menu's "note this")
    that appends without opening the editor, stamped with where you were;
  - in copy mode, a key sends the selection to the pad (quoted, with its session and time);
  - on a session row, "note this" adds a line pre-filled with the task or the agent's last message;
  - when a gate, a failed check or a blocked agent needs a thought you can't give now, "note for
    later" adds it as an item that links back (`ptyro://session/<handle>`).
  *Done when:* each of these is a tested key path, listed in `docs/keys.md` and `docs/parity.md`.
- [x] **NOTE1.3 Items become work** — M. A `- [ ]` line is a task waiting to happen.
  - `ptyro scratchpad start [n|text]` (TUI: `⏎` on an item in the pad's **picker**, a fuzzy list of
    open items over the editor) starts a UX1.9 task with the item as the prompt, in a new worktree
    on the current project; the item is tagged `[wt:<name>]` so it's traceable.
  - When that worktree's PR merges or the worktree is cleaned up, the item is ticked (`- [x]`, with
    the PR number) — `[scratchpad] tick_on_finish`, default on.
  - The sidebar's footer and the home screen show the open count (`✎ 7`); the health badge doesn't.
  - `ptyro mcp` exposes `scratchpad_read`, `scratchpad_add` and `scratchpad_todo` to a lead agent
    (M7.x), writes stamped with the agent, and shown dimmed in the pad's picker so you can tell
    your notes from theirs.
  *Done when:* a test adds a bug as an item, starts it as a task, finishes the worktree, and sees the
  item ticked with the PR.
- [x] **NOTE1.4 Protocol and live sync** — S. `scratchpad.get`, `scratchpad.put` (with the revision
  it was based on; a stale one is refused with the current text), `scratchpad.append`,
  `scratchpad.history`, `scratchpad.restore`, and an event `scratchpad.changed` from a file watcher
  (`notify`, so an edit from any program reaches every client). Scopes: `read` reads, `control`
  writes. Writes from the web and agents never silently overwrite: three-way merge on the last
  revision seen, and on a conflict both texts are kept with markers.
  *Done when:* a test edits the file from outside and a connected client sees the event.
- [x] **NOTE1.5 The web** — M. A **Notes** view (WEB1.x, same change): the pad as an editable
  document that autosaves and merges as NOTE1.4 says, with a Markdown preview toggle in which
  checkboxes tick with a tap, a find box, and a history sheet to restore from. On the session list
  a **quick-add** box and the open-item count. The PWA is a **Web Share Target**
  (`share_target` in the manifest): sharing text, a link or a screenshot's text from the phone's
  share sheet appends it to the pad. Works offline: edits queue in IndexedDB and merge on reconnect.
  *Done when:* from a phone, share a link into the pad, tick an item, and see both on the
  desktop's open pane without reloading.
- [x] **NOTE1.6 Configuration, docs and tests** — S. `[scratchpad]` (`path`, `mode`, `editor`,
  `keep`, `tick_on_finish`) in the schema and the panel (CFG1), a README section, `docs/keys.md`,
  `docs/config.md`, `docs/scripting.md` (the variable and `add` for hooks and scripts), the
  parity rows, a `make` target if any fixture needs one, and SPEC §5.1 (the variable) and §16 updated.
- [-] **NOTE1.7 A scratchpad per project** — M. *Promoted 2026-10-26 (R-UX-33; the owner asked for a pad
  per project), built the same day, and dropped the same day: [-] dropped 2026-10-26: the owner
  found several pads too confusing; one global pad; the code was removed in v0.0.10.* It had a
  pad per project at `<repo>/.ptyro/scratchpad.md`, git-excluded, found by `PTYRO_PROJECT_SCRATCHPAD`,
  picked by where you were, with `--global` / `--project`, a switch key (`C-q g`) and web tabs.
  Shipped in v0.0.8 and v0.0.9, gone in v0.0.10 (protocol 1.18 stays the number; see SPEC §6.4 for
  how the wire stays compatible). Pad files that exist in repositories are left alone.

**Done when:** you press one key anywhere in ptyro and are typing in your pad; from a shell
inside a worktree `echo "login times out on safari" | ptyro scratchpad add -` lands as a stamped
item; `⏎` on it starts an agent on it; the PR merging ticks it; and on your phone you share a
link into it and see it in the desktop pane.

**Done (2026-10-24): NOTE1.0–NOTE1.6.** SPEC §13.6 has the design; the
CLI is `ptyro scratchpad` (`pad`), `make scratchpad-demo` walks through it, and `docs/parity.md`
has its rows. How it differs from the plan above:
- **Keys:** `C-q ;` toggles the pad, `C-q '` adds a line, `C-q "` lists the open items (`+` and `=`
  were taken). In copy mode `a` sends the selection; in the inbox `n` notes an entry. In the items
  list, tick, show-ticked and editor are `Ctrl-X`, `Ctrl-A`, `Ctrl-E` (plain letters search).
- **Stamp format:** after the checkbox: the time, then the worktree in backticks, then `by` and the
  agent in backticks, then the words (`2026-10-24 14:02 · … · words`), so it parses without
  guessing; tags (`[wt:project/name]`, `(#42)`) go at the end.
- **Watching** is a 700 ms poll of the file's mtime and size, not `notify`: the same on Linux and
  macOS and on synced folders. History keeps every state for an hour, then thins out.
- **`start` on the web** was the one gap, and is closed: Start on an open item opens the new-task
  box with its text (`scratchpad.start`); the `✎ N` count is in the status bar (`[ui] status_bar`) and on the home screen, not a sidebar
  footer; agent-added items show `by <agent>` rather than dimmed.
- **Not done:** an item started where there is no project isn't tagged `[wt:…]`; the popup swallows
  mouse clicks rather than closing on a click outside; the web's Notes page and share target were
  type-checked and unit-tested but not tried on a real phone.
- **Also:** `ptyro doctor` checks the file and the editor; a lead's `ptyro mcp` has
  `scratchpad_read`, `scratchpad_todo` and `scratchpad_add`.

**Dropped (2026-10-26): NOTE1.7, a scratchpad per project.** Built, released in v0.0.8 and v0.0.9,
then removed in v0.0.10 at the owner's word: "multiple scratchpads is too confusing, let's go back
to the global scratchpad only". What it taught: a second place for notes made "where did I put
that" harder than it solved, and a command whose target depends on the directory (`ptyro
scratchpad add` from a worktree) surprises scripts. Left behind on purpose: a project pad's files
(`<repo>/.ptyro/scratchpad.md` and `.ptyro/scratchpad.history/`) and the `/.ptyro/scratchpad.*`
line in a repository's `.git/info/exclude`; nothing reads them. The README says how to move the
lines into the one pad.

**Removed (2026-11-17): the scratchpad and the inbox, pare-down batch 6.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): notes belong in your own editor, and "needs you" lives on
session rows and in notifications, with no separate history. Gone from every surface: `ptyro
scratchpad`/`pad` (edit, path, cat, add, todo, done, start, log, restore), `$PTYRO_SCRATCHPAD`,
`ptyro inbox`; the TUI's `scratchpad.toggle` (`;`), `.add` (`'`), `.items` (`"`), `.note`,
`.history`, the pad's drawer, popup and pane, copy mode's `a`, the home screen's pad line, the
status bar's `✎N` and `✉N`, `inbox` (`i`, now unbound) and its overlay; the web's Notes page
(`#/notes`), the share target and its offline queue, `#/inbox`, the header's ✉ and `g i` (the 🔔
that turns on push stays, as does More → Notifications); "start a worktree from this item"
(`WorktreeSpec.pad_item`). In the daemon: `scratchpad.rs`, the file watcher, the inbox table and
its fallback in memory; the notifier still delivers to every channel and announces each attention
as an `Alert` event, which is how a linked machine's alerts still reach you (M4.5, M4.6, MM1.B).
Protocol 1.44 retires 10 requests; store migration 9 drops `inbox`; `[scratchpad]` is a retired
key and `inbox` in `notifications.channels` is accepted and ignored (SPEC §13.8). The notes file
and its saved copies stay where they are (`ptyro doctor` says so; `ptyro uninstall` names them
before it removes the data directory). Also: `make scratchpad-demo` and its script, `note1.rs`,
`ptyro_core::scratchpad`, the TUI's `pad.rs`, `web/src/notes.ts` and `pad.ts`. `attention.next`
(`a`), peek (`p`), every `[attention]` setting, mute, quiet hours, Web Push, sinks and signed
links stay. RESEARCH: R-UX-02's inbox and the R-NOTE rows marked built and removed.

---

## UX2 — Found in use (2026-10-26)

Ideas the owner wrote in their own scratchpad (NOTE1) while using ptyro, taken in as tasks. Same
rules as everywhere: CLI, TUI and web, with the parity row.

- [x] **UX2.1 An About screen** — S. *From the pad, 2026-10-24.* Somewhere obvious (More → About
  on the web, `app.about` in the TUI and the palette, `ptyro about` or an extended `ptyro version`
  on the CLI): the version and protocol, the GitHub repository (a link that opens), the licence,
  where the config, data and logs live, and whether the daemon and the web app are running. It is
  the first place someone asks "which version is this?" or "where do I report this?".
  *Done when:* the same facts show in all three, and the version matches `ptyro --version`.
  *Done (2026-10-26):* `ptyro about [--json]` (`crates/ptyro/src/about.rs`): version and protocol,
  the repository and `/issues` links, licence, build (commit and its date from a new `build.rs`,
  target, binary, OS), where config, data, logs and the socket are, the daemon (a different
  version or protocol is flagged with `ptyro daemon upgrade` as the fix), the web app, the tools
  (the doctor's own git and agents checks, and `gh`), and a `report` block to paste. TUI: overlay
  `app.about` (`C-q I`, `I` in the sidebar, the palette, the which-key menu's last column, the help
  overlay's footer with the version): `j`/`k` pick a link or path, `⏎` opens it, `y` copies it,
  `c` copies all, `U` switches a differing daemon; the addresses are OSC 8 hyperlinks. Web: More →
  About (and the version at the foot of More), links with Copy, "Copy all, for a bug report",
  Upgrade the daemon; the `about` host operation feeds it. *Deviations:* `ptyro --version` is
  unchanged (the daemon's handoff parses it), so `about` is the longer form; the TUI gets the
  document by running `ptyro about --json` (like the health badge runs the doctor), so it reflects
  this machine's paths, not a `--remote` one; a web device below `full` sees the daemon's facts and
  the repository, issues and licence (constants in `web/src/data.ts`, tested against `Cargo.toml`)
  but not the build, paths of config/data or the tools; the OSC 8 links are written over the
  already-drawn cells after each frame, which terminals without OSC 8 simply show as text; not
  looked at in a real terminal or browser by the agent that wrote it.
- [x] **UX2.2 A pushed worktree stops looking dirty** — S. *From the pad, 2026-10-26.* After a
  commit and push the sidebar row still shows the count of modified rows (`+N −N ●`), because
  `diffstat` (`crates/ptyro-tui/src/ui.rs`) draws the diff against the base branch. Show what is
  left to do instead: clean and pushed reads as done (a quiet `✓ pushed`), unpushed commits as
  `↑N`, uncommitted changes as the `●`, and the line counts only while there is something
  uncommitted or unpushed. The web's rows and the home screen follow the same rule.
  *Done when:* commit and push in a worktree and its row changes to the pushed state within the
  next status poll, in the TUI and on the web.
  *Done (2026-10-26):* `RepoStatus` gains optional `unpushed` (commits on no remote, when there is
  no upstream and the repository has a remote) and `pushed`; `RepoStatus::left()` is the one rule:
  `● N` uncommitted, `↑N` unpushed, `not pushed ↑N` with no upstream yet, a quiet `✓ pushed` when
  committed work is all on the remote, and the `+N −M` counts only while something is left. The
  TUI sidebar row and pane header (`diffstat`), `ptyro wt ls`/`wt status` (a "to do" line, and the
  new fields in `--json`), and the web's worktree rows and page (`repoLeft`, `summary`) follow it;
  `shipped` (merged, integrated) shows nothing and an open PR's badge replaces `✓ pushed`. The
  help overlay and README carry the legend. *Refresh:* each linked worktree's watcher now also
  watches its own git directory (a commit) and the main repository's `refs/remotes` (a push), so
  the row changes within the 500 ms debounce, not the 10 s / 60 s poll (the end-to-end test pushes
  from git itself and sees `pushed` inside 8 s with no session in the worktree); the ship and
  finish paths already refreshed. *Deviations:* there is no separate TUI "home screen" worktree
  row (home lists PRs and repositories), so the web's Projects tab is the only other list; the
  per-base `N ahead` count was dropped from the one-line status in favour of `↑N`/`not pushed`.
- [x] **UX2.3 A shell opens as a panel when its project is not open** — S. *From the owner,
  2026-10-26.* Since UX1.25 `!` always put the quick terminal in a drawer under the focused pane,
  so a shell for project B showed up under a pane of project A. The drawer suits a project that
  is open; with nothing open for it the shell should be a panel of its own.
  *Done when:* `!` gives a drawer under a pane of the same project and otherwise fills or
  replaces the focused pane; two keys force either; `[ui] shell_style` sets what `!` does.
  *Done (2026-10-26):* `shell.here` (`!`) is smart (`auto`); `shell.drawer` (`C-t`) and
  `shell.pane` (`T`, also in the sidebar and the row menus) force one; `[ui] shell_style =
  "auto" | "drawer" | "pane"` is in the settings panel (TUI and web). Again hides a drawer or
  switches a panel back. The web has no split panes, so its shell is always its own page
  (`shell.here`, `shell.pane` tips). Not looked at on a real screen.

## UX3 — Daily flow (2026-10-27)

The owner asked for the smoothest, most obvious daily loop (RESEARCH R-UX-34…37). CLI, TUI and
web, with the parity rows.

- [x] **UX3.10 A repository that moved** — M. *From the owner's machine, 2026-11-19: `woa` moved
  from `~/dev/woa` to `~/external/dev/woa` (a symlink to an external disk); ptyro marked it
  missing and auto-registration registered the new place as `woa-2`, stranding `woa`'s trust,
  pin, workspaces and worktree history.* Protocol 1.53, SPEC §10.1:
  - `ptyro project move P PATH` (`relocate`), the TUI's `project.move` (row menu, palette, a
    form with the place found) and the web's ⋯ → Move…: the same repository only (records, root
    commits, remote; never another one, never a copy), keeping the project's id; worktrees
    linked to the new place with `git worktree repair`; one transaction.
  - Spotting: auto-registration offers the move instead of a duplicate (`ProjectInfo.moved_to`);
    `project add` asks (`--moved`, `--separate`); the TUI's toast and `missing` marker, the web's
    banner, `project ls`, `ptyro doctor` and Health offer it.
  - A duplicate already made (`woa-2`) is folded into the original by the same move.
  - The TUI's project row menu gains `project.move`, `project.leave` and `project.remove`
    (palette-only before); a missing project's leads with move, then forget.
- [x] **UX3.9 What the pare-down cut by accident, back** — M. *From an audit of v0.0.70 → v0.0.87
  (owner, 2026-11-19: "clone was a pretty useful shortcut and I'm worried we cut out a bunch of
  other useful ease of use facilities").* Every surface diffed against the decisions in
  `docs/review-2026-11/pare-down.md`; the gaps they didn't decide, fixed:
  - `gc` sees **squash-merged** worktrees (`Git::changes_in`), which went unseen once the PR
    poller was removed, and `wt rm` no longer refuses one whose commits are on no remote but
    whose changes are in the base (SPEC §10.8).
  - **Keep it** keeps (protocol 1.51 `GcKeep`): the web's was a toast, so the same worktrees came
    back and Health kept warning. `ptyro gc` `k` and `--keep-wt WT`, the TUI's `C-k` in the
    clean-up list, the web's Keep it (`worktree.keep`).
  - The web **🔔 and push** survive pairing again: the subscription is made again on connect
    when the permission is there, and the 🔔 follows the subscription, not the permission.
  - The web's **quick-new label** ("+ codex@work") is right after a reload again (restoring quick
    new missed `loadAll`'s lookup).
  - The palette's **theme lines** are back, and keep the pick (`ui.theme`).
  - Removed **subcommands and flags** of kept commands (`wt retitle`, `wt archive`, `wt finish`,
    `project discover`, `new --take-changes`, `chat new --preset`…) say what to use, as removed
    commands do; `chat retitle` no longer becomes a chat asking an agent "retitle …".
  - `ui.sidebar_detail`'s help no longer names the task line, gone since v0.0.71.
- [x] **UX3.8 You choose what fills a split; picks stay in the split; the kept split is back** —
  M. *R-UX-34, from the owner, 2026-11-18; amends UX3.1.* `v` / `s` ask what goes in the new pane
  (⏎ the clone, `+ new shell` beside an agent, or any session not on screen); a session you pick
  (sidebar, `/`, `1`–`9`, `j`/`k`, `a`) takes the focused pane in a split instead of the whole
  screen; something new still opens full sized, and the split it covers is kept again
  (`App.kept`, `SavedView.kept`) for `` ` ``. Before, a split could only hold clones and an agent
  beside a shell couldn't be made. TUI only: the web has no panes (`docs/parity.md` covers no
  CLI command here).
- [x] **UX3.1 Full-sized panels; splits only on request** — M. *R-UX-34.* Nothing ptyro opens
  lands in a split. A new session (`n`, `C-n`, `!`, the wizard), the quick terminal's panel, a
  tool (`$EDITOR`, `config edit`, a `ptyro …` command's output, a health fix) and a session picked
  that isn't on screen open full sized; a split layout they replace is kept whole, and `` ` ``
  (or picking one of its sessions) brings it back. `v`/`s` split with a clone of the session they
  split (same agent, profile and worktree, a fresh conversation; else a shell in its directory),
  with no picker. A split's pane whose session goes closes instead of showing another.
  *Done when:* with a split up, `n ⏎` shows the new agent alone and `` C-q ` `` restores the split
  as it was; `v` on an agent starts another of it beside it.
  *Done (2026-10-27):* `crates/ptyro-tui/src/screens.rs` (`place`, `kept`, `go_back`,
  `split_clone`, `spawn_tool`); the kept layout is saved with the view (`SavedView.kept`); an
  editor gives its screen back when it exits, a command's output stays until `` ` ``.
  `[ui] shell_style` now defaults to `pane`. The scratchpad's own `mode = "pane"` still splits:
  it is a mode you choose. The web has no splits. Not looked at on a real screen.
- [x] **UX3.2 Quick new** — S. *R-UX-35.* `session.again` (`C-q C-n`, `C-n` in the sidebar, row
  menus): another of what the workspace last started (agent@profile, a shell, a command; the
  default agent before anything) in the context's worktree, no questions. The daemon remembers it
  per workspace in `kv` (`SpawnSpec.again`, `.tool`; `LastLaunch`, protocol 1.19); tools, quick
  terminals and the scratchpad's editor don't count. `ptyro new --again`; the web's `+ claude`
  button on project and worktree pages and a session's ⋯. The which-key menu says what it starts.
- [x] **UX3.3 Created means shown** — S. *R-UX-36.* A new session, shell or worktree unfolds its
  project and worktree and is selected (`reveal`); one the tree can't place yet (its project's
  news still on the way) is placed when the news arrives (5 s). A new workspace is known from its
  reply, not its event (TUI and web).
- [x] **UX3.4 `!` is a new shell; the quick terminal is a worktree's** — S. *R-UX-37, amends
  UX1.25.* `shell.new` (`!`) starts another plain shell in the context's worktree every press,
  full sized (it counts for quick new). The quick terminal is `C-t` (drawer) / `T` (full sized),
  one per worktree and only in one: with none here the TUI asks for a project first, and the
  daemon refuses to start one outside a worktree. Web: New shell and Quick shell buttons.
- [x] **UX3.6 Branches are named like their worktree** — S. *From the owner, 2026-10-27.* A
  new worktree's branch is `<name>`, not `ptyro/<name>` (`[worktrees] branch_template` defaults
  to `{name}`; a template you set is kept). Branches made before still count as the default
  (`WorktreeInfo::default_branch`: the sidebar doesn't repeat them, `auto_rename_branch` still
  renames them). ptyro's own refs stay under `refs/ptyro/`.
- [x] **UX3.5 About shows the usage limits** — S. *From the owner, 2026-10-27.* The About screen
  lists every agent's known limits per profile: the 5 h / 7 d windows with when they reset, a
  rate limit in force, context and session cost (`Usage::summary`), or says how meters start
  reporting. `ptyro about [--json]` (`usage`), the TUI's `I` overlay (from that document), and
  the web's More → About (live from `Usage`, linking to the meters page).

**Removed and tightened (2026-11-17): TUI and web compaction, pare-down batch 9.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): the two clients should feel tighter, not only smaller.
- **Themes:** the three built-ins (`ptyro-dark`, `ptyro-light`, `high-contrast`) and `NO_COLOR`
  stay; themes of your own (`[themes.*]`, M2.14's user half), theme editing in both settings
  panels, `theme.next`, the palette's theme lines and the panel's live preview went. `ui.theme`
  is a pick of the three, under Interface. A `ui.theme` naming another loads (the TUI shows
  ptyro-dark); `ptyro doctor` sets it (`ptyro config set ui.theme ptyro-dark`, run by the TUI's
  Health and made by the web's). Retired key: `themes`.
- **The kept split** (UX3.1's `App.kept`, `SavedView.kept`): a panel opened over a split no
  longer keeps the split to swap back; `` ` `` (`session.last`) goes back to the session that had
  focus (and still between a chat and its session). The per-workspace view stays. **Back
  2026-11-18** (owner), with UX3.8.
- **One way to run the web server:** `ptyro web on|off|status`. `ptyro serve` is hidden (the
  daemon runs it); `ptyro daemon start --serve` and the TUI's `remote.serve` are gone (the flag
  says to use `ptyro web on`). `[remote] serve` stays as the switch's state. `web on` is
  Tailscale first: with nothing chosen it picks Tailscale when it is running, else this computer
  only (it was every interface).
- **The web app:** More's ten pages are four groups (Status; Phones and other machines; Set up;
  ptyro), the version is on About (no separate footer), the header's 🔔 shows only on top-level
  pages until notifications are on (More → This device keeps them), and pages keep a 16 px side
  gutter without scrolling sideways on a phone.
RESEARCH: R-UX-34's kept split marked built and removed.

- [x] **The doctor backs up the config before a fix** — S. *From the owner, 2026-11-18: "Have
  doctor back up config before fixes."* A doctor's fix that changes a config file (the pare-down's
  retired keys, stale bindings, removed agents, an unknown theme) copies that file beside itself
  first (`<file>.bak-YYYYMMDD-HHMMSS`, UTC, mode 0600, the newest five kept; a repository's kept
  out of git), and the fix's result says where; if the copy fails, nothing is changed. New:
  `ptyro doctor --fix`, which makes every such fix (before, the CLI only printed them). The TUI's
  health list runs the command with a hidden `--backup`, the web's Health page sends
  `settings.apply` with `backup: true`; an ordinary `ptyro config` change makes no copy (SPEC
  §13.8). Also: `scripts/sandbox.sh` no longer writes the retired `[ports]`.
  *Done (2026-11-18):* `Layer::backup` and `apply_backed_up` in
  `crates/ptyro-core/src/settings/ops.rs`; tests in `settings/tests.rs`, `tests/cfg1.rs`
  (`doctor_fix_*`), `tests/m9.rs` (the settings panel's calls) and the TUI's `health.rs`.

- [x] **What the pare-down's review found, fixed** — M. *Nine reviews of batches 1–9
  (2026-11-18).* A removed top-level command (`cs`, `msg`, `run`, `pr`, `scratchpad`, `inbox`,
  … one table, `REMOVED_COMMANDS`) says it was removed, with what to use, whatever follows it,
  and starts nothing. A `[keys]` line naming a removed action blocks no other config change
  (a write is refused only for a problem it makes), its message names its own
  `ptyro config unset`, and renamed actions keep working under their old names. Older clients
  still decode a checkpoint diff (`DiffDoc.against` is sent again). A retired `[summaries]
  command` keeps titling chats until doctor moves it to `chat.title_command`; chats made with a
  preset of your own never gain web search. Doctor reads project files the way the loader does,
  offers fixes for `updates.*` lists naming removed agents and for a Gemini of your own without
  `--acp`, drops what archives and pair mode left once the repository has resolved it, and
  `ptyro uninstall` lists the old Gemini/Antigravity integrations it leaves. Retired keys keep
  their lines (later parse errors point at the file's own). Also the Windows build of
  `ptyro-pty`'s tests, the web's checkpoint diff and restore (they sent the worktree, not the
  session), and dead code the batches left.

## UX4 — Sidebar filter, quick shell stays (2026-10-30)

The owner asked for a way to see just the running sessions and just the active ones, and for the
quick shell and scratchpad to stay when focus moves back to the agent above them.

- [x] **UX3.7 Quick new is the worktree's agent; one Default agent setting** — S. *R-UX-39,
  from the owner, 2026-11-02; amends UX3.2.* `C-n` (`session.again`, `ptyro new --again`, the
  web's `+ claude`) always starts an agent: the one this worktree last started (agent@profile and
  its arguments), else the project's `default_agent`, else the new `[agents] default` (claude). A
  shell is `!`. The daemon remembers it per worktree id (`kv` `last_agent`, protocol 1.26) and
  forgets a removed worktree's. `[agents] default` is a list of your agents at the top of
  Configuration → Agents (TUI and web), and follows its agent when that is renamed or removed;
  the older `[agents.<name>] default = true` still counts when it is unset (now an advanced
  setting).
  *Done (2026-11-02):* `crates/ptyro-daemon/src/again.rs`, `Agents` in
  `crates/ptyro-core/src/config.rs`, `follow` in `crates/ptyro-core/src/settings/ops.rs`; tests
  in `tests/ux1.rs` (`again_starts_*`), `settings/tests.rs` on both sides.
- [x] **UX4.1 The sidebar filter** — S. A strip under the sidebar's title (`all` / `running` /
  `active`, with counts) and `f` pick what the tree lists; a machine, project or worktree with
  nothing under it is hidden. `ls --status active`; the web's session list has the chips.
  *Done when:* with three sessions, one working, `f` twice leaves one row and its project; `f`
  again shows all. *Done (2026-10-30):* `Show` in `ptyro-core/src/session.rs`, `tree.rs`
  (`Inputs.show`), `ui.rs` (`filter_chips`), `SavedView.show`, web `setShow`. SPEC §11.2i.
- [x] **UX4.2 The quick shell stays** — S. Moving focus between panes already on screen leaves
  the drawer and the scratchpad's popup open; a new session or workspace still closes them.
  `App::tuck_away`, SPEC §11.2h.

## TS1 — Tailscale's certificate (2026-10-28)

Android won't install the web app, or allow notifications, on a certificate it doesn't trust, and
trusting ptyro's own CA is a manual trip through Settings on every phone. Over Tailscale there is
a better way: the tailnet can issue a real Let's Encrypt certificate for the machine's name.

- [x] **TS1.1 Use Tailscale's certificate over Tailscale** — M. *From the owner, 2026-10-28.*
  `tailscale cert` for the machine's `*.ts.net` name, picked by SNI so every other address keeps
  ptyro's own; fetched in the background and renewed; falls back, with the fix named, when the
  tailnet has no HTTPS certificates or Tailscale won't hand one over. Automatic
  whenever `access = tailscale`: no setting and no question (owner, 2026-10-29; the name goes into
  public certificate logs, noted in docs/remote.md). `ptyro pair` hands
  out no CA for it; `ptyro web`, `ptyro doctor` and the web app's Web app page say which certificate
  is in use; `machine add` accepts it for `*.ts.net` machines (Protocol 1.21, SPEC §16.3).
  *Done:* three end-to-end tests with a stand-in `tailscale` and a throwaway CA (Tailscale's served
  for the tailnet name and ptyro's for the rest, the fallback with its fix), and unit tests for the SNI choice,
  the certificate's dates and name, the status parsing, and the pin
  rule. **Not done:** a real phone; run `ptyro web on` on a tailnet with HTTPS certificates and open
  the address on an Android phone.
- [ ] **TS1.2 More ways to a certificate nobody installs** — L. Ideas from the same brainstorm:
  ACME with DNS-01 for people with their own domain (Cloudflare first), a name-constrained CA so
  installing ours is safe to ask for, and a guided `/setup` page that detects when trust worked.
  A ptyro-run name service (`<ip>.<id>.ptyro.link` with a real certificate) is the only way to a
  LAN certificate with no Tailscale and no domain, and means running a service: the owner decides.

## UX4 — Which model (2026-10-30)

*From the owner:* "can the status bar/title on the top of an agent pane deduce the model in use
(sonnet, opus for claude)?" Yes, from the agents' own events; SPEC §8.6c.

- [x] **UX4.1 The model in the pane header, `ls` and the web — Claude and Codex** — M.
  `SessionInfo.model`, set by `Signal::Model` from Claude's `SessionStart` and its transcript's
  last turn (a `/model` switch shows after the turn), Claude's stream-json `system/init`, and
  Codex's hook payloads. Shown as `opus 5.5` (`model_label`/`modelLabel`) in the TUI pane header,
  `ptyro ls` (MODEL column; `--json` has the raw id), and the web's cards, session pill and
  search. No new command, so no parity row. Not stored: a dormant session shows none.
- [ ] **UX4.2 Spike: Gemini's and OpenCode's model** — S. *Only OpenCode is left (2026-12-23): it
  needs an OpenCode install, and none is on the owner's machine today.* Find out, from a real run, and write
  the answers into SPEC §8.5, §8.6 and §8.6c:
  1. *Moot: Gemini CLI is no longer built in (2026-11-17).* Gemini: does a `session-*.jsonl` chat file (or any hook, or `/stats`' title) record the
     model, per message or per session? Does a `/model` switch change it? Else the fallbacks:
     `-m`/`--model`, `model.name` in `settings.json` (under the profile's `GEMINI_CLI_HOME`).
  2. OpenCode: is the model in `GET /session/:id/message` (`info.providerID`/`modelID`) and in
     the `message.updated` events ptyro already follows on `GET /event`? Does it change with
     the TUI's model picker? Does `opencode.db` hold it too (older `storage/` JSON layout)?
  3. *Done with AGY1 (2026-12-08): `crates/ptyro-agents/src/agy.rs` sends `Signal::Model`.*
     Antigravity (`agy`): the same questions, if it is installed by then.
  Wrap it as `make spike-model` (a script under `scripts/`, like `spike-chat`); keep the fixtures
  under `crates/ptyro-agents/tests/fixtures/`. *Done when:* each agent has a verified source or
  a recorded "none", and `Signal::Model` comes from it with a fixture test (then UX4.3).
- [ ] **UX4.3 Gemini's and OpenCode's model in the header** — S. *(OpenCode's only: see UX4.2.)* After UX4.2: their adapters
  return `Signal::Model` from the verified source (OpenCode's from the SSE it already follows).
  The display code is done.
- [ ] **UX4.4 Remember the model across a daemon restart** — S. Dormant sessions show none
  today. Store it (metadata, a `session` column) once someone misses it; `SessionRecord` and a
  migration, `DormantSpec.model`.

## H2 — Second hardening review (2026-10-24)

Nine reviewers each read a slice of the code (daemon runtime, daemon features, TUI, the rest of
the TUI with the new settings code, the `ptyro` binary and web server, core/protocol/store/client,
orchestration/agents/git/pty/term, the web app) and a tenth audited the project as a whole
(docs against code, tests, CI, release, operations). Each finding was re-read in the code before
a fix; six fixers then changed what held up, with tests. *Done:* ~150 items, among them: a reply
over 16 MiB no longer wedges a connection; the client checks who owns the daemon's socket; a YAML
alias bomb, a symlinked or endless `.ptyro.toml` and symlink escapes through `worktree.share`,
pair mode, change-set overlays and `record export` are refused; generated cargo/go/compose
config can't be injected; `{{…}}` in quotes in a recipe's shell command is refused; a resume id
can't be a flag; an agent can't report or hook for another session; `Compare`, `always` and
land/push gates need `control`; a late or double gate answer can't revive a finished step;
`land` waits for CI to exist and merges only the commit it checked; archive stops sessions first
and keeps small ignored files; a restore never moves a branch backwards; a cross-site page can't
lock you out of your own web app, bodies time out, connections are capped; the tour's directory
is private; the settings editor keeps the comments above a key, refuses to undo over a file
changed since, locks against concurrent writers and never sends a token to a client; the TUI no
longer switches workspace before the daemon agrees, answers a question with letters instead of
"deny", and ignores mouse and paste behind full-screen views; the web app's undo can't write
into another repository, deep links to Settings load, dialogs keep their size, OSC 52 asks first.

*Open, ranked* (each is a task when picked up):
- [x] **H2.1 Mutex poisoning cascades.** *Done 2026-10-25.* 360-odd `lock().expect(..)` were the
  daemon's weakest habit: one panic while a lock was held failed every later request touching it.
  `ptyro_core::sync` (`locked`, `reading`, `writing`) takes the guard whether or not the lock is
  poisoned, and every call across the workspace uses it; a request that panics still gets an
  error reply (conn.rs). A ratchet (`make ratchet`, `scripts/unwrap-ratchet.py`, baseline in
  `scripts/unwrap-baseline.txt`, part of `make check`) fails when a crate gains `unwrap()` or
  `expect()` in non-test code; the daemon went from ~540 to 6 and the whole workspace is at 37
  (the baseline file), which may only go down. SPEC §18.2.
- [x] **H2.2 Release and CI.** *Done 2026-10-25.* A release now needs the tag on `master` at the
  crate's version; `make check` on x86_64 Linux, aarch64 Linux and aarch64 macOS (Node required,
  so the web tests can't be skipped); `deny`, `web-check`, `msrv` and `fuzz-smoke` on that
  commit; and each platform's tarball installing through `scripts/install.sh` (a tampered one
  refused). It publishes the tarballs, `SHA256SUMS`, a CycloneDX bill of materials (`make sbom`)
  with signed build provenance (`gh attestation verify`). CI runs the same on every push plus
  `doc` (warnings fail), `lock-check` and an MSRV job, and calls `make deny` instead of an
  action. `scripts/install.sh` is the way to install a release (checksum, provenance when `gh`
  is there, no macOS quarantine). *Not done:* macOS notarization (needs an Apple developer
  account), `x86_64-apple-darwin` is built and install-checked at release time but not in the CI
  matrix; the Homebrew formula install is verified by `make brew-check` (macOS jobs) but not on Linux.
- [x] **H2.3 The binary install's lifecycle (uninstall and backup).** *Done 2026-10-25.* `ptyro
  uninstall` (plan, confirm, stop, remove; keeps repositories, branches and snapshots refs;
  `--backup`, `--purge-refs`, `--dry-run`, `--json`), `ptyro backup`, `scripts/install.sh`, and
  `make reset` as a wrapper; TUI actions and web (More → Daemon). SPEC §14.5, `docs/uninstall.md`.
  *Since:* `ptyro update` (BOOT6), the "newer version exists" notice (BOOT5) and the Homebrew tap
  are built; `ptyro backup` was removed 2026-11-17 (pare-down batch 8), so there is no `restore`.
- [x] **H2.4 Tests that didn't exist.** *Done 2026-10-25.* Scope: an exhaustive `match` in
  `devices::needed` and `tests/scopes.rs` (a table of every request's scope, checked against the
  protocol enum, and 300+ requests from devices of each scope). Storage: a database from every
  earlier schema version, a newer one refused with a message and left untouched, a backup before
  migrating; the live-upgrade image pinned by a fixture, forward/back compatible and garbage
  refused; an upgrade during a slow launch (`tests/upgrade_race.rs`), and a second upgrade after
  a rollback. Features: failing, hanging, refused and unresolvable notification sinks never block
  status and leak no secret (a bug: failures weren't logged at the default level, and the log
  and `notify test` could carry the URL; fixed, `tests/sinks.rs`); the merge train waits when CI
  hasn't started and refuses a moved head (`tests/land.rs`, fake `gh` enforces
  `--match-head-commit`); gates answered once and not after a run ends (`tests/gates.rs`). The web
  app in a real headless Chrome with no packages, over the DevTools protocol (`make web-e2e`: the
  list, a new task, answering a prompt, settings with undo and refusal, the terminal, offline;
  required in CI on Linux). Five new fuzz targets (settings editor, importers, host JSON, handoff
  image, parsers): no crash found. *Not done:* `settings_op` lives in the `ptyro` binary, so
  `hostjson` mirrors its shape instead of driving the real parser; a full handoff `Image` has
  only its fixture as a seed; the Linux and arm64 runs of the browser test are CI's first;
  a hung desktop notifier (`desktop()`, a blocking command) can still delay delivery by up to
  20 s; the `Push*` requests are `read` scope (a read-only phone may register push endpoints),
  deliberate but a write.
- [ ] **H2.5 Profile isolation is not a boundary.** `HOME` is shared, so a profile with no
  `git.ssh_key` still reaches the default Keychain credential helper, `~/.ssh` keys, `~/.aws` and
  the client's `SSH_AUTH_SOCK`. Isolation removes credential-shaped *variables* (many more now),
  not files. Decide (a managed `HOME`? an empty `GIT_CONFIG_GLOBAL` and no agent socket by
  default?) or say so loudly in the profile docs. Related: finish M0.10.
  **Parked 2026-12-18 (owner).**
- [ ] **H2.6 The local CA is trusted for every site.** It has no name constraints, because adding
  them would break phones that already trust it. Documented, with a rotation recipe
  (docs/remote.md); a constrained CA with an explicit migration is the fix.
- [x] **H2.7 Smaller, confirmed fixes** (done 2026-10-27, v0.0.14). Each one has a test that
  fails without its fix, except where noted.
  - A browser's WebSocket message is at most 4.25 MiB (`MAX_CLIENT_MESSAGE`), from the first
    one; it was 16 MiB before login. The web app checks before it sends.
  - Scrollback is capped at 4M cells, so a wide session keeps fewer lines. It follows resizes.
  - A session's leader stays a zombie until its group is empty, so a late `SIGKILL` to the
    group can't reach a recycled pid.
  - Live upgrade: `daemon.lock`, the image, the PTY masters and the pipes are carried in a
    socket by `SCM_RIGHTS`, never left inheritable. The lock is held across the `exec`, and a
    child spawned meanwhile inherits none of them. Exception: the listening socket. macOS
    breaks a listener carried that way, so it is made inheritable only just before the
    `exec` (SPEC §4.5).
  - A workspace rename takes its saved view, the TUI's last-workspace note and quick new's
    memory with it. Views are still keyed by name, and the rename now moves the entry. A
    removed workspace's projects go to main.
  - `cs rm` calls off a push or land waiting at a gate (the step ends Cancelled) instead of
    refusing for up to a day.
  - `serve.log` moves to `serve.log.1` at 5 MiB.
  - An editor the daemon starts on the computer is reaped when it exits.
  - `send --raw` waits for a prompt being typed.
  - Keys typed during the TUI's startup colour query are replayed. Covered by a decoder unit
    test only: the 300 ms window can't be hit reliably end to end.
  - `PTYRO_TEST_*` knobs and `fake-gh` exist only in debug builds. The fake agent still ships,
    because the tour and `agent check` use it.
  - The Windows message lives in `ptyro-core`. Checked with a Windows target: it is the first
    error. On this Mac the C dependencies (ring, sqlite, zstd) failed first only because there
    is no Windows C compiler.
  - `remote.public_url`, `notifications.callback.public_url` and `callback.listen` are checked
    when the config loads. A certificate without its key is reported by `serve`, not by the
    file check: the settings panel sets the two one at a time.
- [ ] **H2.8 Accessibility.** The web terminal is a canvas with no text view for a screen reader
  (a "text view" mode, like the chat view, would do); the TUI has `NO_COLOR` and a
  high-contrast theme and nothing else. SPEC doesn't say whether this is a goal.
  **Parked 2026-12-18 (owner).**
- [x] **H2.9 Unverified on hardware:** Android Gboard backspace in the web terminal and its
  composition, iOS `visualViewport` panning, push on a real phone, Tailscale mode, a real
  Claude/Codex/Gemini turn per adapter (see "Left for the owner" above).
  **Closed 2026-12-18 (owner):** tested in everyday use, no separate hand check.

---

## MM1 — Many machines (proposed 2026-10-27; built 2026-10-27 to 2026-12-18)

*Why:* the owner runs agents on two laptops and wants both from the phone, easily. Today each
laptop serves its own web app at its own address, paired and installed separately (SPEC §16.4a
tells the pages apart, nothing joins them). RESEARCH R-REM-01 (the multi-daemon sidebar),
R-REM-12 and R-REM-13 hold the two designs. **Decide between them first (MM1.0)**; the owner
chose B (MM1.0); MM1.A, the page that holds several machines, was built later for what B can't give
(either laptop asleep).

- [x] **MM1.0 Pick the design** — the owner's answers to the questions in R-REM-13, written into
  SPEC §16 as **[decided]**. *Decided so far (owner, 2026-10-27):* design B; **symmetric** (each
  machine registers the others, the phone is paired with each, whichever is awake shows all it
  can reach); **mirror** (a remote workspace lives on its machine, its projects, worktrees and
  profiles there, and that machine is the authority); **both transports** (a paired token over
  Tailscale, or `ssh://`), asked when adding a machine and checked before saving; **full** scope
  between paired machines (revoking the token cuts it off); a machine is added, not a workspace:
  **all its workspaces are followed** (new ones appear, removed ones go) and any can be hidden
  here; `+ new workspace` **asks which machine**; the sidebar shows **all workspaces stacked**
  (local and remote); an offline machine's workspaces show **last known, read-only**, "offline
  since …", and reconnect by themselves. A daemon offers only its own workspaces, never ones it
  mirrors (no echoes). **Delivered together** (no local-only stacked sidebar first); **one pane
  layout for everything** (panes mix workspaces and machines; each pane header says its
  workspace, machine and profile; the "current workspace" is the focused pane's or the selected
  row's); the tree's top level is the **workspace header with a machine chip** (`laptop2 / work`
  in the machine's colour, local ones first), then project → worktree → session; **`w` jumps** to
  a workspace's node (grouped by machine, offline greyed), unfolding it.
  Remote things are addressed **`laptop2:fix-flaky-test`** (CLI, palette, completions). A remote
  machine's alerts reach you **through the daemon you are connected to** (it relays what its
  links hear; a machine never also pushes to a device for a mirror's sake, so nothing arrives
  twice). Linked daemons must be **the same version**: a link to a different one stays down and
  says plainly what to do on which machine (`laptop2 runs ptyro 0.0.11, this is 0.0.12: run
  ptyro daemon upgrade there`), and the TUI and web offer it as the fix.
- [x] **MM1.A Many machines in one web app** (R-REM-12) — M. The PWA keeps a list of machines
  (each its address and device token) and connects to all of them: a machine switcher, one
  merged "who needs you" list and session list with a machine chip on every row, "add machine"
  pairing inside the app. Needs each `ptyro serve` to accept the other origins (CSP
  `connect-src`, the WebSocket's origin check), tokens per machine in IndexedDB, push per
  machine. No hub: either laptop asleep leaves the other reachable. Web only; the TUI stays one
  daemon (plus `--remote`).
  *Done (2026-12-18, owner: "make MM1 a reality"):* SPEC §16.4b "A page that talks to other
  machines itself". **How it relates to MM1.B:** the web already sees a linked machine's
  workspaces through its one daemon, so a second machinery for "one list of every machine's
  agents" was not built; what MM1.B can't give is a page that stays useful when the machine that
  serves it sleeps, and that needs no link between the machines. That is the part built: the page
  keeps its own machines (address, device token and the device id, in IndexedDB), pairs from the
  page (paste `ptyro pair`'s link), watches all of them, and shows one list with who needs you
  first and a machine chip on every row, Allow / Deny on other machines' blocked rows, and a
  switcher that shows another machine (the page reloads onto it: its sessions, projects, settings
  and terminals, with its own token and scope). Server side: the page's `connect-src` names exactly
  the machines the page's own server was told about (`web.peer.add`, `full`, strictly parsed
  origins, `web-peers.json`); another machine's page may use a server only after it claimed a
  one-time code of it (CORS and the WebSocket's origin check then admit that one origin for as long
  as the device lives; the claim itself is the only thing any page may try). *Not built, and
  why:* push per machine (a browser keeps one push subscription per service worker and key: the
  notifications stay the serving machine's, and MM1.B's relay carries the others'); an offline
  machine's last-known sessions (it shows offline); the TUI and the CLI (they get the same
  reach through MM1.B's links, as the roadmap said). Tested: `web/test/peers.mjs`,
  `tests/mm1_web.rs` (two real `ptyro serve`s), the browser scenario `machines`. Not tried on a
  phone and two real laptops by the agent that built it.
- [x] **MM1.B Workspaces on other machines** (R-REM-13, chosen) — L. Proposed parts, one
  change for the owner but built in this order: (1) the stacked sidebar and one global layout,
  with "current workspace" taken from the selection; (2) machines: `machine add|ls|rm` (ssh:// or
  a paired token, checked before saving), the link per machine (mirror, reconnect, offline
  cache, version check, no echoes); (3) routing every request and subscription for a remote
  workspace to its machine, machine-qualified names; (4) the machine on every surface and the
  `+ new workspace` machine prompt; (5) `serve` and push through the local daemon; (6) parity
  rows, SPEC §16, tests with two test daemons. A daemon registers workspaces that
  live on another machine's daemon; they sit in the sidebar beside local ones, marked with their
  machine, and everything done in them goes to that machine. An offline machine's workspaces
  show offline. `ptyro serve` reaches them through the local daemon, so one paired address shows
  everything; the TUI and the CLI get the same, which MM1.A can't give them.
  *Done when:* from one TUI and one phone app, both laptops' workspaces are listed, each says its
  machine at a glance, a task started in one runs on its machine, and with that machine asleep
  its workspaces read offline while the rest work.
  *Done (2026-10-27):* SPEC §16.4b [built MM1.B] and §11.2j. The daemon links (ssh, or `ptyro
  machine-bridge` to the other's `ptyro serve` with its certificate authority pinned), mirrors
  with every name qualified, routes by `laptop2:` or id (a bare name only one mirror has works
  too), merges lists, relays screens and keys over each client's own upstream, and relays alerts
  through its own channels; protocol 1.20. CLI `ptyro machine add|ls|rm|hide|unhide|retry|pair`;
  TUI: every workspace stacked, one layout, the machine everywhere, `machine.*` actions; web:
  More → Machines, machine chips, the new-workspace machine. Tested with two daemons linked both
  ways (`tests/mm1.rs`: mirroring, routing, typing over the upstream, hide, offline, back, remove,
  no echoes). *Deviations:* an offline machine's screens are only what a client had; marking a
  mirrored inbox entry read isn't routed; the wizard offers this machine's agents in a remote
  workspace. Not looked at on two real laptops or a phone by the agent that built it.
- [x] **MM1.C Many machines pair with one** (bug, owner report 2026-11-11) — S. A second machine
  pairing with a host by code failed, and would have cut off the first: every machine device was
  named `machine`, a new code cancelled an unclaimed one and a claim replaced the earlier link.
  *Done (2026-11-11):* SPEC §16.4b "Many machines pair with one", protocol 1.39; `tests/mm1_pair.rs`.
- [x] **MM1.D Pairing hardening** (from the MM1.C security review, 2026-11-11; all pre-existing,
  none exploitable without a code or the tailnet) — S each, decide which:
  - ~~Strict pinning when the code carries an authority.~~ Done 2026-11-11.
  - ~~Plain HTTP only to loopback and Tailscale addresses.~~ Done 2026-11-11.
  - **Open, an owner decision (asked 2026-12-18; not built):** a machine link has `full` scope, so
    any linked machine can revoke the others or make codes: consider a machine scope without
    `DevicePair`/`DeviceRevoke`. It stays `full` as SPEC §16.4b says until the owner decides.
  - ~~`machine rm` could revoke its own device there over the link while it is up (keep the
    claimed device's id), so re-pairing doesn't leave a stale `bear` beside `bear-2`.~~ Done
    2026-12-18 (protocol 1.70, `MachineAdd.device`; SPEC §16.4b; `tests/mm1_pair.rs`).
  - ~~Behind a reverse proxy on loopback every client shares one login lockout.~~ Done 2026-12-18:
    from loopback, `X-Forwarded-For`'s last entry is the client (SPEC §16.4b, docs/remote.md;
    `tests/mm1_web.rs`).
  *Done (2026-12-18):* the two code items above; the third is the owner's, so MM1.D is complete
  apart from it.

## WEB2 — Real typing on the web (2026-11-19)

The owner asked for a real terminal typing experience on the web, bulletproof, and working with
dictation (OS dictation and third-party tools such as Superwhisper). R-UX-46. Today keys go to
the session as pressed only after a tap on the screen, a phone keyboard's composition reaches it
a word at a time (only at `compositionend`), and each character waits a round trip to show.
Built in order, each on the one before (`web/src/term.ts`, `web/src/keys.ts`). **Done 2026-11-19**
(all four).

- [x] **WEB2.1 Letters as you type them; dictation as one paste** — M. *(Built 2026-11-19: `Typist`
  in `web/src/keys.ts` diffs the field against what was sent; dictation held at the cursor and
  pasted once; smart punctuation undone; Aa → Plain keys; 44 keyboard traces, a property test, a
  CDP IME e2e. SPEC §16.4 WEB1.8 "Soft keyboards".)* While a keyboard composes,
  the difference between what was sent and the composition now goes at once (backspaces and new
  letters; autocorrect becomes a correction). Dictation (multi-word or replacing compositions,
  large commits, text set into the field without key events) is previewed and sent once settled,
  as `Input::Paste`, so a spoken newline never presses Enter. iOS smart punctuation undone. An
  opt-in "Plain keys (no suggestions)" that says it turns dictation off. Recorded keyboard traces
  and a property test.
- [x] **WEB2.2 Terminal first** — S. *(Built 2026-11-19: with a keyboard of its own the terminal
  takes the focus on open and on return, keys pressed anywhere go to it, ⌨ Type / ⌨ Done on a
  phone, ✎ compose replaces the reply box (`session.compose`); e2e `terminalFirst`, `typePhone`.
  SPEC §16.4 WEB1.8 "Terminal first".)* On the session page the terminal takes the keys (focused on
  open with a hardware keyboard); the reply box becomes ✎ compose, for long prompts and dictation.
- [x] **WEB2.3 Every key exactly once** — M. *(Built 2026-11-19: protocol 1.52 `Keys`/`Typed`,
  numbered per page and session, typed at most once per device and stream (`typed.rs`, carried
  across live upgrades); "N keys waiting" while offline; a replay typed only within 5 s and while
  the session's `state_token` is unchanged, else none of it, said, with Show / Type them now;
  compose's `send_text.once`. `web/test/outbox.mjs` (10 000 random lossy runs),
  `crates/ptyro/tests/web2.rs`, e2e `exactlyOnce`. SPEC §16.4 WEB1.8 "Every key exactly once".)*
  Protocol: input batches carry a sequence, the daemon
  acks and drops duplicates per device and session; keys typed while reconnecting wait as
  "pending" and are replayed only after a short gap with no change in what the session is waiting
  for, else dropped and said.
- [x] **WEB2.4 Predicted echo** — M. *(Built 2026-11-19: `Predictor` in `web/src/predict.ts`,
  an overlay never part of what is sent; confirmed, contradicted or expired by frames, `Typed`
  and deadlines; shown only at a 50 ms echo or more and after two confirmations in the epoch, so
  a password prompt never shows; barriers start epochs, letters typed meanwhile are held and
  placed; Aa → Predict typing: auto / off. The daemon keeps two or three frames in flight for a
  client whose acks take 40 / 120 ms (`Inflight`, no protocol change). `web/test/predict.mjs`
  (scenarios, random worlds), e2e `predict`. SPEC §16.4 WEB1.8 "Predicted echo", §6.5 Pacing.)*
  Typed text drawn at the cursor at once (dim), confirmed or
  wiped by the next frames; shown only on a slow link and while predictions prove right. A
  couple of frames in flight on slow links.
- [x] *Also (2026-11-19):* `Alt+1`…`Alt+9`, `Alt+0` show SHELLS' shells on the web while typing,
  as in the TUI (`shellDigit`, e2e `altDigits`; SPEC §23.14); and the e2e `rename` flake fixed in
  the product: the header's late machine chip and load average no longer push ⋯ from under a
  pointer, and no redraw lands mid-press (`PressGate`; SPEC §16.4 WEB1.8 "Terminal first").

## AGY — Antigravity, first class (decided 2026-12-08 by the owner; built 2026-12-08)

- [x] **AGY1 Antigravity at Claude's level** (owner, 2026-12-08: "the bootstrap, the setup, the
      spawning, all of it at the same level as claude"; R-AGT-01) **L** — **Built (2026-12-08)**
      from a live, signed-in `agy` 1.5.26 (SPEC §8.6b, §20.3b; RESEARCH G4). The agent is `agy`,
      `antigravity` its other name, "Antigravity" its name for people.
  - **Bootstrap:** its catalog row is back (`curl … install.sh | bash`, `agy update`, the manifest
    as the newest-version source, `agy usage --json` as the sign-in check). Setup ticks it by
    default. `ptyro install|update|login agy`, and the TUI's and web's checklists, all come from
    that row.
  - **Spawning:** the adapter `crates/ptyro-agents/src/agy.rs`. Its hooks and the knowledge
    base's server come from a plugin folder ptyro writes (`~/.gemini/config/plugins/ptyro`),
    inert outside ptyro. Status is OSC 7501 (`AGY_CLI_OSC7501=on`). The knowledge base's tools
    are approved per launch, and `trust_worktrees` trusts worktrees through `--settings`.
    Resume is `--conversation`. Answers are arrow keys chosen by what each answer says, and
    pointers are offered at a prompt as a system message. Transcripts are read into the
    knowledge base (`transcript::agy`).
  - **Usage meters** come from `agy usage --json` (`[agents.agy] usage`, on by default).
  - **Doctor:** the version, the sign-in, and the plugin (turned back on by `ptyro doctor --fix`,
    the TUI's health list and the web's Health page). The hook self-test runs where agy is
    installed.
  - **Profiles:** agy keeps one account per user (nothing relocates `~/.gemini`); `ptyro profile
    login` says so for any profile but `default`.
  - **Parity:** no new command. The CLI, TUI and web pick agy from the same lists (agents,
    adapters, setup's checklist). The web's Health page gets "Sign in to Antigravity" and
    "Turn ptyro's plugin on" (host op `agy.plugin.enable`); the TUI's health list runs the
    doctor's commands.
  - **Tests:** `agy.rs`'s and `transcript.rs`'s against the 1.5.26 captures, `usage.rs`'s quotas,
    the fake agent's `--as agy`, and `tests/m4.rs` `agy_adapter` (plugin, OSC 7501, the
    conversation, a turn, the tools, all three answers).
  - *Not done:* a real agy inside the TUI on Linux (macOS only so far).

## CHAT — Chat (proposed 2026-10-29; built 2026-10-29 to 2026-10-30; removed 2026-12-08)

- [x] **CHAT8 Remove chats and structured sessions** (owner, 2026-12-08: chats were rarely used;
      "no dangling stuff") **M** — **Removed (2026-12-08).** Chats go from every surface, and so
      do structured sessions, which only ever ran a chat's engine after pare-down batch 5 (M10).
      SPEC §22 and §20.8 are short stubs; RESEARCH's chat ideas are marked.
  - **Gone from every surface (CLI, TUI, web):** `ptyro chat` and every one of its
    subcommands, the TUI's CHATS sidebar section, chat list, chat view and composer, every
    `chat.*` action and its keys (`m` for a new chat, the chat view's and the chat list's keys; a `[keys]`
    line bound to one is caught by doctor's check for keys bound to actions the TUI no longer
    has), the web's Chats page, chat view, sidebar section and their `ACTIONS`, chats in the
    knowledge base's search (`kind:chat`, `c:HANDLE/NODE` addresses, a chat's hit in `recall`,
    `kb show`, the Library and on Home), chats on linked machines, and chats in `ptyro mcp`
    (`chat_search`, `chat_read`, `chat_list`, `--chat`, `PTYRO_CHAT_ID`): it serves the knowledge
    base's tools only (`recall`, `recall_read`, `remember`).
  - **Structured sessions:** the `structured` session kind, the `ptyro-drive` crate (Claude's
    stream-json, Codex's app-server, ACP and OpenCode's `serve` drivers), the daemon's
    `structured.rs`, `[agents.X] protocol`. Codex's usage limits through a side
    `codex app-server` (`[agents.codex] usage = true`) stay: they never used a structured session.
  - **Protocol 1.65** (a removal): every `chat_*` request is in `RETIRED_REQUESTS`, answered that
    this ptyro no longer has chats; the chat replies and events are gone, and so are
    `AgentStart.structured`, `SessionInfo.structured`, `KbHit` kind `chat` (an older linked
    machine's chat hits are dropped) and `DaemonDoctor.chats`. The web's host op `chats.delete`
    is new.
  - **Settings:** `[chat]` (with `chat.meaning`: meaning search is `[kb] meaning` only, over the
    knowledge base) and `[agents.X] protocol` are retired keys (SPEC §13.8): they still load,
    and `ptyro doctor` offers `ptyro config unset …`, which the TUI's and the web's Health apply.
  - **Leftover data:** ptyro never deletes `chat.db` on its own. `ptyro doctor` warns
    (`chats`/`leftover`) while `<data>/chat.db`, its `-wal`/`-shm` or `<data>/chat/` exist, and
    `ptyro doctor --fix` deletes them (the TUI's Health runs it in a split; the web's Health has
    "Delete chat.db", asked first, through `chats.delete`, which replies the bytes freed).
    `ptyro uninstall` still removes a leftover `chat.db` with the data directory and names it as
    old chats. `kb.db` never held chats, so it is unchanged.
  - **Make targets gone:** `verify-structured`, `spike-chat`, `spike-chat-fts`,
    `spike-chat-meaning`; `kb-eval`'s golden set has no chats.
  - CHAT0 to CHAT7 below and M10 stay as the record of what was built; CHAT6 is dropped.

*Why:* the owner wants the quick, general chat that the Claude and ChatGPT desktop apps have, built
on the agents ptyro already runs and their accounts: several chats, forks and threads, history in the
sidebar (the last 5, configurable) with the full list, search (keyword, then smart), web search and
a few safe tools out of the box, switchable off, **on by default**, in the CLI, the TUI and the web,
**in the workspaces of connected machines too**, and, later, merged across machines. The design is
SPEC §22; the ideas and what other products do are RESEARCH R-CHAT-01…17. Builds on M10 (structured
sessions and their chat view), MM1 (machines), UX1.3 (the no-tools one-shot), CFG1 (settings schema).

Owner decisions (2026-10-29): on by default; a separate `chat.db` (the metadata-only rule gets this one
exception, in `AGENTS.md`); seed-replay is the accepted fallback; chats show in linked machines'
workspaces; sync and merge is CHAT6 and gets its own brainstorm.

Every task below is done only when it works in the CLI, the TUI and the web, has its `docs/parity.md`
rows, its `[chat]` settings schema entries and its `make` targets, and the milestone's version bump.

- [x] **CHAT0 Spikes** (done 2026-10-29; results in SPEC §20.8, the corrections in §22.5, §22.6, §22.8,
      §22.9 and §22.17) **M**
  - `make spike-chat` (`scripts/spike-chat.py`: 40 checks against the real Claude 2.1.312 and Codex
    0.155.1, and the protocol and session API of Gemini 0.66.0 and OpenCode 1.19.5) and
    `make spike-chat-fts` (`crates/ptyro-store/examples/chat_fts_spike.rs`: FTS5 in the bundled SQLite,
    the tokenizer, 100k nodes). Re-run them when an agent releases; a FAIL means §22.5 is stale.
  - **Verified:** Claude's `--tools`/`--allowedTools`/`--strict-mcp-config`/`--fork-session`/
    `--no-session-persistence`, and `WebSearch` in `-p` stream-json (subscription login); Codex's
    `web_search = "live"`, `thread/fork` with `lastTurnId`, `thread/resume` in a new process,
    `ephemeral`, `features.*` and per-server MCP switches in the thread's `config`; FTS5 with
    `porter unicode61` and a 100k-node index (200 MB, 30 MB of it index, searches 2–100 ms).
  - **Wrong in the first draft, now fixed in §22.5:** a bare `--allowedTools Read` reads outside
    `--add-dir`; Codex's `readOnly` sandbox still reads every file (`chat` needs `shell_tool = false`;
    a folder-limited `read` needs a permission profile and no `sandbox`); `--bare` can't log in.
  - **Found, and now in the engine's rules (§22.5):** Claude `--safe-mode` (keeps your hooks, CLAUDE.md
    and plugins out of a chat) and `--system-prompt`; a Codex turn can end with no `turn/completed`;
    Codex and Claude send no title (the one-shot title always runs for them); Gemini 0.66.0 offers
    `session/load` only; an OpenCode fork drops its permission ruleset; its free tier ends in a
    `retry` status; CJK text is searched by whole run only.
  - **Left (not a gate for CHAT1.1–CHAT1.2; each is part of the task that needs it):** a Gemini and an
    OpenCode *turn* (login / a provider) to prove their rules stop a call, `WebSearch` on an API-key
    or team account, Linux, and the `make verify-chat` target CHAT1.3 writes (§22.16).
- [x] **CHAT1 Chats that last** (R-CHAT-01, 06, 13) — the core. **L** (built 2026-10-29; SPEC §22's "As built" lists what differs)
  - [x] **CHAT1.1** `chat.db`: the schema of §22.4, its writer thread, migrations, `doctor` checks,
        backup (`--no-chats`), the uninstall plan, "can't open" handling. **M**
  - [x] **CHAT1.2** The `[chat]` settings (`tools` is `preset`: TOML can't hold both) and the schema entries (with the presets as a collection), the
        panel section in the TUI and the web, `enabled` hiding everything. **M**
  - [x] **CHAT1.3** The engine: a hidden structured session with `chat = <id>`, the scratch directory,
        the workspace's profile, the preset launch arguments per agent, hibernate and resume, the node
        writer (2 s flushes, `interrupted` after a crash), permission cards and the inbox. Takes the
        launch rules of §22.5 and the per-agent facts of §20.8 (`--safe-mode`, Codex's idle-as-end and
        MCP switches, OpenCode's permissions after a fork, deleting a chat removes Claude's project
        folder). **L**
  - [x] **CHAT1.4** Continuing: native continue, and the seed block (§22.6), the budget, the notice.
        **M**
  - [x] **CHAT1.5** Titles (agent's, else the one-shot, else the first line), pin, archive, delete,
        unread. **M**
  - [x] **CHAT1.6** Protocol minor (1.22) (§22.14), the CLI `chat new|ask|ls|show|open|send|retitle|pin|archive|rm`
        and `export`, with `--json`. **M**
  - [x] **CHAT1.7** The TUI: the CHATS sidebar section per workspace (`recent`, `all chats…`, glyphs),
        the chat list, the chat view's header and composer, keys (`m`, `g`, the sidebar keys), palette
        actions. **L**
  - [x] **CHAT1.8** The web: the Chats page, the chat view, the sidebar section, `ACTIONS` for every
        control. **L**
  - [x] **CHAT1.9** **Machines** (§22.11): `ChatInfo` in the mirror, routing by `chat`, merged lists,
        `ChatSubscribe` over the upstream, a chat created in a remote workspace, offline listing, hidden
        workspaces, scopes, alerts. Tested with two daemons. **L**
  - **Left in CHAT1:** `make verify-chat` against a real Claude and Codex (the fakes
    cover every path in `tests/chat.rs`), agent-sent titles for OpenCode and ACP, the seed's summary
    paragraph. Tested: `tests/chat.rs` (create, stream, restart and native resume, seeded agent
    switch, titles, pin, archive, export, delete, `ask`, a permission card, chats off), the store's
    and the TUI tree's unit tests, and the web in Chrome against a sandbox (list, open, send, a new
    chat, a permission card denied); `tests/chat_machines.rs` for 1.9 (two linked daemons: listed, sent to by id, by `laptop2:c:…` and by handle, followed live over the upstream, made in the remote workspace, a remote pin seen, hidden and shown, listed while offline with the refusal and the notice).
  *Done when:* on a fresh install with a Claude login, `Ctrl-Q m`, a question and ⏎ gets an answer
  with no setup; the chat is in the sidebar; after `ptyro daemon stop` and start it is still there and
  carries on; the same chat shows, opens and answers from the phone; and with `laptop2` linked, its
  workspace's CHATS section lists its chats and a message sent to one runs on `laptop2`.
- [x] **CHAT2 Branches, forks and agents** (R-CHAT-02, 03, 04, 05, 17) **L** (built 2026-10-29; SPEC §22's "As built")
  - Edit and retry as siblings, the `‹ 2/3 ›` navigator, `chat branch`.
  - `chat fork` (copy; native where CHAT0 verified it, else seeded), `fork --at`, fork-of titles.
  - Side chats (`--side`, `/side`), incognito (`--incognito`, `C-i`), switch agent (`/agent`).
  - Export (Markdown, JSON), the slash commands, find-in-chat.
  *Done when:* a chat is forked at an old message, continued on codex from a claude chat, a side chat
  is asked about the answer and closed, and a retry's two answers are flipped between, in all three
  clients.
- [x] **CHAT3 Search** (R-CHAT-07, 08) **L** (built 2026-10-29; SPEC §22's "As built")
  - FTS5 search with filters and snippets, `chat search`, the chat list's `/`, `C-g` everywhere, search
    across machines (§22.10: fanned out, interleaved by rank).
  - The ask tools in `ptyro mcp` (`chat_search`, `chat_read`, `chat_list`), `history_tool`,
    `history_scope` (profile by default), `chat find`, the cap.
  *Done when:* "what did we decide about X" in any chat finds the answer from a chat of last week,
  with a citation that opens it; a work-profile chat is never found from a personal one; and a search
  on one laptop finds a chat that lives on the other.
  - **Built:** CHAT2's native fork is Claude-only and from the conv's end; Gemini and OpenCode
    engines get no history tools; `chat find` returns the chat it opens rather than a bare answer.
    **Left:** `--machine` on search, a trigram index for CJK, history tools for ACP and OpenCode.
    Tested: `tests/chat_more.rs` (retry, edit, branch, fork at, side chats kept and dropped,
    incognito, search filters and scopes, `chat find`, the MCP tools' scope), the store's tests.
- [x] **CHAT4 Tools and tasks** (R-CHAT-09, 15) **M** (built 2026-10-30; SPEC §22's "As built")
  - [x] The presets (`chat`, `read`, `none`, yours), `[chat.tools.*]` with `shell` and `mcp`,
    folders (`--folder`, `chat set --folder/--no-folders`, `/folder`; `chat.db` v4), an MCP list per
    preset, the `tools: … · best effort · ⚠ shell` badge, `/tools` and `chat presets` with each
    preset's meaning.
  - [x] Make it a task: `chat task` / `/task` / `chat.task`, a worktree session with the branch and
    the last answer as its first prompt; the chat's notice names it.
  - [x] Gemini (the owner's ask, 2026-10-30): found where npm, nvm or `npx` put it
    (`ptyro_agents::locate`), an admin-tier policy, no extensions, ptyro's MCP server in
    `session/new` (the history tools), its own copy removed with a deleted or incognito chat.
  - **Left:** an `@` completion of the folders' files in the composer; MCP servers for OpenCode
    chats (not installed here to try `POST /mcp`); agent-sent titles (none of the four sends one);
    a Gemini and an OpenCode turn to prove their rules stop a call (a login each); the task's
    session carries no `forked_from_chat` (the chat's notice and the worktree's title link them).
  *Done when:* a `read` chat answers about a folder it was given and nothing else; the default chat
  searches the web and can't touch a file; a chat becomes a task with its context.
  Tested: `tests/chat_tools.rs` (a `read` chat's folder and nothing else, the default chat's web-only
  launch, Gemini's policy, flags and MCP server through the fake, a shell preset and a missing MCP
  name, a task's worktree and first prompt), the preset table per agent in `chats.rs`, the ACP
  driver's `mcpServers`, the store's folders, `locate`'s search order.
- [x] **CHAT5 More ways to find and ask** (R-CHAT-10, 11, 12) **L** (built 2026-10-30; SPEC §22's "As built")
  - [x] Ask several agents one question and compare (fan-out and compare, §15.2), keep the winner
    (R-CHAT-10): `chat compare` / `/compare` / `chat.compare` (and a new chat's first message:
    `chat new --compare`, Ask several on the web's new-chat page), each answer a branch labelled
    `‹ 2/3 codex ›`, the progress live, `chat pick` / `/pick` / Keep this answer switches the
    chat to that agent.
  - [x] Import the agents' own histories (R-CHAT-12): `chat import` / `chat.import` / ⇣ on the web,
    Claude Code, Codex and Gemini sessions of every profile as read-only chats (`chat.db` v5),
    idempotent and incremental, `[chat] import` to keep doing it; a message forks one.
  - [x] Optional meaning search (R-CHAT-11; **built 2026-10-30**, opt-in `[chat] meaning`): model2vec
    `potion-base-8M` in pure Rust, int8 vectors in `chat.db` v3, a background backfill, merged with
    FTS by reciprocal-rank fusion, `by:meaning`/`by:words` (`--meaning`/`--words`), `≈` in the CLI,
    TUI and web, `make spike-chat-meaning` (SPEC §22.10 tier 3). Left: compare the embedding with
    model2vec's Python on the real model, once the owner agrees to download it, and tune the 0.3
    cosine floor on real chats.
  - **Left (compare and import; moot since both were removed 2026-11-17):** a helper's permission card is denied rather than shown (the
    chat's own agent's cards show as ever); OpenCode's history and ACP `session/list` are not
    imported (OpenCode isn't installed here to read its storage); Gemini's import is read from its
    source only (no Gemini history on this machine); a rewound Gemini part stays in ptyro's copy
    as a branch. Tested: `tests/chat_compare.rs` (three labelled siblings, pick, a failing agent,
    stop, a new question), `tests/chat_import.rs` (each format, search, idempotent, grown, fork,
    own engines, dry run, a deleted chat, `[chat] import`, `--since`), each parser's unit tests.
  *Done when:* one question to claude, codex and gemini gives three labelled answers side by side
  in the TUI and the web and `chat pick` carries the conversation on with the winner; and a week
  of Claude Code and Codex sessions is found by `chat search` after one `chat import`, the next
  import adding only what changed.
- [x] **CHAT7 The ask tools search linked machines too** (found in the 2026-10-30 review) **S**
  - SPEC §22.10's `machines = true` for a chat's history tools (`ptyro mcp --chat`): the asking
    chat's `history_scope` names a profile and a workspace of this machine, so each machine's search
    must be given them (by profile name, the workspace as mirrored), and a hit's chat be read from
    its machine. Today they search this machine only; a search from a person does every machine.
  *Done when:* a chat's `chat_search` with `machines` finds a linked machine's chat its scope allows,
  and none it doesn't.
  **Built 2026-10-30:** `ChatSearch.profile` (protocol 1.25) gives each machine the asking chat's
  profile by name; a workspace scope stays on this machine; `chat_read` of a hit there checks the
  scope against the mirror (`chat_machines.rs`
  `a_chats_history_tools_search_and_read_linked_machines_within_its_scope`).
- [-] **CHAT6 Sync and merge across machines** (R-CHAT-14) **L+** *Dropped 2026-12-08: chats were
      removed (CHAT8).*
  - Merge chats across every linked machine (§22.15 lists what CHAT1's schema already guarantees and
    what is open). Do not start before that brainstorm's decisions are in SPEC §22.

**Removed (2026-11-17): chat trims, pare-down batch 7.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): the owner keeps chat and will invest in it on a smaller,
linear base. Gone from every surface (CLI, TUI, web): asking several agents and picking one
(`chat compare`, `chat pick`, `chat new --compare`, `/compare`, `/pick`; CHAT5, R-CHAT-10),
importing the agents' own histories (`chat import`, `chat ls --imported`, `[chat] import`, `⇣`;
CHAT5, R-CHAT-12), tool presets (`chat presets`, `--preset`/`--tools`, `/tools`, `[chat] preset`,
`[chat.tools.*]`; CHAT4, R-CHAT-09: every chat searches the web and reads the folders it was given),
and branches, forks and side chats (`chat branch`, `chat fork`, `chat keep`, `chat show --all` and
`--branches`, `/branch`, `/fork`, `/side`, `/keep`, the `‹ 2/3 ›` navigator, `Alt-←/→` in a chat
and `f`, `i`, `I` in the chat list, now unbound; CHAT2, R-CHAT-02, R-CHAT-04). **Retry and edit
stay, linear:** a retry's new answer replaces the last one, an edit replaces your last message and
its answer, and only the last turn can be retried or edited (an earlier one is refused: send a new
message instead). **Nothing of `chat.db`'s text is deleted:** a chat that had branches opens on
the branch it last showed (`leaf`), the others stay in the file, unreachable; forks, side chats
and imported chats already there are ordinary chats (a message to an imported one carries it on);
search finds only what a chat shows; `chat.db` v7 drops the `import` table (file offsets, no text)
after a private copy of the file beside it (`chat.db.bak-v6`). Meaning and word search, incognito, `chat find` (`ptyro mcp`)
and chat → task stay. Protocol 1.47 (six requests retired; `Chats.incognito` carries the new-chat
default that `chat_presets` did); `chat.preset`, `chat.import` and `chat.tools` are retired keys.

**Done when (milestone):** the CHAT1…CHAT4 demos run in the TUI, on Linux and macOS, and a chat on one
machine is used from the other; CHAT5 and CHAT6 are separate.

## WIN — Windows and PowerShell (decided 2026-10-31; native Windows removed 2026-11-18)

**Removed (2026-11-18): the native Windows build, pare-down batch 12.** The owner: "Let's just
remove the windows functionality for now... LEAVE WSL implemented though. But no need for a
separate windows implementation." On Windows, ptyro is the Linux build inside WSL2 (Tier 1,
SPEC §3.4). Gone: `ptyro.exe` the client (tracks C and D: `--remote wsl://`, the TUI in Windows
Terminal from Windows, the native daemon on ConPTY with its named pipe, Job Objects, handover
upgrade and packaged ConPTY), `ptyrow.exe` and the logon task, the `ptyro:` link handler and
AppUserModelID (a toast from WSL now has no click-to-open link; Approve and Deny stay), setup's
Windows and WSL sides (BOOT8, `--where`), Windows' agent-finding rules (`PATHEXT`, `.cmd`
shims), the ssh-to-Windows-host path, every `cfg(windows)` item, `windows-sys`, `make
build-windows`/`test-windows`/`check-windows`/`windows-setup`/`conpty`/`spike-conpty`,
`scripts/install.ps1`, `scripts/windows-setup.ps1`, cargo-xwin, `spikes/conpty`, CI's
`windows` job and the release's Windows check and zips. Building `ptyro` for Windows stops at a
`compile_error!` naming WSL2. A `client.default_remote` naming `wsl://` is a retired value that
`doctor` unsets (after a backup); `--remote wsl://…` says to run ptyro inside WSL. README says
how a native-Windows user moves to WSL2. Stays: everything the Linux binary does inside WSL
(`ptyro_core::wsl`, `[daemon] hold_wsl`, the service under WSL's systemd, About's and doctor's
`wsl` sections, Explorer, the Windows browser, toasts and the clipboard through interop, OSC
9;9's path mapping, `/mnt` drives), CI's `wsl` job and `make test-wsl`, and pwsh as a shell on
Linux and macOS (track A). SPEC §20.11–§20.13 stay as verified history; §24.3 is one line.
Open WIN work is dropped, not deleted, below. RESEARCH: DD3 and R-WIN-06…R-WIN-18 marked.

*Why:* the owner asked what it would take to support PowerShell on Windows as a first-class thing.
Today SPEC §3.4 says WSL2 "should work" (Tier 2, tested occasionally) and native Windows is not
supported, and `ptyro-core` refuses to compile there on purpose. Meanwhile herdr is GA on Windows,
Zellij 0.44 runs natively, and Claude Code and Codex both run in PowerShell. The research, the
platform facts, a scan of ptyro's Unix surface and the design options are in RESEARCH **DD3**; the
ideas are **R-WIN-01…20**.

**Four tracks, in order of cost.** Each delivers something on its own, so the milestone can stop
after any of them:

| Track | Tasks | What the user gets | Needs Windows? |
|---|---|---|---|
| **A. PowerShell everywhere** | WIN1 | pwsh sessions as good as bash, zsh and fish, on every platform | No |
| **B. WSL for real** | WIN2 | The WSL2 promise checked, bridged to Windows and doctored | WSL |
| **C. Native client** | WIN3 | `ptyro.exe` in Windows Terminal driving the WSL daemon (removed 2026-11-18) | Build only |
| **D. Native daemon** | WIN4–WIN14 | ptyro on NTFS with ConPTY, no WSL (removed 2026-11-18) | Yes |

A and B can start now and don't wait for WIN0. C needs WIN0.4. **D does not start before
WIN0.2 and WIN0.3 are written into SPEC** ([done 2026-11-04]: SPEC §20.13, and the owner
decided WIN0.5 d and g on them, so track D can start with WIN4) (WIN0.5 is decided: repos live in Windows, so all four
tracks are in scope, and native Windows and WSL2 are both Tier 1).

Every task below is done only when it works in the CLI, the TUI and the web, has its
`docs/parity.md` rows, its settings schema entries (CFG1) and its `make` targets, and is released
with `make bump`. On top of the usual rule ("works on Linux *and* macOS"), each task in tracks C
and D must also work on Windows 11, and each task in track B under WSL2.

### Handoff to the Windows machine (2026-11-01)

The owner continues WIN on a Windows 11 machine. This is everything that machine (and whoever
or whatever works on it) needs. It doesn't repeat the tasks below, and it goes away once WIN2 is
done.

**Where things stand**
- **Work from `master`** (updated 2026-11-01). WIN1 was PR #47, merged and released as v0.0.43.
  The `powershell` branch is done; don't build on it. Master is at 0.0.44. Start each WIN task
  on a branch off master, as a PR.
- **Done:** WIN0.5 (the owner's decisions) and WIN1 (shell integration with no setup, pwsh
  included). It is tested on macOS with bash 3.2 and 5.3, zsh, fish 4.9 and pwsh 7.6.9, and in
  Linux CI with what the runners have (bash 5, and pwsh where installed; no zsh or fish).
  `tests/win1.rs` skips a shell that isn't installed and says so. Nothing has run on Windows or
  in WSL yet, and CI has no Windows job.
- **Fixed since the merge** (so a failure in WSL isn't one of these): CI races in m6, m7, m8, ux2
  and web-e2e; win1 on runners that set `XDG_CONFIG_HOME` or lack zsh; PSReadLine's dropped
  typeahead Enter (worked around in the test, SPEC §8.7); fish's and pwsh's startup files now
  follow `XDG_CONFIG_HOME` (PR #49).
- **Where to read:**
  - RESEARCH DD3 (the deep dive) and R-WIN-01…20;
  - SPEC §3.4 (tiers), §5.7 (the OSC 9 row) and §8.7 ("Shell integration with no setup");
  - the code:
    - `crates/ptyro-core/src/shell.rs`: snippets, how each shell is started, `interactive()`;
    - `crates/ptyro-daemon/src/launch.rs`: `shell_integration`;
    - `crates/ptyro-term/src/emulator.rs`: `conemu_command`, `osc9_cwd`, `wsl_mount_root`;
    - `crates/ptyro/tests/win1.rs`.
- **The deliberate wall:** `crates/ptyro-core/src/lib.rs` has a `compile_error!` for non-Unix
  targets. A native `cargo build` on Windows fails there on purpose. Moving it to the daemon side
  is the first step of WIN3, after WIN0.4.

**Setting up the machine**
1. **WSL2** (tracks A and B). Before anything else, write down `wsl --version` and `wsl -l -v`.
   WIN0.1 needs that WSL release, because the idle-shutdown behaviour changes between releases.
   - Install: `wsl --install -d Ubuntu`.
   - Inside it: `sudo apt install build-essential git make pkg-config` and `gh`, then
     `make rust-install` (the pinned 1.99.1).
   - Clone **inside the distro** (`~/dev/ptyro`), never under `/mnt/c`. A repo there is slow, and
     WIN2 turns that into a `doctor` warning. Stay on `master`.
   - Optional:
     - Node, for `make web-test`/`web-check`;
     - Chrome or Chromium, for `make web-e2e`;
     - PowerShell for Linux (Microsoft's apt repo), so `tests/win1.rs` checks pwsh inside WSL as
       well.
2. **Native Windows** (WIN0.2–0.4, WIN3 and later):
   - `winget install Microsoft.PowerShell Git.Git Microsoft.WindowsTerminal`;
   - Visual Studio Build Tools with "Desktop development with C++" (the MSVC linker and Windows
     SDK that ring, the bundled SQLite and zstd need);
   - Rust: from Git Bash in the checkout, `sh scripts/rust-install.sh` (or `make rust-install`
     where make exists). It checks for the Build Tools and fetches the checksum-verified
     `rustup-init.exe` for the `x86_64-pc-windows-msvc` host (`aarch64` on ARM), then the pinned
     toolchain. It has been tested only with shims on Linux: the first real run is on this machine.
   
   `make` on native Windows comes from MSYS2 or Chocolatey (WIN13). Until WIN13, run native
   spikes from Git Bash.

**Suggested order** (each step says where its result is written)
1. **Baseline in WSL:** `make check`, then `make test`. This is the first evidence for "WSL2 is
   Tier 1", which SPEC §3.4 still calls untested.
   - Rerun failures alone first: the m9 web tests flake under load.
   - Each real failure becomes a WIN2 bullet, or a fix in this PR if it's small. "Tested on WSL
     <version>" goes into SPEC §3.4.
2. **WIN1 by hand in WSL** (each check covers a path the macOS tests can't reach):
   - In Windows Terminal, run the ptyro TUI inside WSL. Prompt jumps (`[`/`]` in copy mode),
     working/idle and the directory should work in a bash session.
   - **`pwsh.exe` started from a ptyro session in WSL** (Windows interop). Its prompt sends OSC
     `9;9` with a `C:\…` path, and the session's directory should read `/mnt/c/…`.
     - With `[automount] root = /win/` in `/etc/wsl.conf`, it should read `/win/c/…`.
     - A `\\wsl.localhost\<distro>\home\…` path should read `/home/…`.

     These conversions are only unit-tested so far (`osc9_cwd`). Note the integration snippet
     isn't loaded into `pwsh.exe` this way, because ptyro only starts it for the session's own
     shell. Run `ptyro shell-init pwsh | Out-String | Invoke-Expression` in it first.
   - Windows Terminal's own "duplicate tab in the same directory" uses the same OSC `9;9`, so
     both should agree.
3. **WIN0.1, the WSL survival spike.** `make spike-wsl` (`scripts/spike-wsl.sh`, written
   2026-11-01; first run in WSL 2026-11-02, see WIN0.1 below).
   - `make spike-wsl ARGS="start <label>"` starts three heartbeats, each writing
     `<epoch> <boot id>` every 10 s. Each daemon has its own `PTYRO_HOME`, so your real ptyro is
     never touched.
     - **control:** a plain `setsid nohup` loop;
     - **bare:** a session in the daemon that `ptyro new` starts on demand;
     - **service:** a session in a daemon run by a systemd user unit (`ptyro-spike-wsl.service`), only when systemd is PID 1.
   - Close every WSL terminal and wait at least an hour. Then, in a new terminal, run
     `make spike-wsl ARGS=check`.
     - The last beat says when each heartbeat stopped.
     - A changed boot id means the VM restarted; a changed PID 1 start time means only the distro did.
     - It writes a Markdown report under `~/.local/state/ptyro-spike-wsl/`, with the settings at
       start and now: `wsl.exe --version`, `/etc/wsl.conf`, `.wslconfig` and linger.
   - Repeat for each setting, changing one at a time. The list is at the top of the script:
     - nothing set;
     - `[boot] systemd=true`;
     - `loginctl enable-linger`;
     - `vmIdleTimeout=-1`, plus `instanceIdleTimeout=-1` where the release has it.
   - `ARGS=clean` stops everything and keeps the reports. Results go into SPEC §20 with [V], and
     the keep-alive that works into WIN2's "Survival".
   - **If the script misbehaves in WSL, fix it first.** It is untested there: interop (`cmd.exe`,
     `wsl.exe` output in UTF-16), the systemd user instance and `loginctl` are the likely spots.
4. **WIN2.** It needs WIN0.1's answer.
   - ~~Also settle the [U] fact that hosted `windows-latest` runners have only WSL1, in RESEARCH
     IV.3 and WIN0.5 (f). Run `wsl --status` in a throwaway workflow on a branch.~~ [settled
     2026-11-03] They have WSL2 (WSL 3.0.3.0, systemd on); `windows-11-arm` has none. CI's `wsl`
     job runs `make test-wsl` (SPEC §20.10).
   - If they do have only WSL1, registering this machine as a self-hosted runner is the cheap way
     to get WSL2 into CI. The runner's labels and setup go in the README.
5. **WIN0.4, then WIN3** (the native client against the WSL daemon). Do WIN0.4 natively first.
   That gives the real list of crates that fail, before trying `cargo xwin` from macOS.
6. **WIN0.2 and WIN0.3** (the ConPTY spikes). They decide track D, which doesn't start until
   their answers are in SPEC.

**Open questions found while building WIN1** (for track D unless noted)
- **The pwsh profile path assumes `~\Documents`.** `ShellKind::rc_line` and `uninstall`'s
  `rc_files` use `%USERPROFILE%\Documents\PowerShell\…`. With OneDrive's folder backup on, the
  real profile is under `OneDrive\Documents`. Ask pwsh (`$PROFILE.CurrentUserCurrentHost`) or use
  the Documents known folder instead.
  - It only matters for the health hint and for `uninstall` finding a line someone added by
    hand, since auto-integration never writes to `$PROFILE`.
  - Windows PowerShell 5.1 keeps its profile in `WindowsPowerShell\`, not `PowerShell\`.
- **`-Login` is dropped on Windows** (pwsh supports it only on Linux and macOS). The pwsh argv
  path for Windows is unit-tested only.
- **PSReadLine typeahead** (SPEC §8.7, [V] 2026-11-01): PSReadLine drops the Enter of a line
  typed during its first ~0.5 s, ptyro or not. `tests/win1.rs` presses Enter again when nothing
  ran, after a fixed 700 ms wait failed on the macOS runner. Check how long the window is on
  Windows, especially in Windows PowerShell 5.1. If `ptyro send` to a new pwsh session should
  just work, the daemon needs to know when PSReadLine is reading (there is no signal today).
- ~~**`XDG_CONFIG_HOME` is ignored when ptyro looks for fish's and pwsh's startup files**~~
  [fixed 2026-11-01] `ptyro_core::config::config_home` is the one rule (SPEC §8.7). The health
  hint, `doctor`, `init`'s completions line, profile detection, `uninstall` and the systemd unit
  all use it. On Windows pwsh ignores the variable, and its profile stays under `Documents\PowerShell`.
- **The integration files** live under `<data>/integrations/shell/` with Unix modes (0700). WIN7
  gives them an ACL check.
- **cmd.exe:** ConEmu's `9;12` is read as a prompt mark, so cmd with clink gets prompt jumps.
  There is no cmd snippet. Deeper cmd support was rejected (RESEARCH III.3).

**Rules worth repeating** (all in AGENTS.md, and they bit during WIN1)
- When testing inside a ptyro session, unset `PTYRO_SOCKET`, `PTYRO_SESSION_ID` and
  `PTYRO_CONFIG`. A test daemon once deleted the real socket.
- Stage only your own files, never `git add -A`. Leave co-authored-by lines out of commits.
- Every feature needs its `docs/parity.md` row (the TUI cell starts with an action, `shown:`,
  `waived:` or `gap:`), its settings schema entry, and its `make` target.
- `make bump` when a task is done (not for bug fixes). If the tag it wants already exists, merge
  master first: master moves on while a WIN branch is open (it released 0.0.42 during WIN1).
- Releases: merge, check master's CI is green, then push a lightweight `v<version>` tag on
  master. The tag runs `release.yml` (gated on the same checks) and CI again.
- `gh pr edit` currently fails on a Projects-classic deprecation. Update a PR's body with
  `gh api -X PATCH repos/nealhardesty/ptyro/pulls/<n> -F body=@file`.
- Push with an explicit branch (`git push origin <branch>`). With `push.default = matching` (the
  owner's Mac has it in `~/.gitconfig`), a bare `git push` also tries a stale local `master`.

- [x] **WIN0 Spikes and decisions** **M** **Closed 2026-12-18:** every item under it is built, decided or shelved.
  - [x] **WIN0.1 Does WSL keep the daemon alive?** (R-WIN-05) On the current WSL release, start
    the daemon from a terminal, and separately as a systemd user service, then close every
    terminal and check an hour later. Try with and without `vmIdleTimeout=-1` /
    `instanceIdleTimeout=-1` and `[boot] systemd=true`. Reports since WSL 2.5.7 say the distro
    stops 15–20 s after the last terminal closes, even with a service running (microsoft/WSL
    #13291, #13416) [S]. Write the result and the keep-alive that works into SPEC §20. If none
    works, say so in the README's requirements. `make spike-wsl` (`scripts/spike-wsl.sh`, written; see the handoff above for how to run it).
    **Answered 2026-11-03** (WSL 2.6.2.0, SPEC §20.10): no setting inside the distro keeps it up.
    A throwaway systemd distro, with a system service and a user service under linger, stopped
    13–14 s after its last `wsl.exe` exited. The overnight spike lived because its heartbeats
    were started from a terminal, whose `wslhost.exe` outlived the terminal and held the distro.
    What does hold it is a `wsl.exe` back into the distro, so the daemon now runs one (WIN2
    "Survival"). Left for later: Windows sleep and hibernate.
  - [x] **WIN0.2 ConPTY fidelity.** (R-WIN-09) [done 2026-11-03: SPEC §20.13, `spikes/conpty/REPORT.md`] `make spike-conpty`: a small Windows program that
    plays `ptyro-term`'s fixture streams through ConPTY and compares what comes out. Run it with
    and without `PSEUDOCONSOLE_PASSTHROUGH_MODE`, and with the conhost built into Windows against
    the `conpty.dll` from Microsoft's NuGet package. Check:
    - OSC 7501, 133 (with `cmdline=`), 9, 777, 7, 9;9, 52 and 8;
    - every DCS that ptyro's query responder answers or reads (SPEC §5), since Warp found unknown DCS dropped;
    - mode 2026, bracketed paste, mouse modes, the kitty keyboard protocol;
    - the order of OSC against text;
    - resize reflow (does ConPTY repaint, and does the repaint pollute scrollback?);
    - Ctrl+C reaching a child, and closing the console;
    - real Claude Code and Codex screens, recorded and compared with the same versions on macOS.

    The results go into SPEC §20 and decide (b) or (c) in DD3.4 item 1.

    **Answered (2026-11-03, Windows 11 25H2; SPEC §20.13).** The inbox conhost repaints its own
    buffer. It sends ptyro's OSCs and mode switches ahead of their text, answers most queries
    itself and drops OSC 10/11, re-encodes SGR, drops sixel, and repaints on resize, which adds or
    loses history. The packaged conpty.dll passes the program's bytes through unchanged: in
    order, every query passed on to ptyro, no repaint on resize, 3.5 times the throughput.
    `PSEUDOCONSOLE_PASSTHROUGH_MODE` changes neither. Keys need care: kitty CSI u for programs
    that push kitty flags, win32-input-mode for the rest (PSReadLine reads records; CSI u breaks
    it). Recorded Claude Code, Codex and vim screens come through with the same text in both. The
    live-agent comparison with macOS became the fixture replay: the same recorded bytes through
    ConPTY into ptyro's emulator. **Decided (c): bundle conpty.dll and OpenConsole.exe**
    (about 1.2 MB per architecture, MIT, signed by Microsoft), with the inbox ConPTY as the
    fallback (owner, 2026-11-04; WIN0.5 g, below).
  - [x] **WIN0.3 Taking over a pseudoconsole.** Can a second process, given duplicated handles,
    keep driving a pseudoconsole after the first exits? If yes, a re-exec-like upgrade is
    possible. If no, live upgrade on Windows means holder processes (R-WIN-13) or none.
    **Yes (2026-11-03; SPEC §20.13), with both ConPTYs.** A process given the two pipe ends, the
    `HPCON`'s three handles and the child's handle reads, types, resizes and closes after the
    creator has exited, whether it inherited them at creation or had them copied in while it ran.
    The one trap is the old process's pending read, which must be cancelled first. So a
    re-exec-like live upgrade is possible on Windows without holder processes. WIN0.5 (d) was
    reopened on this and decided for a live upgrade (owner, 2026-11-04).
  - [x] **WIN0.4 Cross-build.** `cargo xwin check` for `x86_64-pc-windows-msvc` and
    `aarch64-pc-windows-msvc` from this Mac: which crates build once the `compile_error!` moves
    from `ptyro-core` to the daemon side, and whether ring, the bundled SQLite and zstd build with
    the xwin sysroot (H2 noted they fail with no Windows C compiler). This becomes
    `make check-windows` (WIN3).
    **Done 2026-11-03** (from WSL, not the Mac: the same Linux host route; SPEC §20.11):
    - ring, SQLite and zstd build for both targets. ring on ARM64 needs `scripts/xwin/clang`
      (cargo-xwin's clang-cl flags in the form ring's GNU-style clang wants).
    - With the `compile_error!` lifted, the client side needs about 65 small changes (file modes,
      uids, `setsid`, process groups) and two designs: the client's transport (no Unix socket;
      WIN3's `wsl://` goes over stdio) and how the TUI reads the outer terminal's colour replies
      (`outer.rs` polls stdin's fd). The full table, crate by crate, is SPEC §20.11.
    - `ptyro-tui` depends on `ptyro-pty` only for `CLIENT_ENV` and `local_time_hm`: moving those
      to `ptyro-core` frees the whole client from Unix PTYs.
    - `make check-windows` exists: today it checks the C libraries for both targets; WIN3 adds
      each ptyro crate as it builds (`CRATES`), and puts it in `make test` and CI.
    - Done natively? Not needed for the list (the compile errors are the same), and this
      machine has no Build Tools. WIN3's first native build on Windows is still worth doing once.
  - [x] **WIN0.5 Owner decisions** (owner, 2026-10-31; in SPEC §3.4 as **[decided]**):
    - (a) **Repos live in Windows.** Native Windows is the goal, so all four tracks are in scope.
    - (b) **Native Windows is Tier 1.** *What it costs:*
      - **Money: nothing.** The repo is public, and GitHub's standard runners, Windows included, are free for public repos.
      - **Time:** a `windows-latest` job runs beside the three existing ones (about 13–15 min today). Windows runners build Rust more slowly, so expect it to be the slowest job [U until measured]. It runs in parallel, so a PR waits for the slowest job, not the sum.
      - **Upkeep, the real cost:** every change from WIN onward must keep Windows green. That means a Windows path for each new Unix call, `cfg(unix)` tests marked with a reason, and Windows-only flakes like m9's. Plan on roughly 10–20% more effort per feature that touches processes, files or the PTY, and close to none for TUI, web or protocol work [U, an estimate].
      - **Release:** two more targets (x64, ARM64) and code signing (WIN12).
    - (c) **Setup, verify, worktree and `run` commands:** a per-project `shell = auto | pwsh | bash | cmd | sh`, `auto` by default (DD3.4 item 3).
    - (d) **Upgrade on Windows: a live upgrade by handover** (owner, 2026-11-04). No holder
      processes; R-WIN-13 stays an idea. ~~Restart and resume~~ (2026-10-31, when holders looked
      like the only way) is now only the fallback when a handover fails. WIN0.3 found the new
      daemon can inherit each pseudoconsole's handles, as `handoff.rs` hands over fds on Unix.
    - (g) **Bundle the packaged ConPTY** (owner, 2026-11-04): conpty.dll and OpenConsole.exe from
      Microsoft.Windows.Console.ConPTY, pinned and signature checked, beside `ptyro.exe`, with the
      inbox one as the fallback. WIN0.2's evidence is in SPEC §20.13.
    - (e) **Windows 11 only**, x64 and ARM64.
    - (f) **WSL2 is Tier 1 too.** ~~*The catch:* GitHub's hosted Windows runners are believed to offer only WSL1, because WSL2 needs nested virtualization [U, check in WIN2].~~ [checked 2026-11-03: `windows-latest` has WSL2 and boots Ubuntu 24.04 with systemd; CI's `wsl` job runs `make test-wsl` there. The rest of this item is moot.] Tier 1 WSL2 then needs either a self-hosted runner (a Windows 11 machine or VM with WSL2, registered to the repo; free apart from the machine) or a cloud VM size that supports nested virtualization (paid). Until one exists, `make test-wsl` runs by hand before each release.
    - Following from (b) and (f): once WIN ships, the ROADMAP convention "a milestone is not done until that demo works on Linux *and* macOS" becomes "Linux, macOS, Windows 11 and WSL2" (WIN14 changes it).

### Track A — PowerShell everywhere

- [x] **WIN1 PowerShell sessions, first class** (R-WIN-01, R-WIN-02, R-WIN-03) **M**
  - `ptyro shell-init pwsh` (and `powershell` as an alias):
    - `prompt` emits 133;D with the exit status (`$LASTEXITCODE` after a native command, else from `$?`), then OSC 7, then 133;A, and 133;B after the prompt text;
    - a PSReadLine Enter wrapper emits 133;C with `cmdline=` (control characters removed, 200 characters at most, as the other shells);
    - it does nothing outside ptyro (`$env:PTYRO` unset) and does nothing twice;
    - it leaves the prompt alone if oh-my-posh or starship already emit 133.
  - **No setup by default:** when ptyro starts a shell session, it loads the snippet itself after the user's own startup files:
    - pwsh: `-NoLogo -NoExit -Command ". '<file>'"`;
    - bash: `--rcfile` that sources `~/.bashrc` first;
    - zsh: a `ZDOTDIR` that sources the user's own files;
    - fish: `--init-command`.

    New option `shell.integration = auto | off` (schema entry; TUI and web settings panel). `shell-init` stays for shells started some other way.
  - Read **OSC 9;9** as a directory, next to OSC 7, converting a Windows path when the session is in WSL.
  - pwsh as a known shell in the `shell` adapter (SPEC §8.7): no `-l` on Windows (`-Login` exists only on Unix), the shell's name in the pane header, `doctor` shows whether each shell's integration is active.
  - README: a PowerShell section (setup is automatic; `shell-init pwsh` for shells started elsewhere; `ptyro … --json | ConvertFrom-Json`, R-WIN-19).
  - Tests with a real `pwsh` when one is installed (skipped with a message when not), plus unit tests of the snippet text.

  *Done when:* on macOS with nothing added to `$PROFILE`, a pwsh session in ptyro shows working
  while a command runs and idle at the prompt with the last exit code, `[`/`]` jump between prompts
  in copy mode, and the session's directory follows `cd`, in the TUI and the web. The same holds in
  bash, zsh and fish sessions with nothing in their rc files.
  *Built (2026-10-31):* SPEC §5.7 (the OSC 9 row) and §8.7. `ptyro_core::shell` holds the four
  snippets and how to start each shell (bash `--init-file` with login emulation, zsh through a
  `ZDOTDIR` that hands the user's back, fish `--init-command`, pwsh `-NoExit -Command`); the daemon
  writes them under `<data>/integrations/shell/` and runs `Spawned.exec`, so the session keeps the
  argv it was asked for. `[shell] command` and `[shell] integration` sit in a new Shells section of
  the settings panel (TUI and web). A bare shell (`ptyro new -- pwsh`) is a shell session. `ptyro
  doctor` has a "shell" section. `uninstall` takes the line out of `$PROFILE` too. Tested with
  real bash 3.2 and 5.3, zsh, fish 4.9 and pwsh 7.6 (`tests/win1.rs`; each shell skipped with a message when it isn't installed).
  *Beyond the plan:*
  - OSC `9;9` used to raise a desktop notification at every prompt; ConEmu's numbered OSC 9 commands are now never notifications, and `9;12` is a prompt mark (cmd.exe with clink).
  - bash before 4.4 (macOS's own 3.2) never said `working`; a DEBUG trap now sends the command line when no other trap is set.
  - pwsh hands `$?` and `$LASTEXITCODE` to the wrapped prompt (oh-my-posh still turns red), and tells a failed cmdlet (1) from a native program's exit code.
  - macOS's `/etc/zshrc` would have moved `HISTFILE` into ptyro's directory; it is put back.

  *Not done:* `-Login` is dropped
  on Windows (Track D).

### Track B — WSL for real

- [x] **WIN2 WSL: bridged and doctored** (R-WIN-04, R-WIN-05) **M** **Closed 2026-12-18:** every item under it is built, decided or shelved.
  - ~~Detect WSL (`WSL_DISTRO_NAME`, or `/proc/sys/kernel/osrelease`), shown in About and `doctor`.~~ [built 2026-11-02] `ptyro_core::wsl` (SPEC §3.4), which falls back to `wslpath -w /` for the distro when the daemon runs as a systemd unit. The emulator's OSC 9;9 mapping uses it too.
  - ~~**Survival:** whatever WIN0.1 found works becomes what ptyro does by default. For example, `ptyro service install` uses systemd when it is enabled, and if it isn't, offers to turn it on (it edits `/etc/wsl.conf` after asking, then says `wsl --shutdown` is needed).~~ [built 2026-11-03] The daemon holds WSL open while it runs, with a `wsl.exe` back into its own distro (`[daemon] hold_wsl`, on by default, in the settings panel; SPEC §20.10). It changes no system setting: the hold ends when the daemon does. `daemon status`, About (CLI, TUI, web) and the web's Daemon page say whether it holds. `install-service` with systemd off enables the unit by hand and offers to turn systemd on (it asks, then edits `/etc/wsl.conf` through sudo). A first version (PR #54, before the measurement) turned on systemd and linger instead; measured, neither keeps WSL up, so it was replaced before merging.
  - **Bridges:**
    - ~~alerts become Windows toasts through `powershell.exe`, unless a sink is configured;~~ [built 2026-11-02] the `desktop` channel is a Windows toast inside WSL. The owner chose (2026-11-02) to keep it off by default, as on other platforms: it shows once `desktop` is among the channels;
    - ~~links, the pairing page and files open on Windows (`wslpath -w`, `explorer.exe`);~~ [built 2026-11-02] About's `⏎` and the file manager (`files`) open through `explorer.exe` with the Windows path (`{winpath}`). [built 2026-11-03] The pairing page too: `ptyro pair --open` opens a one-time link in the Windows browser, which signs that browser in, and offers to have Windows trust ptyro's certificate first (user store, Windows confirms). TUI `remote.pair.browser`, web More → Web app → Open on the computer (SPEC §16.4);
    - ~~"open in editor" prefers VS Code's Remote-WSL when `code` is the editor.~~ [built 2026-11-02] `code`/`cursor` are found under the Windows profile when off `PATH` and run with `WSL_DISTRO_NAME`, which VS Code's script needs to open through Remote-WSL (SPEC §20.10).
  - **doctor**, each finding with its fix offered, not a command to type:
    - ~~the daemon won't survive the last terminal;~~ [built 2026-11-03] `wsl survival`, from the daemon's own status: ok while it holds WSL; with `hold_wsl` off, a warning whose fix opens the setting (the TUI's badge and the web's Health page); a daemon too old to hold gets `ptyro daemon upgrade`;
    - ~~systemd is off;~~ [dropped 2026-11-03] systemd doesn't keep WSL up (WIN0.1), so it isn't a doctor finding; `install-service` offers it, since the service needs it;
    - ~~interop is off~~ [built 2026-11-03] tells interop turned off in `/etc/wsl.conf` from WSL's binfmt entry gone (another distro's systemd can drop it), each with its fix;
    - ~~the repo is under `/mnt/<drive>`~~ [warning built 2026-11-02] Its "move it" fix (clone into the distro, register the copy) is **shelved** (owner, 2026-11-03: the warning is good enough for now). If it comes back, it is its own task;
    - ~~setup scripts with CRLF line endings~~ [warning built 2026-11-02: any file a project's script names] Converting them was to come with the move, so it is shelved with it;
    - ~~`serve` unreachable from the phone without `networkingMode=mirrored` or Tailscale;~~ [built 2026-11-02] with `access = open` under NAT (`wslinfo`). The TUI health badge and the web's Health page open the `remote.access` setting as the fix;
    - ~~a WSL version with a known regression.~~ [resolved 2026-11-03] The regression people meet (microsoft/WSL#13416: the distro stops 15 s after the last terminal, services or not; 2.5.10 through 2.7.3) is what the daemon's hold works around, and the hold doesn't depend on the version, so there is no list of bad versions to keep. Verified on 2.6.2.0 (SPEC §20.10); hosted runners carry 3.0.3.0.
  - ~~Windows Terminal: aggregate progress through OSC 9;4 when `WT_SESSION` is set (R-STA-07, C12).~~ [built 2026-11-02] yellow while a session needs you, red while one has an error, busy while one works; each look is chosen in the settings panel (`ui.progress_blocked`, `progress_errored`, `progress_working`; owner's ask, 2026-11-02).
  - ~~`make test-wsl`: the test suite run inside a WSL distro, documented for a Windows machine.~~ [built 2026-11-02] `make check` inside the distro, or from Git Bash through `wsl.exe`. [built 2026-11-03] In CI too: the `wsl` job, on `windows-latest` (it has WSL2: SPEC §20.10), free for a public repo and about 20 minutes, in parallel with the other jobs.

  *Done when:* on Windows 11 with WSL2, a daemon started from Windows Terminal is still running an
  hour after every terminal closed (or `doctor` says why not and fixes it). An agent's alert pops
  up as a Windows toast, the pairing page opens in the Windows browser, and a repo under `/mnt/c`
  gets its warning ~~with a working "move it" fix~~ (shelved, owner 2026-11-03).

### Track C — A native client

- [x] **WIN3 `ptyro.exe`: the client on Windows** (R-WIN-06, R-WIN-07, R-WIN-08) **L** [everything built 2026-11-03; done once the hand checks at the end pass (the owner, later)] **Closed 2026-12-18; dropped 2026-11-18 (owner: native Windows removed; WSL2 stays): the client was removed and its hand checks won't be done.**
  - ~~The `compile_error!` moves from `ptyro-core` to the daemon side. `ptyro-core`,
    `ptyro-protocol`, `ptyro-client`, `ptyro-term`, `ptyro-tui` and the `ptyro` binary build
    for Windows, with daemon-only code behind `cfg(unix)` until track D.~~ [built 2026-11-03]
    `ptyro_core::os` holds what differs; ptyro-tui and the binary take the daemon side only on
    Unix; daemon-host commands say to run them in WSL. `/dev/urandom` became getrandom (a real
    Windows bug). `ptyro.exe` asks for an 8 MiB stack (SPEC §20.11).
  - ~~**`--remote wsl://<distro>`** (and `wsl://` for the default distro): `wsl.exe -d <distro> --
    ptyro proxy` over stdio, the same shape as `ssh host ptyro proxy` (`remote.rs`). Version
    mismatches get the existing message and fix.~~ [built 2026-11-03] with a plain message when
    the distro doesn't exist (SPEC §16.2).
  - ~~**First run on Windows:** with no native daemon, ptyro looks for a WSL distro that has ptyro:~~ [built 2026-11-03]
    - ~~one found: "Ubuntu (WSL) runs ptyro 0.0.42. Use it? [Y/n]", remembered as `client.default_remote` (schema entry);~~ without a terminal it is used and a note says how to keep it;
    - ~~none found: offers to install ptyro in the default distro.~~ with the README's install line.
  - ~~Paths that come from the daemon are its paths, never this computer's. "Open in editor" and
    "reveal" go through the daemon to WIN2's bridges.~~ [built 2026-11-03] the TUI's "open in" and
    `wt open` ask the daemon for its editors and have it open them, for any remote client; the
    working directory a Windows client sends is the distro's (`C:\src` is `/mnt/c/src`).
  - **Windows Terminal:**
    - ~~`attach` / the TUI's "open in new tab" use `wt.exe -w 0 nt` (or `sp` for a pane) when `WT_SESSION` is set;~~ [built 2026-11-03] `attach --tab|--pane`, the TUI's `session.tab` / `session.pane`, and the web's "Open on the computer"; tmux first when ptyro runs inside it (SPEC §12);
    - ~~the kitty keyboard protocol when WT reports it;~~ [not needed, 2026-11-03] a console hands keys over as records with the virtual key and every modifier, so Shift+Enter, Ctrl-I and Tab already arrive apart through crossterm; the TUI treats the terminal as one that tells them apart and pushes nothing (SPEC §20.12);
    - ~~Ctrl-Q conflicts listed in `doctor`, as for VS Code (SPEC §20.5).~~ [built 2026-11-03] `terminal windows terminal`: a binding in your `settings.json` that takes ptyro's prefix (WT's own defaults take neither Ctrl+Q nor Ctrl+Space [S]); its fix opens `ui.prefix`.
  - ~~**`make check-windows`:** cargo-xwin builds both Windows targets from macOS or Linux. `make
    test` runs it when xwin is installed and says so when it isn't. CI gets a `windows-latest`
    job that builds and runs the client crates' tests.~~ [built 2026-11-03] every client crate
    with its tests and `ptyro.exe`, x64 and ARM64; CI's `windows` job runs `make test-windows`.
  - ~~README: "Windows" section (install the client, point it at WSL).~~ [built 2026-11-03]
  - **Found while building it, then built (2026-11-03):**
    - ~~the outer terminal's colours (`outer.rs`)~~: Windows Terminal's OSC 10/11 answers come in
      as key presses with the ESCs dropped; `outer::console_replies` picks them out, so sessions get
      WT's own colours (seen end to end: a WSL session answered with the tab's scheme; SPEC §20.12);
    - ~~release builds of `ptyro.exe`~~: the release workflow builds, checks and attests
      `ptyro-<v>-{x86_64,aarch64}-pc-windows-msvc.zip` natively (`windows-latest`,
      `windows-11-arm`), with `make test-windows` in its checks; `scripts/install.ps1` (`irm … |
      iex`) installs one, checksum and provenance checked, onto the user's `PATH`; `make
      dist-check` proves it on Windows, a tampered zip refused. A `dry_run` input rehearses the
      whole release on a branch. Signing stays WIN12;
    - ~~a Windows user's `ptyro config` edits the client's own config~~: `settings::read_by_client`
      says whose a setting is. With a remote daemon the settings panel tags the daemon's
      "daemon's" and opens the daemon's own file to change one (owner's choice, 2026-11-03:
      label and offer the fix; editing both files from one panel was the bigger option), and
      `config set`/`unset` say where it lives. Full editing of a remote daemon's settings from one
      panel is left for later (also for ssh remotes);
    - `ptyro uninstall` on Windows: removes the running `ptyro.exe` (moved, then deleted once it
      exits), its folder and the installer's `PATH` entry, and keeps WSL's ptyro; and on every
      platform it no longer follows a saved remote (it would have stopped that daemon and its
      sessions);
    - tool sessions started from a remote client's TUI (`config.edit`, the CLI's long tail) ran
      this client's binary path on the daemon's computer; they run that computer's `ptyro`.

  *Done when:* in Windows Terminal, `ptyro.exe` (no WSL shell open) shows the WSL daemon's
  sidebar, attaches to a Claude session with keys, mouse and clipboard working, opens a second
  session in a new WT tab, and `ptyro ls --json` works from PowerShell.
  [2026-11-03: seen from PowerShell and a Windows console on Windows 11: the sidebar, attaching
  and typing (a bash session; Claude not tried), `ls --json | ConvertFrom-Json`, `new`, and WT
  tabs (`wt.exe` into the distro). Still to see by hand in Windows Terminal: mouse, clipboard,
  and a Claude session.]

### Track D — A native daemon (only after WIN0.2, WIN0.3, WIN0.5)

- [x] **WIN4 Platform seams** **M**: no behaviour change, tests green before and after. [built 2026-11-04] [removed 2026-11-18]
  - ~~All PTY, process, port and probe code behind `ptyro-pty`'s existing functions, with a `cfg(windows)` module next to `cfg(unix)`.~~ `ptyro-pty` is `unix.rs` (today's code) and `windows.rs` behind one set of functions and types (`Reader`, `Writer`, `Master`, `Signal`; `resize`, `exit_parts`, `own_group` are new). The Windows side compiles, gives process groups and exit codes, and answers "not yet: WIN5, run the daemon in WSL" for sessions; the PTY types have no values there. `make check-windows` and CI's `windows` job build and test it. The daemon's own `process_group(0)`, `ExitStatusExt` and a copy of `alive()` went behind it. Left where their tasks are: the handoff (WIN9), the socket and signal handling (WIN5), file modes (WIN7), `wsl_hold` (WSL only).
  - ~~One `paths` module in `ptyro-core`: `%LOCALAPPDATA%\ptyro` for state and the database, `%APPDATA%\ptyro` for config, XDG variables when set.~~ WIN3 built the module; the XDG variables now win on Windows too (SPEC §14.1).
  - ~~One `default_shell()` replacing the 33 places that read `$SHELL` directly. One `command_shell()` replacing the `sh -c` sites outside tests.~~ `ptyro_core::shell`: `default_shell()` (5 readers were left by then), `default_shell_argv()`, `command_argv(shell, line)` (each shell's flag), `command_shell(line)` and `editor_command(editor, path)`.
    - Found: the TUI's "run a command" sent the *client's* `$SHELL` and the web `sh -c` to the daemon, which a Windows client would get wrong for WSL. They now send the line (`SpawnSpec.command`, protocol 1.27) and the daemon runs it through its own shell; it needs full scope from a device, like any command line.
    - Found: `ptyro config edit` and `cs contract edit` ran `sh -c`, which a Windows client doesn't have; `editor_command` quotes the path for PowerShell or cmd there.
    - Kept on `sh`, each for its task: Claude Code's status line (Claude runs it through bash everywhere: WIN8), the inspector's "commit in editor" (`"$@"`: WIN6), a verify check's `exec 2>&1` (WIN6), ssh remotes (WIN11), and what runs inside WSL.
- [x] **WIN5 ConPTY sessions and named pipes** (R-WIN-09, R-WIN-10) **L** [removed 2026-11-18] [built 2026-11-04; the native daemon is opt-in, WSL's stays the default (owner, 2026-11-04): `client.default_remote = local`]
  - ~~The ConPTY backend~~ [built] in `ptyro-pty`'s `windows.rs` (SPEC §20.13 "Built"):
    - ~~`CreatePseudoConsole` and `ResizePseudoConsole`, with overlapped pipe I/O (or one reader thread per session, if WIN0.2 says so);~~ anonymous pipes can't be overlapped: they go through tokio's blocking pool;
    - ~~a Job Object per session that kills the whole tree;~~ `KILL_ON_JOB_CLOSE`, the program suspended until it is in the job; a structured agent's (on pipes) too (`ptyro_pty::contain`);
    - ~~Ctrl+C, exit codes, `ClosePseudoConsole` on terminate;~~ INT types Ctrl+C, HUP/TERM close the console, KILL ends the job; the console closes itself once the job is empty, which ends the output;
    - ~~PATHEXT resolution, with `.cmd`/`.bat` wrapped in `cmd.exe /d /c` and escaped as Rust's std does;~~ on the child's PATH; System32's cmd.exe, `%` neutralised, line breaks refused (`cmdline.rs`, tested on Unix too);
    - ~~the bundled `conpty.dll` + `OpenConsole.exe` (WIN0.5 g), found beside `ptyro.exe`; the inbox ConPTY when they are missing, which `doctor` reports;~~ `make conpty` (pinned, SHA-256), in the zips, installed and uninstalled; the daemon warns without them (doctor, TUI, web);
    - ~~keys: kitty CSI u to a program that pushed kitty flags, win32-input-mode otherwise (SPEC §20.13).~~ the emulator follows `?9001h`; `encode_key` sends console records then.
  - ~~The daemon listens on `\\.\pipe\ptyro-<user SID hash>[-instance]` with a user-only DACL and `PIPE_REJECT_REMOTE_CLIENTS`. The client's pid is recorded where the Unix code records the peer. `PTYRO_SOCKET` names a pipe on Windows.~~ [built] The name hashes the user's runtime folder (per user and per `PTYRO_HOME`); the DACL admits only the user's SID; and since pipe names are one namespace, the client refuses a pipe another user serves (`ptyro_pty::pipe`). `listen.rs` is the seam.
  - ~~Status sources (OSC 7501, 133, 9, 777, hooks) checked end to end with the fake agent under ConPTY.~~ [built] `tests/win5.rs` in CI's `windows` job, with the packaged ConPTY beside the binaries.
  - **Found while building it:**
    - the daemon itself builds for Windows now (its `compile_error!` is gone): file modes through `ptyro_core::os` (new: `symlink`, `allocated`), stopping on Ctrl+C/Break/close/shutdown; the handoff, the WSL hold and Claude's inbox socket stay Unix's (WIN9, WSL only, WIN8);
    - `ptyro.exe` carries the daemon; `daemon start` works there; `local` is a remote value meaning this computer's own daemon, the only way Windows starts one by itself;
    - the folder a Windows client sends a native daemon is the Windows path (verbatim prefixes dropped); the distro's only for a daemon elsewhere;
    - the fake agent runs on Windows (`ptyro_pty::console`: raw input, size, input polling);
    - Smart App Control here refused the unsigned debug `ptyro.exe` with the daemon in it and ran the release build: hand checks use release builds (§20.12).
    - ~~`cs land` measured a PR's no-checks grace and its one-hour limit on the wall clock~~ [fixed]: in WSL2 that clock was seen 2 s ahead of the monotonic one after 30 s, which ended the grace early (`tests/land.rs` failed 2 in 5 here). It uses `Instant` now.
    - **Not fixed, for its own change:** when reading the PR's head commit fails, `land_pr` merges without `--match-head-commit`, so a push since the checks can be merged unseen. Seen once in 20 runs of `tests/land.rs` here, under parallel load (0 in 38 on master, so possibly timing alone). It should poll again instead, which needs the fake `gh` to give every PR a `headRefOid`.
  - **Left for later:** `is_raw` and the foreground program's name and directory (WIN7: the console's modes and process list); `daemon upgrade` says WIN9 and how to restart; hooks through Git Bash's `sh` as Claude uses it, with `ptyro.exe`'s path quoted for it (WIN8 checks real agents).
- [x] **WIN6 Shells and commands** (R-WIN-11) **M** [built 2026-11-04] [removed 2026-11-18, but for what Unix kept: no `exec 2>&1` in checks, "commit in editor" as a git alias, the CRLF finding]
  - ~~Default interactive shell `pwsh.exe` → `powershell.exe` → `%COMSPEC%`, changeable in the settings panel.~~ [built WIN4; WIN6] `shell.command` in the settings panel says so as its default.
  - ~~Per-project `shell = auto | pwsh | bash | cmd | sh` (schema entry), with `auto` choosing by extension: `.ps1` → pwsh, `.sh` → bash, inline → the default shell.~~ [built] `[scripts] shell` (settings panel, project scope); `auto` also sends another tool's imported script to bash. A shell other than `auto` is part of the trust fingerprint; `auto` isn't, so trust given before still holds (a test pins a fingerprint from before). `.ps1` runs with `-ExecutionPolicy Bypass` (ptyro's trust is the gate). Setup, archive, after_turn, run scripts and verify checks all go through it (`ProjectConfig::script_argv`).
  - ~~Git Bash found where Git for Windows puts it. If missing, a `.sh` setup step offers `winget install Git.Git` as its fix.~~ [built] Program Files, `%LOCALAPPDATA%\Programs\Git`, beside `git` on `PATH`, never `System32\bash.exe` (WSL's). Missing: the script's error and a `doctor` finding say `winget install --id Git.Git -e`.
  - ~~CRLF in scripts detected and offered a fix.~~ [built] `doctor` (every platform) finds bash scripts with CRLF; `ptyro project line-endings` (TUI action and health ⏎, web ⋯ and Health; protocol 1.28) rewrites them with LF in every checkout and suggests `*.sh text eol=lf`. The WSL-only check it replaces wanted "save it with LF" by hand.
  - ~~Competitors' committed configs (M5.10) keep working through bash.~~ [built] `auto` runs an imported script in bash (Git Bash on Windows), also on Unix, where it used to be `$SHELL`.
  - ~~From WIN4: a verify check runs `exec 2>&1; <command>` (POSIX), the inspector's "commit in editor" runs `sh -c 'git add -- "$@" && …'`, and `command_argv` gives cmd.exe a line Rust's `Command` quotes with `\"`, which cmd doesn't read (`raw_arg` there).~~ [built] the `exec 2>&1` is gone (the log takes both streams already); "commit in editor" is a one-off git alias, which git runs with its own `sh` everywhere (tested with a space in a name); cmd's text after `/c` goes raw, through ConPTY and `ptyro_pty::command` alike.
  - Seen on Windows 11 with a release `ptyro.exe` and a native daemon: a `.ps1` in Windows PowerShell (its default policy refuses scripts), a CRLF `.sh` refused, rewritten by `project line-endings`, then run in Git Bash, and an inline line in PowerShell. `tests/win6.rs` runs the same in CI's `windows` job, with a quoted `cmd` line.
  - **Found, for WIN7:** a project added on Windows keeps its root as `\\?\C:\…` (`canonicalize`'s verbatim form), and shows it so.
- [x] **WIN7 Processes and files** (R-WIN-12) **M** [built 2026-11-04] [removed 2026-11-18, but for `ptyro_pty::acl`'s Unix mode check and fix]
  - ~~Foreground process for UX1.4 (an agent started by hand in a shell): the process tree under the shell (Toolhelp32), or the console process list.~~ [built] the newest child of the session's program in its Job Object (through a `cmd.exe` that only runs a batch shim), named by its image's stem, lowercase; an interpreter (node, bun, deno, python…) by the script it runs (`codex.js` → `codex`, a package's `cli.js` → the package's folder). Its directory from its PEB. `is_raw` stays unknown on Windows: only Unix job control (resuming a stopped program) reads it.
  - **Which session a process runs in** (who's calling, SPEC §17): the session whose Job Object holds it (`IsProcessInJob`), which a process can't leave; parent pids aren't followed on Windows (they are reused).
  - ~~Listening ports with `GetExtendedTcpTable` (`ports.rs`). "In use by" with Restart Manager (the chat.db check). Locks with `std::fs::File::lock`.~~ [built] IPv4 and IPv6; the tree from Toolhelp32. Locks were `File::lock` already.
  - ~~Mode bits become an ACL check that warns if the ACL is wider than the user. Symlinks fall back to junctions or copies, saying which.~~ [built] `ptyro_pty::acl`: `readable_by_others`, `writable_by_others`, `make_private` (Unix: the mode; Windows: an access list of the user, SYSTEM and Administrators, protected, inherited by a folder's contents). The config's doctor finding and its fix (TUI ⏎, web's "Make it private" through the save) use it; a config save narrows a wider list; the daemon narrows a shell-integration folder others could change (WIN1's note) and `doctor` says so. `os::symlink` makes a junction (`mklink /J`) for a folder and a hard link (else a copy) for a file when Windows refuses symbolic links (no Developer Mode), and says which in the notes.
  - ~~`NUL` for `/dev/null` (`ptyro-git`). Case-insensitive path comparison for projects and worktrees. Long-path-aware file calls.~~ [built] `os::DEV_NULL` for `core.hooksPath`; `os::canonicalize` drops `\\?\` (WIN6's find: roots were stored and shown so; stored ones are cleaned when loaded) and `os::path_starts_with` / `same_path` compare without case on Windows, for projects, worktrees and change sets. Long paths: the standard library's file calls add the long-path prefix themselves; git's `core.longpaths` is WIN8's.
  - Seen on Windows 11 with a release `ptyro.exe` and a native daemon: a shell running `ping` shows `ping` as its foreground program with its directory, a PowerShell listening on 48123 shows that port, and a project's root reads `C:\Users\…` (no `\\?\`). Natively, ptyro-core (147) and ptyro-store (23) pass; ptyro-pty's binary (28 tests, among them the foreground, session, port, Restart Manager and access-list ones) passed once and was refused by Smart App Control on a later build, so CI's `windows` job runs it.
  - **For WIN8:** npm's Claude Code runs as `node …\claude-code\cli.js`, so it is named `claude-code`, which no adapter knew. [done WIN8: it names Claude]
- [-] **WIN8 Agents and worktrees on Windows** (R-WIN-17, R-WIN-18) **M** **Closed 2026-12-18; dropped 2026-11-18 (owner: native Windows removed; WSL2 stays).** What was built of it went too, but for the prompt-delivery checks every platform uses (`ready_needs_screen`, `pending_input`).
  - ~~`locate.rs` finds `claude.exe` (native installer), npm's `.cmd` shims, `codex.exe`, `opencode`, `agy`.~~ [built] by `PATHEXT`, with `%USERPROFILE%` as the home, in npm's prefix and `%APPDATA%\npm`, `~\.local\bin`, WinGet's links, Scoop's shims, nvm-windows and npx's cache; an npm `.cmd` shim runs what it starts (`node` + script, or the package's `.exe`), so no `cmd.exe` stands in between (SPEC §22 "Finding agents"). WIN7's `claude-code` (npm's `cli.js`) names Claude, and Windows names match without case or `.exe` (§8.7).
  - ~~Hooks written into agent settings run under Git Bash and PowerShell alike: `ptyro.exe` by full path, quoted for spaces. Tested against Claude's `"shell"` field.~~ [built] by full path with forward slashes, unquoted, which Git Bash, PowerShell and cmd all run (each tried); a path needing quotes becomes its 8.3 short name, and failing that Claude's hooks name `"shell": "powershell"` with `& '…'` (SPEC §20.12). Claude's `shell` field is from its docs: no Claude on the Windows machine to try it against yet.
  - ~~`ptyro statusline` runs the user's own status line with `sh -c` (`relay.rs`): Claude Code runs one through bash on Windows too (Git Bash), so it needs Git Bash's `sh` found there (WIN4 left it).~~ [built] where Claude would: Git Bash (`CLAUDE_CODE_GIT_BASH_PATH`, else Git for Windows' own), else Windows PowerShell (SPEC §8.3).
  - ~~Profiles can set Claude's shell (`CLAUDE_CODE_GIT_BASH_PATH`)~~ [built: the daemon sets it to the Git Bash it finds unless the environment, the profile's `env` or the agent's `env` already does; a profile's `env` chooses another (owner, 2026-11-04: automatic, no new setting)] and ~~notice Codex's Windows sandbox mode~~ [built 2026-11-05] unset, Codex 0.166 runs each command as you ("Environment: local") and asks first, offering no setup; `doctor` (native daemon) says which sandbox each profile's Codex uses, else how to add one.
  - Each adapter's status, resume and injection checked on Windows. The fake agent builds and runs there.
    - **Checked 2026-11-04** (Windows 11 26200, release `ptyro.exe`, native daemon, Git Bash present): Claude Code 2.1.318 (native installer) and Codex 0.166.0 (npm, through its `.cmd` shim) found by `doctor`, both adapter self-tests pass; a prompt typed once ready, hooks delivered (Claude `SessionStart`, `UserPromptSubmit`, `Stop`; Codex `SessionStart`, `UserPromptSubmit`, `Stop`, `notify`), working → idle from hooks, replies captured; Claude's trust question seen as blocked and answered with `ptyro answer`; hibernate → resume kept Claude's conversation; ending sessions left no processes. Gemini, OpenCode and agy aren't checked (not installed: installing them from here was refused by the session's permission check, 2026-11-05; agy's Windows installer puts `agy.exe` in `%LOCALAPPDATA%\agy\bin`, read from its `install.ps1`).
    - **Fixed:** Codex 0.166 asks "Trust this folder?" (was "Do you trust …"): ptyro missed it and typed the prompt into the dialog, as its `› 1. Trust and continue` passed for the composer. Every platform.
    - ~~**Found, open:** (a) a prompt typed right after `resume` lost its Enter …; (b) Claude's Chrome extension dialog …; (c) Codex 0.166's late `SessionStart` …; (d) Codex 0.166's warning panel and a lone Esc …~~ **Fixed** (2026-11-05, `win8-findings`):
      - (a) Claude's `SessionStart` says idle while a resumed one still loads; the Enter typed then was encoded for keyboard modes it hadn't turned on. A hook's idle isn't enough for Claude now: its input box (the `❯` line under a rule, not a `❯` prompt of the conversation) must be on screen.
      - (b) "Claude in Chrome extension detected" is a question (`use your Chrome browser?`) with its own answer keys.
      - (c) A `SessionStart` while working no longer ends the turn (every agent); verified live on Codex 0.166.
      - (d) The panel took an Enter only because F2 had opened it. The real cause: Codex 0.166 says idle as it starts, then is busy for a moment, and the first prompt's Enter landed then and was dropped, every time. ptyro now presses Enter again while that very prompt still sits unsent in the input box (`pending_input`) and the agent waits for input; never while working or blocked. And a lone Esc from raw input (`send --raw '\e'`, an answer's "deny", a stop key) is the Escape key's record for a win32-input-mode program, which ConPTY otherwise held as the start of a sequence.
      - Also found and fixed: `ls`'s STATUS showed only the program's own OSC report (blank for a blocked Codex); Codex 0.166's "don't ask again" key is `p`, not `a`; Codex's trust question had no answer keys; an npm shim whose package is gone (a rolled-back install) counted as found.
      - The false "review its hooks?" (Codex, 2026-11-04) came after the prompt was typed into Codex's trust question; typing into it can quit Codex (seen). That can't happen now the question is recognised; the hooks-review screen itself hasn't been seen, so its loose match stays.
      - Not verified live: Smart App Control refused the release build with the last of these fixes (2026-11-05), so (a), (d)'s Enter, the Esc, `p` and the broken shim rest on their tests and CI's `windows` job until a build it runs (signing: WIN12).
    - **The fake agent on Windows:** it ran hooks, status lines and its Bash tool with `sh -c`, which a native daemon's Windows has no `sh` for, so `doctor`'s self-tests could never pass there (an earlier pass was the WSL daemon's: `ptyro.exe` talks to WSL's unless told `local`). It runs them as Claude does now (Git Bash, else PowerShell), and the self-tests pass against a native daemon (claude, codex, opencode).
  - ~~Worktrees: `core.longpaths=true` on repos ptyro creates worktrees for. A warning before a worktree path gets too deep. `doctor` suggests Dev Drive and a Defender exclusion for the worktree root, with the steps.~~ [built] `core.longpaths` set before a worktree is added unless the repo has a value; `doctor` (full, native daemon) warns when a tracked file reaches 230 characters with Windows' long paths off, and says whether the worktrees' drive is a Dev Drive (ReFS), else how to make one and a Defender exclusion's trade (SPEC §10.3).
- [x] **WIN9 Upgrade and survival** **M** (WIN0.5 d: live upgrade by handover, decided 2026-11-04) [built 2026-11-05; SPEC §4.5 "On Windows"] [removed 2026-11-18]
  - ~~Live upgrade: `daemon upgrade` on Windows renames the running exe aside and starts the new one, which inherits each session's pipe ends, its `HPCON`'s three handles, the child and its Job Object (`PROC_THREAD_ATTRIBUTE_HANDLE_LIST`), as `handoff.rs` does with fds on Unix. Every reader is cancelled (`CancelIoEx`) before the handover, and what it already read is passed on, so no output is lost (SPEC §20.13). Shells, agents and running commands carry on.~~ [built] The install renames the running exe aside (install.ps1 already did); the upgrade starts the new binary and copies each session's handles into it with `DuplicateHandle` (not inheritance: nothing inheritable can leak into another child meanwhile). Each pipe is read on a thread of its own so a pause can cancel its read (`CancelSynchronousIo`) and pass on what it read. Structured agents got plain pipes for the same reader. The pipe's name never goes away and the lock is taken once the old daemon has exited. Seen on Windows 11: two upgrades in ~0.55 s, programs keeping their pids, a ticker never stopping, typing and exit codes across them.
  - ~~Fallback when a handover fails validation: restart and resume (hibernate, resume conversations through M4, shells start fresh in their directory), with the upgrade dialog saying plainly what will restart.~~ [built] A failed handover leaves the old daemon serving every session (it never stopped holding them), said as a rollback; the finding offers `ptyro daemon restart --hibernate` first, saying what restarts, and the TUI and the web's Health page run it.
  - Holder processes (R-WIN-13) were not chosen; they would also survive a daemon crash, which a handover doesn't. SPEC §4.5 got its Windows part.
  - **Found while building it:** a daemon the CLI started inherited the CLI's stdout (std's `bInheritHandles`), so a script reading `ptyro`'s output waited for as long as the daemon ran; fixed for the CLI's own standard handles and seen live (PowerShell's `$out = & ptyro.exe new …` returns at once). **Open:** handles the CLI inherited from its own parent (a PowerShell started from WSL passes its interop pipes on) still reach the daemon; starting it with no inheritance at all (`CreateProcessW`, `bInheritHandles` off) is the whole fix (SPEC §20.12). And "daemon already running (pid )": Windows hides a locked file's contents from others, so the message no longer promises a pid it can't read.
  - **Not verified live:** the refused-image path (`PTYRO_TEST_REFUSE_HANDOFF`) is a debug-build knob, so it is CI's (`tests/win9.rs`); live, the same rollback was seen by upgrading to a pre-WIN9 ptyro. Structured agents' handover rests on the same mechanism and CI; no structured agent ran on the Windows machine.

- [x] **WIN10 Start at login and alerts** (R-WIN-14) **M** [built 2026-11-05; SPEC §12 `install-service`, §20.12] [removed 2026-11-18; WSL's toasts stay, without the click-to-open link]
  - ~~`ptyro service install|uninstall` on Windows registers a per-user logon Scheduled Task, not a Service (SPEC §20 says why).~~ [built] `ptyro daemon install-service` / `uninstall-service` (the TUI's `daemon.service`, the web's More → Daemon → Install the service): `\ptyro\daemon`, triggered at this user's logon, as them, with no more than their rights, no administrator needed. It runs the new `ptyrow.exe` (a windowless trampoline beside `ptyro.exe`, in the zips and install.ps1), so no console window stays open. `doctor` says whether it's there; `ptyro uninstall` removes it.
  - ~~Toasts with ptyro's AppUserModelID (a Start-menu shortcut made by the installer, or by `service install`). Clicking a toast opens the session (Windows Terminal tab, or the web).~~ [built] No shortcut: the AppUserModelID is registered in the user's registry (name and icon), with a `ptyro:` link handler, by `ptyro.exe` itself as it starts (nothing to remember). Toasts come from ptyro natively and from WSL once `ptyro.exe` has run; a click opens the session in a Windows Terminal tab (`ptyro://attach/<id>?remote=…`, checked strictly since a browser can hand one over), else a console window; Approve/Deny buttons when the answer links are on; a newer toast for a session replaces the older. Seen on Windows 11: the registration, a toast from PowerShell's script, and a WSL session opened in a tab from its link.
  - **Not verified live:** a toast under ptyro's own name from a native daemon (the native daemon's debug build was refused by Smart App Control here); CI's `windows` job runs `tests/win10.rs` (the task registered, read back from Task Scheduler and removed; refused links).
- [x] **WIN11 Remote and machines** (R-WIN-16) **M** [built 2026-11-05; SPEC §16.2, §20.12] [removed 2026-11-18]
  - ~~A Windows machine in MM1 links over `machine-bridge` (WebSocket, no remote shell).~~ [built] and over ssh; `tests/win11.rs` links two native daemons both ways.
  - ~~`--remote` to a Windows ssh host builds a command that pwsh and cmd both run (no `sh -c`, `remote.rs`).~~ [built] `ptyro proxy` as it is; the client finds a Windows host by asking it `%OS%` when the POSIX command fails, and remembers it. `ptyro proxy` on a Windows computer whose daemon is WSL's bridges into that distro.
  - ~~`ptyro serve` on Windows: TLS, pairing, Tailscale certificate (TS1).~~ [built] Keys written private (an access list, not a mode), the certificate names the computer, `tailscale.exe` found where its installer puts it, `pair --open` trusts the CA in Windows' store natively, and a server the daemon started leaves with it (`PTYRO_DAEMON_PID`).
  - **Not verified live:** Smart App Control refused the debug build that runs `tests/win11.rs` here (2026-11-05); CI's `windows` job runs it. No real Windows OpenSSH server or Tailscale was tried: the ssh path is tested with a stand-in that behaves as cmd.exe does (`tests/m9.rs`).
- [-] **WIN12 Packaging and release** (R-WIN-15) **M** **Closed 2026-12-18; dropped 2026-11-18 (owner: native Windows removed; WSL2 stays): no Windows zips, signing, `install.ps1`, winget or scoop.**
  - ~~`make release` builds~~ [built WIN3: the release workflow's Windows zips] and signs `x86_64`
    and `aarch64` Windows zips. Signing matters beyond trust: Smart App Control refuses some
    unsigned programs outright, with no per-file exception (SPEC §20.12). Options to weigh:
    Azure Trusted Signing, or an OV/EV certificate (owner's decision: an account and a cost).
  - ~~`install.ps1` (one line in the README)~~ [built WIN3], a winget manifest and a scoop bucket.
  - The zips carry the pinned packaged ConPTY (conpty.dll, OpenConsole.exe) for their architecture, its signature checked when the release is built (WIN0.5 g).
  - ~~`ptyro uninstall` removes the logon task, the shortcut and, after asking, the data.~~ [built WIN10] the logon task, ptyro's registration with Windows (there is no shortcut), `ptyrow.exe` and, after asking, the data.
- [x] **WIN13 Tests and CI** **L** [built 2026-11-06; SPEC §18.2, §20.12] [CI's `windows` job, `make check-windows` and the test shims removed 2026-11-18; the flake budget and the flakes fixed stay]
  - ~~A `windows-latest` job runs `make test` (`make` from MSYS2 or Chocolatey; the Makefile stays the only entry point).~~ [built] CI's `windows` job and the release check run `make test` (Git Bash, Chocolatey's `make`): every crate's tests natively, the packaged ConPTY beside the test binaries. `make check-windows` cross-checks every crate's tests from Linux.
  - ~~Every test that can't run on Windows is marked `cfg(unix)` with a reason. The rest pass, the m9 web tests included.~~ [built] Each with its reason on the line above it (a Unix mode or signal, job control, a symbolic link without Developer Mode, a newline in a file name, a session shell set by `$SHELL`, XDG layouts, the WSL-only tour). Stand-in programs (`gh`, `claude`, `ssh`, `tailscale`, an editor) work on Windows through `ptyro_testkit::program` (the debug `ptyro.exe` under the program's name, running its `.shim`).
  - ~~A flake budget like m9's.~~ [built] There was none to copy; the owner chose (2026-11-06): a failing test runs again once, alone; a pass then is a flake, named in the output, `target/flakes.txt` and the job summary; a test failing twice, or more than `FLAKE_BUDGET` (2) flakes, fails the run (`ptyro-flaky`, `make test` everywhere). Scripted TUI runs take `PTYRO_TEST_TIME_SCALE` (2 on Windows) times their times; a binary past 20 minutes is killed (`TEST_BINARY_TIMEOUT`).
  - **Found and fixed on Windows by running everything there** (SPEC §20.12): leases, guards, change-set fences and profiles' `match.paths` never matched a Windows path; `--project C:\…` was a name; Git Bash's folder (`/c/…`) wasn't the session's; chat folders were `\\?\` paths agents can't read; push and sinks failed after a good answer; a user's Codex notify run through ptyro got an empty argument when it was an MSYS program; `gh.exe` was never found; a change set's overlay didn't put `node_modules` back; uninstall failed on a file still in use; the daemon's health had no memory or handles; `ls` with `local` and no daemon was an error; a console's input looked ready on focus and window-size records (a read then blocked); the 5 s handshake was short for a loaded machine (15 s, 30 s through ssh or WSL).
  - **Open:** under ConPTY, Git's `sh -l` didn't run a line typed into it in `win1.rs`'s test (marked Unix-only, said so there). ~~And `send --wait` right after a turn ended once returned the new prompt's turn as `idle` on a loaded macOS runner …~~ **Fixed 2026-11-07** (the flakes task, below): not a late Stop hook. The observed flake was the fake: the fake Claude left a taken prompt in its input box, ptyro's WIN8 check saw it unsent while a slow hook left the status idle and pressed Enter again, and the permission dialog took that Enter as "no" (SPEC §18.2). The same could happen with a real Claude whose redraw lagged, where Enter on its dialog is "Yes", so the product changed too (review rounds 1 and 2): Enter is pressed again only for an agent known to drop one (`drops_enter`: Codex 0.166); for every other agent, Claude included, a prompt that stays in its box is reported (`prompt_unconfirmed` and attention), never pressed. For Codex a press still needs the box to show the prompt (or its start, wrapped), no report since the Enter, no recognised dialog, and two still looks, re-checked just before the key; what is left there is a frozen Codex showing a dialog it doesn't recognise (SPEC §8.2).
  - **Flakes fixed (2026-11-07, branch `boot-flakes`)**, each at its cause, with a test that fails without the fix (SPEC §8.2, §9.3b, §18.2, §24.6, the web server's "No orphans"):
    - `m5 json_shapes` on Windows (`detail.detail` a string): the first status event was the output heuristic's start-up guess (`detail: "output"`), which a slow hook lets in every time there. The snapshot now takes a hook's status event. Looping it found a second load-dependence: its 0.1 s turn passed `min_work` (1 s) only when the machine was slow, adding an inbox entry and attention to the shapes; its `min_work` is 0 s now, so they are always there.
    - `m7` on Windows ("the fake Codex never gets its prompt") and `m4 codex_gemini_…` on WSL ("working from Heuristic"): a product bug. A `SessionStart` idle that came while the heuristic guessed working was dropped as "a session starting can't end a turn", so the guess stood for 5 m and Codex (no input box ptyro reads) never got its prompt. Only a reliable working holds the idle off now; the m4 test also waits for the agent's first reliable word.
    - `m5 send_wait_read_and_events` on macOS: the second Enter above; the fake empties its box as Claude does, and draws its typed input itself (its terminal doesn't echo, as Claude's doesn't).
    - `m9 the_web_app_is_a_setting_the_daemon_keeps` on WSL ("address already in use"): a managed `ptyro serve` started as the daemon stopped outlived it. The server compares its parent with `PTYRO_DAEMON_PID`, and a stopping daemon starts no server.
    - `ptyro-tui the_setup_checklist_says_when_setup_runs_elsewhere` (local): it held the setup lock in the folder every TUI test (and every other test run on the computer) shares, and two probes of the lock at once took each other for a holder. It has its own folder now, and probes take the lock shared.
    - Leaks: `e2e cli_autospawns_…` stops the daemon it starts even when it fails; a full `make test` leaves no process behind (checked by process list before and after).
    - Review round 1: setup-lock probes open the file for reading too (NFS's emulated `flock` makes a shared lock a read lock); a `SessionStart` idle is also held off by a guessed working that began after a prompt was typed (the agent at work on it); a server isn't started during an upgrade's handover either; on Windows a managed server tells its daemon by id and start time; the new fake knobs (`PTYRO_FAKE_HOOK_DELAY_MS`, `PTYRO_FAKE_LAGGY_BOX`) are test knobs. Review round 2: the second Enter only for Codex (above); a prompt that wraps in the box is matched by its start, so it is retried (Codex) or reported (the others); every exit that presses nothing reports; the slow-start test holds the first hook back with `PTYRO_FAKE_START_GATE` instead of timing it.
    - **Open:** `boot2 the_checklist_comes_back_…` (macOS, once: `C-q U` sent on `▾ main` opened no checklist, no screen evidence of why), and `shells long_commands_and_watches_say_so` (WSL, once) were not reproduced in loops here.
- [-] **WIN14 Documentation** **S** **Closed 2026-12-18; dropped 2026-11-18 (owner: native Windows removed; WSL2 stays): README's Windows section says to install inside WSL2.**
  - README: requirements (Windows 11, WSL2 or native), install, a Windows section, PowerShell.
  - SPEC: §3.4 (the tiers decided in WIN0.5), §4.5 (upgrade on Windows), §8.7 (shells), §14 (paths), §20 (a Windows section with WIN0's facts).
  - `docs/parity.md` rows for anything new.

**Done when (milestone):** ~~on a clean Windows 11 machine~~ [dropped 2026-11-18 with the native build]:
1. One line of PowerShell installs ptyro, and `ptyro` in Windows Terminal starts with no further setup.
2. A repo on NTFS (Dev Drive suggested) gets a worktree. Claude Code and Codex run in it and show working, blocked and done in the TUI and the web.
3. A permission is answered from the phone through `ptyro serve`.
4. Windows Terminal is closed and reopened, and each session reattaches with its exact screen.
5. `ptyro daemon upgrade` keeps or resumes every session, as decided in WIN0.5.
6. A pwsh shell session has prompt marks, status and its directory.

Tracks A and B have their own *Done when* above and count on their own.

## SH — Shells (2026-11-04; built, SH.0's real-terminal matrix open)

The owner misses tmux's freedom: terminals that belong to no repository, made with one key and
reached with one key and a number (RESEARCH R-UX-40…42; design in SPEC §23). The owner decided
(2026-11-04): **per workspace**; a new shell starts in **the pane's directory**; **any command** can
be in SHELLS (still called SHELLS); **UX3.4 is amended** so `!` with no worktree starts one; the
**quick terminal is untouched**, and this is a separate feature. CLI, TUI and web, with the
parity rows, in each task.

- [~] **SH.0 (spike) Can the keys get through?** — S. Before SH.2 fixes the defaults, settle:
  - Which terminals deliver `Alt-1…9` to the TUI out of the box: Terminal.app, iTerm2 (with and
    without the kitty protocol), Ghostty, kitty, WezTerm, Alacritty, VS Code, Windows Terminal,
    and inside tmux.
  - How the TUI can tell, so its hints fall back to `C-q e N`.
  - Which browser chord, if any, reaches the web page through a focused terminal canvas.
  - `e` or `W` for the shells menu.

  Write the results into SPEC §20 and §23.16. `make verify-shells` records what each terminal sent.
  *[~] 2026-11-04:*
  - Done: crossterm hands `ESC 1` and kitty's `CSI 49;3u` over as Alt+`1`, and that reaches
    `shells.go 1` (a `keys.rs` test). `¡` (Option-1 without Meta) reaches nothing.
  - Done: the TUI's hints fall back to `C-q e 1…9` on Terminal.app and iTerm2 without the kitty
    protocol. `make verify-shells` asks for Alt-1 and says what arrived and what to change.
  - Done: the web binds no chord through a focused terminal; digits work on the list and on a
    shell's page. The menu key is `e`.
  - **Left:** a person runs `make verify-shells` in each terminal (and inside tmux and Windows
    Terminal) and records the matrix in SPEC §20.
- [x] **SH.1 Loose sessions and slots (daemon, protocol, store)** — M. *R-UX-40.*
  - `SessionInfo`/`SpawnSpec` gain `loose`, `slot` and `scratch`; protocol 1.28 adds
    `ShellMove`, `ShellPlace` and `ShellWatch`; `Resolve` learns `%N`, `ws%N` and
    `machine:ws%N` (SPEC §23.12).
  - Slots: lowest free, never renumbered, swap on move, one per number (a unique index in the
    `ptyro.db` migration, §23.13).
  - A loose spawn inside a worktree isn't placed. Auto-registration never moves a loose session.
    Removal safety counts a loose session whose live directory is inside the worktree.
  - Sessions that lose their place (a released project, `ws remove`, started outside every
    project) join SHELLS with a note, which replaces `other sessions`. A removed workspace's
    shells go to `main`.
  - The handoff image carries the new fields.
  - *Done when:* `ptyro shells new` three times gives 1, 2, 3; removing 2 and making another gives
    2; `ptyro send %3 'echo hi'` and `ptyro read %3` work; a loose shell that `cd`s into a new
    repository stays in SHELLS while the repository is registered.
  *Done (2026-11-04):* `crates/ptyro-daemon/src/shells.rs`; protocol **1.29** (WIN6 took 1.28).
  There's no migration: the restart list is a `kv` snapshot, and numbers are kept unique by a
  reservation rather than an index (SPEC §23 "As built"). Tested in `crates/ptyro/tests/shells.rs`
  (eight tests against a real daemon).
- [x] **SH.2 The TUI: the section, the keys, the strip** — M. *R-UX-40, amends UX3.4.*
  - The SHELLS section under each workspace (before CHATS): rows by number, the empty
    `＋ new shell` row, folding, the filter, and the sidebar's own numbers skipping it.
  - `Alt-1…9`/`Alt-0` (`shells.go N`, global; an empty number makes one), `C-q C-c` / sidebar
    `c` (`shells.new`), `C-q e` (the shells menu), and `!` with no worktree.
  - The header strip on a loose pane, clickable.
  - The fallback hints and the health badge's fix where `Alt` can't be sent.
  - The Keys section's "Alt-digits jump to shells" switch.
  - *Done when:* in a fresh workspace, `C-q C-c` twice and `Alt-1`/`Alt-2` flip between the two
    shells full sized; `Alt-5` makes shell 5; `!` in an empty pane makes a SHELLS shell, not a
    project picker; `C-q e 2` works in Terminal.app with Option not set as Meta.
  *Done (2026-11-04):* `crates/ptyro-tui/src/shells.rs`, `tree.rs` (`Row::Shells`, `Row::ShellNew`,
  `shells_key`), keymap actions `shells.*`. The menu also takes `!` for a command. The Alt switch is
  the `[shell] alt_digits` setting. The strip isn't clickable in the TUI yet. Tested in `app.rs`
  (four tests), `tree.rs`, `keys.rs`.
- [x] **SH.3 The CLI** — S. `ptyro shells [ls]|new|go|move|loose|adopt|watch` with `--json` and
  `--workspace` (§23.7), and `ptyro shell --help` pointing at `shells`. A `docs/parity.md` row for
  each, `docs/commands.md`, and README's daily-use section.
  *Done (2026-11-04):* `crates/ptyro/src/shells.rs`; `ls` text and `--json`. `go` restarts a lost
  shell. Smoke-tested against a sandbox daemon.
- [x] **SH.4 The web** — M. The SHELLS group in the session list (numbered cards, `＋` with new,
  scratch and a command), the strip on a shell's page (tap, and swipe on a phone), the ⋯ actions
  (rename, move to number, watch, adopt, stop), digit keys on the list, and `ACTIONS` entries
  (§23.14). Checked in Chrome against a sandbox. *Done when:* on a phone, ＋ makes shell 1, the
  strip switches between 1 and 2, and `make parity` shows no web gap.
  *Done (2026-11-04):* `web/src/shells.ts`, `web/dist/style.css`; `make parity` and `make web-check`
  pass. Checked in Chrome against a sandbox (2026-11-04): the group, the strip switching shells, `3` on an empty number starting shell 3 there, the ＋ menu. That check caught the strip passing a used-up iterator, now fixed.
- [x] **SH.5 Long commands and watches** — M. *R-UX-41.* `[shell] notify_after` (default `30s`):
  a long command in a loose shell that ends while it isn't shown raises `done ✓` / `error ✗N` with
  its duration, through the notifier. Watches `done` / `output` / `silence DUR` / `match RE` per
  shell (`w` in the shells menu, the row menu, `shells watch`, the web's ⋯), shown `◎` (§23.9).
  *Done when:* `sleep 40; false` in shell 2 while shell 1 is shown puts `✗1 sleep 40 (40s)` in
  the inbox and on the row; `watch --match listening` on a dev server fires once.
  *Done (2026-11-04):* the tick in `shells.rs`; `long_commands_and_watches_say_so`.
- [x] **SH.6 Restarts** — S. `[shell] restore = offer|start|forget` (default `offer`): after a
  daemon restart each loose session comes back as a lost row in its number, with its last
  directory, command and the recorder's last screen; `⏎`/`Alt-N` starts it again there. `start`
  restarts shells, never commands (§23.10). A live upgrade already keeps them (SH.1).
  *Done (2026-11-04):* `restore_shells`; tests `a_restart_offers_shells_back_in_their_numbers` and
  `restore_forget_brings_nothing_back`.
- [x] **SH.7 Set loose, adopt, scratch** — S. *R-UX-03 (scratch sessions).*
  - Move a worktree's session to SHELLS, and adopt a loose one into a worktree (refused across
    profiles, which offers a new shell there instead).
  - Scratch shells in `<data>/scratch/<id>/` that go when they're removed, asking first when
    files remain; `ptyro gc` lists the ones left behind.
  - In the TUI, the CLI and the web (§23.8).
  *Done (2026-11-04):* a scratch directory with files stays (logged) instead of asking; `gc`
  lists the ones left behind (SH.10).
- [x] **SH.8 Settings and docs** — S. Schema entries for `shell.section`, `shell.notify_after`
  and `shell.restore` in the Shells section (help, default, kind), shown in the TUI's and the web's
  panel. `docs/keys.md` (the keys, and the Option-as-Meta note extended to `Alt`-digits), README
  (Daily use: shells), the tour's one new stop, and SPEC §23 changed from proposed to built.
  *Done (2026-11-04):* `shell.section`, `shell.notify_after`, `shell.alt_digits` and
  `shell.restore` are in Configuration → Shells (TUI and web, one schema). The tour's stop is
  SH.12.
- [x] **SH.9 Clicks on the TUI's strip** — S. A number on a shell's pane header shows that shell;
  `＋` starts one there. *Done (2026-11-04):* `App.strip_hits`, filled as the header is drawn and
  clipped to what shows; `a_click_on_the_strip_shows_that_shell_and_plus_starts_one`.
- [x] **SH.10 Scratch leftovers in `gc`** — S. Scratch directories no shell uses are listed by
  `ptyro gc` (`d` deletes after the worktrees), the TUI's `G` list (⏎ deletes, asked), the web's
  Clean up page (Delete, asked), and noted by `ptyro doctor`. *Done (2026-11-04):*
  `Reply::Gc.scratch`, `ShellScratchRemove` (only directly in `scratch/`, never one in use);
  `gc_lists_a_scratch_directory_left_behind_and_deletes_it_when_asked`.
- [x] **SH.11 Option-as-Meta, said where it matters** — S.
  - The health badge finds Alt-digits typed as characters (Terminal.app, iTerm2), says where
    the terminal's setting is, and ⏎ opens `shell.alt_digits`.
  - `ptyro doctor` says the same from a shell.
  - Alt with a digit clears it (any other Alt key proves nothing). Option-digit typing `¡` says
    so once.

  *Done (2026-11-04):* `learn_alt`, `ALT_FINDING`;
  `a_key_with_alt_proves_alt_reaches_and_the_finding_goes`.
- [x] **SH.12 The tour's stop** — S. A sixth stop, "keep a shell of your own" (TUI and web): Alt-1
  (else `C-q e 1`) makes shell 1, and the tour moves on. *Done (2026-11-04):* `Step::Shells`; the
  headless tour test presses Alt-1 there.
- [x] **SH.13 Windows: a number's panes** — M. (R-UX-43) A split of a SHELLS shell is a copy of
  it (a shell in its live directory, same workspace and profile), never a session placed in the
  worktree it stands in (the bug that started this). It becomes a pane of the same number, `%3.2`.
  The daemon keeps the window's layout, so showing any pane shows the whole window in the TUI.
  Break a pane out, or join a shell into a window. CLI `shells split|break|join`, the TUI's `v`/`s`
  plus `shells.break`/`shells.join`, and the web's pane strip and ⋯ items (SPEC §23.17).
  *Done (2026-11-06):* `ptyro_core::window`, `Daemon::relayout`, protocol **1.30**,
  `crates/ptyro-tui/src/windows.rs`; tested by `a_split_is_a_copy_in_the_same_window` and
  `a_window_comes_back_whole_after_a_restart` (daemon), and the TUI's
  `showing_a_window_shows_its_whole_layout_and_keeps_the_screen_it_replaces` and
  `a_window_s_arrangement_goes_to_the_daemon_and_comes_back_from_it`.
- [x] **SH.14 The load average** — S. (R-UX-44) Like a tmux status line: the load of the computer
  the daemon runs on (`0.52 0.48 0.40`), on the right of the TUI's status bar (the first thing to
  go when the bar is short), beside the machine's name in the web's header, on its Daemon page,
  and in `ptyro daemon status`. Amber once the 1-minute load reaches the number of CPUs, red at
  twice that. `[ui] load` (on by default) turns it off everywhere: the daemon stops sampling.
  *Done (2026-11-06):* `ptyro_pty::load_average`, `crates/ptyro-daemon/src/load.rs`, protocol
  **1.37** (`HostLoad`, `DaemonStatus.load`); tested by
  `the_load_average_is_on_the_status_bar_while_the_daemon_sends_it`.

**Done when:** in one workspace, with no project open: `C-q C-c` makes shell 1 in `~`, `Alt-2`
makes shell 2 running `htop`, `Alt-1` and `` C-q ` `` flip between them; `make test` started in
shell 1 while shell 2 is shown says when it ends; `ptyro send %1 ls` from another terminal types into
it; the phone's strip shows 1 and 2; after `ptyro daemon restart` both come back as rows that ⏎
starts again in their directories. Then `C-t` in a worktree still opens that worktree's quick
terminal, untouched.

## BOOT — Bootstrap: agents, tools and updates (proposed 2026-11-06; built 2026-11-07, the owner's hand checks open)

The owner's goal: "just install ptyro from binary, then bootstrap everything else on a new
machine". The design is `docs/superpowers/specs/2026-11-06-bootstrap-agents-design.md`
(decisions, anti-goals, the builder's open choices); RESEARCH R-BOOT-01, R-BOOT-02.

- [x] **BOOT0 The version table** **S**. One verified row per agent and tool, and per platform:
  - the recommended install method and its command, and how to update;
  - how to read the installed version, and where the newest version comes from;
  - prerequisites (Node.js and its minimum version) and the login command.
  Claude Code, Codex, Antigravity, OpenCode and Gemini CLI, plus git, the GitHub CLI and
  Node.js. Each row is dated and checked against the vendor's documentation (RESEARCH
  segment G), and tested without the network (recorded fixtures).

  *Done (2026-11-06):* `crates/ptyro-agents/src/catalog.toml` read by `ptyro_agents::catalog`
  (SPEC §24.1, facts §20.15); `locate::install_hint` reads it; fixtures in
  `crates/ptyro-agents/tests/fixtures/catalog/`, recorded by `make catalog-fixtures`. Found when checking: Codex now
  installs with its own standalone installer (no Node.js), and OpenCode 2 changed the server API
  ptyro speaks, so the table installs OpenCode 1. (R-BOOT-01, R-BOOT-03)
- [x] **BOOT1 The plan engine and `ptyro setup` / `ptyro install <name>…`** **M**:
  - the checklist's states (missing, installed, outdated, installed another way);
  - prerequisites ticked for what needs them, and admin steps asked for once;
  - live output, and a fix offered per failure;
  - `--yes --agents … --tools … --where …` for unattended machines.
  It works before any daemon exists (a fresh Windows machine).

  *Done (2026-11-06):* `ptyro_agents::setup` (survey, plan, run; SPEC §24.2) with states missing,
  installed, outdated, other and too old; required prerequisites ticked and ordered first; admin
  steps asked once (sudo in the terminal; `--yes` reports them with their command; the daemon
  never runs them). Node.js by the design's rule: apt's or dnf's only when its candidate is new
  enough, else nodejs.org's checked build in `ptyro-tools`, on `PATH` through `ptyro shell-init`
  and the daemon's environment. `ptyro setup [--yes --agents --tools] [--dry-run] [--json]`,
  `ptyro install NAME…`; protocol 1.31 `SetupPlan`/`SetupRun`/`SetupProgress`; the TUI's
  `app.setup`/`app.install` (a split) and the web's More → Set up ptyro, so parity holds now
  (BOOT2 and BOOT3 give them their full places). Tested end to end through a fake machine
  (`PTYRO_TEST_SETUP`, `ptyro fake-installer`). `--where` was BOOT8's (built 2026-11-07, removed 2026-11-18).
- [x] **BOOT2 The TUI checklist** **M**, as the first part of the onboarding screen (UX1.19,
  `onboard.rs`; the owner chose one checklist screen). Reopened from `ptyro init`, the palette's
  `first.run`, and the health badge.

  *Done (2026-11-07):* the first run opens with Agents, Tools and Already here, a line per item
  (the catalog's new `about`, the method, admin, "needs Node.js", "ticked because …", "then log
  in"), a column per side on Windows with WSL; `Space` ticks, `⏎` installs in a split running
  `ptyro install … --confirmed` (live output, sudo once, the logins, the profiles line), `s` not
  now. Alone on `U` / `app.setup`; the health badge's fixes open it for a missing agent or git;
  `ptyro init` offers the CLI's checklist. The ticking rules moved to
  `ptyro_agents::setup::checklist`, shared with `ptyro setup` (SPEC §24.5). Tested headless
  (`tests/boot2.rs`) on the fake machine.
- [x] **BOOT3 The web checklist** **M**, under Settings and as a first-run banner when no agent
  is installed. Installs that need admin rights are the TUI's and the CLI's only: the owner's
  parity exception, recorded in `docs/parity.md` with its reason. The web shows the command to
  run on the machine instead.

  *Done (2026-11-07):* BOOT1's More → Set up ptyro became the checklist page, also under
  Settings → Agents and tools, and a banner on the Sessions tab while no agent is installed
  ("Not now" per device). Agents, Tools and Already here with the TUI's own line per item: the
  daemon sends the words with the plan (protocol 1.34 `lines`; `about`/`why` moved into
  `ptyro_agents::setup::checklist`, shared with the TUI). Install N runs what needs no admin;
  admin steps show `ptyro install …` (Copy) and the TUI's `C-q U` / `ptyro setup`, the waiver in
  `docs/parity.md`. One run at a time on the web too: `SetupPlan.running` carries the run going
  with its numbered events (`SetupProgress.seq`), and a page that didn't start it follows it
  instead of offering a second, and catches up after a reconnect. A machine-wide lock
  (`<state>/setup.lock`, `setup::lock`) taken by `ptyro install`/`setup` and the daemon's run
  makes it one install at a time from any client (SPEC §24.6). Tested by `web/test/setup.mjs`, `boot1.rs` (the
  fake machine's new `wait` outcome) and three browser scenarios in `make web-e2e`.
- [x] **BOOT4 Logins** **M**: one account per agent and `gh`, through each tool's own flow in a
  session, confirmed by its status command; ptyro never sees a credential. Setup ends by showing
  how to add accounts as profiles (`ptyro profile login`).

  *Done (2026-11-07):* `ptyro_agents::setup::login` (status by the `check` command's exit code
  alone, output unread; `log_in` runs the tool's own `start` in the person's terminal and asks
  again; SPEC §24.4). `ptyro login [NAME…] [--check] [--json] [--where]`; `ptyro setup` and
  `ptyro install` walk through the logins of what they installed (WSL's in WSL, through
  `wsl.exe`), then name `ptyro profile new` / `ptyro profile login` for more accounts. TUI
  `app.login` (a split); web More → Set up ptyro → Log in (`login.list`, and `login.start`
  running `ptyro login <name>` in a daemon session that shows the link and code). OpenCode's
  `auth list` was dropped as a `check` (it can't be shown to fail when logged out), so OpenCode,
  Antigravity and Gemini CLI sign in when they start. Tested through the fake machine (`ptyro
  fake-installer login`, `tests/boot4.rs`). Login sessions are never recorded (protocol 1.33,
  `SpawnSpec.unrecorded`).
- [x] **BOOT5 Out of date, offered** **M**:
  - agents and ptyro, checked at most once a day (remembered in `<state>/versions.json`), and
    afresh by `doctor`;
  - the finding, with its one-step update and the command, at start-up (once per new
    version), in the health badge, the web's Health page and `doctor`;
  - `updates.check` and `updates.ignore` in the settings schema and both settings screens;
  - offline is quiet.

  *Done (2026-11-07):* `ptyro_agents::updates` (the agents' newest versions through the table's
  sources, remembered in `<state>/versions.json` under its own lock; a refresh without the
  network between looks and after every install). The daemon looks once a day in the background;
  `ptyro doctor` and `ptyro update` look afresh; start-up never touches the network (the daemon answers from what it remembered). The finding
  ("Codex 0.170.0 is out (you have 0.162.1): `ptyro update codex` updates it (it runs …)") in
  the TUI's start-up note (once per new version, `C-q u`), the health badge (⏎: `ptyro update` in
  a split), the web's Health page (Update, Look for newer versions now) and `doctor`. `ptyro
  update [NAME…] [--check]`: under the machine's setup lock, after a yes, each agent the way it
  was installed (npm's own for an npm install), naming the sessions that keep the old version;
  Windows' refusal to replace a running program offered a retry. Settings → Updates:
  `updates.check` (`daily`/`off`), `updates.ignore` (`codex`, `codex@0.170.0`). ptyro itself is
  BOOT6's row. Protocol 1.35 (SPEC §24.7). Tested with a fixture registry (`PTYRO_TEST_LATEST`)
  and a clock knob (`PTYRO_TEST_NOW`): `tests/boot5.rs`, `setup/tests.rs`, the TUI's, `web/test/setup.mjs`
  and a browser scenario in `make web-e2e`.
- [x] **BOOT6 ptyro updates itself** **M**: the newer release downloaded and verified
  (`SHA256SUMS`, signed provenance), then offered: install, and `daemon upgrade` live. A
  package-managed ptyro (Homebrew) is updated through that manager. On Windows with WSL's
  daemon, both halves are updated.

  *Done (2026-11-07):* ptyro is one more row of BOOT5's machinery (`ptyro_agents::own`, id
  `ptyro`; RESEARCH R-SEC-04): its newest release looked up with the agents (GitHub's latest
  release, metadata only), offered in the same four places, and `ptyro update ptyro` (or `ptyro
  update`) after a yes, under the setup lock: the release for this machine downloaded, checked
  against `SHA256SUMS` and, with `gh`, its provenance (a tampered one refused, nothing replaced),
  swapped in atomically (Windows: renamed aside, swept on a later start), the old kept until the
  new one answers `--version` (else put back), then `daemon upgrade` live. Homebrew's through
  `brew upgrade ptyro`; cargo's or a system package's said, never replaced; a build never offered;
  an administrator's folder with sudo at a terminal, the command shown on the web. On Windows with
  WSL, each half updates itself and asks the other to match. Web: Health → Update ptyro
  (`updates.self`, a session the page opens). Tested end to end against a fake release server on
  127.0.0.1 (`PTYRO_TEST_RELEASE_URL`), with a tampered download, a rollback, the daemon's live
  upgrade, both halves through `ptyro fake-wsl` and Homebrew's (`tests/boot6.rs`; SPEC §24.8).
- [x] **BOOT10 Updating everywhere at once** (owner, 2026-11-11) **M**: open TUIs restart in place
  onto the new binary with their view kept; a desktop notification once per release
  (`updates.notify`); `C-q ^`; the machines linked here offered in the same update, each updating
  itself (`SelfUpdate`, `MachineUpdate`, protocol 1.40; `ptyro machine update`, the TUI's
  `machine.update`, the web's "Update its ptyro"). Still asks first. *Done (2026-11-11):* SPEC
  §24.8a. *Not done:* a real TUI re-exec in a terminal isn't run by a test.
- [x] **BOOT7 Moves to the recommended installer** **S**, for an agent installed another way
  (Claude Code through npm or Homebrew, for example). The offer can be dismissed. **[built
  2026-11-07]** (R-BOOT-01) An agent installed another way is a checklist row offering the move
  (CLI, TUI, web); ticking it (`ptyro install codex`) installs the recommended way, checks the new
  copy answers `--version`, then removes the old with its installer's `uninstall` (now in the
  table); settings and logins stay (`keeps`). A failed install leaves the old; a failed removal
  says the command that finishes it; an old copy still first on `PATH` is said with its fix.
  Dismissed per agent with `updates.keep_installer` (`k` at the CLI's question, `K` in the TUI,
  Keep on the web), after which it updates its own way. Offered in `doctor`, the badge, the note
  and the web's Health page; an administrator's move is TUI and CLI only. Protocol 1.36; tested on
  the fake machine (SPEC §24.9).
- [x] **BOOT8 Windows: WSL, Windows, or both** **S** [removed 2026-11-18 with the native Windows build; inside WSL, setup sets up the distro like any Linux]. Per agent; WSL is the user's to bring. On a
  machine without a usable WSL, only the Windows side is offered, and the WSL side can be added
  later from the same checklist. **[built 2026-11-07]** `--where wsl|windows|both` on `setup` and
  `install` (default: the daemon's side), a column per side in the checklist (`3:both`), WSL's
  half done by the distro's own ptyro through `wsl.exe` (`ptyro_client::wsl_setup`), the TUI's
  `{where}` picker, the web's per-side boxes on a Windows daemon, protocol 1.32; tested through
  `ptyro fake-wsl` on every platform (SPEC §24.3).
- [x] **BOOT9 The stale suggestions** **S**: the "no agent found" messages (`doctor.rs`,
  `chats.rs`) put Gemini CLI first; they become "open setup", naming Antigravity for Google.
  **[built 2026-11-07]** (R-BOOT-02) One set of words in `ptyro_agents::locate` (`no_agent`,
  `no_chat_agent`, `install_fix`, `not_installed`, read back by `setup_offer`): "No coding agent
  is installed: `ptyro setup` installs one (Claude Code, Codex, or Antigravity for a Google
  account; Gemini CLI is for Gemini API keys and enterprise accounts)", "codex isn't installed …:
  `ptyro install codex` installs it", in `doctor` (agents, git, gh, Gemini CLI's Google note), the
  daemon's chat, session, `gh` and git refusals (a session of a missing agent no longer says "No
  such file or directory"), `ptyro update` and `ptyro init` (which now notices no agent). The TUI
  offers each on `toast.act` ("C-q u set it up (the checklist)", that one ticked) and its chat
  picker's missing agent sets itself up on ⏎; the web opens a sheet with Set up (`setup.offer`) for a refused request,
  offers it from Health's findings, and links setup from the new-task sheet and the chat's agent
  picker. No protocol change. SPEC §24.10; tested in `locate.rs`, the TUI's
  `a_missing_agent_offers_the_setup_checklist`, `chat_compare.rs`'s
  `a_missing_agent_offers_setup_not_the_os_error` and `web/test/setup.mjs`.
  **[final fix wave 2026-11-07]** The whole-feature review's fixes (SPEC §24.11): a running
  daemon finds what setup just installed on Windows (it merges the registry's `Path`, `boot1`'s
  `an_agent_setup_installed_starts_without_a_daemon_restart`), `locate` searches the version
  table's vendor folders (`bin`, so OpenCode's `~/.opencode/bin` and Codex's Windows folder are
  found and BOOT7's OpenCode move can finish), the web logs WSL's side in too, a Nix-store ptyro
  is Nix's to update, background `wsl.exe` runs have no window, and the setup lock, the TUI's
  setup guard, the prompt watch and a shell watch's order are tightened.

**Done when:** the design's five checks pass on fresh Windows 11, Ubuntu and macOS machines.
What CI checks (on the fake machine, `PTYRO_TEST_SETUP`, with no network and no real installer;
`make test`, `make web-test`, `make web-e2e`, on Linux and Windows) is ticked, with its tests;
the rest is the owner's, by hand, below.

| # | The check | CI | Tests |
|---|---|---|---|
| 1a | The first `ptyro` shows the checklist; ticking and ⏎ installs, admin asked once, then the logins | [x] | `boot2.rs` `the_first_run_installs_the_ticked_in_a_split_then_walks_the_logins`; `boot1.rs` `admin_steps_ask_once_in_a_terminal_and_never_with_yes`, `unattended_setup_installs_the_defaults_in_order`; `boot4.rs` `setup_walks_through_the_logins_of_what_it_installed_then_names_profiles` |
| 1b | Node.js comes with what needs it | [x] | `boot1.rs` `node_from_nodejs_org_when_apts_is_too_old_and_its_folder_goes_on_path`, `a_folder_an_installer_stored_is_on_path_for_the_next_step`; `setup/tests.rs` |
| 1c | Windows without WSL offers the Windows side only; WSL's added later | [x] | `boot8.rs` `without_a_usable_wsl_only_windows_is_offered_and_the_plan_says_why`, `both_sides_are_one_plan_and_the_default_is_where_the_daemon_runs` |
| 1d | A Claude and a Codex session start and work afterwards | [ ] | hand check H1 (the fake machine installs nothing real) |
| 2 | `ptyro install agy`, the TUI's checklist or palette, or the web's Settings adds Antigravity | [x] | `boot2.rs` `the_checklist_comes_back_on_its_key_and_installs_what_is_ticked` (Antigravity alone, then its sign-in); `boot1.rs` `the_daemon_plans_and_installs_without_admin`; `make web-e2e` (Settings → Agents and tools, Install 2) |
| 3a | An older agent: start-up and `doctor` say a newer one is out; the fix updates it | [x] | `boot5.rs` `doctor_looks_afresh_and_the_quick_one_reads_whats_remembered`, `update_shows_the_command_asks_and_updates_then_nothing_is_offered`, `the_daemon_looks_once_a_day_and_the_webs_update_runs_through_it`; the TUI's note and badge (`app.rs`); `make web-e2e` (Health → Update) |
| 3b | An older ptyro: downloaded, verified, installed, the daemon upgraded live, sessions intact | [x] | `boot6.rs` `a_yes_installs_it_and_the_daemon_upgrades_live_with_every_session`, `a_tampered_download_is_refused_and_nothing_is_replaced`, `a_new_ptyro_that_doesnt_run_is_rolled_back`, `on_windows_wsls_half_is_brought_along` |
| 4 | Offline nothing blocks or errors loudly; `updates.check = "off"` fetches nothing | [x] | `boot5.rs` `offline_is_quiet_and_off_fetches_nothing`; the testkit's empty `PTYRO_TEST_LATEST` for every test daemon |
| 5 | `make parity` passes; the new options are in both settings screens | [x] | `make parity` (in `make test`); `settings/tests.rs` `every_field_of_the_config_has_a_setting_and_every_setting_a_field`; the TUI's `every_setting_is_in_the_palette_and_opens_the_panel_on_it`; the web's panel is built from the same schema |
| — | Missing agents offer setup, naming Antigravity for Google (BOOT9) | [x] | see BOOT9 above |

**Hand checks (the owner's)**, each on a fresh machine (a new VM or user account) with only
ptyro installed from its release (`install.sh`), signed in to real accounts:
- **H1, Ubuntu 24.04** (fresh, with sudo): run `ptyro`. The checklist opens with Claude Code,
  Codex, git and GitHub CLI ticked. Press ⏎: sudo asks once (apt's git and gh), each installs with
  live output, then Claude Code's, Codex's and gh's sign-ins run one after another (finish each in
  the browser). The last line names `ptyro profile login`. Then `ptyro new -a claude` and `ptyro
  new -a codex` each start, answer a prompt, and show working/idle in the sidebar.
- **H2, Ubuntu, Gemini CLI** [moot: Gemini CLI is no longer built in, 2026-11-17]**:** `C-q U`, tick Gemini CLI: Node.js ticks itself ("ticked because
  Gemini CLI needs it"); ⏎ installs nodejs.org's build into `~/.local/share/ptyro-tools` (24.04's
  apt Node.js is too old), offers the rc line, and a new terminal finds `gemini`.
- ~~**H3, Windows 11 without WSL**~~ [dropped 2026-11-18: native Windows removed; WSL2 stays]: run `ptyro.exe`. The checklist
  offers the Windows side only and says how to add WSL. ⏎ installs through WinGet with one UAC
  prompt per installer that needs it, no console window flashing; the logins run; a Claude and a
  Codex session work in Windows Terminal.
- ~~**H4, Windows 11 with WSL**~~ [dropped 2026-11-18: one side now; inside WSL it is H1] (Ubuntu, ptyro installed in it): the checklist has a column per
  side; tick Codex on both; ⏎ installs WSL's half in WSL (sudo asked in that terminal) and
  Windows'; `ptyro login --where both` logs both in.
- **H5, macOS** (fresh, no Homebrew): run `ptyro`; git comes from Xcode's Command Line Tools
  (its own dialog), gh and Node.js where the table says; Claude and Codex sessions work.
- **H6, add an agent later** (any of them): `ptyro install agy` installs Antigravity and starts
  its sign-in; on another, the web's Settings → Agents and tools → tick Antigravity → Install 1.
- **H7, an older agent** (the design's "With an older Claude Code"): install an older Claude Code
  (`npm i -g @anthropic-ai/claude-code@<an older version>`), then `ptyro doctor`: "Claude Code …
  is out (you have …)", and the move to the vendor's installer offered; start `ptyro`: the note
  says it once (`C-q u` updates it); `ptyro update claude` updates it. Start again: no note.
- **H8, an older ptyro:** install the previous release (`PTYRO_VERSION=<previous> install.sh`),
  start a session, run `ptyro update ptyro`: it downloads, checks SHA256SUMS (and, with gh, the
  provenance), replaces the binary and upgrades the daemon live; the session is still there.
- **H9, offline:** with the network off, `ptyro` starts at once, `ptyro doctor` says it couldn't
  look for newer versions (a note, not an error); with `updates.check = "off"` (Settings →
  Updates), nothing is fetched (watch with `tcpdump` or the firewall log).
- **H10, no agent:** on a machine with no agent, `ptyro new -a codex` and the
  web's new task each say what is missing and offer setup (the TUI's `C-q u`, the web's Set up
  button), naming Antigravity for a Google account.

**Removed (2026-11-17): agents and setup, pare-down batch 8.** Deep, not wide
(`docs/review-2026-11/pare-down.md`): the kept agents are Claude Code, Codex, OpenCode and your own.
Gone from every surface (CLI, TUI, web): **Gemini CLI and Antigravity** as built-in agents (M4.21,
R-AGT-01; their adapters, catalog rows, install, login, update, doctor notes, the fake agent's
modes, ptyro-drive's Gemini ACP flags, a chat's Gemini policy; `[profiles.X] gemini` is a retired
key). An `[agents.gemini]` with its own `command` runs as an agent of yours (`protocol = "acp"` for
chats); a default agent, `chat.agent` or `adapter` that names a removed one still loads, says why
it can't start, and `ptyro doctor` gives the change that fixes it (the TUI's Health runs it, the
web's applies it); a session of one still lists, and resuming it says why it can't. **`ptyro
integrations`** (and the TUI's `integrations*`, the web's Integrations page); the doctor's
self-test section is `hooks` now. **The tour** (UX1.22, R-UX-26: `ptyro tour`, `help.tour`, the
coaches, the web's `#/tour`). **`ptyro backup`** and `uninstall --backup` (H2.3; `app.backup`, the
web's Back up button). **`ptyro init` merged into `ptyro setup`** (M5.5): at a terminal, setup
goes on from its checklist and logins to your accounts, preferences and repositories;
`ptyro init`, `tour`, `backup` and `integrations` say they were removed and what to use.
`ptyro doctor` also finds `[keys]` lines bound to actions the TUI no longer has (any earlier
batch's), with `ptyro config unset keys.…` (several in one change). Protocol 1.48 (no wire change;
the web's host ops for the removed pages answer that they were removed). The boot2 flake (its
config written after the daemon started, whose reload raced the TUI's first keys) is fixed in the
test.

## CF — Creating shows every option (decided 2026-11-09 by the owner; built 2026-11-09)

The owner: "whenever anything in the TUI is created, it should make all of the options as
obvious and selectable as possible." The rule is in AGENTS.md and SPEC §1.3; the TUI's
creation form is SPEC §11.5a.

- [x] **CF1 The creation form, and every creating flow on it** **L**. Workspace (profile, with
  `+ new profile…`), profile (every `profile new` option, then a login), session and worktree
  (the task box's `C-o`, `N`), project add and a project's workspaces, SHELLS, change sets,
  `set.add`, recipes, lead, fan-out, PR, pair, machine add and pair, chat import. The web's
  forms gained the same options (a folded "More options" keeps them quick). `ws new` without
  `--profile` takes the profile named like the workspace. A project in several workspaces
  shows under each in the sidebar.
- [ ] **CF2 Agent arguments for a new worktree's agent** **S**. `ptyro new --new-wt -a claude
  -- <args>` has no counterpart in `WorktreeSpec`, so neither the TUI nor the web can offer
  extra agent arguments for a new worktree (the web offers them for an existing one). Add
  `argv` to `WorktreeSpec`, then the field to both forms.

## HOME — Home: everything, ranked (decided 2026-11-23 by the owner; built 2026-11-23)

**Goal:** one look that answers three questions: what are we working on, what needs attention,
and what did we forget. SPEC §26. RESEARCH R-UX-47, R-UX-48, R-USE-01 (the strip).

**Decided by the owner (2026-11-20 to 2026-11-23):** rows are projects ranked by the next thing
there; the knowledge base stands behind it (where each project was left off, what was left
hanging); "left hanging" is its own section; a note tagged `next` is a project's next; a bare
`ptyro` and the web app open on it; every workspace and linked machine at once; the usage
strip is small and complete. No model writes any of it.

- [x] **HOME.1 The rule** — M. `ptyro_core::home`: sections, the ladder of what is next, the
  question a reply ends with, the usage meters with pace and age, the week's marks, the text.
  *Done (2026-11-23):* 18 unit tests on the ranking, the meters and the text (SPEC §26.2,
  §26.3, §26.8).
- [x] **HOME.2 Memory** — M. `KbDb::home_tails` and `home_trail`: how each project's newest
  session ended, its week of prompts, its note tagged `next`; a project's trail. *Done
  (2026-11-23):* store tests (SPEC §26.4, §26.5).
- [x] **HOME.3 The daemon and protocol 1.64** — M. `Request::Home`: the view from everything
  the daemon knows, its mirrors included; put away and bring back (`kv`); the last sign of
  you and "while you were away"; an agent's session gets live state only. *Done
  (2026-11-23):* `crates/ptyro-daemon/src/home.rs` with its tests; the scope table (SPEC
  §26.6, §26.7).
- [x] **HOME.4 `ptyro home`** — S. `[PROJECT] [--json] [--put-away] [--restore]`. *Done
  (2026-11-23):* `tests/home.rs` against a real daemon and fake agents.
- [x] **HOME.5 The TUI's home** — M. A panel over the panes on `H`; a bare `ptyro` opens on
  it (`[ui] home_at_start`); rows unfold into trails; the selection follows its line; the
  usage strip; `home.add` keeps the old list of places to start. *Done (2026-11-23):*
  `crates/ptyro-tui/src/home.rs` with its tests (SPEC §26.9).
- [x] **HOME.6 The web's Home tab** — M. The same view as cards; a page with no address opens
  on it. *Done (2026-11-23):* `web/src/home.ts`; the `home` scenario of `make web-e2e`
  (ranked under Needs you, unfolds, fits a phone, leaves by itself once answered, the bare
  address lands on it).
- [x] **HOME.7 By hand** — S. The owner's own look, on real agents: the question heuristic
  (§26.3) over a week of real replies, the thresholds (10 minutes, 2 hours, 30 days), and the
  strip with several profiles. Not run here: every test uses the fake agent.
  **Closed 2026-12-18 (owner):** tested in everyday use, no separate hand check.

**Later (SPEC §26.10):** tokens a project; an end-of-day sweep and ranking by risk of loss
(R-UX-49); linked machines' trails; chats on home; Allow and Deny on the web's rows (now promoted to HOME2).

---

## HOME2 — Home Mission Control: context switching, live briefs & fleet overwatch (decided 2026-12-10 by the owner; built 2026-12-10)

**Goal:** eliminate multi-agent context-switching pain ("resumption lag") by turning Home into a true central **Mission Control** showing each active agent's real current goal, steps, next steps, running subagents, tool activity, and cross-agent status—in full CLI, TUI, and Web parity. SPEC §26.11–§26.17. Plan: `docs/superpowers/plans/2026-12-10-home2-mission-control-plan.md`. RESEARCH R-UX-50, R-UX-51, R-UX-52, R-UX-53.

**Decided by the owner (2026-12-10, `AGY_BRAINSTORM.md`):**
- Hybrid Home: every active/blocked/reviewing/hanging agent gets its own top-level Mission Card clearly showing **project, workspace, worktree/branch, agent/model, context %, diffstat, and summary** at a glance; Quiet projects stay 1 compact row each below; 1-key toggle to group by project.
- Deterministic X-Ray + Clean-Room Living Summarizer (strictly per-profile, no-tools fast model, never `private` sessions; Smart Automatic triggers + quota guard + Settings controls).
- Adaptive Master-Detail **Mission Dossier** (wide TUI & desktop Web split; narrow TUI & phone Web single-column) with honest Activity X-Ray (`All / Commands / Files / Attention`) and inline triage (approve/deny + quick-steer reply without leaving Home).
- Read-only Fleet Chief-of-Staff (Overwatch): Return-from-Away Executive Standup, interactive "Ask Your Fleet" bar, and 1-key Cross-Vendor Second Opinion.
- Shipped in **2 Waves**: Wave 1 (Mission Control UI + X-Ray + Clean-Room Living Briefs) and Wave 2 (Read-Only Fleet Chief-of-Staff).

### Wave 1 — Mission Control, Zero-Token X-Ray & Clean-Room Living Briefs

- [x] **HOME2.1 Zero-token X-Ray (adapters, transcripts, daemon)** (R-UX-51; built 2026-12-10) — L.
  Extract unified native checklists (`TodoWrite`/`TaskCreate`/`TaskUpdate` in Claude, `update_plan` in Codex, `update_steps` in Antigravity); enrich `Child` / `SessionInfo.children` with role, prompt summary, live `current_activity`, started/ended timestamps across Claude/Codex/Agy; build on-demand `ActivityXRay` reader pairing `tool_use` + `tool_result` (including merged sibling subagent transcripts tagged `[sub:...]`, commands, reads, edits, failures, risky command chips, `All / Commands / Files / Attention`); add sibling-worktree file-collision radar, spin/loop warnings, per-session `context_percent`, and `last_human_seen_ms` deltas.
- [x] **HOME2.2 Clean-Room Living Mission Briefs** (R-UX-52; built 2026-12-10) — M.
  Profile-isolated headless fast-model runner (`claude -p --safe-mode --no-session-persistence --tools ""`, plus `codex exec` and `agy -p --disable-slash-commands --output-format json --json-schema` fast equivalents, testable via `PTYRO_TEST_BRIEF_CMD`) in a fresh empty temp dir; head 8 KiB + tail 48 KiB + git diffstat + native checklist → structured `MissionBrief` (`goal`, `summary`, `steps`, `next_steps`, `needs_from_you`, `flags`). Smart Automatic scheduler (substantive turn end, on block, on return from away, manual refresh), 5h quota throttle, strict profile wall, skip `private` sessions, redacted persistence via KB's single ingest path.
- [x] **HOME2.3 Settings (`[home]`), Hybrid `HomeView` & Protocol 1.66** (R-UX-50; built 2026-12-10) — M.
  Add `[home]` config struct & schema entries in `crates/ptyro-core/src/settings.rs` (`home.layout`, `home.briefs`, `home.brief_quota_limit`, `home.brief_model.*`, `home.standup`, `home.second_opinion_agent`); extend `ptyro_core::home` with `MissionCard`, `SessionStep`, `Child`, `MissionFlag`, `SinceSeen`, `ActivityXRay`, `MissionBrief`; bump protocol to **1.66** (`HomeView.missions`, `Request::HomeActivity`, `Request::HomeRefreshBrief`) with full backward compatibility.
- [x] **HOME2.4 CLI `ptyro home` Mission Control** (R-UX-50, R-UX-51, R-UX-52; built 2026-12-10) — S.
  Update `ptyro home` to render Active Missions (with project, workspace, branch, agent/model, goal, progress, subagents) + Quiet Projects; `ptyro home <session|project>` prints full Mission Dossier (including Activity X-Ray with `--xray`); add `--projects`, `--missions`, `--refresh`, and complete `--json` output; end-to-end tests in `crates/ptyro/tests/home.rs`.
- [x] **HOME2.5 TUI Adaptive Master-Detail Mission Control** (R-UX-50, R-UX-51; built 2026-12-10) — L.
  Upgrade `crates/ptyro-tui/src/home.rs` to Hybrid Mission Cards + Adaptive Master-Detail split (left ranked missions & quiet projects, right live Mission Dossier on wide terminals; clean stacked view on narrow terminals), Activity X-Ray filter tabs (`[`/`]`), inline approve/deny (`y`/`Y`/`d`), quick-steer reply (`i`) without leaving Home, refresh brief (`S`), project-group toggle (`V`), Dossier scroll (`J`/`K`), and keyboard-first TUI tests.
- [x] **HOME2.6 Web PWA Adaptive Master-Detail Mission Control** (R-UX-50, R-UX-51; built 2026-12-10) — L.
  Upgrade `web/src/home.ts` & `web/src/homekit.ts` to responsive Master-Detail Mission Control (desktop split, phone single-column → Dossier sheet/view), project/workspace/branch/model badges, progress bars, subagent pills, Activity X-Ray filter tabs, inline Allow/Always/Deny and quick-steer reply, refresh brief, layout toggle, `ACTIONS` registration, unit tests (`web/test/home.mjs`), and `make web-check`.

### Wave 2 — Read-Only Fleet Chief-of-Staff (Overwatch)

- [x] **HOME2.7 Overwatch Backend & Protocol 1.67** (R-UX-53; built 2026-12-10) — M.
  Strictly read-only, per-profile fleet synthesizer (`crates/ptyro-daemon/src/overwatch.rs`): (1) Return-from-Away Executive Standup (`StandupBrief` attached to `HomeView` when returning after >20m away or on demand via `Request::HomeStandup`); (2) `Request::FleetAsk { profile, question }` answering cross-session questions over live `MissionCard`s and `kb.db`; (3) `Request::SecondOpinion { session, agent? }` dispatching a cross-vendor read-only reviewer with a per-run 128-bit hex nonce (`PTYRO-OPINION-BEGIN <nonce>`) over a bounded 64 KiB redacted diff → `SecondOpinion { verdict, reviewer_agent, reviewer_model, bullets, head_sha }`.
- [x] **HOME2.8 Overwatch Surfaces (CLI, TUI, Web), Docs & Release** (R-UX-53; built 2026-12-10) — M.
  CLI: `ptyro ask "<question>" [--profile P] [--json]`, `ptyro home --standup`, `ptyro home <session> --second-opinion [--agent A]`; TUI: Standup banner on Home (`W`), `f` "Ask Your Fleet" prompt bar + answer panel, `v` Second Opinion on cards/dossier; Web: Standup card (`home.standup`), "Ask Your Fleet" bar (`home.ask`, dictation-friendly), Second Opinion button (`home.opinion`); updated `docs/parity.md`, `docs/commands.md`, `README.md`, `SPEC.md` (`[built]`), ran full verification suite, and `make bump`.

**Done when (milestone):** with 3+ active agents running across multiple projects/workspaces/worktrees (Claude, Codex, Antigravity), opening Home (CLI, TUI, and Web desktop + phone) immediately shows every active agent's project, workspace, branch, agent/model, real living Goal, live step checklist, running subagents, collision/spin warnings, and live Master-Detail Mission Dossier with honest Activity X-Ray; you can approve permissions, send quick steering replies, refresh briefs, view a Return-from-Away Executive Standup, ask your fleet a cross-agent question, and run a 1-key cross-vendor Second Opinion—all without losing profile isolation, touching `private` sessions, or breaking `make check` / `make parity` / `make web-check`.

---

## TABS — Machine and profile tabs (decided 2026-11-25 by the owner; built 2026-11-25)

**Goal:** the sidebar gets too long with several machines and profiles. A strip of tabs over it
picks one machine and profile; the workspaces stay in the tree on the left, now only the tab's.

**Decided by the owner (2026-11-25):**
- A tab is a **machine + profile in use** there: `laptop1 [me]`, `laptop1 [work]`, `laptop2`. The
  machine's name is on every tab while there is more than one machine; the profile only while
  that machine has more than one tab. A profile is in use on a machine when one of its
  workspaces has it or one of its sessions runs as it. A defined profile with neither has no tab.
- **`all`** comes first and is today's sidebar. With one tab besides it (one machine, one
  profile) the strip is not drawn and nothing changes.
- **What a tab lists is the sessions that run as its profile** (the session's own profile, which a
  worktree or a project's pin can make differ from its workspace's, SPEC §10.10). A workspace
  shows under tab X when its own profile is X or something under it runs as X; under it, only
  the X sessions. So a workspace can show under two tabs, and nothing of another profile ever
  shows in a profile's tab: a quick terminal goes with its worktree, never makes a tab and never
  moves you to one. Chats aren't sessions, so they stay with their workspace (amended
  2026-11-25 after review).
- **Every tab carries what needs you**: blocked `⚠N`, working `●N`; an offline machine says so.
  This machine's profiles show their usage there too (moved from the sidebar's title).
- **The tab is where new things go**: a new workspace defaults to the tab's machine and profile.
  The wizard keeps its own profile rule; its context is the selected row, which is in the tab.
- **Going to something outside the tab** (`w`, a notification, the attention jump, peek's ⏎,
  opening a session by name) switches to a tab that has it, else to `all`. Answering in peek
  (`y`/`a`/`n`) takes you nowhere, so it doesn't switch (amended 2026-11-25 after review).
- It works with the filter chips (`all / running / active`); both are saved with the view. A saved
  tab that isn't there now (a linked machine not yet reconnected) shows as `all` and is kept: it
  comes back when the tab does.
- Home is not scoped: it stays everything.

- [x] **TABS.1 The rule, and `ptyro ls`** — S. `ptyro_core::scope`: `Scope` (machine, profile),
  the tabs in use with their labels and counts, what a tab keeps (a session, a workspace), as
  one definition for the TUI, the CLI and the web (like `Show`). `ptyro ls --machine M
  --profile P` (and `--json`). SPEC §11.2k. *Done (2026-11-25):* `crates/ptyro-core/src/scope.rs` (unit tests), `ls` in
  `crates/ptyro/src/cli.rs`, `tests/m3.rs` `ls_by_profile_and_machine`, `tests/mm1.rs`.
- [x] **TABS.2 The TUI's strip** — M. The strip over the sidebar (only with two tabs or more), a
  click picks a tab, keys and palette actions cycle and pick them, the tree follows the tab
  (folds, numbering, `j`/`k`), the tab is saved with the view, going to something outside it
  switches tab, a new workspace defaults to it, the usage moves onto the tabs. *Done (2026-11-25):* `ui.rs` `tab_strip`, `tree.rs`
  `Inputs.scope`, `follow_tab` in `app.rs`; `}` / `{`, `sidebar.tab_all`, `tab NAME`; tests in
  `tree.rs` and `app.rs`.
- [x] **TABS.3 The web's strip** — M. The same strip over the session list (kept in the browser
  like the chips), the same rule, going to a session outside it switches tab, a new workspace
  defaults to it; a `make web-e2e` scenario. *Done (2026-11-25):* `sidebar.tab`; the rule in
  `web/src/machine.ts`, `web/test/scope.mjs`; the `tabs` scenario of `make web-e2e`.

**Done when:** with two profiles on this machine and a linked machine, the strip shows `all`,
`laptop1 [me]`, `laptop1 [work]` and `laptop2`, each with its counts; picking `[me]` lists only
the sessions running as `me` (a `me` session in a `work` workspace shows under its workspace
there, and not in `[work]`); the same in the web and with `ptyro ls --profile me`; with one
machine and one profile no strip is drawn.

---

## ASB — An agent's scrollback (decided 2026-12-11 by the owner; built 2026-12-11)

**Goal:** copy mode on a full-screen agent finds only the screen already shown: the alternate
screen keeps no history. Show the conversation instead (RESEARCH R-UX-54; SPEC §5.4a).

**Decided by the owner (2026-12-11):** read the agent's transcript (not a tape of the screen, not
scrolling the agent); only the scrollback changes, never the live screen; tool output is shown
(folded to 150 + 50 lines, a file read as its line count, an edit as a diff); private sessions are
shown (showing stores nothing); paired devices get it redacted; a gone file falls back to
`kb.db`; the mouse wheel stays the agent's.

- [x] **ASB.1 The conversation as scrollback** — M. `ptyro_core::conversation`; the incremental
  readers `ptyro_agents::history` (claude, codex, agy, tool results paired with their calls);
  the renderer `ptyro_term::conversation`; the daemon's `ReadScrollback{view}` with a reader cached
  per session, the `kb.db` fallback and redaction for devices (protocol 1.68); `[ui]
  agent_scrollback`; copy mode's `Tab` and its badge in the TUI; the same switch on the web's two
  scrollbacks; `ptyro read --scrollback --source`. *Done (2026-12-11).*

**Done when:** in a Claude session on its full-screen renderer, `C-q [` shows the earlier turns
with their tool output, `]` / `[` jump between your prompts, `/` finds a word from a tool's output,
`y` copies it, `Tab` shows the terminal's lines; the web's scrollback and `ptyro read
--scrollback` show the same.

---

## Backlog (unscheduled; ideas welcome)

Back-burnered by the owner:

- **Built-in editor** — a minimal modal editor pane for quick edits (or tight `nvim --embed`
  integration instead of writing an editor).
- **Tasks** — local task list per project; import from GitHub/Linear/Jira issues; "start task" =
  new worktree + agent + prompt from the issue.

Other ideas:

- **Pre-trusted Claude worktrees** (M11.0): every new worktree shows Claude's folder-trust dialog
  (ptyro can answer it now). Codex worktrees inherit their project's trust (§20.2); Claude has no
  flag, so this would mean writing `hasTrustDialogAccepted` into the profile's `.claude.json`,
  only for projects the user trusted already.
- **Editor integrations**: VS Code/Cursor/Zed "open in", plus a VS Code extension that
  shows ptyro sessions for the current folder.
- **Jujutsu (jj) workspaces** via a pluggable VCS backend (Claude's `WorktreeCreate` hook pattern).
- **libghostty-vt emulator backend** (§5.2) for grapheme/image fidelity once its API is stable.
- **Kitty graphics / sixel** passthrough for single-client sessions.
- **E2E relay** (§16.5) with self-hostable server.
- **Droid** (Claude-compatible hooks), **Copilot CLI** (`COPILOT_HOME` hooks), **Cursor CLI**,
  **Goose** adapters, in that order (R-AGT-01). Antigravity was promoted to M4.21. **Aider** stays on the generic
  adapter (maintenance mode). The generic adapter covers all of these meanwhile.
- **Usage & budget meters** (meters promoted to M4.17; budgets remain here): per-session tokens/cost where agents expose it (Claude `result`
  `total_cost_usd`, Codex usage), daily totals, rate-limit countdowns.
- **Per-profile usage meters**: usage and limits per account (builds on the usage meters above).
- **Sandbox per profile**: separate OS user or container per profile for real isolation (§10.10).
- **Container/sandbox sessions** (Docker/Podman) per worktree for untrusted repos.
- **Cloud/SSH hosts as worktree targets**: run agents on a remote box, UI local (overlaps M9.1).
- **Session templates**: "Claude + shell + dev server" trio spawned together per worktree.
- **Timeline scrubber**: replay a session's recording synced with its status events and git commits.
- **Prompt library** with per-project snippets and variables (seeded by `[prompts]`).
- **`ptyro status-line`** output for tmux/starship/zellij bars, and oh-my-posh segments for pwsh prompts (R-WIN-20).
- **Plugin system** (WASM) for custom panes/adapters — only if real demand appears.
- ~~**Windows (ConPTY)** support.~~ Now milestone **WIN** (2026-10-31; RESEARCH DD3, R-WIN-01…20).

---

## KB — Knowledge base (decided 2026-11-19; open: KB0, KB1 and KB2 are built: the spikes, the store, the way in, redaction, agent sessions, search, the commands, the agents' tools, private sessions, the Library in the TUI and on the web, linked machines, and notes with `remember`; and KB3 is: roots, `ptyro ingest`, the tiers, commits, projects by themselves, staying current, the history's backfill, and the Sources tab and the ingest form in the TUI and on the web; and KB4 is: a shell's commands, and what they print only where asked for; and KB5 is: pointers offered at a prompt, off unless switched on. The code of every task is built; three things were not run, and the box of KB1 stays unticked for them: a real agent inside the TUI (step 1 of the "Done when" with the real Claude and Codex; KB0.3's flags in an interactive Claude session were run 2026-12-18), the golden set with the real embedding model (KB1.6's `make kb-eval-real`: the model was not on the machine), and anything on Linux by hand (CI runs the tests there). The milestone stays open until they are: see the note under its "Done when")

*Why:* the owner has long wanted one knowledge base around all of the work done with agents and
the state of the projects: tracking, history, memory and ingest. Everything that happens in
ptyro (agent sessions and shells) and anything it is pointed at (`ptyro ingest folder/`)
becomes searchable in one place, by the owner and by the agents. The design is SPEC §25; what
other products do, and the project the owner pointed at (`willesq/orchestrator`, read from its
code), are RESEARCH section I and R-KB-01…13. Builds on CHAT (removed 2026-12-08; its search stack stayed: FTS5, the
model2vec vectors, rank fusion, `ptyro mcp`, the profile wall, the fan-out to machines), M4 (the
hook relay, which already carries `transcript_path`), SH and WIN1 (shells' command marks), CFG1
(the settings schema) and MM1 (machines).

Owner decisions (2026-11-19): a second contents database, `kb.db` (the metadata-only rule gets
this second exception, in `AGENTS.md` and SPEC §14.2); no model call at ingest for now, allowed
later; features the pare-down removed may come back where this needs them (reading the agents'
transcripts, `ptyro mcp` in terminal sessions, notes); both consumers are first class, the owner
searching and the agents recalling; shell output capture is optional and off by default; code in
three tiers (paths and comments by default, full code on request and by words only); words and
meaning search together, in SQLite.

Settled the same day (SPEC §25.1): on by default, projects ingested by themselves, shell
commands recorded (their output not); **a per-session private switch, in KB1**, shown where a
session is created in all three clients (§25.7a); the names `recall`, `ingest`, `kb` and
"Library"; notes in ptyro's data folder only, not in the repository.

Every task below is done only when it works in the CLI, the TUI and the web, has its
`docs/parity.md` rows, its `[kb]` settings schema entries, its `make` targets (named in README's
Development section), its README and `docs/` text, and the milestone's version bump
(`make bump`). Each stage is useful without the next.

- [x] **KB0 Spikes** — results into SPEC §20 and §25 before KB1 starts. **M**
      *(All four done; KB0.3's last piece, Claude's flags in an interactive session, ran 2026-12-18.)*
  - [x] **KB0.1 Search at size** (`make spike-kb`, `crates/ptyro-store/examples/kb_spike.rs`):
        500k and 1M synthetic chunks in the §25.4 schema; the cost of a search by words, by
        meaning (unfiltered, then filtered by profile, project, kind and time from `chunk_vec`'s
        own columns), and merged with `chat.db`'s lists; the file's size; an ingest's writer
        time. If meaning misses 150 ms at 500k, measure §25.8's fallbacks in order (newest
        first with an early stop, a one-bit sketch then rescoring) and write the chosen one into
        §25.8. **S**
        *(Built 2026-11-19: `crates/ptyro-store/examples/kb_spike.rs`, run by `make spike-kb`
        (`CHUNKS=1000000` for the larger run; about 2 and 4 minutes on an M4 Pro), fills a
        throwaway file in §25.4's schema with a mix of kinds over three profiles, twelve
        projects and two years, and a second file standing in for `chat.db`. **The budget is
        met at 500k with no fallback** (merged search 86 ms, 90 at the 95th percentile, as
        chat does each part; 156 and 165 at 1M, a miss). Two changes that were not on the
        list make both sizes pass (41 and 71 ms) and go to KB1.5: the words query in two
        steps, and a cosine with eight running sums. The column filters save little (the scan
        is mostly SQLite walking rows), newest-first is rejected (slower, and it loses the
        best hits), the one-bit sketch works (13 ms, full recall on the synthetic model) and
        waits. One query misses: a single very common word (108 ms by words at the 95th
        percentile). Also found: forgetting leaves the words in FTS5's index unless its own
        `secure-delete` is on (1.7 ms a deleted chunk), for KB1.1; and `kb.db` is 516 MB at
        500k, half the estimate. SPEC §25.4, §25.8's table, §25.12, §25.16, and §25's "As
        built".)*
  - [x] **KB0.2 Transcripts, live** (`make verify-kb`, part 1): against the pinned Claude and
        Codex, that `Stop` carries `transcript_path`, that the file has the turn when the hook
        fires (or how long after), that a resumed conversation keeps its id and its file, and
        what a compaction and a rewind leave in the file. Save real transcripts as fixtures. **S**
        *(Built 2026-11-19: `scripts/verify-kb.py`, run by `make verify-kb` against Claude Code
        2.1.328 and 2.1.329 and Codex 0.167.1 with tiny real turns, everything given by flags;
        it says PASS, FAIL or NOT RUN a claim, 46 passed and 3 not run. Found: `Stop` names the
        transcript in both; **Claude's file gets the turn's last line about 15 ms after `Stop`
        fires** (Codex's has it), so §25.6.1's reader checks for the reply and comes back; a
        resume keeps the id and appends to the same file in both; Claude's `/compact` appends a
        `compact_boundary` line and the `isCompactSummary` line and fires no `Stop`; Claude's
        other lines hold the account's email and repeat the prompt; **Codex now makes every tool
        call through one `exec` call of JavaScript, so its tool titles come from the rollout's
        `item_completed` events**. Facts in SPEC §20.1, §20.2, §20.8; the design changed in
        §25.6.1 and §25's "As built". Fixtures, sanitized, with a README each:
        `crates/ptyro-agents/tests/fixtures/claude-2.1.329/` and `codex-0.167.1/`
        (`transcripts/`: plain, tools, resumed, compacted or mcp; `hooks/`). **Not run:** a
        rewind in Claude and a compaction in Codex, which need the agents' TUIs; no
        multi-turn-in-one-process transcript, the resumed one stands in.)*
  - [x] **KB0.3 Tools in a terminal session** (`make verify-kb`, part 2): Claude with
        `--mcp-config` beside the user's own servers, re-passed on resume, and `--allowedTools`
        for three tools *adding* to the user's rules; Codex with `-c mcp_servers.ptyro.…`; the
        tokens the three tools' descriptions and the server's `instructions` cost in each. Read
        OpenCode's MCP configuration and session API from its docs (not a gate). **S**
        *(Built 2026-11-19: the second half of `scripts/verify-kb.py`, with a stand-in stdio MCP
        server inside the script (three tools named and described as §25.9's). Claude:
        `--mcp-config` adds the server beside those configured, `--allowedTools
        mcp__ptyro__recall …` adds to the allow rules and leaves the permission mode, and
        neither is restored by `--resume`. Codex: the three `-c mcp_servers.ptyro.…` keys start
        it on `exec` (and on a terminal launch, seen once by hand), and **a fourth,
        `default_tools_approval_mode="approve"`, is needed** or every call asks. **Both agents
        defer MCP tools**, so the cost is 228 tokens a session in Claude and about 66 in Codex,
        inside the 400 budget; with Claude's `alwaysLoad` it would be 1,074, so the tools stay
        deferred. Both show the server's `instructions`, Codex only their first 247 characters.
        The spike also found that `codex exec -s workspace-write` writes a project's trust into
        the user's `config.toml` unless `-c projects={…}` is given, and the script now checks
        the file is untouched. OpenCode from its docs only (§20.4): MCP by config file, no
        per-launch way, and an API that no longer matches §8.6. SPEC §20.1, §20.2, §20.4, §25.9,
        §25.18. **Run 2026-12-18 (2.1.352):** Claude's flags in the interactive TUI, driven through
        a pty (`spike_claude_tui`): the tools list, `recall` runs with no prompt under
        `--allowedTools`, the user's `.mcp.json` server and `Bash(cat:*)` rule still hold, and a
        control without `--allowedTools` does prompt. Not covered: a ptyro-hosted session
        (the same flags, through `make verify-kb ARGS=--built`).)*
  - [x] **KB0.4 The comment table**: the extension → comment-marks table of §25.6.3 run over
        this repository and three others of other languages; count what whole-line-only keeps
        and drops, and what the code-switched-off and licence rules catch. **S**
        *(Built 2026-11-19, as the product's code: `ptyro_core::kb::comments`
        (`crates/ptyro-core/src/kb/comments.rs`: `marks`, the table; `judge`, every block with
        its verdict; `extract`, the kept ones, each with its lines, its text and the line of
        code it is about). 15 tests in `comments/tests.rs`: each language family, each trap,
        and 10 MB of each shape that could go quadratic. `make spike-kb-comments
        ARGS="<folder>…"` (`crates/ptyro-core/examples/kb_comments.rs`) counts and samples; run
        over this repository, AzerothCore (C++, SQL), `golang.org/x/tools`, Python's standard
        library, and three smaller ones in JavaScript, TypeScript and shell: 65% to 97% of the
        blocks are kept, trailing comments (never read) are 1% to 19% of comment lines. The
        rules changed: the code rule as designed dropped prose and was rewritten, "licence"
        alone is no licence header, the prose floor is three words and 12 letters, and tools'
        directives are a fourth rule. SPEC §25.6.3.)*
- [ ] **KB1 A memory that fills itself** (R-KB-01, 02, 03, 05, 09, 10, 11) — the core: agent
      sessions are ingested as they happen, and found by you and by your agents. **L**
      *(Every task KB1.1 to KB1.14 below is built and ticked. This box is open for two
      runs nobody made: step 1 of the milestone's "Done when" with the real Claude and
      Codex inside the TUI (the tests do it with fake agents; the real ones were run in
      `-p` and `exec` mode only), and KB1.6's golden set with the real embedding model.)*
  - [x] **KB1.1** `kb.db`: the schema of §25.4, `KbDb` and its writer thread, migrations and the
        copy aside, `secure_delete` **and FTS5's own `secure-delete` option** (KB0.1: without
        it a forgotten word stays in the index, §25.12), "can't open" handling with the fix (as
        `chat.db`'s), `doctor`'s line, `about`'s path, the uninstall plan. **M**
        *(Built 2026-11-19: `crates/ptyro-store/src/kb.rs`: migration 1 is §25.4's schema as
        the spike proved it, with the update trigger, the rank and FTS5's `secure-delete`;
        `KbDb` on its own writer thread, 0600, WAL, `secure_delete`, the copy aside and the
        refusal of a newer schema through the store's `prepare`. Its API: `write` (a `Plan`),
        `item`, `item_by_uri`, `ids`, `chunks`, `list`, `cursors`, `set_cursor`, `tombstoned`,
        the roots' rows, `forget`, `delete_item`, `remove_root`, `expire`, `expire_chunks`
        (every delete 200 chunks a writer job), `checkpoint`, `status`, `doctor`, `flush`.
        The types are `ptyro_core::kb::{KbItem, KbChunk, KbRoot, …}`. The daemon opens it at
        start when `[kb] enabled` (`kb.enabled`, in a new Knowledge section of the settings),
        runs without it and says why with the fix (`Daemon::kb_db`), and waits for its writer
        before a live upgrade's exec. `ptyro doctor`'s line (`DaemonDoctor.kb`), `ptyro
        about`'s `knowledge` place, the uninstall plan's `knowledge` line, `docs/uninstall.md`,
        `docs/config.md`. Tests: 11 in `kb/tests.rs` (open, a newer schema untouched, write and
        rewrite, a transcript in pieces, the history's filters, **forgetting: no byte of the
        text in any file**, a replaced chunk the same, roots, retention, two property tests),
        `crates/ptyro/tests/kb1.rs` (the daemon's file, doctor, about, uninstall, a live
        upgrade, off, a file that is no database). Not built: the search SQL (KB1.5), the
        notes folder in `about` and uninstall (KB2), a tombstone for a URI with no item
        (KB1.14). SPEC §25.4, §25.12, §14.1.)*
  - [x] **KB1.2** The way in (§25.5): gate, read from a cursor, redact, chunk, stamp, write; one
        transaction an item; unchanged chunks keep their rows; the ingest actor and its queue,
        low priority, rebuilt from the cursors after a restart and a live upgrade. **M**
        *(Built 2026-11-19: `ptyro_core::kb::ingest`: `gate` (on, the agent, the project, an
        unrecorded or private session, a tombstone, the never list, too big) gives a `Passed`,
        and `plan(passed, source, stamp, redactor)` is the only maker of the `Plan` that
        `KbDb::write` takes, so no source can skip the gate, redaction or the daemon's stamp.
        `ptyro_core::kb::chunk`: `split` (1,200 aimed, 2,000 the limit; paragraph, sentence,
        word), `markdown` (heading paths and slugs, fences, underlined headings), `plain`,
        `message` (parts keep their anchor). The write keeps every unchanged chunk's row
        wherever it moved, and an appended piece replaces by anchor, which is what makes a
        piece read twice write nothing. `crates/ptyro-daemon/src/kb.rs`: the queue and its
        actor (eight jobs, then 50 ms), `kb_gate`, `kb_ingest`, the refused sources with their
        reasons. Its one job is a source already in memory, queued by tests only: **KB1.4 adds
        the transcript job and the rebuild from `KbDb::cursors`**. Tests: the gate's order,
        the cutters (also 4 MB of each awkward shape), the plan, the store's two property
        tests (a transcript in pieces at any cuts between turns, each maybe twice; a document
        twice and changed), four daemon tests, and the fuzz target `kb`. SPEC §25.5, §25.16.)*
  - [x] **KB1.3** Redaction (§25.7): the rules moved from `daemon/src/redact.rs` into
        `ptyro_core::kb::redact` and grown (the profile's secret values, the credential shapes,
        `kb.redact`), the 25-hit rule, the never list, the corpus test. Titles keep using it. **M**
        *(Built 2026-11-19: `ptyro_core::kb::redact`: `Redactor` (the profile's values, PEM
        blocks, one expression for tokens, JWTs, `Bearer`, a secret key's value in `=`, `:` and
        JSON forms, a URL's password and long mixed runs, then `kb.redact`'s patterns);
        `Redactor::strict` is what a chat's titler is sent, with the stricter rules titles had
        (`crates/ptyro-daemon/src/redact.rs` now only calls it). The knowledge base's rules
        leave what merely looks like a secret: a git SHA, a UUID, `max_tokens=4096`, `token =
        get_token()`, "the bearer of". `ingest::Never` is §25.7's list and `kb.exclude`'s globs;
        the 25-hit rule refuses a file whole and leaves out a single message of a conversation.
        Settings `kb.redact` (checked when the config loads) and `kb.exclude`. Tests: the
        corpus in prose, JSON, shell, YAML and code with no credential surviving, the
        look-alikes unchanged, PEM whole and cut off, the 25-hit rule, the never list; `make
        bench-kb-redact`: 4.7 ms for 1 MiB. SPEC §25.7.)*
  - [x] **KB1.4** Agent sessions (§25.6.1): `Adapter::transcript` and `read_transcript`; the
        Claude and Codex parsers (CHAT5's import, from before `b80632f`, moved into
        `ptyro-agents`); the triggers (`Stop`, `SessionEnd`, exit, daemon start); the card;
        Claude's compaction summary as a `summary` chunk; rewinds; chat engines and one-shots
        never ingested; an item for agents with no transcript. Fixtures and the fuzz target. **L**
        *(Built 2026-11-19: `ptyro_agents::transcript`: the readers `claude` and `codex` (bytes
        from an offset in, parts and the offset of the last whole line out; the user's words,
        the assistant's text, a title a tool, Claude's compaction summary; never thinking, a
        result, or a line that is not conversation), and `Adapter::{transcript,
        hook_transcript, read_transcript, transcript_title}`: a hook's `transcript_path` is
        taken only when it is that conversation's file in the agent's folder for the session's
        profile. `ptyro_core::kb::card`: the card, a line a fact. `KbDb::session_facts`: what
        the next card needs of what is stored. `crates/ptyro-daemon/src/kb/sessions.rs`:
        `kb_hook` and `kb_hooked` (a turn's or the session's end, as the adapter names the
        hooks), `kb_session_changed` (a turn's end as ptyro counts it, the process's exit),
        `kb_catch_up` (at the start and after a live upgrade: every transcript not where its
        cursor is), all of which only queue; the read from the cursor `{path, dev, ino,
        offset}`, from the start when the file is shorter, another one, or cut and regrown;
        the reply `Stop` named looked for again after 250 ms and 2 s; one item a conversation
        (`session://claude/<id>`), ptyro's session, place, agent and model stamped by the
        daemon; the card alone for an agent with no transcript
        (`session://opencode/<ptyro's session id>`); never a chat's engine. The fake agent
        keeps real-shaped transcripts (`PTYRO_FAKE_TRANSCRIPT=1`). Tests: each of the eight
        fixtures' expected parts, every cut of a file, what is never taken; the daemon's
        cursor cases; `kb1.rs` end to end (a turn, a second, a compaction, a resume, lines
        written while the daemon was down, a live upgrade, Codex, the late reply, a rewind,
        OpenCode's card, a chat's engine, a profile's secrets redacted); the fuzz target `kb` now also runs the readers;
        `make verify-kb` runs ptyro's reader over what the real Claude Code 2.1.329 and Codex
        0.167.1 write. Not built: `kb.sessions`, `[agents.X] kb` and the project's switch
        (KB1.11), the private gate's flag (KB1.14), sub-agents' files, an agent started by
        hand in a shell (KB3's backfill). SPEC §25 "As built", §25.6.1, §25.15, §25.16.)*
  - [x] **KB1.5** Search (§25.8): the query's new words in `parse_query`; words in both files;
        meaning in both (`meaning.rs` backfilling `chunk_vec` too, `fuse` over several lists);
        the ranking; two hits an item and merged neighbours; `KbSearch`, `KbRead`, `KbRecent`;
        `kb.meaning` with `chat.meaning` as its old name. From KB0.1 (§25.8's table): the words
        query in two steps (`ORDER BY rank LIMIT`, then a snippet for each kept row), and
        `ptyro_meaning::score` with eight running sums; `kb_spike.rs` has both. **L**
        *(Built 2026-11-19: three functions of the daemon, `Daemon::kb_search(KbSearch,
        Option<&KbScope>) -> KbHits`, `kb_read` and `kb_recent`
        (`crates/ptyro-daemon/src/kb/search.rs`), over `KbDb::search_words` and
        `search_meaning` (`crates/ptyro-store/src/kb/search.rs`: the words query in two steps,
        one pass over `chunk_vec` by its own columns, and every row returned checked against
        its item, which is where the wall and a tombstone are held), `chat.db`'s two lists
        (`Daemon::chat_lists`), `ptyro_meaning::fuse_lists` and `score` in eight sums, and
        `ptyro_core::kb::search` (`KbSearch`, `KbHits`, `KbHit`, `KbDoc`, `HitKind`, and `rank`:
        kind, age, place, two hits an item, neighbours as one). The query's new words are
        `chats::parse_kb_query`'s; a chat's search reads them as words still. The embed step
        is the ingest's own (`Daemon::kb_embed`), with the meaning task's pass over
        `chunk_vec` for what was there before the model. `kb.meaning` is the one switch
        (schema, Knowledge section); `chat.meaning` is read and rewritten
        (`settings::renamed`). **KB0.1's miss is bounded**: a query with more than 20,000
        matches is ranked among its newest 20,000 (`MATCH_CAP`), 13 ms where it took 105.
        **Measured as built** (`make spike-kb`'s new rows): the whole search 58 ms at the 95th
        percentile at 500k chunks and 102 at a million; 75 and 118 for the commonest words.
        Found on the way: a NUL typed into a search was an FTS5 error, in chats too; control
        characters are dropped. Tests: the parser and the ranking (`ptyro-core`), the fusion
        and the score (`ptyro-meaning`), every filter by words and by meaning, the wall
        against a wrong vector, a forgotten item from its tombstone on, the cap, the vectors'
        upkeep and a property test that no typed text is an FTS5 syntax error
        (`ptyro-store`, `kb/search/tests.rs`), and the search over both files, the wall,
        words-only and why, addresses and the history (`ptyro-daemon`, `kb/search/tests.rs`).
        Not built here: the protocol's messages, the CLI and an end-to-end test through them
        (KB1.7), `kb.scope` and the scope from a caller's session (KB1.11, KB1.10: the wall is
        the `KbScope` argument), the fan-out to linked machines (`machine:` is refused), a
        reading connection with `mmap_size`. SPEC §25 "As built", §25.4, §25.5, §25.8, §25.9,
        §25.13 to §25.16, §22.10.)*
  - [x] **KB1.6** The golden set (`make kb-eval`, `make kb-eval-real`; §25.16): the corpus, the
        questions, the must-never rows, the committed numbers, the CI gate. Built with KB1.5,
        not after it: the weights are set against it. **M**
        *(Built 2026-11-19: `crates/ptyro-daemon/src/kb/golden.rs`, a test of the daemon
        (`make test` and CI run it; `make kb-eval` runs it alone and prints,
        `KB_EVAL_VERBOSE=1` each question). 300 items made from 30 topics (a session, an old
        session, a document, a source file, a commit, a note and a shell's day each, and 90
        documents about nothing) in two profiles, seven chats, three notes forgotten; each
        item through `Daemon::kb_ingest`, each of 63 questions through `Daemon::kb_search`,
        with a synthetic model and nothing downloaded. **Committed: recall at 5 1.000 and mean
        reciprocal rank 0.761 with meaning, 0.746 and 0.576 by words alone** (16 questions are
        asked in words the corpus doesn't hold); two points under either fails, and so does
        anything found that must never be (another profile's, a forgotten note, what a
        filter rules out). The weights of §25.8 were run against it and stayed; it found
        that two hits an item must count an item's chunks of every kind. In the daemon and
        not in `ptyro-store/tests/kb_golden/` as designed: only there do the gate, the embed
        step, both files and the ranking meet. `make kb-eval-real` copies the real model from
        where it already is, reports and gates nothing: **not run, the model was not on this
        machine**. SPEC §25 "As built", §25.16.)*
  - [x] **KB1.7** The CLI: `recall`, `kb` (`status`), `kb show`, `kb recent`, `kb forget`
        (§25.12: really deleted, a tombstone, the bytes test), `--json` for each. **M**
        *(Built 2026-11-19: protocol 1.54, five requests (`KbSearch`, `KbRead`, `KbRecent`,
        `KbForget`, `KbStatus`) and their replies (`KbHits`, `KbDoc`, `KbItems`, `KbForgotten`,
        `KbStatus`), answered in `crates/ptyro-daemon/src/kb/requests.rs` (`handle_kb`) over
        KB1.5's three functions: `read` scope, `full` to forget, this machine only. **Whoever
        asks from inside an agent's session is answered within the wall** (`kb_caller_scope`:
        `kb.scope`, the session's profile and workspace, never its own item), and an agent
        can't forget. Hits and listed items carry their project's and workspace's names; a
        listed item its address. `crates/ptyro/src/kb.rs`: `recall` (flags wherever they are
        typed, one hit a line in a pipe, the working directory's project ranked higher),
        `kb` and `kb status`, `kb show` (a piece with its neighbours, an item whole, `--open`
        for a session or a chat), `kb recent` by day, `kb forget` (it resolves what will go,
        asks with the daemon's words, then forgets those ids; `--query`; `-y`), `--json` for
        each; switched off, each says so and offers to switch it on. The TUI has the five as
        palette actions that run the command in a split (`kb.search`, `kb.show`, `kb.recent`,
        `kb.forget`, `kb.status`), and the web the Library page's first part
        (`web/src/library.ts`: search, the history, a hit with its neighbours, Forget…, the
        status, Switch it on): KB1.8 and KB1.9 build the Library on them. The clients say
        `kb.meaning` now. Tests: the messages' round trips; `kb/requests/tests.rs` (the
        requests, names, `here`, forgetting, the status); `kb1.rs` through the CLI (found,
        read, listed, forgotten with no byte left and not kept again; the wall with two
        profiles' fake agents running the commands themselves); `web_e2e`'s `library`. Not
        built: `--machine`/`--here` (KB1.12), the events and `Features.kb`, `kb ls`/`sync`/`rm`
        and notes (KB2, KB3). Found on the way: a session's item was stamped with its
        workspace's name, not its id, so `workspace:` never matched one; fixed. SPEC §6.4, §25 "As built", §25.9, §25.10, §25.12, §25.14 to
        §25.16; `docs/commands.md`, `docs/parity.md`, README.)*
  - [x] **KB1.8** The TUI's Library (`C-q L`): Search with its filters and the history when
        nothing is typed, the hit beside the list, the session reader, `⏎` opens the source, `r`
        resumes a session, forget; the "history" entry in the session, worktree and project row
        menus. **L**
        *(Built 2026-11-19: `crates/ptyro-tui/src/library.rs`, a panel over the panes
        (`ChatPanel::Library`: the sidebar stays, `` ` `` goes back and forth, Esc from a chat
        opened in it comes back). `kb.open` is `C-q L` and `L` in the sidebar, in the palette,
        the help and which-key. The search box (hits from 3 letters, each with its kind, title,
        age, where it is from and its snippet, `≈` by meaning, and why it was by words alone);
        with nothing typed the history by day (local days); the filters kind, project and since
        (`Tab`, each a pick; the kinds offered are those kept); the selected row's piece with
        its neighbours beside the list from 80 columns, the match marked; `⏎` a chat at its
        message, anything else in the reader (the stored pieces drawn by the chat view's
        renderer, read only, `/` finds); `r` the session it happened in, resumed when dormant;
        `y`/`Y` copy; `d` forgets with the daemon's question; `s` the status in the command's
        words (`KbStatusInfo::lines`, now in `ptyro-core`); switched off, one screen that says
        so and `⏎` switches it on (`kb.enable`). `kb.history` in a session's, a worktree's and
        a project's row menu is the Library with only that one's. The five placeholder actions
        that ran a command in a split are gone; `kb.show` and `kb.forget` from the palette ask
        for an address when nothing is selected. **Protocol 1.56**: the event
        `KbUpdated{kinds}` (the daemon says when something was written, forgotten or expired;
        the Library asks again), and `KbRecent.session`, `.worktree`, `.since_ms`. Tests: 17 in
        `library/tests.rs` (narrow and tiny terminals, off, the notice, forgetting, the reader
        among them), the daemon's history-of-a-session and news test, the store's worktree
        filter, and two in `kb1.rs` driving the real TUI over a real daemon. Not built: the
        Notes and Sources tabs (KB2, KB3), opening a file, note or commit in its own tool,
        paging past 100 items, machines (KB1.12); KB3's backfill action is `kb.backfill`, since
        `kb.history` is the row's history. SPEC §6.4, §25 "As built", §25.10, §25.14, §25.15;
        `docs/keys.md`, `docs/parity.md`, README.)*
  - [x] **KB1.9** The web's Library page: the same, its `ACTIONS`, the phone layout, the reader.
        **L**
        *(Built 2026-11-19: `web/src/library.ts` and `web/src/libkit.ts` (its logic with no
        DOM). More → Library is two pages, a phone's two steps. The list: the search box (hits
        from 3 letters, the match marked, `≈` by meaning, why it was by words alone, the
        machines left out, `by:meaning` while off offering the switch), the filters as picks
        (kind, of those kept; project; since; the machine once one is linked), and with
        nothing typed the history by this device's days, `Older…` bringing the next 50. The
        reader (`#/library/k/<address>`): the piece with three neighbours each side, then All
        of it; a find box that counts the pieces holding the text and steps between them; Its
        session (a dormant one resumed); ⋯ to copy its address or its text and Forget…, which
        asks in the daemon's words. History (`kb.history`) in a session's, a worktree's and a
        project's ⋯ menu. It asks again on `kb_updated` and no longer polls; switched off, it
        says so and switches on. The action names are the TUI's. Tests:
        `web/test/library.mjs` (in `make web-test`) and `web_e2e`'s `library`, at a phone's
        width, whose fake agent now keeps a transcript. Not built: the hit beside the list on
        a wide screen, the Notes and Sources tabs (KB2, KB3). SPEC §25 "As built", §25.10,
        §25.15; `docs/parity.md`, `docs/knowledge.md`, README.)*
  - [x] **KB1.10** The agents' tools (§25.9): `recall` and `recall_read` in `ptyro mcp` with the
        server's `instructions`; given to Claude and Codex terminal sessions (launch and every
        resume) and to every chat (`chat_search`/`chat_read` as old names); the profile wall
        (`kb.scope`, with `chat.history_scope` as its old name) and its test on every tool; the
        fence and the provenance line; never the caller's own session. **M**
        *(Built 2026-11-19: `crates/ptyro/src/mcp.rs` serves `recall` (pointers: 8 hits, 20
        at most, a 200-byte snippet each) and `recall_read` (the piece with 2 neighbours each
        side, 6 KiB at most, under one line of provenance; a chat's address too), each answer
        one `<retrieved-history note="…">` block that nothing inside it can close, with who
        wrote each piece, and no structured copy. The instructions' first two sentences (193
        characters) say what the knowledge base is and to search it with `recall`. They are
        the same `KbSearch`/`KbRead` the CLI sends: the wall is `Daemon::kb_caller_scope`,
        which places the calling process by the kernel's word. Given by the adapters wherever
        a launch is built, so at the launch and on every resume (`LaunchCtx.kb`,
        `ptyro_agents::adapter::{KB_TOOLS, kb_env}`): Claude's inline `--mcp-config` and
        `--allowedTools a,b` (one word), Codex's four `-c mcp_servers.ptyro.*` keys with
        `default_tools_approval_mode="approve"`; never a file of the user's. None for
        `kb.tools = false`, `kb.enabled = false`, `[agents.X] kb = false` and OpenCode; a
        private session has them. Chats keep their three history tools and gain the two, all
        always loaded (`PTYRO_KB_TOOLS`; a chat's engine may send `KbSearch` and `KbRead`);
        **`chat_search` and `chat_read` are still listed this release**, and `chat find` has
        the chats only. The fake agent reads the launch's flags as the real ones do and calls
        the server (`mcp <file> <tool> <json>`): refused without `--allowedTools` or the
        approval key, absent without the config. Tests: the adapters' flags at launch and
        resume and with hooks off (`ptyro-agents`), the fence, the instructions' start and
        the tools' shape (`mcp.rs`), a Claude chat's allow list (`chats.rs`), and `kb1.rs`
        with a real daemon and two profiles: another profile's session finds nothing by
        search or by address and never its own session, the same profile's finds it fenced
        and attributed, again after a resume, for Claude and for Codex, a private session
        too, `kb.scope = "all"` takes the wall down, `kb.tools = false` and an agent's
        `kb = false` give no server, and `ptyro mcp` over stdio lists the right tools for a
        session and a chat. **Checked against the real agents by `make verify-kb
        ARGS=--built`** (Claude Code 2.1.329, Codex 0.167.1: ptyro's own flags, the real
        `ptyro mcp`, one `-p`/`exec` turn each: listed, called unasked, the answer read).
        Unverified: an interactive session and a resume with ptyro's flags on the real
        agents, the token cost as built (KB0's 228 and 66 were three tools), and a user's
        own `--mcp-config`/`--allowedTools` beside ptyro's. Not built: `remember` (KB2),
        `recall` replacing the chats' old names, the tools for OpenCode. SPEC §25 "As
        built", §25.9, §20.1, §20.2; `docs/commands.md`, `docs/config.md`, README.)*
  - [x] **KB1.11** Settings and switches: the Knowledge section (`enabled`, `sessions`, `tools`,
        `scope`, `meaning`, `retain_days`, `redact`, `exclude`), `[agents.X] kb`, the project's
        `[kb] enabled`; the daily retention pass; switched off says so everywhere and offers to
        switch on. **M**
        *(Built 2026-11-19: `ptyro_core::config::Kb` gains `sessions`, `tools`, `scope`,
        `retain_days` and `max_file`, each with its schema entry in the Knowledge section
        (`settings.rs`); `AgentDef.kb` (`agents.*.kb`); and the project's switch, **which is
        `[knowledge] enabled = false`, not `[kb] enabled`** (`ProjectConfig.knowledge`, the
        setting `knowledge.enabled`): a key is one setting of one scope in the schema, and
        `[kb]` in a repository is refused with a line that says what to write.
        `chat.history_scope` is `kb.scope`'s old name (read while the file has no `[kb]
        scope`, rewritten by `config set`), and chats' history tools read `kb.scope`. The gate
        (`ingest::gate`, `Daemon::kb_gate`) asks them in order: on, `kb.sessions`
        (`Skip::SessionsOff`), the agent (`kb_agent_off`), the project (`kb_project_off`, the
        session's worktree's file, read when the session is read), then the rest, with
        `kb.max_file` as its limit. Retention (`start_kb_retention`, `kb_retention_pass`): at
        the start, once a day, and at once when `kb.retain_days` changes; sessions older than
        it go with no tombstones, and one too old is not read back in from its transcript.
        `KbDb::tombstone` makes a tombstone for a URI with no item (KB1.14 calls it).
        Switched off: nothing is read, searched or deleted, every command says so and offers
        the switch, the web's page has the button; what is stored stays. Tests: the config and
        the gate's order (`ptyro-core`), the tombstone (`ptyro-store`), each switch, the
        status and a retention pass (`kb/requests/tests.rs`), and `kb1.rs` with a real daemon:
        an agent kept out, a repository keeping itself out, `kb.sessions` and `kb.enabled`
        set while it runs, and retention deleting an old session when it is set. Not built:
        `kb.tools` is in the schema and read by nothing until KB1.10; switching on again
        reads a session from where reading stopped, including what was said meanwhile (said
        in `docs/config.md`). SPEC §25 "As built", §25.5, §25.7, §25.9, §25.12, §25.13.)*
  - [x] **KB1.14** Private sessions (§25.7a; R-KB-14): `new --private` and `shells new
        --private`, `SpawnSpec.private` and `SessionInfo.private`, the column in `ptyro.db` (kept
        across a restart, a resume, a daemon restart and a live upgrade; a clone is private),
        the gate in the way in, `kb.private` as the default, **the Private switch in the TUI's
        session and shell forms and the web's sheets**, the `◌` mark on rows, in `ls` and in
        the pane's header, `kb forget <session>` switching it on, and the test that `kb.db`
        holds no byte of one. **M**
        *(Built 2026-11-19, protocol 1.55: `SpawnSpec.private` and `WorktreeSpec.private`
        (`Option<bool>`: absent is "as `kb.private` says"), `SessionInfo.private`,
        `Place.private` in the daemon (in the session's meta, so across a restart, a resume
        and a live upgrade) and the column `session.private` in `ptyro.db` (a daemon restart).
        `--private` and `--no-private` on `new`, `wt new --agent` and `shells new`; the
        setting `kb.private`. **The Private switch is on the TUI's session form (`C-o`, `N`)
        and shell form and on the web's New task and New in SHELLS sheets**, showing the
        default (`Reply::Agents.private` tells a client that can't read the config). A
        private session is never queued and the gate refuses it (`Skip::Private`): no item,
        no card. **Switching it on later is `ptyro kb forget --session NAME`** (not `kb
        forget <session>`: a name there is an address), the TUI's `session.private` (row
        menu, palette) and the web's ⋯ → Make it private…: every item of that session is
        forgotten, its conversation gets a tombstone when nothing was read yet, the flag is
        set, and there is no way back. The TUI's split of a session and a pane split off a
        private shell are private. The mark: `◌` on the sidebar's row, `◌ private` in the
        pane's header, in `ptyro ls`, in `ptyro shells` and on the web's card and page (in
        the TUI's SHELLS rows too, where a bare `◌` is a scratch shell); `private` in both
        `--json`. A private session still gets `recall` and `recall_read`. Tests: `kb1.rs`
        with a real daemon (no byte of a private session in `kb.db`, its log or its index
        after a turn, a resume, a daemon restart with lines written while it was down and a
        live upgrade, beside a kept session; the mark and the JSON; a private shell and its
        split; `kb.private` and `--no-private`; `kb forget --session` on a kept session and
        on one nothing was read of), the TUI's form (`app.rs`), the store's column. Not
        built then, built since: a shell's commands (KB4), so a private shell keeps
        nothing; `remember` naming "a private session" (KB2); a shell lost in a daemon
        restart and offered again comes back private (KB4). SPEC §6.4, §11.5a, §14, §25 "As
        built", §25.7a, §25.13, §25.14; `docs/commands.md`, `docs/config.md`,
        `docs/parity.md`, README.)*
  - [x] **KB1.12** Machines (§25.11): the search's fan-out and interleave, a hit read on its
        machine, the profile by name across a link, the scopes on both ends. **M**
        *(Built 2026-11-19, protocol 1.57: `crates/ptyro-daemon/src/kb/machines.rs` and
        `kb/requests.rs`. `KbSearch.machines` asks every linked machine too, all at once, 5
        seconds each, and interleaves the lists as chat search does; a far hit has its
        machine and an address under it (`laptop2:k:7f3k/12`); **a machine that doesn't
        answer is named in the answer** (`KbHits.left_out`), not only logged. One machine by
        `KbSearch.machine` or the query's `machine:` (`here`: this one). `KbRead` and
        `KbForget` of a far address happen there, `KbRecent.machine` is its history. The wall:
        a model's request goes on with its profile by name (`profile`), a workspace-walled one
        never goes, and an agent's `recall` asks other machines only with `machines: true`.
        The requests stay unrouted by the general rule, which would pass the wall. Clients:
        `recall --machine M | --here`, `kb recent --machine M`, the Library's machine filter
        in the TUI and on the web. Tests: `crates/ptyro/tests/kb_machines.rs` (two daemons),
        the TUI's filter test, `take_machine`, the messages. Not built: a merged history, `kb
        status` of another machine. Unverified: going to a far hit's session from the
        Library; a link over a real network. SPEC §6.4, §25 "As built", §25.11, §25.14.)*
  - [x] **KB1.13** Docs: README (what it is, the three commands, what is and isn't stored, how
        to switch it off), `docs/knowledge.md` (the long form: sources, privacy, the wall,
        forgetting), `docs/commands.md`, `docs/keys.md`, `docs/config.md`, `docs/parity.md`.
        **S**
        *(Built 2026-11-19: `docs/knowledge.md` (what is kept and what never is, private
        sessions, searching, the Library, the agents' tools and the wall, every switch,
        retention, forgetting, linked machines); README's section gained the web's Library
        and linked machines and points to it; `docs/commands.md`, `docs/cli-json.md`,
        `docs/keys.md` and `docs/parity.md` have the machine flags and the web's cells; SPEC
        §25's head says what KB1 did not build, and each section that describes KB2 to KB5
        says it is the design.)*
- [x] **KB2 Notes** (R-KB-07; supersedes R-ORC-20's decisions log and R-CHAT-16) — what someone
      wrote down, ranked first. **M**
  - [x] **KB2.1** Notes as files (§25.6.4): the folder per profile and project, the optional
        header, the watcher, `kb sync` reading them, a note's item and chunks. **M**
        *(Built 2026-11-20: `ptyro_core::kb::note` (the header between `---` lines, the title,
        the slug, `note://<profile or _all>/<project or _global>/<slug>`, a note as a `Source`:
        its header taken off, its text under its title, its tags as a last line) and
        `crates/ptyro-daemon/src/kb/notes.rs`: the files under `<data>/kb/notes/` are the
        truth, and `Daemon::kb_notes_sync` makes the index agree with them (a file whose time
        or size changed is read through the one way in as an item of kind `note`; an item
        whose file is gone is deleted, with no tombstone). It runs at the daemon's start, when
        the watched folder changes, when the settings change and on `ptyro kb sync` (protocol
        1.58's `KbSync`). A note of no profile lives under `_all/` and is every profile's;
        who wrote a file is what its `by` says; `_old/` is never read; a file that is refused
        (too many credentials, a profile that isn't) is named in `ptyro kb` and not read
        again until it changes. Tests: `note.rs`'s five, `kb/notes/tests.rs`'s four (written
        and found before a session, hand-made, edited and deleted files, the wall), and
        `kb2.rs` (an edit and a deletion by hand found through the watcher). SPEC §25 "As
        built", §25.4, §25.6.4.)*
  - [x] **KB2.2** `ptyro kb note` and `kb notes`; the Library's Notes tab in the TUI and the web
        (new, edit in your editor or in the page, delete); the note form. **M**
        *(Built 2026-11-20: protocol 1.58 (`KbNote`, `KbNotes`, `KbNoteRead`, `KbSync`,
        `KbRecent.writer`, `KbStatusInfo.notes`; `read` to list and read, `control` to write).
        CLI (`crates/ptyro/src/kb.rs`): `kb note [TEXT…|-] [--title] [-p] [--profile] [--tag]…
        [--edit]` (no text: your editor), `kb notes [-p] [--wrote]`, `kb sync`, `kb show REF
        --open` on a note (your editor, written back), `--wrote you|agent` on `recall` and `kb
        recent`; `kb forget` of a note deletes its file, and the daemon's question says so.
        TUI (`library.rs`): the tab bar (`1 Search`, `2 Notes`), the notes by project with who
        wrote each, `n` the note form (every option, `form.rs`), `⏎` your editor, `x` delete,
        the fourth filter `wrote` on both tabs, actions `kb.notes`, `kb.note`, `kb.sync`. Web
        (`library.ts`, `libkit.ts`): the two tabs, New note, a note edited in the page, Read
        the folder again, the Wrote pick. `docs/parity.md` has the rows. Tests: `kb2.rs`'s
        commands test and its TUI test, the TUI's two (`the_notes_tab_…`,
        `the_note_actions_and_a_notes_hit`), `web/test/library.mjs`, `web_e2e`'s `notes`. Not
        built: writing, listing or editing a note on a linked machine from here (a search
        finds one there). SPEC §25 "As built", §25.10, §25.14.)*
  - [x] **KB2.3** `remember` for agents: the tool, `replaces` and `_old/`, the limits (8 KiB, 20
        a session a day), `kb.remember`, the writer stamped by the daemon. **S**
        *(Built 2026-11-20: the third tool in `ptyro mcp` (`crates/ptyro/src/mcp.rs`), offered
        when the launch says so (`PTYRO_KB_REMEMBER`, `ptyro_agents::adapter::{KB_TOOLS,
        kb_tools, kb_env}`, `LaunchCtx.remember`): Claude's `--allowedTools` has three names,
        Codex's approval covers it, at launch and on every resume, and a chat's agent has it
        too. `Daemon::kb_note` decides everything from the caller's process: the agent and
        its session in the header, the session's profile and project, the text redacted
        before it is a file, 8 KiB, 20 a session a day, `kb.remember`, never over another
        note (`replaces` moves the old file to `_old/`), a private session named by nothing.
        The setting `kb.remember` is in the schema. Tests: `kb2.rs`
        (`an_agent_remembers_…`, `remember_has_its_limits_…`, `ptyro_mcp_offers_remember_…`),
        the adapters' and `chats.rs`'s flag tests, `mcp.rs`'s. `make verify-kb ARGS=--built`
        expects the three tools. Unverified: a real Claude Code or Codex calling `remember`.
        SPEC §25 "As built", §25.6.4, §25.9.)*
  - [x] **KB2.4** Uninstall keeps the notes folder unless `--delete-notes`. **S**
        *(Built 2026-11-20: `crates/ptyro/src/uninstall.rs`: `Plan.kb_notes` (the folder, how
        many notes, their size), named among what is kept; the data directory is removed
        around it (`remove_tree_but`); `--delete-notes` takes it too. `ptyro about` has
        `notes`. Tests: `notes_stay_where_they_are_unless_told`, and `kb2.rs`'s commands
        test runs both uninstalls. SPEC §14.5, §25.12.)*
- [x] **KB3 Ingest** (R-KB-04, 13) — the owner's `ptyro ingest newProjectFolder/`. **L**
      *(Built 2026-11-20. Its "Done when" was tried by hand against a throwaway daemon
      (its own `PTYRO_HOME` and `HOME`): `ptyro ingest ~/some/folder` said `2 files: 1
      document, 1 source file (comments)` and `read folder: 2 files, 4 pieces`; from
      another project a heading's word, a comment's and `rate limiter` (for
      `RateLimiter.ts`) each found their file; a project added with `project add` was found
      by a word of its README and of a commit two seconds later, with no command; and
      `ptyro ingest --history` counted, then read, four Claude Code conversations put in the
      agent's own folder (the fixtures' real transcripts), which `kb recent` then listed.
      The same in the TUI and on a phone's width is `kb3.rs`'s real-TUI test and `web_e2e`'s
      `sources`. Not tried: a real agent's own folder with a month of sessions, and Linux.)*
  - [x] **KB3.1** Roots (§25.6.3): `ptyro ingest <path>` with every option, `kb ls`, `kb sync`,
        `kb rm`; listing files through git or the walk; include, exclude, the never list, the
        size and binary checks, the 50,000 cap; `KbIngest` with its plan, `KbProgress`. **M**
        *(Built 2026-11-20: `crates/ptyro-daemon/src/kb/roots.rs` (a pass on a task of its
        own, one root at a time; `list` by `Git::ls_files` or a walk; the cursor `{mtime,
        size, read}`; a pass interrupted by a restart carried on), protocol 1.59 (`KbRoots`,
        `KbIngest`, `KbRemove`, `KbSync{roots}`, `KbProgress`), `crates/ptyro/src/ingest.rs`
        (`ingest`, `kb ls`, `kb sync ROOT…`, `kb rm`, each `--json`). The TUI's `kb.sources`,
        `kb.ingest`, `kb.backfill` and `kb.remove` run the commands in a split and the web has
        a Sources… sheet, until KB3.7. Measured: this checkout (544 files, 505 commits) in
        4.4 s and 17 MiB, 20,000 documents in 6.7 s, in a debug build. Tests:
        `kb/roots/tests.rs` (six), `crates/ptyro/tests/kb3.rs`, `ptyro-git`'s
        `files_and_commits_for_the_knowledge_base`. SPEC §25 "As built", §25.6.3, §25.10,
        §25.14.)*
  - [x] **KB3.2** The four tiers: paths (with name parts), documents (heading paths), comments
        (`ptyro_core::kb::comments::extract`, built and tested in KB0.4; a block that many
        files of a root repeat is stored once, §25.6.3), code (off; windows of 60 lines,
        words only); `kb.comments`, `kb.code` and the project's own switches. **L**
        *(Built 2026-11-20: `ptyro_core::kb::file` (`source`, `name_parts`, `document`,
        `is_binary`, `Tiers`) and `ingest::Body::Seq`; `[kb] comments`, `code` and
        `[knowledge] comments`, `code`, `commits`, `include`, `exclude` in the schema. A
        repeated block is kept by the first file that holds it (exact for a whole pass,
        approximate after a restart). Tests: `kb::file::tests` (name parts, documents, each
        tier, comments of Python, TypeScript, Go, shell and SQL), the fuzz target `kb`.
        SPEC §25 "As built", §25.6.3, §25.13.)*
  - [x] **KB3.3** Commits: `ptyro-git`'s log since a head, the first 5,000, then the new ones;
        `kb.commits`. **S**
        *(Built 2026-11-20: `crates/ptyro-git/src/log.rs` (`history_tip`, `log`, `parse_log`),
        `kb::file::commit`, `commit://<root id>/<sha>`; merges left out; switched off, the
        items go. Tests: `a_repository_by_gits_own_list_with_its_commits`. SPEC §25 "As
        built", §25.6.3.)*
  - [x] **KB3.4** Projects by themselves (`kb.projects`): a project becomes a root when it is
        registered and stops being one when it is removed; never a worktree. **S**
        *(Built 2026-11-20: `Daemon::kb_roots_reconcile` (the start, a config reload, the
        project events); under the project's pin; nothing under ptyro's data directory is
        ever listed. Tests: `projects_are_roots_by_themselves`, `kb3.rs`. SPEC §25 "As
        built".)*
  - [x] **KB3.5** Staying current: the pass at daemon start, every `kb.sync_every`, and when an
        agent's turn ends in the project (once in 5 minutes); stat first, then the hash; a
        missing root; `gc` and mend name one that fails. **M**
        *(Built 2026-11-20: `start_kb_roots`, `kb_root_turn`; `missing` keeps its items;
        `ptyro kb`, `kb ls` and `doctor` name a root that is missing or failing. (`gc`
        and mend naming one came with KB3.7.)
        No watcher on a root (SPEC "As built"). Tests:
        `a_pass_that_was_interrupted_is_carried_on_and_a_turn_has_a_project_looked_at`,
        `a_pass_that_the_daemons_end_interrupts_is_carried_on`.)*
  - [x] **KB3.6** The history backfill: `ptyro ingest --history` over each profile's Claude and
        Codex folders, with its count before it reads and `--dry-run`. **M**
        *(Built 2026-11-20: `crates/ptyro-daemon/src/kb/history.rs`, `Adapter::transcripts`,
        `Transcript.cwd`, `KbHistory`; read behind everything else; never a forgotten one, a
        chat's, one too old, or a private session's (its conversation now gets a tombstone,
        `kb_keep_out`). Sub-agents' files are not read. Tests: `kb/history/tests.rs`,
        `kb3.rs`'s `ingest_history_…`, `every_conversation_an_agent_kept_and_where_it_ran`.
        Unverified: a real agent's folder. SPEC §25 "As built", §25.6.1, §25.7a.)*
  - [x] **KB3.7** The Sources tab in the TUI and the web, and the ingest form (every option, the
        machine pick); it replaces the palette's `kb.sources`, `kb.ingest`, `kb.backfill` and
        `kb.remove` templates and the web's Sources… sheet, shows `KbProgress`, and has `gc`
        and mend name a root that is missing or failing (left by KB3.5). **M**
        *(Built 2026-11-20: `crates/ptyro-tui/src/library/sources.rs` (`3`: the roots, how
        each stands and how far its read is, by `KbProgress` and a poll while anything is
        read; `i` the path picker and the ingest form, `s`/`S`, `x` in the daemon's words,
        `b` the history's form, counted first, `t` `kb.sessions`), `Make::KbIngest` and
        `Make::KbBackfill` in `form.rs`, no `kb.` action left in `TEMPLATES`;
        `web/src/library.ts` (`#/library/sources`, a root's sheet, both forms) and
        `libkit.ts`. Protocol 1.60: `machine?` on `KbRoots`, `KbIngest`, `KbSync`,
        `KbRemove` and `KbHistory` (`Daemon::kb_roots_far`), `--machine` on the five
        commands, the machine filter and the forms' pick. Also: `kb show REF --open` on a
        file (your editor at the piece's line, `shell::editor_command_at`) and on a commit
        (`git show`), which `⏎` runs in a split in the TUI; the TUI's history paged past
        100; `ptyro gc` and a doctor finding of its own name a root that is missing or
        failing (mend and the web's Health page list the doctor's). Tests:
        `library/tests.rs` (six new), `web/test/library.mjs`, `web_e2e`'s `sources`,
        `kb3.rs` (`a_file_and_a_commit_open_…`, `the_tuis_sources_tab_reads_a_folder_…`),
        `kb_machines.rs`. Not built: completion of a typed path, the web form's switches
        from the config, a far root's progress by event, `worktree.gc`'s list naming a
        root, generated files, sub-agents' transcripts. SPEC §25 "As built", §25.10, §25.11,
        §25.14, §6.4.)*
- [x] **KB4 Shells** (R-KB-08) — the debatable one, last and switchable. **M**
  - [x] **KB4.1** Commands (§25.6.5): from `SessionInfo.command` at `D`, an item per shell and
        day, the skips, the count for repeats; `kb.shell`, `kb.shell_skip`. **S**
        *(Built 2026-11-20: `ptyro_core::kb::shell` (`Ran`, `left_out`: a space before it,
        `kb.shell_skip` by first word, a word on the never list; `hide`: a command line's
        own secrets, `export FOO_KEY=…`, `--password …`, `mysql -p…`, `curl -u me:…`;
        `anchor`, `parts`), the session's side in `crates/ptyro-daemon/src/session.rs` (the
        `C` mark's line uncut in `Meta.command_line`, handed over at `D` as `Feed::Ran`,
        never for a private or unrecorded shell), `crates/ptyro-daemon/src/kb/shells.rs`
        (`kb_shell_ran`, `Job::Shell`, `kb_shell`: the gate with `Skip::ShellsOff`, the
        count by the redacted line's anchor, one item a shell and local day). Not from
        `SessionInfo.command`, which is cut to 200 characters: the snippets
        (`ptyro_core::shell`) send 2,000 now, a space before a line survives the emulator,
        and bash says which commands its history skipped. `kb.shell`, `kb.shell_skip`,
        `KbStatusInfo.shell` (protocol 1.61), `ptyro kb`'s line. The Sources tab's switches:
        TUI `c` and `o` (`library/sources.rs`), the web's sentence and buttons
        (`libkit.ts` `shellsKept`); `kb show --open`, `r` and **Its shell** go to the shell.
        A shell of SHELLS lost in a restart comes back private (`shells.rs` `Kept`). Tests:
        `kb::shell::tests`, `kb/shells/tests.rs`, `crates/ptyro/tests/kb4.rs`
        (`a_shells_commands_are_kept_…`, `a_private_shell_is_still_private_…`,
        `a_real_shells_commands_…` with bash and zsh), `library/tests.rs` (two),
        `web/test/library.mjs`, `web_e2e`'s `sources`. Not built: a per-project switch of
        its own; a repeat counted under bash's `ignoredups`. Unverified: fish, pwsh, and
        bash ≥ 4.4's `PS0` path (bash 3.2 and zsh 5.9 were run). SPEC §8.7, §25 "As built",
        §25.6.5, §25.13, §25.14, §6.4; `docs/knowledge.md` "Shells".)*
  - [x] **KB4.2** Output, off by default: the text between the marks, the head and the tail,
        never an alternate-screen command or an unrecorded session, `kb.shell_output_days`; the
        setting's help says it keeps what commands print. **M**
        *(Built 2026-11-20: `crates/ptyro-term/src/capture.rs` (`Capture`: the bytes between
        `C` and `D` as the emulator is fed them, escape sequences out, the first 2 KiB and
        the last 6 KiB in whole lines with `… N lines left out …`; nothing for a command
        that used the alternate screen or placed the cursor), `TermEvent::CommandOutput`
        before the `D` mark, switched on in a shell's emulator only while `kb.shell =
        "output"` and the shell is neither private nor unrecorded (`IoControl.kb_output`,
        `Daemon::kb_output_switch`); never a command that was typed into while it ran (a
        prompt, a REPL, `ssh`: `Meta.command_no_output`) or an agent started by hand;
        `output` chunks beside
        their command, deleted after `kb.shell_output_days` in the daily pass
        (`kb_shell_output_pass`, which no longer needs `kb.retain_days`). From the stream,
        not the grid (SPEC says why). The web asks before it switches output on. Tests:
        `capture::tests`, `emulator::tests::a_commands_output_is_told_…`, the fuzz target
        `emulator` with capture on, `kb/shells/tests.rs` (`output_is_kept_only_when_asked_for_…`),
        `kb4.rs` (`what_a_command_printed_is_kept_only_when_asked_for_…`: bounded, a line
        typed without echo, an alternate screen, a private shell, back to commands).
        SPEC §25 "As built", §25.6.5, §25.12.)*
- [x] **KB5 Offered at the prompt** (R-KB-06) — off by default. **M**
      *(Built 2026-11-20, narrower than designed where the spike and the default settings
      said so: by words first (meaning search is off as it comes), never by meaning alone,
      never a chat, and with a trace the design did not have. It stays off unless switched
      on: whether it helps an agent more than it distracts on real work is not measured.)*
  - [x] **KB5.1** (spike) A `UserPromptSubmit` hook's added context on the real Claude and
        Codex, and what the user sees of it. **S**
        *(Built 2026-11-20: `make verify-kb ARGS=--offer` (`scripts/verify-kb.py`
        `offered`): the same tiny prompt twice an agent, with hooks that say nothing and
        with hooks that answer `{"hookSpecificOutput": {"hookEventName": …,
        "additionalContext": …}}` carrying three pointers and a check word. On Claude Code
        2.1.329 and Codex 0.167.1 alike the model replied with the check word of
        `UserPromptSubmit`'s context, and of `SessionStart`'s. Cost: 231 input tokens a
        block of 540 characters on Claude, 169 on Codex. Claude keeps it in its transcript
        as a `hook_additional_context` attachment, Codex as a `developer` message, and
        ptyro's reader takes neither as something said, so an offer is not ingested again.
        Time: the hook has 500 ms; the search behind an offer took 11 ms at the median and
        32 ms at p95 over 80,000 made-up pieces of common words with six telling words, and
        67 ms and 237 ms with eight (`make bench-kb-offer`), which is why six. **Not
        established: what the user sees of it in either agent's terminal** (the spike
        drives `-p` and `exec`; `stream-json` shows a `system/hook_response` event), **and
        whether offers help or distract on real work**: on the golden set's prompts the
        floor offers every topic asked again its own items and nothing to twelve prompts
        about nothing, which says it is quiet, not that it is useful. Four real turns (two
        an agent). SPEC §20.1, §20.2, §25 "As built", §25.18.)*
  - [x] **KB5.2** The gates of §25.9 and the 150 ms cut-off; at most three dated pointers; the
        golden set gains prompts that must offer nothing. `kb.inject`. **M**
        *(Built 2026-11-20: `ptyro_core::kb::offer` (`telling`: which prompt asks for
        anything and its telling words; `query`: every pick of three, or two, of them as
        one FTS5 expression; `render`: the fence, three pointers and 1,024 bytes at most;
        `KbOffer`, `KbPointer`; `fenced`, which `ptyro mcp` now uses too),
        `Adapter::{hook_prompt, hook_context}` for Claude and Codex
        (`adapter::{prompt_hook, prompt_context}`), `crates/ptyro-daemon/src/kb/offer.rs`
        (`kb_offer`, called from `Daemon::hook` after the session's signals: the gates, the
        150 ms cut-off, the wall through `kb_session_scope`, never the session's own item,
        never one it was offered before, the `kb_offer` event; `kb_pointers`: three words
        by words alone, two and found by meaning with meaning on; `kb_offered`: the trace),
        the setting `kb.inject` (off, in the schema and so in both settings panels and
        `ptyro config set`), protocol 1.62 (`KbStatusInfo.inject`, `.offered`), the trace in
        `ptyro kb`, the TUI's Library status and the web's status sheet. **Not built:** an
        offer by meaning alone; chats, commands, code and comments as pointers; telling
        words chosen by how rare they are; a per-agent or per-project switch of its own
        (`[agents.X] kb = false` and `[knowledge] enabled = false` already take one out);
        a trace that outlives the daemon. Tests: `kb::offer::tests` (core),
        `a_prompt_hook_carries_the_prompt_and_takes_context` over the real payload fixtures,
        `kb/offer/tests.rs`, the golden set's 72 prompts in `make kb-eval` (60 that must be
        offered their topic alone, 12 that must be offered nothing), `kb5.rs` with fake
        agents that run the hook and keep its answer as the real ones do (off as it comes;
        on, within the cap and opened by `recall_read`; never twice; the floor; the wall;
        private; Codex; the trace and its going on a forget; nothing offered is kept again;
        `kb = false` and `tools = false`), `web/test/library.mjs`. With the real agents
        (`make verify-kb ARGS=--offer-built`, one turn each, Claude Code 2.1.329 and Codex
        0.167.1): each ran ptyro's own hook as a session of a throwaway daemon, was offered
        the pointer, replied with its address and opened it; the hook as a process took 23
        to 28 ms. SPEC §8.3, §25 "As built", §25.9, §25.13 to §25.16; `docs/knowledge.md`.)*

**Later, each with its own decision** (SPEC §25.18): a model-written digest and a lint of notes
(R-KB-12; the owner allowed it for later); web pages, PDFs, issues and pull requests as sources;
OpenCode's sessions and tools; sub-agents' transcripts and tool results; code by meaning;
merging knowledge across machines; export. Of what is offered at a prompt (KB5):
offers by meaning alone, telling words chosen by how rare they are in `kb.db`, a trace kept across a daemon restart, and making it the default, which waits for
evidence from real use that it helps.

**Done when (milestone):** on Linux and macOS, with nothing set up beyond `ptyro setup`:
1. *(KB1)* A Claude session and a Codex session each finish a task. `C-q L` shows both in the
   history; a search by a word of the task finds each, and by a paraphrase with meaning on;
   `⏎` opens the transcript at the message and `r` resumes the session. A new session in the
   same profile, asked "how did we do X last time", calls `recall` with no permission prompt and
   answers from it; a session in another profile, asked the same, finds nothing. `ptyro kb
   forget` of one makes it unfindable, and its text is in no byte of `kb.db`. A session
   started with the form's Private switch on shows `◌`, can `recall`, and is in neither the
   history nor any search afterwards.
2. *(KB2)* An agent told "remember that we chose X because Y" writes a note; the file is in the
   notes folder; the next session's `recall` returns it first; the owner edits it in an editor
   and the change is found.
3. *(KB3)* `ptyro ingest ~/some/folder` reads it and says what it read; a heading of one of its
   documents, a comment in its code and a file name are each found from another project; a new
   project registered in ptyro is searchable without a command; `ptyro ingest --history` brings
   in last month's sessions.
4. *(KB4)* With `kb.shell = "commands"`, "that long ffmpeg line" is found by a word of it; with
   `"output"`, by a word it printed; with `"off"`, neither is stored.
5. The same from the web on a phone, and a search from one machine finds a session on another.

*(Where this stands, 2026-11-20. Steps 1 to 4 were walked by commands against a throwaway
daemon on macOS with the **fake** Claude and Codex, and every claim held: each session's task
found by a word of it and listed in the history; a new session of the same profile answered
by `recall` with no prompt and one of another profile told "nothing found"; `kb forget`
leaving no hit and no byte of the word in `kb.db`; a private session with `◌` that can
`recall` and is in neither the history nor a search; `remember` writing a file in the notes
folder that the next session's `recall` returns first and whose edit by hand is found; `ptyro
ingest` of a folder saying what it read, a heading, a comment and a file name found from
elsewhere, a project added and searchable with no command, `ingest --history` reading four
transcripts put in the agent's own folder; a command found by a word of it with `"commands"`
and not by what it printed, by what it printed with `"output"`, and neither with `"off"`.
**Not run, so the milestone stays open:** the same with the real agents in the TUI (`C-q L`,
`⏎`, `r`, the form's Private switch: end-to-end and TUI tests do these with fake agents; the
real agents were run only in `-p` and `exec` mode by `make verify-kb`, which showed the
tools, the transcripts and the prompt hook); a search by a paraphrase with the real model
(not on this machine; the golden set does it with a synthetic one); anything on Linux by
hand (CI runs the tests there); step 5 by hand (the web's end-to-end test and
`kb_machines.rs` stand for it). KB0 and KB0.3 were ticked 2026-12-18 (Claude's flags ran in an interactive session), KB1 stays unticked for the
first and the second; KB2 to KB5 are ticked because what they add was walked above and
is covered by their tests, with the same three runs still owed for the milestone.)*

---

## KB6 — Repositories, placement and the Library's lens (decided 2026-12-14 by the owner)

**Goal:** the knowledge base reads the repositories you work against, including ones you never
cloned. What it reads is held back until ptyro knows which profile it belongs to. And the Library
says at once what you are searching against: one profile's view (what that profile's agents see),
or everything. Five ideas come from orch (RESEARCH I1, read 2026-12-11), plus the owner's Library
request and a clone of a repository found there. SPEC §25.6.3, §25.6.6, §25.10.

**Decided by the owner (2026-12-14):**
- The Library is split by **profile**, the thing `kb.db` is walled by (§25.9), not by
  workspace: "I need to know what I'm searching against immediately". It opens on the profile
  of where you are, and one key widens it to everything.
- A git project is read **only on its default branch**, on by default. Local commits not yet
  pushed are fine; orch's "level with origin" is not taken.
- A project with no pin is **placed by the profiles' `match` rules**; one that matches none, or
  several, is **held** (not indexed) until you place it. Projects already indexed follow the
  same rule; "every profile" stays a choice you make.

- [x] **KB6.1 The Library's profile lens** (owner's request; built 2026-12-14, protocol 1.69,
  SPEC §25.10 "The lens") — M. A strip at the top of the
  Library, one tab per profile and `∗ everything`:
  `◆ personal-cl-claude  default  commandlink  ∗ everything`. The current profile (the
  selected row's session, else its worktree's project's pin, else the workspace's profile)
  carries `◆` in its colour. Each tab says how much is new today. The panel's border takes
  the lens's profile colour. A profile's tab shows exactly what its agents may see (its items
  and those of no profile: the wall of §25.9, `KbScope`). `∗ everything` is you, with no wall,
  and there every row names its profile. Search, the history, Notes and Sources all follow
  the lens. **Searching every profile at once** (owner, 2026-12-14): `∗ everything` is one
  search over every profile's items, merged into one ranked list, each hit with its profile's
  label. While a search is typed, every tab of the strip shows how many hits that profile has
  (`default 12 · personal-cl-claude 3 · commandlink 0`), so one look says where the answers
  are and one key goes there (`KbHits.by_profile`: one search deeper than any list, its best
  300, so a tab's number is what that lens's list would show, `30+` for a full one; with no
  lens that one search is the list too). TUI: `[`/`]` step through the tabs, `p` picks from a
  list, `0` is everything, a click on a tab picks it; a narrow terminal keeps everything, the
  lens and `◆`. `◆` is one of this computer's profiles only (a linked machine's session or
  project falls through to `default`). Web: a row of buttons that scrolls on a phone, kept in
  the address (`#/library?as=work`, written with `replaceState` once the workspaces are in, so
  Back still leaves the Library); its `◆` follows the sidebar's tab (the web has no selected
  row), else the `main` workspace's profile.
  CLI: `--as PROFILE` on `recall`, `kb recent`, `kb notes` and `kb ls`, whose output's first
  line says what it searched. Protocol: `profile` on `KbRecent`, `KbNotes` and `KbRoots`
  (`KbSearch` has it); `KbStatus` counts per profile.
- [x] **KB6.2 A GitHub account as a source** (R-KB-15) — M.
  `ptyro ingest gh:OWNER [--only a,b | --except a,b] [--profile P]`. ptyro lists OWNER's
  repositories with `gh` under the profile's own `gh` login (`GH_CONFIG_DIR`, §10.10),
  skipping archived ones and forks. Each repository is cloned with `--depth 1` into
  `<data>/kb/repos/<owner>/<repo>` and read as a root of its own under the account's root. A
  repository is cloned again only when its default branch's head moved, and the account is
  listed again every `kb.github_every` (6 h). A clone that writes nothing for 45 s is killed
  with its process group; three network failures in a row stop the pass. Each repository
  says which kind of failure it had (network, sign-in, access, stalled). A repository that is
  also a project of yours is read from your checkout, never twice. Sources shows the account
  with its repositories under it. The ingest form in the TUI and on the web gains "a GitHub
  account". Built 2026-12-14 (SPEC §25.6.6).
- [x] **KB6.3 Clone a repository as a project** (owner's request with KB6.2) — S.
  `ptyro project clone OWNER/REPO|URL [--into DIR] [-w WORKSPACE] [--pin PROFILE]`: a full
  clone under the profile's `gh` and git identity into `--into` (default:
  `projects.clone_into`, which when empty is the folder that holds most of your projects),
  registered as a project and pinned to the profile that listed it. The knowledge base then
  reads your checkout, and drops the shallow copy and its items. TUI: `c` on a repository in
  Sources, on a hit from one in the Library, and "+ clone a repository" in the new-project
  form. Web: Clone… in the same places, as a form with every option. Works for any
  repository, not only an imported account's. Built 2026-12-14 (SPEC §10.1a).
- [x] **KB6.4 Read a checkout only on its default branch** (R-KB-16) — S. `kb.default_branch_only`
  (on). A git root whose checkout is on another branch keeps what it last read on its default
  branch, and its row says why ("on feat/x: kept as of master, 2 h ago"). It is read again when
  it is back. A root that has never been read on its default branch reads its paths only.
- [x] **KB6.5 Placed, or held** (R-KB-17) — S. A root with no pin takes the profile that
  the profiles' `match` (§11) gives its remote and its path, as a session started there
  would. A root that no profile matches, or that several match, is `held`: its items stay
  out of every agent's search, and you see them in `∗ everything` marked held. Sources gets
  "Place them": one row for each remote owner and folder, each with a profile pick and
  "every profile". `ptyro kb place ROOT PROFILE|all` does the same from the CLI. A choice is
  stored on the root, so it outlives a re-read.
- [x] **KB6.6 Dated by the last commit** (R-KB-18) — S. In a git root, a file's item is dated
  by its last commit (one `git log --name-only` pass per read), and an uncommitted change by
  the file's own time. `since:` and `before:` then find documents and code, and the history
  lists a file on the day it changed, not the day it was read.
- [x] **KB6.7 A removal that waits** (R-KB-19) — S. A pass that would delete more than 50 items
  of a root, and more than a quarter of it, keeps them, and the root says "waiting to remove
  N: confirm". `ptyro kb sync ROOT --confirm-removal`, `p` on the root in Sources, and a
  button on the web confirm it. A root whose folder is gone is still `missing`, as before.

**Done when (milestone):** in the TUI, the web and the CLI: the Library opens on the profile
of the place you are in, marked, and one key shows another profile's view or everything; a
search under a profile finds what that profile's agent finds and nothing else.
`ptyro ingest gh:OWNER` lists, clones and reads an account's repositories, and one of them is
cloned as a project in one step and then read from that checkout alone. A project on a
feature branch keeps its default branch's text. An unpinned project that no profile matches
is held until it is placed. `since:7d` finds a document changed this week. Deleting most of
a project's files waits for a confirmation.
