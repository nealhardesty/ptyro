<img src="logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# Configuration

ptyro reads two kinds of file. Both are optional.

| File | Whose | What goes in it |
|---|---|---|
| `~/.config/ptyro/config.toml` | yours | the UI, agents, profiles, notifications, the daemon, remote access |
| `.ptyro.toml` in a repository | the project's (committed) | worktree setup, scripts, prompt snippets |
| `.ptyro.local.toml` beside it | yours (not committed) | overrides for `.ptyro.toml` |

**You don't have to edit these files.** Settings (`C-q C` in the TUI, More → Settings on the
web) shows every option below with what it does, its default and where its value comes from,
and changes it in place, keeping the file's comments; `ptyro config list|get|set|unset|add|rm|rename`
do the same from a script (`-p .` for the repository you're in, or `-p NAME` for
another one; `--shared` for the committed one). Each setting says when a change shows: at once, for sessions started afterwards, or after
a daemon restart (which the panel offers). A new option isn't done until it has its entry in
`ptyro-core`'s settings table (SPEC §13.7); a test fails without one.

**With a daemon on another computer** (`--remote` over ssh) there are two files: this computer's holds what the screen reads (`ui`,
`keys`, `clipboard`, `client`), and the daemon's computer holds everything else. The
settings panel tags those "daemon's" and opens the daemon's own file to change one; `ptyro config
set` of one says so and names the command that changes it there.

`ptyro config edit` creates a commented `config.toml` (every ordinary setting, with its default
and what it does, all commented out) and validates it when you save. Changes
apply live. `ptyro config check` validates the file, `ptyro config show` prints the effective
configuration with defaults filled in, and `ptyro config path` prints where it is.

A setting of a feature ptyro no longer has doesn't break your file: it is ignored, and
`ptyro config check`, `ptyro doctor` and the health views name it with the fix
(`ptyro config unset KEY`, or Remove on the web). A misspelt setting is still an error. The
same goes for a `[keys]` line bound to an action ptyro no longer has (it blocks no other change
to the file, and its message names the `ptyro config unset` that removes it), and for a default
agent that names one it no longer has built in: `ptyro doctor` names the change. Chats were removed
on 2026-12-08, so the whole `[chat]` section and `[agents.X] protocol` (the protocol a chat spoke
with an agent) are such settings: `ptyro config unset chat` removes the section. Meaning search is
`[kb] meaning` alone.

When the doctor's fix is made for you (`ptyro doctor --fix`, ⏎ in the TUI's health list, or the
fix's button on the web's Health page), the file it changes is copied beside it first, as
`config.toml.bak-20261118-153012` (the time in UTC; `.ptyro.toml.bak-…` for a repository's
file, kept out of git), readable only by you. The fix's message says where the copy is. The
newest five copies are kept. If the copy can't be made, the fix isn't either. Changes you make
yourself, with `ptyro config` or the settings panels, make no copy.

The full schema is in [`SPEC.md`](../SPEC.md) §13. This page covers the settings people change
most; `ptyro config show` lists every key with the value in effect.

## Your config: `~/.config/ptyro/config.toml`

```toml
[ui]
prefix = "C-]"            # one key or a list; default ["C-q", "C-Space"]
theme = "ptyro-light"     # ptyro-dark (default), ptyro-light or high-contrast (Settings → Interface); NO_COLOR turns colour off
tint_borders = true       # colour pane dividers with the session's profile
# first_prompt = "send"  # a task you type to start a session: left in the agent's input box for you to finish (draft, default) | sent when it is ready (send)
# shell_exit = "keep"     # an exited shell stays in the sidebar as exited (default: it disappears)
# agent_exit = "close"    # an agent that exits cleanly or that you stop disappears (default: it stays, to restart); a crash stays
# on_stop = "stay"        # after you stop a pane's session, keep showing it (default: the next one)
# sidebar_detail = "full" # lines under each row (task, now, last…): auto (default) | compact | full
# shell_style = "pane"    # what ⏎ on the quick terminal's line shows: full sized (pane, default) | a drawer when the project is open (auto) | drawer
# which_key_delay = 0     # ms after the prefix before the menu of next keys shows; 0: never (default 400)
# mouse = false           # let the terminal own the mouse (native selection)
# confirm_kill = false    # stop, kill, and stop and remove end a session without asking (TUI and web)
# home_at_start = false   # a bare `ptyro` (and the web app with no address) opens on your panes, not on home (`H` shows it)
# sidebar = false         # start with the sidebar hidden (`\` toggles it)
# sidebar_width = 30      # at least 12
# status_bar = false
# clock = false           # no clock in the status bar
# load = false            # no load average in the status bar (or the web's header)

