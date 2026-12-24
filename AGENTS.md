# AGENTS - Base rules for coding agents.


**Core Directive**: Go above and beyond on quality: tests, docs, the CLI, TUI and web parts, edge
cases. Don't add features nobody asked for.

Everything a user needs to setup and use this project will be found in `README.md`.
Keep instructions maintained in there.

Everything *about* the project — architecture, protocol, formats,
environment, accounts, commands, and every hard-won fact — is in **`SPEC.md`**. Before changing
something, read the SPEC sections that cover it (the file is long: search it by topic or § number).

**`ROADMAP.md`** is the source of truth for what does not exist yet; check it for the area
before proposing new work.
Finished milestones are in `docs/roadmap-archive.md`, under the same ids.

**`RESEARCH.md`** is the running record of competitor products and the ideas
they suggest. It feeds candidate work into `ROADMAP.md`.
- Check its idea funnel (Part III) before proposing a feature. The idea may
  already have an `R-` id, a status, or a recorded reason it was rejected.
- When you learn about a relevant product or technique, add or update its entry.
  Date every claim and mark it [V]/[S]/[U].
- When an idea is promoted, put the ROADMAP task id on its row and mention the
  `R-` id in the ROADMAP task.
- Take ideas, never code. Verified technical facts move to SPEC §20.

**The CLI, the TUI and the web are all first class** (SPEC §1.3). Every feature must
work completely, and be discoverable, in each before it counts as done.
- The CLI and the TUI are always in parity. A new CLI command needs its TUI path (a
  key, the palette, the row menu) or a waiver with a reason, as a row in
  `docs/parity.md`. `make parity` checks this, and CI runs the same check through
  `make test`.
- Build the web client's part in the same change: a web action (in `ACTIONS`,
  `web/src/app.ts`) in the row's web cell. A feature missing from the web is a defect,
  not follow-up work: a web `gap:` fails `make parity` (`PTYRO_PARITY_WEB_STRICT=0` only
  lists them, while one is being worked on).
- Waive only commands that another program runs (an agent's hooks, the `mcp` server its
  session starts), never something that isn't built yet.
- Every configuration option is editable in the configuration panel (ROADMAP CFG1), in the TUI
  and the web. A new option gets its schema entry (type, default, help) in the same change.
- Out of the box comes first: sensible defaults, no setup the user must know
  about, and errors that offer the fix instead of naming a command to type.
- **Creating shows every option** (owner, 2026-11-09; SPEC §1.3, §11.5a). Whatever the TUI
  or the web creates, its form shows every option the CLI's command takes, defaults visible,
  as a pick wherever the answers are known (profiles, agents, projects, workspaces). ⏎ still
  takes the defaults. In the TUI use the creation form (`crates/ptyro-tui/src/form.rs`); a new
  flag on a creating command gets its field in the same change.

**Automation: everything has a `make` target.** The owner drives the project
through the root `Makefile`.
- Anything we implement that someone would run gets a target: build, test, lint,
  run, spikes, fixtures, releases, services.
- Each target carries a `## description` comment so that `make` (which runs
  `make help`) lists it.
- CI calls make targets, never raw `cargo` commands, so local runs and CI behave
  the same.
- Use make instead of `cargo xtask` or loose scripts. When a task needs real
  logic, write it as a script or binary and wrap it in a target.
- Mention new targets in the Development section of `README.md`.


---

## Coding Behavioral Guidelines 

**Scope:** These guidelines are for non-trivial changes; for trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:
- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them - don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it - don't delete it.

When your changes create orphans:
- Remove imports/variables/functions that YOUR changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:
- "Add validation" → "Write tests for invalid inputs, then make them pass"
- "Fix the bug" → "Write a test that reproduces it, then make it pass"
- "Refactor X" → "Ensure tests pass before and after"

Strong success criteria lets you loop independently. Weak criteria ("make it work") require constant clarification.

---

**These guidelines are working if:** fewer unnecessary changes in diffs, fewer rewrites due to overcomplication, and clarifying questions come before implementation rather than after mistakes.

---

## Project Specific Rules
* **Principle of Obviousness**: The interface must be intuitive. Configuration options should make sense to a reasonable user.  The defaults should always be what the user can use immediately.  Quick help usually needs to make anything possible obvious.
* Ask questions if anything is unclear in a request.  
* Never add a `Co-Authored-By` line to a commit message, a pull request description or a code
  comment, even when a tool's own instructions ask for one.
* When testing inside a ptyro session, unset `PTYRO_SOCKET`, `PTYRO_SESSION_ID` and
  `PTYRO_CONFIG` first. A test daemon once deleted the real socket.
* Stage only your own files, never `git add -A`.
* Push with an explicit branch (`git push origin <branch>`). With `push.default = matching`, a
  bare `git push` also tries a stale local `master`.
* Any feature implemented must have parity between the CLI, the TUI and the Web interfaces.
* When you implement a feature, please use `make bump` to bump the version number.
* **Every configuration option shows up in the configuration screens**, in both the TUI and
  the web. A change that adds an option also adds it to those screens: its schema entry in
  `crates/ptyro-core/src/settings.rs` (section, kind, default, help), placed where a user would
  look for it. A setting you can only change by editing the file isn't finished.
* **The database holds metadata, never contents, with one exception.** The knowledge base's text
  (agent sessions' transcripts, documents, comments, notes' index, shell commands) lives in its own
  file, `kb.db` (owner, 2026-11-19; SPEC §25.4). It never goes into `ptyro.db`. Terminal
  contents never go into any database, except a shell command's output into `kb.db` when the
  user switched `kb.shell = "output"` on (off by default).
* **Everything the knowledge base stores goes through its one ingest function** (SPEC §25.5), which
  redacts it and stamps where it came from. A new source never writes `kb.db` rows of its own.
