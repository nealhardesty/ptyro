<p align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/logos/ptyro-logo-on-white.png">
    <img src="docs/logos/ptyro-logo.png" alt="ptyro" width="480">
  </picture>
</p>

# ptyro

**A terminal-native home for your coding agents.**

**[Website](https://nealhardesty.github.io/ptyro/web/)** · [How it works](https://nealhardesty.github.io/ptyro/web/#tour) · [How it compares](https://nealhardesty.github.io/ptyro/web/#compare) · [Install](#install) · [Releases](https://github.com/nealhardesty/ptyro/releases)

ptyro runs Claude Code, Codex, Antigravity and OpenCode side by side, each in its own git
worktree, inside the terminal you already use. A background daemon owns every session, so you
can detach, close the terminal or lose SSH, and the agents keep working. ptyro knows which agent
is working, which is blocked on a permission prompt and which is done, and one key takes you to
the one that needs you.

## What you get

- **Sessions that survive.** Detach and reattach to the exact screen; a crash or reboot brings
  agents back, ready to resume the same conversation.
- **One worktree per task.** A new branch and checkout, `.env` copied, setup script run, agent
  started. Removing a worktree refuses to lose unpushed work.
- **Real agent status.** Working, blocked, idle or done, from the agents' own hooks, not screen
  scraping. The sidebar and notifications tell you who needs you.
- **Work and personal, never crossed.** Profiles keep accounts, git author, SSH keys and secrets
  apart, per repository.
- **Your phone.** A web app shows every agent and answers its permission prompts.
- **Scriptable.** Every action is a command, most with `--json`.

## Status

Pre-1.0 (version 0.0.x), public for early testing. Every
feature milestone (M1–M10) is built and covered by tests, most of them against scripted fake
agents. Day-to-day use so far is mainly Claude Code on Linux. Some features have not been run
against the real thing yet: the phone app on a real phone and macOS by hand. [`docs/compat.md`](docs/compat.md) records what has
been tried, and [`ROADMAP.md`](ROADMAP.md) what's next. Bug reports are very welcome.

ptyro is an independent project. It is not affiliated with or endorsed by Anthropic, OpenAI,
Google, or any other tool named here; their names and trademarks belong to their owners.

## Requirements

- **Linux, macOS or WSL2.** On WSL2 nothing needs setting up: WSL normally stops a distro
  about 15 seconds after its last terminal closes, so ptyro's daemon keeps WSL running while it
  runs, and your agents keep working with every terminal closed. `ptyro daemon stop` lets WSL
  stop; `[daemon] hold_wsl = false` (Settings → daemon) turns that off. On Windows, ptyro runs
  inside WSL2 ([below](#windows)).
- **Rust 1.99 or later** to build. A checkout pins 1.99.1 in `rust-toolchain.toml`, and
  [rustup](https://rustup.rs) fetches it for you. No Rust yet? In a checkout, `make rust-install`
  installs rustup and the pinned toolchain on Linux and macOS (and inside WSL2). It needs a C
  compiler, which it checks for but never installs (without make, run `sh scripts/rust-install.sh`).
- **git 2.40 or later**, and **GNU make** for building from a checkout.
- **At least one agent CLI:** [Claude Code](https://code.claude.com) (the best supported),
  [Codex CLI](https://github.com/openai/codex), or [OpenCode](https://opencode.ai). Any other
  program runs too, with less status detail.
  `ptyro setup` installs them for you ([below](#agents-and-tools-ptyro-setup)), each its
  vendor's recommended way for your platform, from a table checked against each vendor's
  documentation (SPEC §24.1).
- **A modern terminal:** Ghostty, kitty, WezTerm, Alacritty, iTerm2, foot… Inside tmux works too.
- **Optional:** the [GitHub CLI](https://cli.github.com) (`gh`) to start work from an issue;
  [Tailscale](https://tailscale.com) for the phone app.

## Install

```bash
git clone https://github.com/nealhardesty/ptyro.git && cd ptyro
make install            # builds and installs ~/.cargo/bin/ptyro
make daemon-upgrade     # the same, then moves a running daemon onto it (sessions keep running)
```

Or, without a checkout, the latest prebuilt release (Linux and macOS, x86_64 and aarch64):

```bash
curl -fsSL https://github.com/nealhardesty/ptyro/releases/latest/download/install.sh | sh
```

It downloads the tarball for your machine, checks it against the release's `SHA256SUMS` (and its
signed build provenance when you have `gh`), and installs `~/.local/bin/ptyro` (`PTYRO_VERSION`,
`PTYRO_PREFIX` choose another). Every release carries the script, so this URL is always the newest
one. Options go after `sh -s --`:

```bash
curl -fsSL https://github.com/nealhardesty/ptyro/releases/latest/download/install.sh | sh -s -- --uninstall --dry-run
curl -fsSL https://github.com/nealhardesty/ptyro/releases/latest/download/install.sh | sh -s -- --uninstall
curl -fsSL https://github.com/nealhardesty/ptyro/releases/latest/download/install.sh | sh -s -- --help
```

`--uninstall` hands over to `ptyro uninstall` (see [Removing ptyro](#removing-ptyro) below), and
anything after it goes along too (`--dry-run`, `--yes`). If the installed binary
won't run, the script removes just what it installed. Or build it yourself:

```bash
cargo install --locked --git https://github.com/nealhardesty/ptyro ptyro
```

Make sure `~/.local/bin` (or `~/.cargo/bin`) is on your `PATH`.

With Homebrew (macOS and Linux):

```bash
brew install nealhardesty/ptyro/ptyro
brew upgrade ptyro      # then `ptyro daemon upgrade` to move running sessions onto it
brew uninstall ptyro    # `ptyro uninstall` removes your data first and names this command
```

Each release updates the tap automatically.

**Downloading a tarball by hand** from the [releases page](https://github.com/nealhardesty/ptyro/releases/latest)?
Check it: `shasum -a 256 -c SHA256SUMS --ignore-missing`, and who built it:
`gh attestation verify ptyro-<version>-<target>.tar.gz --repo nealhardesty/ptyro`. Each release
also has its software bill of materials (`ptyro-<version>.cdx.json`, CycloneDX). The macOS
binaries aren't notarized, and a browser marks its downloads as quarantined, so Gatekeeper
refuses them: run `xattr -d com.apple.quarantine ptyro` once, or use the install script (curl
doesn't set the mark). Then let ptyro look around:

```bash
ptyro setup      # installs the coding agents and the tools they need, then your accounts and repositories
ptyro doctor     # checks agents, logins, hooks, terminal and tmux
```

**Upgrading** while agents run: `ptyro update ptyro` (below; `C-q ^` in the TUI) downloads the new
release, checks it, puts it in place and upgrades the daemon live; every session keeps running,
and every open TUI restarts into the new ptyro with its view kept. ptyro tells you once when a
release is out, with a desktop notification (`updates.notify`). Running the install
script again, then `ptyro daemon upgrade`, does the same by hand.

### Agents and tools: `ptyro setup`

A new machine needs only ptyro: `ptyro setup` installs the rest. It shows one checklist of the
coding agents (Claude Code, Codex, Antigravity, OpenCode) and the tools (git, the GitHub CLI, Node.js), with
what is already here.
Claude Code, Codex, Antigravity, git and the GitHub CLI are ticked unless you have them. Type the numbers to
tick or untick, then press Enter: each one installs with its output as it runs, ends ✓ or ✗ with
the fix, and one failure doesn't stop the rest. Then it logs you in to each one (below), and
asks about the rest: the accounts it found (as profiles), your prefix key, where worktrees go,
desktop notifications, the web app for your phone and the repositories to register. Your config
gets only what it lacks, shown before it is written.

```bash
ptyro setup                                   # the checklist
ptyro install opencode                        # one by name (codex, opencode, gh, node…), any time later
ptyro install opencode --dry-run              # what it would run, changing nothing
ptyro setup --yes --agents claude,codex --tools git,gh   # unattended: scripts, a fresh VM
ptyro login                                   # log in to each agent and gh that isn't yet
ptyro login --check                           # where each login stands, changing nothing
```

- **The vendors' own ways.** Each install command is the vendor's recommended one for your
  platform (Claude Code's, Codex's and OpenCode's installers, apt,
  dnf or Homebrew for git and the GitHub CLI), from a table checked against
  their documentation (SPEC §24.1). Nothing is guessed.
- **Prerequisites come along.** Ticking an agent that needs Node.js ticks Node.js. Without a package
  manager that has it, ptyro puts nodejs.org's build, checked
  against its published checksums, in a folder of its own (`~/.local/share/ptyro-tools`), with no
  admin rights and no `sudo npm`. It then offers to add a line to your shell's rc file so new
  terminals find it; ptyro's own sessions find it
  already. `ptyro uninstall` leaves that folder alone, and on PATH: the tools are yours.
- **Admin rights only after asking, once.** apt and dnf need them: sudo asks for your password
  once, in your terminal, before the first of them. ptyro never sees the password. `--yes` asks nothing:
  a step that would need a password is skipped and its command printed for you to run.
- **No daemon needed**, so it works on a machine where ptyro has never run.
- **On the web, too.** The web app has the same checklist under Settings → Agents and tools (and
  More → Set up ptyro): Agents, Tools and Already here, each with the same line as the TUI's.
  Tick what you want and tap Install: it runs on the computer, with its output on the page. While
  no agent is installed, the Sessions tab shows a banner that opens it ("Not now" hides it on that
  device). Steps that need admin rights never run from the web, where a password would go over
  the network: the page shows the command to run on the computer (with Copy),
  and the TUI's way (`Ctrl-Q U`) or `ptyro setup`, which ask for the password there; the button
  counts only what will run from the page, and the result says what was left for the computer.
- **One install at a time on a machine**, whoever starts it: a second `ptyro install`, `ptyro
  setup`, TUI checklist or web install while one runs says "setup is already running (from …)"
  before you choose anything, and installs nothing. A web page opened while one is going (from another device, or before a
  reload) says so and shows its progress; one that was away while it ended says so too.
- **In the TUI, it's the first thing you see.** The first `ptyro` on a new machine opens with the
  same checklist at the top of the first-run screen: Agents, Tools and Already here, each with a
  line saying what it is, how it installs and whether it asks for admin rights or a login.
  Something ticked for another says so ("ticked because OpenCode needs it"). `Space` ticks,
  `j`/`k` move, `⏎` installs what's ticked (and keeps the rest of the first run's choices), `s`
  is "not now". The install runs in a split: its live output, sudo's password prompt, then each
  login and the line about profiles, exactly as `ptyro setup` does in a terminal. Any time later,
  `Ctrl-Q U` (or `app.setup` in the palette) opens the checklist again on its own, the health
  badge's fixes (`Ctrl-Q M`) open it for a missing agent or git, and the palette's `first.run`
  opens the whole first-run screen again.
  `app.install` installs one by name.

- **Logins, one account each.** After installing, setup logs you in to each agent and the GitHub
  CLI it installed, one after another, through the tool's own sign-in: a page in your browser,
  or a link and a code to enter, right there in your terminal (Ctrl+C skips one). ptyro never
  sees a credential: whether it worked is the tool's own status command saying so (`claude auth
  status`, `codex login status`, `agy usage --json`, `gh auth status`). OpenCode names no
  such command, so it signs in when it starts; `ptyro login opencode` starts it now. Later,
  `ptyro login` does the same for anything not logged in (`ptyro login gh` for one). In the TUI
  it's `app.login`; on the web, Settings → Agents and
  tools (or More → Set up ptyro) → Log in, which runs the sign-in in a session and shows its link and code there. With `--yes`,
  setup only says which aren't logged in.
- **Installed another way? Move it, or keep it.** An agent you installed with npm or Homebrew
  (Codex through `npm install -g @openai/codex`, say) shows in the checklist as "installed
  with npm · move to the recommended installer?". Tick it (or `ptyro install codex`, which asks
  first; unattended, `ptyro install codex --yes --move`) and ptyro moves it: it installs the vendor's recommended way first, checks the new one answers
  `--version`, and only then removes the old copy with that tool's own uninstall (`npm uninstall
  -g` in the prefix the old copy is in). Your settings and logins (`~/.codex`, `~/.claude`…) live in your home,
  where neither installer looks, so they stay: you're still logged in afterwards. If the new
  install fails, the old one stays as it was; if removing the old one fails, ptyro says the
  command that finishes it; and if the old copy would still run first on your `PATH`, it says
  so, with the fix. `--yes` alone never moves anything (`--move` opts in, on `ptyro setup` too). Rather keep it as it is? Answer `k` when `ptyro install` asks, press `K` on
  its row in the TUI's checklist, or tap Keep on the web: it's added to `updates.keep_installer`
  (Settings → Updates), it updates the way it's installed, and the move isn't offered again. A
  move whose old copy only an administrator can remove (a system npm prefix) runs from a terminal
  or the TUI; the web shows the command. `ptyro doctor`, the health badge and the web's Health
  page offer the move too.
- **Something missing? It says so, with the fix.** Anything that finds no agent, or an agent
  or tool that isn't installed (a session of an agent you don't have, `ptyro
  doctor`, the health badge, an issue to start from without `gh`), offers setup rather than a command to
  copy: in a terminal, `ptyro setup` or `ptyro install codex`; in the TUI, `Ctrl-Q u` on its
  message opens the checklist with it ticked; on the web, a Set up button does the same.
- **More accounts are profiles.** Setup logs in one account each. For a second (work and
  personal), make a profile and log it in: `ptyro profile new work`, then
  `ptyro profile login work claude`. Each profile keeps its own logins. Antigravity is the
  exception: it keeps one account per user (nothing moves its `~/.gemini`), shared by every
  profile.

### Keeping your agents, and ptyro, up to date: `ptyro update`

ptyro looks for newer versions of your agents (Claude Code, Codex, Antigravity, OpenCode), and of ptyro itself, once a day, in the background, and tells you when one is out: once per new version when
`ptyro` starts ("Codex 0.170.0 is out (you have 0.162.1)": press `Ctrl-Q u` while the note shows,
or use the palette's `app.update`), in the health badge (`Ctrl-Q M`), on the web app's Health
page, and in `ptyro doctor`, which always looks afresh. Each says what the update runs. Nothing
is ever updated without you. The TUI shows the agents of the computer its daemon runs on (with a remote one,
that computer's, named), since those are what your
sessions run; `ptyro doctor` on a computer covers that computer's own.

```bash
ptyro update              # update every agent that has a newer version (it shows each command and asks)
ptyro update codex        # just one
ptyro update ptyro        # ptyro itself (and the machines linked here that are behind)
ptyro update --check      # only look now, and say what's out of date
ptyro machine update      # just the linked machines behind this one, each updating itself
```

- **ptyro itself.** Its newer release is downloaded only once you say yes, checked against the
  release's `SHA256SUMS` (and its signed provenance when the GitHub CLI is installed), exactly as
  the install scripts do, and put in place of the old binary; the old one is kept until the new
  one runs, and put back if it doesn't. A download that fails its checksum is refused, and
  nothing is replaced. Then the daemon is upgraded live: every session keeps running. Installed with Homebrew, it runs `brew upgrade ptyro`; installed another way
  (cargo, a system package, Nix or Guix), ptyro says how to update it and never replaces it. In a folder only
  an administrator can write (`/usr/local/bin`), `ptyro update ptyro` in a terminal asks for your
  password (sudo); the web app shows the command to run there instead.
- **Everything at once.** After the update every open TUI restarts into the new ptyro by itself,
  once it's idle (not while a dialog is open), keeping its panes and selection.
  The machines linked here (`ptyro machine`) on an older ptyro are offered in the same question;
  each updates itself, with the same checks, and its link comes back by itself (`--here`: only
  this machine). One left behind is brought up later with `ptyro machine update`, the TUI's row
  menu, or the web's machine menu.
- **Each the way it was installed.** The update is the vendor's own (`claude update`, Codex's
  installer again), or for an agent you installed with npm or Homebrew, that tool's
  (`npm install -g @openai/codex@latest`), with the move to the vendor's installer offered beside
  it (above); `ptyro update` itself never moves anything. git, the GitHub CLI and Node.js stay
  with their own updaters.
- **Sessions keep running.** An agent can be updated while sessions use it; ptyro names the
  sessions that keep the old version until you restart them.
- **In the TUI and on the web, too.** In the TUI, `Enter` on the badge's finding (or the
  palette's `app.update`) runs `ptyro update` in a split, where the daemon is. On the web, Health →
  the finding → Update shows what it runs, then runs it on the computer with its progress on the
  setup page (an update refused because the agent is running offers "Try again" there); ptyro's
  own "Update ptyro" opens its progress in a session, and the page reconnects once the daemon has
  upgraded; "Look for newer versions now" looks at once.
- **Quiet offline.** A look that can't reach the internet says nothing and tries again the next
  day; it never slows `ptyro` down (start-up never touches the network: it asks the daemon, which
  answers from what the last look remembered, in `versions.json` in ptyro's state folder).
- **Your choice.** Settings → Updates (TUI and web): `updates.check = "off"` stops the looking,
  and `updates.ignore` skips an agent (`"codex"`, or `"ptyro"`) or one version of it
  (`"codex@0.170.0"`):

  ```toml
  [updates]
  check = "daily"            # or "off"
  ignore = ["codex@0.170.0"]
  keep_installer = ["codex"] # keep these the way you installed them: no move offered
  ```

### Removing ptyro

`ptyro uninstall` (or the install script's `--uninstall`) shows what it keeps on your machine (sessions, worktrees
with any uncommitted work flagged, its directories, the login service, shell-rc
lines, the binary), asks, and removes it. Your repositories,
their branches and `.ptyro.toml` stay. See [`docs/uninstall.md`](docs/uninstall.md).

### Windows

On Windows, ptyro runs inside WSL2: open your WSL terminal (`wsl --install` gives you one) and
install it there with the Linux line above. Everything works from inside WSL: links and folders
open in Windows (your browser, Explorer, VS Code through Remote-WSL), notifications are Windows
toasts, and the daemon keeps WSL running while your agents work (see Requirements).

**Moving from the native Windows ptyro** (`ptyro.exe`, removed on 2026-11-18): in PowerShell, run
your old `ptyro.exe uninstall` first; it removes the logon task, the `ptyro:` link handler and its
files. If it won't run, delete `ptyro.exe`, `ptyrow.exe`, `conpty.dll` and `OpenConsole.exe`
from `%LOCALAPPDATA%\Programs\ptyro\bin` (or wherever `PTYRO_PREFIX` put them). Then install
ptyro inside WSL2 and run `ptyro` there. An old `ptyro.exe update` finds no Windows download in
new releases.

## Quick start

**1. Open ptyro in a repository.**

```bash
cd ~/dev/myrepo
ptyro                   # open the TUI (a shell session to start with)
```

The very first time, with no config yet, ptyro shows what it found as a list to tick: the agents
and tools to install (the setup checklist, [above](#agents-and-tools-ptyro-setup)), the accounts
in your shell setup and your repositories, and writes the config from that.

After that, a bare `ptyro` opens on **home** (`Ctrl-Q H` brings it back, Esc puts it away):

```
 Home  2 need you · 2 left hanging · 1 working · away 2h10m: 3 finished, 1 failed

 NEEDS YOU  2
 ▸ ptyro     ··▃█··▁  answer     wants permission: Bash: cargo run -- migrate   fix-kb-lock · 14m
   walrus    ······▂  review     finished: Added retry to the uploader         retry-upload · 1h
 LEFT HANGING  2
   blog      ▁▃······  it asked   Publish as draft, or wait for the images?                     9d
   dotfiles           commit     2 files not committed (+84 −12), nothing running  main · ● 2 · 3d
 WORKING  1
   api       ·····▂█  working    Bash: cargo test (turn 6)                        flaky-test · 3m
 QUIET  1
   infra              left off   rotate the tailscale cert                                      3w

 work/claude 5h 62% ↻2h10m · 7d 31% ↻3d   work/codex ?
```

- **Mission Control by default (`[home] layout = "missions"`), classic view one key away (`V`).**
  Every active, blocked, reviewing, or hanging agent gets its own **Mission Card** showing its
  project, workspace, worktree/branch, agent/model, context %, diffstat, living goal, native step
  checklist, running subagents, and warnings (cross-worktree file collisions, spin/error loops,
  risky commands), with quiet projects as compact rows below.
- **Adaptive Master-Detail Mission Dossier & Activity X-Ray.** Wide terminals (`>=108` cols) and
  desktop browsers (`>=960px`) show the live **Mission Dossier** beside the list (narrow terminals
  and phones unfold it inline). Its **Activity X-Ray** (`[` / `]` to filter `All / Commands / Files /
  Attention`) reads the live transcript tail—including merged sibling subagent transcripts tagged
  `[sub:...]`—and shows actual commands and file edits, never glossed descriptions.
- **Inline triage without leaving Home.** Press `y`/`Y`/`d` (or tap Allow / Always / Deny on the
  web) to answer a blocked agent directly from Home, `i` to send a quick-steer message, `S` to
  refresh its clean-room **Living Mission Brief** (strictly per-profile, zero-tool fast model,
  automatic on substantive turns/blocks/return with a 5h quota guard, never on `private` sessions;
  configured in Settings → Home).
- **Read-only Fleet Overwatch.** Press `W` (`ptyro home --standup`) for a Return-from-Away
  Executive Standup, `f` (`ptyro ask "what broke the auth tests?"`) to query one profile's active
  fleet and knowledge base, or `v` (`ptyro home <session> --second-opinion`) for a cross-vendor
  code review over the session's bounded git diff.
- **It remembers.** A project with nothing running still says where it was left off, from the
  knowledge base (what `ptyro recall` searches): the sessions don't have to exist any more.
- **`⏎` goes there**: the session, the worktree's quick terminal, or what was kept of a
  session that is gone. **`→` unfolds** a project's trail (or opens the inline Dossier on narrow
  screens); **`n`** starts a task, **`c`** continues where it was left off, **`p`** peeks, **`x`**
  puts a hanging item away until it changes (**`u`** brings everything back), **`a`** adds a
  repository.
- **Every profile's usage is under it**: each window, how full, when it resets, and `full
  ~15m` when one is on pace to run out early. A usage limit shows as `limit` under Working,
  with when it lifts: it isn't yours to answer.
- **Say what is next yourself**: `ptyro kb note --project blog --tag next "publish once the
  images are in"` (an agent can, with its `remember` tool), and that is the project's next.
- `ptyro home` prints the same (`ptyro home <session>` opens its Mission Dossier + Activity X-Ray,
  `ptyro home blog` unfolds a project's trail, `--projects` for classic grouping, `--json` for
  scripts), and the web app has full parity on its **Home** tab.
- Rather land in your panes? Settings → Interface → **Open on home**, or
  `ptyro config set ui.home_at_start false`.

The repository you're in becomes a **project** by itself, so it shows in the sidebar ready for
worktrees. The status bar says so, and `Ctrl-Q u` undoes it (it then stays out until you add
it). `Ctrl-Q P` adds another repository; `[discover] auto_register = false` turns this off.

Every key starts with the **prefix**, `Ctrl-Q` (or `Ctrl-Space`). Pause after it and a menu of
the next keys appears; `Ctrl-Q ?` lists them all. The
status bar says what you'd do next with what's selected (`C-q p answer it`).

**2. Detach and come back.** Press `Ctrl-Q d`. Everything keeps running in the daemon. Run
`ptyro` again and you're back on the same screen. To stop ptyro altogether, press `Ctrl-Q
Ctrl-D`: it lists what will stop and asks first. Agents that can resume hibernate and come back
dormant next time; shells and other programs end. From a shell, `ptyro daemon stop --force`
does the same. Any `ptyro` command starts the daemon again; `ptyro daemon start` does only that,
in the background, and says its pid.

A test or script that wants its own throwaway ptyro sets `PTYRO_HOME` to an empty directory:
everything, socket included, lives there, even when it runs inside a ptyro session.

**3. An agent on a task, in its own worktree.** Press `Ctrl-Q n`, type what it should do, and
press `⏎`: Claude starts on it in a fresh worktree, on its own branch, named after the task
(`fix-flaky-test`; the box shows the name before you press `⏎`, and Tab changes it). Or from
the shell:

```bash
ptyro "fix the flaky test in tests/api.rs"     # the same, then attach
ptyro new -d --agent claude --new-wt --prompt "fix the flaky test in tests/api.rs"   # detached
```

Every session and worktree has a **name** (its address: `ptyro send fix-flaky-test …`) and a
**title** (what people read, the task by default). `ptyro rename` and `ptyro wt rename` change
the name (a worktree keeps its branch and its directory), and with `--title` the title
(`--title ""` clears it); `ptyro project rename` renames a project.

**4. See who needs you.** The sidebar shows each session's status. `⚑` means it wants you.

```text
 WORKSPACE main [work]        │ ● claude · claude · [work] · ptyro/brisk-rook +42 −7 · :20001
 ▾ myrepo [work]              │ (Claude, full fidelity, in its own worktree)
   ▾ @root (main)             │
     1 • shell zsh            │
         last cargo test ✓ 41s│
   ▾ brisk-rook +42 −7 ↑1 ● 3 │
     2 ◉ claude ⚠ permission 3m
         wants Bash: npm i    │
         C-q p y/a/n          │
     3 ● codex 2m             │
         now Bash: cargo test │
 ptyro                main [work] 3 live · 1 working · 1 blocked  C-q ? help 14:02
```

Each row says what that session is doing: what a blocked agent wants and the keys that answer
it, the step an agent is on, its task and last reply, a shell's last command. `[ui]
sidebar_detail = "compact"` keeps one line per row.

- `Ctrl-Q a` jumps to the next session that needs you (blocked first).
- `Ctrl-Q p` peeks without switching: `y` allows a permission prompt, `n` denies, or type a
  reply.
- From the shell: `ptyro status`.
- `Ctrl-Q Ctrl-N` (`Ctrl-N` in the sidebar) is **quick new**: another of the agent this
  worktree last started (`claude`, `codex@work`…) right there, no questions (`ptyro new
  --again` from a shell, `+ claude` on the web). In a worktree that hasn't run one it starts the
  project's default agent, else the default agent: Claude unless you pick another under
  Configuration → Agents → Default agent (`[agents] default`).
- `Ctrl-Q !` starts a new shell in this worktree, full sized, every press. With no worktree
  around (an empty pane, a shell of SHELLS), it starts one in SHELLS instead.
- **SHELLS**, tmux's windows: numbered terminals that belong to the workspace, not a worktree.
  `Ctrl-Q Ctrl-C` (or `c` in the sidebar) starts one in the pane's directory, and `Alt-1`…`Alt-9`
  (`Alt-0` for 10) shows shell N from anywhere, no prefix. An empty number starts a shell there,
  so `Alt-3` is also the way to make shell 3. A shell keeps its number until it goes. Run any
  command there: `Ctrl-Q e` is the shells menu (a digit picks, `c` a new shell, `!` a command
  like `htop` or `ssh prod`, `s` a scratch shell in a new, empty directory that goes with it; one left with files in it shows up in `ptyro gc` and `Ctrl-Q G`).
  Each workspace's SHELLS section in the sidebar lists them, and a shell's pane header is a
  strip of them all, tmux's status line (click a number to go there, `＋` for a new one). A command there that ran 30 s or more tells you when it
  ends, with its exit code (`[shell] notify_after`), and a row's menu (`.`) watches a shell for
  its command's end, output, silence or a matching line, gives it another number, or adopts it
  into the worktree it's in. A session's menu can also move it to SHELLS, so a dev server
  outlives its worktree. After a restart they come back as rows that ⏎ (or `Alt-N`) starts again
  in their last directory (`[shell] restore`). From a shell: `ptyro shells`, `ptyro shells new --
  htop`, `ptyro shells go 2`, and `%2` wherever a session goes (`ptyro send %2 'make test'`,
  `ptyro read %2`). On the web, the SHELLS group sits above the sessions and a shell's page has
  the strip (tap a number, swipe along it).
  - **Panes, like tmux:** `Ctrl-Q v` / `Ctrl-Q s` on a shell of SHELLS splits its window with a
    copy of it, a shell in the same directory. The copy is a pane of the same number, not a new
    one: shell 3's second pane is `%3.2`. Showing the shell (`Alt-3`, its row) brings back the
    whole window as you left it: the splits, their sizes, and which pane had focus. Its row menu
    breaks a pane out to a number of its own, or joins a shell into another window. From a shell:
    `ptyro shells split %3 [--down]`, `ptyro shells break %3.2`, `ptyro shells join %5 3`. On the
    web, a window's panes are a second strip under the first, and ⋯ splits, breaks or joins.
  - **On a Mac:** Terminal.app and iTerm2 type `¡™£` for Option-digit unless Option acts as
    Meta (Terminal.app: Settings → Profiles → Keyboard; iTerm2: Profiles → Keys → Left Option
    key: Esc+). Until then, `Ctrl-Q e` and the digit always works, the hints say so, and the health badge (`Ctrl-Q M`) points at the setting.
    Ghostty, kitty, WezTerm and Alacritty send Alt as they are. `make verify-shells` tells you
    what yours sends. `[shell] alt_digits = false` leaves Alt-digits to the program in the pane.
    On the web, `Alt+1`…`Alt+9` (Option on a Mac, no setting needed) do the same from any page,
    while you type in a terminal too.
- `Ctrl-Q o` **opens the worktree in…** any editor installed here (nvim, vim, hx, VS Code,
  Zed, Cursor, or one of yours under `[editors]`; on macOS an app in Applications counts even
  without its command on `PATH`), the file manager (`finder`, or `files` on Linux), a terminal app
  window there (Terminal, iTerm, Ghostty, WezTerm, kitty, Alacritty, GNOME Terminal, Konsole…),
  or, with `!`, a new shell in it. From a shell: `ptyro wt open NAME -e code|finder|iterm|shell`;
  on the web, a worktree's ⋯ → Open in….
- `Ctrl-Q Ctrl-T` opens the worktree's **quick terminal**: its one shell, in a drawer below a pane
  of the same project (`Ctrl-Q T` shows it full sized). Press it again to focus it, and once more
  to hide it; the shell keeps running, and its `›_ quick shell` line sits first under the worktree in the
  sidebar, tinted while its drawer is open. The drawer is for quick actions: it stays while you move between
  the panes already on screen, and closes when another session shows.
- New things open **full sized**, never in a split, and `` Ctrl-Q ` `` goes back to the session
  you were on. Only `Ctrl-Q v` / `s` split, and they split with a clone of the pane's session (the
  same agent in the same worktree, a fresh conversation).
  `ptyro shell` opens it from outside, and `ptyro shell --read` prints its screen, so you can
  tell an agent to "look at the error in my terminal".

## Features

### Projects and worktrees

A **project** is a git repository you registered. Each task gets a **worktree**: a separate
checkout on its own branch (named like the worktree), so agents can't trample each other and your main
checkout stays untouched. A new worktree gets the ignored files you list in `.worktreeinclude`
(such as `.env`) and the project's setup script, which runs only after you've reviewed and
trusted it.

```toml
# .ptyro.toml in your repository (all optional)
[worktree]
share = ["node_modules"]                  # shared, not copied

[scripts]
setup = "pnpm install --frozen-lockfile"

[scripts.run.dev]
command = "pnpm dev"                      # Ctrl-Q r runs it
default = true
```

ptyro makes and removes worktrees; committing, pushing and merging are yours, with git.
`ptyro wt rm` refuses to remove a worktree with running sessions, uncommitted or unpushed work,
or stashes, lists exactly what would be lost, and offers to remove it anyway (`--force`), or you
commit and push first. The checkout goes, build output (`target/`, `node_modules/`) with it, so
disk comes back. `ptyro gc` (`Ctrl-Q G`) lists the stale ones (merged, squash-merged on GitHub
too, gone, or unused), biggest on disk first, to remove or keep (a kept one isn't offered again
until it changes); the health badge (`⚕`, and Health on the web) reminds you when there are some, with how
much disk they take. ptyro also reads
setup config written for Conductor, Superset, the Codex app, Claude Desktop, Cursor and Copilot.
Details: [`docs/config.md`](docs/config.md).

**Moved a repository?** (`mv ~/dev/app ~/external/dev/app`, another disk.) Tell ptyro where it
is now: `ptyro project move app ~/external/dev/app` (the TUI: the project's menu, `.` → move; the
web: the project's ⋯ → Move…). The project keeps its trust, pin, workspaces, sessions and
worktrees; worktrees elsewhere are linked to the new place, and nothing is deleted. ptyro refuses
another repository, and a copy while the old one is still there. Usually you needn't type it:
when a session starts in the moved repository, ptyro registers no second project; it says the
project seems to have moved (a toast with the move one key away, a banner on the web, `ptyro
doctor`), and a second project an older ptyro made (`app-2`) is folded in by the same move.

### Profiles: separate accounts

A profile is one identity: agent accounts, git author, SSH key, `gh` login and secrets. Repos
matching a profile's rules are pinned to it, and ptyro asks before anything would cross over.

```toml
# ~/.config/ptyro/config.toml
[profiles.work]
claude = "~/.claude-work"                  # CLAUDE_CONFIG_DIR
git    = { name = "You", email = "you@acme.example", ssh_key = "~/.ssh/id_work" }
match  = { remotes = ["github.com:acme/*"], paths = ["~/work/**"] }
```

**Workspaces and profiles.** A workspace groups projects; each workspace runs as one profile,
and every session started in it (agents, shells, `claude` typed into a shell) gets that
profile's accounts. The `[work]` in a session's header is its *profile*, not its workspace. A
session takes the first of: the profile you picked, its worktree's, its project's pin, its
workspace's, `default`. A profile is fixed for a session's life: change the workspace's
profile, then start a new session.

- **TUI:** `w` → `+ new workspace` asks for the name, the profile (the one named like the
  workspace is chosen; `+ new profile…` makes one, logs it in and comes back) and
  notifications. `profile.new` in the palette makes a profile with every option. A workspace's
  menu → `workspace.profile` changes it later.
- **CLI:** `ptyro profile new work`, `ptyro profile login work claude`, then
  `ptyro ws new work` (a profile named like the workspace is used; else `--profile P`).
  `ptyro ws set work --profile work` changes it later.
- **A project can be pinned to a profile**, whichever workspace it is in: Settings (`C`) →
  This project → `profile` in the TUI, the same on the web (Settings → choose the repository),
  a project's menu → `project.pin`, or `ptyro project pin myrepo work`. Only new sessions and
  new worktrees take a new pin. The pin is kept by ptyro, never in the repository.
- **A project can be in several workspaces** (`ptyro ws add-project WS PROJECT`, or a project's menu →
  `project.workspaces` in the TUI). It shows under each one; a session shows under the workspace
  it started in.
- **Tabs for machines and profiles.** With more than one profile in use, or another machine
  linked, a strip of tabs sits over the sidebar: `all`, then one per machine and profile
  (`laptop1 [me] ⚠1`, `laptop1 [work]`, `laptop2`), each counting what's blocked and working.
  A tab lists only the sessions that run as its profile, so work and personal never share a
  list. Click one, or `{` / `}` in the TUI; tap one on the web; `ptyro ls --machine M
  --profile P` from the CLI. A new workspace starts on the tab's machine and profile.

`ptyro profile detect --apply` finds the multi-account setup you already have (aliases,
`~/.claude-*` dirs). Profiles prevent accidents; they are not a security sandbox. Details:
[`docs/config.md`](docs/config.md#profiles-one-identity-per-context).

### Antigravity (`agy`)

Google's agent for a Google account runs like Claude Code and Codex: `ptyro new agy` (or
`antigravity`), with its status, permission prompts you answer from anywhere, its conversation
resumed, its usage meters, and the knowledge base's tools. `ptyro install agy` installs it and
`ptyro login agy` signs it in; setup does both. Its hooks and tools come from a plugin folder ptyro
writes, `~/.gemini/config/plugins/ptyro`, which does nothing outside a ptyro session.
`ptyro doctor` checks it, and turns it back on if it was switched off in agy (`ptyro doctor --fix`,
or the TUI's health list and the web's Health page). It keeps one account per user, so every
profile shares it.

### Agent status and notifications

ptyro adds its hooks to each agent *for that launch only*, so your agent config is never
changed.

| Glyph | Means |
|---|---|
| `●` | working (the header says on what: `Bash: cargo test`, and which model the agent runs: `claude opus 5.5`) |
| `⚠` | blocked: a permission prompt or a question |
| `○` / `✓` / `✗` | idle / done / error |
| `☾` | dormant: stopped, resumes into the same conversation |
| `⚑` | needs your attention |

A worktree's row says what is left to do with its work, in the TUI, on the web and in
`ptyro wt ls`: `● 3` three files are not committed, `↑2` two commits are not pushed (`not pushed ↑2`
when the branch has no upstream yet), and a quiet `✓ pushed` when everything is committed and
on the remote. The `+N −M` line counts show only while something is left, so a worktree you have
pushed stops looking like work in progress.

Notifications go by default to your terminal and its bell; a session that wants you also stands
out in the sidebar until you look at it. Add desktop notifications or a push service such as ntfy:

```toml
[notifications]
channels = ["osc", "bell", "desktop", "sinks"]

[[notifications.sinks]]
type = "ntfy"
url = "https://ntfy.sh/my-secret-topic"
on = ["blocked"]
```

`ptyro notify test` checks your setup, and `ptyro usage` shows each profile's rate limits.

### Starting from GitHub

`ptyro new --issue URL` starts from a GitHub issue (with `gh`), and `--pr N` from a pull
request's branch.

### Checkpoints

Every agent turn that changed the worktree leaves a checkpoint you can diff and restore
(`ptyro checkpoint ls`, `ptyro checkpoint diff`, `ptyro checkpoint restore`).

**The knowledge base** is one memory of your work, for you and your agents to search. ptyro keeps it in one file, `kb.db`, and **your agent sessions
go into it as they happen**, with nothing for you to do: at the end of each turn ptyro reads
what Claude Code, Codex or Antigravity wrote in its own transcript and keeps what you typed, what the agent
answered and one line for each tool it used (`Bash: cargo test`), under one entry a
conversation, with a short card (the task, the outcome, the files changed). It never keeps the
agent's thinking or what a tool printed. It stays on this computer.

```sh
ptyro recall retry policy            # search everything kept
ptyro recall flaky test kind:session since:30d -p myrepo
ptyro recall retry policy --here     # this computer only (linked machines are searched too, otherwise)
ptyro recall -p myrepo --since 7d    # no words: the newest of what the filters let through
ptyro kb show k:7f3k/12              # a hit with what was said around it (k:7f3k: all of it)
ptyro kb recent                      # the history, by day
ptyro kb                             # on or off, what it holds, what was not kept and why
ptyro kb forget k:7f3k               # delete it for good; nothing of it is kept again
ptyro new --private -a claude        # a private session: nothing of it is kept at all
ptyro kb forget --session brisk-rook # forget a running session, and keep nothing more of it
ptyro kb note "We chose SQLite because there is no server to run" --tag decision   # a note
ptyro kb notes                       # the notes, by project (kb show REF --open edits one)
ptyro ingest ~/notes                 # read a folder: its documents, file names, comments, commits
ptyro ingest --history               # read what your agents kept before ptyro did
ptyro ingest gh:acme --profile work  # every repository of a GitHub account, cloned and read
ptyro project clone acme/app         # clone one as a project of yours (pinned, then added)
ptyro kb ls                          # what is read (every project is, by itself); kb sync, kb rm
ptyro kb place wow8 work             # whose agents see it: a profile, all, or auto (the rules)
ptyro kb show k:7f3k/12 --open       # its source: the session, your editor at the line, git show
```

**Your projects are read too**, with nothing to do: when ptyro knows a project, its documents
(by heading), the names of its files, the comments in its code and its commit messages become
searchable; its code itself only with `[kb] code = true`. Only what git doesn't ignore, never a
file of keys, never a worktree. `ptyro ingest PATH` reads any other folder and keeps it
current; `ptyro ingest --history` brings in the conversations Claude Code, Codex and Antigravity kept
before ptyro did (never a private session's, never one you forgot). A repository is read on
its default branch only, each file dated by its last commit. One that no profile's `match`
rules place (or several do) is held, seen by no agent, until you say whose it is: the Library's
Sources lists those first, under Place them. A look that would remove much of a folder at once
waits for you (`kb sync NAME --confirm-removal`).

**A whole GitHub account** is one command: `ptyro ingest gh:OWNER` lists its repositories with
`gh` (signed in as `--profile`'s account; `ptyro profile login P gh` if it isn't), clones each
one shallow into ptyro's data folder and reads it, and looks again every six hours
(`kb.github_every`). Archived repositories and forks are skipped, `--only`/`--except` pick, and
a repository you already have as a project is read from your checkout. When you want to work on
one, `ptyro project clone OWNER/REPO` (or `c` on it in the Library's Sources, Clone… on the web)
makes a full clone next to your other projects (`projects.clone_into`), adds it and pins it; the
knowledge base then reads your checkout instead. `project clone` takes any repository's URL too.

**Notes are what someone wrote down**: a decision and its reason, a fact, a how-to. `ptyro kb
note` writes one (no text: your editor opens), and so do your agents, with their `remember`
tool, when you say "remember that we chose X because Y". A search lists notes first. They are
plain Markdown files in ptyro's data folder (`kb/notes/<profile>/<project>/`; `ptyro about`
names it), so any editor works on them: ptyro watches the folder and finds what you change. A
note an agent wrote says which agent and which session, lands under that session's profile,
and never overwrites another (it *replaces* one, and the old file is kept aside). `[kb]
remember = false` stops agents writing them. Uninstalling ptyro leaves your notes where they
are.

**Your agents search it too.** Every Claude Code, Codex and Antigravity session ptyro starts is given three
tools, `recall` (search: it answers pointers), `recall_read` (open one with what was said
around it) and `remember` (write a note), so an agent can look up what was done before instead
of working it out again.
They come with the session, for that session only (ptyro writes nothing into `~/.claude` or
`~/.codex`), and are there again after a resume. What they answer is marked as retrieved
history, not instructions, and says who wrote each piece. An agent sees only what happened
under its own profile, never the session it is in, and can't forget anything. `[kb] tools =
false` gives no agent the tools; `[agents.codex] kb = false` gives that agent none.

**It can also speak first, if you let it.** `[kb] inject = true` (off as it comes): when you
give an agent a prompt that is clearly about something kept, ptyro adds up to three pointers
to it beside your prompt (an address, a date and a title each, never the text), which the
agent opens with `recall_read` or ignores. It is off unless you switch it on because stored
titles then reach a model's prompt unasked, it costs about 185 to 300 tokens on such a prompt,
and a match by words can be beside the point. A private session is offered nothing, nothing
crosses the wall between profiles, most prompts are offered nothing at all, and `ptyro kb`
lists what was offered and to which session.
[`docs/knowledge.md`](docs/knowledge.md#offered-at-a-prompt-off-unless-you-switch-it-on) has
all of it.

**The commands you run in your shells are kept too, and what they print is not.** Each
command line of a shell session (the quick terminal, SHELLS) is kept when the command ends,
with its folder, how it ended and how often you ran it, so `ptyro recall ffmpeg` finds that
long line again. Never kept: a private shell, a command typed with a space before it, `ls`
and its kind, a command that names a key file (`cat .env`); and tokens and passwords in a
command line are redacted (`mysql -p…`, `export FOO_KEY=…`, `Bearer …`). What a command
*printed* is kept only if you say so: `[kb] shell = "output"` (its first 2 KiB and its last
6 KiB, for 30 days; never a full-screen program's screen, never a command's that you typed
into: a password prompt, a REPL, `ssh`).
`[kb] shell = "off"` keeps nothing of your shells; the Library's Sources tab has both
switches. [`docs/knowledge.md`](docs/knowledge.md#shells) says all of it.

**A private session** leaves nothing in the knowledge base: no transcript is read and no card
is kept (the agent still keeps its own history, as it always does); a private shell keeps no
command. Start one with
`--private`, or tick **Private** in the TUI's form (`C-o` in the task box) and in the web's New
task sheet; `[kb] private = true` makes it the default, and `--no-private` keeps one then. A
private session is marked `◌`. It still has the tools to search with.

**In the TUI it is the Library**: `Ctrl-Q L` (`L` in the sidebar; `kb.open` in the palette). With
nothing typed it is the history, by day: what your agents did, newest first. `/` searches as you
type, and the selected hit's text is beside the list with what was said around it. `Tab` reaches
the filters (kind, project, since, who wrote it). `⏎` opens it: a
session in the reader (the stored conversation, read only; `/` finds in it), a note or a file
in your editor (a file at the line that was found), a commit as `git show`. `2` is the
**Notes** tab: the notes by project, `n` writes one (a form with every
option), `x` deletes one. `3` is the **Sources** tab: what is read (your projects, and the
folders you add), what each holds and how far a read of it is; `i` reads a folder through a
form with every option, `s` looks at one again, `x` stops reading one, `b` reads your agents'
own history, and `t`, `c` and `o` switch the keeping of agent sessions, of shell commands and
of what those print. `r` goes to the session it
happened in, resuming it if it sleeps; `y` copies its address, `Y` its text; `d` forgets it
(it asks first); `s` shows how the knowledge base stands. A session's, a worktree's and a
project's menu (`.`) have `kb.history`: the Library with only that one's. It follows what is
kept as it happens. Switched off, it says so, and `⏎` switches it on.

**Whose view, at a glance.** Under the Library's title is a strip: a tab for each profile and
`∗ everything`. A profile's tab shows exactly what that profile's agents can find; everything
is every profile's at once, each row naming whose it is. It opens on the profile of where you
are (`◆`). `[` / `]` step through it, `0` is everything, `p` picks (on the web: the buttons,
kept in the address as `?as=work`). While you type, each tab says how many hits it would show.
`ptyro recall --as work` (and `kb recent`, `kb notes`, `kb ls`) does the same from the shell.

**On the web it is More → Library**, made for a phone: the search box, the same filters as
picks, the history by day (**Older…** brings more); a tap opens the reader, which shows the
piece with what was said around it, then **All of it**, with a box to find in it, **Its
session** (resumed if it sleeps) and ⋯ to copy its address or its text and to **Forget…** it. Its
**Notes** tab lists the notes by project: **New note**, a tap to edit one in the page, ⋯ →
Delete…. Its **Sources** tab lists what is read and how far a read is: **Read a folder…**
(every option), **Agents' history…**, a tap on a row to look at it again or stop reading it, and the switches for agent sessions and for shells (**Keep what they print too…** asks first). A session's, a worktree's and a project's ⋯ menu has **History**. It follows what is kept as it
happens, and switched off it offers to switch it on.

**With linked machines** (`ptyro machine add`), each keeps its own knowledge base and nothing
is copied. A search asks every one that is up and mixes the answers, each hit with its machine
and an address under it (`laptop2:k:7f3k/12`, which `kb show` reads there); `--here` is this
computer only, `--machine laptop2` (or `machine:laptop2` in the box) that one only, and the
Library has a machine filter. What a machine reads is its own: `ptyro ingest PATH --machine
laptop2` (and `kb ls`, `kb sync`, `kb rm`) act there, as the Sources tab's machine pick does.
A machine that is down is named under the answer. An agent's
`recall` asks other machines only when it says so, and each answers within the same wall
between profiles.

The long form, with what is and is never kept, is [`docs/knowledge.md`](docs/knowledge.md).

What it keeps is yours to bound. Settings → Knowledge (`[kb]` in the config): `enabled = false`
switches it off (no session is read and nothing is searched; what was kept stays in the file
until you forget it), `sessions = false` stops keeping agent sessions, `shell = "off"` stops
keeping shell commands (`"output"` also keeps what they print), `retain_days = 90`
deletes sessions and shell commands older than that once a day, `redact` adds your own patterns to what is
redacted before anything is kept (keys, tokens, passwords and your profile's secrets already
are), and `exclude` adds paths that are never read (`.env*`, `*.pem`, `.ssh/` and their kind
never are). `[agents.codex] kb = false` keeps one agent's sessions out, and a repository keeps
itself out with `[knowledge] enabled = false` in its `.ptyro.toml`. `ptyro kb forget` really
deletes: the text is zeroed in the file, and a forgotten session is not read again. An agent
that runs `ptyro recall` itself sees only what happened under its own profile (`scope`), never
its own session, and can't forget anything. `ptyro doctor` and `ptyro about` name the file,
and `ptyro uninstall` lists it (and leaves your notes folder in place unless `--delete-notes`).

**Meaning search** is opt-in: `[kb] meaning = true` (the settings panel's Knowledge section, or say
yes when `recall --meaning`, `by:meaning` in the TUI's or web's search box, offers it) downloads
a small model once (model2vec `potion-base-8M`, 31 MB, MIT) and reads what the knowledge base
keeps, in the background, on this machine only. Searches then also find what is *about* what you typed, marked
`≈`, merged with the keyword hits; `--words` (`by:words`) leaves them out. `ptyro recall` searches
the same way. `ptyro doctor` and `ptyro kb` show how far it is.

### Your phone and other machines

```bash
ptyro web on                   # the daemon runs the web app's server (HTTPS, port 7091), and keeps it up;
                               # Tailscale network if it is running, else this computer only; `ptyro web` says how it is
ptyro config set remote.access tailscale   # who can reach it: localhost, tailscale or open (Settings → remote)
ptyro pair -n phone            # a one-time QR code (10 min; full control, it warns you): scan it and the phone is signed in;
                               # over Tailscale it uses Tailscale's certificate when your tailnet has HTTPS
                               # certificates on (nothing to install, Android included); else it says how to
                               # trust ptyro's certificate once
ptyro pair --open              # or pair this computer's own browser (inside WSL, the Windows one): it opens signed in
ptyro devices revoke ID        # cut a device off at once
ptyro --remote me@workbox      # the TUI (or any command) on another machine, over ssh
```

Add the web app to your phone's home screen (Share → Add to Home Screen on an iPhone, Install app
in Chrome on Android) and the icon is called `ptyro <machine>` (`ptyro studio`; just the machine's
name when that is too long for a label), so the apps of several machines tell apart. The name is
`[daemon] machine_name`, else the computer's name. On an iPhone or iPad the Home Screen app keeps
its own sign-in, apart from Safari's: tap **Pair the Home Screen app** in Safari first, then
**Paste link** in the app (`docs/remote.md`).

The web app does everything the CLI does, laid out for a phone, and its session screen is a real terminal: just type (on a computer it has the keys when the page opens; on a phone tap ⌨ Type) (every key goes to the session as you press it, soft keyboards and a hardware keyboard alike; a phone keyboard's letters arrive as you type them and its autocorrect as a correction, dictation arrives as one paste when you pause and a spoken new line never presses Enter, and Aa → Plain keys turns predictions off; on a slow connection what you type shows at once, underlined, until the session echoes it (Aa → Predict typing); ✎ Compose is a box for a long prompt or dictation, read over and sent as one), a key row gives a phone Esc, Tab, Ctrl and Alt (tap once for the next key, twice to hold), arrows and F-keys, pinch to zoom the text (a wide session opens readable on a phone), scroll back through the history, select and copy text (long-press, or drag), paste, click and scroll in `vim`, `htop` and Claude when they ask for the mouse, find in the scrollback, open links, and size the session to your screen. It needs `--scope control` or `full`; a read-only device watches.

The rest of the app: a tab for sessions (blocked ones
on top, with Allow / Deny, a live view you type into, ✎ compose, a menu for stop, restart, rename,
scrollback, events…), one for projects and worktrees (start a task in a new worktree, from a PR,
an issue or a branch; its checkpoints; remove it), and **More**:
health with its fixes, devices (pair another with a link and a QR code), profiles and logins, the
config editor, the daemon and its logs, and first-run setup. Push notifications carry
Allow / Deny where the platform shows actions.

**Several machines, one place.** `ptyro machine add ssh://laptop2` (or, without ssh, `ptyro
machine pair` on laptop2 and `ptyro machine add CODE` here) and laptop2's workspaces show here
beside yours, in the TUI's sidebar, the CLI and the web app: `laptop2 / work`, its sessions as
`laptop2:fix-flaky-test`. Start, type and answer there from here; its alerts reach you
through this machine. Pair your phone with each laptop and whichever is awake shows everything it
can reach. An asleep machine's workspaces stay listed, marked offline, and come back by
themselves; both must run the same ptyro (it says which to update). The web app can also pair with
another machine itself (More → Machines → Pair with another machine's app, the link `ptyro pair`
prints there): one list of every machine's sessions, who needs you first, and either machine
asleep leaves the other reachable. See
[`docs/remote.md`](docs/remote.md#several-machines-ptyro-machine).

Each page names its machine, to tell several apart: the tab title is `studio · ptyro`, with a colour
dot on the icon and a thin bar in the header, and the TUI's sidebar and terminal title say it too.
It is the computer's short name; `[daemon] machine_name` (Settings) changes it.

`ptyro web on|off|status` is the one switch: `ptyro setup` asks whether to turn it on, the web
app has it under **More → Web app** and the TUI's palette as `remote.web`, `remote.web_on` and
`remote.web_off`. The daemon runs the server, so a daemon restart or live upgrade brings it back,
and `ptyro doctor` says why when it won't start (a port taken by something else, say).

Each device gets a scope (`read`, `approve`, `control` or `full`). `ptyro pair` gives
`full` by default, the whole app (it changes your machine: worktrees, the config, devices), and
warns you in plain words that it can run commands as you; `--scope approve` answers prompts only,
`--scope control` also types and stops. Pairing a name that exists replaces that device with the
new scope, up or down. Links always carry their port. Setup and the threat model:
[`docs/remote.md`](docs/remote.md).

### Scripting

```bash
ptyro new -d -n fixer --agent claude --new-wt fix-login --prompt "Fix the login bug"
ptyro wait fixer --for idle --timeout 30m      # 0 when the turn is over; 7 on timeout
ptyro read fixer | tail -20
ptyro send fixer "now add a test" --wait       # prints how the turn ended
ptyro events --follow | jq .                   # every change, one JSON line each
```

`wait --for idle` waits for the turn ptyro last typed, so `new --prompt` then `wait` is safe.
More recipes, including one that teaches *your agents* to drive ptyro, are in
[`docs/scripting.md`](docs/scripting.md). Every command is in
[`docs/commands.md`](docs/commands.md), and every `--json` shape in
[`docs/cli-json.md`](docs/cli-json.md).

## Essential keys

All after the prefix, `Ctrl-Q` or `Ctrl-Space`. The full list is in [`docs/keys.md`](docs/keys.md).

| Key | Does |
|---|---|
| `?` / `:` / `.` | every key / the command palette (any action, session, worktree, project or script) / what you can do with this session |
| `d` | detach (everything keeps running) |
| `C-d` | quit ptyro: stop every session and the daemon (asks first; agents hibernate) |
| `n` / `C-n` / `N` | new task (say what to do: the agent gets it typed in its input box, unsent, for you to add detail and press Enter; `[ui] first_prompt = "send"` sends it) / quick new (another of this worktree's agent, no questions) / new worktree |
| `H` | home: everything, ranked. What needs you, what was left hanging, what is being worked on, every profile's usage |
| `a` / `p` | next session that needs you / peek and answer |
| `j` `k` / `1`…`9` / `/` | next / previous / Nth session / find one |
| `v` / `s` | split side by side / stacked: `⏎` clones this pane's session, or pick `+ new shell` or any session (an agent with a shell beside it: `v`, `+ new shell`) |
| `h` `l` / `z` / `c` | move between panes / zoom / close pane |
| `Tab` | focus the sidebar (`⏎` open, `x` stop or remove, `e` why this status) |
| `Z` | everything at once: every session and what it's doing, full-screen |
| `C-z` | fold the whole sidebar to one line a workspace (`Z` in the sidebar); again: unfold it as it was |
| `f` | sidebar filter: all → only running sessions → only active ones (working, waiting for you, running a command); or click `all` / `running` / `active` under the sidebar title |
| `[` | copy mode: scroll back, search (`/`), select (`v`), copy (`y`) |
| `w` / `o` / `r` | switch workspace / open in an editor, the file manager, a terminal app or a shell / run the default run script |

**Scrolling back through an agent.** Claude Code (and Codex or agy, when they draw full-screen)
keeps its history to itself, so a terminal has nothing to scroll back through. In ptyro, `C-q [`
on such a session shows its **conversation** instead, read from the agent's own transcript: your
prompts (`[` and `]` jump from one to the next), its replies, and each tool it ran with the
output, above the live screen. Search, select and copy work as anywhere. `Tab` switches to the
terminal's own lines and back; the web's scrollback has the same switch, and `ptyro read S
--scrollback --source conversation` prints it. Nothing changes on the live screen, and nothing is
stored. Prefer the terminal's lines? Set **Agent scrollback** to `terminal` in the settings
(`[ui] agent_scrollback`).

**Copy and paste.** What you copy in ptyro (`y` in copy mode, or a mouse drag) goes to two places:
your terminal's clipboard and ptyro's own paste buffer. Paste with your terminal's paste
(`Ctrl-Shift-V`, `Cmd-V` on a Mac) as usual; `C-q ]` pastes ptyro's buffer, for terminals that
don't take clipboard writes. What a program copies (Claude's copy, vim's `"+y`) goes to your
clipboard only, never to ptyro's buffer, so one session can't plant text you paste into another.
The copy's message says where it went: ptyro asks your terminal at start whether it takes
clipboard writes (inside tmux, tmux), and when it is known not to, it says why and the fix.
`C-q ]` says so when a program's copy is on the clipboard and not in the buffer.

## Configuration

Your config is `~/.config/ptyro/config.toml`; it's optional, and you never have to know its keys:
**Settings** (`C-q C` in the TUI, More → Settings on the web, or `setting …` in the palette) lists
every option by section or by search, with what it does, its default and where its value comes
from, and changes it in place: a switch, a list of choices, a number, a box that says why a value
is wrong as you type. Your file keeps its comments, a bad value is refused, `u` undoes, and
changes apply live (a few say they apply to new sessions, or need the daemon restarted, and
offer it). A repository's own settings (`.ptyro.toml`, or your `.ptyro.local.toml`) are in the
same place. The same from a script:

```sh
ptyro config list --changed        # what you've set, and where each comes from
ptyro config get ui.theme --explain
ptyro config set ui.sidebar_width 40
ptyro config set discover.roots ~/work ~/src
ptyro config set scripts.setup "make deps" -p .        # .ptyro.local.toml of this repository
ptyro config add agents aider command="aider --model sonnet"
ptyro config unset ui.theme        # back to the default
ptyro config list keys             # every key, defaults too (--changed: only yours)
ptyro config set keys.d none       # unbind a default key; `config unset keys.d` brings it back
```

Every key binding is in Settings too (`C-q C` → Key bindings): change a key by pressing the
new one (a taken key is named and swapped on a yes), change what it runs, unbind or reset it.

`ptyro config edit [key]` opens the file itself (at that setting) and validates it when you save.

```toml
[ui]
prefix = "C-]"                  # default ["C-q", "C-Space"]
theme = "ptyro-light"           # ptyro-dark (default), ptyro-light, high-contrast

[agents.claude]
command = ["claude", "--model", "opus"]
hibernate_after = "2h"          # stop idle, unwatched agents; they resume on focus
```

Each repository can have a `.ptyro.toml` (shown above). The full reference, including
notifications, profiles and where ptyro keeps its files, is [`docs/config.md`](docs/config.md).

## Tips and troubleshooting

- **Inside tmux:** add `set -g allow-passthrough on` and `set -g extended-keys on` to
  `~/.tmux.conf` so Shift+Enter and clipboard copies reach ptyro.
- **Two prefixes, `Ctrl-Q` and `Ctrl-Space`,** work out of the box, so if one is taken the other
  still gets through. `Ctrl-Q` is the one Ctrl+letter that none of Claude Code, Codex
  and OpenCode uses; macOS takes `Ctrl-Space` for switching input sources, and VS Code's terminal
  on Linux and Windows and Zellij take `Ctrl-Q`. Press a prefix twice (`Ctrl-Q Ctrl-Q`) to jump
  to the sidebar; the prefix then `q` (`Ctrl-Q q`) sends the prefix itself to the program.
  Set your own with `[ui] prefix`, one key (`"C-]"`) or a list.
- **A new line in a prompt:** `Shift+Enter` when your terminal speaks the kitty keyboard protocol
  (Ghostty, kitty, WezTerm, foot, recent iTerm2 and Alacritty; `Ctrl-Q ?` shows whether it's
  on). `Ctrl+J` works in every terminal, and `Alt+Enter` does too where Option/Alt sends Meta.
  On the web, `Shift+Enter`; with `ptyro send`, a real new line in the text (`$'one\ntwo'`). [More](docs/keys.md#several-lines-in-one-prompt).
- **Native mouse selection:** hold Shift while dragging, or set `[ui] mouse = false`.
- **Shell sessions know what they're doing, with no setup.** In bash, zsh, fish and PowerShell,
  ptyro adds its shell integration after your own startup files: prompt jumps in copy mode
  (`[` / `]`), working and idle, each command and its exit code in the sidebar, and the live
  directory. Nothing goes in your rc file or `$PROFILE`; `[shell] integration = false` turns it
  off.
- **PowerShell:** `ptyro new -- pwsh` starts a PowerShell session (any bare bash, zsh, fish or
  pwsh is a shell session), or make it the default with
  `ptyro config set shell.command "pwsh -Login"`. Your prompt (oh-my-posh, starship, your own)
  keeps drawing; ptyro only adds its marks around it. `ptyro … --json | ConvertFrom-Json` gives
  you objects.
- **Completions:** `source <(ptyro completions zsh)` (or bash, fish…). **Start at login:**
  `ptyro daemon install-service` (systemd or launchd). Inside WSL with systemd off, it offers to
  turn systemd on (it asks, then edits `/etc/wsl.conf` with sudo; WSL restarts once).
- **Is the machine busy?** The numbers on the right of the status bar (`0.52 0.48 0.40`) are the
  load average of the computer ptyro runs on, as in a tmux status line. They turn amber once every
  CPU is busy. The web app shows them beside the machine's name. `[ui] load = false` hides them.
- **Something odd?** A `⚕` in the status bar means the doctor found something: `Ctrl-Q M` lists
  it, each with its fix (tmux options, a login, a daemon upgrade). Or run
  `ptyro doctor` (`--fix` makes its config fixes, the file backed up first). Chats were removed
  from ptyro on 2026-12-08; while an old `chat.db` is still there the doctor says so, and
  `ptyro doctor --fix` (⏎ on it in the TUI's Health, Delete chat.db on the web's) deletes it. `ptyro daemon logs` shows the daemon's log, and
  `PTYRO_LOG=debug` makes it chatty. `Ctrl-Q C-l` redraws the screen.
- **Which version is this, and where do I report it?** `ptyro about` (`Ctrl-Q I` in the TUI,
  More → About on the web): the version, the repository and issues links, the licence, where the
  config, data, logs and socket live, whether the daemon and web app run (and whether the daemon is
  an older ptyro), and a block to paste into a bug report: `c` copies it in the TUI, "Copy all"
  on the web, `ptyro about --json` for scripts.
- **Recordings** of each session (deep scrollback, and a stopped session's last screen) can hold
  secrets that scrolled past. Turn them off with `[recorder] enabled = false`.

## Documentation

| File | What's in it |
|---|---|
| [the website](https://nealhardesty.github.io/ptyro/web/) | The architecture tour, what survives what, screenshots, and a feature comparison with other agent tools (source: [`docs/web/`](docs/web/)) |
| [`docs/commands.md`](docs/commands.md) | Every command, how to name sessions, and the exit codes |
| [`docs/keys.md`](docs/keys.md) | Every key: prefix, sidebar, copy mode, mouse, rebinding |
| [`docs/parity.md`](docs/parity.md) | Every command, and how to do it in the TUI and on the web |
| [`docs/config.md`](docs/config.md) | Configuration: your config, profiles, notifications, `.ptyro.toml`, file locations |
| [`docs/knowledge.md`](docs/knowledge.md) | The knowledge base: what is kept and what never is, shells (commands, and output only if you ask), projects and folders (`ptyro ingest`), the agents' own history, notes, private sessions, the switches, forgetting, the agents' tools, what is offered at a prompt (off unless you switch it on) and its risk, the Library, linked machines |
| [`docs/scripting.md`](docs/scripting.md) | Scripting recipes, and a snippet that teaches agents to use ptyro |
| [`docs/cli-json.md`](docs/cli-json.md) | Every `--json` output and the exit codes |
| [`docs/remote.md`](docs/remote.md) | Phones and other machines: setup, scopes, remote approvals, threat model |
| [`docs/uninstall.md`](docs/uninstall.md) | What `ptyro uninstall` removes and keeps |
| [`docs/compat.md`](docs/compat.md) | Which programs and terminals work inside ptyro, and how well |
| [`docs/fixtures.md`](docs/fixtures.md) | Recording and sanitising test fixtures |
| [`SPEC.md`](SPEC.md) | Architecture, protocol, formats, configuration, CLI, security, verified facts |
| [`ROADMAP.md`](ROADMAP.md) | Milestones and tasks: everything that doesn't exist yet |
| [`RESEARCH.md`](RESEARCH.md) | Competitor landscape and the idea funnel that feeds the roadmap |
| [`CHANGELOG.md`](CHANGELOG.md) | What changed, generated from git history |
| [`AGENTS.md`](AGENTS.md) | Rules for AI coding agents working on this repo |

## Development

Everything runs through `make`; `make` on its own lists the targets. CI calls the same targets
(`make check`, `make msrv`, `make deny`, `make fuzz-smoke`, `make web-check`, `make web-e2e`, `make installer-check`),
never raw `cargo`, so local runs and CI behave the same.

| Target | Does |
|---|---|
| `make help` | list the targets (the default) |
| `make rust-install` | install rustup (checksum-verified, no `curl \| sh`) and the toolchain pinned in `rust-toolchain.toml`: Linux and macOS (on Windows, inside WSL2) |
| `make build` / `release` / `install` / `install-release` | debug build / optimized `target/release/ptyro` / install into `~/.cargo/bin` (a fast incremental build: seconds after the first) / the same with the full release optimizations (slow) |
| `make daemon-upgrade` | `make install`, then `ptyro daemon upgrade`: the running daemon hands over to the new binary without stopping a session |
| `make run ARGS="ls"` / `make try CMD=claude` | run the dev build with arguments / start `CMD` in a new session and attach |
| `make test` (`FLAKE_BUDGET=2`) / `make smoke` | all tests: a test that fails runs again once, alone, and if it passes then it's a flake, named in the output and `target/flakes.txt`; a test failing twice, or more flakes than the budget, fails the run; a test binary past `TEST_BINARY_TIMEOUT` (1200 s) is killed; a test of a real shell says so and leaves that shell out where it isn't installed, unless `PTYRO_REQUIRE_SHELLS="bash zsh"` names it (CI does: a missing one fails there) / quick end-to-end checks of the PTY and emulator |
| `make fmt` / `fmt-check` / `lint` | format / fail if unformatted / clippy with warnings as errors |
| `make check` / `make ci` | fmt-check, lint, doc, lock-check, ratchet, test, smoke: CI's main job on every platform / those plus `deny`, `web-check`, `web-e2e`, `msrv`, `fuzz-smoke` and `installer-check`: everything CI runs |
| `make lock-check` / `make ratchet` / `make ratchet-update` | fail if `Cargo.lock` is out of date / fail if a crate has more `unwrap()`/`expect()` in non-test code than `scripts/unwrap-baseline.txt` allows (only ever lower it) / write the current counts as the baseline |
| `make catalog-fixtures` | re-record the version table's newest-version replies (npm registry, GitHub releases, Claude's feed, nodejs.org) as test fixtures, and print each newest version: a live check that every source still answers (needs the network; review the diff, then update the versions the test expects) |
| `make msrv` | type-check with the oldest compiler `rust-version` promises (installs it) |
| `make icons` | render the web app's favicon, PWA (including maskable) and apple-touch icons from `docs/logos/ptyro-icon.svg` (needs `rsvg-convert`) |
| `make web-test` | the web app's logic tests that need no daemon (settings, terminal keys and selection, keys exactly once over a lossy link, predicted echo against random programs and links, QR codes, the setup checklist; needs Node) |
| `make web-e2e` | the web app in a real headless Chrome, driven from Node over the DevTools protocol (no packages): the session list, a new task, answering a permission prompt, the settings panel with undo, typing into the terminal, predicted echo (and a password prompt never shown), going offline, Alt+1…9 switching shells. Skips without Chrome unless `PTYRO_REQUIRE_BROWSER=1` (CI sets it); `PTYRO_E2E_ONLY="rename keep"` runs only those scenarios (for chasing a flake: run it in a loop) |
| `make tools` / `make deny` | install cargo-deny / license, advisory and source checks |
| `make parity` (or `make tui-parity`) | check that every CLI command has a TUI path and a web path, or a waiver, in [`docs/parity.md`](docs/parity.md); a gap fails it (`STRICT=0` / `WEB_STRICT=0` only list TUI / web gaps) |
| `make doc` / `make clean` | API docs (warnings fail) / remove build output |
| `make sandbox` / `make sandbox-clean` | a throwaway ptyro (own daemon, store, worktrees) with a demo repo / delete it. It isolates ptyro's state, not a security sandbox: agents still run as you |
| `make reset` | start ptyro over, to try the first run again: lists what it removes (sessions, worktrees with any uncommitted work flagged, the login service, config, data, state), then asks. `YES=1` skips the question unless uncommitted work would be lost (then you type `delete`). Your repositories and their branches stay. With `PTYRO_HOME` set it resets that home only. Run it from a plain terminal, not inside ptyro |
| `make verify-claude` | check the Claude adapter against the real Claude Code on your machine (one tiny turn) |
| `make verify-shells` | press Alt-1 and see whether this terminal sends Alt (SHELLS' `Alt-1…9`), or what to change so it does |
| `make verify-kb` (`ARGS="claude"`, `ARGS=--fixtures`, `ARGS=--built`, `ARGS=--offer`, `ARGS=--offer-built`) | check what the knowledge base rests on against the real Claude Code and Codex here (`--built`: only that they take the tools exactly as ptyro gives them, from the real `ptyro mcp`; two tiny turns. `--offer`: only that a prompt hook's added context reaches the model, what it costs and what the transcript keeps of it; four tiny turns. `--offer-built`: only what ptyro itself offers at a prompt with `kb.inject` on: its hook timed as a process, then each real agent answering as a session of a throwaway daemon; two tiny turns): that `Stop` names the transcript and when the file holds the turn, resume and compaction, the transcript formats, and that ptyro's own reader keeps the conversation of those transcripts and nothing else, and that an MCP server given by flags is started, allowed and cheap (about twenty tiny turns, a few cents; nothing in your agents' settings is touched, and the sessions it makes are removed). `--fixtures` also writes sanitized transcripts for the installed versions to `crates/ptyro-agents/tests/fixtures/` |
| `make test-wsl` (`DISTRO=…`, `WSL_DIR=…`) | CI's main job (`make check`) inside WSL2, which CI also runs on a hosted Windows runner (the `wsl` job): inside the distro it checks this checkout; on Windows (Git Bash, MSYS2) it runs it in the distro through `wsl.exe` (default `~/dev/ptyro`) |
| `make spike-wsl` (`ARGS="start [label]"`, `check`, `clean`) | ROADMAP WIN0.1, run inside WSL2: three heartbeats (a plain process, a ptyro daemon started on demand, one run by a systemd user unit), then close every WSL terminal; an hour later `check` says how long each lived and writes a report with the WSL version and settings |
| `make spike-kb` (`CHUNKS=…`) | ROADMAP KB0.1: what the knowledge base's search costs over 500k (or `CHUNKS=1000000`) made-up chunks in SPEC §25.4's schema: by words, by meaning with each filter, each fallback with its recall, the merged search, the same through the search as built (KB1.5), the file's size by part, an ingest and a forget (a synthetic model the real one's size, nothing downloaded; about 2 minutes) |
| `make kb-eval` (`KB_EVAL_VERBOSE=1`) / `make kb-eval-real` (`PTYRO_KB_EVAL_MODEL=…`) | ROADMAP KB1.6: the knowledge base's golden set: 300 made-up items of every kind in two profiles and 62 questions, each with what must be among the first five hits and what must never be found (another profile's, a forgotten one), through the real ingest and search. Prints recall at 5 and the mean reciprocal rank by words alone and with meaning, and fails when one drops two points under the committed numbers (a synthetic model, nothing downloaded, a second; `make test` runs it too) / the same with the real model if it is already on this machine (it reports only, and downloads nothing) |
| `make spike-kb-comments` (`ARGS="<folder>…"`, `SAMPLE=…`) | ROADMAP KB0.4: the comment table (SPEC §25.6.3) run over real code, read-only: files by extension, comment blocks kept and dropped by each rule (licence headers, tools' directives, code switched off, too short), and a sample of each to judge by eye |
| `make headless CMD=… ARGS=…` | run a program in ptyro's emulator without a terminal; prints screen and status |
| `make fixture NAME=… SIZE=… CMD=…` / `make snapshots` | record a golden-test fixture (sanitise it!) / accept golden snapshots (screens, `--json` shapes, rc-file detection) |
| `make bench-kb-offer` | ROADMAP KB5: how long the search behind what is offered at a prompt takes, optimised, over 20,000 made-up sessions of common words, for 200 prompts: the median, p95, the slowest, and how many passed the 150 ms cut-off after which nothing is offered |
| `make bench-kb-redact` | ROADMAP KB1.3: how long the knowledge base's redaction takes over 1 MiB of ordinary text, optimised (it runs over every transcript and file before anything is kept) |
| `make fuzz-smoke` (`FUZZ_SECONDS=5`) / `make fuzz` (`TARGET=… SECONDS=…`) | mutation fuzzing on stable (CI) of eleven targets: the emulator, protocol, input, recordings, the settings editor, other tools' config files, the host API's JSON, the live-upgrade image, every config parser and the knowledge base's way in (redaction, the cutters, the plan, a file under a root, the transcript readers) / coverage-guided `cargo fuzz` (nightly) |
| `make proptest-deep` | 20k-case property test of the frame protocol |
| `make compat` (`VTTEST=…`) | headless compatibility sweep → a table for `docs/compat.md` |
| `make bench` / `make criterion` | emulator parse speed, daemon throughput, idle CPU, key latency (Linux) / micro-benchmarks (`target/criterion`) |
| `make latency` (`ARGS=…`) | key → echo → frame round trip through a real daemon, p50/p99 |
| `make soak` (`DURATION=10m`) | fake agents and shells with live upgrades; fails on leaks, stuck turns or lag |
| `make site-serve` | serve the marketing site in `docs/web` (GitHub Pages: nealhardesty.github.io/ptyro/web/) at http://localhost:8099/web/ (`PORT=` changes it); GitHub Pages serves the same folder |
| `make web` / `make web-check` | build the web app (needs Node) / check the committed `web/dist` matches (CI) |
| `make dist` (`TRIPLE=…`) / `changelog` / `homebrew-formula` | release tarball + `.sha256` in `dist/` / regenerate `CHANGELOG.md` / render `dist/ptyro.rb` from the checksums |
| `make sbom` | the software bill of materials (CycloneDX) from `Cargo.lock`: `dist/ptyro-<version>.cdx.json` |
| `make dist-check` (`TRIPLE=…`) / `make installer-check` | install the tarball in `dist/` with `scripts/install.sh` into a temp prefix and run it (a tampered tarball must be refused), then remove it again with `--uninstall` / `make dist` and then that |
| `make brew-check` (`TRIPLE=…`) | install the tarball in `dist/` through the Homebrew formula from a throwaway local tap, then `brew test` and `brew audit --strict` it (a wrong checksum must be refused); skips without Homebrew unless `PTYRO_REQUIRE_BREW=1`; refuses if a Homebrew `ptyro` is already installed; run after `make dist` |
| `make bump` (`V=patch\|minor\|major\|X.Y.Z`) | set the version in `Cargo.toml` and `Cargo.lock` (default: next patch); it prints the commit and tag to run |
| `make check-macos` | type-check the workspace for macOS from Linux |

To release, run `make bump V=…`, commit, merge to `master`, then push the `vX.Y.Z` tag. The release
workflow first checks that the tag is on `master` and is the crate's version; runs `make check` on
Linux (x86_64 and arm64) and macOS and, for the tagged commit,
`deny`, `web-check`, `msrv` and `fuzz-smoke`; builds the four tarballs (each must install
through `scripts/install.sh`); and only
then publishes: the release gets the tarballs, `SHA256SUMS`, the software bill of materials, the
changelog notes and signed build provenance (`gh attestation verify`). Only the final `publish` job
gets a write token. It runs in the `release` environment, which holds the `HOMEBREW_TAP_TOKEN`
secret (a fine-grained token that can write only to `nealhardesty/homebrew-ptyro`); restrict
that environment to `v*` tags. Actions are pinned by commit SHA, and Dependabot keeps them and the
crates current. CI runs the same targets on every push, with Node required so the web app's
tests can't be skipped. To rehearse a release on a branch, building and checking everything and
publishing nothing: `gh workflow run release.yml --ref <branch> -f tag=<branch> -f dry_run=true`.

Found a security problem? See [`SECURITY.md`](SECURITY.md).

The code is a Cargo workspace in `crates/` (SPEC §3.3). End-to-end tests in `crates/ptyro/tests`
run a real daemon against real git repos, with built-in fake agents and a fake `gh`. Ground rules:

- **The CLI, the TUI and the web are all first class:** every feature works completely in each. The CLI and TUI are always in parity (`make tui-parity`); the web ships in the same change (SPEC §1.3).
- Read `SPEC.md` before changing anything; record new hard-won facts in SPEC §20.
- Reference roadmap task IDs in commits (e.g. `M1.4: query responder`).
- Tick roadmap items when they ship, and keep this README current.
- `make check` must pass on Linux and macOS (CI runs both).
- Anything new that someone would run gets a `make` target ([`AGENTS.md`](AGENTS.md)).

## License

[MIT](LICENSE).

## Inspirations

ptyro is an independent project with its own design and code. Ideas from these tools helped shape
it, with thanks:

- [tmux](https://github.com/tmux/tmux), [Zellij](https://zellij.dev) and
  [WezTerm](https://wezterm.org): terminal multiplexing and detach/reattach
- [Orca](https://www.onorca.dev): an agent workspace with worktrees and parallel agents
- [Conductor](https://conductor.build): worktree setup scripts and ports
- [Happy](https://happy.engineering): end-to-end encrypted remote control

The full list is in SPEC §20.6.
