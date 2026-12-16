# ptyro vs the field (as of 2026-12-16)

Honest comparison for the marketing site. Every product fact was read on 2026-12-16 from the primary source listed per product ([V] = primary source read that day, [S] = secondary, [U] = unverified). `?` means the fact was not found in the docs read, not that the product lacks it. Machine-readable twin: `compare.json`.

## How to read this fairly

Read 'unknown' as 'not found in the docs or repo read on 2026-12-16', never as 'the product lacks it'. An independent fact-check on 2026-12-16 found many unknowns that the products' own docs answer (T3 Code, Agent of Empires, workmux, Orca, tuios); those cells were re-read and filled. Remaining unknowns are cells whose docs were not found or not verified. The matrix compares what each product documents today, not roadmaps. ptyro's column was checked cell by cell against its README, docs/commands.md and ROADMAP at version 0.0.109; ptyro features that were removed are marked no, and ones only partly left are marked partial. Star counts come from the GitHub API on 2026-12-16 and measure attention, not quality. Two counts are unusually high and cannot be checked for organic growth: Orca's 188k (about 108k six weeks earlier, per the star-history chart) and T3 Code's 102k. herdr is a fast-moving target with a desktop app, phone apps and mods that ship separately from its TUI; check its site before relying on any cell. T3 Code is the closest rival on phone access and was missing from the first version of this comparison; it documents push and approvals on the phone. Several products here were acquired, renamed or closed in the past weeks (see 'Also considered'), so cells age quickly. Different products solve different problems: Claude Code's built-in tools are the simplest choice for Claude-only users, and tmux plus scripts is enough for many people.

## Where ptyro stands out

- Worktree lifecycle in one tool: one worktree per task, ignored files and a setup script handled, removal that lists what would be lost, plus a gc of merged and squash-merged ones.  
  Matrix rows: Creates a git worktree per task; Copies .env / ignored files and runs a setup script in the new worktree; Removal refuses to lose unpushed or uncommitted work; stale-worktree cleanup.  
  Caveat: Not unique piece by piece: Claude Code's --worktree copies .worktreeinclude files and sweeps stale worktrees (and had a shared-worktree deletion bug, fixed in 2.1.346); workmux has files.copy and post_create; Agent of Empires has on_create hooks; T3 Code has setup actions and keeps worktrees with local changes; tuios and herdr have safe-cleanup flows. We found no setup script or .env copy for herdr. What we did not find elsewhere is the gc of squash-merged worktrees, which is not proof they lack it.
- Profiles: work and personal agent accounts, git identity, SSH keys and secrets kept apart per repository or workspace, with a prompt before anything crosses over.  
  Matrix rows: Separate accounts, git identity, SSH key and secrets per repo or workspace.  
  Caveat: Profiles prevent accidents; they are not a security sandbox. Agent of Empires has profiles (settings and session lists per context) and T3 Code splits Claude/Codex accounts per instance, but we found none that also keep git identity, SSH keys and secrets apart; we did not test them.
