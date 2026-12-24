<img src="docs/logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# ptyro — Roadmap

This file is the source of truth for **what does not exist yet**. The design behind every item is in
`SPEC.md` (section references like §5.6 point there). When a task ships, tick it here, make sure
`SPEC.md` reflects reality, and make sure `README.md` tells users how to use it.

**Finished and removed milestones are in [`docs/roadmap-archive.md`](docs/roadmap-archive.md)**, word
for word and under the same ids: an id you can't find here is there. When a milestone is finished,
move its text there and leave its line in the index below.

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

## Milestones

The archive has each milestone's text. "Open" links to the tasks that are still in this file.

| ID | Milestone | State | Date | Text |
|---|---|---|---|---|
| **M0** | Foundations & spikes | done; M0.2's look in real terminals open | 2026-10-20 | [archive](docs/roadmap-archive.md#m0) |
| **M1** | One session, rock solid | done | 2026-10-20 | [archive](docs/roadmap-archive.md#m1) |
| **M2** | Multiplexer core | done | 2026-10-20 | [archive](docs/roadmap-archive.md#m2) |
| **M3** | Projects, workspaces & worktrees | done; extras removed 2026-11-17 | 2026-10-20 | [archive](docs/roadmap-archive.md#m3) |
| **M4** | Agent intelligence | done | 2026-10-20 | [archive](docs/roadmap-archive.md#m4) |
| **M5** | Scriptable control plane | done | 2026-10-20 | [archive](docs/roadmap-archive.md#m5) |
| **M6** | Review & ship | removed, except starting from an issue or a PR | 2026-11-17 | [archive](docs/roadmap-archive.md#m6) |
| **M7** | Orchestration | removed, except checkpoints | 2026-11-17 | [archive](docs/roadmap-archive.md#m7) |
| **M8** | Hardening | done; the 7-day soak is owed | 2026-10-21 | [archive](docs/roadmap-archive.md#m8) |
| **M9** | Remote | done | 2026-10-21 | [archive](docs/roadmap-archive.md#m9) |
| **M10** | Structured sessions | removed | 2026-12-08 | [archive](docs/roadmap-archive.md#m10) |
| **M11** | Change sets (multi-repo) | removed | 2026-11-17 | [archive](docs/roadmap-archive.md#m11) |
| **H1** | Hardening from the full code review | done | 2026-10-21 | [archive](docs/roadmap-archive.md#h1) |
| **UX1** | Out of the box | done | 2026-10-23 | [archive](docs/roadmap-archive.md#ux1) |
| **WEB1** | Web parity (and ACC1) | done | 2026-10-24 | [archive](docs/roadmap-archive.md#web1) |
| **CFG1** | One configuration panel | done | 2026-10-24 | [archive](docs/roadmap-archive.md#cfg1) |
| **NOTE1** | The scratchpad | removed | 2026-11-17 | [archive](docs/roadmap-archive.md#note1) |
| **UX2** | Found in use | done | 2026-10-26 | [archive](docs/roadmap-archive.md#ux2) |
| **UX3** | Daily flow | done | 2026-11-18 | [archive](docs/roadmap-archive.md#ux3) |
| **UX4** | Sidebar filter, quick shell stays | done | 2026-10-30 | [archive](docs/roadmap-archive.md#ux4) |
| **TS1** | Tailscale's certificate | TS1.1 done; TS1.2 open | 2026-10-28 | [archive](docs/roadmap-archive.md#ts1), [open](#open-work) |
| **UX4** | Which model | UX4.1 done; UX4.2 to UX4.4 open | 2026-10-30 | [archive](docs/roadmap-archive.md#ux4-model), [open](#open-work) |
| **H2** | Second hardening review | done; H2.6 open, H2.5 and H2.8 parked | 2026-12-18 | [archive](docs/roadmap-archive.md#h2), [open](#open-work) |
| **MM1** | Many machines | done; MM1.D's machine scope is the owner's to decide | 2026-12-18 | [archive](docs/roadmap-archive.md#mm1) |
| **WEB2** | Real typing on the web | done | 2026-11-19 | [archive](docs/roadmap-archive.md#web2) |
| **AGY** | Antigravity, first class | done | 2026-12-08 | [archive](docs/roadmap-archive.md#agy) |
| **CHAT** | Chat | removed | 2026-12-08 | [archive](docs/roadmap-archive.md#chat) |
| **WIN** | Windows and PowerShell | pwsh and WSL2 done; native Windows removed 2026-11-18 | 2026-12-18 | [archive](docs/roadmap-archive.md#win) |
| **SH** | Shells | built; SH.0's terminal matrix open | 2026-11-04 | [archive](docs/roadmap-archive.md#sh), [open](#open-work) |
| **BOOT** | Bootstrap: agents, tools and updates | built; hand checks owed | 2026-11-11 | [archive](docs/roadmap-archive.md#boot) |
| **CF** | Creating shows every option | CF1 done; CF2 open | 2026-11-09 | [archive](docs/roadmap-archive.md#cf), [open](#open-work) |
| **HOME** | Home: everything, ranked | done | 2026-12-18 | [archive](docs/roadmap-archive.md#home) |
| **HOME2** | Home Mission Control | done | 2026-12-10 | [archive](docs/roadmap-archive.md#home2) |
| **TABS** | Machine and profile tabs | done | 2026-11-25 | [archive](docs/roadmap-archive.md#tabs) |
| **ASB** | An agent's scrollback | done | 2026-12-11 | [archive](docs/roadmap-archive.md#asb) |
| **KB** | Knowledge base | built; KB1 open for its hand runs | 2026-11-20 | [archive](docs/roadmap-archive.md#kb), [open](#open-work) |
| **KB6** | Repositories, placement and the Library's lens | done | 2026-12-14 | [archive](docs/roadmap-archive.md#kb6) |

## Hand checks owed

What the milestones left for a person, or for a machine this work never had. Gathered 2026-12-23. The
owner closed the phones, push, Tailscale and "a real turn per adapter" (H2.9), the two-account check
(M0.10) and Home's (HOME.7) on 2026-12-18 as covered by everyday use, so they aren't here.

- **Real terminals** (M0.2, M1, M8.6, SH.0, CFG1): fill the outer-terminal grid in `docs/compat.md`
  (Ghostty, kitty, WezTerm, Alacritty, iTerm2, Terminal.app, inside tmux; Linux and macOS), run
  `make verify-shells` in each, and open the settings panel there.
- **Soak** (M8): `make soak DURATION=7d`.
- **Profiles** (M3): a real `git push` with each profile's own SSH key.
- **OpenCode** (M4, UX4.2): its adapter against a real install.
- **Codex's app-server** (M4.19): the spike again, now that Codex is signed in: do approvals reach every
  client, and do injected turns render in the TUI?
- **macOS** (M4, M5): a desktop notification, and the launchd service (`ptyro daemon install-service`).
- **Setup on a real computer** (M5): the accounts part of `ptyro setup` (once `ptyro init`), and
  imported configuration from real projects that use those tools.
- **GitHub** (M6): `--issue` and `--pr` on `ptyro new` and `ptyro wt new` with the real `gh`.
- **Reverse proxy** (M9): `ptyro serve` behind a real one.
- **Android** (TS1.1): the web app over Tailscale with its Let's Encrypt certificate.
- **Machines** (MM1.A, MM1.B, KB1.12): two real laptops and a phone, one laptop asleep; from the Library, go to a
  hit's session on the other one.
- **Antigravity** (AGY1): a real `agy` inside the TUI on Linux.
- **WSL** (WIN0.1, WIN1): what the PC's sleep and hibernation do to a held distro and its agents;
  `pwsh.exe` started from a ptyro session in WSL, whose directory should read as `/mnt/c/…`
  (`/win/c/…` with `[automount] root = /win/` in `/etc/wsl.conf`), and a `\\wsl.localhost\<distro>\home\…`
  one as `/home/…`.
- **macOS** (M3): watching a repository's files (FSEvents), and new worktrees as APFS clones.
- **Fresh machines** (BOOT): H1, H5 to H10, as written under [BOOT](docs/roadmap-archive.md#boot); and an open
  TUI restarting onto a new binary (BOOT10).
- **Knowledge base** (KB1, KB0.2, KB3, KB4.1): "Done when" step 1 with the real Claude and Codex inside the TUI;
  `make kb-eval-real` with the real model; all of it on Linux; step 5 by hand (a phone, a second
  machine); what a rewind in Claude and a compaction in Codex leave in a transcript; a backfill of a
  month of real sessions; commands from fish, pwsh and bash 4.4 or later.

## Owner decisions

- **MM1.D:** a machine link has `full` scope, so any linked machine can revoke the others or make
  codes. A machine scope without `DevicePair`/`DeviceRevoke`? (Asked 2026-12-18.)
- **M4.18:** deliver prompts over Claude's messaging socket, which is undocumented? They stay on the
  PTY until there is an answer or a documented interface.
- **H2.2:** notarize the macOS binaries (needs an Apple developer account)?

## Small things left undone

Each was written down as "not done" in a finished task, and still holds.

- **WEB1.9:** `remote.web_on` in the TUI shows no QR code; it names `ptyro pair` as the next step.
- **H2.4:** the `hostjson` fuzz target mirrors the shape of `settings_op` instead of driving the real
  parser (`crates/ptyro-testkit/src/fuzz.rs`).
- **H2.2:** `x86_64-apple-darwin` is checked at release time only, not in CI, and `make brew-check`
  runs on macOS only.
- **WIN13:** two flakes never reproduced: `boot2 the_checklist_comes_back_…` (macOS) and `shells
  long_commands_and_watches_say_so` (WSL).

## Open work

Each task is as written in its milestone; the rest of the milestone is in the archive.

### M0 — Foundations & spikes ([the rest](docs/roadmap-archive.md#m0))

- [~] **M0.2 (spike)** *PTY → alacritty_terminal → ratatui* pipeline: spawn `claude` in a
      `pty-process` PTY, feed `alacritty_terminal`, paint a ratatui pane, forward keys via
      `terminput`. Evaluate: rendering fidelity (Claude, nvim, htop), resize/reflow, kitty keyboard
      (Shift+Enter in Claude), synchronized output, latency feel. Record findings in SPEC §20. **M**
      *[~] 2026-10-20:* the spike worked headless on Linux with Claude, Codex, Gemini, vim
      and htop (docs/compat.md), and with its own TUI dogfooded inside the emulator; findings are in
      SPEC §5.6 and §20.5. **Left:** a human checks how it feels in real terminals
      (now with the real product: `make try CMD=claude`), plus macOS.

### TS1 — Tailscale's certificate ([the rest](docs/roadmap-archive.md#ts1))

- [ ] **TS1.2 More ways to a certificate nobody installs** — L. Ideas from the same brainstorm:
  ACME with DNS-01 for people with their own domain (Cloudflare first), a name-constrained CA so
  installing ours is safe to ask for, and a guided `/setup` page that detects when trust worked.
  A ptyro-run name service (`<ip>.<id>.ptyro.link` with a real certificate) is the only way to a
  LAN certificate with no Tailscale and no domain, and means running a service: the owner decides.

### UX4 — Which model ([the rest](docs/roadmap-archive.md#ux4-model))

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
  Wrap it as `make spike-model` (a script under `scripts/`); keep the fixtures
  under `crates/ptyro-agents/tests/fixtures/`. *Done when:* each agent has a verified source or
  a recorded "none", and `Signal::Model` comes from it with a fixture test (then UX4.3).
- [ ] **UX4.3 Gemini's and OpenCode's model in the header** — S. *(OpenCode's only: see UX4.2.)* After UX4.2: their adapters
  return `Signal::Model` from the verified source (OpenCode's from the SSE it already follows).
  The display code is done.
- [ ] **UX4.4 Remember the model across a daemon restart** — S. Dormant sessions show none
  today. Store it (metadata, a `session` column) once someone misses it; `SessionRecord` and a
  migration, `DormantSpec.model`.

### H2 — Second hardening review ([the rest](docs/roadmap-archive.md#h2))

- [ ] **H2.5 Profile isolation is not a boundary.** `HOME` is shared, so a profile with no
  `git.ssh_key` still reaches the default Keychain credential helper, `~/.ssh` keys, `~/.aws` and
  the client's `SSH_AUTH_SOCK`. Isolation removes credential-shaped *variables* (many more now),
  not files. Decide (a managed `HOME`? an empty `GIT_CONFIG_GLOBAL` and no agent socket by
  default?) or say so loudly in the profile docs. Related: finish M0.10.
  **Parked 2026-12-18 (owner).**
- [ ] **H2.6 The local CA is trusted for every site.** It has no name constraints, because adding
  them would break phones that already trust it. Documented, with a rotation recipe
  (docs/remote.md); a constrained CA with an explicit migration is the fix.
- [ ] **H2.8 Accessibility.** The web terminal is a canvas with no text view for a screen reader
  (a "text view" mode, like the chat view, would do); the TUI has `NO_COLOR` and a
  high-contrast theme and nothing else. SPEC doesn't say whether this is a goal.
  **Parked 2026-12-18 (owner).**

### SH — Shells ([the rest](docs/roadmap-archive.md#sh))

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

### CF — Creating shows every option ([the rest](docs/roadmap-archive.md#cf))

- [ ] **CF2 Agent arguments for a new worktree's agent** **S**. `ptyro new --new-wt -a claude
  -- <args>` has no counterpart in `WorktreeSpec`, so neither the TUI nor the web can offer
  extra agent arguments for a new worktree (the web offers them for an existing one). Add
  `argv` to `WorktreeSpec`, then the field to both forms.

### KB — Knowledge base ([the rest](docs/roadmap-archive.md#kb))

- [ ] **KB1 A memory that fills itself** (R-KB-01, 02, 03, 05, 09, 10, 11) — the core: agent
      sessions are ingested as they happen, and found by you and by your agents. **L**
      *(Every task KB1.1 to KB1.14 below is built and ticked. This box is open for two
      runs nobody made: step 1 of the milestone's "Done when" with the real Claude and
      Codex inside the TUI (the tests do it with fake agents; the real ones were run in
      `-p` and `exec` mode only), and KB1.6's golden set with the real embedding model.)*
      KB1.1 to KB1.14 are in the archive.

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
