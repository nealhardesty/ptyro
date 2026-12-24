<img src="logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# Commands

Every TUI action has a command. `ptyro --help` and `ptyro <command> --help` are always the final
word; this page groups them so you can find the right one.

Conventions:

- `[x]` is optional, `A|B` is a choice, `…` repeats.
- Every command takes `--remote [ssh://][user@]host[:port]` (or `PTYRO_REMOTE`) to act on another
  machine's daemon over ssh. Without it, `client.default_remote` is used if set.
- Listing and query commands take `--json`; the shapes are in [`cli-json.md`](cli-json.md).
- Aliases: `a` (attach), `ls` (list),
  `checkpoints` / `ckpt`, `projects`, `workspace`, `worktree`, `profiles`.
- Durations look like `30s`, `10m`, `2h`.
- Removing asks first, saying what goes and what stays (the TUI and the web ask in the same
  words): `project rm`, `wt rm`, `ws rm`, `profile rm`, `devices revoke`,
  `machine rm`, `config rm`. `-y`/`--yes` doesn't ask; with no
  terminal to ask and no `--yes`, the command refuses (exit 5) and changes nothing.
- A flag's value goes after a space or an `=`: `--project app` and `--project=app` are the same,
  for every flag.
- A command that starts a session you'd work in (`new`, `wt new --agent`, `shells new`,
  `shells split`) attaches to it in a terminal, unless `-d`/`--detach`. In a script,
  or inside a ptyro session (whose TUI shows the new one), it starts detached and prints it.
- A name you may leave out is `-n NAME`; a name the command needs is its first word
  (`ptyro rename S NAME`, `ptyro ws new NAME`).

### Short flags

A letter means the same flag in every command that takes it (owner, 2026-11-09; a test,
`a_short_flag_means_one_thing_everywhere`, keeps it so):