- Phone access that is a self-hosted web app: served by your own daemon over Tailscale or localhost (or open, if you choose), QR pairing, scoped devices, no account and no ptyro-run relay (web push goes through the browser's push service), for any program running in a terminal session, with Allow/Deny on permission prompts answered on your own machine.  
  Matrix rows: Self-hosted phone/browser access with no vendor in the middle; Answer permission prompts from the phone.  
  Caveat: Not unique. T3 Code (102k stars) also pairs by LAN, Tailscale or QR, with native iOS and Android apps that push when an agent needs approval or input (background push needs a T3 Connect account), desktop apps and a PR button; Agent of Empires has a web dashboard with push too; herdr, Orca, cmux and Paseo have native phone apps too, and they are more polished. T3 Code is a thread UI over agent protocols (its easy path uses an account relay), ptyro hosts real terminals. ptyro's phone app has not been run on a real phone by hand yet (README Status).
- A local knowledge base tied to where the work runs: agent sessions, notes, project documents, commit messages and shell commands searchable by you and by your agents, redacted, per profile, with private sessions that leave nothing behind.  
  Matrix rows: Searchable memory of past agent sessions, notes and projects (also for agents).  
  Caveat: Recalling past agent sessions is a crowded niche: Claude Code's auto memory, Codex memories, claude-mem, agentmemory and funes all do versions of it, and funes ranks results with a reranker where ptyro has no published retrieval evaluation. ptyro's difference is the sources and the per-profile separation, not the idea. None of the others, in the docs read, ties it to a session host with worktrees and profiles.
- CLI, TUI and web are all complete and kept in parity by a CI check, so anything you can do at the keyboard you can do from the phone, and vice versa.  
  Matrix rows: CLI, TUI and web app all complete.  
  Caveat: Parity is about ptyro's own surfaces; herdr, T3 Code and Orca have a native desktop GUI that ptyro does not.
- Scriptable by design: wait, send --wait and events --follow with --json, so a script or an agent can drive other agents.  
  Matrix rows: CLI with --json for the actions; Wait / send / events so scripts or agents can drive agents.  
  Caveat: T3 Code (t3 thread --wait --json), herdr, tuios and Orca have comparable or richer agent-to-agent APIs; this is par, not a win.

## Where ptyro has gaps

- A well-used personal project: its author uses it daily and it is under heavy active development, but it is version 0.0.109 (first commit 2026-10-21), one maintainer, so your mileage may vary. The README says every milestone is built and tested, mostly against scripted fake agents; daily use is mainly Claude Code on Linux.
- Not run by hand yet: the phone app on a real phone, and macOS (README Status). CI runs on Linux and macOS.
- No native Windows: ptyro runs inside WSL2 (native build removed 2026-11-18; its daemon keeps WSL running while agents work). herdr, tuios, Orca, T3 Code and Claude Code run natively on Windows.
- No native phone app and no desktop GUI app. The phone app is a web app; T3 Code, herdr, Orca and cmux ship native apps.
- No plugin or extension system and a tiny community; herdr lists 1,507 mods and 55.6k stars, T3 Code has 102k stars.
- No chat-style agent view, no Slack/Linear/GitHub connectors and no scheduled automations; Orca, T3 Code and cmux ship some of these.
- No built-in commit/PR flow, no fan-out-and-compare, no recipes, no change sets: these were built and then removed on 2026-11-17. What is left is broadcast, a read-only second opinion on a diff and checkpoints; Claude Code's /rewind and T3 Code's turn diffs cover similar ground. tuios has fan-out and review today; workmux, Orca and T3 Code have fan-out or PR flows too.
- No container or Docker sandbox. Profiles are not a security boundary. Agent of Empires and workmux offer sandboxes.
- Status quality varies by agent: Claude Code is the best supported; other agents may show less detail, and any other program just runs.
- No company, funding or support contract behind it.
- Processes cannot survive a reboot in ptyro, herdr or any peer; ptyro resumes the same conversation, as herdr does.

## Where others stand out

- **herdr**: Native Windows, native desktop app and official phone apps; About 10x the community on stars, and a real plugin/mod ecosystem; More agents covered; a funded team behind it; Faster release cadence of previews; many more users reporting bugs, so more battle-tested.
- **T3 Code**: Native phone and desktop apps, Windows, a PR button and any ACP agent; A far bigger community and a polished multi-surface product.
- **tuios**: Fan-out, review, a task board and held approvals exist today; ptyro removed its own fan-out/compare/review on 2026-11-17; Windows native.
- **Agent of Empires**: Docker sandboxing exists; ptyro has none; A plugin system and opt-in rate-limit failover; ptyro has neither; Bigger community (5.5k stars vs a new project).
- **workmux**: Sandboxing; lower commitment (a small tool over tmux); Works inside the multiplexer people already use (incl. Zellij).
- **claude-squad**: Larger user base; simpler mental model.
- **cmux**: A real GUI terminal with a browser pane and chat tabs; Bigger community; an iPhone app in beta; a remote daemon.
- **Orca**: GUI, Windows, native mobile apps, a plugin marketplace, chat UI, connectors and automations; A funded company and a huge reported community.
- **Claude Code (built-in)**: No install, first-party status accuracy, official mobile app, Windows native, polished PR flow, sandboxing, plugins; Supported by the vendor.
- **tmux / Zellij + git worktree + scripts**: Maturity, ubiquity, composability; nothing to learn that you do not know.

## Products

### ptyro
- URL: https://github.com/nealhardesty/ptyro
- Kind: Terminal-native daemon + CLI + TUI + web app for coding agents
- Licence: MIT
- Platforms: Linux, macOS, Windows via WSL2 (native Windows removed 2026-11-18; the daemon keeps WSL running while agents work)
- Summary: A background daemon owns every agent session (own PTY and emulator, no tmux). One git worktree per task, profiles that keep accounts apart, agent status from the agents' own hooks, a self-hosted phone web app, and a local knowledge base of past agent sessions. Version 0.0.109, first commit 2026-10-21.
- Strengths: Worktree lifecycle: new branch, .env and ignored files copied (.worktreeinclude), setup script after you trust it, removal refuses to lose unpushed work, gc of stale worktrees; Profiles: agent accounts, git author, SSH key, gh login and secrets kept apart per repo or workspace; CLI, TUI and web app all complete and kept in parity by a CI check; Self-hosted phone web app (Tailscale/HTTPS, QR pairing, scoped devices) that answers permission prompts; no account, no ptyro-run relay (web push uses the browser's push service); Knowledge base: agent sessions, notes, project docs and commits searchable by you and by your agents (recall/remember tools), redacted, kept in a separate local file; Scriptable: wait/send/events with --json; Mission Control home view; checkpoints after every agent turn
- Sources: https://github.com/nealhardesty/ptyro [V 2026-12-16]

### herdr
- URL: https://herdr.dev
- Kind: Agent-aware terminal runtime (Rust TUI + server), plus a native desktop app and phone apps
- Licence: Apache-2.0 (app, herdr-core and TUI per herdr.dev/about)
- Platforms: macOS (Apple silicon), Linux (x86_64, arm64), Windows (x86_64); iPhone, iPad, Android apps
- Summary: 55,650 stars (GitHub API), created 2026-03-27. Last stable release v0.9.5 on 2026-10-14; previews since, the newest 2026-12-05. A background server keeps terminals alive; after a restart it restores layout and resumes supported agent sessions (processes themselves do not survive). Status is working/blocked/idle, from integrations and per-agent screen-detection manifests; OSC 7501 is honoured on master since 2026-12-05 and in that preview build, not in any stable release. Several SSH machines in one agent list. Free official phone apps connect to herdr-core over SSH/Tailscale. 1,507 mods and 757 layouts listed on herdr.dev. The desktop app (reported 2026-10-30) and the TUI are separate clients: agents started in the TUI do not appear in the phone app.
- Strengths: Huge mindshare: 55.6k stars, 4.5k forks, 565 open issues; Windows support (x86_64, generally available per its install page with documented limitations) and a native desktop app; Official free iPhone/iPad/Android apps, no account, direct over SSH; Plugin/mod ecosystem (herdr.dev lists 1,507 mods and 757 layouts); 27 agents named on its agents page (23 supported by herdr, 5 by the agent itself, one in both); JSON socket API and CLI that agents use to drive each other; agent skill shipped; Funded: a $6M seed led by Bessemer, announced on herdr's own blog on 2026-09-08 (open source, Apache-2.0, hiring closed)
- ptyro stands out on: No identity profiles found in its docs; No project/worktree setup scripts or .env copy found (it has worktree open/create/remove commands per its changelog); No knowledge base or cross-session memory found; No web client found: the phone apps are SSH-based apps, and they do not see agents started in the TUI; No stable release since 2026-10-14 (nine weeks; previews only)
- Stands out against ptyro on: Native Windows, native desktop app and official phone apps; About 10x the community on stars, and a real plugin/mod ecosystem; More agents covered; a funded team behind it; Faster release cadence of previews; many more users reporting bugs, so more battle-tested
- Sources: https://api.github.com/repos/herdrdev/herdr [V 2026-12-16], https://github.com/herdrdev/herdr/releases [V 2026-12-16], https://raw.githubusercontent.com/herdrdev/herdr/master/README.md [V 2026-12-16], https://raw.githubusercontent.com/herdrdev/herdr/master/CHANGELOG.md [V 2026-12-16], https://herdr.dev/about [V 2026-12-16], https://herdr.dev/mobile [V 2026-12-16], https://herdr.dev/docs/agents/ [V 2026-12-16], https://herdr.dev/changelog [V 2026-12-16], https://herdr.dev/blog/herdr-raised-a-seed/ [V 2026-12-16], https://zeli.app/story/50298436.md [S 2026-12-16]

### T3 Code
- URL: https://github.com/pingdotgg/t3code
- Kind: Open-source control plane for coding agents: desktop apps, a web app and native phone apps (TypeScript)
- Licence: MIT (trademark carve-out)
- Platforms: macOS, Windows, Linux desktop; t3 CLI that serves a web app; hosted web app; iOS and Android apps
- Summary: 102,732 stars (17,258 forks, created 2026-02-08), v0.1.16 on 2026-12-12. Runs the agents on your machine behind one interface: Claude Code, Codex, OpenCode, Grok Build, Antigravity, Kiro, Pi and any ACP agent, on your own subscriptions. One thread per task, optionally in its own worktree; review the diff, then commit, push and open a pull request with a button. Remote access by LAN (link or QR), Tailscale, or an account-linked relay (T3 Connect); new devices can require approval with a 10-minute code. Documented extras: a background service (t3 service install), iOS/Android push for finished, failed and needs-approval agents, a scriptable t3 thread CLI, and delegate_task to hand work to other agents. The closest rival to ptyro on phone access. Whether the stars are organic cannot be proven.
- Strengths: Native iOS and Android apps plus desktop apps and a web app; LAN, Tailscale and QR pairing, device approval and a 30-day re-pair expiry; A thread UI with a diff, commit, push and PR button; hand a task from one agent to another; Any ACP agent; huge reported community (102k stars) and a company behind it (T3 Tools, Inc., per its README)
- ptyro stands out on: Agent threads are protocol-driven, not an agent's own TUI; it also has integrated host terminals, but ptyro's sessions are real terminals for any program (README, terminal.md); No per-workspace identity profiles (only separate Claude/Codex accounts) or knowledge base found in its docs; The easy remote path is an account-linked relay (T3 Connect); whether it is end-to-end encrypted is not stated; Background push notifications need a T3 Connect account (direct LAN and Tailscale connections do not push)
- Stands out against ptyro on: Native phone and desktop apps, Windows, a PR button and any ACP agent; A far bigger community and a polished multi-surface product
- Sources: https://github.com/pingdotgg/t3code [V 2026-12-16], https://api.github.com/repos/pingdotgg/t3code [V 2026-12-16], https://t3.codes [V 2026-12-16], https://github.com/pingdotgg/t3code/blob/main/docs/user/remote-access.md [V 2026-12-16]

### tuios
- URL: https://github.com/Gaurav-Gosain/tuios
- Kind: Terminal multiplexer / window manager (Go) with an agent inbox
- Licence: MIT
- Platforms: Linux, macOS, Windows, FreeBSD, OpenBSD (release binaries)
- Summary: 6,985 stars, v0.13.3 released 2026-11-16 (a security release), repo pushed daily. A daemon-backed multiplexer with an Inbox for approvals, questions and finished turns across sessions and machines, OSC 7501 program status, integrations for 19 harnesses (24 agent CLIs detected), helper agents, a task board that runs from a card to a pull request, fan-out to several agents, worktree creation per agent, live daemon upgrades. An experimental Android app (Inbox, answer approvals) and an experimental desktop window (guios) are listed in its README.
- Strengths: Agent Inbox with approvals and questions across machines; one-key approvals for Claude Code, opencode, Kilo, Qwen Code; OSC 7501 from any program; integrations for 19 harnesses; tuios fan (one prompt, several agents), a review view and a task board; Binaries for Windows, FreeBSD and OpenBSD; live daemon upgrade keeps panes running; tmux shim so tools that drive tmux (Claude agent teams) work
- ptyro stands out on: No profiles or per-repo identity found; No knowledge base found; Its phone app and desktop window are experimental; a Web Terminal exists, its use was not verified; v0.13.3 fixed four privately reported security issues (a removed paired device kept SSH access, memory and connection exhaustion, hooks inheriting a pane's environment); no release since despite daily commits
- Stands out against ptyro on: Fan-out, review, a task board and held approvals exist today; ptyro removed its own fan-out/compare/review on 2026-11-17; Windows native
- Sources: https://api.github.com/repos/Gaurav-Gosain/tuios [V 2026-12-16], https://raw.githubusercontent.com/Gaurav-Gosain/tuios/main/README.md [V 2026-12-16], https://github.com/Gaurav-Gosain/tuios/releases [V 2026-12-16]

### Agent of Empires
- URL: https://github.com/agent-of-empires/agent-of-empires
- Kind: tmux-based agent session manager (TUI + web)
- Licence: MIT
- Platforms: Linux, macOS; Windows only via WSL2
- Summary: 5,502 stars, v1.28.0 on 2026-12-11 (roughly weekly releases). Sessions are plain tmux sessions; adds worktrees, optional Docker sandboxing, status detection, a diff review, a plugin system, opt-in rate-limit failover to another account (host Claude sessions only), an MCP server for session-to-session prompts, and a web dashboard (aoe serve) with a phone view. Supports Claude Code, OpenCode, Mistral Vibe, Codex CLI, Gemini CLI, Pi.dev, Copilot CLI, Factory Droid.
- Strengths: Plain tmux underneath: attach with tmux, nothing new to trust; Optional Docker sandbox; Web dashboard with phone view; Plugin system; MCP tools for agent-to-agent prompts with wait; Active, roughly weekly releases
- ptyro stands out on: Needs tmux; sessions die with the tmux server (reboot); No profiles or knowledge base found
- Stands out against ptyro on: Docker sandboxing exists; ptyro has none; A plugin system and opt-in rate-limit failover; ptyro has neither; Bigger community (5.5k stars vs a new project)
- Sources: https://github.com/agent-of-empires/agent-of-empires [V 2026-12-16], https://api.github.com/repos/agent-of-empires/agent-of-empires [V 2026-12-16], https://github.com/agent-of-empires/agent-of-empires/releases [V 2026-12-16]

### workmux
- URL: https://github.com/raine/workmux
- Kind: git worktree + tmux window manager for parallel agents (Rust)
- Licence: MIT
- Platforms: Not listed in README; installs via brew, cargo, mise, Nix, script
- Summary: 3,120 stars, v0.1.288 on 2026-12-14. workmux add makes a worktree plus a tmux window; workmux merge merges and cleans up. Agent status shown in tmux window names; a dashboard TUI; agents can run in Docker, Podman, Apple Container or Lima VMs. tmux by default, also kitty, WezTerm, Zellij and (experimental, 2026-11) Rex; Jujutsu support.
- Strengths: Tiny, composable: builds on tmux you already use; Merge-and-cleanup in one command; Container/VM sandboxing; Very active releases
- ptyro stands out on: No own daemon: relies on tmux for persistence; No web/phone app found; No profiles or knowledge base found
- Stands out against ptyro on: Sandboxing; lower commitment (a small tool over tmux); Works inside the multiplexer people already use (incl. Zellij)
- Sources: https://github.com/raine/workmux [V 2026-12-16], https://api.github.com/repos/raine/workmux [V 2026-12-16], https://github.com/raine/workmux/releases [V 2026-12-16]

### claude-squad
- URL: https://github.com/smtg-ai/claude-squad
- Kind: tmux + git worktrees TUI (Go)
- Licence: AGPL-3.0
- Platforms: Not stated; needs tmux and gh
- Summary: 8,985 stars; latest release v1.0.20 on 2026-08-20; last push 2026-11-13. The original simple model: each session is a tmux session in its own worktree. Claude Code, Codex, Gemini, Aider (OpenCode and Amp in the description).
- Strengths: Simple and well known (9k stars); Works with several agents
- ptyro stands out on: Needs tmux, no web/phone; Slower release pace than newer tools (last release 2026-08-20)
- Stands out against ptyro on: Larger user base; simpler mental model
- Sources: https://github.com/smtg-ai/claude-squad [V 2026-12-16], https://api.github.com/repos/smtg-ai/claude-squad [V 2026-12-16]

### cmux
- URL: https://github.com/manaflow-ai/cmux
- Kind: Ghostty-based native macOS terminal with agent notifications, chat tabs and a remote daemon (Swift)
- Licence: App GPL-3.0-or-later; server parts Business Source License 1.1 (README); optional paid Pro tier
- Platforms: macOS only; iPhone app (beta)
- Summary: 29,209 stars; v2.0.0 released today (2026-12-16). A native macOS terminal with vertical tabs, notification rings (OSC 9/99/777 or cmux notify), a scriptable browser pane; 2.0 adds ACP chat tabs for Claude Code, Codex, OpenCode and Pi, an SSH remote daemon (cmuxd-remote) and an iPhone app (beta on TestFlight with Pro early access, per its README and docs) that mirrors agent chats and terminals over Tailscale/LAN. Persistence (re-read 2026-12-16): quitting restores layout, scrollback and supported agent sessions, but live processes do not survive unless you opt into cmux local-tmux or local-zellij; neither survives a logout or reboot. The v2.0.0 notes do not change this.
- Strengths: Polished native macOS terminal built on Ghostty; Scriptable in-app browser pane for agents; Strong community (29k stars); Remote Mac/Linux machines over SSH or Tailscale in the sidebar; iPhone app (beta, Pro early access)
- ptyro stands out on: macOS only; Live processes do not survive quitting the app unless you opt into cmux local-tmux or local-zellij (its README and docs, 2026-12-16); It follows Claude Code's --worktree in the sidebar, but we found no worktree management of its own
- Stands out against ptyro on: A real GUI terminal with a browser pane and chat tabs; Bigger community; an iPhone app in beta; a remote daemon
- Sources: https://github.com/manaflow-ai/cmux [V 2026-12-16], https://api.github.com/repos/manaflow-ai/cmux [V 2026-12-16], https://github.com/manaflow-ai/cmux/releases/tag/v2.0.0 [V 2026-12-16], https://cmux.com [V 2026-12-16]

### Orca
- URL: https://github.com/stablyai/orca
- Kind: Open-source desktop app (Electron/TS) to run a fleet of CLI agents in worktrees, with mobile apps
- Licence: MIT
- Platforms: macOS, Windows, Linux desktop; iOS and Android apps
- Summary: GitHub reports 188,474 stars (repo created 2026-03-17). The star-history chart (secondary, about 15-day sampling) reads roughly 108k on 2026-10-29, 124k on 11-14, 146k on 11-30 and 187k on 12-16, consistent with an earlier 122k figure; GitHub's stargazer timestamps are not reachable here, so organic growth cannot be proven and the count is attention, not users. v1.4.312 released 2026-12-16, roughly daily releases. YC-backed (Stably AI). Splits tasks into worktrees, works with any CLI agent on your own subscription, SSH hosts and remote servers, bots that take requests from Slack, Linear, GitHub and others, a chat UI, automations, usage tracking with account auto-switch, a plugin marketplace, and iOS/Android apps.
- Strengths: Desktop GUI on all three OSes plus phone apps; Worktree per task; Any CLI agent, bring your own subscription; Bots, chat UI, automations and a plugin marketplace; Very active releases (a pace only agent-written code sustains)
- ptyro stands out on: A GUI app, not a terminal-native daemon you reach over SSH (not verified in detail); ~8.0k open issues and ~5.9k open PRs on GitHub (2026-12-16): triage strain is plausible (counts only)
- Stands out against ptyro on: GUI, Windows, native mobile apps, a plugin marketplace, chat UI, connectors and automations; A funded company and a huge reported community
- Sources: https://github.com/stablyai/orca [V 2026-12-16], https://api.github.com/repos/stablyai/orca [V 2026-12-16], https://orca.dev [V 2026-12-16], https://trendshift.io/repositories/26256 [S 2026-12-16]

### Claude Code (built-in)
- URL: https://code.claude.com/docs/en/agent-view
- Kind: First-party: agent view, --worktree, Remote Control
- Licence: Proprietary (subscription quota)
- Platforms: macOS, Linux, Windows; Claude iOS/Android apps and claude.ai/code for Remote Control
- Summary: 2.1.349 (2026-12-16). claude agents (agent view) lists background sessions run by a supervisor that survive closing the terminal; still labelled research preview on its docs page, with claude agents --json documented as the supported way to read session state from outside (the feature itself is a research preview). claude --worktree NAME, --worktree '#1234' from a PR, .worktreeinclude to copy ignored files. Remote Control connects the Claude app or claude.ai/code to a local session (Pro/Max/Ultra/Team/Enterprise; API keys not supported; outbound HTTPS via Anthropic, no inbound ports); server mode can spawn worktrees, default capacity 32.
- Strengths: First-party knowledge of Claude's state; PR/CI-aware grouping, peek and reply; Worktree handling: PR checkout, .worktreeinclude, locks, stale sweep; Remote Control with push notifications, no setup; Zero extra software; Per-prompt checkpoints: /rewind restores the files Claude edited (not shell-made changes)
- ptyro stands out on: Claude only; Remote Control goes through Anthropic and needs a claude.ai subscription; Agent view is a research preview; Shutting down the machine stops sessions; the docs say deleting a session in agent view removes its worktree including uncommitted changes, and 2.1.346 fixed a bug where it also deleted a worktree another session uses
- Stands out against ptyro on: No install, first-party status accuracy, official mobile app, Windows native, polished PR flow, sandboxing, plugins; Supported by the vendor
- Sources: https://code.claude.com/docs/en/agent-view [V 2026-12-16], https://code.claude.com/docs/en/remote-control [V 2026-12-16], https://code.claude.com/docs/en/worktrees [V 2026-12-16], https://code.claude.com/docs/en/changelog [V 2026-12-16]

### tmux / Zellij + git worktree + scripts
- URL: https://github.com/tmux/tmux
- Kind: Do-it-yourself with general multiplexers
- Licence: tmux ISC; Zellij MIT
- Platforms: Linux, macOS (WSL for Windows)
- Summary: tmux 3.8a released 2026-12-09 (50,924 stars); Zellij v0.46.1 released 2026-11-24 (36,640 stars; adds a `zellij events` command that streams events as JSON). git worktree add plus a shell script gets you a lot. No agent awareness in a release yet: tmux master (the coming 3.9) exposes an OSC 7501 program status as formats and can forward it, off by default; Zellij plugins not checked.
- Strengths: Zero new dependency, total control, decades of stability; Huge ecosystem and documentation; Free
- ptyro stands out on: No agent status, no attention routing, no safe worktree removal, no phone approvals: you script them
- Stands out against ptyro on: Maturity, ubiquity, composability; nothing to learn that you do not know
- Sources: https://api.github.com/repos/tmux/tmux [V 2026-12-16], https://api.github.com/repos/zellij-org/zellij [V 2026-12-16], https://github.com/zellij-org/zellij/releases [V 2026-12-16], https://github.com/tmux/tmux/blob/master/CHANGES [V 2026-12-16]

### Also considered

- **Conductor**: Acquired by Meta (announced 2026-11-04; TechCrunch). The first notice said Cloud would shut down on 2026-11-20 and the local app would keep working into early 2027. On 2026-11-13 Conductor's own changelog (0.94.2, 'Conductor is back') opened with 'Conductor isn't shutting down' and the team is building again; releases continue (0.105.0 on 2026-12-11). Secondary reports of stopped sign-ups and a fixes-only Mac app describe the earlier plan and were not found on a primary page, so they are not stated here. (https://www.conductor.build/changelog/0.94.2-conductor-is-back, V (Conductor changelog, TechCrunch))
- **Codex CLI (OpenAI)**: Apache-2.0, 138,792 stars, rust-v0.178.0 released 2026-12-15. OpenAI's command reference documents a global --worktree flag ('Start in a new managed Git worktree'), `codex agents` (Stable, an agent command center on a shared local or remote server) and `codex remote-control` (Experimental). An earlier version of this page wrongly said they were undocumented. (https://learn.chatgpt.com/docs/developer-commands?surface=cli, V)
- **GitHub Copilot CLI**: v1.0.128 (2026-12-16). Remote control of local sessions: GitHub's changelog of 2026-04-13 announced `copilot --remote` / `/remote` in public preview, and a GitHub changelog post titled 2026-05-18 says it became generally available on mobile, web and VS Code (title seen in search, page not fetched). The steer-remotely docs page (`/remote`, off by default) carries no stage label, and the CLI changelog shows `--remote` removed and restored along the way, so check the current flag before relying on it. `copilot --host-environment` appears in the 1.0.128 changelog. (https://raw.githubusercontent.com/github/copilot-cli/main/changelog.md, V (changelog) / S (GA title))
- **Cursor (now Grok Build)**: SpaceX announced its acquisition of Cursor on 2026-08-14 (cursor.com blog). cursor.com now shows the banner 'Cursor is now Grok Build' and its 2026-12-07 changelog entry has teams mention @Build in Slack and Teams. The 2026-11-30 rename date comes from secondary outlets only; no primary page gives it. (https://cursor.com, V (banner, changelog) / S (rename date))
- **Google Jules**: Winding down: read-only since 2026-11-11 and winding down on 2026-12-31 (Jules changelog); Google points to the Antigravity CLI for export. A cloud-only agent from a large vendor, ended within about a year of release. (https://jules.google/docs/changelog, V)
- **Paseo**: 28,233 stars, v0.21.5 (2026-12-15), Apache-2.0 per its LICENSE and README. Native mobile app, scheduled agents, a plugin system, daily releases: another strong phone-companion rival, TypeScript/Electron. (https://github.com/getpaseo/paseo, V (GitHub API))
- **Happy**: 25,095 stars, MIT, cli-1.2.8 (2026-12-07). Open-source mobile and desktop app for Claude, Codex, Grok and ACP agents with an end-to-end encrypted relay; voice is its only paid feature. (https://happy.engineering, V (README) / U (self-hosting))
- **Microsoft Intelligent Terminal**: A Windows Terminal fork with an agent sidebar; v0.3.3301 (2026-12-01, GitHub release) reads OSC 7501 agent status. MIT, 2,375 stars. A Windows-only terminal, not a session host. (https://github.com/microsoft/intelligent-terminal, V)

## Feature matrix


**Persistence and daemon**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Background daemon keeps sessions alive when the terminal closes or SSH drops | yes | yes | yes | yes | yes | yes | yes | partial | partial | yes | yes |
| Agent conversations come back after a crash or reboot | yes | yes | partial | yes | yes | partial | partial | partial | partial | yes | no |

**Agent status and attention**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Shows working / blocked / idle / done per agent | yes | yes | yes | yes | yes | yes | partial | yes | yes | yes | no |
| Status from the agent's own signals (hooks / OSC 7501), not only screen reading | yes | partial | yes | yes | yes | yes | no | partial | yes | yes | no |
| Distinguishes a permission prompt / question from plain waiting | yes | yes | yes | yes | yes | yes | partial | yes | yes | yes | no |
| Desktop and push notifications | yes | yes | yes | yes | yes | partial | no | yes | yes | yes | no |
| One key / one list takes you to the agent that needs you | yes | yes | partial | yes | ? | partial | no | yes | yes | yes | partial |

**Worktrees**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Creates a git worktree per task | yes | yes | yes | yes | yes | yes | yes | partial | yes | yes | partial |
| Copies .env / ignored files and runs a setup script in the new worktree | yes | partial | partial | yes | partial | yes | no | partial | yes | partial | no |
| Removal refuses to lose unpushed or uncommitted work; stale-worktree cleanup | yes | partial | yes | partial | partial | partial | no | ? | partial | partial | no |
| Start from a PR or an issue | yes | no | yes | no | no | yes | no | ? | partial | partial | no |

**Profiles and accounts**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Separate accounts, git identity, SSH key and secrets per repo or workspace | yes | no | partial | no | partial | no | no | ? | partial | partial | partial |

**Remote and phone**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Several machines in one list over SSH | yes | yes | yes | yes | partial | yes | no | yes | yes | partial | partial |
| Native phone app | no | yes | yes | partial | partial | no | no | partial | yes | yes | no |
| Self-hosted phone/browser access with no vendor in the middle | yes | partial | yes | yes | yes | no | no | partial | yes | no | no |
| Answer permission prompts from the phone | yes | partial | yes | partial | partial | no | no | yes | yes | yes | no |

**Memory and knowledge**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Searchable memory of past agent sessions, notes and projects (also for agents) | yes | no | partial | no | no | no | no | yes | partial | partial | no |
| Checkpoint after every agent turn you can diff and restore | yes | no | partial | yes | no | no | no | partial | no | partial | no |

**Scripting and orchestration**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CLI with --json for the actions | yes | yes | yes | partial | yes | partial | no | yes | partial | yes | yes |
| Wait / send / events so scripts or agents can drive agents | yes | yes | yes | yes | yes | partial | no | partial | partial | yes | partial |
| Fan one prompt out to several agents and compare | partial | no | partial | yes | no | partial | no | partial | partial | partial | no |
| Built-in diff review and PR flow | partial | no | yes | yes | yes | yes | partial | ? | yes | partial | no |

**UI surfaces**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| CLI, TUI and web app all complete | yes | partial | partial | partial | partial | no | no | no | partial | partial | no |
| Native desktop GUI app | no | yes | yes | partial | no | no | no | yes | yes | yes | no |

**Platforms**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| macOS | partial | yes | yes | yes | yes | yes | yes | yes | yes | yes | yes |
| Windows native | no | yes | yes | yes | no | no | partial | no | yes | yes | no |

**Install, licence, maturity**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Permissive open-source licence | yes | yes | yes | yes | yes | yes | partial | partial | yes | no | yes |
| Mature, widely used | no | partial | partial | partial | partial | partial | partial | partial | partial | yes | yes |

**Ecosystem and community**

| Feature | ptyro | herdr | T3 Code | tuios | AoE | workmux | c-squad | cmux | Orca | Claude Code | tmux+DIY |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Large community (thousands of stars, outside contributors) | no | yes | yes | partial | partial | partial | partial | yes | yes | yes | yes |
| Plugin / extension ecosystem | no | yes | partial | yes | partial | no | no | partial | yes | yes | yes |
| Company or funding behind it | no | yes | partial | no | partial | no | ? | partial | yes | yes | no |
| Works with any agent CLI | yes | yes | partial | yes | yes | yes | yes | yes | yes | no | yes |
| Container / sandbox isolation for agents | no | no | partial | no | yes | yes | no | no | yes | yes | partial |

Notes on cells:

- Background daemon keeps sessions alive when the terminal closes or SSH drops: cmux: its README, session-restore page and FAQ (re-read 2026-12-16) agree: quitting restores layout and supported agent sessions, live processes do not survive unless you opt into cmux local-tmux or local-zellij, so partial. [ptyro] Own daemon and PTY, no tmux. [herdr] Background server (herdr-core); terminals survive client exit. [claude_code] A supervisor runs background sessions; shutdown still stops them. [diy] tmux/Zellij servers do this. [t3code] t3 service install: systemd, launchd or Task Scheduler (background-service.md); on macOS it stops at logout. [orca] Remote Orca Server and cloud VMs keep agents running when the laptop sleeps (README).
- Agent conversations come back after a crash or reboot: Processes themselves never survive a reboot in any of these; this is about resuming the same conversation. [ptyro] Sessions return dormant, resume the same conversation. [herdr] Resumes supported agent sessions; processes do not survive. [claude_code] Resume from saved conversation. [diy] You resume by hand. [aoe] Native session resume (guides/session-resume.md). [workmux] workmux resurrect restores worktree windows. [t3code] Portable handoffs and provider session resume; how it behaves after a reboot was not tested. [claude_squad] State is saved; after a reboot the instance loads as Paused and Resume rebuilds the worktree and restarts the program. No conversation-resume flag found in the code. [orca] A background daemon owns PTYs so agents survive quit and app crash; after a host reboot layout and scrollback return but agent processes are gone. Session history offers Resume (claude --resume).
- Shows working / blocked / idle / done per agent:  [ptyro] Glyphs in sidebar, header and web. [herdr] working, blocked, idle (and done). [t3code] Thread sidebar Working section (beta) and threads that need input (thread-sidebar.md). [claude_squad] Only Running, Ready, Loading and Paused states (session/instance.go); no blocked or done.
- Status from the agent's own signals (hooks / OSC 7501), not only screen reading: herdr: integrations plus screen manifests; its changelog says Codex status went back to screen detection in 0.9.5, and OSC 7501 is not in a stable release yet. T3 Code derives status from structured provider events (pending approval or input flags), not from hooks, OSC or the screen. Agent of Empires and workmux read hooks too; claude-squad reads the screen only. [ptyro] Hooks added per launch (Claude Code best supported); also answers OSC 7501. [herdr] Integrations where available, manifests otherwise. OSC 7501 is on master since 2026-12-05 and in the preview build only; Codex status is back on screen detection (0.9.5). [tuios] Integrations for 19 harnesses, OSC 7501. [aoe] aoe hooks writes hooks into each agent config; status can come from a hook file, with pane parsing as fallback (adding-agents.md). [workmux] Hook-based status via the Claude Code workmux-status plugin and hooks for Copilot, Gemini and others (status-tracking guide). [claude_squad] Screen reading only (tmux pane content); no hooks or OSC. [orca] State from OSC title sequences and agent hooks (agents/hooks-memory, model/agents-sessions). [t3code] Structured events, not screen reading: status derives from provider runtime and orchestration events, pending-approval and pending-input flags (threadStatus.ts).
- Distinguishes a permission prompt / question from plain waiting:  [t3code] Pending approvals and questions are separate states (thread-sidebar.md, permission-modes.md). [aoe] Approval and question are separate push types (push-notifications.md). [claude_squad] Fixed prompt strings are matched, but for auto-yes; not shown as a distinct state. [orca] An amber ? marks waiting on you (permission or input), distinct from running and idle.
- Desktop and push notifications:  [ptyro] Terminal bell/OSC, desktop, ntfy-style sinks, web push with Allow/Deny. [claude_code] Remote Control push to the Claude app. [t3code] iOS and Android push when agents finish, fail or need approval or input (mobile-notifications.md); background push needs a T3 Connect account. [aoe] Browser and iOS push, including approvals and questions. [tuios] [notify] pushes Inbox items to your phone (CONFIGURATION.md). [workmux] Desktop notifications via notifications.desktop (waiting, done), off by default; no phone push. [claude_squad] No notification code found.
- One key / one list takes you to the agent that needs you: tmux/Zellij: next-window -a goes to the next window with an alert, but nothing knows which agent needs you. [ptyro] Sidebar, Home and one-key jump. [t3code] Working and needs-input grouping in the sidebar (beta); no single jump key found. [diy] Alert flags plus next-window -a jump to a window with an alert; no agent awareness. [aoe] Push on waiting and tap-to-open are documented; no jump-to-next-waiting key found in its CLI reference, dashboard or quick-start. [claude_squad] Only list navigation keys (README). [orca] Needs You counts and a header bell jump to the matching worktree and pane (notifications docs).
- Creates a git worktree per task: cmux follows Claude Code's --worktree in its sidebar but we found no worktree management of its own; T3 Code: a thread can work in its own worktree (README); diy is manual. [ptyro] Project -> task -> new branch and checkout. [herdr] worktree open/create/remove in CLI/UI per its changelog. [t3code] 'Each thread can work in its own worktree.'
- Copies .env / ignored files and runs a setup script in the new worktree: 'Unknown' means not found in the docs read, not 'absent'. herdr: only worktree commands found, no setup or .env copy. [ptyro] .worktreeinclude plus [scripts] setup, run only after you trust the project. [claude_code] .worktreeinclude copies ignored files; setup is up to you/hooks. [t3code] t3.json setup actions and worktree layout (t3-json.md); ignored-file copy not found. [aoe] on_create hooks run setup such as cp .env.example .env (guides/repo-config.md); no ignored-file copy found. [workmux] files.copy / files.symlink and post_create (README). [herdr] No built-in .env copy or setup script; its docs only point to a community plugin (worktree-bootstrap), which was not readable. [tuios] tuios worktree new --setup and [worktree] setup run before the agent starts; docs give copying .env as the example. [claude_squad] No env copy or setup-script code in the session/git code. [orca] orca.yaml scripts.setup plus .worktreeinclude carry ignored files into new worktrees (model/orca-yaml). [cmux] Worktree setup exists (a setup command runs in the new shell); no documented .env copy.
- Removal refuses to lose unpushed or uncommitted work; stale-worktree cleanup: Claude Code docs: deleting a session in agent view removes its worktree incl. uncommitted changes (commit first); 2.1.346 fixed deleting a worktree another session uses. So only partial. [ptyro] wt rm lists what would be lost; gc finds merged and squash-merged ones. [claude_code] Locks, periodic sweep that leaves worktrees holding work. [t3code] Keeps worktrees with local changes; never removes active or shared ones (project-settings.md). [herdr] Safe checkout cleanup flows and a forced-removal choice per its changelog. [tuios] tuios fan keep removes the rest without losing uncommitted work. [workmux] confirm_unmerged_removal asks before deleting unmerged branches. [aoe] Refuses to remove a purge-held checkout; --delete-worktree is opt-in. [claude_squad] Delete shows a confirm only; cleanup removes the directory and prunes, with no unpushed or uncommitted check in the code. [orca] Delete asks for confirmation, offers Force Delete if git refuses, and keeps and lists branches with unmerged commits; no explicit unpushed/uncommitted check documented. [cmux] Only rollback of an unclaimed worktree found; no user-facing removal safety documented.
- Start from a PR or an issue:  [ptyro] --pr N, --issue N (needs gh). [claude_code] --worktree '#1234' or a PR/MR URL. [t3code] 'Work on PR' starts a worktree thread on the PR's branch (source-control.md). [workmux] workmux add --pr <number|url>. [orca] GitHub and Linear tasks start a workspace each (README). [herdr] Worktree create takes --branch and --base; no PR or issue entry point in its docs. [tuios] No start-from-PR/issue in its docs; PR links are only task cards that track state. [aoe] aoe add and worktrees take --branch and --base-branch only; no PR or issue flag. [claude_squad] Can start from an existing branch, not from a PR or issue. [cmux] The sidebar shows linked PR status; nothing found about starting from a PR or issue.
- Separate accounts, git identity, SSH key and secrets per repo or workspace: Claude Code uses CLAUDE_CONFIG_DIR per process; DIY = shell aliases. T3 Code and Agent of Empires split accounts or settings only (partial); others: not found in docs. [ptyro] Profiles with match rules; asks before anything crosses over. Not a security sandbox. [t3code] Several Claude or Codex accounts per instance (CLAUDE_CONFIG_DIR); no git identity, SSH key or secrets split found. [aoe] Profiles: separate settings and session lists per context; git identity and SSH keys not stated. [herdr] Nothing per workspace for git identity, SSH key or secrets in its docs (only --trust-repository). [tuios] CLI reference: tuios sets no identity; nothing per repo or workspace. [workmux] Nothing documented per repo or workspace. [claude_squad] Nothing found in the README or code. [orca] Per-project environment variables and per-host secrets (OS keychain, AWS Secrets Manager, 1Password); no per-repo git identity or SSH key found. [cmux] Nothing found in the README, docs or changelog.
- Several machines in one list over SSH: Over SSH or similar. T3 Code lists every environment on a T3 Connect account in one place (free accounts link 3 hosts). [ptyro] ptyro machine add; TUI, CLI and web. [herdr] Saved SSH machines in one agent list. [cmux] Remote Mac/Linux/server over SSH or Tailscale in the sidebar (cmux.com, 2.0). [orca] SSH hosts and remote Orca servers (orca.dev). [t3code] Settings > Environments lists every host on the account, plus linked and SSH environments (remote-access.md). [aoe] AOE_DAEMON_URL or --daemon-url points the CLI at one remote daemon (Tailscale tunnel); no merged multi-machine list. [workmux] remotes: config runs agents on SSH-reachable Linux servers, shown as handle@remote in the dashboard (marked experimental).
- Native phone app: ptyro has a web app (PWA), not a native app. herdr's app does not see agents started in the herdr TUI. cmux's iPhone app is a beta on TestFlight. tuios's Android app is experimental. aoe has a phone view of its web dashboard, not a native app. [ptyro] No native app. [herdr] Free iPhone/iPad/Android apps, SSH/Tailscale, no account. [orca] iOS and Android apps pair with desktop. [claude_code] Claude app via Remote Control. [t3code] iOS and Android apps. [tuios] Experimental tuios-mobile (Android Inbox). [cmux] iPhone app in beta (cmux Pro early access) over Tailscale/LAN.
- Self-hosted phone/browser access with no vendor in the middle: ptyro: HTTPS web app run by your own daemon, over Tailscale (or localhost); Web Push goes through your browser's push service, end-to-end encrypted. herdr and cmux: phone apps go direct over SSH or Tailscale, but they are apps, not a web page (partial). T3 Code: LAN and Tailscale modes with no vendor in between, plus native apps; its easy path is an account-linked relay. [ptyro] Web app, QR pairing, scoped devices. [claude_code] Goes through Anthropic's API. [t3code] t3 serve --lan (link or QR) or --tailscale-serve; optional T3 Connect relay account. [cmux] Phone app pairs over your Tailscale/LAN. [tuios] SSH server mode, a tuios-web binary for the browser, and an experimental QUIC server; self-hosted, with a phone app. [workmux] No web or phone access; terminal multiplexers only (tmux, WezTerm, kitty, Zellij). [orca] The phone pairs directly over LAN or Tailscale (mobile docs); Orca Relay is the vendor option.
- Answer permission prompts from the phone: herdr: typed or spoken replies to agent questions; approval buttons not verified. tuios: its experimental Android app can answer approvals. T3 Code: documented; needs a T3 Connect account for background push. aoe: via the web dashboard. [ptyro] Allow/Deny in the web app and push actions. Not yet run on a real phone by hand (README Status). [t3code] Approval and input push on iOS/Android; Supervised mode asks per command (mobile-notifications.md, permission-modes.md). Background push needs T3 Connect. [aoe] Answered in its web dashboard on the phone, with approval pushes. [workmux] No phone access, so no phone approvals. [cmux] Beta iOS feed lists permission actions (Allow once, Always, Deny) and plan approve/deny (docs/ios-feed-session-scope.md).
- Searchable memory of past agent sessions, notes and projects (also for agents): Others: nothing found in docs read. Claude Code has /resume history and its own auto memory (MEMORY.md) for Claude only; Codex has opt-in memories. Separate tools (claude-mem, agentmemory, funes) cover session recall; this row is about a memory that also spans notes, documents, commits and shell commands. [ptyro] kb.db: sessions, notes, docs, commits, shell commands; recall/recall_read/remember tools; redacted; private sessions. [claude_code] Per-tool session history and auto memory only. [herdr] No memory or search of past sessions in its docs. [tuios] No memory of past sessions in its docs (Inbox and session stash only). [aoe] Session resume exists; no searchable memory in its docs. [workmux] No memory of past sessions in its docs. [claude_squad] Nothing found in the README or code. [orca] Session History searches transcripts, also across computers, and `orca search` exists; notes and projects are not covered. [cmux] Vault session index: cmux vault sessions|search; notes and projects are not covered. [t3code] The command palette searches threads by title, branch, PR, project and message contents; no agent-facing memory or notes.
- Checkpoint after every agent turn you can diff and restore:  [claude_code] /rewind restores files Claude edited at each prompt; shell-made changes are not covered, no diff view (checkpointing docs). [t3code] 'Turn changes' diff per turn (diffs.md) and 'Edit from here' rewind of the conversation (composer.md); file restore not stated. [herdr] Docs describe layout restore and agent-session resume only (session-state). [tuios] tuios checkpoint (list, read, restore): the daemon saves the pane work tree after each agent turn that changed a file (AGENT_STATE.md). [aoe] No per-turn checkpoint in its docs. [workmux] No per-turn checkpoint in its docs. [claude_squad] Nothing found in the README or code. [orca] 'Worktree checkpoints' are agent-written status comments, not diff-and-restore snapshots. [cmux] cmux vault checkpoints|fork for Claude Code, Codex, Pi and Grok; whether it is automatic after every turn was not confirmed.
- CLI with --json for the actions:  [ptyro] Most commands; every shape in docs/cli-json.md. [herdr] CLI plus a JSON socket API with schema. [t3code] t3 thread start/send/show/list and t3 status with --json. [tuios] ls, list-clients and look list take --json. [orca] A CLI that creates worktrees, starts workers and schedules automations; --json not checked. [aoe] --json on list, session show, status and others (docs/cli/reference.md).
- Wait / send / events so scripts or agents can drive agents:  [ptyro] wait --for idle, send --wait, events --follow. [t3code] t3 thread send --wait (outside-agents.md). [orca] Orca CLI drives workers; wait/events semantics not checked. [aoe] aoe send, aoe session wait --until running|waiting|idle|error, and an agent broadcast tail as JSON lines. [workmux] add --wait blocks until the window closes; status --json and list --json exist; open --prompt sends a follow-up; no general send or events command. [claude_squad] CLI has only reset, debug, version and completion.
- Fan one prompt out to several agents and compare: ptyro keeps `ptyro broadcast` (one prompt to several sessions) but built and removed fan-out-and-compare on 2026-11-17 (ROADMAP overview), so partial. Orca has coordinator-and-worker agents (README), not the same thing. tuios and others are rated on what their docs show. [tuios] tuios fan. [claude_code] Agent teams (experimental), dynamic workflows. [ptyro] broadcast SESSIONS TEXT; no compare. [orca] Coordinator and worker agents. [t3code] delegate_task hands work to other providers, worktrees or machines; no compare view. [workmux] --count, --foreach agent:claude,gemini and several --agent flags start many agents; no compare. [herdr] Scriptable (agent start, prompt --wait, agent wait) but no built-in fan-out or compare in its docs. [aoe] No fan-out; parallel worktrees per session only. [claude_squad] Nothing found in the README or code. [cmux] docs/agent-fan-out-rfc.md is a proposal (Cloud VMs only); no shipped fan-out in the changelog.
- Built-in diff review and PR flow: ptyro leaves commit, push and PR to git and gh and removed its own review flow 2026-11-17; what remains is a read-only cross-vendor second opinion on a session's diff (ptyro home --second-opinion) and checkpoint diffs. herdr: its docs only show spawning a reviewer agent, plus a community plugin (herdr-reviewr); no built-in review. [ptyro] --second-opinion review over the bounded diff; checkpoint diff; no commit/push/PR flow. [t3code] 'Review the diff, then commit, push, and open a pull request with one button.' [orca] Commit and PR drafting from the diff; failing checks and PR comments go back to an agent (README). [claude_squad] Review changes before applying them (README). [herdr] No diff or PR review feature; docs only show spawning a reviewer agent. [cmux] Sidebar shows PR status; no built-in diff review found.
- CLI, TUI and web app all complete: ptyro is the only one here that treats all three as first class, with a parity check (make parity). Others have a subset. [ptyro] CLI + TUI + web, kept in parity by CI. [herdr] TUI, desktop app, phone apps; no web page found. [t3code] Desktop, web, phone and a serving CLI; agent threads are protocol-driven and it also has integrated host terminals; no TUI found.
- Native desktop GUI app:  [tuios] Experimental guios desktop window.
- macOS: ptyro: README says macOS has not been run through by hand; CI runs on it. [workmux] Homebrew and darwin-arm64/amd64 release binaries. [claude_squad] README has brew install; CI builds darwin amd64 and arm64.
- Windows native: ptyro: WSL2 only since native Windows was removed 2026-11-18 (its daemon keeps WSL running while agents work). aoe: WSL2 only. workmux, claude-squad: not stated. [workmux] Release assets are darwin and linux only; needs a multiplexer. [claude_squad] CI builds windows/amd64, but the README lists tmux as a prerequisite and there is no native Windows tmux; treat as limited.
- Permissive open-source licence: claude-squad AGPL-3.0; cmux GPL app plus BSL server parts; Claude Code proprietary; T3 Code MIT with a trademark carve-out.
- Mature, widely used: ptyro: a well-used personal project, in daily use by its author (mostly Claude Code on Linux) and under heavy active development; version 0.0.x, first commit 2026-10-21, one maintainer, so your mileage may vary. T3 Code: 102k stars but v0.1.x and created 2026-02-08. [ptyro] 0.0.109; a personal project in daily use by its author, heavy active development, YMMV.
- Large community (thousands of stars, outside contributors):  [ptyro] Small and new. [herdr] 55.6k stars. [t3code] 102.7k stars, 17.3k forks. [orca] 188k stars reported by GitHub; unusually fast growth.
- Plugin / extension ecosystem: ptyro: no plugin system yet. [herdr] herdr.dev lists 1,507 mods. [claude_code] Plugins, skills, hooks. [aoe] A plugin system since v1.25. [orca] Plugin marketplace. [tuios] [plugins] table, tuios plugins and plugin commands (CLI reference, PLUGINS.md). [workmux] Agent integrations (Claude plugin, skills) but no extension ecosystem of its own. [claude_squad] Nothing found in the README or code. [t3code] No T3-native plugin API found; it passes through the providers' skills, plugins and MCP, and an ACP agent registry.
- Company or funding behind it: herdr: a $6M seed led by Bessemer, announced on herdr's own blog 2026-09-08. Orca: YC-backed (Stably AI), amount not stated. T3 Code: T3 Tools, Inc. owns the trademarks (README); funding not found. [tuios] MIT, personal GitHub account; no company or funding stated. [aoe] MIT, run by maintainers under an agent-of-empires GitHub org; README thanks AWS, Tessl and RunsOn for credits; no company or funding round stated. [workmux] Solo project (MIT); no company or funding stated. [claude_squad] GitHub org smtg-ai, AGPL-3.0; site footer names no company; no funding documented. [t3code] Run by T3 Tools, Inc. (TRADEMARK.md); free, MIT, does not resell tokens; no funding documented.
- Works with any agent CLI: ptyro: Claude Code, Codex, Antigravity, OpenCode first class; any other program as a shell. T3 Code: a named list plus any ACP agent.
- Container / sandbox isolation for agents: ptyro: profiles prevent accidents, they are not a sandbox. Claude Code has its own sandbox settings. Unknown for herdr, tuios and Orca. [herdr] No sandbox feature; a HERDR_AGENT hint tracks agents run under external wrappers (fence, nono). [tuios] No sandbox: docs say grants are not a sandbox; --isolation worktree is a git worktree. [orca] Experimental: per-workspace environment recipes can use a cloud sandbox, a VM or local Docker (ways-to-run docs). [t3code] No container isolation; provider sandbox and permission modes are the nearest thing.

## What I could not verify (not stated as fact above)

- herdr: whether the desktop app and TUI share state (the phone page confirms TUI agents are not supported); Herdr Cloud (not seen); whether the TUI or the desktop app is the one reading OSC 7501 in the preview; the date of the official phone apps (about 2026-11-09 from a secondary source).
- tuios: the 11-event vs 10-event hooks count (README says ten); how its phone and web story works in use; profiles; whether --json covers every command.
- T3 Code: whether stars are organic; whether T3 Connect is end-to-end encrypted; whether its turn diffs restore files; behaviour after a reboot.
- cmux: whether processes survive quitting the app in 2.0 (website says yes, README says opt-in tmux); worktree management.
- Orca: whether 188k stars are organic (GitHub's stargazer timestamps were not reachable; only a secondary star-history chart); its status semantics; its terminal design beyond the README.
- Agent of Empires, workmux, claude-squad: status-detection method; platforms of workmux and claude-squad; Agent of Empires and Orca multi-machine lists and Orca's approval-vs-question semantics.
- Copilot CLI: the GA label comes from a GitHub changelog title seen in search (page not fetched), and the --remote flag was removed and restored in its changelog; Cursor's 2026-11-30 rename date (secondary only); Ona's OpenAI acquisition (announced, closing not found).
- Conductor: the stopped sign-ups and fixes-only plan were superseded by its 2026-11-13 changelog ("Conductor isn't shutting down"); not stated as fact.
- Codex: whether `codex cloud --attempts` is still documented (the reference was only partly read); where --worktree checkouts live.
- Antigravity, Kiro, VS Code Agents window, Sculptor, Ona's acquisition by OpenAI: not rechecked or not closed.
- Paseo and Happy: licence mix and self-hosting details.
- Zellij: any agent awareness (plugins not checked).
- Claude Code: how Remote Control and agent view behave on every plan beyond what the docs say; agent view is shown as research preview on the docs today.

## Corrections to the previous version of this comparison (2026-12-16 first pass)

1. Codex `--worktree`, `codex agents` and `codex remote-control` ARE documented in OpenAI's command reference (the first pass read the wrong page).
2. herdr's $6M seed is on its own blog (2026-09-08); the first pass could only find it second-hand.
3. Conductor was acquired by Meta on 2026-11-04 and its cloud shut on 2026-11-20; it is no longer a live product.
4. Cursor became Grok Build on 2026-11-30; Jules closes 2026-12-31.
5. Orca's 188k stars are real in GitHub's data and on orca.dev; growth was unusually fast (a secondary star-history chart shows about 108k on 2026-10-29) and organic growth cannot be checked.
6. T3 Code was missing; it is the closest rival on phone access and is now a matrix column.
7. herdr's OSC 7501 support is on master and in a preview, not a stable release; cmux's persistence was re-read: README, docs and site agree that live processes do not survive quitting unless you opt into local-tmux.
8. ptyro's own cells for fan-out and diff review were marked no; `broadcast` and a read-only second-opinion review remain, so both are partial.