[worktrees]
location = "sibling"      # data (default: ptyro's data dir) | sibling (<repo>.worktrees/) | in-repo
branch_template = "{user}/{name}"   # {name} {user} {date} {issue} {slug}; default {name}

[discover]
roots = ["~/dev", "~/src"]   # where `project.add` (`Ctrl-Q P`) looks for repositories
# auto_register = false      # don't make the repository a session runs in a project by itself

[editors]
default = "nvim"
code = { command = ["code", "{path}"] }

[agents]
default = "codex"                         # the default agent: `n`'s first choice, and what `C-n`
                                          # starts where no agent has run (default: claude)

[agents.claude]
command = ["claude", "--model", "opus"]   # how to start an agent
hibernate_after = "2h"                    # stop when idle and unwatched this long; resumes on focus

[agents.claude-work]
adapter = "claude"                        # any name, any wrapper: still gets Claude's integration
command = "claude"
# kb = false                              # keep none of this agent's sessions in the knowledge base
env = { CLAUDE_CODE_MAX_OUTPUT_TOKENS = "64000" }

[attention]
scope = "current-first"                   # where `a` looks: current-first | current | global

[orchestration]
checkpoints = true                        # a checkpoint after every agent turn that changed files

[daemon]
scrollback_lines = 5000                   # kept in memory per session; older lines come from the recording
# restore_on_start = "resume"             # relaunch every dormant agent when the daemon starts
# machine_name = "studio"                 # what the web page's title and the TUI call this computer (default: its host name)
# hold_wsl = false                        # inside WSL, let WSL stop ptyro ~15 s after the last terminal closes (default: keep it running)

[recorder]
enabled = true                            # record every session's output (per agent: record = false)
max_bytes = "16MiB"                       # per session, as a ring

[updates]
check = "daily"                           # look for newer agent versions once a day and offer them (never installed without you); "off" never looks
# ignore = ["codex@0.170.0"]              # updates not to offer: an agent ("codex") or one version of it
# keep_installer = ["codex"]              # agents to keep the way you installed them (npm, Homebrew): no move to the vendor's installer offered

[client]
# default_remote = "me@devbox"            # where this ptyro's daemon is, when --remote / PTYRO_REMOTE don't say (an ssh host, or local)

[remote]
serve = true                              # the daemon runs `ptyro serve` (docs/remote.md)
access = "localhost"                      # who can reach it: localhost, tailscale (and your tailnet) or open (every network)
port = 7091                               # always HTTPS, on this port
# tls_cert = "~/certs/fullchain.pem"      # your own certificate instead of the one ptyro makes
# tls_key = "~/certs/privkey.pem"         #   and its key
approval_wait = "10m"                     # held Claude permission prompts wait this long for a phone
# push_hosts = ["ntfy.example.com"]       # self-hosted push services (UnifiedPush, ntfy)

