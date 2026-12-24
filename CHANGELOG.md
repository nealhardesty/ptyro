# Changelog

Generated from git history by `make changelog` (scripts/changelog.sh); edit commit messages, not this file.

## v0.0.109 (2026-12-16)

### Features

- feat(kb6): a GitHub account as a knowledge-base source, and a repository cloned as a project (KB6.2, KB6.3) (9a8bee14)
- feat(kb6.1): the Library's profile lens, in the TUI, the web and the CLI (643c092a)
- feat(cfg1): a project's profile (its pin) is a setting in This project, in the TUI, the web and `ptyro config` (fc4b6372)

### Fixes

- fix(kb6): the clone's refusal names no flag; the account form's field test lists Every repository (2c3aceaf)
- fix(kb): an agent that sees every profile asks another machine as `*`, which keeps held items from it there too (the roots review's open point) (7eb5a098)
- fix(kb6): the roots/store review: placement under a pass, re-dated pieces, upgrade-safe branches, removals that wait only for what is gone (71579d9e)
- fix(kb6): the web lens waits for the workspaces, account and clone forms, docs (753e5fa2)
- fix(kb6): the lens's counts, the strip, the account and clone forms, P's machine, --as (92e68ceb)
- fix(kb6): GitHub accounts and project clone, from the review (3ed49a17)
- fix(protocol): Request carries the wire enums' allow for its largest variant (a root's options grew with KB6) (25b85f52)
- fix(kb6): green: a date-only change re-dates its item; tests follow held roots, the side branch and the wrapped Sources lines; kb place and --confirm-removal in the commands page (38050d5e)
- fix(kb6): the fake gh leaves origin on github.com as gh does; failure tests expect the command to fail; commands page rows; clone_into after the discovery settings so the starter's tables stay whole (01af56c8)
- fix(home2): no brief for a session with nothing said or done yet (dbd0f1da)
- fix(cfg1): the default profile is always in the configuration panel's Profiles (TUI and web), written at its first change; it can't be renamed or removed (634ab539)

### Documentation

- docs(site): close every review finding (#158) (ec9b2eaf)
- docs(site): marketing site at docs/web, and RESEARCH.md brought up to date (2026-12-16) (#157) (bbb3c550)
- docs(spec): §25.11, an agent that sees every profile is `*` on another machine (ebb7fc74)
- docs(kb6): SPEC §25.6.6 and §10.1a, commands and parity rows for --all, --no-pin and the review's fixes (d0c6471f)
- docs(roadmap): KB6 — repositories, placement and the Library's profile lens (R-KB-15…19 promoted; the owner's Library lens and clone as a project) (4585e03e)
- docs(research): orch's repositories and code in its knowledge base; ideas R-KB-15…19 (none promoted) (3047a6a7)

### Other

- test(kb6): wait for kb.projects=false to land before listing the account again (8bd4f60a)
- test(web-e2e): the Library scenario's turn writes outside the project (8da4dadd)
- chore: v0.0.109, protocol 1.69 (KB6) (b89c4827)
- wip(kb6): dated by commit, default branch only, placed or held, a removal that waits (KB6.4–6.7; checks pending) (e0a42ce7)
- test(kb6.1): the lens's protocol round-trips, daemon and TUI expectations (baa3b9fe)

## v0.0.106 (2026-12-11)

### Features

- feat(scrollback): the daemon answers ReadScrollback { view } with an agent's conversation (SPEC §5.4a): read from its transcript by a reader each session keeps, else what kb.db kept; redacted for paired devices; read --scrollback --source; [ui] agent_scrollback; end-to-end tests (ebcbb66f)
- feat(scrollback): copy mode's Tab switches an agent's conversation and the terminal; the web's history badge and switch (753e0c6c)
- feat(scrollback): draw an agent's conversation as a scrollback document (ptyro_term::conversation_doc): prompts flagged for [/] jumps, light Markdown, tool results capped, oldest entries dropped to the frame budget unless deep (98ea995e)
- feat(scrollback): HistoryReader reads Claude Code, Codex and agy transcripts as the conversation, each tool call paired with its result (e8bf1c5d)
- feat(scrollback): contracts for an agent's conversation as copy mode's history: ptyro_core::conversation, ScrollbackView/ScrollbackSource, ReadScrollback{view}, protocol 1.66, stubs for the readers and the renderer (8d80e1ac)

### Fixes

- fix(scrollback): the renderer's run push needs no expect (unwrap ratchet); the daemon's baseline down to 2 (d0bf8cbd)
- fix(scrollback): a tool's title is its input alone (`● Bash(cargo test)`, not `Bash(Bash: …)`); the stored-conversation test waits for the reply before removing the file; fmt (87b772a8)
- fix(scrollback): a conversation's rows are lines of their own, so a yank copies no padding or indent (64644f66)

### Documentation

- docs(scrollback): SPEC §5.4a as built: the switch on each surface, what it says when it can't, where the code is (d395b75d)
- docs(scrollback): SPEC §5.4a, protocol 1.66, the renderer's scroll facts (§20.1), ROADMAP ASB, RESEARCH R-UX-50, README (ca93a7f3)

### Other

- chore(deps): serde 1.0.230 and ecdsa 0.17.1 (1.0.229 and 0.17.0 were yanked; cargo deny fails the v0.0.106 release on them) (c59b5702)
- test(cfg1): the panel test finds on_stop by name, not six rows below clock (the new agent scrollback option sits between them) (9c8f1e9d)
- chore: v0.0.106 (aa68cce9)

## v0.0.105 (2026-12-11)

### Documentation

- docs(home2): brainstorm, research (orch agent management), SPEC §26.11-17, ROADMAP HOME2, and detailed implementation plan (3bd2a557)
- docs(agents): second prompt audit: drop the removed agent mail from the waiver examples, state the guidelines' scope instead of a general caution, plain wording for the parity and obviousness rules; Principle, not Principal (ebc2e5b8)

### Other

- home2: rename --activity to --xray and align -a/--agent short flag (e3b1b2ec)
- home2: Wave 2 Overwatch (Standup, Fleet Ask, Second Opinion), docs, and v0.0.105 (48884d97)
- home2: Wave 1 CLI, TUI, and Web Mission Control surfaces (b40d4744)
- home2: Wave 1 core, daemon, subagent X-Ray, and clean-room briefs (854714f8)

## v0.0.104 (2026-12-08)

### Features

- feat: remove chats and structured sessions; Antigravity (agy) is a first-class agent again; v0.0.104 (88b14001)

### Fixes

- fix(kb): the history's refusal names every agent it reads (claude, codex and agy); its test follows (0e159804)

### Documentation

- docs(agents): the prompt audit's edits: scoped core directive, narrower read-first rules, precise attribution rule; drop the plan template and stale chat notes (a274474f)

### Other

- chore(deps): serde_json 1.0.157 (RUSTSEC-2026-0649, -0650, -0659; cargo deny fails on 1.0.154) (5427aa55)

## v0.0.102 (2026-12-03)

### Features

- feat(web): pair an iPhone's or iPad's Home Screen app, which iOS signs in apart from Safari; v0.0.102 (3388ebd2)

### Fixes

- fix(web): the Home Screen pairing review: copy, never scan, an -app link; the banner goes once a link is copied (e09633b2)

### Other

- chore(deps): pin-project-lite 0.2.19 (0.2.17 was yanked; cargo deny fails on it) (da457afb)

## v0.0.101 (2026-11-27)

### Features

- feat(tui): a copy says where it went (the terminal is asked whether it takes clipboard writes), and C-q ] says when a program's copy is on the clipboard; v0.0.101 (510812de)

## v0.0.100 (2026-11-25)

### Other

- TABS: fixes from the review: a picked tab survives a reconnect, quick terminals make no tab, new things start in the tab, ls refuses contradictions (1d4d700c)
- TABS: v0.0.100 (097dc8f7)
- TABS.2: the TUI's machine and profile strip over the sidebar; docs (36121432)
- TABS.3: the web's machine and profile strip over the session list (6c826d38)
- TABS.1: ptyro_core::scope, the tabs' one rule; ptyro ls --machine/--profile (5ad8ad04)
- TABS: machine and profile tabs in the roadmap (d2ad4a1c)
- chore: /releaseme skill: PR, green CI, merge, tag, watch, with automatic rebases (19a036ea)

## v0.0.99 (2026-11-25)

### Features

- feat: [ui] agent_exit = "close" removes an agent that exits cleanly or that you stop; v0.0.99 (93ae7d8d)
- feat(names): <project>-<agent>-<n> default session names; v0.0.96 (5f2b6957)

### Fixes

- fix(web): an installed app's name lowercases a host name in capitals: ptyro walrus, not ptyro WALRUS (3009edd1)
- fix(names): counted names loop instead of expect, so the unwrap ratchet holds (f19090b5)

### Other

- build: make daemon-upgrade installs, then live-upgrades the running daemon (76eefae2)

## v0.0.97 (2026-11-24)

### Fixes

- fix(tui): the quick terminal's drawer tucks away when a reply shows something new; v0.0.97 (ed7ab48a)
- fix: Alt-N reaches the shells while a chat has the keyboard; hooks never call `ptyro (deleted)`; v0.0.96 (46cad057)