| Short | Long | Means |
|---|---|---|
| `-a` | `--agent` | the agent (`claude`, `codex@work`); where several go, comma-separated or repeated |
| `-C` | `--cwd` | the directory to start in |
| `-d` | `--detach` | start it, don't attach |
| `-e` | `--editor` | the editor to open in |
| `-f` | `--follow` | keep printing what comes |
| `-k` | `--kind` | only these kinds of what the knowledge base keeps (`session`, `note`…) |
| `-l` | `--limit` | at most N (events, what the knowledge base finds) |
| `-n` | `--name` | its name |
| `-p` | `--project` | the project (a name or a path; `.` is the one you're in) |
| `-q` | `--query` | everything a search finds (`kb forget`) |
| `-s` | `--signal` | the signal to send |
| `-w` | `--workspace` | the workspace |
| `-y` | `--yes` | don't ask first |

Everything else is long only: `--prompt`, `--all`, `--force`, `--session`, `--wt`, `--json`.

A long flag is a switch in every command or takes a value in every command, never one here and
the other there (owner, 2026-11-10; `a_flag_is_a_switch_everywhere_or_takes_a_value_everywhere`).
So `--pr N` is a PR number (`new`, `wt new`); `--timeout D` is how long to wait. An optional value reads the same
everywhere: `--scrollback [N]` is the screen and up to N lines above it in `read` and `wait`
(bare: the scrollback kept in memory; N can reach back into the recording).

## Naming sessions and worktrees

- **`SESSION`** is a name (`brisk-rook`), `project/name`, a short handle from `ptyro ls`
  (`x7k2`), `@last`, or `@focused` (what your TUI shows). Names are unique per project, so when
  two projects both have a `build`, say which: `myrepo/build`.
- **`SESSIONS…`**: where several are allowed you can also use a glob (`'build-*'`) or a
  selector, joined with commas (`ptyro rm @exited`, `ptyro send 'build-*,@idle' …`):
  - `@all`: every session, exited and dormant ones too (so `ptyro rm @all` forgets hibernated
    agents as well, after asking).
  - `@last`, `@focused`: as for `SESSION`.
  - `@live` (or `@running`): running now. `@active`: busy now (working, waiting for you, or
    running a command).
  - `@exited`: ended and can't resume (exited or failed). Never a hibernated agent.
  - `@dormant`: hibernated agents, which resume their conversation.
  - `@working`, `@blocked`, `@idle`, `@done`, `@error` (or `@errored`): what the agent is doing.

  `ptyro ls --status` takes the same words without the `@` (`ptyro ls --status dormant`), and
  `ptyro wait --for` the status ones (`working` to `error`).
- **`W`** (a worktree) is `project/name` (`myrepo/@root` is the main checkout), a unique name, or
  a path. It defaults to the worktree you're in.
- **A name you give** (a session, worktree, workspace, profile,
  machine or device) is `a-z 0-9 . _ -`, 1–64 characters. It is kept exactly as you wrote it
  (`ws new my_fix` makes `my_fix`). A bad one is refused, and the error offers the fix:
  `invalid name "My Feature": … try "my-feature"`.
- **Everything else you name** (projects, workspaces, profiles, devices,
  machines) resolves the same way: the exact name (a project's slug), then
  `project/name` where there is one, then the full id, then the end of the id, **at least 4
  characters** (`7f3k`, `c:7f3k`, `r-k3x9`). Case doesn't matter. When several match, ptyro lists
  them and exits 4; say which.

## Sessions

| Command | Does |
|---|---|
| `ptyro` | open the TUI on home, over the workspace and panes you last had (`[ui] home_at_start = false`: straight on the panes). With no session yet it starts a shell session first, and with no config it shows the first-run setup |
| `ptyro "TASK"` | the default agent on that task, in a new worktree named after it (here, outside a repository); then attach. Quote it: several words unquoted are an unknown command, with a did-you-mean |
| `ptyro new [-d] [-n NAME] [-C DIR] [--size COLSxROWS] [--json] [-- CMD…]` | start a session; attaches in a terminal unless `-d` (`--json` prints it instead). No `--agent` means your shell, or `CMD` |
| `ptyro new … -a A[@PROFILE] [--prompt TEXT \| --prompt-file F] [--draft] [--profile P] [--override-pin] [-y]` | start an agent: `claude`, `codex`, `agy`, `opencode`, or one from `[agents]` |
| `ptyro new --again [--wt W] [-d]` | quick new: another of the agent this worktree last started (with its profile and arguments); the project's `default_agent`, else `[agents] default` (claude), when none has |
| `ptyro new … --wt W \| --new-wt [NAME] [-p P] \| --pr N\|URL \| --issue N\|URL` | where: an existing worktree, a new one, one on a PR's branch, or one for an issue. `-p/--project` picks the new worktree's project, so it needs one of those (it once meant `--prompt`; alone it is refused, never ignored) |
| `ptyro new … --private \| --no-private` | private: the knowledge base keeps nothing of it (the agent keeps its own history). Neither: as `[kb] private` says. Also on `wt new --agent` and `shells new`. A private session is marked `◌` in `ptyro ls` |
| `ptyro new … --prompt TEXT\|@SNIPPET \| --prompt-file F` · `--draft` · `--title T` | the first prompt, typed and sent once the agent's input box is really there · `--draft` types it there without Enter, for you to finish (the task box and `ptyro "task"` do, unless `[ui] first_prompt = "send"`) · its title (default: the prompt; the name comes from it too) |
| `ptyro attach [SESSION] [-w WS] [--raw] [--view-only] [--tab\|--pane]` | open the TUI on a session; `--raw`: that session only, no chrome; `--tab`/`--pane`: in a new tab or pane of this terminal instead (tmux, Windows Terminal) |
| `ptyro list` (alias `ls`) `[--all] [--status S] [-p P] [-w WS] [--machine M] [--profile P] [--json]` | sessions: where they run, profile; `--all` adds earlier daemon runs; `--status running` is what is alive, `--status active` what is busy now (working, blocked, or running a command); `--machine` one machine's (a linked machine's name, this one's, or `here`), `--profile` the ones running as it (`work`: any machine's; `laptop2:work`: that machine's); together they are one machine and profile tab of the sidebar |
| `ptyro stop SESSIONS…` | stop, keeping them listed: an agent's turn is interrupted and it gets a moment to exit, then the process gets HUP, TERM and KILL |
| `ptyro kill SESSIONS… [-s N]` | kill now (SIGKILL, no chance to clean up), keeping them listed; `-s N` sends signal N instead |
| `ptyro rm SESSIONS… [--stop] [-y]` | forget ended sessions (they leave the list); a dormant agent asks first, its conversation forgotten (`-y` doesn't ask); a running one is refused, and `--stop` stops it first. Each is tried: a refusal is said, the rest go on, and the exit code is the first refusal's |
| `ptyro restart SESSIONS…` | run exited sessions again |
| `ptyro rename SESSION [NAME] [--title T]` | its name, the address you type to find it, and/or its title, what people read (`--title ""` clears it; it then shows what its program titles its window) |
| `ptyro resume SESSIONS…` / `hibernate SESSIONS…` | relaunch dormant agents / stop idle ones, keeping them resumable |
| `ptyro shell [WORKTREE] [--json] [--read [--scrollback [N]]]` | the worktree's quick terminal (one shell per worktree, or per directory outside one): attach with it in the TUI's drawer, print it as JSON, or print its screen (`--read`, which never starts one; an agent can read your terminal this way) |
| `ptyro shells [ls] [-w WS] [--all] [--json]` | your workspace's SHELLS (SPEC §23): numbered terminals of any command that belong to the workspace, not a worktree, by number (`Alt-1…9` in the TUI); a window's later panes are listed under it (`└.2`) |
| `ptyro shells new [-- CMD…] [-C DIR] [--slot N] [--scratch] [--private] [-n NAME] [--title T] [-w WS] [-d] [--json]` | start one in SHELLS, here (or `-C DIR`), with the lowest free number or `--slot N`, and attach (unless `-d`); `--scratch`: in a new, empty directory that goes with it |
| `ptyro shells go N [-w WS]` | attach with shell N shown (the same as `ptyro attach %N`); one lost in a restart starts again |
| `ptyro shells move N M [--workspace WS]` | give shell N the number M; a shell already there swaps with it |
| `ptyro shells split [S] [--down] [-d] [--json]` | split shell S's window (default: the one you're in) with a copy of it: a shell in the same directory, under the same profile, as a pane of the same number (`%3.2`), beside it or `--down` below it; at most 4 panes (SPEC §23.17); attaches unless `-d` (or inside a session) |
| `ptyro shells break S` | move a pane out of its window to the lowest free number (tmux's `break-pane`) |
| `ptyro shells join S N [--right]` | move shell S into window N as a pane, below that window's focused pane (`--right`: beside it; tmux's `join-pane`) |
| `ptyro shells loose S` | move a worktree's session into its workspace's SHELLS: it outlives its worktree |
| `ptyro shells adopt S [WORKTREE]` | move a shell from SHELLS into a worktree (default: the one its directory is in; refused across profiles) |
| `ptyro shells watch S [--done\|--activity\|--silence TIME\|--match PATTERN\|--off]` | tell you when its command ends, it prints, it goes quiet, or a line matches (`done` and `match` fire once) |

## The knowledge base

What ptyro keeps of your work, on this computer only: every Claude Code, Codex and Antigravity session as
it happens (what you asked, what the agent answered, one line a tool it ran). The long form is [`knowledge.md`](knowledge.md).

| Command | What it does |
|---|---|
| `ptyro recall [QUERY…] [-p PROJECT] [-k KIND,…] [--since AGE] [--before AGE] [--wrote you\|agent] [--machine MACHINE\|--here] [--as PROFILE\|all] [--meaning\|--words] [-l N] [--json]` | search everything kept (`--as`: only what that profile's agents see, its own and what is no profile's, as the Library's strip does; `all`, the default: everything. A first line on stderr says which; inside an agent's session the agent's own wall applies whatever `--as` says): words (all must match), `"a phrase"`, `prefix*` (3 letters), `-word`, and in the query `kind:session`, `project:NAME`, `since:7d`, `before:30d`, `agent:codex`, `workspace:work`, `file:PATH`, `wrote:you\|agent`, `by:meaning`; no words (only filters, or `*`): the newest of what they let through, each item once (`recall -p myrepo --since 7d`). Each hit: its address (`k:7f3k/12`), what it is, where and when, and the text around the match (`≈`: found by meaning). What is of the project you are in ranks higher. In a pipe, one hit a line; `--json` is the list of hits. **Every linked machine that is up is searched too**, its hits under its name (`laptop2:k:7f3k/12`) and mixed with this computer's; `--here` is this computer only, `--machine laptop2` (or `machine:laptop2` in the query) that one only. A machine that didn't answer is named on stderr (`(not searched: laptop2 is offline since 10:02)`) and the search still answers |
| `ptyro kb [status] [--json]` | whether it is on, what it holds by kind, the file and its size, how much can be found by meaning, how long sessions are kept, how many were forgotten, what was not kept and why (a forgotten session, an agent or a project kept out, a file too big), and, with `kb.inject` on, what agents were offered at their prompts: the last twenty, each with its session and what it pointed at |
| `ptyro kb show REF [--context N] [--json]` / `show REF --open` | open what a search found: `k:7f3k/12` is that piece with N pieces each side (2), `k:7f3k` the whole item; a linked machine's (`laptop2:k:7f3k/12`) is read there / `--open`: its source instead, a session in the TUI (resumed when it can be), a shell's commands in that shell (while ptyro still has it), a note in your editor (written back when you changed it), a file in your editor at the line of the piece (`$VISUAL`, `$EDITOR`; the line is given to vi and its kin, nano, emacs, VS Code and its kin, Helix, Zed and Sublime), a commit as `git show` in its repository |
| `ptyro kb recent [-k KIND,…] [-p PROJECT] [--wrote you\|agent] [--machine MACHINE] [--as PROFILE\|all] [-l N] [--json]` | the history (`--as` as for `recall`): what was kept, newest first, by day (UTC); `--machine`: a linked machine's instead of this computer's; `--wrote`: only what you wrote, or what agents did |
| `ptyro kb note [TEXT…\|-] [--title TITLE] [-p PROJECT] [--profile PROFILE] [--tag TAG]… [--edit] [--json]` | write a note: a Markdown file in the notes folder (`<data>/kb/notes/`), found first by every search and every agent's `recall`. No text (or `--edit`): your editor opens; `-`: the text from stdin. `-p`: the project it is about (default: none, a global note). `--profile`: only that profile's agents see it (default: every profile's). It prints the note's address and its file. Inside an agent's session it is that agent's note, as its `remember` tool writes it |
| `ptyro kb notes [-p PROJECT] [--wrote you\|agent] [--as PROFILE\|all] [--json]` | the notes (`--as`: the ones that profile's agents see), by project (`-p _global`: the ones about none), each with its address, who wrote it and when |
| `ptyro kb sync [ROOT…] [--machine M] [--confirm-removal] [--json]` | look again now: the notes folder is read (what you wrote, changed or deleted there by hand is found) and every project and folder of `kb ls` is looked at for files that changed; with names (or paths), only those roots. It waits until they are read and says what each holds. ptyro also looks by itself (the notes as they change, a project when an agent's turn ends in it, everything every `kb.sync_every`). A read that would remove more than 50 files and more than a quarter of a root keeps them and waits: `--confirm-removal` removes them |
| `ptyro ingest PATH… [-n NAME] [-p PROJECT] [--profile PROFILE] [--include GLOB]… [--exclude GLOB]… [--code] [--no-comments] [--no-commits] [--once] [--machine M] [--json]` | read a folder or a file into the knowledge base and keep reading it: its documents (by heading), its files' names, its source comments, a repository's commits; `--code` its source too (found by its words; it makes `kb.db` large). In a repository the files are git's own list (nothing `.gitignore` ignores); never a file of keys, one that isn't text, or one over `kb.max_file`; 50,000 files at most. It says what it will read, then what it read and what it did not keep. `--profile`: only that profile's agents find it. `--once`: read now, never again. A path that is read already (or inside something that is) is read again, with the options given. `--machine`: a folder on a linked machine, read there into its own knowledge base (the path is that machine's); `kb ls`, `kb sync`, `kb rm` and `ingest --history` take it too |
| `ptyro ingest gh:OWNER [--only A,B] [--except A,B] [--all] [--profile PROFILE] [--include GLOB] [--exclude GLOB] [--no-comments] [--code] [--no-commits] [--once] [--machine M] [--json]` | read a GitHub account (`--only` and `--except` together: those, less these; `--include`, `--exclude` and `--once` as for a folder, for every repository): its repositories are listed with `gh` (signed in as `--profile`; not signed in says `ptyro profile login P gh`), each cloned shallow into ptyro's data folder and read like a folder, cloned again only when its default branch moved; listed again every `kb.github_every` (6 h) or on `kb sync`. Archived repositories, forks, empty ones and one that is a project of yours (read from your checkout) are skipped. Each repository's row says what went wrong by kind (network, sign-in, access, stalled: a clone that writes nothing for 45 s is stopped); three network failures in a row stop the pass; a failed clone is tried again between listings after 5 minutes, then less often (never one refused for access or a sign-in: the next listing tries it). An account GitHub doesn't know says so (renamed or deleted?). Ingesting the same account again lists it now: `--only` and `--except` replace what it had, what you don't name stays, and `--all` starts again from every repository (`--all --except a`: all but `a`). `kb rm OWNER/REPO` leaves one out; `kb rm github.com/OWNER` drops the account, its repositories and their clones (a pass cloning then stops and keeps nothing) |
| `ptyro ingest --history [-a claude\|codex\|agy] [--profile PROFILE] [--since AGE] [--dry-run] [--machine M] [--json]` | read what your agents kept before ptyro did: every conversation in each profile's Claude Code and Codex folders, and in Antigravity's, that isn't kept yet. It says how many it found first (`--dry-run` stops there). Never one you forgot, a private session's, or one older than `kb.retain_days` |
| `ptyro kb ls [--machine M] [--as PROFILE\|all] [--json]` | what is read (`--as`: what that profile's agents may find): every project (while `kb.projects` is on) and every folder or file given to `ingest`, each with its files, commits and pieces, when it was last read, how far a read is, and what went wrong |
| `ptyro kb place ROOT PROFILE\|all\|auto [--machine M] [--json]` | say whose agents see a project or folder that has no pin: a profile, `all` for every profile's, or `auto` for the profiles' `match` rules again. With more than one profile, a root the rules place under none, or under several, is held (seen by no agent; `kb ls` and the Library's Sources say so) until you place it. Your choice outlives every read |
| `ptyro kb rm ROOT [--machine M] [-y] [--json]` | stop reading a folder or file and drop what was kept of it (asks first; your files aren't touched, and `ingest` brings it back). A project's own root goes with the project, with `[knowledge] enabled = false` in its `.ptyro.toml`, or with `kb.projects = false` |
| `ptyro kb forget --session SESSION [-y] [--json]` | forget everything kept of a session and make it private: nothing more of it is kept, and that can't be switched off again. It asks first |
| `ptyro kb forget REF… \| --query QUERY [-y] [--json]` | delete items and their text for good; nothing of them is kept again (a forgotten session's later turns are not read). Forgetting a note deletes its file. It says what will go and asks unless `-y`. A linked machine's item (`laptop2:k:7f3k`) is forgotten there. An agent can't forget |

## Scripting

| Command | Does |
|---|---|
| `ptyro send SESSIONS… TEXT [--no-enter] [--raw] [--wait-ready[=D]] [--wait [--timeout D] [--stall D]] [--json]` | type into sessions. `--wait-ready` waits for the input box (2m, or D). `--wait` reports how the turn ended. `--raw` sends keys as written (`\e`, `\r`, `\t`, `\xHH`) |
| `ptyro broadcast SESSIONS… TEXT [--no-enter] [--timeout D]` | one prompt to several, each once it's ready |
| `ptyro wait SESSIONS… [--for working\|blocked\|idle\|done\|error\|exit\|any-attention] [--match RE [--scrollback [N]]] [--timeout D] [--any] [--stall D] [--json]` | block until they get there (exit 0), time out (7) or exit first (5). Default `--for idle` |
| `ptyro read SESSION [--scrollback [N]] [--source auto\|terminal\|conversation] [--ansi] [--json]` | the screen or its scrollback (beyond memory, from the recording). A full-screen agent's scrollback is its conversation; `--source` picks |
| `ptyro events [-f] [--session S] [-l N] [--json]` | what happened; `--follow` streams every change as NDJSON |
| `ptyro status [SESSION] [--explain] [--json]` | what every agent is doing; `--explain`: why ptyro thinks so |
| `ptyro answer SESSION allow\|always\|deny` | answer a permission prompt without opening the session |
| `ptyro completions bash\|zsh\|fish\|elvish\|powershell` | the completion script (with live names) |

## Attention and notifications

| Command | Does |
|---|---|
| `ptyro mute SESSION\|project:P\|workspace:W [--for D] [--off]` | silence notifications (its row still shows when it wants you) |
| `ptyro notify test` | send a test through every channel and sink |
| `ptyro usage [--json]` | rate limits per profile (Claude, Codex, Antigravity) |
| `ptyro home [TARGET] [--missions\|--projects] [--xray FILTER] [--refresh] [--standup [--profile P]] [--second-opinion [--agent A]] [--put-away] [--restore] [--json]` | Mission Control: active Mission Cards (project, workspace, worktree/branch, agent/model, ctx%, diffstat, living goal, steps, subagents, collision/spin flags) above quiet projects, with every profile's usage (`--projects` switches to classic project-grouped rows). `TARGET` as a session opens its full Mission Dossier and honest Activity X-Ray (`--xray all\|commands\|files\|attention`, including merged subagent steps); as a project, unfolds its trail. `--refresh` refreshes clean-room Living Mission Briefs; `--standup` shows or refreshes the read-only Return-from-Away Executive Standup; `--second-opinion` asks a cross-vendor agent to review the session's bounded git diff; `--put-away` puts a hanging item away until it changes; `--restore` brings everything back |
| `ptyro ask QUESTION [--profile P] [--json]` | ask your fleet (read-only Chief-of-Staff) a question over one profile's live Mission Cards and knowledge base (`kb.db`), citing relevant sessions |

## Projects, worktrees, workspaces, profiles

| Command | Does |
|---|---|
| `ptyro project add [PATH] [-w WS] [--moved\|--separate]` / `ls` / `show [P]` / `rm P [--release] [-y]` | register (to the workspace the TUI showed last, unless `--workspace`) / list / inspect / forget repositories. The repository a session runs in registers by itself; `rm` keeps it from doing so again, and its worktrees stay on disk. Sessions running in it block `rm` (at a terminal it offers to let them go); `--release` lets them go on, outside any project |
| `ptyro project clone OWNER/REPO\|URL [--into DIR] [-w WS] [--pin PROFILE\|--no-pin] [--dry-run]` | clone a repository and add it as a project: `owner/repo` with `gh` (signed in as the profile), any other URL with `git`, both as the profile's git identity, with the repository's hooks off while it clones. Into `--into`, else `projects.clone_into` (a whole path), else the folder that holds most of your projects; pinned to `--pin`, else to the profile of the knowledge base's GitHub account for that owner; `--no-pin` pins it to none (cloned as the default profile). A folder that is there already, or that another clone is making, is refused (`project add` registers it); a clone that fails takes away only what it made. When the knowledge base reads the repository as part of an account (`ingest gh:OWNER`), it reads your checkout from then on and drops its shallow copy. `--dry-run` says where it would go |
| `ptyro project move P PATH` (`relocate`) | you moved a project's repository (`mv`, another disk, a symlinked path such as `~/external`): point the project at where it is now. It keeps its id, so its trust, pin, workspaces, sessions and worktree history stay; worktrees inside it move with it, ones elsewhere are linked to the new place (`git worktree repair`); running sessions keep running. Refused for another repository (no history in common, another remote) and for a copy (the old one still there). A project registered at `PATH` already (an older ptyro's `app-2`) is folded in: what it alone had (worktrees, sessions, trust, workspaces) is carried over, then it's forgotten. A project whose directory is gone and that ptyro found elsewhere shows `gone: it seems to have moved to …` in `project ls`/`show` and in `ptyro doctor`; `project add` there asks (`--moved` moves it, `--separate` adds it apart and stops asking) |
| `ptyro project rename P NEW` | rename a project: its slug, the address of its worktrees and sessions (`NEW/name`). Its worktrees' directories stay where they are; new ones go under the new name. `NEW` is a slug: `a-z 0-9 -`, at most 40 |
| `ptyro project trust [P] [-y]` / `untrust [P]` | review and trust a project's scripts |
| `ptyro project config [P] [--explain] [--json]` | the effective project config, and where each value came from |
| `ptyro project pin P PROFILE` · `unpin P` | pin a project to a profile |
| `ptyro wt new [-n NAME] [-p P] [--base REF] [--branch B [--existing]] [--pr N\|URL \| --issue N\|URL] [-a A [--prompt P [--draft]]] [--title T] [--profile P [--override-pin] [-y]] [--no-setup] [--no-fetch] [-d] [--json]` | create a worktree (optionally with an agent, attached to in a terminal unless `-d`) |
| `ptyro wt ls [-p P]` / `status [W]` | list worktrees / repository status |
| `ptyro wt run W [SCRIPT] [--attach]` / `open [W] [-e EDITOR]` | run a lifecycle script (`setup`, or a run script by name) / open in an editor |
| `ptyro wt rm W [--force] [-y] [--stop-sessions] [--keep-branch]` | remove safely: refuses, listing what would be lost (commit and push it first, or `--force` to discard it). Its directory is deleted, and its branch too if it is merged or the same as its pushed copy, otherwise kept (`--keep-branch`: always kept). Asks unless `-y` (`--force` asks again, after saying what would be lost) |
| `ptyro wt rename W [NEW] [--title T]` | its name, its address `project/NEW`, unique in its project, and/or its title, what people read (`wt new --title`, else its prompt, PR or issue; `--title ""` clears it). Its branch and its directory stay, so what runs in it carries on. The main checkout is always `@root`: only its title changes |
| `ptyro gc [--dry-run] [--json] [--scratch] [--keep-wt WT]…` | stale worktrees (gone, merged or squash-merged, unused; one with sessions running is left alone), biggest on disk first; asks for each: `r` removes it (refusing to lose work, as `wt rm` does), `k` keeps it (not offered again until it is unused for another `worktrees.stale_days`, or its branch moves on), ⏎ not now. `--keep-wt WT` keeps those and asks nothing. Then scratch shells' directories left behind with files in them: `d` deletes one. `--json` lists the worktrees; `--scratch` only the scratch leftovers (`--scratch --json`: those as JSON). It also names a project or folder the knowledge base can no longer read (its path is gone), with the command that drops it or reads it again |
| `ptyro ws ls\|new\|set\|rm\|rename\|add-project\|remove-project …` | workspaces: `new NAME [--profile P] [--notify all\|badge\|mute]`; `rm WS [-y]`: its sessions keep running and move to main, with the projects no other workspace has; `add-project WS PROJECT` / `remove-project WS PROJECT` put a project in one or take it out (it stays registered) |
| `ptyro profile new NAME [--adopt AGENT=DIR]… [--label L] [--color C] [--git-name N] [--git-email E] [--ssh-key FILE] [--match GLOB]…` | make a profile: `--adopt claude=~/.claude-work` uses a directory you have (claude, codex, opencode or gh), `--match 'github.com:acme/*'` pins the projects with such a remote to it |
| `ptyro profile ls` / `show P` / `env P` / `rename P NEW` / `rm P [--force] [-y]` | list / its dirs, identity and variables / what its sessions get (secrets named, not shown) / rename / delete it from your config, not its directories (refused while something uses it; `--force`: that falls back to `default`) |
| `ptyro profile login P TOOL` / `sync P` / `detect [--apply]` / `doctor [P]` | log in to `claude`, `codex`, `opencode` or `gh` as it (`agy` only as `default`: Antigravity keeps one account) / link its `share` files / find the multi-account setups you already have, and add them / check it. Edits keep your config's comments |

## Checkpoints

| Command | Does |
|---|---|
| `ptyro checkpoint ls [S\|W]` / `diff S N [M] [--stat]` / `restore S\|W [N] [--turn T] [-y]` | the worktree after every agent turn |
| `ptyro mcp` | the MCP server an agent is started with: the knowledge base's tools (`recall`, `recall_read`, and `remember` unless `[kb] remember = false`) for a session (started for it; you never run it) |

## Remote and phone

See [`remote.md`](remote.md).

| Command | Does |
|---|---|
| `ptyro pair [-n NAME] [--scope read\|approve\|control\|full] [--url URL] [--json] [--open]` | pair a phone or browser (turns the web app on first when it is off): a QR code with a one-time code (10 minutes; scope `full` by default, with a warning; a name that exists is replaced), then waits for the device; `--open` pairs this computer's own browser instead (inside WSL, the Windows one; it offers to have Windows trust ptyro's certificate first) |
| `ptyro devices [ls \| revoke ID [-y] \| push-test]` | paired devices |
| `ptyro machine [ls \| add (ssh://HOST \| CODE) [-n NAME] [--force] \| rm M [-y] \| hide M WS \| unhide M WS \| retry M \| update [M…] [--all] [-y] \| pair [--url URL]]` | other machines whose workspaces show here beside yours (`laptop2:work`, `laptop2:fix-flaky-test`): add one over ssh or with the code `machine pair` printed on it; they must run the same version, and `update` has those named (none: every one behind this machine's version) update their own ptyro, each checking the release there and upgrading its daemon live, even while its link is down for its version. `add --force` keeps one that doesn't answer now |
| `ptyro web [on\|off\|status] [--access tailscale\|localhost\|open] [--pair] [--json]` | the one switch for the web app: the daemon runs its server (always HTTPS, with a certificate ptyro makes or Tailscale's; phones trust ptyro's CA once, from `/ca.crt`), now and whenever it starts; on, off, or where it is and what to do next. `on` picks Tailscale if it is running here, else this computer only, unless `--access` or `[remote] access` says |
| `ptyro --remote HOST …` / `ptyro proxy` | any command against another machine's daemon / the bridge it runs there (`client.default_remote` keeps one) |

## Setup, config and the daemon

| Command | Does |
|---|---|
| `ptyro setup [-y] [--agents A,B] [--tools T,U] [--move] [--dry-run] [--json]` | set ptyro up: the checklist to install coding agents (Claude Code, Codex, Antigravity, OpenCode) and tools (git, GitHub CLI, Node.js) with what they need first, their logins, then (at a terminal) your accounts, preferences and repositories, with only what your config lacks written; `-y` asks nothing (the defaults, or what `--agents`/`--tools` name) and reports admin steps it can't do without a prompt; `--move` (with `-y`) also moves a ticked agent installed with npm or Homebrew to the recommended installer |
| `ptyro install NAME… [-y] [--move] [--dry-run] [--json]` | install agents or tools by name (`codex`, `opencode gh`), with their prerequisites. An agent installed another way is offered the move to the recommended installer; with `-y` it stays as it is unless `--move` |
| `ptyro update [NAME…] [--check] [-y] [--json] [--here]` | update the agents that have a newer version out (or those named), each the way it was installed (`claude update`, `npm install -g …@latest`), after showing the commands and asking; sessions running an updated agent keep the old version until they restart, and are named. `--check` looks for newer versions now and says what's out of date (`--json`: as JSON). ptyro also looks once a day by itself (`updates.check`; skip one with `updates.ignore`) and offers each at start-up, in the health badge, on the web's Health page and in `ptyro doctor` (a new ptyro also once as a desktop notification, `updates.notify`). Updating ptyro upgrades the daemon live, every open TUI restarts into the new ptyro with its view kept, and the machines linked here on an older ptyro are offered too, each updating itself (`--here`: this machine only) |
| `ptyro login [NAME…] [--check] [--json]` | log in to the agents and the GitHub CLI, one account each: each not logged in yet runs its own sign-in here (a browser page, or a link and a code), confirmed by its own status command; ptyro never sees a credential. `--check` only says where each stands (exit 1 when one is logged out), `--json` as JSON. Setup ends with these logins. More accounts: `ptyro profile login` |
| `ptyro about [--json]` | which ptyro this is: version and protocol, the repository, licence, build, where config, data, logs and the socket live, the daemon and web app, the tools found, and a block to paste into a bug report |
| `ptyro doctor [--quick] [--json] [--fix]` | diagnose agents, logins, hooks, terminal, tmux, daemon, git, and settings ptyro no longer reads (retired keys, keys bound to actions it no longer has, a default agent it no longer has), and what an older ptyro left behind (the `chat.db` of chats, removed 2026-12-08), each with its fix. `--fix` makes the fixes that change a config file, each file copied aside first (`config.toml.bak-YYYYMMDD-HHMMSS`, private; the newest five kept), and says where, and deletes a leftover `chat.db`; the health badge and the web's Health page do the same |
| `ptyro config path\|check\|show\|edit [KEY]` | your config; `edit` opens `$EDITOR` (at that setting) and validates |
| `ptyro config list [SECTION] [--changed] [-p P] [--json]` | every setting with its value and where it comes from (default, your config, `.ptyro.toml`, `.ptyro.local.toml`); `SECTION` is `ui`, `remote`… or a key prefix |
| `ptyro config get KEY [--explain] [-p P] [--json]` | one value, bare for scripts; `--explain`: what it does, its default, where it is set, when a change applies |
| `ptyro config set KEY VALUE… [-p P [--shared]]` | change a setting: checked first, the file's comments kept, live where it can be; words make a list or a command (after `--` if one starts with a dash); `-p P` (a project's name or path, `.` for the one you're in) writes your `.ptyro.local.toml`, `--shared` the committed `.ptyro.toml` |
| `ptyro config unset KEY… [-p P [--shared]]` | back to the default |
| `ptyro config add COLLECTION [NAME] [FIELD=VALUE…]` / `rm COLLECTION NAME [-y]` / `rename COLLECTION FROM TO` (each with `[-p P [--shared]]`) | an agent, editor, key binding, notification service (`notifications.sinks`, `type=ntfy url=…`), run script or prompt |
| `ptyro config schema [-p P]` | every setting's description as JSON, for tools that build forms |
| `ptyro daemon start [--foreground]` / `status [--json]` / `logs [--lines N] [-f]` | the background daemon (it starts by itself); `status` includes its health |
| `ptyro daemon stop\|restart [--hibernate] [--force]` | stop it; `--hibernate` brings resumable agents back dormant |
| `ptyro daemon upgrade [--binary PATH] [--json]` | switch the running daemon to a new binary without stopping sessions; exits 1 if it rolled back |
| `ptyro daemon install-service\|uninstall-service [--dry-run]` | start the daemon at login (systemd user unit / launchd agent) |
| `ptyro uninstall [--dry-run] [--yes] [--delete-work] [--keep-config] [--keep-data] [--keep-binary] [--delete-notes] [--purge-refs] [--json]` | take ptyro off this computer: shows what goes and what stays, asks (typing `delete` when worktrees have uncommitted work), stops the daemon, removes worktrees, directories, the login service, shell lines and the binary installed by hand ([`docs/uninstall.md`](uninstall.md)) |

## Exit codes

| Code | Meaning |
|---|---|
| `0` | ok (`wait`: got there) |
| `1` | error (`doctor`: found a problem; `daemon upgrade`: rolled back) |
| `2` | usage: bad arguments or values |
| `3` | not found |
| `4` | ambiguous: a name, handle or selector matched several, or a removal was given words from a title instead of an address (the message lists the candidates) |
| `5` | conflict: unsaved work, a question needing `--yes` (a removal, a profile) / `--override-pin`, or (`wait`) the session exited first |
| `6` | untrusted scripts |
| `7` | timeout (`wait`, `send --wait-ready`), or `--stall` saw no output |
| `8` | no daemon |
| `9` | the daemon speaks another major protocol version: run `ptyro daemon restart --hibernate` (within a major version, `ptyro daemon upgrade` switches live) |