[kb]                                      # the knowledge base: what ptyro keeps of your work (`ptyro recall`, `ptyro kb`)
# enabled = false                         # keep nothing more and search nothing (what was kept stays until you forget it)
# sessions = false                        # don't keep agent sessions
# private = true                          # new sessions start private: nothing of them is kept (each can say otherwise)
# retain_days = 90                        # delete kept sessions older than this, once a day (default 0: keep them)
# scope = "workspace"                     # what an agent may see of it: profile (default) | workspace | all
# tools = false                           # don't give agents the tools that search it
# remember = false                        # agents may not write notes (you still do)
# inject = true                          # offer an agent up to three pointers with a prompt that matches what is kept (default false)
# meaning = true                          # also search by meaning (downloads a 31 MB model once)
# max_file = "2MiB"                       # the largest file read (default 1MiB)
# redact = ["ACME-[0-9]{6}"]              # more patterns to redact before anything is kept
# exclude = ["private/**"]                # more paths never to read
# projects = false                        # don't read every project by itself (only what `ptyro ingest` was given)
# comments = false                        # don't read source files' comments
# code = true                             # read source code too, found by its words (it makes kb.db large)
# commits = false                         # don't read commit messages
# shell = "commands"                      # what is kept of your shells: off | commands (the command lines; default) | output (those and what they print)
# shell_skip = ["ls", "cd", "pwd"]         # commands too trivial to keep, by their first word (default: ls cd pwd clear exit ll la fg bg history)
# shell_output_days = 30                   # with shell = "output": delete what commands printed after this many days (0: as long as its command)
# sync_every = "30m"                      # how often projects and folders are looked at again (default 1h)

[clipboard]
# allow_write = false                     # programs' OSC 52 copies don't reach your clipboard

[shell]
# command = ["pwsh", "-Login"]            # what new shell sessions run (default: $SHELL -l)
# integration = false                     # don't add ptyro's prompt marks to the shells it starts

[keys]
"y" = "pane.zoom"         # after the prefix; "global:M-1" = "session.focus 1" needs no prefix
```

**The knowledge base's settings (`[kb]`).** Everything it keeps stays in one file on this
computer (`kb.db`), and notes in a folder of Markdown files beside it (`kb/notes/`). `retain_days` acts when you set it and then once a day; it deletes agent
sessions only (never a tombstone: a session that is carried on afterwards is kept again).
`enabled = false` reads nothing and searches nothing, and leaves what was kept in the file:
`ptyro kb forget` deletes for good. Switched on again (or `sessions`), a session that goes on is
read from where reading stopped, so what was said while it was off is kept then too: forget the
session, or keep its agent or project out, when that is not what you want. `scope` is the wall
between your accounts' agents (you always see everything yourself). `tools = false` gives no agent the tools that search it (`recall`,
`recall_read`); it is read when a session starts or resumes, so a running one keeps what it has.
`inject = true` lets ptyro answer an agent's prompt with up to three pointers to what is kept about
it (addresses, dates and titles, never the text); it is off unless you set it, because stored
titles then reach a model's prompt unasked ([`knowledge.md`](knowledge.md#offered-at-a-prompt-off-unless-you-switch-it-on) says
what is offered, to whom, and what it costs), and `ptyro kb` lists what was offered.
`private = true` makes a new session private unless it says otherwise (`--no-private`, or the
form's switch): nothing of a private session is kept, and it can't be made un-private later.

Key bindings and the action names you can bind are in [`keys.md`](keys.md). Settings lists
every key, defaults included, to change, unbind or reset from the panel; in the file only your
changes are kept (`"none"` unbinds a default).

## Profiles: one identity per context

A profile bundles the accounts and identity a session runs under: agent config dirs, git author
and SSH key, `gh` login and secrets.

```toml
[profiles.work]
label = "work"
color = "blue"
claude = "~/.claude-work"                  # CLAUDE_CONFIG_DIR for this profile
codex  = "~/.codex-work"                   # CODEX_HOME
git    = { name = "You", email = "you@acme.example", ssh_key = "~/.ssh/id_work" }
gh     = "~/.config/gh-work"               # GH_CONFIG_DIR
secrets = { NPM_TOKEN = { command = ["op", "read", "op://Work/npm/token"] } }
match  = { remotes = ["github.com:acme/*"], paths = ["~/work/**"] }   # repos that are "work"