## v0.0.95 (2026-11-23)

### Features

- feat(home): everything, ranked: what needs you, what was left hanging, what is being worked on and what is quiet, a row a project, with where each was left off from the knowledge base and every profile's usage; `ptyro home`, the TUI's home panel (a bare `ptyro` opens on it) and the web's Home tab; protocol 1.64; v0.0.95 (d05d9675)

### Other

- test(kb): recall with no words is valid since v0.0.94 (filters alone list the newest): the flags test checks that instead of a refusal (b1eacca9)

## v0.0.94 (2026-11-20)

### Features

- feat(kb): a search with only filters lists the newest (v0.0.94) (20fad578)

### Other

- test: recall with no words parses; the app-name test waits out a loaded runner (727edd97)

## v0.0.93 (2026-11-20)

### Features

- feat(web): an installed app is called ptyro <machine> (v0.0.93) (a845cf01)

## v0.0.92 (2026-11-20)

### Features

- feat(logo): trial the tentacle robot (concept 143, Tentabot Big: Panes) as the icon and logo: dark and on-white sets, the web app's icons rendered from it, the maskable one scaled to 66% so the corner panes stay inside Android's circle; v0.0.92 (9d21b77a)

## v0.0.91 (2026-11-20)

### Features

- feat(kb): protocol 1.61: pointers offered at a prompt, off unless switched on: the spike against the real agents, the floor by words, the cap, the wall, never a private session or twice, the 150 ms cut-off, the trace in all three clients, the golden set's prompts (KB5.1, KB5.2; SPEC §25.9) (aa7039aa)
- feat(kb): protocol 1.60: a shell's commands are kept, and what they print only where asked for: the skips, a command line's own secrets, the count for repeats, output collected from the stream and bounded, never a private shell or a command that was typed into, the switches in both Sources tabs, a private shell stays private across a restart (KB4.1, KB4.2; SPEC §25.6.5) (d3375195)
- feat(kb): protocol 1.59: the Library's Sources tab and the ingest form in the TUI and the web, roots on a linked machine, a file and a commit opened in their own tools, the TUI's history paged, gc and the doctor name a failing root (KB3.7, KB3; SPEC §6.4, §25 As built, §25.10, §25.11, §25.14) (651e6781)
- feat(kb): protocol 1.58: roots and ptyro ingest, the tiers, commits, projects by themselves, staying current, the history's backfill, kb ls, kb sync of roots and kb rm (KB3.1 to KB3.6; SPEC §25 As built, §25.6.1, §25.6.3, §25.7a, §25.10, §25.13, §25.14) (513e566b)
- feat(kb): protocol 1.57: notes as files, remember for agents, kb note, kb notes and kb sync, the Notes tab and the wrote filter in both Libraries, uninstall keeps the notes (KB2.1 to KB2.4; SPEC §25.6.4, §25.9, §25.10, §25.12) (c5c3a86e)
- feat(kb): the web's Library: filters, the history by day, the reader, its session, forget, History in the row menus, the machine filter (KB1.9; SPEC §25.10) (c37ce5e0)
- feat(kb): protocol 1.56: a search asks linked machines, a far hit is read, listed and forgotten there, the wall holds across the link (KB1.12; SPEC §25.11) (25beaf2e)
- feat(kb): the TUI's Library (C-q L): search, the history, filters, the reader, forget, status, switch it on (KB1.8; SPEC §25.10) (f12046e9)
- feat(kb): protocol 1.55: the KbUpdated event, and the history of a session, a worktree, since a time (KB1.8; SPEC §6.4, §25.14) (962f6619)
- feat(kb): recall and recall_read for agents, through ptyro mcp, at launch and every resume (KB1.10; SPEC §25.9) (c5a67a42)
- feat(kb): private sessions: --private, the forms' switch, the mark, and kb forget --session (KB1.14; SPEC §25.7a) (8f94fa2e)
- feat(kb): recall and kb on the command line, the switches and retention (KB1.7, KB1.11; SPEC §25.9, §25.10, §25.12, §25.13, §25.14) (aa1152b0)
- feat(kb): one search over kb.db and chat.db, ranked, and its golden set (KB1.5, KB1.6; SPEC §25.8, §25.16) (815ad23b)
- feat(kb): agent sessions are kept as they happen, from the agents' own transcripts (KB1.4; SPEC §25.6.1) (96be0ef6)
- feat(kb): kb.db, the one way in and redaction (KB1.1, KB1.2, KB1.3; SPEC §25.4, §25.5, §25.7, §25.12) (835e243d)
- feat(kb): the comment table, built and tried on real code (KB0.4) (3a8a6e3d)

### Fixes

- fix(kb): a write to kb.db waits for another writer: its transactions begin IMMEDIATE (one that began by reading was refused at once when another connection held the write lock, whatever the busy timeout, and the piece it carried was lost) (3ddd85ba)
- fix(kb): the TUI's reader reads its item again on KbUpdated, as the web's does: a turn's reply is kept a moment after the turn, and a reader opened in between never showed it (the Library's e2e test now always opens it in between) (2adef952)
- fix(kb): the clients: stored text is printed without its control characters, a root in a command is one word, the ingest form's switches follow the settings, a form's text is never a flag, a note is not saved over what changed underneath, a search within a row's history is the store's (protocol 1.62), the notes watcher goes by an event's kind, and the tests don't lean on a fast machine (B1 to B7, D1 to D6) (94d806cb)
- fix(kb): the daemon: who asks is placed by its process and never by what it calls itself, an agent's session reads chats behind the wall, a note's file is named by its redacted title, nobody's sources are redacted with every profile's secrets, a conversation carried on in private is closed, the innermost root owns a file, the never list is asked of a shell's folder, a long transcript is read to its end (A1 to A5, A7, C4, E1 to E8) (a2e0f613)
- fix(kb): the store: a forget cut short is finished at the next open, removing a root keeps what was forgotten under it, a kept conversation can be closed for good, the same text under another profile or root is stamped again, kb.db is made private (C2, C3/E2, E1, E3, C10; C8 is no fault: pinned against FTS5) (05105a46)
- fix(kb): a body's name is redacted in every heading, the longest secret first, the strict rules know every key name, the fence closes in no case or spacing, a huge year in a note is no date (C1, C5, C6, A6/C7, C9) (33468885)
- fix(kb): the comment table names no dot files (KB0.4) (54e2e00f)

### Documentation

- docs(keys): a project's menu also has its history in the Library (kb.history), beside the move, leave and forget the merge brought (13c357f5)
- docs(kb): the clients' side of the review, protocol 1.62, and a ROADMAP whose sentences and boxes agree: what is built, and the three runs still owed (D7; SPEC §6.4, §25 As built, §25.14; docs/knowledge.md, parity.md, cli-json.md; README) (870f00c5)
- docs(kb): what the review changed: who a caller is, chats behind the wall, names and nobody's sources redacted, forgetting across a restart and a root's removal, a conversation closed by a private session, roots inside roots, a shell's folder (SPEC §25 As built, §25.6.5, §25.7, §25.7a, §25.9, §25.12; docs/knowledge.md) (2a7671b9)
- docs(kb): offered at a prompt as built: what is offered and to whom, why it is off as it comes, what it costs, the verified hook facts, protocol 1.61, and where the milestone's "Done when" stands (KB5, KB; SPEC §6.4, §8.3, §20.1, §20.2, §25 As built, §25.9, §25.13 to §25.16, §25.18) (e76ba588)
- docs(kb): shells as built: what is kept of a shell and what never is, how to switch it off, the Sources tab's switches, protocol 1.60 (KB4; SPEC §6.4, §8.7, §25 As built, §25.6.5, §25.10, §25.12 to §25.15) (4ca22d8e)
- docs(kb): notes and remember as built, protocol 1.57, verify-kb expects the three tools (KB2; SPEC §6.4, §12, §14.5, §25 As built, §25.4, §25.6.4, §25.9 to §25.15) (a7c40650)
- docs(kb): docs/knowledge.md, the web's Library and linked machines as built, what KB1 did not build (KB1.9, KB1.12, KB1.13; SPEC §6.4, §25 As built, §25.10, §25.11, §25.14, §25.15) (dd6348f8)
- docs(kb): the TUI's Library as built, protocol 1.55 (KB1.8; SPEC §6.4, §25 As built, §25.10, §25.14, §25.15) (aee0f1ed)
- docs(kb): private sessions and the agents' tools as built (KB1.14, KB1.10; SPEC §6.4, §11.5a, §14, §20.1, §20.2, §25 As built, §25.7a, §25.9, §25.13, §25.14) (5045a81d)
- docs(kb): the commands, the settings and retention as built (KB1.7, KB1.11; SPEC §6.4, §12.2, §22.10, §22.13, §25 As built, §25.5, §25.7, §25.9, §25.10, §25.12 to §25.16) (05222161)
- docs(kb): search and the golden set as built (KB1.5, KB1.6; SPEC §22.10, §25 As built, §25.4, §25.5, §25.8, §25.9, §25.13, §25.14, §25.15, §25.16) (1e5d92e9)
- docs(kb): agent sessions as built (KB1.4; SPEC §25 As built, §25.4, §25.5, §25.6.1, §25.15, §25.16) (5cce0131)
- docs(kb): kb.db, the way in and redaction as built (KB1.1, KB1.2, KB1.3; SPEC §14.1, §25 As built, §25.4, §25.5, §25.7, §25.10, §25.12, §25.13, §25.15, §25.16) (93f076e7)
- docs(kb): what the spikes measured: search meets its budget at 500k, forgetting needs FTS5's secure-delete, the comment rules as built (KB0.1, KB0.4; SPEC §25.4, §25.6.3, §25.8, §25.12, §25.16) (8779c25f)
- docs(kb): what the spikes found: transcripts lag Stop, tools are deferred, Codex needs an approval key (KB0.2, KB0.3; SPEC §20.1, §20.2, §20.4, §20.8, §25) (99f5d3b8)
- docs(kb): the knowledge base, decided: SPEC §25, ROADMAP KB0…KB5, RESEARCH section I (4a9a68f4)

### Other

- test(kb): the golden set and the search tests run no daemon passes: the one over the notes folder dropped their notes (which have no files) whenever it ran, and the numbers fell; the golden set now says when its corpus changed under the questions (f7d129b2)
- test(kb): the notes tests wait for what they then use: the TUI's form to its last row (a Linux pty hands a frame over in pieces), the web's note page to have saved and shown the file again before its menu is opened (4e7395b4)
- release: v0.0.91 (the knowledge base, KB0 to KB5, on top of the project move) (a41b6f92)
- test(kb): private in the CLI's JSON shapes; ptyro mcp --chat is the chat's server (KB1.14, KB1.10) (373747c2)
- test(kb): make spike-kb, the knowledge base's search at 500k and 1M chunks, and make spike-kb-comments (KB0.1, KB0.4) (c3313e38)
- test(kb): make verify-kb, the knowledge base's claims against the real Claude Code and Codex, and transcript fixtures (KB0.2, KB0.3) (9e891f27)

## v0.0.90 (2026-11-19)

### Features

- feat(projects): move a project to where its repository went; spot moves; fold in duplicates (UX3.10, protocol 1.53) (adef4c5e)

### Fixes

- fix(web): predicted echo measured the round trip only on a fast machine (1f4219b1)
- fix(projects): bulletproof move spotting, fold-ins and their edges (review of UX3.10) (fa7f613e)

### Other

- test(e2e): predict waits until the predictor trusts the cursor before typing (df1ba9e6)
- test(wsl_hold): wait until only the loop holds the marker; end it however the test ends (8b8018ee)

## v0.0.89 (2026-11-19)

### Features

- feat(web): Alt+1…9 switch shells while typing; fix the rename e2e flake (04d41d0e)
- feat(web): predicted echo on a slow link (WEB2.4) (fd32628c)
- feat: every key exactly once from the web (WEB2.3, protocol 1.52, v0.0.89) (855f3d19)
- feat(web): terminal first, and ✎ compose instead of the reply box (WEB2.2) (302679dd)
- feat(web): letters as you type them, dictation as one paste (WEB2.1) (bb602edd)

### Fixes

- fix(web2): bulletproof every-key-exactly-once (review findings) (e12ce3de)

### Documentation

- docs(roadmap): WEB2, real typing on the web (R-UX-46) (05c01e2c)

### Other

- test: the predict e2e waits for the page to connect; wsl_hold's marker test waits for its process (de7bce17)
- test(web2): fill the input queue whatever the system's terminal buffer holds (372f8ee9)

## v0.0.88 (2026-11-19)

### Fixes

- fix: what the pare-down cut by accident, back (v0.0.88) (5ae82b31)

## v0.0.87 (2026-11-18)

### Fixes

- fix(pair): say why a link would open on a certificate warning; trust ptyro's CA in Linux browsers (v0.0.87) (b101c04c)

## v0.0.86 (2026-11-18)

### Features

- feat(tui): choose what fills a split; picks stay in it; the kept split is back (v0.0.86) (5f6b8b51)
- feat: pairing turns the web app on; Settings picks Tailscale (v0.0.85) (3cb0c7c9)

### Other

- test(m2): the split's list takes ⏎ for the clone (d7bca6e9)

## v0.0.84 (2026-11-18)

### Features

- feat: bring quick new (C-n) back (v0.0.84) (3b185150)

## v0.0.83 (2026-11-18)

### Features

- feat(pare): remove the native Windows build; WSL2 stays (v0.0.83) (0b429cc7)
- feat(doctor): back up the config before a fix (v0.0.81) (8c3d31b2)
- feat(pare): compact the TUI and the web (v0.0.80) (173d4131)
- feat(pare): remove agents and setup extras (v0.0.79) (86e6d72f)
- feat(pare): remove chat compare, import, presets and branches (v0.0.78) (b80632f6)
- feat(pare): remove session extras (v0.0.77) (3f1b1670)
- feat(pare): remove worktree and project extras (v0.0.76) (f537255b)
- feat(pare): remove the scratchpad and the inbox (v0.0.75) (be203a0d)
- feat(pare): remove ship and review (v0.0.74) (8212cb2f)
- feat(pare): remove orchestration (v0.0.73) (d3ae39d4)
- feat(pare): remove change sets (v0.0.72) (93cbd638)
- feat(tui): a more compact sidebar, and the pare-down plan (v0.0.71) (67881bb0)

### Fixes

- fix(pare): what the review found (v0.0.82) (09437e12)
- fix(tui): the clean-up picker removes, it no longer archives (16b6584e)

### Documentation

- docs(pare): Protocol 1.49 in SPEC, and the review's leftovers (8487afc6)
- docs(pare): no replay in SECURITY.md, and Report says it was removed (3f9bade5)

## v0.0.70 (2026-11-11)

### Features

- feat(update): update everywhere at once: TUIs restart, a release notice, linked machines (v0.0.70) (9e86ebe6)

### Fixes

- fix(machines): stricter transport checks for machine links (v0.0.69) (d31d8099)

### Documentation

- docs: full review of 2026-11 (usability, quality, features, orchestration, security, parity) and a RESEARCH sweep (246a3088)

### Other

- test(boot6): the self-update test is unix-only, like its helpers (36a7b639)
- build(deps): bump notify from 8.2.1 to 8.2.2 in the cargo group (466623f1)

## v0.0.68 (2026-11-11)

### Fixes

- fix(machines): the daemon's pairing words name no CLI command; the CLI adds its own (d3a1e891)
- fix(machines): many machines pair with one host, and stay linked (v0.0.68) (a6d5f2db)

## v0.0.67 (2026-11-10)

### Features