[profiles.personal]
label = "me"
claude = "~/.claude"
match  = { remotes = ["github.com:you/*"] }
```

The built-in `default` profile sets nothing until you give it settings. The configuration panel
(`C` in the TUI, Settings → Profiles in the web) always lists it first; your first change writes
`[profiles.default]`. It can't be renamed or removed.

How a session's profile is chosen (the first rule that applies):

1. an explicit choice (`--profile`, or `--agent claude@work`);
2. the worktree's profile (fixed when it was created);
3. the project's pin (`ptyro project pin`, Settings → This project → `profile` in the TUI or
   the web, or automatic from `match`; ptyro keeps it, never the repository's files);
4. the workspace's profile;
5. `default`.

Other rules:

- **Guards.** Spawning in a repository whose `match` rules belong to another profile asks first
  (`guard = "confirm"`, the default). `guard = "refuse"` refuses, and `"warn"` just logs.
- **Isolation.** Once any profile exists, sessions stop inheriting API keys from the daemon's
  environment (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GH_TOKEN`, AWS keys…), `default` included.
  Put keys in a profile instead.
- **Secrets.** `{ command = [...] }` secrets are resolved at each spawn, held only in memory, and
  shown as `<secret:NAME>` everywhere else (`ptyro profile env work`).
- **Account dirs.** A profile without a dir for some agent gets a managed one under ptyro's data
  dir, never the agent's default. `share = { claude = ["CLAUDE.md", "skills"] }` plus
  `ptyro profile sync` links shared Claude files into each account. Credentials are never shared.
- **Not a sandbox.** Profiles prevent accidents (the wrong bill, author or org). Every profile
  still runs as your OS user (SPEC §10.10).

## Notifications

```toml
[notifications]
channels = ["osc", "bell", "desktop", "sinks"]
on = ["blocked", "errored", "done", "idle"]   # the default
quiet_hours = "22:00-07:00"          # nothing then, except [attention] breakthrough (blocked)
# desktop_command = ["my-notifier", "--title", "{title}", "{body}"]   # instead of notify-send

[[notifications.sinks]]
type = "ntfy"                        # also pushover, slack, discord, telegram, command
url = "https://ntfy.sh/my-secret-topic"
on = ["blocked"]

[notifications.callback]             # optional: approve/deny buttons in your notifications
listen = "127.0.0.1:7591"            # or your tailnet address
```

- Approve/deny links are signed, single-use, and expire after 15 minutes. Opening one only shows
  a page; the button on it acts, so link previews can't approve anything.
- `{title}` and `{body}` in `desktop_command` are text from the agent (a prompt, a tool's
  description), so treat them as untrusted. The command runs without a shell, each `{…}` inside
  one argument; never wrap it in `sh -c "… {body} …"`, where that text would become shell
  syntax.
- Tokens and webhooks can be `{ command = ["pass", "ntfy"] }` instead of literals. If you do keep
  literals, the file stays private: ptyro writes it `0600`, and `ptyro doctor` warns when it isn't.
- `ptyro ws set personal --notify badge` keeps a workspace to badges (its rows and the status
  bar still show who wants you); `mute` silences it.
- `ptyro notify test` sends a test through everything you configured.
- Codex usage meters are opt-in: `[agents.codex] usage = true`.

## The project's config: `.ptyro.toml`

```toml
[project]
base = "origin/main"                 # what new worktrees start from
# import = false                     # don't read other tools' setup files (see below)

[worktree]
copy = ["config/local.yml"]          # untracked files to copy into new worktrees
share = ["node_modules"]             # shared, not copied (copy-on-write clone, else a symlink)

[knowledge]
# enabled = false                    # keep nothing of this project in the knowledge base
# comments = false                   # don't read its source comments
# commits = false                    # don't read its commit messages
# code = true                        # read its source code too (found by its words)
# include = ["docs/**"]              # read only these of its files
# exclude = ["fixtures/**"]          # never these

[scripts]
setup = "pnpm install --frozen-lockfile"
run_mode = "exclusive"               # starting a run script stops it in other worktrees

[scripts.run.dev]
command = "pnpm dev --port 3000"
default = true

[scripts.run.test]
command = "cargo test"

```

- **Files git doesn't carry.** Anything listed in `.worktreeinclude` (gitignore syntax) that git
  ignores, such as `.env`, is copied into each new worktree, plus `[worktree] copy`.
- **Scripts run only once you trust them.** ptyro shows the exact script text first, and asks
  again whenever it changes (`ptyro project trust`).