- feat(tui): x removes an ended session again (owner's call) (adf78b8d)
- feat(cli)!: wait --scrollback takes an optional line count, as read does (5916b4ff)
- feat(errors): a refusal carries its way through; each client offers it its own way (e4219e8a)
- feat(rename): worktrees and projects can be renamed, in the CLI, TUI and web (bceb28bb)
- feat(names): session names are unique per project (e7f5c554)

### Fixes

- fix(store): rusqlite 0.41 (SQLite 3.54, RUSTSEC-2026-0459); own migration runner (7e4af329)
- fix(ci): doc links name derive() the function; no new expect in worktrees (3ef5b02e)
- fix(daemon): renames, releases and races the review found (1de8e3eb)
- fix(cli): resolve once, then ask: chat rm, config rm, discard, wt archive-rm (9de20ac4)
- fix(cli): a bare --scrollback is the scrollback kept in memory, in wait and read (9310c2f6)
- fix(cli): `.` is the client's directory in every address; `new -p` alone is refused (99a8c54b)
- fix(cs)!: dropping a member others depend on never discards its work (bdc53007)
- fix(protocol): a fix kind this build doesn't know reads as no fix (2f08c082)
- fix(tui,web): review fixes: offers act on their own session, retried notes, starting is live (b338f827)
- fix(profile): rm of an unknown name lists every profile, as rename does (9de84036)
- fix(cli): a refusal among several sessions keeps its way through (abe8dfaf)
- fix(web): a worktree's removal offers any refusal's way through (d965df2f)
- fix(daemon): words every client shares: no CLI flags, real sentences for what's missing (daf14d09)
- fix(cli): drop ws remove, which meant remove-project next to ws rm; docs use today's flags (39054714)
- fix: stop means stop, a dormant session asks before it goes, one sentence per question (ab7afcbe)
- fix(tui,web): a worktree that would lose work is offered by its fix, not its code (fdd9bfb2)
- fix: a project's new name follows the slug rule in every client (2e2ad96e)
- fix(cli): resolve what a removal names the one way, and act on what was asked about (923bed1b)
- fix(cli)!: scratchpad add --bullet, so --note always takes a text (589414b1)
- fix(cli): wt archive-rm and profile rm find what they remove before asking (33cc04ee)
- fix(daemon): a branch rename doesn't write back a stale worktree copy (5ce59108)
- fix: project rm's way through is a structured fix; clients act on fix, not codes (ec4cb3cc)
- fix(daemon): a PTYRO_HOME ignores the outer session's socket; `daemon start` returns (70f3a491)
- fix(cli): review fixes: relative paths are the client's, missed callers (48c2629b)
- fix(removal): resolve before asking, one release sentence, per-dialog web check, review rm --all (743fea17)
- fix(lookup): review follow-ups: names-only exists checks, handle hint, profiles, one handle helper (71fb87df)
- fix(cli): one CLI surface: short flags, values, attach, names, retitle (a504f868)
- fix(rename): no races, no stale slugs, mirrored names renamed as they are there (a43c109c)
- fix(names): review fixes: length-safe numbering, fold edge cases, one hint (ffccd294)
- fix(lookup): one resolution policy for every kind of address (ebd7fdf6)
- fix(sessions): one meaning each for stop, kill and rm; neutral daemon refusals (705c8e96)
- fix(selectors): wait --for and reached read SELECTORS; review fixes (904e9e8b)
- fix(removal): one confirmation rule for every destructive action, never by a fuzzy match (97aacaef)
- fix(names): one name policy: refuse with the fix, never rewrite (5daf3f0e)
- fix(selectors): @exited never matches dormant; one selector vocabulary (84809fe9)

### Documentation

- docs(spec): the release-name rule follows §2.3; not an owner decision (1d5f0278)
- docs(protocol): 1.38 lists release and WorktreeArchiveGet (fbde9a22)
- docs(protocol): fold the consistency pass into one version, 1.38 (77654c46)
- docs(spec): the way through is data (Error.fix, protocol 1.39) (3fffdb69)

### Other

- test(cli): no long flag is both a switch and a value, without exceptions (4503a620)
- refactor(cli)!: msg check --wait DUR is --timeout DUR (9abbef2a)
- refactor(cli)!: pick --pr is --open-pr (ebacdfed)
- refactor(cli)!: cs new --lead AGENT is --lead-as AGENT (dd725598)
- refactor(cli)!: cs rm --keep MEMBER is --keep-member MEMBER (9a31cbe9)
- refactor(cli)!: chat search --chat CHAT is --in CHAT (d71d0a93)
- test(daemon): copying a file's mode holds under any umask (9ef19c6f)
- test(m9): wait for a host op as long as the server does (b622f4c2)
- refactor: one ago()/dur() in ptyro-core for the CLI, the TUI and the daemon (2bf3b7c4)
- test: integration seams: settings wording, @pinned lists, wt rm -y, rename samples (1e54249e)
- test(m11): theme F's change-set test removes its set with -y (2fd67541)

## v0.0.66 (2026-11-08)

### Features

- feat(tui,web): creating shows every option (CF1) (e374f366)
- feat(ui): the load average on the status bar, like tmux (b65122ba)

### Fixes

- fix(pty): rustfmt the load_average export; allow getloadavg's unsafe on macOS (ac1d4048)

### Other

- release: v0.0.66 (fc64f2d0)
- test(cfg1): on_stop is six rows below clock now that load is between (35aa6d48)
- test(cli-json): the load average isn't in the shared snapshot (95aeeb44)

## v0.0.64 (2026-11-07)

### Documentation

- docs(boot): implementation plan (BOOT0–BOOT9 as stacked phases) (d1eb8436)
- docs(boot): bootstrap design (agents, tools, logins, updates); ROADMAP BOOT, RESEARCH R-BOOT (4607fbed)

### Other

- BOOT final re-review: quoted registry Path entries kept, ptyro proxy's bridge keeps ssh's console, the TUI lock test waits for free (badd4e59)
- BOOT final fix wave: the daemon follows installers' PATH, locate searches the table's vendor folders, the review's minors and carried items (6d07815f)
- BOOT9: missing agents offer setup and name Antigravity for Google; BOOT finished (cfb6effc)
- Test flakes review round 2: Enter again only where an Enter is dropped, wrapped prompts, every no-press reported (5a26ef5a)
- Test flakes review round 1: the second Enter never answers a dialog, NFS-safe lock probes (2bdbedaa)
- Test flakes: a guessed start-up working gives way to SessionStart, the fake Claude empties its box, no orphaned web server, shared lock probes (92728bdd)
- BOOT7: the leftover tests build their expected paths per component (Windows' separators) (ffb5d27d)
- BOOT7 Windows CI fixes: a backslash prefix quotes, npm's layout by the path's shape (758d9d64)
- BOOT7 re-review 2 fixes: the installers' own places, repair over delete, tool stores named (1b76bf94)
- BOOT7 re-review fixes: the vendor's copy known by its path, re-checked messages, PTYRO_NO_AUTOSPAWN in Ctx::connect (4b571723)
- BOOT7 review fixes: never moved unasked, verified at every step, removed where it lives (26b5e568)
- BOOT7: moves to the recommended installer (67c757a5)
- BOOT6 re-review 2 fixes: a WSL half that can't be checked, said only when there is one (2fce028e)
- BOOT6 re-review fixes: both halves from the merged view, a guarded Windows test (4638405d)
- BOOT6 review fixes: the file, never the link; strict versions; nothing held across a probe (31087561)
- BOOT6: ptyro updates itself (e148d64a)
- BOOT5 re-review 2 fixes: a probe never lets go of this process's own lock (7ae1391b)
- BOOT5 re-review fixes: only the OS lock says setup is running (f6d3a12a)
- BOOT5 review fixes: the daemon's agents in the TUI, one guarded write, fast offline, web retry (d8d9668a)
- BOOT5: out of date, offered (46410e4e)
- BOOT3 re-review fixes: the setup lock said up front, SPEC made true (54878f7c)
- BOOT3 review fixes: reconnects, "left for the computer", one install per machine (16ed5126)
- BOOT3: the web checklist, under Settings and as a first-run banner (d34207c4)
- BOOT2 re-review fixes: the setup guard's edges, the badge after setup, 80-column notes (1792141e)
- BOOT2 review fixes: one setup at a time, sides in turn, 80 columns (9bfe22ab)
- BOOT2: the TUI checklist, the first part of the first run (ae833902)
- BOOT4 review fixes: Ctrl+C in WSL's logins, unrecorded login sessions, unconfirmed agents (0b242c5d)
- BOOT4: logins, one account each through each tool's own sign-in (e3d91e27)
- BOOT8 review fixes: the first-run fix line uses the cmd-safe install line too (72488459)
- BOOT8 review fixes: WSL default follows the daemon's distro, cmd-safe fix line (68db0806)
- BOOT8: Windows setup into WSL, onto Windows, or both (c4f34f1d)
- BOOT1: the tools folder is resolved with the other paths, never outside PTYRO_HOME (0ce91366)
- BOOT1 review fixes: blocked items count, Windows PATH refresh, uninstall keeps tools on PATH (1273ca3e)
- BOOT1: the plan engine, `ptyro setup` and `ptyro install` (dc57db75)
- BOOT0: read Git for Windows' version, a fallible table load, rustdoc links (352f3447)
- BOOT0: the version table (ptyro_agents::catalog) (87dbc284)

## v0.0.63 (2026-11-06)

### Features

- feat(win13): every test on Windows, with a flake budget; v0.0.62 (45885980)

### Other

- release: v0.0.63 (WIN13; v0.0.62 shipped from #74) (c60cda0f)
- test(win13): two tests at a time per binary on macOS too; the TUI wizard waits for the agent (448ffa9c)
- test(win13): two tests at a time per binary on Windows; config saves retry a busy rename (4d690ed1)
- wip(win13): fixes from the fifth Windows run (0e926154)
- wip(win13): fixes from the fourth Windows run (b8f2d51b)
- wip(win13): fixes from the third Windows run (4e5d1be5)
- wip(win13): fixes from the second Windows run (a630976e)
- wip(win13): fixes from the first Windows run (25f72251)
- wip(win13): make test on Windows, with a flake budget (555bbd4a)

## v0.0.62 (2026-11-06)

### Features

- feat(shells): SHELLS windows — a split is a copy, as a pane of its number (aaeeaf46)

### Fixes

- fix(shells): review findings for SHELLS windows (a1992c82)

## v0.0.61 (2026-11-05)

### Features

- feat(windows): WIN10 start at login and toasts, WIN11 remote and machines; v0.0.61 (8982b04e)

### Fixes

- fix(windows): tell whether a process runs on Windows, so pair finds a native ptyro serve (d200dead)

## v0.0.60 (2026-11-05)

### Features

- feat(install): install.sh --uninstall and install.ps1 -Uninstall; installers ship with each release (7f0d1c9b)

## v0.0.59 (2026-11-05)

### Features

- feat(build): build ptyro.exe on Windows from PowerShell, installing what it needs (1267bdd1)
- feat(win9): an upgrade that was called off offers a restart, everywhere (d9e90099)
- feat(win9): `ptyro daemon upgrade` on Windows hands every session over (2c49c287)
- feat(win9): sessions park and adopt on Windows (d83e2c64)
- feat(win9): structured agents on Windows get pipes a handover can stop (9c19b70d)
- feat(win9): a console session's handles, copied and adopted (f4371e91)
- feat(win9): read a Windows pipe on a thread a handover can stop (a449e3ed)
- feat(win8): find agy where its Windows installer puts it; ROADMAP and SPEC for the findings (2f345561)
- feat(win8): doctor says whether Codex runs commands in its Windows sandbox (4e255486)
- feat(tui): list SHELLS' new shell in the prefix menu (6ab0bec2)
- feat(win8): worktrees on Windows: long paths, Dev Drive, self-tests that run (d627c222)
- feat(win8): Claude on Windows uses the Git Bash ptyro found (d63d6ab8)
- feat(win8): your status line runs under ptyro where Claude would run it (97da10b8)
- feat(win8): hook commands every Windows shell runs (5888d61f)
- feat(win8): agents found on Windows; npm's shims run what they start (b2d0890e)
- feat(win7): process and file probes on Windows; paths shown plain (1af78b4c)

### Fixes

- fix(win9): a daemon ptyro starts doesn't hold the caller's output open (1d4d6558)
- fix(win8): an npm shim whose package is gone isn't an agent (3e7cdd09)
- fix(win8): Codex's answers take the keys its screens show (effc6416)
- fix(win8): a prompt whose Enter was dropped is sent (1cd55012)
- fix(win8): a lone Esc reaches a Windows console program (ef98c608)
- fix(cli): `ls` shows an agent's status in its STATUS column (9180f94c)
- fix(win8): a session starting doesn't end the turn it starts with (61dc3a5d)
- fix(win8): Claude's Chrome extension question is a question (b9642536)
- fix(win8): a resumed Claude gets its prompt once its input box is there (db5e5686)
- fix(win7): SHELLS on a Windows daemon: labels, home, plain paths (da90d0d6)
- fix(win8): Codex 0.166's "Trust this folder?" is a question, not the composer (c77191ea)
- fix(win7): a detached daemon's children open no windows (a4b1c139)

### Documentation

- docs(win8): SPEC for the findings' fixes (prompt delivery, SessionStart, ConPTY's Esc, Codex 0.166) (6a9260eb)
- docs(win7): the detached-console test passed on Windows itself (38a40896)
- style(win8): rustfmt the long-paths registry import (53ab76b8)

### Other

- chore: v0.0.59 for the Windows build script (0df6d015)
- test(win9): the waiting program reads the console, as -NonInteractive allows (cfb1251b)
- chore: v0.0.58 for WIN9 (4e64cd12)
- test(win9): a live upgrade on Windows, end to end (3a192927)
- chore: v0.0.57 for the WIN8 findings (06a2ed6e)
- chore: v0.0.56 for WIN7 and WIN8 (3bed70c8)
- ci(wsl): no incremental cache, line tables only; the distro's disk filled at the link (c34262ec)
- build(deps): bump the cargo group across 1 directory with 3 updates (31d6b8e5)

## v0.0.55 (2026-11-05)

### Features

- feat(sh): the rest of SH (SH.9–SH.12) (6b4d7e55)
- feat(sh): SHELLS, a workspace's numbered terminals (ROADMAP SH.1–SH.8, SPEC §23) (bb21245a)
- feat(win6): each project script in the shell it's written for; CRLF fixed (bfa28e1a)
- feat(win5): keys as console records, the ConPTY shipped and checked, end-to-end tests (3e1d2db4)
- feat(win5): ptyro.exe runs and talks to a native daemon when asked (local) (0189e0b4)
- feat(win5): the daemon builds for Windows; a named pipe only its user can open (f74dd385)
- feat(win5): ConPTY sessions in ptyro-pty, each in a Job Object; make conpty (ae564d4b)
- feat(win4): platform seams: ptyro-pty's Windows side, one default shell, the daemon picks the shell (abf1a406)
- feat(win3): finish the Windows client: WT colours, release zips, install.ps1 (1dbfd7a3)
- feat(win3): the Windows client, tested on Windows; WT and doctor (7855da62)
- feat(win3): first run finds the WSL daemon; sessions open in a new tab (4e4b1da3)
- feat(win3): ptyro.exe builds and drives the WSL daemon (4a84d9a6)
- feat(win3): the client crates build for Windows (8e26f2d5)
- feat(win0.4): make check-windows; what the Windows build needs (ef2df8f6)
- feat(win2): ptyro daemon keep-alive and doctor's wsl survival check (2cc7fc7b)
- feat(win2): choose Windows Terminal's progress ring per state (4ee23bbe)
- feat(win2): WSL bridges, doctor checks, Windows Terminal progress, make test-wsl (99efa6c2)
- feat(win2): detect WSL, shown in About and doctor (bfb6b80c)
- feat(m3.14): open in a terminal app installed here (macOS, Linux) (4d281c0b)
- feat: make rust-install on native Windows (Git Bash, MSYS2, Cygwin) (c512a9e6)
- feat(m3.14): open in offers only installed editors, the file manager and a shell (40399ebb)

### Fixes

- fix(sh): what the code review found in SH.9–SH.12; v0.0.55 (6f0241d3)
- fix(sh): a match watch reads the screen every tick, not only after counted output (WSL CI) (d871553b)
- fix(sh): what the code review found (ab5bdf09)
- fix(win5): hooks reach a native daemon; uninstall stops one (ba48c2b3)
- fix(win5): the named pipe keeps a backlog, as a socket does (547e6391)
- fix(win5): sessions get Ctrl+C even from a detached daemon; closing never blocks (11f6fa37)
- fix(cs): land's no-checks grace on the monotonic clock (8b3dacd8)
- fix(win4): an import only Linux's test uses is Linux's (macOS lint) (98a09caa)
- fix(win3): install.ps1 picks ARM64 on ARM64 machines (f38fbf44)
- fix(win2): no block in a match scrutinee (clippy) (f004684e)
- fix(win2): a holder whose proxy died is ended before the next starts (31a7003f)
- fix(settings): remember which programs are on PATH for a minute (6a36d328)
- fix(win2): the daemon holds WSL open; pair --open for the Windows browser (c52495d1)
- fix(spike-wsl): PID 1's start from /proc/1/stat; ps -o lstart drifts on WSL (c4c095a5)

### Documentation

- docs(sh): SHELLS, a workspace's numbered terminals (SPEC §23, ROADMAP SH, R-UX-40…42) (c96190ac)
- docs(win5): check-windows covers every crate (099d79df)
- docs(win5): README, SPEC, ROADMAP, RESEARCH; check-windows covers the daemon; 0.0.52 (9494b9fb)
- docs(win0.5): the owner decides (d) and (g): live upgrade by handover, bundled ConPTY (4b3c7836)
- docs(spec): the daemon's hold, end to end for an hour (6c90c568)
- docs(spec): Windows toasts from WSL seen in the notification log (490e5b55)

### Other

- build(win5): check-windows checks the binary, not its Unix integration tests (d6db17bf)
- spike(win0.2, win0.3): ConPTY, measured; a pseudoconsole can be handed over (f46e6191)
- test: macOS runs the WSL tests it can (/proc is Linux; master's CI was red on the editor one) (5cd3c94e)
- ci(win2): run make test-wsl on a hosted Windows runner (b3461a3f)
- test(win): baseline make check passes in WSL2; spike-wsl finds Windows tools off PATH (b40519f5)
- test(m9): the web's editors are what's installed, not always nvim (f2bac84c)

## v0.0.45 (2026-11-02)

### Features

- feat(ux3.7): quick new starts the worktree's agent; one Default agent setting (c9a32dd4)

### Fixes

- fix(glob): match in time linear in the pattern times the path (c973b413)
- fix: fish's and pwsh's startup files follow $XDG_CONFIG_HOME (5c9a8465)

### Documentation

- docs(roadmap): bring the Windows handoff up to date (e52b6eef)

### Other

- Clarify agent rules on quick help and asking questions- Require quick help to make every possible action obvious under the Principle of Obviousness, and tell agents to ask questions when a request is unclear- Note that the chat.db exception to the metadata-only database rule may change in the future (147a0785)
- Ignore .claude/ (6f0fc46b)
- test(win1): the doctor's XDG check uses stand-in shells (768da41d)

## v0.0.44 (2026-11-01)

### Features

- feat(tui): Z folds the whole sidebar, and Z again puts back what was open (d9478229)

### Fixes

- fix(tui): a workspace header folds by hand, and a fold of your own drops Z's saved layout (eabf70e4)
- fix(tui): folding again keeps the first fold's layout; Z on hand folds keeps the deeper ones (1226762b)
- fix(tui): Z unfolds by what's on screen, so what arrives while folded can't strand it (41412606)
- fix(test): m7 finds a worker's report in check_messages' reply too (03519ee2)

### Documentation

- docs(tui): the sidebar fold actions say they fold workspaces too (56f5885f)

## v0.0.43 (2026-11-01)

### Features

- feat(shell): shell integration with no setup in bash, zsh, fish and PowerShell (WIN1) (01b2c27f)

### Fixes

- fix(test): win1 on Linux runners: their XDG_CONFIG_HOME, and pwsh's cold start (b961454e)
- fix(test): win1 on CI runners: no zsh on Linux, PSReadLine's typeahead on macOS (90d0c582)
- fix: four races CI hit on master and the v0.0.42 release (d97bf373)
- fix(docs): escape argv[0] in a shell.rs doc comment (bf1c7ad1)

### Documentation

- docs(win): handoff to the Windows machine (db270736)
- docs(win): Windows and PowerShell research, the WIN milestone and the owner's decisions (10fb0077)

### Other

- test(m6): a PR question must reach the inbox; say what there was when it doesn't (8128e58d)
- spike(win): make spike-wsl, the WSL survival spike (WIN0.1) (d15f95f8)
- release: v0.0.43 (04309d93)

## v0.0.42 (2026-10-31)

### Fixes

- fix(git): worktree add, remove and prune take turns per repository (d3ef4d64)

### Other

- release: v0.0.42 (22f3df2d)

## v0.0.41 (2026-10-30)

### Features

- feat(chat): a chat's history tools search and read linked machines, within its scope (CHAT7) (77c5de14)
- feat(chat): the web's chat list picks a machine's chats (`chat ls --machine`) (1929ddda)
- feat(chat): `@` in the TUI's composer offers the chat's folders, as the web's does (c69d3fcd)

### Fixes

- fix(chat): chat.db in use at start names who has it (program and pid, from lsof) (00075a9d)
- fix(chat): OpenCode is sent nothing before ptyro listens to its events (40dc0393)
- fix(chat): a chat's live frames are split without an expect (the unwrap ratchet) (f92ec8b3)
- fix(chat): an answer is to one permission card: another waiting (or none) refuses it (117ec99b)
- fix(chat): tests for @pinned and @unread, a helper's warnings, the chats-off wording (991ec6d2)
- fix(chat): changes wait for the answer, an incognito chat lasts while read, big chats are sent in parts (a4017c6a)
- fix(chat): the TUI review's findings: replies find their own view, drafts per chat, rebindable chat keys (55fa2843)
- fix(chat): [keys] takes chat: and chatlist: tables, and the settings panel lists them (6515da39)
- fix(chat): web follows config reloads, opens chats the list lacks, side chats under their chat, and the missing controls (f4fcd4bd)
- fix(chat): late output stays off a new branch, a resumed engine's first question alerts, agents' copies go with a chat (e7fa626a)
- fix(chat): --json waits for the answer on every asking verb, --timeout on new and fork, search with no match exits 0 (e90eddf8)
- fix(chat): bare `chat` takes new's flags, a `/` message isn't lost, `chat ask` reads any bytes, web focus and folders (900558d6)
- fix(chat): a turn cut off before its answer is closed at start, a stop that isn't heard ends the agent (95bcefa7)
- fix(chat): a chat's agent never streams, side chats nobody follows go (046a12e5)
- fix(chat): a stop isn't a failed resume, a reconnect follows the chat again, another profile's agent asks first (c608881a)
- fix(chat): chat text stays out of the inbox, --keep beats [chat] incognito, Codex chats start with app and plugin MCP servers, ` goes back and forth to a chat (af563db8)

### Documentation

- docs(chat): SPEC §22 says what is built (protocol, addresses, chat.db's errors, incognito, agents' copies), CHAT7 for the ask tools on every machine (0b252060)

### Other

- release: v0.0.41 (9ae228a9)
- test(chat): two messages at once are one answer and one refusal (8a03efdf)
- test(chat): a stopped engine's stderr stays off the new branch (fails before #44) (eef48269)
- release: v0.0.40 (32af0e73)
- test(chat): find the side chats' chat by its handle, not its title (written behind the answer; slow runners raced it) (057ceecf)
- ci: macos-14 → macos-15 (GitHub retires the macos-14 image on 2026-11-02; its brownouts fail jobs) (22469892)
- release: v0.0.39 (0f153d6c)
- release: v0.0.38 (87f0437a)

## v0.0.37 (2026-10-30)

### Features

- feat(worktrees): delete and purge archives; gc measures disk; the doctor nudges to clean up (81e34d40)

### Fixes

- fix(chat): CHATS heading folds, composer edits like a shell line, opened chats take the keys (74b4a350)

### Documentation

- docs(keys): Ctrl-Q G cleans up; test: scope sample for worktree_archive_delete (e76f8dc5)

### Other

- release: v0.0.37 (13360847)
- release: v0.0.37 (6e0fd6e1)

## v0.0.36 (2026-10-30)

### Features

- feat(tui): the prefix twice goes to the sidebar; prefix q sends the prefix (2ece43c5)

### Other

- release: v0.0.36 (d29c341a)
- test: accept the session model field in the cli-json snapshot (0f67e54f)

## v0.0.35 (2026-10-30)

### Other

- release: v0.0.35 (b9a788b5)

## v0.0.34 (2026-10-30)

### Features

- feat: a filtered sidebar keeps only the chat last written to, instead of hiding the CHATS section (fa9f5a41)
- feat: sidebar filter (all/running/active) in the TUI, web and ls; quick shell and scratchpad stay when focus moves between shown panes (dedbeab7)

### Fixes

- fix(chat): an answer is never lost to a live chat dropped mid-send (fc1926c5)

### Documentation

- docs: changelog for v0.0.34 (52319d85)

### Other

- release: v0.0.34 (861fc83d)

## v0.0.33 (2026-10-30)

### Features

- feat(chat): ask several agents one question, and import the agents' own histories (CHAT5) (4907b4d9)
- feat(chat): Gemini out of the box, and CHAT4 tools and tasks (b8c51d08)
- feat(chat): meaning search, opt-in (CHAT5, SPEC §22.10 tier 3) (1ba2ef16)
- feat(chat): branches, forks, side chats, incognito and search (CHAT2, CHAT3) (f6341fce)
- feat(chat): chats in linked machines' workspaces (CHAT1.9) (fb21b647)
- feat(chat): CHATS in the TUI sidebar and the chat view, the web's Chats page, backup and docs (CHAT1.7, CHAT1.8) (a8cecea8)
- feat(chat): the chat engine, protocol 1.22 and `ptyro chat` (CHAT1.3–CHAT1.6) (90193570)
- feat(chat): chat.db store, the chat record types and the [chat] settings (CHAT1.1, CHAT1.2) (998a5e69)

### Fixes

- fix(chat): the clients keep to the chat a reply is for, and import, task and compare take every flag in the TUI and on the web (d2f8fb0d)
- fix(chat): keep profiles and incognito apart in tasks and compares; harden import, meaning and MCP (572cbc7b)
- fix(chat): stopping engines that crossed an upgrade no longer delays its clients (b261f508)
- fix(chat): a new follower never replaces what a starting engine said (5d487a3d)
- fix(chat): no engine is stopped or cut off by the daemon's own start (15ac4539)
- fix(chat): what the code review found (6f32356c)

### Other

- release: v0.0.33 (43bd1f63)
- release: v0.0.32 (abbb6d3f)
- chore(chat): reserve chat.db schema v3 for meaning search (CHAT5) (644615ea)
- release: v0.0.31 (8b9f7b50)
- release: v0.0.30 (931ed1af)

## v0.0.29 (2026-10-29)

### Features

- feat(web): pinch to zoom the terminal; a wide session opens readable on a phone (6a687e71)

### Other

- release: v0.0.29 (9165684c)
- test: fix two flaky tests (9ec74fb0)

## v0.0.28 (2026-10-29)

### Features

- feat(serve): a new certificate makes a new service worker (c0231711)

### Other

- release: v0.0.28 (a7fa7cc9)

## v0.0.27 (2026-10-29)

### Features

- feat(web): offline over Tailscale says to check Tailscale on this device (62543a74)

### Other

- release: v0.0.27 (b6d03ac4)

## v0.0.26 (2026-10-29)

### Features

- feat: name fields swap what a name can't hold for _ as you type, in the TUI and the web (v0.0.25) (abe1084a)

### Fixes

- fix: a session started in another machine's worktree from the wizard goes to that worktree's workspace, not the selected row's; a request naming a workspace of one machine and a worktree of another is refused with the fix, not sent to the wrong machine (aa47d8a2)

### Other

- chore: ignore .DS_Store (b887d087)
- spike: CHAT0 results (make spike-chat, make spike-chat-fts; SPEC §20.8, corrections to §22.5-22.17, ROADMAP CHAT0 done) (503d1e28)

## v0.0.25 (2026-10-29)

### Features

- feat: untracked files' lines count in a worktree's +N (09f19b7f)

### Documentation

- docs: spec the chat feature (SPEC §22, ROADMAP CHAT, RESEARCH R-CHAT) (607410e4)

### Other

- release: v0.0.25 (b0c87064)

## v0.0.24 (2026-10-29)

### Features

- feat: Tailscale's certificate is automatic over Tailscale: no remote.tailscale_cert setting, no first-run question, no Web.tailnet_cert or cert_ask in the protocol (520396c5)
- feat(remote): serve Tailscale's certificate for the tailnet name (9e58eb41)

### Other

- release: v0.0.24 (fa7d8b93)

## v0.0.23 (2026-10-29)

### Fixes

- fix: machine add says at once when the other machine runs another version, with the fix, instead of a bare "connecting" (0af23a14)

### Other

- release: v0.0.23 (1b4356b4)

## v0.0.22 (2026-10-29)

### Features

- feat: the quick shell's line is tinted while its drawer is open; the drawer and the scratchpad's popup tuck away when focus lands on another pane or another session or workspace shows; a shell that exits is removed (agents stay), [ui] shell_exit = keep restores the exited row (3451f54e)
- feat: the quick terminal's sidebar line is named `›_ quick shell` and sits first under its worktree, right below the worktree's name, so the one shell every worktree has is always the same place and called what it is. The web already says Quick shell. (495dbe65)

### Fixes

- fix(tui): shorten a long host name so the sidebar header keeps the workspace (6aef0068)
- fix(web): keep the reply box from covering the bottom of the session (0addd689)
- fix(tls): sign the server certificate with an rcgen 0.14 Issuer (4f4b9538)

### Documentation

- style: rustfmt the sidebar header (46c66921)

### Other

- release: v0.0.22 (4a9103e6)
- release: v0.0.21 (9960ffd8)

## v0.0.18 (2026-10-28)

### Features

- feat: who can reach the web app is one setting. [remote] access (localhost | tailscale | open) and port replace listen, tailscale, local, insecure and trusted_proxy; the web app is always HTTPS; tailscale binds loopback and the tailnet addresses only. Old config files are read as what they meant. Adds the Principle of Obviousness to AGENTS.md (9b617863)

### Fixes

- fix(tui): keep the cursor on the program's prompt after painting links (5ed227cc)

### Other

- release: v0.0.18 (6b8342c0)
- chore(deps): bump rcgen from 0.13.2 to 0.14.10 (ba8a47bc)
- chore(deps): bump similar from 2.7.0 to 3.2.1 (25c5479f)
- chore(deps): bump notify from 8.2.0 to 8.2.1 in the cargo group (6fb38880)
- test: a wait for 'serve is listening' ignores a socket connected to itself (flaky Connection refused) (963de000)

## v0.0.16 (2026-10-28)

### Other

- release: v0.0.16 (e0660482)
- chore: version 0.0.16 (dc154c1a)
- test: three tests that failed on CI's runners. send --raw's checks the order, not how the tty echo interleaves; the TUI switch gets room to land; the carried-listener test runs on Linux only (macOS 14 breaks it, which is why the daemon never carries its listener) (89c27f35)

## v0.0.15 (2026-10-28)

### Fixes

- fix: a client transport without its pipes is an error, not a panic (the unwrap ratchet failed CI since MM1) (6dbd15a1)

### Other

- release: v0.0.15 (25cc5e47)
- chore: version 0.0.15 (4e89590d)

## v0.0.14 (2026-10-27)

### Features

- feat: a new worktree's branch is named like the worktree, without the ptyro/ prefix (UX3.6) (9e815480)

### Fixes

- fix(H2.7): remote.public_url, notifications.callback.public_url and callback.listen are checked when the config loads; serve says which half of a certificate pair is missing instead of quietly using its own (44bca259)
- fix(H2.7): the Windows 'unsupported' message lives in ptyro-core, which every crate builds on, so it comes first (ddf94a59)
- fix(H2.7): PTYRO_TEST_* knobs and the fake-gh command exist only in debug builds; send --raw's escapes move to ptyro-core, so a release links only the fake agent the tour and agent check use (f4551a57)
- fix(H2.7): keys typed while the TUI asks the terminal for its colours are replayed, not lost (bcd71ea7)
- fix(H2.7): raw bytes (send --raw) wait for a prompt being typed instead of landing between its text and its Enter (708b9fa6)
- fix(H2.7): an editor the daemon starts on the computer is reaped when it exits, not left a zombie (7a7836de)
- fix(H2.7): serve.log moves aside to serve.log.1 at 5 MiB, so a long-lived web server can't fill the disk (a741e768)
- fix(H2.7): cs rm calls off a push or land waiting at a gate (its gate closes, cancelled) instead of refusing as busy for up to a day (d1d1173b)
- fix(H2.7): a renamed workspace keeps its saved view, the TUI's last-workspace note and quick new's memory; a removed one's projects go to main instead of nowhere (2b973731)
- fix(H2.7): a live upgrade carries PTY masters, pipes and daemon.lock over a socket, so the lock is never let go and a child spawned meanwhile inherits none of them (the listener, which macOS can't carry, is made inheritable only at the exec) (b7068c7c)
- fix(H2.7): a session's leader stays a zombie until its group is empty, so a late signal to the group can't reach a process given the recycled id (81d74ce7)
- fix(H2.7): a session's scrollback is capped at 4 million cells, so a wide one keeps fewer lines (was lines × width, up to a billion cells) (c471decb)
- fix(H2.7): a browser's WebSocket messages are capped at 4.25 MiB, before login too (was 16 MiB); the web app says so instead of sending one over (f8711878)

### Documentation

- docs(H2.7): ROADMAP marks it done; SPEC notes the carried descriptors, the zombie leader, the client message limit, serve.log rotation, the scrollback cap and raw sends waiting (e15fa40f)
- docs: AGENTS.md project rules: no co-authored lines, CLI/TUI/web parity is required, bump on every feature (71db59e3)
- docs: MM1.0 many machines decided: workspaces on other machines, symmetric, mirrored, same version (SPEC §16.4b) (1fd95bb8)

### Other

- release: v0.0.14 (45d7078f)
- chore: version 0.0.14 (3ce179ec)
- MM1: other machines' workspaces beside yours, in one sidebar, one CLI and one phone app (v0.0.13) (6c3067e4)

## v0.0.12 (2026-10-27)

### Features

- feat: UX3 daily flow: full-sized panels, splits only on request, quick new, created means shown (v0.0.12) (55b300d0)

### Fixes

- fix: wait up to 5 s for a worker's reply before the lead's summary (flaky on loaded CI runners) (aab80eba)

### Other

- release: v0.0.12 (5f97f91f)

## v0.0.11 (2026-10-26)

### Features

- feat: addresses printed in a TUI pane are clickable links (OSC 8), as in the web terminal (878b49b6)
- feat: the burst-of-agents logo is the project's primary logo: README, docs, favicon, PWA (incl. maskable) and apple-touch icons (3668ce10)

### Documentation

- style: cargo fmt (fmt-check failed on master) (329c35c6)

### Other

- chore: bump to v0.0.11 (6ea836c0)
- chore: bump to v0.0.11 (979de5b6)

## v0.0.10 (2026-10-26)

### Other

- release: v0.0.10 (4c44af11)
- refactor: one scratchpad again: the per-project pads are removed (v0.0.10) (f7e06d08)

## v0.0.9 (2026-10-26)

### Fixes

- fix: Homebrew packaging verified (make brew-check), release gate unblocked (zstd 0.14.3, crypto-bigint 0.7.10) (v0.0.9) (49a21896)

### Performance

- perf: make install builds in seconds: an incremental `local` profile instead of a from-scratch cargo install (v0.0.9) (50dadbcd)

### Other

- release: v0.0.9 (da1b8eb6)

## v0.0.8 (2026-10-26)

### Features

- feat: UX2.3 a shell opens where it belongs: a drawer when the project is open, its own panel when not (f36c794e)
- feat: a config panel that makes sense, per-project scratchpad, About, pushed state, safer pairing (v0.0.8) (31b72520)

### Other

- release: v0.0.8 (3befb8c9)

## v0.0.7 (2026-10-25)

### Features

- feat: H2.1-H2.3 locks that survive panics, a release pipeline with gates, provenance and an SBOM, an installer, ptyro uninstall and backup; docs tested against the code (f5e1ef7f)
- feat: CFG1 one configuration panel: the settings schema, the TUI panel, ptyro config set|get|list…, and the web's Settings, from one table (fc424153)
- feat: CFG1.1/1.2 the settings panel in the TUI and ptyro config list|get|set|unset|add|rm|rename|schema (c118ff42)
- feat: CFG1.0 the settings schema: one description per config key, comment-keeping edits, and a view of every value with where it comes from (608d1586)
- feat: WEB1.8 a real terminal in the web: type into the session key by key, a phone key row, mouse, scrollback, selection and copy, find, links, resize-to-screen (77af1777)

### Fixes

- fix: two tests that were racy on Linux (a freed inode number reused for the next socket file; landing a set while its agents were still reading the restore) (d8e7b52b)
- fix: the tour's agent can commit on a machine with no git identity (its own HOME with a .gitconfig); make test runs every test binary (1afa192f)
- fix: p256 0.14 (RUSTSEC-2026-0387 in crypto-bigint 0.5), and a test that assumed a stopped daemon leaves no socket file (81bc5b64)
- fix: a review of the whole codebase: ~150 verified findings fixed (security, robustness, correctness) and the rest recorded as H2 in the ROADMAP (ac73e5b2)
- fix: a managed `ptyro serve` leaves when its daemon does, so a crashed daemon's server can't hold the port from the next one (46af6c39)

### Other

- release: v0.0.7 (a1663987)
- test: two Linux-runner flakes: a reset under a refusal's reply, and the shell's own directory standing in for the OSC 7 one (cdd6db2d)
- test: wait a moment before the first tap on New task (2b80d010)
- test: the browser test taps New task again on a fresh page if the first tap came before the projects loaded (7ed4a18f)
- test: the PR baseline comment exists before the first poll (a slow runner saw none); the browser test prints the page when a scenario fails (5168b6bb)
- test: H2.4 the tests that didn't exist: scope table, store migration and downgrade, handoff fixture, upgrade race, sinks, landing, gates, web e2e in headless Chrome, five fuzz targets (98bd7a99)
- chore: bump the version to 0.0.4 for CFG1 (4711bffc)

## v0.0.3 (2026-10-24)

### Features

- feat: WEB1.9 the web app's server is a setting you can find: ptyro web on|off|status, daemon start --serve, an init question, TUI actions, More → Web app (cca739c8)
- feat: NOTE1.1-NOTE1.6 the scratchpad in the TUI and the web, MCP tools, doctor, docs (85537c62)
- feat: web polish: session search, keys, offline banner, waiting count in the title; request-shape tests; fixes found by driving every page (08edc2ff)
- feat: WEB1.6 settings and health on the web, and WEB1 is done (c67a0aec)
- feat: NOTE1.0, NOTE1.4 the scratchpad file, PTYRO_SCRATCHPAD, ptyro scratchpad, merging writes and ScratchChanged (3f24dafc)
- feat: WEB1.5 runs and change sets on the web: runs, gates, fan-out compare and pick, recipes, change sets with their contract, checks, checkpoints and merge train (35cf24e5)
- feat: WEB1.4 review and ship on the web: the diff with line comments for the agent, commits, commit, integrate, the PR and its checks, the review queue (e3d9f120)
- feat: WEB1.3 projects and worktrees on the web: the Projects tab, a worktree's page, workspaces, clean-up, archives, leases, radar, checkpoints (078aec9f)
- feat: WEB1.2 sessions on the web: new task, the session menu, scrollback, events, replay, export, broadcast (2aa673a1)
- feat: WEB1.7 ptyro serve speaks HTTPS by default, with a certificate it makes (77213aef)
- feat: WEB1.0, WEB1.1 the parity check covers the web, and every command is audited for it (8b4e407b)
- feat: UX1.22 the tour, done for real: a task to clean-up with a pretend agent (fecac74a)
- feat: UX1.26 several lines in ptyro's own boxes; a paste stays in the box (c7a77a1d)
- feat: make reset starts ptyro over, after a summary and a yes (4d4426e7)
- feat: quit ptyro from the TUI (C-q C-d): every session and the daemon stop, after a yes (263ffcba)
- feat: UX1.3 opt-in summaries, a line from a small model after each turn (14c227bd)
- feat: TUI prompts check input as it's typed instead of failing after ⏎ (cb138203)

### Fixes

- fix: a daemon never deletes another daemon's socket (95a1ea7f)
- fix: a turn is the agent's own turn end, counted once, not every working → idle (94c4bf49)
- fix: status selectors match the status ptyro shows, not only self-reports (756c0032)
- fix: Codex sessions show their task and last reply again (hooks trusted on Codex 0.164) (c5042021)
- fix: a session started in a subdirectory of a project starts there, not at the worktree root (1335cb11)
- fix: resume a session that suspends itself on Ctrl-Z, and say so (d39aa8ac)
- fix: removing a session closes the panes showing it instead of leaving them empty (8dcae2f4)
- fix: a worker's turn summary is its own reply, not the screen's last line (92a8ef30)
- fix: changeset-demo waits for member turns to end before restoring the set checkpoint (346e6c05)
- fix: the collision radar no longer warns a finished fan-out's candidates about each other; deflake m10/m11 (deaeac2e)

### Documentation

- docs: roadmap NOTE1 (the scratchpad), R-UX-32 (80e7b60e)
- docs: roadmap CFG1 (config panel), WEB1.8 (web terminal), WEB1.9 (serve with the daemon) (0fb90ab7)
- docs: regenerate CHANGELOG.md (cf57911f)
- docs: several lines in one prompt, in every client; roadmap UX1.26 and TLS by default (WEB1.7) (79b7e08a)
- docs: the CLI, the TUI and the web are all first class; roadmap WEB1, web parity (83d635ac)
- docs: regenerate CHANGELOG.md (43dfeefd)
- docs: j/k and the sidebar numbers skip quick terminals (1eb53e56)
- docs: roadmap UX1.25, a quick terminal per worktree that one key toggles (6a3a8a97)
- docs: bring keys, config, CLI and spec docs in line with the code (7178a8dd)
- docs: regenerate CHANGELOG.md (0905e9fc)
- docs: roadmap UX1, out of the box, and make the TUI first class (c3293c7c)
- docs: roadmap an agent started inside a shell session (R-AGT-09) (ebf6f77d)
- docs: roadmap registering a project from the TUI when there is none (86590856)
- docs: roadmap sidebar resizing by drag and by keys (e90d0ba3)
- docs: README install points at the prebuilt release tarballs; the Homebrew tap is not published yet (14ccc661)

### Other

- release: v0.0.3 (20e64d13)
- test: UX1's "Done when" end to end, and the fixes closing UX1 out (2cd1ec86)
- UX1.25: a quick terminal per worktree, in a drawer one key toggles (25ede4d7)
- UX1.21: every CLI command has a TUI path, and the check is strict (785c15c0)
- UX1.20: a health badge with a fix for each finding (168adf69)
- UX1.19: a first run in the TUI, and home (baad19c7)
- UX1.10, UX1.11: work from a PR, a branch or your changes, and a first worktree's setup (4a5f1167)
- UX1.12, UX1.13: finish a worktree, archive it when done, and a shell beside its agent (b650c011)
- UX1.14, UX1.15, UX1.16, UX1.18: learn the keys by using them (d19e23b7)
- UX1.17: messages offer the fix instead of a command to type (79500681)
- UX1.9, UX1.24: say what to do, and everything has a name and a title (f2622a09)
- UX1.4: an agent started by hand in a shell says what it's doing, and can be adopted (4660f2c4)
- UX1.5, UX1.6: the repository you're in is a project, and "no project" asks for one (c39ab10a)
- UX1.7, UX1.8: resize the sidebar by dragging its edge, or with < and > (e6ab1c4c)
- UX1.1, UX1.2: sidebar rows say what each session is doing (da00a98f)
- UX1.0: make tui-parity holds every CLI command to a TUI path (9f0ef3f3)
- UX1.23: a removed or stopped session's pane shows the next one (08ecae13)
- test: verify-claude checks that Claude's Stop carries the turn's reply (62f2fb45)

## v0.0.2 (2026-10-22)

### Features

- feat: Ctrl-Q and Ctrl-Space are both prefixes by default (6e35691e)
- feat: the default prefix is Ctrl-Q (7fab60a2)

### Fixes

- fix: make changelog works on macOS (a51029a6)
- fix: a late prompt hook no longer resets a pending verify bounce; tokio 1.54.0 (yanked) -> 1.54.1 (78ffdd07)
- fix: path addresses find their project or worktree on macOS too (f6dd8a3d)
- fix: a session started inside a worktree finds it on macOS (/var is /private/var) (40a5909a)
- fix: config hot reload works when the config dir is reached through a symlink (macOS /var) (86eb5792)
- fix: a PTY with no foreground group on macOS no longer panics the daemon (f2789ba3)
- fix(test): the pairing claim helper sends a Host the serve check accepts (92d98ebf)
- fix(test): keep the restart test's job alive long enough to compare pids (d91deb8d)
- fix: SPEC and ROADMAP for the security review (M1-M3) (92b2902a)
- fix: ptyro pair prints a one-time code, not the token (security review M2) (2e462321)
- fix: agents can't answer for a person by other routes (security review M1) (f8d741d7)
- fix: background git runs no repository code (security review M3) (45156d2c)
- fix: notify-send gets -- before agent text; document desktop_command placeholders as untrusted (ce2fe531)
- fix: sandbox demo server binds 127.0.0.1; say the sandbox isolates state, not security (585587ba)
- fix: write the user config 0600 (dirs 0700); ptyro doctor warns when it's readable by others (5efeb6d4)
- fix: an ACP "allow" never picks allow_always when the agent offers no allow_once (0375c5f9)
- fix: catch dangerous agent args in every spelling (pairs, =value, short forms, one-string commands) (d3fc5754)
- fix: honour [clipboard] allow_write, cap OSC 52 writes at 1 MiB, keep them out of the paste buffer (d85990ab)
- fix: contract patches and review patches use private tempfile scratch space (42c27479)
- fix: serve host check uses contains (clippy) (a7717ee7)
- fix: approve/deny link listener follows serve's safe-address rule unless insecure (b91f1632)
- fix: serve checks Host against expected names; trusts X-Forwarded-For only from a configured proxy (bbcedea1)
- fix: parse push endpoints strictly (no userinfo, fragments, backslashes) before the host allow-list (6ffc6f11)
- fix: start a structured session's driver only once the session is registered (7a29a2a4)

### Documentation

- docs: regenerate CHANGELOG.md (cc3d84b3)
- docs: regenerate CHANGELOG.md (90b7fa8f)
- docs: regenerate CHANGELOG.md (d735931d)
- docs: regenerate CHANGELOG.md (30eb5217)

### Other

- release: v0.0.2 (2830a046)
- build: make bump sets the release version (6f2a9029)
- Ignore local git config file in .gitignore- Add /.gitconfig entry to .gitignore so a repo-local git identity file is not accidentally committedCo-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com> (f0d84af3)
- Fix rust install (no homebrew, real install) (8c85e6c3)
- build: make rust-install installs rustup and the pinned toolchain (Linux, macOS) (6a21d6da)
- ci: time out hung jobs (e17e8e09)
- ptyro: initial public commit (f1a18fbb)