- **Trusting a command trusts the files it runs.** Trust pins the text (`cargo test`,
  `./scripts/lint.sh`), not what those commands read, and agents edit the checkout. Scripts
  run as you, with your full environment and network, outside any sandbox an agent runs in,
  after an agent has edited the checkout. Trust a project only if
  you'd run its build and tests yourself after any agent's edit. (ptyro's own background `git`
  calls run no hooks and no `core.fsmonitor`; a new worktree you ask for runs your hooks as git
  would.)
- **Other tools' config is read too.** Conductor (`.conductor/settings.toml`), Superset
  (`.superset/config.json`), the Codex app (`.codex/environments/`), Claude Desktop
  (`.claude/launch.json`), Cursor (`.cursor/environment.json`) and Copilot
  (`copilot-setup-steps.yml`) fill only what `.ptyro.toml` leaves unset.
  `ptyro project config --explain` shows where every value came from.
- **A repository can never define agent commands or profiles.** Those live only in your config.
- **A repository can keep itself out of the knowledge base, never in.** `[knowledge] enabled =
  false` (here, or in your own `.ptyro.local.toml`) keeps the sessions that run in this project
  out of it, and its files unread. `comments`, `commits`, `include` and `exclude` narrow what is
  read of it. It can't switch on what you switched off, except `code = true` (its own source,
  found by its words), and the knowledge base's other settings (`[kb]`) are yours alone.

Scripts and sessions in a worktree see `PTYRO_PROJECT`, `PTYRO_ROOT_PATH`, `PTYRO_WORKTREE_PATH`,
`PTYRO_WORKTREE_NAME` and `PTYRO_BRANCH`. Every session also gets `PTYRO_SESSION_ID` and
`PTYRO_SOCKET`. `[compat] conductor_env = true` (in your config) adds the `CONDUCTOR_*` names, so
Conductor setup scripts run unchanged. ptyro gives worktrees no ports (`PTYRO_PORT`,
`PTYRO_PORT_COUNT` and `CONDUCTOR_PORT` were removed on 2026-11-17): a script that read one
names its port itself, and `ptyro doctor` flags a project whose scripts still use one.
Only `setup` and `run` scripts exist: an `archive` or `after_turn` script, and another tool's
teardown or cleanup script, isn't run (doctor reports the key, with the line that removes it).

## Where files live

ptyro follows the XDG directories:

| Path | Holds |
|---|---|
| `~/.config/ptyro/` | `config.toml` |
| `~/.local/share/ptyro/` | `ptyro.db`, `worktrees/`, `sessions/<id>/pty.log` (recordings), `kb.db` (the knowledge base); an old `chat.db` (chats, removed 2026-12-08) stays until `ptyro doctor --fix` deletes it |
| `~/.local/state/ptyro/` | logs, `crashes/`, `versions.json` (the agents' newest versions, as last looked up) |
| `$XDG_RUNTIME_DIR/ptyro/` | the daemon's socket (without `XDG_RUNTIME_DIR`, as on macOS: `$TMPDIR/ptyro-<uid>/`; a path too long for a socket falls back to `/tmp/ptyro-<uid>-<hash>/`) |

Set `PTYRO_HOME` to keep everything under one directory instead. `make sandbox` does exactly that.

Other environment variables:

| Variable | Does |
|---|---|
| `PTYRO_CONFIG` | use this config file instead of `config.toml` |
| `PTYRO_SOCKET` | use this socket path |
| `PTYRO_REMOTE` | like `--remote` |
| `PTYRO_SSH`, `PTYRO_REMOTE_BIN` | the ssh command and the remote ptyro ([remote.md](remote.md)) |
| `PTYRO_LOG` | the daemon's log filter, e.g. `debug` |
| `PTYRO_COMPRESS=1` | compress frames on a local connection too (always on with `--remote`) |
| `PTYRO_NO_AUTOSPAWN=1` | don't start the daemon when none is running |
| `PTYRO_ALLOW_NESTED=1` | allow the TUI inside a ptyro session |
| `NO_COLOR` | no colour in CLI output |
