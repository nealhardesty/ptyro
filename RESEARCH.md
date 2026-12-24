<img src="docs/logos/ptyro-icon.png" alt="ptyro" width="72" align="right">


# ptyro — Research

> A running record of **products in the same space as ptyro** and the **ideas they suggest**. Its
> job is to feed the funnel of candidate work into `ROADMAP.md`.

This file is the source of truth for **what others are doing and what we might learn from it**.

| Question | Where it lives |
|---|---|
| What ptyro *is* and how it works | `SPEC.md` |
| What ptyro will build | `ROADMAP.md` |
| How to use what exists | `README.md` |

Nothing here is a commitment. An idea becomes work only when it is promoted into `ROADMAP.md` with a task id.

**Last full sweep:** 2026-10-20 (ten parallel research passes, over 100 products and sources).
**Last partial sweep:** 2026-11-11 (orchestration emphasis; one research pass, web only; the
watchlist re-checked, 12 new entries, about 30 updated; see §II.6 and the Changelog).
**Latest sweep:** 2026-12-16 (four parallel researchers using the authenticated `gh` CLI and the
web: segments A–I, the herdr and tuios deep dives, the watchlist and the open claims; see §IV.4
and the Changelog).
**Next sweep due:** 2027-01 (see §IV.4 for the cadence).

---

## Contents

- [How to use and maintain this document](#how-to-use-and-maintain-this-document)
- [Executive summary](#executive-summary-2026-10-20) ·
  [Addendum 2026-11-11](#addendum-2026-11-11-what-three-weeks-changed) ·
  [Addendum 2026-12-16](#addendum-2026-12-16-what-five-weeks-changed) · [Landscape map](#landscape-map)
- **Part I — Product catalogue:** A. TUI/tmux managers · B. GUI workspaces · C. Terminals & multiplexers
  (+ protocol landscape) · D. Cloud/async agents · E. Remote & mobile · F. Orchestration products ·
  G. Agent CLIs & adjacent tooling · H. Chat clients and conversation history ·
  I. Knowledge bases and agent memory
- **Deep dives — herdr and tuios:** DD1 herdr · DD2 tuios (identity, architecture, status model, OSC 7501 interop, head-to-head, ideas)
- **Deep dive — Windows and PowerShell:** DD3 (how others ship on Windows, platform facts, ptyro's Unix surface, design options, stages)
- **Part II — Orchestration deep dive:** practitioners · research evidence · workflow engines ·
  coordination protocols · synthesis (recipe primitives, `ptyro mcp`, mailbox, delivery, M10) ·
  [II.6 What changed, 2026-11 sweep](#ii6-what-changed-2026-11-sweep) ·
  [II.7 What changed, 2026-12 sweep](#ii7-what-changed-2026-12-sweep)
- **Part III — Idea funnel:** Top 15 · full catalogue (R-ids, with the 2026-11 sweep's rows last, then four new rows from 2026-12-16) · not recommended
- **Part IV — Watchlist, re-checks, SPEC §20 candidates, cadence, positioning** · Changelog

---

## How to use and maintain this document

**Purpose.**
1. Know the field: who else hosts, multiplexes, isolates and orchestrates coding agents, and how.
2. Be honest about where others are ahead. Each entry's **Gaps** are the things a product does
   better than ptyro or that ptyro hasn't planned, written generously.
3. Turn that into **numbered idea candidates** (Part III) that the owner can promote, park or reject.

**Status markers** (same spirit as SPEC §20):
- **[V]** verified against the product's own docs, repo or a local binary on the date given.
- **[V-local]** checked on this machine (`--help`, generated schemas, binary strings).
- **[S]** secondary sources only (blogs, aggregators, comparison pages).
- **[U]** uncertain: sources conflict, or it comes from memory.
- Star counts and versions are snapshots from the date checked.

**Entry template** (keep entries in this shape):
```
#### <Segment letter><n>. <Product>
- **URL:** · **Class:** · license/pricing · stack
- **Maturity [V|S|U YYYY-MM-DD]:** stars, last release, activity
- **What it is:** one paragraph
- **Special:** what makes it stand out
- **Gaps (positive):** what it does better than ptyro or that ptyro lacks; note "planned Mx" where ptyro already plans it
- **Weaknesses vs ptyro:** brief
- **Ideas:** → R-XXX-nn ids in Part III
```

**Idea lifecycle.**
1. New ideas get an id `R-<AREA>-<nn>` in Part III with status `new`.
2. When the owner promotes one, add the ROADMAP task id to its row (`→ M7.12`) and reference the R-id in the ROADMAP task text. When it ships, SPEC and README take over as usual.
3. If it is `parked` or `rejected`, keep the row and say why, so the idea isn't re-proposed blind.
4. Ids are stable: never reuse one.

**Rules.**
- **Ideas, never code.** Read other projects to learn; never copy their code. Licenses here range
  from MIT to AGPL, BSL, Elastic and Commons Clause.
- Describe ptyro on its own terms. Products that shaped ptyro are credited in SPEC §20.6 and the
  README "Inspirations". This file compares; it does not imply ptyro is derived from anything.
- A hard technical fact discovered here (a hook name, a flag, an escape sequence) belongs in
  **SPEC §20** once it is verified. Part IV.3 lists candidates waiting to graduate.
- Date every claim. The field moves weekly. In October 2026 alone: OSC 7501 went public, two
  products shut down, and ACP v2 shipped an alpha.

---

## Executive summary (2026-10-20)

1. **The core idea is no longer rare.**
   - "A daemon that owns agent PTYs, one worktree per task, a status sidebar" now ships in **herdr**
     (Rust, ≈45k★ on 2026-10-20; 55.6k★ on 2026-12-16), **tuios**, **Claude Code's own agent view**, and every major GUI vendor (Codex
     app, Cursor 3, Copilot app, Antigravity 2.0, JetBrains Air, VS Code, Zed).
   - ptyro wins on the **combination**:
     - terminal-native over plain SSH;
     - exact screen restore and reboot survival;
     - **identity profiles** (account + git author + SSH key + gh login);
     - **hook + OSC status with explicit precedence**;
     - **CLI/`--json` parity**;
     - **cross-vendor orchestration with daemon-enforced policy**;
     - **multi-repo change sets** (nobody else has them; thurbox is the closest).
   - **The deep dives sharpen this.** tuios already ships much of M4–M10, and herdr has funding plus a plugin ecosystem covering M3/M6/M7/M9 gaps. The lasting moats are profiles, the project/worktree lifecycle, exact restore with durable history, the declarative orchestration engine, and change sets (see *Deep dives*).
2. **Claude Code now natively covers single-vendor orchestration.**
   - It has background supervisor sessions, agent teams (mailbox + task list), cross-session
     messaging over a per-session socket, and resumable JS workflows.
   - ptyro should **consume** these surfaces (socket, hooks, `claude agents --json`, `WorktreeCreate`)
     rather than duplicate them.
   - ptyro should differentiate on what they lack: other vendors, reboot survival, **mid-run human
     gates**, verified-done, compare-and-ship, and multi-repo work.
3. **Orchestration's binding constraint is human review attention, not agent count.**
   - Practitioners run **2–6** agents.
   - Research shows that **picking the winner**, not generating candidates, is where results are lost.
   - Parallel *writers* on shared code fail; parallel attempts, readers, reviewers and verifiers work.
   - The most valuable orchestration features are therefore **verified-done**, a **ranked review
     queue**, and an **evidence-ranked compare**.
4. **The post-PR loop is the biggest workflow gap.**
   - Cloud agents (Claude Auto-fix, Jules CI Fixer, Amp, Cursor, Copilot) and orchestrators
     (Composio) route CI failures and review comments back to the agent automatically.
   - ptyro's plan stops at opening the PR.
5. **The protocols matured fast. Each change below needs a spike before we build on it:**
   - **OSC 7501** is Mitchell Hashimoto's public Program Status Protocol (spec revs 0.2 → 0.4 in four days).
   - Ghostty 1.4 parses it, Rex and tuios implement it, and Claude Code and Crush emit it.
   - **ACP** has a registry of ~42 agents, and v2 adds `state_update`.
   - **MCP 2026-07-28** went stateless; Tasks are now an extension that no coding CLI implements.
   - **Codex** can run its TUI against an app-server that ptyro owns.
   - **Gemini CLI** was replaced by **Antigravity CLI** for consumer accounts on 2026-06-18.
6. **The market is consolidating.** These shut down or were archived: BloopAI (Vibe Kanban),
   Roo Code, Terragon, Overstory (now Warren), Crystal (now Nimbalyst), and Omnara's mobile product
   (pivoted). (Since then: Conductor to Meta, Cursor to SpaceX, Jules closing; see the 2026-12-16 addendum.) The durable niches are **vendor-neutral, self-hosted, terminal-native, multi-repo**,
   which is where ptyro sits. Being open source with no service to shut down is a selling point.

**Top 15 idea candidates** are in **§III.1**. The orchestration deep dive the owner asked for is
**Part II**.

### Addendum (2026-11-11): what three weeks changed

The summary above stands. This addendum records what the 2026-11 partial sweep found; the detail
and the sources are in **§II.6**. Marks as everywhere: [V] the vendor's own page was fetched on
2026-11-11, [S] secondary only.

1. **Every large vendor now ships the same four orchestration shapes.**
   - A **command center** for background sessions: Claude `claude agents` (still a research
     preview), Codex **`codex agents`** (labelled *Stable* in the docs), GitHub Mission Control [V].
   - **Scripted workflows:** Claude dynamic workflows; **Copilot dynamic workflows** (public
     preview, 2026-10-01) [V].
   - **Lead and subagents:** Claude agent teams (still experimental), Copilot `/fleet`, OpenCode 2
     background subagents [V/S].
   - A **cloud coordinator over many sessions:** **Claude Projects** (public beta), Copilot's
     connected cloud experience (GA rollout from 2026-10-28), Amp Spaces (2026-11-06) [V].
2. **Three things this document said the vendors lack are no longer missing.**
   - Codex CLI has **`--worktree`** and a command center (A17 and G2 said it had neither) [V].
   - Copilot's dynamic workflows **pause at checkpoints for a human** and resume [V]. Claude's
     workflows still have "no mid-run user input" [V], so mid-run gates set ptyro apart from
     Claude, not from every vendor.
   - Claude Code 2.1.319 added **MCP task support** [V]. "No coding CLI implements Tasks" (item 5
     above, §II.4, §III.3) is out of date for Claude Code.
3. **The vendors' phones now steer your own machine.** Claude Remote Control did already. Codex
   has `codex remote-control start|stop|pair` (experimental) and GitHub Mobile starts and steers
   sessions on a local device registered through Mission Control (2026-10-28) [V]. Each is one
   vendor only; ptyro's remote is still the only one that shows any program.
4. **The research since the summer backs evidence-first orchestration and argues against
   coordination by chat** (§II.6):
   - Two agents on one codebase with no orchestrator: 62% → 16% on contradictory tasks, and a
     chat channel recovers little (ParallACT, 2026-10-30) [V].
   - A designated coordinator gives no reliable gain; shared files cut output tokens by about
     42% at eight agents (1,902 runs, 2026-08) [V].
   - 27.67% of 107k agent pull requests conflict on merge (AgenticFlict) [V]; merged agent PRs
     draw follow-up fixes at 1.62× the odds of human ones [V].
   - The gap between visible and held-out tests grows 28 points per tenfold growth in code size
     (SpecBench) [V].
5. **OSC 7501 is spreading without changing.** The spec is still rev 0.4 (2026-10-10) [V].
   **kitty 0.50.0** (2026-11-03) shows the status in its tab bar, the first mainstream terminal to
   do so; **Ghostty 1.4.0** (2026-10-27) parses it but "the Ghostty GUI ignores it for now" [V].
   herdr still has no release with it.
6. **Renames and moves:** Superset is now **Paradev** (MIT, was Elastic); Composio's Agent
   Orchestrator is now **Orchestrator.inc** (Apache-2.0, 14.4k★, desktop and phone apps); Goose
   lives at `aaif-goose/goose`; `srt` at `anthropics/sandbox-runtime` with a Windows alpha [V].
   One correction against ptyro's interest: **thurbox's README no longer shows one session
   spanning several repositories**, so the "closest to change sets" note needs a re-check.
7. **What it means for ptyro.** Host and show the vendors' own orchestrators (a row per Claude
   workflow, team, Codex task, Copilot fleet) instead of rebuilding them. Put the work into what
   only a neutral host can do: runs that cross vendors, review by a different model family,
   **rehearsing parallel branches merged together before any lands**, evidence that a `done` is
   real, identity per workspace, and a real terminal that outlives everything. 24 new ideas are
   in §III.2 "From the 2026-11 sweep".

### Addendum (2026-12-16): what five weeks changed

The summary and the 2026-11-11 addendum stand. This addendum records the 2026-12 sweep (four
parallel researchers, the authenticated `gh` CLI and the web; detail in the segments, §II.7 and
§IV). Marks as everywhere; star counts are GitHub API snapshots from 2026-12-16 unless marked.

1. **The market kept consolidating, now at the top.**
   - **Conductor was acquired by Meta** (reported 2026-11-04); sign-ups stopped, Conductor Cloud
     shut on 2026-11-20, the desktop app is maintained "until early 2027" (B1) [V of reporting].
   - **Cursor is owned by SpaceX** (closed 2026-08-14) and the app was **renamed Grok Build on
     2026-11-30**; `@cursor` becomes `@Build` (B13) [V banner, S detail].
   - **Google Jules winds down on 2026-12-31**, read-only since 2026-11-11 (D3) [V].
   - Vibe Kanban is "sunsetting" yet ships weekly maintenance releases with security fixes (B5);
     Ona's acquisition by OpenAI has no closing announcement [U]; `kimi-cli` was archived for a
     successor (G11-G16).
   - The durable claim is not "ptyro will outlive them" but that local ownership of sessions,
     export, no account and no ptyro-run relay (web push still goes through the browser's push service, and
     `remote.access` can be set to open) are real selling points when a cloud-only product can
     close in a year.
2. **The "agent status through the terminal" lane closed fast, from the outside in.** The OSC 7501
   spec is still rev 0.4 (2026-10-10), yet **tmux master** now exposes it as formats and forwards
   it (unreleased 3.9), **Microsoft Intelligent Terminal** consumes it (C19), **herdr** has it on
   master and in its preview, **Codex** emits it from main, Grok Build, Pi and Crush emit it, kitty
   and cmux show it. ptyro's own consumption is table stakes; its edge is what the record cannot
   carry (hook-derived confidence, precedence, worktree and PR state). Re-emitting one aggregate
   record outward (R-STA-07) is now cheap and expected, and tmux does it per pane.
3. **Phones and desktops are now first-class everywhere.** herdr has a native desktop app and free
   iPhone, iPad and Android apps (but they cannot see TUI sessions) (A1); **T3 Code** (102,732★,
   MIT, E11) ships desktop, web and native phone apps for any ACP agent with Tailscale, LAN and QR
   pairing; Paseo (28.2k★) ships weekly; **cmux 2.0** (2026-12-16) adds an iPhone app in beta (README says TestFlight, cmux.com links the App Store), a
   remote daemon and ACP chat tabs; Orca, Paradev, Jean, Nimbalyst, Amp and Antigravity all list
   phone or remote-host features. ptyro's self-hosted phone access is **no longer unique**.
4. **Orca is at 188,415★ and that is attention, not adoption** (B2). Three sources agree on the
   number (API, orca.dev, Trendshift: +93,931 in 61 days, best day +3,299) and the plausible drivers
   are a README pivot to "bots in your agent IDE", trending virality and a merge pace only agents
   sustain (19,088 merged PRs in 61 days). **[U]:** star timestamps could not be sampled, so
   inorganic stars cannot be ruled out; do not quote it as users.
5. **The vendors keep absorbing the middle layer, and the worktree-safety lesson was validated.**
   Claude Code 2.1.349: `claude agents --json` documented as the supported way to read state from outside (the feature is a research preview), 35 hook events
   (count [U] ±1), a 64-subagent default, workflow resume, Projects in public beta on Team and
   Enterprise. Codex 0.178.0: `agents` and `queue` Stable, `--worktree` documented, 14 hooks,
   official memories. Claude fixed in 2.1.346 "deleting a background session also deletes a worktree
   another session uses, with its uncommitted changes": ptyro's refusal to lose unpushed work is a
   demonstrated differentiator, and Grok Build leaves cleanup entirely manual.
6. **The knowledge-base niche is crowded.** claude-mem (123k★, no longer Claude-only), agentmemory
   (31k★), funes (Hugging Face, hybrid search with a reranker, whose `recall` / `get` mirror
   ptyro's), NeptuneMemory (AWS), Codex memories and Claude auto memory (section I). ptyro's claim
   has to rest on sources the others lack, per-profile separation, private sessions, redaction at
   one ingest function and the host it sits in.
7. **Windows and WSL.** WSL stops a distro about 15 s after the last Windows-side client exits
   (SPEC §20.10 measured it; Microsoft documents `instanceIdleTimeout` 15000 ms as the default). ptyro
   holds WSL open itself while its daemon runs (`[daemon] hold_wsl`), so the survival promise holds
   for ptyro; the default catches tools that do not hold it. Microsoft's own Intelligent Terminal
   is a Windows-native agent terminal that consumes OSC 7501.
8. **Where ptyro is behind, honestly.** No native desktop or phone app; no native Windows (WSL
   only) while herdr, tuios, Orca, Amp, Emdash and Intelligent Terminal run natively; no plugin
   system (herdr's 1,507 mods, Paseo, AoE); no chat-style UI, connectors or automations (Orca Bots,
   Cursor `@Build`, Amp, Copilot); no team or funding against herdr's $6M seed; orchestration was
   removed on 2026-11-17 while tuios, thurbox, AoE, Orchestrator.inc, CAO and the vendors ship it
   weekly. Orca's pace sets a bar no hand-written project matches: compare on correctness and
   safety, not features per week.
9. **What still differs.** A real terminal and PTY for arbitrary programs (T3, Paseo, Happy and
   TaroBird are thread UIs over structured protocols); identity profiles (none of the new entrants
   shows them); CLI, TUI and web parity enforced in CI; refusing to lose work; a local knowledge
   base tied to the host; and no account and no ptyro-run relay on the easy path (web push uses the browser's push service). Claims stay phrased as "found
   none in the docs read".
10. **Open in the other direction.** cmux 2.0's website says background processes survive quitting
    the app while its repo README says they do not (C1): until re-tested, say ptyro's sessions
    "survive without tmux or a vendor cloud", not "unlike cmux". The `ptyro mcp` server should be
    checked against MCP 2026-07-28 (stateless, no `initialize`; R-AGT-12). Four new ideas are in
    §III.2 (R-REM-17, R-REM-18, R-STA-08, R-AGT-12).

---

## Landscape map

| Segment | What it is | Leaders (2026-10) | Threat to ptyro | Where ptyro wins |
|---|---|---|---|---|
| **A. TUI / tmux agent managers** | Terminal session managers for parallel agents | herdr, tuios, Claude agent view, claude-squad, AoE, agent-deck, workmux | **High.** herdr and tuios own PTYs too | Worktree lifecycle, profiles, review/PR, orchestration, `--json` parity |
| **B. GUI agent workspaces** | Electron/Tauri/native apps: worktree per task, many agents | Conductor (acquired by Meta, 2026-11-04), Orca (188k★), Superset (now Paradev), Emdash, Codex app, Cursor 3 (now Grok Build), Claude desktop, Copilot app, Air | Medium (different users) | Terminal-native, detachable daemon, SSH, identity, no vendor lock-in |
| **C. Terminals and multiplexers** | Emulators and muxes adding agent awareness | cmux, Rex, iTerm2 3.7, Zellij 0.44, tmux 3.8, Ghostty, Warp | Medium. "tmux + plugin" covers basic status | Agent model, worktrees, orchestration; daemon-owned PTYs (cmux 2.0 claims the same: unverified, C1) |
| **D. Cloud / async agents** | "Fire and forget, get a PR" | Codex cloud, Claude cloud, Jules (closing 2026-12-31), Copilot cloud agent, Cursor cloud, Devin, Amp, Factory | Medium. They own the post-PR loop | Local, any agent, real terminal, your subscriptions and keys |
| **E. Remote / mobile companions** | Phone control of local agents | T3 Code (102k★), Claude Remote Control, Happy, Paseo, Happier, CloudCLI, CC Pocket | Medium. They ship today with native apps; ptyro's web app and pairing exist but its phone path is untested on a real phone | Terminal fidelity for any program, vendor-neutral, profiles |
| **F. Orchestration** | Lead/worker, swarms, recipes, specs, task boards | Claude teams/workflows, Gas Town + beads, Ruflo, Composio AO, Goose, Spec Kit, Kiro | **High** for M7's novelty | Cross-vendor, policy, gates, verified-done, compare, multi-repo |
| **G. Agent CLIs and adjacent tools** | The agents ptyro hosts; usage, sandbox, recording | Claude Code, Codex, Antigravity, OpenCode, Copilot, Droid; ccusage, sbx, srt, asciinema 3 | Integration surface, not competitors | — |

**2026-11-11:** the map holds, with two shifts. Segment G is no longer only "integration surface":
Codex (`codex agents`, `--worktree`) and Copilot (`/fleet`, dynamic workflows, Mission Control)
joined Claude Code in shipping their own session manager, so for a single-vendor user each agent
CLI now competes with segment A. And segment F gained a layer that sits *beside* any host rather
than replacing it: coordination services over MCP or hooks (hcom, Concord MCP, fanout, F23–F24,
A19). Star counts checked on 2026-11-11 are in the entries.

**2026-12-16:** the map holds, with four shifts. Segment A now includes herdr's native desktop and
phone apps (A1) and AoE's plugins (A5). Segment B lost its two best-known commercial names to
acquisition or rebranding (Conductor to Meta, Cursor to Grok Build) and gained Orca at 188k★ (B2).
Segment C is where the 2026-10 threat materialised: tmux master, Windows Terminal's fork
(Intelligent Terminal) and kitty now carry OSC 7501, and cmux 2.0 contests the persistence claim.
Segment E grew a clear leader by stars, T3 Code (E11). Segment I (knowledge bases) is no longer a
niche. Segment F stays high-threat; ptyro does not compete on orchestration today.

---

## Part I — Product catalogue

### A. Terminal/TUI and tmux-based agent session managers

> **Headline (2026-10-20):** "own multiplexer, no tmux" is **no longer unique**. herdr (Rust,
> ≈44.9k★, the segment leader; 55.6k★ on 2026-12-16), tuios (Go, 5.5k★; 7.0k★ on 2026-12-16) and initech already ship a daemon that owns
> PTYs with detach/reattach. ptyro must win on the *combination*: projects + worktree lifecycle +
> profiles + hook/OSC status + CLI/`--json` parity + review → PR + orchestration + multi-repo.
> Segment table stakes now: web/PWA approvals, Docker/Podman sandbox, fork-into-new-worktree, cost
> & quota meters, agent↔agent messaging, SSH hosts merged into one agent list.
>
> **OSC 7501 note.** tuios also implements the **OSC 7501 Program Status Protocol** — the same
> protocol Claude Code speaks and ptyro answers (SPEC §5.6, §20.1). This is *interop*, not a
> collision: programs written for tuios report to ptyro unchanged. tuios uses the state names
> `none/working/needs_input/idle/done/errored/unknown` with `kind=auth` for login prompts; ptyro's
> probe reply advertises `idle,working,done,blocked,error` and kinds `permission,question,auth`. The
> mapping should be written down (R-STA-01).

#### A1. herdr
> **Full deep dive: DD1.** Corrections from it: the license is resolved (AGPL → dual → **Apache-2.0** since 2026-07-22). herdr *does* manage git worktrees. Claude Code status comes from **screen manifests, not hooks**. No stable herdr release has OSC 7501 and it has no `error` state; **OSC 7501 landed on master on 2026-12-05 (#6349) and ships in the preview build** (see the 2026-12-16 update). It raised **$6M (Bessemer, YC F26)**, confirmed from its own blog post dated 2026-09-08 [V 2026-12-16].

- **URL:** https://github.com/herdrdev/herdr · https://herdr.dev
- **Class:** agent-aware terminal multiplexer/runtime, own PTYs · Apache-2.0 per GitHub API [V] and, since 2026-12-16, per herdr.dev/about for the app, herdr-core and the TUI [V] (a July 2026 source said AGPL + commercial; the relicensing to Apache-2.0 is dated 2026-07-22) · "Herdr Cloud" waitlist (named as a next step in a 2026-09-07 post; no launch found by 2026-12-16 [U])
- **Stack:** Rust single binary (~10 MB); repo contains `crates/ghostty-vt` (likely libghostty-based VT, inferred)
- **Maturity [V 2026-10-20]:** 44,935★; v0.9.5 (2026-10-14); 380 open issues; #1 GitHub Trending ~2026-06-30 [S]; pre-1.0; site claimed 1,789 community plugins (a different count from the 1,507 mods herdr.dev shows on 2026-12-16, so not a drop). The earlier "largely solo [S]" is stale: a funded team exists (see the 2026-12-16 update).
- **Update [V 2026-11-11]:** 50,256★ (GitHub API); still v0.9.5 (2026-10-14), so no stable release in four weeks; Apache-2.0. v0.9.4 (2026-10-13) added `herdr plugin update`, worktree groups that survive an unavailable checkout, and Windows notifications that jump to their pane; v0.9.2 let agents report their own resume command. The 0.9.x release notes name no OSC 7501, cloud or 1.0 (https://github.com/herdrdev/herdr/releases). Community add-ons [S, awesome-agent-orchestrators 2026-11-11]: **Collie** (self-hosted phone PWA with push; no repo found on 2026-12-16 [U]), **Roamgate** (browser/PWA client, 330★ MIT, "a Herdr client for any screen" [V API 2026-12-16]), **Perch** (macOS notch approvals that jump to a herdr pane), **herduck** (a derivative that groups sessions by the piece of work they serve). Since 2026-10-30 the official apps below make these no longer the only phone route.
- **Update [V 2026-12-16]** (GitHub API; https://herdr.dev/about, /mobile, /docs/agents, /blog/herdr-raised-a-seed; CHANGELOG; releases):
  - **Maturity:** **55,650★** (1.24x since 2026-11-11), 4,479 forks, 565 open issues (603 with 38 open PRs), created 2026-03-27; stable **v0.9.5 (2026-10-14)** is still the latest stable (nine weeks), but previews ship: `preview-2026-10-12`, `10-14` and **`preview-2026-12-05`**. Master pushed 2026-12-05. Apache-2.0. Separate repos: **herdr-app** (4,189★, created 2026-10-16) and **herdr-core** (1,254★). **$6M seed led by Bessemer** (blog 2026-09-08; YC, e2vc, angels incl. Tobi Lutke; "hiring is closed"); a Dealroom entry saying $500k is wrong or early. herdr.dev shows **1,507 mods and 757 layouts**.
  - **What it is now:** three clients over one **herdr-core** runtime: the TUI, a **native desktop app** (macOS Apple silicon, Linux x86_64/arm64, Windows x86_64; launch reported 2026-10-30 [S]), and **free iPhone, iPad and Android apps** that connect to herdr-core over SSH (Tailscale works) with "no Herdr account and no server of ours in between". The page says "Herdr TUI isn't supported": **agents started in the TUI do not appear on the phone**. No answer buttons are documented (replies by typing, dictation, swipe for Esc); the app's date is [U] (a secondary source says ~2026-11-09). **27 distinct agent CLIs** are named on docs/agents (23 "supported by Herdr" plus 5 "supported by the agent itself", Kiro in both; 22 was the 2026-10-20 count). Windows is a listed desktop platform; herdr.dev/tui/docs/install calls Windows "generally available, with documented platform-specific limitations" ("beta" survives only in the `windows-beta` URL slug) [V 2026-12-16].
  - **Special (changed):** **OSC 7501 is honoured on master since 2026-12-05 (#6349)** and in the preview build; herdr.dev says agents speaking it report working, done and needs-you into the phone Inbox. No stable release has it. Codex hooks were dropped in 0.9.5 (Codex status comes from screen detection again). 0.9.4: "Restarting a Mac or shutting down Windows keeps your agents' sessions". Worktree open/create/remove, groups and `--trust-repository` exist; no setup script or `.env` copy found.
  - **Gaps (positive):** a native GUI and native phone apps over the same runtime; Windows as a first-class desktop platform; a funded team; a 1,507-mod marketplace.
  - **Weaknesses vs ptyro (added):** the phone apps cannot see TUI sessions (two product surfaces with no shared list); no stable release for nine weeks while previews ship; no profiles, knowledge base, setup scripts or `.env` copy found; no self-hosted web client (the phone route is SSH, not a web page).
- **What it is:** background server keeps terminals alive across client exit and SSH drops; after reboot restores layout and resumes supported agent sessions (processes don't survive). tmux-style prefix + mouse; sidebar of workspaces → tabs → panes, each agent labelled working/blocked/idle/done; detects 22 agent CLIs (27 on 2026-12-16); CLI + socket API so agents split panes, start and prompt other agents, wait on state; remote machines over SSH (`herdr machine add`, `herdr --remote ssh://…`) merged into one list; macOS, Linux, Windows (beta wording kept on the TUI install; a native desktop app and phone apps exist since 2026-10-30, see the 2026-12-16 update).
- **Special:**
  - Layered state detection [V]: remotely updated per-agent **detection manifests** with local overrides (`~/.config/herdr/agent-detection/<agent>.toml`) and hot reload; integration hooks (`herdr integration install claude|codex|…`); **self-report** via `herdr pane report-agent --state` / `report-metadata`.
  - **Strict "blocked"** — only when known approval UI is visible; unknown screens fall back to idle *with a reason label*; **`herdr agent explain <target>`** prints the matching rule.
  - Precise automation CLI [V]: `agent start` waits for ready; `agent prompt --wait --until` with errors `agent_blocked`, `agent_prompt_stalled` (no activity within 5 s); `agent read` refuses history reads while working; `pane wait-output --regex`; `pane read --format ansi`; JSON under `.result`; exit 1 runtime / 2 syntax; `completion_seq` turn counter; **"done" = idle but not yet seen**, cleared only by focus.
  - Ecosystem: ccgram (Telegram bridge), herdr-reviewr, Agentchute (inter-agent messaging), native support in the Moshi iOS app [S]; ships an agent skill + AGENTS.md so agents can drive it.
- **Gaps (positive):** detection manifests + `explain`; prompt-stall and already-blocked errors on `send`; done-vs-seen; multi-machine sidebar now (ptyro M9); plugin marketplace (ptyro backlog WASM); Windows (generally available per its install page); ecosystem & mindshare.
- **Weaknesses vs ptyro:** no worktree lifecycle, project model, setup scripts, ports or `.env` copy found in docs; no identity profiles; no review/PR flow; screen heuristics are the default; reports of slow rendering at 10+ panes [S]. (The earlier "bus factor one" is stale: funded team, seed 2026-09-08.)
- **Ideas:** R-STA-02 (`ptyro agent explain`), R-STA-03 (`send --wait` stall/blocked errors, turn counter), R-STA-04 (done-unseen), R-STA-01 (accept herdr `report-agent` + OSC 7501 inputs), R-ORC-18 (ship a ptyro agent skill/AGENTS.md before `ptyro mcp`).

#### A2. Claude Code native — Agent View, `--bg`, `--worktree`, Agent Teams
- **URL:** https://code.claude.com/docs/en/agent-view · `/worktrees` · `/agent-teams`
- **Class:** built into ptyro's primary agent · proprietary, subscription quota
- **Maturity [V]:** Agent View launched 2026-05-11 (v2.1.139), research preview; Agent Teams experimental.
- **Update [V 2026-11-11]:** Claude Code 2.1.322 (2026-11-10). Agent view is still "Research preview" and agent teams still "Experimental and disabled by default" (https://code.claude.com/docs/en/agents). Since 2.1.311 (https://code.claude.com/docs/en/changelog): an agent-view row shows the error when a `--bg --worktree` session could not set up its worktree (2.1.321); `/tasks` lists finished subagents under "Earlier in this session" so one can be reopened and messaged (2.1.319); `SendMessage` reaches a running background agent sooner (2.1.317); a sandbox escape when creating a worktree was fixed (2.1.319). The docs now count **five** ways to run in parallel: subagents, agent view, agent teams, dynamic workflows and **Projects** (D11).
- **Update [V 2026-12-16]:** Claude Code **2.1.349** (2026-12-16). Agent view is **still "research preview"** ("interface and keyboard shortcuts may change"); agent teams still experimental, off by default; no GA found. Changes in 2.1.337–2.1.348 (changelog 12-04..12-15): finished agents stay "ready" up to **4 hours** instead of one (2.1.341); `/background` and `/fork` in Code mode (2.1.339); failed or stopped workflows can be **resumed** with `p` in `/workflows` (2.1.345); `/remote-control <message>` and `/remote-control off` (2.1.347); worktree fixes: removal despite saved work, subagent worktrees stuck locked, and (2.1.346) **deleting a background session no longer deletes a worktree another session uses, with its uncommitted changes**. Agent-view docs add filters (`s: a: n: o:`), PR numbers (`#N`, `!N` for GitLab), `--restricted`, `claude rm --discard-unpushed` / `--force-remove-worktree`, `Ctrl+S` group by directory, **`Ctrl+T` pin** (stops the ~1 h unattached shelving), `worktree.bgIsolation: "none"`. The group list reads Pinned / Needs input / Working / Ready for review / Completed. `claude agents --json` is documented as the supported way to read state from outside (G1; research preview). The same worktree-data-loss class of bug fixed twice in a week makes ptyro's "removal refuses to lose unpushed work" a demonstrated differentiator, not a hypothetical one.
- **What it is:** `claude agents` is one table of every background session; a per-user **supervisor** hosts sessions that survive supervisor restarts, auto-updates and sleep. Groups Pinned / Ready for review / Needs input / Working / Completed; **Haiku-generated one-line row summaries**; linked PR status coloured by PR/CI state; **Peek** (Space) shows the pending question; **inline reply**, numbered choices by number; attach/detach with →/←; dispatch bar with `@subagent`, `@repo`, `/skill`, `! cmd`, `#PR`. Background sessions move into `.claude/worktrees/<id>` before writing; commit, push, draft PR, never main or force-push. `claude --bg`, `--exec` (shell job, no model), `attach`, `logs`, `stop`, `respawn --all`, `rm` (refused with unpushed commits), `claude agents --json`, `daemon status|logs|stop`. **Auto-shelving**: idle unattached sessions stop after ~1 h and resume on attach. `claude --worktree`: **`.worktreeinclude`** (gitignore syntax), `worktree.baseRef`, **`--worktree "#1234"`** from a PR/MR, `git worktree lock` while running, periodic stale sweep, `WorktreeCreate`/`WorktreeRemove` hooks for other VCS, edits to the main checkout blocked.
- **Special:** first-party knowledge of Claude's state (permission prompts, MCP input requests); PR/CI-driven "Ready for review" grouping; summaries; peek/reply; careful worktree safety (unpushed refusal, locks, sweep, submodule/LFS, symlink refusal); documented state under `~/.claude/jobs/`.
- **Gaps:** AI row summaries; PR/CI-aware grouping; peek + inline reply; auto-shelve; worktree from PR; `.worktreeinclude`; worktree locking.
- **Weaknesses:** Claude-only; local only; research preview; one account per supervisor (`CLAUDE_CONFIG_DIR`); no ports/setup scripts beyond hooks; doesn't multiplex non-Claude programs; worktree deleted with the session (until 2.1.346, even a worktree another session used).
- **Ideas:** R-AGT-02 (ingest `claude agents --json`/adopt), R-WT-01 (`.worktreeinclude` + `WorktreeCreate`-style hooks), R-WT-02 (`ptyro new --pr 1234`), R-UX-01 (opt-in summaries), R-RES-01 (auto-shelve), R-UX-02 (peek & reply).

#### A3. tuios
> **Full deep dive: DD2.** Corrections from it: tuios now ships review notes, checkpoints, `ship pr`, `fan compare/verify/keep`, an MCP server, ACP/Codex workers, held approvals with risk rules, and multi-host plus phone pairing. Hooks cover **11** events, not 10 (the v0.13.3 README says **ten** again on 2026-12-16; check HOOKS.md before keeping either number [U]). The precedence ladder also has a `transcript` rank, and in the code `detect` ranks above `stall`. It implements OSC 7501 **rev 0.2** with a bare probe reply.

- **URL:** https://github.com/Gaurav-Gosain/tuios · tuios.dev · MIT
- **Stack:** Go, Charm (Bubble Tea v2, Lipgloss v2)
- **Maturity [V]:** 5,529★; v0.10.1 (2026-10-17); very active.
- **Update [V 2026-12-16]:** **6,985★**; **v0.13.3 (2026-11-16)**, nothing newer in a month despite daily pushes; MIT (https://github.com/Gaurav-Gosain/tuios/releases). v0.13.0's release build failed (nothing published). **v0.13.1 (11-15)**: "a task board that runs itself, from a card to a pull request" and **live daemon upgrades** (`tuios daemon upgrade` keeps panes running, macOS/Linux; the first move from 0.12.1 needs `tuios restart-server`). v0.13.2: agents-view polish (plan paged read, `answer_advance`, questions as keys, `r` replies, `X` rejects). **v0.13.3 (11-16) is a security release** (four private reports): a removed paired device kept SSH access (`tuios hosts remove` now deletes the key), OSC 133 marks could fill daemon memory (now capped 64 lines / 16 KiB), panes could take every daemon connection (now 896 of 1,024 for panes, hooks and plugins; 64 per pane), hooks and exec inherited a pane's environment. About **nine advisories in four weeks** counting v0.11–0.12's five. README now: 19 harness integrations, 24 detected agent CLIs, `[agents.approvals]` one-key answers (Claude Code, opencode, Kilo, Qwen Code), **pane grants** (`read write fan respond admin`, `--grants`), a per-machine `[hosts]` policy, a read-only `tuios mcp` scoped to its own session, **experimental `tuios-mobile` (Android Inbox, answer approvals)** and **experimental `guios` desktop window** (macOS/Linux/Windows), `tuios-web`, an experimental off-by-default remote protocol, Windows binaries (ConPTY), FreeBSD/OpenBSD builds. The OSC 7501 revision it implements was not re-checked [U]. **Gaps (positive):** live daemon upgrade without killing panes (ptyro's own upgrade path: not compared here); pane grants as a capability model. **Weaknesses vs ptyro:** the advisory rate; the new apps are experimental; no profiles or knowledge base found.
- **Update [V 2026-11-11]:** 6,496★; v0.12.1 (2026-10-31); MIT (https://github.com/Gaurav-Gosain/tuios/releases). v0.11.0 (10-25): an **agent cockpit** (`ctrl+b i`) with threads, diffs and an Artifacts tab; the New agent sheet starts **up to 8 attempts**, `c` compares them and **`j` starts a judge agent**; lock mode; plugins installed from git with approval. v0.12.0 (10-30): a **task board** with cards linked through `fan` and `start-agent`, a **Settled shelf** for finished agents, **calm mode**, **return notes**, `tuios tutor`, file drag-and-drop into panes. **Five security advisories in a week** (v0.11.0–v0.12.0): one pane could answer another pane's agent (GHSA-78rj-pghh-vh42); a linked machine could read or overwrite files; repository hooks ran outside a pane; pane text typed commands at the prompt; a denial of service in `tuios ssh` (GHSA-m75w-mvwc-578j). The OSC 7501 revision it implements was not re-checked [U].
- **Gaps (2026-11-11):** the judge key and the 8-way attempt sheet are one keypress from the create dialog; a board tied to fan-out; the shelf and calm mode as attention controls. **Lesson:** the advisories are the cost of the pace, and each one is a check for ptyro's own surface: can one session answer another's approval, can a paired machine write outside its sessions, do repository hooks run outside the worktree, can pane text reach a prompt.
- **Ideas (2026-11-11):** → R-UX-45 (settled shelf, calm mode, return notes), R-SEC-08 (the four checks as a standing test).
- **What it is:** terminal window manager + multiplexer with its own daemon (survives detach, daemon restart, reboot with layout/cwd restore); BSP / master-stack / scrolling tiling; 9 workspaces; vim-style modal keys; palette; zoom. `tuios integration install` wires 19 harnesses; detects 24 agent CLIs. **Inbox (Prefix+i)** — approvals, questions, mail, errors, finished turns across sessions *and machines*, answerable inline. `tuios ask-human`, `tuios send-agent-message`. **`tuios fan`** — one prompt to several agents, each in its own worktree; `tuios worktree pull` from remote machines. SSH server mode; Tailscale attach; **tape DSL** to record/replay/run headless; JSON verb protocol; hooks on 10 events; `tuios-web`.
- **Special:** OSC 7501 implementation with a formal **precedence ladder** — report > program > osc > screen > stall > detect; a source may only overwrite claims at or below its rank; a losing report returns `"applied": false`; a **visible-blocker override** lets a screen rule briefly beat a stale higher-ranked claim (claim ≥2 s old and output printed since). Also consumes herdr's pane state protocol.
- **Gaps:** formally specified precedence with `applied:false`; actionable cross-machine inbox; `kind=auth`; tape record/replay (ptyro M8 recorder); fan-out shipped (ptyro M7).
- **Weaknesses:** a window manager first — no project model, ports, profiles, review/PR.
- **Ideas:** R-STA-01 (publish ptyro's precedence table, `applied:false`, state-name mapping), R-STA-05 (`errored` + auth-blocked feeding profile health), R-UX-02 (actionable inbox), `ptyro fan` alias for `fanout`.

#### A4. Claude Squad (smtg-ai)
- **URL:** https://github.com/smtg-ai/claude-squad · **AGPL-3.0** · Go, needs tmux + gh
- **Maturity [V]:** 8,632★; v1.0.20 (2026-08-20), activity slowed.
- **Update [V 2026-11-11]:** 8,783★; no release since 2026-08-20 (GitHub API). **[V 2026-12-16]:** 8,985★, still v1.0.20, AGPL-3.0; one fix commit landed 2026-11-13 ("remove gh repo sync call that always fails before push"), so not frozen, but treat it as resting.
- **What it is:** each agent (Claude, Codex, OpenCode, Amp, Gemini, Aider) in its own tmux session + worktree; preview & diff tabs; `c` commit-and-pause, `s` commit-and-push; experimental `--autoyes`; named program profiles; `cs`.
- **Special:** simplest mental model; **"pause"** commits WIP and releases the worktree so the branch can be checked out in the main repo.
- **Gaps:** pause/resume; opt-in auto-yes (not on ptyro roadmap).
- **Weaknesses:** tmux; coarse status; no API/JSON/profiles/ports/setup; AGPL; slowing.
- **Ideas:** `ptyro pause` / `resume` (R-WT-05); per-profile opt-in auto-approve policy with audit (R-SEC-03).

#### A5. Agent of Empires (AoE)
- **URL:** https://github.com/agent-of-empires/agent-of-empires · MIT (one file Apache-2.0 from herdr) · Rust
- **Maturity [V]:** 3,370★; v1.20.0 (2026-10-15); 169 open issues.
- **Update [V 2026-11-11]:** 4,134★; v1.22.3 (2026-11-09) (https://github.com/agent-of-empires/agent-of-empires/releases). The "Structured View" is confirmed as **ACP** and is now the default where it can start (v1.22.1); **structured fork** through `claude-agent-acp` 0.94.0 and ACP sessions kept running while a background task is open (v1.22.0); subagent children folded under their parent (v1.21.0); **`acp switch-account`** and `restart --tool` switch a Claude account under a running session (v1.22.3); the CLI creates sessions through the daemon and the HTTP create call accepts a **parent session** (v1.22.1); resume of sandboxed Codex sessions from a verified private store (v1.22.3).
- **Update [V 2026-12-16]:** **5,502★** (+33% in five weeks); **v1.28.0 (2026-12-11)**; roughly weekly releases (v1.23 11-11, v1.24 11-15, v1.25 11-18, v1.26 11-25, v1.27 12-05, v1.28 12-11) plus nightlies; MIT. README: Windows only via WSL2; tmux still the base. New since 11-11: a **plugin system** with featured installable plugins (v1.25–1.28); ACP "Structured view" hardened (approval buttons work offline and by keyboard, subagent state, runners survive a lost control channel, queued prompts drain during background work); an **account limits and failover** table (v1.25; per its configuration guide `acp.rate_limit_failover` is opt-in, off by default, host Claude sessions only, not per-account usage tracking); an **MCP server for session-to-session prompts with `wait_for`** (v1.26/1.28); web: `--auth none` now requires `--behind-proxy` (v1.26), phone-friendly settings; sandbox hardening (hook installers no longer follow planted links); an `aoe-daemon-client` crate. `aoe serve` (web/phone view) is the nearest peer to ptyro's web app. **Gaps (positive):** plugins; account failover on limits; agent-to-agent prompts with wait; sandbox maturity. README lists 8 agents against herdr's 27.
- **What it is:** each agent in a tmux session; 16 agents auto-detected (deprecated CLIs flagged); worktrees; **multi-repo workspaces**; Docker, Podman or **Apple Containers** sandboxes with shared auth; web dashboard with mobile-friendly **"Structured View"** and `aoe acp doctor` (likely ACP; details [U]); diff view; resume and fork; profiles; repo hooks in `.agent-of-empires/config.toml`; MCP; "tool sessions", **"scratch sessions"**; push notifications; `t` toggles the paired shell.
- **Gaps:** structured mobile view now (ptyro M9+M10; ptyro's structured sessions removed 2026-12-08); multi-repo (M11); containers incl. Apple Containers (backlog); HTTP API; scratch sessions; paired shell; ACP doctor.
- **Weaknesses:** tmux; undocumented status detection; no ports or identity profiles found.
- **Ideas:** companion-shell key per task with the same profile env (R-UX-03); scratch sessions (no project, temp dir); `ptyro doctor` covering hooks, per-profile `gh auth`, ACP, OSC support (M5); a read-only status web view before full M9 (R-REM-04).

#### A6. Agent Deck (asheshgoplani)
- **URL:** https://github.com/asheshgoplani/agent-deck · MIT · Go/Bubble Tea, own tmux socket
- **Maturity [V]:** 1,127★ but **4,354 commits**; v1.16.30 (2026-10-18); very active; seeking co-maintainers. **[V 2026-11-11]:** 1,246★; v1.16.38 (2026-11-07) (GitHub API); features not re-read. **[V 2026-12-16]:** 1,407★; v1.16.45 (2026-12-12); weekly releases; MIT; still tmux-based. v1.16.44 (2026-12-06) added **`agent-deck stats`**: a read-only per-session view with status and time in state, cost today and 7 days, **plan-limit percentage per account**, PR/issue/review links and error kinds taken from Claude/Codex/Pi transcripts without storing their text; `stats --fleet` merges snapshots from several machines; `stats security` probes the host (logins, failed ssh, authorized_keys fingerprints, listening ports) with a status_history table; fewer tmux processes on large fleets (57 sessions). Also: `.worktreeinclude` copies skip symlinks, `agent-deck secret set|list|rm|push`, and the conductor's notify daemon never types into a permission dialog. Quota-per-account with history and fleet stats is now shipped here (feeds R-USE-01 and R-USE-02).
- **What it is:** ~12 agents; running/waiting/idle/error via "smart polling" plus hooks for Codex (`codex-hooks install`) and pi. **MCP manager** — toggle MCP servers per session; **MCP pooling** over Unix sockets (claims 85–90% less MCP memory) with reconnecting proxy. Native **fork into a new worktree** carrying uncommitted changes and Docker settings. **Conductor** — persistent orchestrator session that auto-answers routine questions and escalates the rest, Telegram/Slack bridge, 15-min heartbeat; **watchers** route webhooks, GitHub events and ntfy into it. Docker sandbox; web UI with push (token auth off-loopback); SSH remotes with self-install and `remote drain`. **Cost dashboard** from Claude transcript hooks; daily/weekly/monthly **budgets with enforcement**; `agent-deck usage` shows Claude's **5-hour and 7-day quota windows**. Profiles `[profiles.work.claude] config_dir`; **`agent-deck session switch-account <session> <account>`** moves a session — conversation included — to another account.
- **Special:** closest overlap with ptyro **profiles**; a working lead-agent ("conductor"); cost budgets.
- **Gaps:** session move between accounts; MCP pooling/toggling; budgets & quota windows (ptyro backlog); chat-app escalation and event watchers; remote self-install + drain; Docker.
- **Weaknesses:** tmux + polling; huge surface with "untested" features; no ports; profiles cover only Claude config dir (git author/SSH/gh not documented).
- **Ideas:** `ptyro session move --profile <p>` (R-PRF-01); **quota-aware profiles** showing 5 h/7 d windows and suggesting a switch (R-USE-01); MCP pooling behind the daemon (R-AGT-05); webhook/ntfy watchers → ptyro events (R-ORC-08); per-profile/project budgets with opt-in hard stop (R-USE-02).

#### A7. workmux (raine)
- **URL:** https://github.com/raine/workmux · MIT · Rust
- **Maturity [V]:** 2,922★; v0.1.276 (2026-10-14), very frequent releases. **[V 2026-11-11]:** 3,034★; v0.1.282 (2026-11-10) (GitHub API); features not re-read. **[V 2026-12-16]:** 3,120★; v0.1.288 (2026-12-14). v0.1.283 (11-18) added **Rex** as an experimental multiplexer backend beside Zellij, kitty and WezTerm; jj (Jujutsu) fixes (0.1.287); `add --with-changes` folded into normal creation (0.1.284); sandbox proxy fixes.
- **What it is:** `workmux add` → worktree + tmux window; from a PR, a fork branch, **moved uncommitted changes**, or a **branch name generated from the prompt**; `workmux merge` merges and removes worktree/window/branch; status icons in tmux window names (`workmux setup` installs hooks); TUI dashboard with diffs, **patch staging**, send-input; `.workmux.yaml` with pane layouts, `post_create` / **`pre_merge`** / `pre_remove` hooks, **copy and symlink rules** (`.env`, `node_modules`); Kitty/WezTerm/Zellij backends; containers or **Lima VMs**; ~9 agents.
- **Gaps:** symlink rules; pre-merge/pre-remove hooks; hunk staging (ptyro M6); take-changes; Lima.
- **Weaknesses:** needs tmux or a terminal backend; no daemon, profiles, ports or event stream.
- **Ideas:** `symlink = [...]` next to copy rules (R-WT-04); `ptyro new --take-changes` (R-WT-05); `pre_merge`/`pre_remove` hooks; hunk staging in M6.

#### A8. dmux (standardagents, ex-formkit)
- **URL:** https://github.com/standardagents/dmux · MIT · Node/npm
- **Maturity [V]:** 1,804★; v5.11.1 (2026-08-16), slowed. **[V 2026-12-16]:** 1,831★; no commit or release since 2026-08-16 (four months): dormant.
- **What it is:** one tmux pane + worktree + branch per task; **AI-generated branch names, commit messages and pane names** (optional OpenRouter key); one-step commit-merge-cleanup or PR; **multi-select one prompt to several agents**; multiple projects; create/pre-merge/post-merge hooks; macOS alert when a pane settles; file browser; ~12 agents.
- **Gaps:** AI naming (not on ptyro roadmap); fan-out (M7); file browser (backlog).
- **Ideas:** `ptyro new "<prompt>"` derives a slug + display name — deterministic by default, cheap model opt-in via the profile's account (R-UX-01); AI commit messages at merge in M6.

#### A9. CCManager (kbwo)
- **URL:** https://github.com/kbwo/ccmanager · MIT · TypeScript · **no tmux**
- **Maturity [V]:** 1,265★; v4.4.9 (2026-10-18). **[V 2026-12-16]:** 1,289★; v4.4.11 (2026-10-27); pushed 2026-12-03; no feature change read.
- **What it is:** sessions for ~10 agents across worktrees/projects; configurable per-CLI state detection; post-create hooks; **`.worktreeinclude`**; **devcontainer split** (manager on host, agents in container: `--devc-up-command`, `--devc-exec-command`); multi-project discovery under a root; **copies Claude session data between worktrees** to carry context; crash restore; experimental **auto-approval where Claude Haiku judges whether a prompt is safe**, falling back to manual; status-change hooks; presets.
- **Gaps:** LLM-judged auto-approval; devcontainer split; conversation carry into a new worktree; project auto-discovery; status-change hooks.
- **Ideas:** `ptyro project scan ~/dev` (R-UX-04); `on_blocked = "…"` config hooks (R-STA-06); tiered auto-approve policy — allowlists first, opt-in LLM judge second, all logged (R-SEC-03); `ptyro fork <task>` = new worktree from HEAD + native conversation fork (R-AGT-04).

#### A10. Sidecar (marcus)
- **URL:** https://github.com/marcus/sidecar · MIT, no telemetry · Go (tmux-backed terminals)
- **Maturity [V]:** 1,091★; v1.17.1 (2026-10-08); 3,569 commits. **[V 2026-12-16]:** 1,114★; v1.18.0 (2026-12-10); release notes not read [U].
- **What it is:** companion TUI: worktree workspaces, agent launch, merge flow; sessions grouped by status; git staging and diffs; **TD Monitor** for its `td` agent task manager; file browser; 21 themes; `sidecar open|layout`; **`sidecar notify post`** (toasts with jump targets); **`sidecar agent`** lets one agent start and prompt a secondary agent (e.g. a Codex reviewer); **"terminal resource provider protocol"** — external executables (sidecar-jira, sidecar-github) feed read-only panes over JSON stdio.
- **Gaps:** stdio JSON provider plugins (lighter than WASM); issue panes; notify with jump target; agent-summoned reviewer (M7).
- **Ideas:** stdio-JSON "provider" plugin type before WASM (R-EXT-01); `ptyro notify --target <session>:<file>:<line>`; "review with <agent>" action spawning a read-only reviewer in the same worktree (R-ORC-04).

#### A11. amux (mixpeek)
- **URL:** https://github.com/mixpeek/amux · README badge "MIT + Commons Clause" (API: NOASSERTION) · Rust + SQLite, tmux 3.2+ · optional amux Cloud
- **Maturity [V]:** 544★, 8,210 commits; v0.9.108 (2026-07-13). **[V 2026-12-16]:** 595★; no release since 2026-07-13 although commits continue daily; licence field still NOASSERTION ("MIT + Commons Clause").
- **What it is:** control plane for unattended Claude swarms: shared board with **atomic task claiming**; agents ask/hand off/unblock each other; **self-healing** restart of stuck sessions; **schedules** ("daily at 9am", "every 15m"); per-worker model switch (Claude/Codex/Gemini/OpenCode/Ollama); dashboard on :8824 installable as PWA; Mac menu-bar app with Dock badge; iPhone/iPad/Android apps.
- **Gaps:** scheduling; watchdog; task board; native apps and menu-bar badge.
- **Ideas:** `ptyro schedule "<cron>" recipe:<name>` (R-RUN-02); stall watchdog → `stalled` status, notify, optional native-resume restart (R-ORC-09).

#### A12. amux (andyrewlee)
- **URL:** https://github.com/andyrewlee/amux · MIT · Go · also maintains *awesome-agent-orchestrators*
- **Maturity [V]:** 163★; v0.0.20 (2026-07-17). **[V 2026-12-16]:** 171★; v0.0.21 (2026-11-03); pushed 2026-12-03; no feature change read [U].
- **What it is:** workspaces are worktrees; **imports worktrees created elsewhere**; Changes sidebar, hunk-navigable diff; commit but **never push**; `merge --no-ff`; **shelve** (remove worktree, keep branch + metadata); per-workspace `AMUX_PORT`; lifecycle hooks with **trust approval for repo-supplied scripts**; **minisign-verified self-update**; 14 agents.
- **Gaps:** shelve; adopt existing worktrees; signed self-update. (Trust-gated repo scripts: ptyro already has this, SPEC §10.5.)
- **Ideas:** `ptyro shelve`/`unshelve` (R-WT-06); `ptyro adopt <path>` (R-WT-07); minisign/cosign-signed releases (R-SEC-04).

#### A13. ccmux (epilande)
- **URL:** https://github.com/epilande/ccmux · MIT · TS/Bun
- **Maturity [V]:** 230★; v1.4.4 (2026-10-15). **[V 2026-12-16]:** 252★; v1.4.8 (2026-11-26); pushed daily; no feature change read [U].
- **What it is:** tmux picker with a pinned "needs attention" band; background **daemon streams state over SSE**; hooked agents write **PID marker files** mapped to tmux panes; Gemini by process/screen; **desktop notifications with Approve / Deny / inline Reply buttons**; `ccmux last` prints a session's last response; **`ccmux handoff`** sends it to another (or new) session with a **provenance header**, typed only into an idle composer; `spawn --worktree`; prune panel limited to finished work.
- **Gaps:** actionable notifications; human-driven handoff primitive (earlier than M7); SSE stream (relevant to M9).
- **Ideas:** `ptyro last <session>` and `ptyro handoff <from> <to>` delivering only when idle with provenance (R-ORC-19); actionable libnotify / macOS notifications (R-NOT-02).

#### A14. Uzi (devflowinc) — stale
- **URL:** https://github.com/devflowinc/uzi · MIT · Go · 582★, last push 2025-06-04 [V; still true 2026-12-16] — no activity since
- **What it was:** worktree + tmux per agent; `uzi.yaml` with `devCommand` and **`portRange`**; `uzi ls -w`; `uzi auto` presses Enter on trust prompts; **`uzi broadcast`**; `uzi checkpoint` commits and rebases into the current branch.
- **Lesson / ideas:** demand for ports + dev servers. ptyro allocates ports — it should also **run and surface the dev server** (URL in sidebar; R-WT-08). `ptyro broadcast "<msg>" --filter` (planned M5/M7).

#### A15. Worktree-only CLIs — git-worktree-runner (`git gtr`) and gwq
- **git-worktree-runner** (https://github.com/coderabbitai/git-worktree-runner · Apache-2.0 · Bash · 1,794★ · v2.11.1 2026-09-14 [V]; **[V 2026-12-16]: 1,819★, v3.2.1 (2026-12-16), two major versions in three months; the new features were not read [U], so re-read before quoting its flags**): `new`, **`pr`**, `go`, `run`, `list`, `mv`, `rm`, `copy`; **`clean --merged` / `--closed`** by PR state; `gtr.copy.include`; `postCreate`, `postCd`; `--editor`, `--ai`; **`--porcelain`**; config in git config + committed `.gtrconfig` with **`git gtr trust`**; `doctor`.
- **gwq** (https://github.com/d-kuro/gwq · Apache-2.0 · Go · 475★ · v0.1.2 2026-10-02 [V]; 486★ and dormant since 2026-10-02 on 2026-12-16): global `host/owner/repo/branch` layout under one base dir; fuzzy finder; `gwq status` across all worktrees with watch + **JSON/CSV**; `gwq tmux`; filesystem scan instead of a registry.
- **Ideas:** `ptyro gc --merged|--closed` once M6 lands (R-WT-09); `ptyro open --editor`; `--porcelain` alias.

#### A16. tsk (tsk-tsk)
- **URL:** https://github.com/dtormoen/tsk-tsk · crate `tsk-ai` · MIT · Rust · 171★ · v0.10.9 (2026-07-29) [V; unchanged and dormant on 2026-12-16]
- **What it is:** delegates tasks to Claude Code or Codex in **Docker/Podman with network isolation via a proxy**, YOLO mode inside, returns **branches for review**; `tsk add` queues; `tsk server start --workers 4` worker pool; **task chaining** (child starts from parent's result); `tsk shell`.
- **Gaps:** task queue with a concurrency cap; chaining; network-restricted sandbox.
- **Ideas:** `ptyro queue add "<prompt>"` with `max_parallel` per project/profile — doubles as quota management (R-RUN-01).

#### A17. Native features in other agent CLIs (brief; full detail in segment G)
- **Codex CLI** (as of 2026-10-15: `codex resume` (picker, `--last`, id), `/fork`, `/side`, Goals (multi-session objectives), subagents (`agents.max_threads` default 6), `/ps`, named/pinned threads [S]; rollouts JSONL under `~/.codex/sessions/`). The 2026-10-15 claim of "no native `--worktree`" was wrong by 2026-11-11; see the correction below.
- **OpenCode** (218k★, v1.19.3 [V]): `--fork`, parent/child sessions, JSON export/import, server/client architecture; share links reportedly retired ~2026-10-15 [U].
- **Copilot CLI:** Sessions sidebar (2026-08) [U].
- **Correction (2026-11-11) [V]:** the Codex line above is out of date. Codex CLI is at **0.167.1** (2026-11-10; 134,906★) and its command reference documents a global **`--worktree`** flag ("Start in a new managed Git worktree"; new sessions, `codex fork`, `codex exec`, `codex exec fork`; local only), a `/worktree` slash command (not found in the part of the reference read on 2026-12-16 [U]), and **`codex agents`**, an agent command center on a shared local or remote server, labelled *Stable* (https://learn.chatgpt.com/docs/developer-commands?surface=cli). Third-party changelogs date experimental worktrees to 0.154 and on-by-default to 0.156 [S]. Detail in G2 and F9. "ptyro fills the worktree gap for Codex" is no longer true; what ptyro adds for Codex is the same as for Claude: other vendors beside it, profiles, a real multiplexer, review and landing.
- **Re-confirmed [V 2026-12-16]** (https://learn.chatgpt.com/docs/developer-commands?surface=cli): Codex 0.178.0 (rust-v0.178.0, 2026-12-15; 138,792★) documents the global `--worktree` ("Start in a new managed Git worktree", requires local execution), **`codex agents` labelled Stable**, and **`codex remote-control` labelled Experimental**. The same-day comparison page that said none of these were documented had read the wrong page.
- **Copilot CLI (2026-11-11) [V]:** `/fleet` runs subagents in parallel under one orchestrator, and dynamic workflows are in public preview (F20). **OpenCode 2** is out with background subagents (G5).

#### A18. Smaller projects worth tracking (mostly via *awesome-agent-orchestrators*, [U] beyond one-liners)
- **initech** (Go, MIT, own PTYs): `initech send` returns an explicit error rather than dropping input; 13 **role templates** (pm, arch, eng, qa, shipper, sec, ops); states include **"stalled"** and **"idle-with-work-waiting"**; headless `serve`; `peers`.
- **thurbox** (Rust core + Lua UI panes, MIT, v2.64.4): SSH hosts in `hosts.toml`; agent-neutral mailbox; **one session spanning several repos, each on its own worktree of a shared branch**, Ctrl-S to sync with base — **the closest thing found to M11 change sets**. Watch closely. (2026-10-21 [V] for ptyro: M11 shipped what thurbox lacks: a contract with versioned revisions and an approval gate, fenced per-repo roles, readiness wake-ups, set checkpoints, overlays, and a dependency-ordered merge train.) **Correction (2026-11-11) [V]:** the repository is https://github.com/Thurbeen/thurbox (MIT, **118★**). It is **tmux-based** (tmux 3.2+, psmux on Windows, RMUX opt-in), not its own PTYs. The README now says each session gets a worktree of *one* repository chosen at creation, with sessions on different repositories side by side; it no longer shows one session spanning several repositories, so the "closest to M11" note is unconfirmed [U]. It did gain a headless `thurbox-cli`/`fleet` CLI, `fleet send` mail between sessions, and **automations** (scheduled sends, spawns and commands in `automations.json`, run by an OS timer). A v2.28.0 of 2026-09-18 is reported [S], which conflicts with the "v2.64.4" above [U]. **Update [V 2026-12-16]:** 123★, MIT, **v3.45.2 (2026-12-16)**; both earlier version numbers are stale (current tags are 3.x). The README is rewritten around **Fleet**, "the engine under thurbox, orchestrates like Kubernetes": you declare resources (tasks), controllers run by `fleet up` reconcile them against the runtime and the forge in sweeps and write status back; `fleet apply`, `fleet send`; one list for every machine over ssh or WSL; a worktree per session, one repository per session (no multi-repo claim found; stays [U]). A declarative orchestration engine is the same shape as the recipes ptyro removed on 2026-11-17.
- **tmuxai** (Go, Apache-2.0, 1.9k★): AI pair reading tmux panes; adjacent only. (initech, tmuxai, agent-manager not re-checked 2026-12-16.)
- **agent-manager**, **agent-session-manager:** tmux TUIs that already ship in-terminal **diff review with comments sent back to the agent** (ptyro M6).
- **YYLO:** risk-based merge queue (relevant to M11 merge train). **repomon** (Rust): supervises agents across many repos with phone approval. **pappardelle:** description → issue + worktree + PR + Claude session. Kage, Rove, tmux-ide, Cyclops, openkanban.

#### A19. hcom *(added 2026-11-11)*
- **URL:** https://github.com/aannoo/hcom · **Class:** hook-based messaging and control layer between agent CLIs, no multiplexer of its own · MIT · Rust/Python/Node parts [U]
- **Maturity [V 2026-11-11]:** 655★, 662 commits; no tagged release shown on the repository page. **[V 2026-12-16]:** 722★, v0.7.31 (2026-10-21), last push 2026-11-28 (no release for eight weeks); tagline now "Connect independent coding agents across terminals and machines".
- **What it is:** start an agent with `hcom` in front and its hooks record activity to a local SQLite database and deliver messages from it. Agents message, watch, spawn, fork, resume and kill each other across terminals; `hcom` alone opens a TUI dashboard. Covers Claude Code, Gemini CLI, Codex, Antigravity, OpenCode, Kilo, Pi, Cursor CLI, Kimi, Copilot CLI, Qoder, Grok Build and Hermes; tools without hooks join with `hcom start` / `hcom listen`.
- **Special:** messages arrive mid-turn after tool calls, or wake an idle agent at once; `hcom events --wait` chains actions and `hcom events --follow` streams JSON Lines; agents **subscribe** to status changes, commands, file edits and **collisions** with presets (`collision`, `created`, `stopped`, `blocked`) and react without a human; an **MQTT relay** joins machines (`hcom relay new` → a token → `hcom relay connect`, `--device` to spawn remotely).
- **Gaps (positive):** agent-side event subscriptions with presets (ptyro's mail delivers; an agent cannot yet say "wake me when @api is blocked or touches my files" in one line [U against SPEC]); a collision event as a first-class thing agents react to; fourteen agents wired by hooks alone.
- **Weaknesses vs ptyro:** no PTY ownership, no worktrees, profiles, review or landing; the relay token is the whole trust model ("treat it like an SSH key"); status is whatever each hook reports.
- **Ideas:** → R-ORC-40 (a sibling's finished change announced to the agents it affects), R-ORC-38.

#### A20. New entrants seen on 2026-11-11 (one-liners; [S] from *awesome-agent-orchestrators* unless marked)
The list (https://github.com/andyrewlee/awesome-agent-orchestrators) now holds about 40 terminal tools and about 130 desktop or web workspaces. Nothing here changes the picture; each confirms a table-stakes item.
- **pando** (Go daemon + TUI): worktree per session, running/blocked/idle, agents outlive the TUI, conversations resume after a restart, a CLI that blocks on a status or a screen match.
- **pohunek** (Rust, per-machine daemon): sessions survive disconnects, a JSON CLI so agents drive other sessions, machines joined over NetBird or Tailscale.
- **Termio** (MIT): hook-reported status, a daemon that keeps sessions through a closed laptop, remote sessions on any SSH host.
- **Rove**: a kanban board whose cards launch sessions **and are moved by the agents**, with a `rove api` for agents to dispatch tasks that report back.
- **Tortie**, **Calyx** (macOS, libghostty): native multiplexers without tmux; Calyx has an approval inbox and in-terminal diff review.
- **YYLO**: typed task, validation, merge and release-readiness boundaries with "receipt-backed changes" and a risk-based merge queue (already in A18).
- **Status [V API 2026-12-16]:** pando 11★ (Apache-2.0, created 2026-09-18); pohunek 11★ (Rust, MIT); **Termio 734★** (Swift, MIT; "a terminal-first agentic development environment... Tmux alternative"); Rove 202★; **Calyx 373★** (Swift, MIT); repomon 25★; YYLO 69★; Tortie not checked. Also seen, [S]/API only, none created since 11-11: **agterm** (umputun, Swift, 823★, native macOS terminal with workspaces and a scriptable API), **Prowl** (onevcat, Swift, 709★), **termany** (thinkany-ai, TS, 531★, panes tagged by job state, diffs, worktrees, token cost), **agentbox** (madarco, TS, 600★, a VM per agent with checkpoints), **ai-devkit** (codeaholicguy, TS, Apache-2.0, 1,677★, managed tmux and shared memory), **reevesagents** (EschatiaLabs, Apache-2.0, 239★, TUI + web + CLI + MCP), **Vigil** (26★, GPL-3.0, a manager agent spawns workers).
- **Lesson:** "a daemon that keeps agent terminals, a worktree each, three states" is now a weekend project in Go or Rust. The combination is the product (executive summary, item 1).

#### A21. git-mq (stefanpenner) *(added 2026-12-16)*
- **URL:** https://github.com/stefanpenner/git-mq · **Class:** local PRs, stacked worktrees and a merge queue kept in Git refs, for coding agents · MIT · Rust
- **Maturity [V 2026-12-16]:** 146★, created 2026-12-08, pushed 2026-12-16; no release read.
- **What it is [S, API description only; README not read [U]]:** "Local PRs, stacked worktrees, and a merge queue in Git refs, for coding agents." A landing and queue layer, not a session manager; the queue lives in git refs with no server.
- **Gaps (positive):** a local merge queue with stacked worktrees: ptyro removed its merge train on 2026-11-17.
- **Weaknesses vs ptyro:** no PTY host, status, profiles or UI [U].
- **Ideas:** none; watch only.

#### A22. swarmy (koorchik) *(added 2026-12-16)*
- **URL:** https://github.com/koorchik/swarmy · Apache-2.0 · Rust · 150★, created 2026-11-22, pushed 2026-12-06 [V API 2026-12-16]
- **What it is [S, API description; README not read [U]]:** "Real-time analytics dashboard for coding agents in your terminal" (Claude Code, Codex, Antigravity). A read-only monitoring TUI in the usage-meter family, not a host.
- **Ideas:** confirms meters as table stakes; no new R-id.

No other terminal agent manager created since 2026-11-11 reached 100★ in a GitHub search (search limited to the query wording; the awesome list carries no dates, so no diff by date was possible). No rename, acquisition or shutdown was found among A1–A20; all 20 repos are unarchived. Dormant (no commit or release in three or more months): dmux, tsk, gwq, uzi; claude-squad has one fix commit; mixpeek/amux commits without releases.

#### A — capability matrix (others ship today vs ptyro)

| Capability | Shipped by | ptyro |
|---|---|---|
| Own PTY daemon (no tmux) | herdr, tuios, initech, ccmanager (partly) | **Has** |
| Hook-based status | Claude native, ccmux, herdr/tuios integrations, workmux, agent-deck | **Has** |
| OSC 7501 status | Claude Code (emitter), tuios; herdr (master and preview since 2026-12-05) | **Has** — write down state mapping |
| Answer from inbox/notification | tuios, Claude peek/reply, ccmux, agent-deck web | Attention yes; reply-from-inbox unspecified |
| Per-profile accounts | agent-deck (config_dir, switch-account) | **Has**, wider (git, SSH, gh); no session move |
| Cost & quota meters, budgets | agent-deck (plan-limit % per account, fleet stats since 2026-12-06) | Backlog |
| Fork session into new worktree | agent-deck, AoE, Claude, Codex, OpenCode | Not planned |
| Fan-out one prompt → N agents | tuios `fan`, dmux | M7 |
| Diff review with comments → agent | agent-manager, agent-session-manager, sidecar, workmux | M6 |
| PR-aware grouping / cleanup on merge | Claude Agent View, git-gtr | M6 partly |
| Lead agent / orchestrator | agent-deck conductor, herdr API, Claude teams, mixpeek/amux | M7 |
| Agent↔agent mailbox / handoff | herdr, tuios, thurbox, ccmux, Claude | M7 |
| Web / PWA / mobile | AoE, agent-deck, mixpeek/amux, tuios-web (+ experimental Android), herdr (native phone apps over SSH since 2026-10-30) | M9 |
| SSH hosts in one list | herdr, agent-deck, tuios, thurbox | M9 |
| Structured chat (ACP) | AoE Structured View (likely ACP) | M10 (removed 2026-12-08) |
| Multi-repo sessions | AoE, thurbox | M11 |
| Container/VM sandbox | AoE, agent-deck, workmux (Lima), ccmanager, tsk | Backlog |
| Trust gating for repo scripts | andyrewlee/amux, git-gtr, agent-deck | **Has** (SPEC §10.5) |
| Scheduling / task queue | mixpeek/amux, tsk | Not planned |
| AI naming & summaries | dmux, Claude | Not planned |
| Recorder / replay | tuios tape | **Has** (M8.2: replay, asciicast v2/text export) |
| Plugins | herdr marketplace, sidecar stdio providers | Backlog (WASM) |

**2026-11-11, added to the "shipped by" column** (the ptyro column is as it stood on 2026-10-20; milestones built since are in the Changelog): fan-out with a **judge agent** and a board tied to it — tuios 0.11–0.12; a **native session manager in the agent itself** — Claude (`claude agents`), Codex (`codex agents`), Copilot (Mission Control); **native worktrees** — Claude, Codex (`--worktree`); account switch under a running session — AoE (`acp switch-account`), agent-deck; agent-side event subscriptions — hcom; cross-machine agent mail — Claude (through Anthropic's servers), hcom (MQTT relay), thurbox (`fleet send`).

---

### B. Desktop/GUI and web-local agent workspaces

> **Headline (2026-10-20):** **every platform vendor now ships one** — Codex app (Feb 2026), Cursor
> 3 Agents Window (Apr), Claude Code desktop Code tab, GitHub Copilot app (Jun, preview), JetBrains
> Air (Mar, preview), Antigravity 2.0 (May), VS Code Agents window, Zed Parallel Agents + Terminal
> Threads. Independents (Orca, Superset, Emdash, Conductor) compete on breadth: 15–30 agents,
> mobile, SSH/remote hosts, cloud, issue intake, automations. **Consolidation:** BloopAI closed
> (Vibe Kanban community-maintained); Crystal deprecated for Nimbalyst. **Added 2026-12-16 [V/S]:**
> **Conductor acquired by Meta (2026-11-04; Cloud shut 2026-11-20)**, **Cursor absorbed into SpaceX
> and renamed Grok Build (2026-11-30)**, **Jules closing 2026-12-31** (D3); the independents that
> remain (Orca 188k★, Paradev, Emdash, Nimbalyst, Jean) now each ship phone apps and remote hosts.
>
> **Table stakes:** worktree per task, setup script, `.env` / `.worktreeinclude` copy, port per
> workspace, diff review with line comments to the agent, PR + CI status, "fix failing checks",
> blocked/done notifications, a mobile or remote view.
> **Differentiators:** in-app browser / "design mode", scheduled & event automations, always-on
> cloud sandboxes, multiplayer, account switching + usage meters, cross-session agent messaging,
> an MCP server/SDK for the app itself, container isolation.
>
> **ptyro's edge here:** terminal-native (no Electron); daemon-owned PTYs survive closing the UI
> (most GUIs only "restore"; **cmux 2.0 now claims the same**, unverified: see C1); per-workspace identity profiles; hook + OSC precedence engine; CLI
> `--json` parity; multi-repo change sets. **Behind:** browser/design mode, cloud/always-on hosts,
> automations, issue intake, usage meters/account switching, multiplayer.

#### B1. Conductor (Melty Labs)
- **URL:** https://www.conductor.build · docs `/docs` · LLM index `/llms-full.txt`
- **Class:** Mac desktop app (+ Conductor Cloud until 2026-11-20) · closed · the 2026-10 pricing was Free (local, BYO subscription) / Pro $50/mo (cloud hours, multiplayer ≤5, API, mobile) / Teams $60/user / Enterprise [V 2026-10]; **no longer sold since 2026-11-04**
- **Maturity [V 2026-12-16]: acquired by Meta, reported 2026-11-04** (Axios first; Meta confirmed to TechCrunch, https://techcrunch.com/2026/11/04/meta-acquires-ai-coding-startup-conductor/; detail in The Next Web 2026-11-06 [S]). The team (CEO Charlie Holtz) joins Meta Superintelligence Labs. **Sign-ups stopped 2026-11-04 [S; TechCrunch does not say this]; Conductor Cloud went read-only 2026-11-13 and shut down 2026-11-20 with cloud data deleted; the desktop app keeps getting new models and critical fixes "until early 2027"** [S, TNW; TechCrunch confirms 11-20 and "core features keep working until early next year"]; subscribers refunded. conductor.build still shows v0.105.0 and its blog's newest post is 2025-09-29 (no acquisition post there) [V]. Funding per its own blog: **$22M Series A (2026-03-30, Spark and Matrix)**, not "$24M raised" [V https://www.conductor.build/blog]. The earlier "10x since January", SOC 2 and customer claims no longer describe a live business. Treat the product as in wind-down; Holtz promised "something new" at Meta in early 2027 [S].
- **What it is:** workspaces from a branch, PR, GitHub issue or **Linear issue**; each = branch + worktree + run env + shared **`.context` folder**; Claude Code / Codex / Cursor / OpenCode chats; several agents per workspace (implementer + reviewer); diff viewer and **Checks tab** (git status, CI, deployments, comments, todos); PR → merge → archive. Cloud ran in Vercel sandboxes (8 vCPU/16 GB) that kept going after the app closed (**shut down 2026-11-20**).
- **Special:** layered TOML settings **with a published JSON schema** (`~/.conductor/settings.toml`, `.conductor/settings.toml`, `.conductor/settings.local.toml`, managed org settings); setup/run scripts with `CONDUCTOR_PORT` range and concurrent/exclusive run mode; env vars `CONDUCTOR_ROOT_PATH`, `CONDUCTOR_WORKSPACE_PATH`, `CONDUCTOR_IS_LOCAL`, `CONDUCTOR_API_URL`, `CONDUCTOR_API_TOKEN`, `CONDUCTOR_SESSION_ID` (ptyro plans aliases, M3.11); **Spotlight testing** (sync worktree into repo root for apps that can't run from a worktree); Codex "goals"; Conductor API (REST: workspaces, sessions, transcripts; webhook "routines"); hosted MCP at `api.conductor.build/mcp`; multiplayer; Slack (the cloud, multiplayer, hosted MCP and mobile parts went with Cloud on 2026-11-20).
- **Gaps:** nothing new is being built; its design (layered TOML with a JSON schema, `CONDUCTOR_*` env, Spotlight, `.context`) is a reference only. Before the wind-down: closed-laptop cloud; Linear intake (ptyro: issue URL M6.6, Linear backlog); Spotlight (partly M6.7 pair mode); combined Checks tab (M6.5 is CI only); webhook routines; multiplayer; shared `.context`; JSON schema for config.
- **Weaknesses vs ptyro:** acquired and sunsetting; Mac-only; closed; app-owned terminals (no detach); no identity profiles; no documented hook status engine.
- **Ideas:** publish a **JSON Schema for `.ptyro.toml`** (R-UX-05); `.ptyro/context/` hand-off folder, git-excluded, linked into every session (R-ORC-20); "promote" command beyond M6.7; webhook-triggered recipes (R-RUN-03); keep the M3.11 env aliases, now as a low-priority courtesy because the `CONDUCTOR_*` names are legacy (2026-12-16).

#### B2. Orca (Stably AI) — credited inspiration (SPEC §20.6)
- **URL:** https://www.onorca.dev · https://github.com/stablyai/orca · MIT, free
- **Stack:** Electron/Vite/TS [U]; WebGL terminal
- **Maturity:** ≈99k★ on GitHub (one directory said ≈55k — [U]); ships daily; macOS/Windows/Linux; iOS + Android companion. **[V 2026-11-11]:** **122,204★** by the GitHub API, MIT, pushed the same day; the ≈55k figure was wrong. **[V 2026-12-16]: 188,415★** (13.2k forks, ~13.9k open issues, ~5.9k open PRs; created 2026-03-17), MIT, v1.4.312 (2026-12-16), releases about daily. Three sources agree on the number: the GitHub API, orca.dev (~188.2k) and Trendshift (188.4k, **+93,931 stars in the 61 days to 2026-12-16**, best day +3,299 on 12-10; a snapshot of about 2026-11-22 showed 132.3k [S]). Possible causes, none provable: a README pivot to "Bots inside your agent IDE" (bots from Slack, Linear, GitHub, Gmail, Sentry, Telegram that run on your own Claude Code or Codex subscription); Trendshift and GitHub-trending virality; and a merge pace only agents sustain (Trendshift shows 19,088 merged PRs in 61 days; an open issue cites 3,627 merges in a week; bot authors such as `orca-remote-automation[bot]`). **[U]:** the stargazers endpoint returned 404, so star timestamps and account ages could not be sampled and inorganic stars cannot be ruled out; Trendshift is itself a star-velocity ranking. Treat 188k as attention, not users or adoption. Contributors: 469 (API) against 108 (Trendshift) [V, they disagree]. The OSC 7501 spec names Orca's own **OSC 9999** as earlier work on program status (https://www.superlogical.com/rex/docs/build/program-status); its format was not read [U].
- **What it is:** a worktree per task; ~27 preconfigured CLI agents; one prompt to several agents, compare, merge the winner; WebGL terminal with splits and restored scrollback; VS Code-style editor; GitHub & Linear boards; SSH worktrees; diff annotations to the agent; Chromium **Design Mode**.
- **Special:** Design Mode (click an element → HTML, CSS, cropped screenshot to the agent); **account switcher with usage tracking** (Claude & Codex 5 h / 7 d windows, reset times, hot-swap Codex accounts without re-login, also from the phone); SSH worktrees with reconnect, port forwarding, passphrase caching; agent-facing CLI (`orca worktree create`, `snapshot`, `click`, `fill`) and agent-updated **"worktree comments"**; cross-search.
- **Update (what it is now) [V 2026-12-16, orca.dev and README]:** sells itself as an **"agent IDE"** with **Orca Bots** (Slack, Linear, GitHub, Gmail, Sentry, Notion and webhook intake running on your own subscription), a **Chat UI or raw terminal per agent** with context moving between, **coordinator-and-workers** orchestration, remote Orca servers, SSH hosts, **cloud VMs per worktree**, automations (scheduled prompts), usage tracking for Claude, Codex and Grok limits with **auto-switch between saved accounts** (v1.4.311, `/usage` in chat v1.4.312), a plugin marketplace, multi-window, Telegram/Feishu/iMessage/Discord connectors, **iOS and Android apps** whose updates need no store release, and cross-machine folder workspaces; more than 25 agents plus any CLI. YC-backed, company Lovecast Inc. d/b/a Stably AI, funding amount not stated.
- **Gaps:** design mode/browser; usage meters + account hot-swap (ptyro: backlog); mobile apps (M9); SSH worktrees with port forwarding; boards; agent-written per-worktree notes. Added 2026-12-16: bots and connectors, a coordinator that spawns workers, Chat UI for any agent, automations, a plugin marketplace. ptyro is behind on chat-style UI, connectors and automations.
- **Weaknesses vs ptyro:** Electron; not a multiplexer (no detach, no plain-SSH story); no identity isolation (git author/SSH/gh); undocumented status semantics; the tracker's ~8.0k open issues and ~5.9k open PRs (GitHub search, 2026-12-16; its `open_issues_count` of ~13.9k already includes PRs) suggest triage strain.
- **Ideas:** per-profile usage meter in the status bar (R-USE-01); agent-written one-line note per session via `ptyro note` or OSC 7501 `msg` (R-UX-06); out-of-process `ptyro browser` helper (R-EXT-02).

#### B3. Superset (superset.sh)
- **URL:** https://superset.sh · https://github.com/superset-sh/superset · **Elastic License 2.0** (source-available) · desktop free; mobile needs Pro (~$20/seat [U])
- **Stack [V]:** Electron, React, Bun, Turborepo, Drizzle, tRPC, xterm.js, node-pty
- **Maturity [V]:** ≈15.4k★, 5,035 commits; YC; macOS primary, Linux experimental; iOS app; SOC 2 Type II.
- **What it is:** ~25 CLI agents in worktrees; sidebar working/blocked/waiting with chimes and dock badges; editable diff viewer; in-app browser with per-workspace port detection; **terminal presets**; persistent sessions; rich prompt editor; **"any machine as a host"**; **Automations** on schedule or event (daily triage, Sunday changelog, weekly dep upgrades, PR review on review-request — each produces a PR); `superset-mcp`; TS SDK; `.superset/config.json` (setup/teardown/run). README honestly states worktrees don't sandbox processes or prevent conflicts.
- **Gaps:** schedules & event automations; remote hosts; iOS; browser; editing in diff; presets/layouts (ptyro backlog: session templates).
- **Weaknesses:** Electron; macOS-first; not OSI; no precedence model; no profiles.
- **Ideas:** recipe `schedule` (cron) and `trigger` (gh review-request polling) (R-RUN-02/03); promote session templates (`[layouts.dev]` = agent + shell + dev server) to M3/M4 (R-UX-07); document the same honest limits.
- **Update [V 2026-11-11]: renamed Paradev.** `superset-sh/superset` redirects to https://github.com/ParadevAI/Paradev, "an open-source Codex App and Conductor alternative"; **MIT** now (was Elastic 2.0), 16,219★. The CLI is still `superset` and the SDK still `@superset_sh/sdk`. Automations, Remote Access, cloud workspaces and the iOS/iPadOS app are Pro features; a pull-request pane shows checks, review threads and merge controls, and PR feedback can be sent to an agent. Still macOS first, Linux experimental, no Windows.
- **Update [V 2026-12-16]:** ParadevAI/Paradev **17,478★**, MIT, desktop **v2.0.19** (2026-12-16); the `superset` CLI is still an alias; site paradev.com. README: Free = local workspaces, desktop app and CLI; **Pro = remote access, automations, iOS and Android apps, Linear and Slack integrations** (the README is inconsistent on whether cloud workspaces are in every paid plan or Pro only). An **Android app** is now listed (the 11-11 text had iOS only). macOS, experimental Linux AppImage, Windows "not yet available".

#### B4. Emdash (General Action)
- **URL:** https://emdash.com · https://github.com/generalaction/emdash · Apache-2.0 [V] · YC W26
- **Maturity:** ≈6.0k★; docs (2026-10-17) mention "Emdash 2.0" early access [U]. **[V 2026-12-16]:** 6,377★, Apache-2.0, **v1.2.19 (2026-12-10)**, canaries daily; "Emdash 2.0" still unverified (the 1.2.x line is current). Release notes show **remote machines** (Settings > Machines) with a "workspace server" on the remote host, tmux-backed sessions that survive updates, and **Windows** support with known limits (parallels ptyro M9 remote).
- **What it is:** worktree + branch per task; auto-detects 22–28 agent CLIs; side-by-side diffs across agents; PR, CI, merge; **issue intake from ~10 trackers** (Linear, GitHub, Jira, GitLab, Asana, Featurebase, Monday, Forgejo, Plain, YouTrack, Notion); SSH/SFTP remote projects with credentials in the OS keychain; marker-tagged hooks written into user-level agent config that are inert outside Emdash [V]; local SQLite.
- **Gaps:** multi-tracker intake; OS keychain credentials.
- **Weaknesses:** Electron; writes into users' agent config (ptyro deliberately doesn't — SPEC M4.1 materialises integrations under `data/integrations/`); no multiplexer; no profiles.
- **Ideas:** pluggable issue sources starting with `gh issue`, then Linear (R-GIT-02); `keyring` backend for profile secrets next to `command = [...]` (R-PRF-03).

#### B5. Vibe Kanban (BloopAI) — company wound down 2026-04-10; releases continue
- **URL:** https://github.com/BloopAI/vibe-kanban · https://vibekanban.com/blog/shutdown · Apache-2.0 · ≈28.4k★ · README: "sunsetting" [V]
- **Stack:** Rust backend (sqlx) + TS web UI — architecturally closest to ptyro.
- **What it is:** moving a card to In Progress creates a worktree and starts an agent (~10 agents); each workspace has branch, terminal, dev server; inline review comments → agent; preview browser with inspect mode and device emulation; PR with AI-written description; MCP server.
- **Lesson:** "no business model" — most users were on free plans. Agents-as-async-workers on a board is a compelling view.
- **Update [V 2026-11-11]:** the README still opens with "Vibe Kanban is sunsetting"; 28,650★; the repository had a push on 2026-11-11 (a maintainer is named in the 2026-12-16 update below). The board idea has many heirs [S]: Kander, octomux, Rove, Agetor, automaker, kandev, dev-3.0, and Orchestrator.inc's lanes (F11).
- **Update [V 2026-12-16]:** 29,019★, Apache-2.0. The README is still headed "sunsetting", but **releases continue weekly: v0.1.46 (11-15), v0.1.47 (11-29), v0.1.48 (12-05)**, committed by one BloopAI-affiliated engineer plus bots. The 12-05 commits are **security fixes**: git option injection via remote URLs (GHSA-4w59-4jrc-cmf3), AppleScript injection in macOS notifications (GHSA-x6h4-4gmc-prwv), preview-proxy exposure (GHSA-r5v8-r4wp-gwfc), and `/api/preview` limited to paired devices. Shutdown post (2026-04-10): the hosted service ends after 30 days, the project "will live on, open source and community maintained", local-only afterwards [V https://www.vibekanban.com/blog/shutdown]. So "company wound down; former staff still ship releases", not "dead". **Security note for ptyro:** a paired-device preview proxy was exploitable; audit the web server's scoped-device model against the same classes (a proxy exposing its own API, notification command injection).
- **Ideas:** a **board view** in the sidebar — columns Backlog / Working / Blocked / Review / Done driven by status engine + PR state (R-UX-08); `ptyro pr create --describe` asks the session's agent for the body (R-GIT-06); a "Coming from Vibe Kanban" doc — ptyro has no service to shut down.

#### B6. Crystal → Nimbalyst (Stravu)
- **URL:** https://nimbalyst.com · MIT (vendor claim) · Crystal's last release v0.3.5 (2026-02-26), deprecated · **[V 2026-12-16]:** nimbalyst/nimbalyst 2,194★, MIT, v0.86.4 (2026-12-14); "free MIT desktop app for macOS, Windows, Linux with a mobile companion for iOS and Android" (repo description)
- **What it is:** parallel sessions with optional worktrees; session kanban; WYSIWYG markdown/mockups/diagrams/data models; tasks; **agent-written wiki** (also an MCP plugin for any agent); iOS approvals; Claude + Codex first-class, others alpha via ACP.
- **Gaps:** shared agent-written knowledge base / decision log (ptyro: M11 ledger is a narrow version).
- **Ideas:** per-project `decisions` log fed via `ptyro mcp` `log_decision`, surfaced in the inbox — generalise the M11 ledger to single repos (R-ORC-20).

#### B7. Sculptor (Imbue)
- **URL:** https://imbue.com/sculptor · closed · free in beta [U]
- **Maturity:** (not verified since 2026-04: no December news or shutdown found, and aggregators show no Sculptor entries after 2026-04 [S]) rebuilt 2025-09-26; Apple Silicon + Linux; Codex added 2025-12; cached dev-container images cut start-up from minutes to seconds (2026-04 blog).
- **What it is:** each agent in its own Docker container with its own repo copy and branch; **Pairing Mode** two-way syncs a container with your local checkout (cited by ptyro M6.7); **flags potential merge conflicts between agents** and hands them back; "Suggestions" beta reviewer; full history saved; fork-from-history planned.
- **Gaps:** containers (backlog); **conflict prediction across worktrees**; fork from history; background reviewer.
- **Ideas:** **`ptyro conflicts` / sidebar conflict radar** via `git merge-tree --write-tree` between sibling worktrees (R-ORC-11); `[sandbox] = "devcontainer"` with a per-project cached image (R-SEC-05); `ptyro fork` (R-AGT-04).

#### B8. Jean (coollabs, makers of Coolify)
- **URL:** https://jean.build · https://github.com/coollabsio/jean · Apache-2.0 [V] · Tauri v2 + Rust + React · ≈1.3k★ (**[V 2026-12-16]: 1,481★, v1.1.4 (2026-12-16)**; v1.1.4 notes: **iOS push notifications** ("Session finished", "Plan ready for review", "Session failed", "Needs your input") through a hosted APNs relay, per-type settings, held back while the desktop is in use; configurable subagent limits for Codex/Claude/Copilot with matching Jean MCP tools; agent-CLI install and update target the selected remote server)
- **What it is:** many projects with worktrees (create/archive/restore/labels); Plan / Build / Yolo modes with plan approval; "magic" prompts (investigate, review, commit message, merge conflicts, release notes); PRs as worktrees, **auto-archived on merge**; **headless `jean-server`** (systemd/Docker) serving the full UI over HTTP+WS with token auth; **desktop connects to several servers** at once; **"Mr. Robot"** (beta) creates a worktree per open issue and executes approved plans; RTK/"Caveman" token-saving plugins.
- **Gaps:** one client ↔ many daemons; issue → plan → approval batch flow; auto-archive on merge.
- **Ideas:** `gc.archive_on_merge = true` running the safe-removal matrix (R-WT-09); multi-daemon sidebar as M9 polish (R-REM-01); built-in `triage-issues` recipe — one worktree per labelled issue in plan mode behind a gate (R-ORC-06).

#### B9. Claudia / opcode
- **URL:** https://github.com/winfunc/opcode · AGPL-3.0 · Tauri · ≈20k★, slowing (**[V 2026-12-16]: 22,498★; last release v0.2.0 on 2025-08-31, last push 2026-11-06: effectively dormant**)
- **What it is:** browse Claude projects & sessions, **session timeline with restorable checkpoints**, custom agents, usage analytics, MCP manager.
- **Ideas:** single-worktree checkpoints at every turn end via the M11.8 ref mechanism, `ptyro restore <session> --turn N` (R-ORC-03).

#### B10. Claude Code desktop — Code tab (Anthropic)
- **URL:** https://code.claude.com/docs/en/desktop · proprietary, in Claude plans · macOS, Windows, Linux beta
- **What it is [V]:** session sidebar (group, filter, side-by-side); optional worktree per session under `.claude/worktrees/` with `.worktreeinclude`, cleaned ~30 days after archive; draggable panes (chat, diff, browser, terminal, file, plan, tasks, subagent, iOS Simulator); click a diff line to comment, ⌘↵ sends all; `/code-review` findings cards ("Fix this one", "Apply fixes"); PR monitoring with **Auto-fix** (failing checks + review comments from trusted authors) and **Merge when ready**; auto-archive on PR merge/close; Browser pane verifying against dev servers from **`.claude/launch.json`** (`autoPort`); side chats; **cross-session work** — Claude lists, reads, messages, renames, archives your other sessions and suggests "task chips" for new worktree sessions; SSH sessions; cloud handoff; Dispatch; usage ring.
- **Update [V 2026-12-16]** (changelog 2.1.337 to 2.1.348): `claude agents` keeps finished agents "ready" up to 4 hours and remembers `/model`, `/effort`, `/fast`; deleting a background session no longer deletes a worktree another session uses (2.1.346); Remote Control, `/background` and `/fork` in Code mode (2.1.339), `/remote-control <message>` (2.1.347), a folder and computer picker at claude.ai/code; worktrees: asks before using another repo's worktree; hooks: `UserPromptSubmit` gets `attachments`, tool, permission and Stop hooks receive `model` and `context_window_size`; sandbox: `sandbox.allowNewRepositories`, the Linux sandbox needs system `bwrap` and `socat`, sandboxed commands stop reading saved SSH and cloud credentials by default (2.1.341); memory: `MEMORY.md` is no longer presented as must-follow instructions (2.1.348); `/desktop` and `claude --desktop`. First-party agent view ships weekly fixes; its worktree-safety bugs are exactly what ptyro's removal refusal avoids.
- **Gaps:** merge-when-ready + review-comment auto-fix (M6.5 has only "fix failing checks"); `.claude/launch.json` import; findings-card UX; cross-session messaging is now first-party (ptyro's M7.7 must be **cross-agent** to matter).
- **Weaknesses:** Claude-only; no multi-account UI; not usable over plain SSH/tmux; closed.
- **Ideas:** import `.claude/launch.json` as `[scripts.run]` with a port from the block (R-WT-03); `ptyro pr automerge` (wraps `gh pr merge --auto`) and "address review comments" (R-GIT-01); headline M7.7 as cross-agent.

#### B11. Codex app (OpenAI)
- **URL:** https://learn.chatgpt.com/docs/app · proprietary · macOS (2026-02-02), Windows (2026-03-04 [S]), Linux preview [S] · not re-verified 2026-12-16 (no December entry found); the CLI now emits OSC 7501 (merged to main 2026-10-09, 10-14 and 11-27 [V gh search], see the protocol table)
- **What it is:** threads local or in a worktree under `$CODEX_HOME/worktrees`, **handoff of a live thread between local checkout and worktree**; committable `.codex/` "local environments" with setup scripts and project **actions** (buttons); **Automations** on schedule, webhook or manually with a review queue for their output; 2026-04 overhaul added background computer use, in-app browser, 90+ plugins.
- **Gaps:** session handoff checkout ↔ worktree; actions palette; automations.
- **Ideas:** `ptyro wt adopt <session>` — promote a main-checkout session into a new worktree carrying uncommitted changes, resume the agent there (R-WT-05); `:` actions palette listing `[scripts.*]` and recipes (R-UX-09); import `.codex/` setup scripts (R-WT-03).

#### B12. GitHub Copilot app (technical preview, ~2026-06-17)
- **URL:** https://infoq.com/news/2026/06/github-copilot-app · **2026-12-16:** GitHub Universe 2026 (late October) opened with the Copilot app and "issue-to-merge in one app"; "Copilot Fusion" and multi-agent "Projects" were headline items, and Octoverse reports more than 40% of PRs started with an agent in September 2026, up from 17% in March [S, github.blog recap and press; not checked against GitHub's own post]
- **What it is:** "My Work" view unifying sessions, issues, PRs and automations across repos; worktree per session; **Canvases** (plans, PRs, terminals, deployments) shared by humans and agents; **Agent Merge** drives review → checks → merge incl. CI fixes and feedback; **local sandboxes with filesystem + network policy**; ephemeral cloud VMs; Anthropic/OpenAI/Google models.
- **Ideas:** optional **`sandbox = "landlock"`** spawn mode on Linux (writes limited to the worktree + caches; network allowlist) — cheap vs containers and unique for a TUI (R-SEC-05); a "My Work" sidebar section (gh PRs awaiting you + assigned issues → "start worktree") (R-GIT-02).

#### B13. Cursor 3 Agents Window
- **URL:** https://cursor.com/changelog/3-0 · Cursor 3.0 released 2026-04-02 [V]
- **Ownership and rename [V 2026-12-16]:** cursor.com now carries the banner "**Cursor is now Grok Build**" (linking to a grok.com announcement), though the page still uses Cursor branding. Details [S, consistent across several outlets, Wikipedia citing CNBC, NYT and an 8-K]: SpaceX got an option to buy Cursor for $60B (2026-04-21), exercised it in an all-stock deal (06-16) and **closed it on 2026-08-14**, Cursor now a wholly owned subsidiary. **On 2026-11-30 SpaceXAI renamed the Cursor app "Grok Build"**; the earlier Grok Build terminal agent became its terminal companion and runs Cursor's agent harness (see G19); the **Agents Window was rewritten** (company claim: 3x more responsive); in Slack, GitHub, Linear and Jira teams tag **`@Build` instead of `@Cursor` from 2026-12-07**; Claude Code settings import with `/import-claude`. **cursor.com/changelog 2026-12-07 [V]:** "Multiplayer Agents Everywhere you Work": cloud agents shared by default, **team-owned service accounts** so personal secrets and files do not ride on the cloud VM, agents act with the steering teammate's auth and billing, approvals go to that person privately. **[U, single source]:** OpenAI said on 2026-08-28 it would wind down model supply to Cursor (cutoff 11-12) and on 11-12 extended access with no end date; do not repeat without a second source. **Weakness vs ptyro:** owned by a model vendor, so the roadmap is tied to Grok; third-party-model neutrality is the claim to watch ("Grok Build does not mean Grok only" [S]). The text below (the Agent SDK, `/best-of-n`, Await tool) is unchanged but the product name has changed.
- **What it is:** many agents across local / worktree / cloud / SSH; sidebar includes agents started from Slack, GitHub, Linear, mobile, web; `/worktree`, `/best-of-n` (one task, several models, each in a worktree, compared); grid view of agent tabs; **Await tool** — agents wait for background shells/subagents or for output like "Ready"/"Error"; Design Mode; push a local agent to the cloud.
- **Ideas:** **`ptyro wait --match 'Ready|Error'`**, also via MCP (R-ORC-22); tile view (prefix T) — auto-grid every session in a status (R-UX-10).
- **Update [V 2026-11-11]** (https://cursor.com/changelog): an **Agent SDK** went GA on 2026-10-20 — agents as code folders tested with evals, run with `agent-sdk dev` or deployed to Cursor, with templates for a security reviewer, a PR autofixer and a Linear/Jira triager; cloud agent **canvases** shared by link and an Environments API in beta with up to **300 repositories** per environment (10-16); cloud agents that build and deploy a live web app behind an explicit publish approval (11-05); realtime **voice calls with agents** that keep working while you talk (11-06). Nothing new on `/best-of-n` or hooks in this window.

#### B14. Warp — ADE + Oz (see also C-segment)
- **Update [V 2026-12-16]** (https://docs.warp.dev/changelog/2026.md through 2026-12-10): 66,337★, AGPL-3.0, repo pushed daily; the latest stable GitHub tag is still `v0.2026.06.03` (channel layout not verified [U]). The Nov–Dec changelog is Oz-centred: agents notified when another run waits (11-19), prewarmed sandboxes (11-20/25), a **preview-URLs MCP** to share apps running in cloud agents (12-03), blocked cloud agents resume from follow-up prompts (12-03), third-party agents' MCP calls in transcripts, cross-agent wait for messages (11-19); **no tab, worktree or terminal-side changes** in the window.
- **What it is (GUI side):** third-party CLI agents first-class (Claude Code, Codex, Gemini, OpenCode); vertical tabs with branch/worktree/PR metadata; **Tab Configs** (dir, startup commands, theme, worktree in one schema); notification centre fed by a Warp plugin for Claude (needs `jq`); review comments to a running third-party agent; voice; saved /prompts; publish a session to the cloud for phone steering; **Oz** cloud agents with shareable URL per agent, governance, audit logs, cross-harness subagents (launched 2026-02-10; multi-harness beta 2026-05).
- **Ideas:** session-scoped share tokens `ptyro share <session> --read-only --ttl 1h` (R-REM-09); prompt library as `@snippet` expansion in `ptyro send` and the TUI (R-UX-11).

#### B15. Google Antigravity 2.0 — Agent Manager
- **Maturity:** 1.0 Nov 2025; 2.0 at I/O 2026-05-19 [S]; Antigravity CLI replaced Gemini CLI for consumers on 2026-06-18 (confirmed in segment G). **[S 2026-12-16, 9to5Google 2026-11-06]:** Antigravity **2.29** (week of 11-06): a redesign, Gemini Live voice mode and **Remote Agents** (paid AI Pro/Ultra): cloud projects from a GitHub repo or Drive folder in isolated cloud environments that keep running when the laptop is closed, monitored and approved from the phone; reorganised Automations page, built-in browser; the changelog mentions conversation forking and "Dynamic Workflows" for parallel subagents (dates not seen). It is the declared replacement for Jules (D3).
- **What it is:** parallel agents, dynamic subagents, "Agent Teams" in sandboxes; pause/redirect/kill; **Artifacts** — task lists, implementation plans, diffs, walkthroughs, screenshots, browser recordings — that you comment on and the agent revises without restarting.
- **Ideas:** **plan review** — when a session is blocked on plan approval (Claude `ExitPlanMode`), open the plan in the M6 inspector with line comments, then approve or send comments (R-GIT-07); retarget M4.8 to the Antigravity CLI (R-AGT-01).

#### B16. JetBrains Air (+ Junie CLI)
- **URL:** https://www.jetbrains.com/help/air/ · free download; JetBrains AI or BYO
- **Maturity:** preview from 2026-03 (macOS), Windows 2026-06, July added Copilot, OpenCode, Pi, Cline, **any ACP Registry agent**, local models [V]. **[S 2026-12-16]:** on 2026-09-22 JetBrains announced an Air family (Air in JetBrains IDEs and "Air Governance", ex JetBrains Central); an EAP of Air inside IntelliJ, PyCharm, WebStorm, CLion and RustRover opened 2026-10-02; no December release found.
- **What it is:** tasks run concurrently in one of three modes — local, **Docker container**, or **git worktree**; cloud preview; IDE code intelligence in agent context.
- **Ideas:** ACP Registry discovery (R-ACP-01); choose execution target per task in the new-worktree wizard (worktree / container / remote host) so the architecture leaves room now (R-SEC-05).

#### B17. VS Code Agents window / Agent Sessions
- **URL:** https://code.visualstudio.com/docs/agents/run/sessions/manage-sessions (2026-10-14)
- **What it is:** sessions across workspaces with status, type, file changes, pins, groups; worktrees for Copilot sessions (**not verified 2026-12-16** for December notes; 1.130 in July made the Agents window create a worktree per session for all harnesses [S, Visual Studio Magazine 2026-07-23]); **archiving commits uncommitted worktree changes to the session branch before removing the worktree** — restorable; "Worktree Cleanup" by inactivity; auto-done when PR merges; **app badge counts unread, waiting-for-input and failing-CI**; an "Agent Host Protocol" (~1.129).
- **Ideas:** **`ptyro wt archive`** = snapshot to `refs/ptyro/archive/<wt>`, remove worktree, keep branch; `ptyro wt restore` — a safe alternative to refusing removal (R-WT-06); `ci_failed` attention event + outer-terminal title badge (R-NOT-03).

#### B18. Zed — Parallel Agents & Terminal Threads
- **URL:** https://zed.dev/docs/ai/parallel-agents.html · https://zed.dev/blog/terminal-threads (2026-05-20) [V]
- **What it is:** Threads Sidebar grouped by project mixing Zed Agent threads, external **ACP** threads (Claude Code, Codex…), and **Terminal Threads** — a raw `claude`/`amp`/`codex` terminal becomes a sidebar entry with attention notifications. Amp uses `AMP_FORCE_BEL=1`.
- **Special:** the only editor mixing structured ACP threads and raw terminal agents in one list — exactly ptyro's M10 vision (M10 removed 2026-12-08).
- **Update [V 2026-12-16]** (https://zed.dev/releases/stable; 97,038★): **1.33.0 (2026-12-16)** adds an "agents sidebar: import threads" command and `agent.terminal_output_limit_bytes`; **1.32.0 (12-09): agent and terminal thread alerts use native system notifications**; 1.31.0 (12-02) per-thread model/profile switch, Markdown plans and subagent display for ACP agents; 1.28.1 (11-11) tracks the latest ACP. This is the same attention signal as the idea row on BEL / OSC 9 / 777, moved to native OS notifications.
- **Ideas:** document per-agent "force notification" env vars in generic launch plans; ensure the generic adapter maps BEL / OSC 9 / 777 to attention.

#### B19. Kiro (AWS)
- **URL:** https://kiro.dev · Pro / Pro+ / Power · (not verified 2026-12-16: no November–December news found, only re:Invent 2025 coverage)
- **What it is:** prompt → requirements → design → **task graph**; independent tasks run in parallel batches of 3; the graph is immutable while running [V]; the autonomous agent example opens 15 PRs across 15 microservices.
- **Ideas:** built-in `spec-to-tasks` recipe (R-ORC-06). The 15-service example overlaps M11 — ptyro's contract + merge train are more rigorous.

#### B20. OpenChamber *(added 2026-12-16)*
- **URL:** https://github.com/openchamber/openchamber · https://openchamber.dev · **Class:** "agentic development environment based on OpenCode": desktop app, web/PWA, VS Code extension, iOS and Android · MIT · TypeScript · Patreon-supported
- **Maturity [V 2026-12-16]:** 13,778★, 1,640 forks, created 2025-09-11, v2.10.2 (2026-12-16), pushed daily; not in this document before.
- **What it is:** **Session Goals** (the agent keeps working until the goal is done, blocked or at a limit, and continues after the app closes); **Multi-run** (one task to up to five models, each in its own session and worktree, pick one or "Fusion" combine); **Changes Walkthrough** (an AI-guided tour of a diff); a Preview pane with element pointing (screenshot, styles, browser errors); GitHub issue and PR context in, failed checks and review comments back to the agent; **private remote access** with a self-hostable relay (`openchamber-relay`, a Cloudflare Worker with a Durable Object); continue on another device and reattach to a running terminal.
- **Gaps (positive):** goal loops; best-of-N with fusion; diff walkthroughs; VS Code, phone and web in one project.
- **Weaknesses vs ptyro:** built around OpenCode (other agents not verified); not a multiplexer or daemon for arbitrary CLIs [U]; no identity profiles found.
- **Ideas:** a "session goal" as a recipe over `ptyro wait` and `ptyro send` (check the result after each turn); a diff walkthrough as an inspector mode (no new R-id; both are small variants of existing orchestration rows).

#### Other 2026 entrants
Parallel Code (MIT, Electron/SolidJS), FleetCode, ChatML — confirm commoditisation; nothing new (no change found 2026-12-16). Mentions only, [S], undated, no star counts, unverified: **ctx** ("a Rust daemon plus desktop app with a merge queue for parallel agent worktrees", Show HN; its merge queue overlaps what ptyro removed with M11), **Maestro** (a cross-platform "functional clone of Conductor") and **Shikigami** (free, a real PTY per worktree, macOS and Linux).

---

### C. Terminal emulators, multiplexers and session-persistence tools

> **Headline (2026-10-20):**
> 1. **OSC 7501 is now a public spec by Mitchell Hashimoto** — "Program Status Protocol",
>    launched 2026-10-06 (https://mitchellh.com/writing/program-status-osc7501), spec at
>    https://www.superlogical.com/rex/docs/build/program-status. Researchers saw **rev 0.2
>    (2026-10-06)** and **rev 0.4 (2026-10-10)** — it is moving weekly. libghostty-vt parsing merged
>    for Ghostty 1.4 (PR #14560, the GUI ignores reports for now) [V]; Rex is the reference
>    implementation; tuios implements it; emitters include Claude Code (2.1.295+), Crush v0.98,
>    opentui, plus PoCs for Codex/Terraform/Homebrew (Codex has since put it in main, 2026-12-16 update). ptyro already answers the probe and consumes
>    reports (SPEC §5.6, §9.2) — **audit against the latest revision** (R-STA-01).
> 2. **Rex (Superlogical, beta)** — a client/server multiplexer from the spec's author with native
>    7501, Lua events, an agent skill, and a planned mobile push + "unified priority inbox". The
>    closest new competitor to ptyro's core.
> 3. **tmux 3.7/3.8 is a quiet threat:** OSC 9;4 into formats, floating panes (3.7); OSC 133 → hook
>    events, key/value hooks, `wait-for -E`, monitor hooks, `pane_last_output_time`, line timestamps
>    (3.8, 2026-09-09). "tmux + a plugin" now covers much of a status story. **Update 2026-12-16:**
>    tmux master now implements OSC 7501 itself (formats plus forwarding; see C9 and the headline
>    update below).
> 4. **iTerm2 3.7** ships first-class Claude Code status via its own `OSC 21337`, a Cockpit panel,
>    snooze, and an iOS companion.
> 5. **cmux** (~28k★) leads agent terminals but does **not** keep processes across relaunch — it
>    delegates detach to tmux/Zellij. That is ptyro's clearest structural advantage.
>    **(2026-12-16: contested by cmux 2.0's website, unverified; see the update below and C1.)**
> 6. **Zellij 0.44** already ships a production web client + PWA + mobile UI with read-only tokens
>    — roughly M9.2/M9.3.
> 7. **Contour 0.7** added experimental daemon sessions over TCP+TLS and tmux control mode both ways.
> 8. **OSC 9;4 progress** is near-universal (Ghostty, kitty 0.47+, WezTerm nightly, Windows Terminal,
>    tmux 3.7+).
>
> **Update (2026-11-11) [V]:**
> - **OSC 7501 is still rev 0.4 (2026-10-10).** The spec's own history: 0.1 on 2026-09-28, 0.2 on
>   10-06, 0.3 on 10-07 ("absent `progress` means indeterminate; programs may send reports
>   without feature detection"), 0.4 on 10-10 (the probe reply may list states and kinds;
>   terminfo removed). A month without a revision. It still says nothing about multiplexers or
>   passthrough.
> - **kitty 0.50.0 (2026-11-03) is the first mainstream terminal to *show* it:** a
>   `tab.program_status` field for `tab_title_template`. **Ghostty 1.4.0 (2026-10-27)** parses it
>   in libghostty, but "the Ghostty GUI ignores it for now"; a tagged libghostty is promised
>   before Ghostty 1.5 (March 2027) [superseded: tagged 2026-11-06, see the 2026-12-16 update].
> - **Zellij 0.46.0 (2026-11-11) is "now also a desktop terminal"** (`zellij terminal`, sharing
>   sessions with the multiplexer); 0.45 had added a mobile web client and PWA, OSC 133 prompt
>  jumps and first-class nested sessions. Still no agent status of its own.
> - **tmux** was still 3.8 and **herdr** had no release since 2026-10-14 (both changed by 2026-12-16, below).
>
> **Update (2026-12-16) [V unless marked]:**
> - **The "agent status through the terminal" lane is closing from the outside in.** In five weeks
>   tmux master (unreleased), Microsoft Intelligent Terminal (C19), kitty, Codex (main), Grok Build,
>   Pi, Crush and cmux adopted or consumed OSC 7501 while the spec stood at rev 0.4 (still the
>   revision on 2026-12-16; history 0.1 09-28, 0.2 10-06, 0.3 10-07, 0.4 10-10; two months without a
>   revision; no multiplexer or passthrough text; no implementer list). herdr has it on master and in
>   its preview build (A1). Open request: wezterm#8474 (opened 2026-12-12, no replies).
> - **tmux master has OSC 7501** (3.8a was released 2026-12-09; the entry C9 has the detail). This
>   overturns headline 3 in the other direction: a multiplexer now passes an agent's status to the
>   terminal outside it.
> - **libghostty-vt is tagged** (`vt-1.0.0` 2026-11-06, `vt-1.1.0` 2026-12-10) with a stable C ABI;
>   "a tagged libghostty is promised" and "no tagged release, API unstable" are superseded (C4).
> - **cmux 2.0.0 shipped 2026-12-16** and its website now claims that background processes survive
>   quitting the app. That contests headline 5 above; the claim is **unverified** (C1: the repo
>   README on the same day still says processes do not survive). Until re-tested, phrase ptyro's
>   edge as "survives without tmux or a vendor cloud".
> - **Windows Terminal 1.25 is GA** (2026-11-11); **Contour 0.8.0** (2026-10-23) consumes OSC 3008;
>   **kitty 0.51.1** (2026-11-23); **zmx 1.0**; **Zellij 0.46.1** adds `zellij events`.
> - Libraries have appeared around the protocol [S]: `buildkite/osc7501` (Go), `linyiru/termstate`
>   (Rust, JavaScript, shell, with conformance vectors), `ysskrishna/osc7501` (Python).

#### C1. cmux (manaflow)
- **URL:** https://github.com/manaflow-ai/cmux · https://cmux.com · GPL-3.0+ app; server parts BSL 1.1 [V]
- **Stack:** Swift/AppKit on libghostty (reads Ghostty config) · **Maturity [V]:** 28.3k★, nightly builds, YC · **[V 2026-11-11]:** 28,763★, pushed the same day; growth has flattened (about +450 in three weeks, against herdr's +5,300). **[V 2026-12-16]:** 29,209★; **v2.0.0 released 2026-12-16** (see the update below); licence still NOASSERTION in the API (GPL-3.0+ app, BSL server parts per the README).
- **What it is:** macOS terminal with vertical workspace tabs for parallel agents; blue ring on panes needing attention; notification panel; ⌘⇧U to newest unread.
- **Special:** *every action* via CLI + Unix socket (workspaces, splits, send input, read screen, **screenshots**); `cmux hooks setup` for ~8 agents; **scriptable in-app browser pane** (accessibility snapshot, click, fill, eval JS, console/network logs); sidebar git branch + ports; `cmux ssh` (routes browser panes via the remote; drag-image upload via scp); iOS companion on TestFlight.
- **Gaps:** browser pane; phone app; one-command hooks across agents; screenshot API; image drag over SSH; polish.
- **Update [V 2026-12-16]: cmux 2.0.0** (https://github.com/manaflow-ai/cmux/releases/tag/v2.0.0; https://cmux.com): "redesigned workspace, terminal and agent chat experience; embedded browser and macOS Computer Use; background task output viewer; **SSH remote daemon `cmuxd-remote`** for macOS and Linux (arm64, amd64); signed, notarised, Sparkle updates". Agents that speak ACP (Claude Code, Codex, OpenCode, Pi) run as **chat tabs** with tool calls and diffs; "Chief" starts agents in their own workspaces and flags when one needs you; `cmux agent launch-claude-teams` and `launch-codex-teams`; remote Mac, Linux or server machines over SSH or Tailscale in the sidebar, agents keep running when the laptop sleeps; an **iPhone app (beta; README says TestFlight with Pro early access, cmux.com links the App Store)** mirrors agent chats and terminals over Tailscale or LAN with input-needed notifications; free app, CLI, browser and remote machines, with a **cmux Pro** tier (early access to Cloud machines and the phone app, plus credits).
  - **Persistence conflict [U]:** the website says "terminals and agents run in background processes, so quitting, updating, or crashing the app doesn't stop them" (Quit and End Sessions stops them). The repo README on main the same day still says quitting restores layout, scrollback and agent session ids but **does not keep arbitrary live processes**, with an opt-in `cmux local-tmux` for live detach, and the changelog page read stopped at 0.65.2.2 (2026-10-27). The 2.0 claim is unverified in the docs: **re-test before using "processes survive" as ptyro's structural advantage.** `claude --worktree` is followed by the sidebar, splits and Files ("Unreleased" changelog), so "no worktree model" is softened: it follows Claude's worktrees but does not manage them.
  - **Gaps (positive) now:** ACP chat tabs, an App Store phone app, a remote daemon, Computer Use, a browser pane.
- **Weaknesses vs ptyro:** macOS-only GUI; **processes don't survive relaunch per the repo README (2026-12-16; the 2.0 website disagrees, see [U] above)** (layout + best-effort scrollback, auto-resume by session id); no worktree model beyond following Claude's [U]; BSL server.
- **Ideas:** `ptyro hooks setup` auto-detect + idempotent install (fold into `ptyro init`, R-AGT-06); "jump newest unread" and "cycle unread without marking read" (R-UX-02); sidebar metadata row (branch, ports, last line); `ptyro screenshot <session>` → PNG/SVG (R-UX-12).

#### C2. Rex (Superlogical) — new, highly relevant
- **URL:** https://www.superlogical.com/rex · license/pricing not stated · macOS app + Linux server · Lua 5.1 config · `rex` CLI · self-documenting server API · beta · **[V 2026-12-16]:** native apps for **Mac, iPhone/iPad and Windows** ("Linux and Android are on the way"); servers on Linux, FreeBSD and Windows; an "Activity" feature shows what needs you with rich notifications (no inbox or push description; no version, licence, price or changelog visible; the inbox/push claim stays [U]); workmux added it as an experimental backend (A7)
- **Special:** OSC 7501 reference implementation; session-picker indicators for completed/blocked; spinners on unfocused tabs; Lua `terminal.program_status_changed` event; built-in **agent skill** so Claude/Codex can open tabs, split, read screens; per-user login server mode; no telemetry. Planned: mobile push, **unified priority inbox**.
- **Gaps:** scriptable event hooks; agent skill for driving the mux (ptyro plans MCP in M7.6); multi-user server; it sets the protocol's direction.
- **Weaknesses:** beta; macOS client; no evidence of worktrees, adapters, review or orchestration [U].
- **Update [V 2026-11-11]** (https://www.superlogical.com/rex): still beta, with no version, licence or price stated ("no telemetry and no account or license checks"). The docs now list an **iOS app** and a **FreeBSD** server beside macOS and Linux, a shared server (`rex.service`, the `rex` group) and a per-account login server, `rex do` and `rex.on` Lua events, and a read-only community MCP server. The docs do not describe an inbox or push notifications, so the "planned priority inbox and mobile push" above remains unconfirmed [U].
- **Ideas:** filterable `ptyro events --follow` (M5); ship a **Claude Code skill/plugin** teaching `ptyro send/read/split` before MCP (R-ORC-18); track the spec and file feedback (multiplexer passthrough semantics are unspecified).

#### C3. Warp (terminal side; see B14)
- **URL:** https://github.com/warpdotdev/warp · **AGPL-3.0** (open-sourced 2026-04-28; `warpui*` crates MIT) [V] · Rust GPU UI · 65.6k★ (66,337★ on 2026-12-16; no terminal-side changes since 2026-11-11, see B14)
- **Special:** blocks UI; code review panel; vertical tabs; modes from pure terminal to full ADE; agent-editable settings file; Oz cloud agents.
- **Weaknesses:** heavy GUI, no plain-SSH use, no daemon-owned PTYs [U, high confidence]; account-oriented; third-party agents second-class.
- **Ideas:** a `--ui minimal|full` ladder so ptyro can be "just a multiplexer" for sceptics (R-UX-13); documented, agent-editable config with JSON Schema (R-UX-05).

#### C4. Ghostty + libghostty
- **URL:** https://ghostty.org · MIT · Zig · 1.3.0 (2026-03-09), 1.4 slipped into October with "1000+ changes" [S] · **[V 2026-12-16]:** 65,220★; the latest release notes are still 1.4.0 (2026-10-27); no GUI support for OSC 7501 found
- **1.3 [V]:** scrollback search; `notify-on-command-finish` (never/unfocused/always, after N s) via OSC 133; fuller OSC 133 incl. `click_events` / `cl=line` click-to-move cursor; AppleScript control (preview); fixed a leak Claude Code triggered. OSC 9;4 renders a per-split progress bar with ~15 s timeout.
- **libghostty-vt:** zero-dependency VT parser/state with Zig + C APIs (macOS, Linux, Windows, WASM); **tagged `vt-1.0.0` (2026-11-06) and `vt-1.1.0` (2026-12-10) [V git tags]; 1.0 made the C ABI stable with semver and CI-enforced compatibility, signed tarballs, shared and static builds [S, AlternativeTo 2026-11-10]** (earlier text: "no tagged release, API unstable" [superseded 2026-12-16]), no Rust bindings found; used by zmx, gpui-ghostty, herdr (likely). OSC 7501 parsing landed for 1.4.
- **Ideas:** OSC 133-driven command-finish notifications for plain shell panes (R-NOT-04); support OSC 133 `cl=line` click-to-move inside panes; keep the libghostty backend in backlog (OSC 7501 now native there); forward OSC 9;4 outward when the outer terminal is Ghostty (R-STA-07).
- **Update [V 2026-11-11]: 1.4.0 released 2026-10-27** (https://ghostty.org/docs/install/release-notes/1-4-0); 64,005★. OSC 7501 is parsed by libghostty and ignored by the GUI. Processes get a **`GHOSTTY_SURFACE_ID`** environment variable naming their terminal; AppleScript and Shortcuts expose `pid` (foreground process) and `tty`, a writable `name override`, and `send key` for character keys; GTK gets `+new-tab` and `+toggle-quick-terminal`; **OSC 5522** lets programs read and write non-text clipboard data behind a permission prompt; OSC 99 is parsed, not implemented; tmux control mode is "still not hooked up to the GUI". libghostty has no tagged release yet [superseded 2026-12-16: `vt-1.0.0` and `vt-1.1.0` exist].
- **Ideas (2026-11-11):** `GHOSTTY_SURFACE_ID` is a cheap way for ptyro's client to know which outer surface it runs in (evidence for R-STA-07, R-NOT-03).

#### C5. iTerm2 3.7 (2026-09)
- **URL:** https://iterm2.com · GPL-2.0 [U]
- **Status [S 2026-12-16]:** 18,379★ (gnachman/iTerm2), pushed 2026-12-16; 3.7.0 dated 2026-09-08 with point releases to 3.7.6 [S, agentsroom.dev dated 2026-10-19]; no 3.8 found; not otherwise re-verified. Codex's main branch already emits iTerm's `OSC 21337` together with 7501 (tests in `codex-rs/tui/src/iterm_session_status_tests.rs`) [V gh search].
- **Special [V]:** **Session Status** via `OSC 21337;status=Working;indicator=#ffa500;status-color=…;detail=… ST`, `it2 session set-status`, or triggers; Session Status list sorted waiting → working → idle with **snooze** (dims and sinks until the next status change); **Cockpit** floating panel across windows; Claude Code hook installer writing `cc-status` hooks into `~/.claude/settings.json`, treats Claude background tasks as working, detail line shows the tool needing permission, **repair prompt if Claude drops the hook**; Claude Code Workgroup (Chat, Diff, Code Review; findings back via "Clippings"); orchestration AI chat seeing all sessions; session archive; **iTerm2 Buddy** iOS (Noise-encrypted, relayed, QR pairing).
- **Ideas:** accept **OSC 21337** as a low-confidence status source (R-STA-01); **snooze** in the inbox (R-UX-02); hook health check + auto-repair banner (fold into `doctor`, R-AGT-06); treat "background tasks still running" as working; QR pairing for M9.

#### C6. kitty
- **URL:** https://sw.kovidgoyal.net/kitty · GPL-3.0 · 0.49.2 (2026-10-01) [V]; **latest 0.51.1 (2026-11-23)** [V 2026-12-16]; 36,104★
- **2026 [V]:** 0.47 OSC 9;4 progress, drag-and-drop kitten (over SSH), `kitten @ ls` session name + last-focused; 0.48 vertical tabs, `get-text` on alt screen; 0.49 `kitten @ screenshot`, session layouts; 0.49.2 `detect_url_regex` for clickable file references. Owner of kitty keyboard, graphics and **OSC 99** notifications (actions, icons, close reports). A kitty PR references OSC 7501 [V mention].
- **Ideas:** clickable `path:line:col` in agent output → `$EDITOR` or M6 diff (R-UX-14); **emit OSC 99 with action buttons** ("Approve", "Open") when the outer terminal supports it — remote approvals without a phone (R-NOT-02); `last_focused` in `ptyro ls --json`.
- **Update [V 2026-11-11]: 0.50.0 (2026-11-03)** (https://sw.kovidgoyal.net/kitty/changelog/) supports "the Program Status Protocol (OSC 7501) that lets programs report whether they are working, finished, failed or blocked waiting on the user", shown in the tab bar through `tab.program_status`. Also: **docked windows** (`launch --type=window-dock|tab-dock`, saved in sessions), tabs as named workspaces (`launch --focus-existing`), `restore_session_after_logout`, and remote-control fixes including a bypass of password authentication. Rev 0.4 of the spec came out of the kitty maintainer's public review (kitty issue #10638) [S].
- **Update [V 2026-12-16]** (https://sw.kovidgoyal.net/kitty/changelog/): **0.51.0 (2026-11-18):** `launch --type=os-window-dock`, screen-shake shaders with uniforms for command start and finish, watchers get `on_close` reason and `on_cwd_change`, **OSC 9;9 (ConEmu) is now treated as a cwd report like OSC 7**, fixes for sessions after detach. **0.51.1 (2026-11-23):** `clear_bell_indicators`, `launch --hold` with a wrapper, and a **security fix: programs could inject commands into saved session files through newlines in the cwd or user variables**. The 0.50.0 tab-bar display of OSC 7501 still holds. No agent-specific features.
- **Ideas (2026-11-11):** inside kitty 0.50+, a ptyro client that re-emits one aggregate OSC 7501 record lights the user's tab with no setup (evidence for R-STA-07; raises its priority).

#### C7. WezTerm
- **URL:** https://wezterm.org · MIT · Rust/Lua · last stable **20240203** — nightlies only [V; still true 2026-12-16: master commits through 2026-12-15, 29,893★; **issue wezterm#8474 "Support OSC 7501 (Program Status Protocol)" opened 2026-12-12, no comments**; an AI-focused fork "Kaku" appears in one roundup [S, not verified]]
- **Special:** real mux domains (local/SSH/TLS); `tmux -CC` client "now very usable" [V nightly]; OSC 9;4 via `pane:get_progress()`; Lua everything.
- **Weaknesses:** stale stable, slowed solo maintainer; no agent features.
- **Ideas:** a **tmux control-mode (`-CC`) facade** so iTerm2/WezTerm/Contour render ptyro sessions as native tabs — large, strategic, unplanned (R-EXT-03); `progress` field in `ls --json`.

#### C8. Zellij
- **URL:** https://zellij.dev · MIT · Rust, WASM plugins (wasmtime → wasmi in 0.44) · 0.44.0 (2026-03-23) → 0.44.3 (2026-05-13) [V]; **latest 0.46.1 (2026-11-24)** (see the 2026-12-16 update below)
- **Special [V]:** **web client** (opt-in; `zellij-no-web` build), hashed login tokens, **read-only tokens**, TLS, **bookmarkable URLs that start/attach/resurrect a session**, **mobile UI** (touch scroll, pane/tab pickers, on-screen keyboard, single-pane fullscreen), **PWA install**, `base_url` for proxies; **remote `zellij attach https://…`** with `--token`/`--remember`; resurrection with `post_command_discovery_hook`; 0.44 native Windows, CLI `list-panes`, `send-keys`, **`subscribe`**, `detach`, blocking `run`, plugin APIs (read scrollback, highlight, recolor), protobuf client/server contract; 0.44.1 OSC 99 forwarding; 0.44.2 CSI 2031. Community agent plugins: zjbar, cc-zjstatus, cc-zellij-tab-status.
- **Gaps:** M9.2/9.3 already shipped; read-only tokens; plugins; Windows; `subscribe`.
- **Weaknesses:** no native agent status (community plugins); no worktrees/orchestration; resurrection re-runs commands.
- **Keys [S, 2026-10-22]:** the default preset quits Zellij on `Ctrl+q`, which is ptyro's default prefix since 2026-10-22. Inside Zellij, use its unlock-first preset or change `[ui] prefix` (SPEC §21.2).
- **Ideas:** **read-only device tokens**; bookmarkable `/<session>` attach-or-resume URLs; mobile key row (Esc, Ctrl, arrows, **y/n for approvals**) (R-REM-03); `ptyro subscribe`; zjbar-compatible status feed = backlog `ptyro status-line` (R-EXT-04).
- **Update [V 2026-11-11]** (https://github.com/zellij-org/zellij/releases; 36,008★): the release page lists two releases between the "0.44.3" above and today, dated "20 Aug" and "28 Aug" with no year shown (**resolved 2026-12-16 [V GH]: 0.45.0 = 2026-08-20, 0.45.1 = 2026-08-28, 0.46.0 = 2026-11-11**; 0.44.3 was 2026-05-13). **0.45.0:** nested sessions as a first-class workflow (`nested_session_handling ask|fullscreen|descend|never`), the kitty graphics protocol, OSC 133 prompt jumps and "copy the last command's output", per-client tab sizes, notifications forwarded only when the host terminal supports them, OSC 52 reads behind `dangerously_enable_paste_buffer_read`. **0.45.1:** nested-session detection over SSH without forwarding environment variables. **0.46.0 (2026-11-11):** `zellij terminal`, Zellij as its own desktop terminal on Linux, macOS and Windows, sharing sessions with the in-terminal multiplexer. No agent status in any of them.
- **Update [V 2026-12-16]:** 36,640★; **0.46.1 (2026-11-24)** adds a **`zellij events` CLI command** streaming Zellij events (pane opened, tabs reordered, focus changed) as JSON, as plugins already get them. The release body positions the project against agent-first terminals: "venture capital supported firms have been moving into this space and using their funding and influence to take it over. Zellij is a community funded project", with a sponsorship request. Still no native agent status.
- **Ideas (2026-11-11):** R-UX-17 is built as a refusal (`PTYRO_ALLOW_NESTED=1` to override). Zellij's choices — ask, show fullscreen, or descend into the inner session — are the gentler next step if the refusal turns out to annoy; evidence only, no new id.

#### C9. tmux 3.6–3.8 and its agent plugin ecosystem
- **URL:** https://github.com/tmux/tmux · ISC · **3.8 (2026-09-09)** [V]; **3.8a (2026-12-09, a bug-fix release)** [V 2026-12-16]; 50,924★
- **Update [V 2026-12-16]: master (CHANGES "FROM 3.8a TO 3.9") already contains OSC 7501 support**: "tmux makes the program name, state and message reported with OSC 7501 available as formats and forwards the active pane's status to the terminal" (Brian Cosgrove, issues 5830 and 5907). Commits: "Minimal support for OSC 7501 program status" (2026-11-12), "Forward active pane OSC 7501 status" (11-23; option `forward-program-status`, off by default per the PR text), "Keep the OSC 7501 kind of a blocked program status" (12-14). The maintainer (11-18): "I don't have any plans to do this so if you want it you will need to come up with a PR"; he asked for the root record only, no fields tmux does not use. Other 3.9 items: **kitty graphics protocol image display**, **floating panes replace popups**, a `side-status` vertical status line, a key-table-changed hook, `refresh-client -q`, faster redraw. Unreleased. **Effect:** "tmux is a quiet threat" gets stronger, and "not supported by multiplexers" in the protocol table is false for master: tmux will pass an agent's status to kitty, Rex or Intelligent Terminal outside it and expose it to status lines. ptyro's own aggregate re-emission (R-STA-07) is now table stakes for a multiplexer.
- **Changes [V]:** 3.6 scrollbars, mode 2031, OSC 52 detection; 3.7 floating panes, OSC 9;4 → formats; 3.8 OSC 133 → `pane-command-started/finished`, `pane-shell-prompt`; hooks as key/value events; `wait-for -E`; `set-hook -B` monitor hooks; new client/pane-activity/prompt-change/window/zoom hooks; `pane_last_output_time`, `pane_output_generation`; `capture-pane -I` line timestamps; JSON-subset layouts; built-in themes; mouse on by default.
- **Ecosystem [S]:** tmux-agent-sidebar (Claude, Codex, OpenCode; prompts, tool calls, subagent tree), agent-manager, tmux-ide, ATM (dashboard with cost), clorch, agent-status-tmux.
- **Ideas:** per-line arrival timestamps in scrollback (`read --timestamps`) for M8 (R-OBS-03); `output_generation` + `last_output_time` in `ls --json`; a monitor-hook pattern `ptyro on <event> --when '<expr>' -- cmd` as a light alternative to plugins (R-STA-06); **`ptyro import tmux`** migration story (R-UX-15). **(2026-11-04)** Its windows are the model for SHELLS (R-UX-40, ROADMAP SH): numbered, made with one key, reached with a digit; defaults checked on 3.6b are in SPEC §20.14 [V-local]. Monitor options → R-UX-41; a tmux key preset → R-UX-42.

#### C10. Wave Terminal
- **URL:** https://github.com/wavetermdev/waveterm · Apache-2.0 · Electron/TS/Go · 22.5k★ · v0.14.5 (2026-04-16) [V; unchanged 2026-12-16: 22,838★, pushed 2026-12-11, no release in eight months]
- **Special [V]:** **`wsh badge`** — block badges with colour + priority that roll up to the tab bar; **PID-linked badges auto-clear on process exit** ("Great for use with Claude Code hooks"); Claude icon in block header; durable SSH sessions; remote file editing; BYO-key AI.
- **Ideas:** **`ptyro badge`** CLI (set/clear with priority, optional PID lifetime) so any script raises attention without OSC 7501 (R-NOT-05); priority roll-up pane → workspace → project.

#### C11. Contour 0.8 (2026-10-23; 0.7 was 2026-08-23)
- **URL:** https://github.com/contour-terminal/contour · C++/Qt · 3,124★
- **Update [V 2026-12-16]** (GH release v0.8.0.9335, 2026-10-23): **command blocks** with exit marks, output folding, a gutter with line numbers and timestamps, a sticky command header, finish notifications driven by **OSC 133 or OSC 3008** (systemd context tracking, no setup), URL and path detection with Ctrl+click, **OSC 9;4 progress to the Windows taskbar, KDE launcher and macOS Dock** (combined across tabs and splits), kitty graphics animation, OSC 99 close reports, OSC 777/9 notifications only when the pane is unfocused. Contour therefore consumes OSC 3008 (the protocol table said no mainstream consumer).
- **Special:** experimental `contour daemon` sessions (TCP + TLS + pre-shared token); **tmux control mode both directions**; kitty graphics, iTerm2 images, ReGIS, Good Image Protocol; accessibility (caret exposure, screen-reader labels).
- **Ideas:** control-mode facade (R-EXT-03); **accessibility pass** — screen-reader-friendly status announcements, a linear "plain" mode (R-UX-16).

#### C12. Windows Terminal
- **URL:** https://github.com/microsoft/terminal · MIT · 1.24 stable / 1.25 preview (2026-03) [V]; **[V 2026-12-16] 1.25 is GA: v1.25.3131.0 on 2026-11-11** ("being rolled out to General Availability"; includes kitty keyboard protocol fixes across main and alt screen), 1.26 preview 1.26.3133.0 the same day; 105,673★. See C19 (Intelligent Terminal, a fork)
- **Special:** mode 2026 synchronized output (1.24); **kitty keyboard protocol** in 1.25 preview (Shift+Enter for agents); taskbar OSC 9;4 [U].
- **Idea:** forward aggregate progress via OSC 9;4 when `WT_SESSION` is set (WSL users).
- **Shell integration [V 2026-10-31]:** OSC 133 A/B/C/D (marks stable since 1.21, D colours the
  mark by exit code) and **OSC 9;9 for the directory** (a Windows path; Duplicate Tab and Split
  Pane use it). Microsoft documents a PowerShell `prompt` wrapper and a cmd.exe `PROMPT` string.
- **More ideas (2026-10-31):** accept OSC 9;9 (R-WIN-03); open a session in a new WT tab (R-WIN-07); see DD3.

#### C13. Rio and Tabby (minor)
- **Rio** (MIT, Rust+wgpu, WASM build `librio-wasm`, ≈7.6k★; 7,828★, v0.5.32 on 2026-12-16 check, nothing agent-related): no agent/persistence features; its WASM path could inform an M9 canvas renderer.
- **Tabby** (≈70.9k★ then; 75,884★, last release 2026-10-07, pushed 2026-12-14 on 2026-12-16 [V]; Electron): SSH/serial profiles, plugins; no agent story — a reminder that stars without an agent story stagnate.

#### C14. zmx
- **URL:** https://github.com/neurosnap/zmx · MIT · **Zig + libghostty-vt** · ≈2.2k★ · v0.8.1 [V]; **[V 2026-12-16] 2,338★, v1.0.0 and v1.0.1 (2026-11-06), v1.0.2 (2026-11-24)**; the release bodies are empty, so the 1.0 change list was not verified [U]
- **What it is:** daemon + client per session over a Unix socket; libghostty-vt mirrors state, snapshot on reattach; **native terminal scrollback**; multi-client; deliberately no windows/splits.
- **Special:** agent-oriented CLI — `run -d`, `send`, **`print`** (inject display text), `write <file>`, `history --vt|--html|--screen`, `wait`, `tail`, labels; `ZMX_SESSION_PREFIX` grouping; README warns agents about **recursive attach** via `ZMX_SESSION`.
- **Ideas:** `ptyro read --format html|vt|text` (HTML transcript sharing) (R-OBS-03); **guard recursive attach** when `PTYRO_SESSION` is set (R-UX-17); `wait --prefix/--project` group waits; `ptyro print <session> <text>` annotation lines ("ptyro: approved by phone").

#### C15. shpool
- **URL:** https://github.com/shell-pool/shpool · Apache-2.0 · Rust (`shpool_vt100`) · ≈2.0k★ (2,045★, v0.11.7 on 2026-11-13; no material change 2026-12-16)
- **Special:** named persistent shells with **native scrollback**; templated names + `shpool var set`; prompt prefix; `list --json`; `--ttl`.
- **Ideas:** `--ttl` for throwaway sessions (complements hibernation); optional prompt hint showing session + worktree.

#### C16. abduco / dtach
- Minimal detach/attach, frozen; no state restore. **Idea:** advertise exact screen restore in README; `ptyro attach --readonly`.

#### C17. mosh / Eternal Terminal
- mosh stuck at 1.4.0 (2022) in 2026 distros [S] (still 1.4.0 of 2022-10-27, last push 2026-03-22, 14,724★ on 2026-12-16 [V]); ET 6.2.8 [S] (not rechecked).
- **Gap:** roaming + **predictive echo**. **Ideas:** make M9.1 reconnect-transparent (sequence-numbered stream, resend frame diff) (R-REM-10); optional predictive echo for the remote input line; document mosh/ET as a transport fallback.
- 2026-11-19: predictive echo built for the web terminal (WEB2.4, R-UX-46), taking mosh's ideas, not its code: an overlay confirmed or wiped by the next frames, epochs restarted by keys that move the cursor, shown only above an echo-time threshold and once an epoch has confirmations [V, ptyro's own simulation and e2e]. What it adds over mosh: it learns when each key was typed from the daemon's `Typed` acks (WEB2.3) instead of an echo-ack state, holds letters typed after an Enter and places them once the screen has caught up, and needs two confirmations with a changed cell, so letters erased again never prove a prompt that doesn't echo [V]. Claude Code 2.1.304 keeps a visible cursor at its prompt in the alternate screen under synchronized output (fixture `claude-main.100x30.ptylog`), so its echo can be predicted [V].

#### C18. Browser/terminal sharing — ttyd, tmate, sshx, upterm
- **ttyd** (MIT, ≈12.5k★, C/libuv + xterm.js WebGL2; sixel, ZMODEM, basic auth, TLS) [V]; 12,736★ on 2026-12-16, latest release still 1.7.7 (2024-03-30).
- **tmate** — dormant [U] (not rechecked 2026-12-16).
- **sshx** (MIT, ≈7.7k★, Rust; last release v0.4.1 2025-02-12, last push 2026-09-21 [V 2026-12-16]): E2E (Argon2 + AES), server blind; **infinite canvas** of terminals; live cursors and chat; predictive echo; **no self-hosting** [V].
- **upterm** (Apache-2.0, ≈1.3k★ (1,367★, v0.41.1 on 2026-11-05), Go): share over SSH/WebSocket; **authorise by forge username** (`github:user`, GitLab, Codeberg…); forced command; self-hostable `uptermd`; `action-upterm` for CI debugging [V].
- **Ideas:** **`ptyro share <session> [--readonly] [--allow github:alice]`** on the M9 server + relay with upterm-style forge-key auth (R-REM-09); sshx canvas as inspiration for a PWA multi-agent grid; status-aware sharing (show 7501 state + inbox, not just pixels).

#### C — Terminal protocol landscape 2026

| Sequence | Purpose | Support | ptyro status / suggestion |
|---|---|---|---|
| **OSC 7501** Program Status Protocol | Per-terminal status records: `state=idle\|working\|done\|blocked\|error\|clear`, `kind` (`permission\|question\|auth`), `progress`, hierarchical `id` (≤8 levels), `app`, base64 `title`/`msg`; probe `OSC 7501;?` → `OSC 7501;?:states=…:kinds=…` then DA1 | Spec rev 0.4 (2026-10-10) [V]; libghostty-vt (Ghostty 1.4, parse only) [V]; Rex [V]; tuios [V]; Claude Code 2.1.295+ [V]; Crush 0.98 [V]; opentui [U]; Terraform/Homebrew PoCs; kitty PR [V mention]. **2026-11-11:** still rev 0.4 [V]; **kitty 0.50.0 shows it in the tab bar** [V]; Ghostty 1.4.0 released, GUI ignores it [V]. **2026-12-16 [V unless marked]:** still rev 0.4. **Emitters added:** **Codex in main** (PRs merged 2026-10-09, 10-14, 11-27 [V gh search]; a same-day secondary read says "not yet Codex", the PRs are the primary evidence), **Grok Build 1.0.52, Pi 1.1.0, Oh My Pi 18.8.7, Docker Agent 1.150.0** [S, a 2026-10-14 article], Antigravity (opt-in `AGY_CLI_OSC7501=on`); Cursor not yet; OpenCode not yet (OpenTUI has an interface [S]). **Receivers added:** **tmux master** (formats and forwarding, unreleased), **Microsoft Intelligent Terminal** (C19), cmux, herdr (master and preview). Ghostty's GUI still ignores it; wezterm#8474 is an open request | **Implemented.** Audit vs latest rev: ids & subtrees; LRU eviction at 256 records; reject control chars in decoded base64; `done`/`error` survive OSC 133 A and exit while `working`/`blocked` drop; RIS clears, DECSTR doesn't; stop mapping OSC 9;4 onto the root record once 7501 seen; rate-limit notifications. **Re-emit outward** for the focused/aggregate session. |
| **OSC 21337** (iTerm2) | Presentational status: `status`, `indicator`, `status-color`, `detail` | iTerm2 3.7 [V] | Accept as low-confidence input; the 7501 spec calls it misaligned. |
| **OSC 9;4** (ConEmu progress) | `9;4;st;pct` — 0 off, 1 progress, 2 error, 3 indeterminate, 4 paused | Ghostty, kitty 0.47+, WezTerm nightly, tmux 3.7+, Windows Terminal [S]; **Contour 0.8 maps it to the Windows taskbar, KDE launcher and macOS Dock** [V 2026-12-16]; Claude Code emits (flicker bug during tool calls [S]) | Parsed. Add a timeout like Ghostty's; forward an aggregate outward. |
| **OSC 9** / **OSC 777;notify** | Desktop notifications | Ghostty, iTerm2, WezTerm, cmux, WT (partly) | Parsed; notifier M4.6. |
| **OSC 9;9** (ConEmu cwd) | Working directory as a Windows path | Windows Terminal; **kitty 0.51 reads it like OSC 7**, Contour too [V 2026-12-16] | Accept it (R-WIN-03). |
| **OSC 99** (kitty) | Rich notifications with ids, **actions**, close/activation reports | kitty, cmux, Zellij forwarding (0.44.1) [V]; Ghostty [U] | Parsed. **Emit outward with action buttons** where supported. |
| **OSC 133** (semantic prompts) | Prompt/command/exit marks; Ghostty `click_events`, `cl=line` | Ghostty 1.3, tmux 3.8 events [V]; WezTerm, kitty, iTerm2, WT [U]; fish 4.1+, nushell 0.111+ [V] | Parsed; prompt jumps M2. Add command-finish notifications for shell panes; OSC 133 A now matters for 7501 record lifetimes. |
| **OSC 3008** (systemd/UAPI context) | Context push/pop: shell, sudo, container, ssh | Emitted by systemd profile scripts (e.g. newer Ubuntu) [S]; **Contour 0.8 consumes it** (finish notifications, [V 2026-12-16]); otherwise no mainstream consumer | **Swallow silently** (verify alacritty_terminal drops it); later: "elevated" tint under sudo. |
| **OSC 7** / **OSC 52** | cwd / clipboard | Universal | Parsed; OSC 52 read denied (good). |
| **Mode 2026** synchronized output | Flicker-free redraws | WT 1.24 [V]; most others [U]; Claude Code uses it | Ensure frames aren't split mid-update. |
| **Mode/CSI 2031** | Dark/light theme notifications | tmux 3.6, Zellij 0.44.2 [V] | Forward/answer for inner apps. |
| **Kitty keyboard protocol** | Unambiguous keys (Shift+Enter) | kitty, Ghostty, WezTerm, foot, WT 1.25 (GA 2026-11-11) [V] | Implemented (M1). |
| **Kitty graphics / sixel / iTerm2 images** | Inline images | kitty, Ghostty, WezTerm, Contour, iTerm2; **tmux master (3.9, unreleased)** [V 2026-12-16] | Backlog passthrough. |

No ratified OSC registry exists yet (the freedesktop terminal-wg issue is open [S]). OSC 7501 is the first agent-specific proposal with real momentum; iTerm2's 21337 competes.

**ACP [V 2026-12-16, https://agentclientprotocol.com/updates]:** **v2 moved Draft to Preview on 2026-11-20** (background work, subagents in the baseline, replay and retry rules; v2 removes the file-system, terminal and session-mode Client APIs); the stable v2 date is not stated. Stabilised since 11-11: subagent sessions, plan operations (11-20), a speed config category (11-26), client-set session titles `session/set_title` (12-09), auth status (12-07), `session/options` (12-15). The registry's first release was 2026-03-09. cmux, Devin Desktop, Zed, JetBrains Air and Intelligent Terminal all host ACP agents. The older "alpha.15 on 11-10" is superseded (segment G, G17, has the schema numbers).

#### C19. Microsoft Intelligent Terminal *(added 2026-12-16)*
- **URL:** https://github.com/microsoft/intelligent-terminal · https://devblogs.microsoft.com/commandline/category/intelligent-terminal/ · **Class:** agent-native terminal, a fork of Windows Terminal · MIT · Microsoft Store and WinGet
- **Maturity [V 2026-12-16]:** 2,375★, pushed 2026-12-16; announced 2026-06-02 (0.1); 0.1.1 (06-17) bash and slash commands; 0.2 (08-10) local models, a per-tab agent, WSL; 0.2.2572 (09-14); **0.3 (2026-11-04): a sidebar managing tabs and agents, including recent agent sessions and agents running in other windows, global search, an agent filter**. **OSC 7501 support and the later "keep waiting-for-input and error indicators accurate" fix are dated differently by two sources [U for the exact dates]:** GitHub release tags read v0.3.3213 (2026-11-19, "Agent Status in the sidebar") and v0.3.3301 (2026-12-01); the devblog category page reads 0.3.33 (2026-12-02). Either way it has been consuming OSC 7501 since November–early December.
- **What it is:** Windows Terminal with an Agent Pane and a sidebar of agent sessions; OpenCode is in the built-in lineup; agents may run inside WSL; supported agents can be auto-approved; agents' native slash commands are exposed; a headless mode keeps tabs running after the window closes; session restoration; native profiles for custom agents; autofix.
- **Special:** the first big-vendor terminal to treat agent sessions as first-class sidebar items and to consume OSC 7501; Microsoft backing; Windows 10 support. It is the terminal a WSL user is likeliest to have.
- **Gaps (positive):** an agent sidebar with cross-window sessions; an OSC 7501 receiver on Windows. ptyro dropped native Windows on 2026-11-18, so WSL users now have a native-agent terminal option beside it.
- **Weaknesses vs ptyro:** Windows only; no worktree mention in the posts; no daemon-owned PTYs documented (the headless host may persist tabs, unverified); experimental; no cross-machine, profiles or phone.
- **Ideas:** a WSL user already in Intelligent Terminal sees ptyro-hosted agents' status for free if ptyro re-emits one aggregate OSC 7501 record outward (R-STA-07, R-WIN-07).

---

### D. Cloud / async / background agents

> **Headline (2026-10-20):** cloud agents now commonly run the *whole* loop — task from an issue
> tracker or chat, isolated environment, PR, and then **PR comments and CI failures routed back to
> the agent automatically** (Claude Auto-fix, Jules CI Fixer, Amp "PR comment follow-ups", Cursor
> `@cursor` on PRs). ptyro has no post-PR loop planned; it is the biggest workflow gap in this
> segment. **Hybrid local/cloud** is the 2026 shape: your machine as a "runner" (Amp), Claude Remote
> Control server mode with `--spawn worktree`, Cursor Self-Hosted Machines.
>
> **Update (2026-12-16):** the segment is consolidating, and cloud-only products from big vendors
> have closed within a year: **Jules winds down 2026-12-31** (D3), Conductor Cloud shut on
> 2026-11-20 (B1), Cursor is now owned by SpaceX and renamed Grok Build (D5), Ona's acquisition by
> OpenAI has no closing announcement (D9). Vendors keep adding hybrid shapes (Amp orbs and a Threads
> HTTP API, Antigravity Remote Agents, Copilot's cloud sandbox session type). ptyro's local
> ownership of sessions and its export story are the counterweight; use dated, sourced rows because
> these products are moving targets.

#### D1. OpenAI Codex (cloud, web, CLI, integrations)
- **URL:** https://chatgpt.com/codex · https://learn.chatgpt.com/docs/cloud
- **Class:** first-party cloud agent · proprietary, ChatGPT plans (tier details [U])
- **Maturity:** reusable cloud *environments* with internet allowlists, secrets, OIDC [V]; Linear (assign or mention → cloud task) [V]; Slack [V]. DevDay Oct 2026: closed-laptop cloud sessions, CLI `/agents` view with colour-coded running/waiting/complete/interrupted, `/fork`, Code Review as a GitHub/GitLab reviewer, scheduled security scans that open fix PRs [S]. Best-of-N `--attempts 1–4` [U] (documented under `codex cloud` as Experimental per the 2026-11-11 read; not re-opened 2026-12-16, and whether it applies to cloud exec stays [U]). No new December facts found in primary sources (not verified 2026-12-16).
- **Special:** one account across CLI, desktop, web, mobile, Slack, Linear; environments as a first-class reusable object; "request Codex as reviewer".
- **Gaps:** issue-tracker triggers (ptyro: backlog); closed-laptop execution (backlog: cloud/SSH hosts); reviewer-request-triggered review; scheduled scans → PRs.
- **Weaknesses vs ptyro:** OpenAI-only; no local multiplexer; `/agents` covers Codex only.
- **Ideas:** named, versioned **environment objects** (setup, network allowlist, secrets) extending profiles; add **`interrupted`** as a distinct status; review on `ptyro-review` PR label (R-GIT-04).

#### D2. Claude Code cloud sessions, Projects, Routines, Auto-fix (Anthropic)
- **URL:** https://code.claude.com/docs/en/claude-code-on-the-web
- **Class:** first-party cloud agent · in Pro/Max/Team/Enterprise usage, no VM charge [V]
- **Maturity [V]:** `claude --cloud "task"`; `claude -p "msg" --cloud <id> --output-format json` queues a follow-up into a running cloud session from anywhere; `--teleport` / `/teleport` / `/tasks` pull a cloud session plus branch into the terminal; repos without a GitHub remote are bundled and uploaded (credential-named files skipped); self-hosted environments; diff view with inline comments to Claude; **Auto-fix** subscribes to PR CI failures and review comments, pushes fixes, asks when a comment is ambiguous; "Projects" coordinate many cloud sessions; Routines (scheduled or GitHub-event runs); Ultrareview.
- **Update [V 2026-12-16]** (changelog 2.1.337–2.1.348): Remote Control from Code mode (2.1.339), cloud "run in background" skills (2.1.337), subagent auto-resume after a cloud restart (2.1.341), an Owner setting to turn off personal cloud environments on Team and Enterprise (2.1.347), `/memory` in cloud sessions (2.1.348).
- **Special:** moving work between surfaces (terminal → cloud → terminal → phone); GitHub credentials never enter the VM (proxy attaches them); Auto-fix replies on review threads as Claude.
- **Gaps:** **post-PR auto-fix loop** (M6 has PR + checks, no follow-up loop); teleport; fire-and-forget follow-ups from scripts; scheduled/event runs; coordinator over many sessions.
- **Weaknesses:** Claude-only, GitHub-centric; no API-key/Bedrock/Vertex/ZDR; environments expire and lose background work; not a real terminal.
- **Ideas:** `ptyro send … --json` to any session without attaching (already planned M5 — keep it remote-capable); `ptyro watch-pr` (R-GIT-01); session-id marker in PR bodies so `ptyro pr open <url>` finds the session ("teleport by PR", R-GIT-03); skip credential-pattern files when copying worktrees to remote hosts.

#### D3. Google Jules — **shutting down 2026-12-31**
- **URL:** https://jules.google · proprietary, Google AI Pro/Ultra; quotas 15/100/300 per day [S]
- **Shutdown [V 2026-12-16, https://jules.google/docs/changelog, "Jules Turndown", 2026-10-29]:** Jules **winds down on 2026-12-31**; sessions had to be finished by 2026-11-11 and it went **read-only after 2026-11-11**; export (settings, env vars, scheduled tasks, repos, memories, setup scripts, all sessions with plans and patches) with `npm i -g @google/jules && jules login`; code, branches and PRs stay in GitHub; the replacement is **Google Antigravity** and the Antigravity CLI (the page names Antigravity as where Google is unifying agentic coding rather than a direct successor). It is the only entry after 2026-10-01 on that page. A TechRadar date of "November 11, 2027" is wrong or misread (secondary, contradicted by the primary). **Lesson:** a cloud-only async agent from a big vendor closed within a year of GA; ptyro's local ownership of sessions and its export story are worth one line in positioning. The rest of this entry is history.
- **Maturity [V changelog]:** **CI Fixer** for Jules' own PRs and selectable commit authorship (Jules / you / co-authored) (2026-02-19); MCP (2026-02-02); "Planning Critic" reviewing auto-approved plans, repoless REST sessions, editable scheduled tasks (2026-01-26). "Jules V2 / Project Jitro" [U].
- **Special:** plan-first async with a critic pass; commit authorship as a setting; scheduled tasks.
- **Gaps:** scheduled/recurring tasks (not on ptyro roadmap); CI fixer loop; plan-review gate before autonomous execution.
- **Weaknesses:** Gemini-only, cloud VM only, GitHub only.
- **Ideas:** per-profile **commit attribution policy** (R-PRF-02); `ptyro schedule "<cron>" <task>` (R-RUN-02); "plan gate" — start in plan mode, approve before execute (R-ORC-06).

#### D4. GitHub Copilot cloud agent + Agent HQ
- **URL:** https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-coding-agent
- **Maturity [V]:** renamed "Copilot cloud agent"; start from agents panel, chat, issues & PRs, MS Teams, Slack, security campaigns; environments via `copilot-setup-steps.yml`; Automations in the repo's Agents tab; one repo / branch / PR per task; **59-minute hard timeout (applies only to GitHub Actions-based sessions, per the docs read 2026-12-16; see the update below)**; Claude and Codex as agents inside Copilot (Feb 2026) with Local/Cloud/Background session types; GA June 2026.
- **Special:** "assign the issue to Copilot" is the default trigger; enterprise governance (designated branches, firewalled sandbox); multi-vendor control plane; GitHub Mobile.
- **Gaps:** issue assignment as trigger; org governance & audit; mobile via an app users already have.
- **Weaknesses:** GitHub-only; time cap; no local terminal; your own Claude subscription doesn't apply.
- **Ideas:** `ptyro issue start <url>` (R-GIT-02); honour **repo-native bootstrap files** (`copilot-setup-steps.yml`, `.cursor/environment.json`, Claude setup scripts) as worktree setup hooks (R-WT-03); per-session wall-clock budget.
- **Update [V 2026-11-11]: "a new, connected Copilot cloud experience"**, rolling out from 2026-10-28 on paid plans (https://github.blog/changelog/2026-10-28-work-from-anywhere-with-a-new-connected-copilot-cloud-experience/). One session list on github.com, GitHub Mobile, the CLI, the Copilot app, VS Code, Slack and Teams; a task started on one surface continues on any other. Every session runs by default in a **cloud sandbox** that snapshots at shutdown and resumes later; the compute draws on one dollar-based Actions entitlement, billed from November 2026. A **local device registers through Mission Control as an environment** (from the CLI or VS Code; `copilot --host-environment` for your own computer or VM; this entry said `--environment-host` until 2026-12-16, and the Copilot CLI changelog 1.0.127 and 1.0.128 spell it `--host-environment` [V]), after which GitHub Mobile starts and steers sessions on it (E10). Also in the changelog: `@GitHub` in Slack and Teams went GA (11-06); the usage metrics API reports code-review detail and an "addressed rate" (11-05); the impact dashboard adds VS Code agent usage (11-06); Copilot is offered inside JetBrains Air (11-03) and Xcode (11-04). No GitHub Universe 2026 announcement about Agent HQ was found [U].
- **Update [V 2026-12-16]** (https://docs.github.com/en/copilot/concepts/agents/coding-agent/about-coding-agent): the doc is now titled around "Copilot in the cloud". The **59-minute hard limit applies to GitHub Actions-based sessions only**; the **cloud sandbox session type is not time-capped in the docs, can be shared, resumed across clients and span several repositories in one org, honours firewall allowlists, but has no custom compute or self-hosted runners**. Session kinds: chat, agentic work, code review, **Agent Merge**, Automations and **GitHub Agentic Workflows** (Markdown tasks as Actions); compute comes from one monthly GitHub allowance separate from AI credits. The term "mission control" did not appear on that page. Copilot CLI 1.0.128 (2026-12-16): remote CLI sessions follow the host's approval and plugin policies, not the local machine's; 1.0.126 (12-14) adds "Copilot Fusion" (revises a response using earlier tool results; avoids a second worker for the same task), what it is beyond that is unknown [U].
- **Gaps (2026-11-11):** one session list across seven surfaces with handoff in both directions; a snapshotting sandbox as the default place to run; a phone app the user already has, steering their own machine.

#### D5. Cursor Cloud Agents (now Grok Build; see B13)
- **URL:** https://cursor.com/docs/cloud-agent · **2026-12-16 [V cursor.com banner, changelog 2026-12-07]:** the product is being renamed **Grok Build** (SpaceX owns Cursor since 2026-08-14; app renamed 2026-11-30; `@Build` replaces `@cursor` in Slack, GitHub, Linear and Jira from 2026-12-07). **Multiplayer Agents Everywhere you Work (2026-12-07):** cloud agents shared by default, teammates join via `@Build` in Slack or Teams or `@cursor` on PRs, **team-owned service accounts** so personal secrets and files do not ride on the cloud VM, agents act with the steering teammate's auth and billing, approvals go privately to that person. The cursor.com changelog shows no other entry in the 11-12 to 12-16 window (the page may be partial). · paid plan, API pricing, spend limit set on first use [V]
- **Maturity [V]:** launch from iOS, web (Android PWA), desktop, Slack/Linear, **`@cursor` on GitHub/Bitbucket PRs and issues**, API; environments via agent-led setup, snapshot, or Dockerfile in `.cursor/environment.json`; Tailscale private networking; **multi-repo environments**; computer use with screenshot/video/log **artifacts** and remote-desktop takeover; cloud-run `.cursor/hooks.json`; Self-Hosted Machines. "Projects" coordinator (2026-09) [S].
- **Gaps:** verification artifacts attached to PRs; multi-repo tasks (ptyro: M11); shipping PWA; per-run spend limit (ptyro: backlog meter only).
- **Weaknesses:** Cursor's own agent; no multiplexer; teammates read-only by default.
- **Ideas:** per-session/profile **spend cap** with pause + notify (R-USE-02); per-worktree `artifacts/` folder that M6 attaches to PR bodies (R-GIT-05).

#### D6. Devin (Cognition) + Windsurf / "Devin Desktop"
- **URL:** https://devin.ai · https://docs.devin.ai · pricing [U]
- **Maturity:** web app with embedded IDE, shell, browser [V]; Slack & MS Teams [V]; **Devin CLI `/handoff`** sends a local task to cloud Devin [V]; Linear/Jira [V]; Windsurf 2.0 "Agent Command Center", rebrand to Devin Desktop (2026-06) [S]. **[V 2026-12-16, https://docs.devin.ai/release-notes/overview, partial page]:** Nov 12 to Dec 14: Slack improvements (images, tables, charts 11-17; `/ask-devin` deprecated for `@Devin !ask` 12-14), schedules and reminders, **organisation usage limits deprecated into budgets (12-14)**; no CLI, handoff or desktop headline entries. Cognition acquired Zellic on 2026-12-16, its second security acquisition in two months [S, TechCrunch].
- **Gaps:** handoff of a running local session to remote execution; Teams & Jira triggers.
- **Ideas:** `ptyro handoff <session> --host <ssh>` — commit/stash, push, recreate worktree remotely, resume conversation, keep session id stable (R-REM-05).

#### D7. Factory (Droids)
- **URL:** https://factory.ai · https://docs.factory.com
- **Funding [S 2026-12-16]:** a $200M raise announced 2026-09-15 at a $5B valuation (SiliconANGLE via search; Sacra says total above $400M); a $150M Series C on 2026-04-16; a partner network (Wipro and others) 2026-08. No November–December product news found.
- **Maturity [V]:** Droid CLI, desktop, web, mobile; cloud session sync; **"Droid Computers"** (persistent, API-addressable remote machines); headless `droid exec`; "Software Factory" automations (triage, review, QA, docs, incidents); "Missions"; analytics API.
- **Gaps:** persistent remote machines as targets; analytics API.
- **Ideas:** `ptyro stats --json` — time blocked vs working, sessions per agent/project, PRs opened/merged (R-OBS-02).

#### D8. Amp (Amp Inc., spun out of Sourcegraph)
- **URL:** https://ampcode.com/news
- **Pricing [V]:** free with your own compute + model keys (2026-09-13); Claude Pro/Max usable (2026-10-10); ChatGPT linkable.
- **Maturity [V, dated news]:** **orbs** (remote VMs, 2026-06-30), event-driven orbs; **agents schedule their own wake-ups** (07-21); agent-to-agent messaging and file exchange across threads (07-17); **runners** — one runner many repos (09-17), **creates worktrees from the composer** (09-22), **shared runners `--share`** (09-24); iOS + macOS apps (08-28); multiplayer threads; **PR comment follow-ups** (10-12); **assign Linear issues to Amp** (10-19).
- **Special:** most complete hybrid — your machine as a runner that teammates and your phone dispatch work to.
- **Gaps:** shared/team runner; self-scheduled wake-ups; inter-agent messaging (ptyro: M7.7); shipping mobile; PR/Linear triggers; live-preview "portals".
- **Weaknesses:** Amp's own harness; closed; no raw terminal multiplexing.
- **Ideas:** agent-callable **`ptyro wake --in 30m --session X "check CI"`** (R-RUN-02); port **portals** via the M9 relay (R-REM-06; `ptyro-pty/src/ports.rs` exists); later, a shared daemon with per-user auth.
- **Update [V 2026-11-11]** (https://ampcode.com/news, 17 posts since 2026-10-12): **self-hosted orbs** on your own infrastructure (10-22), addable without an admin (10-28); **macOS satellites**, an orb that starts a Mac to build and run iOS and Mac apps (10-29); Amp on **Android** (10-27); **Artifacts**, thread-owned documents edited by you, teammates and the agent (11-02); **service accounts**, threads that belong to the team (11-03); GitLab, hosted or self-hosted (11-05); **Spaces**, "a higher-level way to work with many agents and teammates together" (11-06); "Close the Loop", select an element on your site and have Amp change it (11-06); **portals on your own runner** (11-09); **Boxes**, always-on computers for what you build (11-10); the runner's macOS desktop viewable remotely (10-16); "Puck" usable from other agents over MCP (10-13).
- **Update [V 2026-12-16]** (https://ampcode.com/news): 11-12 a model selector replaces Dial; 11-17 **Amp for Windows** (desktop app); 11-21 "Puck in the Car" (hands-free); **12-02 Amp on Apple Watch** and a **Threads HTTP API** (create threads, read replies, send follow-ups over HTTP); **12-03 hot-swappable orbs** (temporary, swappable, for security) and web use in orbs; 12-10 a Honeycomb note (agents moved to the cloud, "rethinking human review and local development"). A public HTTP API for threads is what ptyro's remote protocol aims to be (R-REM-07).
- **Gaps (2026-11-11):** portals to a local machine now ship (R-REM-06 is no longer ahead of anyone); team-owned sessions; a coordinating layer above threads.

#### D9. Ona (formerly Gitpod) — "joining OpenAI"
- **URL:** https://ona.com · enterprise · announced joining OpenAI 2026-06-11 [V]; close status [U] (a mid-August secondary source says still pending regulatory approval; no closing announcement found by 2026-12-16)
- **What it is:** background agents task → PR; Automations triggered by PRs, schedules, webhooks; runs in customer VPC with kernel-level policy, audit trails, scoped credentials.
- **Gaps:** sandboxed sessions (backlog); webhook triggers; audit trail.
- **Ideas:** daemon **audit log** `ptyro log --json` of every approval/permission decision (R-SEC-02); `POST /tasks` webhook on the M9 server.

#### D10. OpenHands — Cloud, Agent Canvas, SDK
- **URL:** https://openhands.dev · MIT core, **91.4k★**, pushed 2026-10-20 [V]; **[V 2026-12-16]:** the repo is now `OpenHands/OpenHands` (renamed from All-Hands-AI), **95,682★**, v1.54.0 (2026-12-12); the `agent-canvas` repo was archived by its owner on 2026-07-27 with Agent Canvas moved into the main repo [S]; funding $18.8M Series A (Madrona) dated 2025-11-18, not 2026 [S]
- **Maturity [V]:** Agent Canvas (browser control centre; local, self-host, cloud); CLI in maintenance mode; Software Agent SDK; Agent Server (REST + WebSocket); Sandbox Server; **Automation Server** (cron & events); legacy Docker GUI deprecated.
- **Gaps:** automation server; documented REST+WS agent server.
- **Ideas:** publish the M9 WebSocket protocol as a **stable, versioned API with small TS/Python clients** (R-REM-07).

#### D11. Claude Code Projects (Anthropic) *(added 2026-11-11)*
- **URL:** https://code.claude.com/docs/en/claude-projects · **Class:** first-party cloud coordinator over many sessions · proprietary, public beta on **Pro, Max, Ultra, Team and Enterprise** [V 2026-12-16] (this line said "not offered on Team or Enterprise plans yet" on 2026-11-11, which is no longer true)
- **Maturity [V 2026-11-11]:** public beta, rolling out gradually, with a waitlist; listed in the docs as the fifth way to run Claude in parallel. **[V 2026-12-16, https://code.claude.com/docs/en/claude-projects]:** "public beta on Pro, Max, Ultra, Team, and Enterprise"; Pro, Max and Ultra are still a gradual rollout with a waitlist; Team and Enterprise need an Owner to turn it on; Enterprise Standard and Chat seats reach it at claude.ai (no Code tab). A secondary source reports Team default-on from 2026-12-09 unless the Owner disables it, Enterprise opt-in, and threads cloud-only with no local files [S, not read from the vendor].
- **What it is:** one ongoing conversation at claude.ai/code or in the desktop app's Code tab. You describe work and Claude starts a **thread** per task: a separate session with its own context, usually a cloud session on its own branch that opens a pull request. Every thread starts from the **project instructions** (up to 16,000 characters) and reads **project memory** (files Claude writes itself, indexed by a `MEMORY.md`). An **Overview** pane groups threads as Waiting on you / Ready for review / Landing / Working / Resolved. A thread can **run on your own computer through Remote Control** when it needs a local database, an emulator or a VPN; that thread gets the instructions but not the memory files.
- **Special:**
  - **Auto-fix is on for every thread's pull request**, whatever the account's setting: it pushes fixes when CI fails, addresses review comments, and reports when checks pass. Cards carry buttons **Resolve conflicts / Fix CI / Address comments / Merge it / Create PR**.
  - "One goal across many repositories": a thread per repository, each with its own pull request, listed together.
  - The conversation never runs out: threads compact themselves and the coordinator works from recent messages, recent threads and memory.
  - Pause stops every thread, the conversation and the schedules at once; archive stops watching pull requests.
  - Honest limits in the docs: a thread cap you state ("run at most two threads at a time") is an instruction "not a hard cap"; cloud threads load each repository's `CLAUDE.md` but **not** its skills, `.mcp.json`, settings, permission rules or hooks; threads run in auto mode and an approval waits inside its thread.
- **Gaps (positive):** a standing coordinator that outlives sessions and remembers corrections; the five-lane Overview with a "Landing" lane; one-click next steps on every card; the same project steering cloud and local threads; work that continues with the laptop closed.
- **Weaknesses vs ptyro:** Claude only, GitHub only; limits are advice, not policy; no contract, shared branch or ordered landing across the repositories (each thread is its own pull request); repository hooks, permissions and MCP servers do not apply in cloud threads; local threads stop when the computer sleeps; transcripts live on Anthropic's servers.
- **Ideas:** → R-ORC-49 (show a vendor's own orchestrator as rows under the session that hosts it), R-ORC-37 (the "Landing" lane as a real, rehearsed queue), R-UX-45; evidence for R-GIT-01 (the PR loop is now the default, not an option).

#### Dead / pivoted (A)
- **Google Jules** — closing **2026-12-31** (D3). **Conductor Cloud** — shut 2026-11-20 after Meta bought the company (B1). **Vibe Kanban** — company wound down 2026-04-10, releases continue (B5).
- **Terragon Labs** — shut down; `terragon-labs/terragon-oss` last push 2026-02-10 [V; unchanged 2026-12-16, 266★]. It validated "run Claude Code CLIs in the cloud".
- **Sweep** — pivoted to a JetBrains assistant [V]. **Charlie Labs, Replit Agent** — not researched.

---

### E. Remote control & mobile companions for local agents

> **Headline:** crowded and open-source. Baseline in 2026: QR pairing, push for "needs permission"
> and "turn finished", approve/deny from the lock screen, E2E with a self-hostable relay, voice,
> multi-machine. ptyro's M9 matches the baseline; everything here *ships today* while ptyro's is
> planned. ptyro's edge must be **terminal fidelity for any program, vendor-neutrality (API keys,
> gateways, Bedrock), per-workspace identities, and CLI/`--json` parity.**
>
> **Update (2026-12-16):** **T3 Code (E11, 102,732★, MIT)** belongs in the first line: desktop, web and
> native iOS and Android apps over a local server, any ACP agent, Tailscale, LAN and QR pairing, a
> one-button PR flow. Paseo (28.2k★) ships weekly. Both tell the same "your phone approves what the
> desktop agent asks" story with native apps today, so **ptyro's self-hosted phone access is no
> longer unique** (ptyro now has a web app and pairing, so the older line "ptyro's M9 is planned" is
> out of date; its phone path has not been run on a real phone by hand, per the 2026-12-16
> comparison page). What still differs: T3, Paseo, Happy and TaroBird are chat or thread UIs over
> structured protocols, not a terminal for arbitrary programs; none shows per-workspace identity
> profiles; ptyro's CLI/TUI/web parity is checked by CI; and it has a local knowledge base (claims
> phrased as "found none in the docs read"). Star counts of 188k (Orca) and 102k (T3 Code) are far
> above everything else; forks and issue counts look organic, but treat stars as attention only and
> watch for sponsored or incentivised starring [U].
#### E1. Claude Code Remote Control (+ Cowork Dispatch)
- **URL:** https://code.claude.com/docs/en/remote-control · **Pro/Max/Ultra/Team/Enterprise** (Ultra added to this list 2026-12-16 [V]); **no API keys or custom `ANTHROPIC_BASE_URL`** [V]
- **Maturity [V]:** launched 2026-02-25 [S]; `claude remote-control` (server mode), `--remote-control`, `/rc`; `remoteControlAtStartup`; QR code; server flags `--spawn same-dir|worktree|session`, `--capacity N` (default 32), `--permission-mode`, `--continue`/`--session-id`; phone **starts new sessions** on registered machines; diff pane; model/effort control; subagents & workflows visible/stoppable; phone images/files become `@` references; **Trusted Devices** (labelled beta on 2026-11-11; **not labelled beta on 2026-12-16**: "available on Pro, Max, Ultra, Team, and Enterprise plans and is off by default", the user turns on "Require trusted devices") — per-device passkeys (Face ID, Touch ID, Windows Hello), biometric re-prompt after 18 h, a revocable device list at claude.ai/settings/account. Outbound HTTPS only; **transcripts stored on Anthropic servers (not E2E)**.
- **Special:** zero setup for subscribers; worktree-per-remote-session server mode; device-bound auth.
- **Gaps:** ships today; trusted-device model; file/photo upload into a session; remote model switching.
- **Weaknesses:** Claude-only; not E2E; no gateways; not a terminal (other programs invisible); no cross-agent board.
- **Ideas:** **WebAuthn/passkey device enrolment** with biometric step-up for approvals (R-REM-02); phone → file in worktree → referenced in prompt (R-REM-08); `ptyro serve --capacity N --spawn worktree`; interop flag to run Claude sessions with `--remote-control` and detect "taken over elsewhere".
- **Update [V 2026-11-11]:** Remote Control is now also the **transport for Claude's own agent mail between machines** (https://code.claude.com/docs/en/cross-session-messaging): a session connected to it can list and message your cloud sessions and your sessions on other machines, the message travelling "through Anthropic servers"; `isolatePeerMachines: true` demands your approval before any message leaves the machine, even in bypass mode. It is also how a Projects thread runs on your own computer (D11). `claude remote-control` gained `--settings <file>` and sessions keep their starting folder (2.1.321). The interop flag idea above now has an id: R-REM-15.
- **Update [V 2026-12-16]** (https://code.claude.com/docs/en/remote-control; changelog to 2.1.349): `/remote-control <message>` turns it on and sends the message, `/remote-control off` (2.1.347); the diff view and "branch behind base / PR has new commits" appear in Remote Control and cloud sessions (2.1.348); a message box inside a running subagent's panel (2.1.345; needs 2.1.339+); a Fast-mode switch (2.1.345); push notifications are documented ("Mobile push notifications", skipped while you type at the terminal); crashed `--spawn` server sessions are re-served when a device messages them. `--spawn same-dir|worktree` (`w` toggles it in the server terminal, saved per project), `--capacity` default 32, `--continue`, `--session-id`, `--create-session-in-dir` all re-confirmed. Still true: transcripts and traffic pass through Anthropic; Claude only; API keys unsupported.

#### E2. Happy (slopus/happy)
- **URL:** https://github.com/slopus/happy · MIT · **24.2k★**, pushed 2026-10-19 [V]; **[V 2026-12-16]: 25,095★**, pushed 2026-12-16, **`cli-1.2.8` (2026-12-07)** (the "`cli-1.2.5` on 2026-09-22" in the 2026-11-11 line is stale)
- **Update [V 2026-12-16]** (README and https://happy.engineering/mobile-app/): now an "open-source harness" with a mobile app, not just a wrapper. Claude, Codex and **Grok** use your own subscriptions; **Gemini runs through Antigravity**; OpenCode or any ACP agent plugs in as a harness. Sessions can start from the phone, with images, permission answers, model and effort switching, file and git views. E2E: the relay sees that machines and sessions exist, not their contents. "Natively multiplayer": invite another person into a session and either can steer. A desktop app exists. **Voice is the only paid feature** (20 free minutes per 30 days). Commits this week add "Happy Cloud", bots, channels and DMs, a read-only Settings > Devices list and Team Sign-In with WorkOS (blog titles only). The site does not plainly state self-hosting; it mentions a "Bring your team" team-server guide [U]. **Gaps (positive):** bots, channels and DMs and Happy Cloud suggest a hosted multiplayer layer; delegation to subagents on any model.
- **What it is:** `happy claude` / `happy codex` wrapper (2026-10 description; see the update above); iOS, Android, desktop apps; E2E (relay stores encrypted blobs); self-hostable `happy-server`; team server and **multiplayer sessions**; push for permission/errors, voice, QR [S]; switches local ↔ remote by restarting the session.
- **Gaps:** shipping apps; multiplayer steering; team server.
- **Weaknesses:** mode switch restarts the session (no real PTY multiplexing); Node; weak worktree model.
- **Ideas:** mirror the "server sees ciphertext + routing only" model; one-command self-host relay (`ptyro relay install`); read-only vs steer roles on attach (R-REM-09).

#### E3. Happier (happier.dev)
- **URL:** https://happier.dev · MIT, free [V site]; relation to Happy [U]; repo not located (still not located and the site not re-fetched on 2026-12-16)
- **What it is [V]:** **13 agents** plus **custom ACP backends**, per-machine CLI detection; E2E; push for turn finished / permission / question with a "Needs attention" group; **four permission modes** (Default / Read-only / Safe YOLO / YOLO) switchable mid-session; `happier setup` (relay, machine registration, service, QR); self-host relay; **multi-machine with session moves**; worktree per session; **voice approvals**.
- **Gaps:** generic ACP backend; cross-agent permission presets switchable from the phone; session migration; voice.
- **Ideas:** generic ACP agent profile (R-ACP-01); **cross-agent permission-mode abstraction** mapped to each agent's flags (R-SEC-03); "Needs attention" inbox sorted by time blocked.

#### E4. Paseo (getpaseo/paseo) — nearest architectural twin
- **URL:** https://github.com/getpaseo/paseo · Apache-2.0 per README and per the LICENSE file [V 2026-12-16] (the GitHub API shows NOASSERTION only because the file has a preamble; one researcher read the LICENSE header as "portions licensed as follows", so treat as Apache-2.0 with a mixed header [U]) · **21.5k★**, pushed 2026-10-20 [V]
- **What it is [V]:** **local daemon**; clients on Electron desktop, iOS, Android, web, and **CLI** (`paseo run/ls/attach/send`, `--host` for remote daemons); TS SDK `@getpaseo/client`; agents Claude Code, Codex, Copilot, OpenCode, Pi, Antigravity, Muse Code; optional E2E relay (Elixir) or TCP/Tailscale; worktree per agent; split terminals, editor, diffs, PRs, built-in browser; voice; plugins that can answer permission requests; no telemetry.
- **Gaps:** ships mobile/desktop; third-party SDK; permission-answering plugins; `--host` targeting.
- **Weaknesses:** Electron/TS; terminal fidelity likely lower [U]; no per-workspace identity profiles found.
- **Ideas:** **`ptyro --host <target>` for every verb** (R-REM-01); **permission-policy hook** (stdin JSON → allow/deny/ask) before a human is asked (R-SEC-03); README positioning vs Paseo.
- **Update [V 2026-11-11]:** 23,812★; v0.15.4 (2026-11-10), v0.16.0-beta.1 the same day (https://github.com/getpaseo/paseo/releases). **v0.15.0 (11-03): terminal programs keep running across daemon restarts**, with an opt-in setting that resumes interrupted agents; mobile terminals render natively with 10,000 lines of history; worktree setup copies ignored files chosen by `.worktreeinclude`; large daemon responses are split across relay frames. v0.15.2: first-run setup covers providers, projects, "agent orchestration" and the phone app, and suggests projects from folders where you already ran Claude Code, Codex, OpenCode or Pi. v0.16.0-beta.1: an agent's running background tasks shown above the composer with Stop buttons (Claude Code, Codex, OpenCode v2); **background agents** that open no tab and send no notifications; plugins that add sidebar views. The twin is closing the survival gap that was ptyro's clearest edge over it.
- **Update [V 2026-12-16]:** **28,233★** (3,514 forks), **v0.21.5 (2026-12-15)**, daily releases. New since v0.16: **scheduled agents** (a scheduler reads schedule files); Docker installs of the MCP server; agents can create Pi and cross-provider agents through Paseo MCP tools (v0.20.2); **usage balances pinned in the sidebar** (Claude extra usage, Codex credits, OpenRouter spend); MCP server and tool name on approval cards; Antigravity as an ACP provider; a **plugin system with UI extension points** (screens, sidebar items, slash commands, composer pills); a finish-notification loop fix (v0.19.3: two agents waiting on each other kept waking each other); the README advertises "agents, editor, terminals, diffs, pull requests, and a browser in one window" with the mobile app "the full app, native". **Weaknesses vs ptyro:** unchanged (TS/Electron); the twin ships weekly while ptyro is 0.0.x software (a personal project in daily use by its author, under heavy active development).

#### E5. CloudCLI / Claude Code UI (siteboon/claudecodeui)
- **URL:** https://github.com/siteboon/claudecodeui · **AGPL-3.0** · 14.2k★ [V]; hosted from €7/month; **[V 2026-12-16]:** 15,032★, v1.37.13 (2026-12-10), pushed 2026-12-16
- **What it is:** web UI for Claude Code, Cursor CLI, Codex (OpenCode); file tree + editing; git UI; shell; MCP config synced with `~/.claude`; **auto-discovers existing `~/.claude` sessions**; plugins.
- **Ideas:** **`ptyro adopt`** — scan `~/.claude/projects` / Codex history and resume a session started outside ptyro as a managed session (R-AGT-03).

#### E6. VibeTunnel (amantus-ai/vibetunnel)
- **URL:** https://github.com/amantus-ai/vibetunnel · MIT · 4.7k★, last push 2026-08-05 (slowing; **dormant on 2026-12-16**: 4,710★, no releases via the API) [V]
- **What it is:** macOS menu-bar app + Node server + xterm.js front end; `vt` wraps any command into a browser terminal; ngrok/Tailscale.
- **Ideas:** the PWA should offer a **true xterm.js view of the daemon PTY** (fed by ptyro's own frame diffs) next to the agent-card view — fidelity no chat companion has (R-REM-03); `ptyro serve --tailscale` as the zero-relay step.

#### E7. CC Pocket (K9i-0/ccpocket)
- **URL:** https://github.com/K9i-0/ccpocket · MIT · 1.1k★, created 2026-02-06 [V]; **[V 2026-12-16]:** 1,136★, pushed 2026-12-16, android v1.237.0 (2026-12-16): a very active release train
- **What it is:** mobile chat client ↔ Bridge Server (launchd/systemd); Claude + Codex; approvals; worktrees; pairing via **QR, mDNS discovery**, saved hosts, `ws://`/`wss://`.
- **Ideas:** **LAN pairing via mDNS + QR** carrying a one-time secret and the daemon key fingerprint — no account, no relay — as the first M9 step (R-REM-02).

#### E8. Omnara (pivoted to managed-agent platform)
- **URL:** https://github.com/omnara-ai/omnara · Apache-2.0 · 2.9k★ [V]; **[V 2026-12-16]:** 3,498★, pushed 2026-12-16, releases tagged `cluster-v0.2.x` (latest 2026-12-16)
- **Now:** "the open-source managed agent platform ... alternative to Claude Managed Agents and OpenAI's Agents API" (README headline 2026-12-16; npm `@omnara/sdk`); self-hostable; `omnarad` outbound-only daemon; sandboxes from 9 providers; **approvals in Slack/Discord threads**; cron. The old mobile product: an App Store listing "Omnara: Claude & Codex Mobile" still exists (closed source per a search result [S]); the repo no longer shows it.
- **Ideas:** **notification-sink abstraction** — ntfy, Pushover, Slack/Discord webhooks, Telegram, later Web Push — with **signed approve/deny callback links**; can ship long before the PWA (R-NOT-01). (See also *claude-push*: PermissionRequest hook + ntfy.sh Allow/Deny [S].)

#### E9. Codex `remote-control` (OpenAI) *(added 2026-11-11)*
- **URL:** https://learn.chatgpt.com/docs/developer-commands?surface=cli · **Class:** first-party remote control of a local agent · proprietary service around an Apache-2.0 CLI
- **Maturity [V 2026-11-11]:** labelled *Experimental* in the command reference; Codex CLI 0.167.1. **[V 2026-12-16]:** still **Experimental** ("Runs or manages remote control for the local app-server, or creates a short-lived pairing code"); `codex app-server` Experimental; `codex agents` Stable; Codex rust-v0.178.0 (2026-12-15; 138,792★). The 0.178 notes say "New chats" and "Cloud chats": OpenAI now says **chat** where this document says thread or session. Windows users can open Cloud chats through the experimental `/agents` integration; 0.176.0 added searching and restoring archived chats from the Agents overview.
- **What it is:** `codex remote-control start` starts the local app-server daemon with remote control enabled, `stop` stops it, and `pair` "creates a short-lived manual pairing code". It runs "through the managed background server when eligible, with a foreground fallback". The same daemon serves `codex agents`, the command center, and `--remote ws://…|wss://…|unix://…` with `--remote-auth-token-env`; `codex app-server` has `--ws-auth capability-token|signed-bearer-token` with token-file, issuer, audience and clock-skew flags.
- **Special:** one background server per user behind the TUI, the command center and the remote clients; signed bearer tokens as a documented option for the WebSocket.
- **Gaps (positive):** ships in the agent itself; a documented token scheme for a remote app-server.
- **Weaknesses vs ptyro:** Codex only; experimental; what the phone side shows was not read [U].
- **Ideas:** → R-REM-15, R-AGT-10.

#### E10. GitHub Mobile and Mission Control over a registered local device *(added 2026-11-11)*
- **URL:** https://github.blog/changelog/2026-10-28-work-from-anywhere-with-a-new-connected-copilot-cloud-experience/ · **Class:** first-party remote control of local and cloud sessions · proprietary, paid Copilot plans
- **Maturity [V 2026-11-11]:** rollout began 2026-10-28; remote control of Copilot CLI sessions from mobile, web and VS Code is documented by GitHub (`/remote on`; docs.github.com steer-remotely); the earlier note of a GA date of 2026-05-18 could not be found in the changelog, so the status label is [U]. **[V 2026-12-16]:** Copilot CLI 1.0.127 (2026-12-15) "Restarting `copilot --host-environment` keeps projects added by connected clients"; 1.0.128 (2026-12-16) "Remote CLI sessions follow the host's approval and plugin policies instead of applying policies from your local machine"; github/copilot-cli 11,582★.
- **What it is:** register a local device "through GitHub Mission Control as an environment" from the Copilot CLI or VS Code (`--host-environment` for a computer or VM of your own; spelled `--environment-host` here until 2026-12-16, but the Copilot CLI changelog entries 1.0.127 and 1.0.128 use `--host-environment` [V]); then start and steer its sessions from GitHub Mobile on iOS or Android, by text, voice, or an attached image or file. Cloud and local sessions share one list.
- **Special:** the phone app is one most developers already have; a session can be started from any pull request, issue or repository.
- **Gaps (positive):** no pairing step beyond signing in; a machine is a named *environment* you choose when starting work, the same way you choose a cloud sandbox.
- **Weaknesses vs ptyro:** Copilot sessions only; GitHub's servers in the path; not a terminal.
- **Ideas:** → R-REM-15; "environment" is a better word than "host" for where a session runs (wording only, for MM1).

#### Also seen (2026-11-11) [S, awesome-agent-orchestrators and one web search]
Collie (MIT; self-hosted PWA for agents in herdr, tmux or Zellij, push alerts, tap-to-reply buttons; its docs warn that anyone with the URL can read panes and run commands) · Sesori (desktop + iOS/Android, relay sees only ciphertext, FSL-1.1) · Reemoat (self-hosted, end-to-end encrypted) · Perch (macOS notch: allow, deny or reply with one key, then jump to the exact tab or pane) · Roamgate (herdr PWA) · Pi Pocket · opencode-manager (VAPID web push) · mobile-opencode-control (ntfy) · Moshi (commercial mobile terminal aimed at agents). Happy: 24,588★, last CLI release `cli-1.2.5` on 2026-09-22 [V, GitHub API; superseded 2026-12-16: 25,095★, `cli-1.2.8` on 2026-12-07, see E2]. A hosted relay for one of these (MuxAgent) is reported to have gone offline, leaving self-hosting as the only route [S] — a point for relays the user can run.

**Status of these on 2026-12-16 [V gh API unless marked]:** Sesori: monorepo 148★ (licence NOASSERTION), relay server Apache-2.0 (E2E relay), auth server separate, pushed 2026-12-16. Reemoat: 38★, **AGPL-3.0**, self-hosted remote control for Claude Code, Codex, OpenCode, Kimi Code, Grok Build and Cursor, with plugin repos and a macOS app, active. Perch: two repos, `mossfinch/perch` 116★ MIT (a notch companion) and `asafofer/perch` 49★ MIT (Claude Code, Codex, OpenCode, pi from the Mac notch). Roamgate: 330★ MIT, pushed 2026-12-16, "a Herdr client for any screen". Moshi: the App Store listing says Mosh protocol, built-in approve/reject/continue shortcuts for Claude Code, on-device Whisper dictation and **Apple Watch Approve/Deny**; the latest dated entry seen was 2.11.2 (15 May) [S]; near-clones with similar names exist (Moshline, Moshpit, MT) [S]. Collie: no repo found by search [U]. MuxAgent's relay outage: not re-checked.

**Also seen (new since 2026-11-11) [V API metadata only unless marked]:** 9remote (decolua/9remote, 315★, Apache-2.0, "Terminal in Your Pocket"), MobileCLI (MIT daemon + iOS app; repo not located [S]), Øphio (ophio.app, Apache-2.0, Android and Linux, no iOS [S]), AnywhereAI (170★, a self-hosted workspace coordinating 30+ agents), Octopus (AIDotNet, 230★, "61 coding agents"), verre (183★, a 14 MB Rust UI for 22 agents), ApexCluster (336★, self-promotional wording). All under 1k★ and unverified beyond descriptions; none is a threat alone, but together they show the phone-companion category keeps splitting. Skipped as noise: mobile-agent-testers (4.8k★, QA agents on phones).

#### E11. T3 Code (pingdotgg/t3code) *(added 2026-12-16; the biggest miss of the earlier sweeps)*
- **URL:** https://github.com/pingdotgg/t3code · https://t3.codes · **Class:** open-source control plane for coding agents, desktop + web + native phone · MIT (README: "fork it under your own branding"; trademark carve-out) · TypeScript
- **Maturity [V 2026-12-16]:** **102,732★**, 17,258 forks, 5,361 open issues, created 2026-02-08, pushed 2026-12-16, v0.1.16 (2026-12-12). The fork and issue counts are consistent with real use, but it cannot be proven that the stars are organic [U].
- **What it is [V README]:** "runs the coding agents on your machine and gives them one fast interface." Agents: Claude Code, Codex, OpenCode, Grok Build, Antigravity, Kiro, Pi, Muse Code, fx, and any ACP agent; your own subscriptions (no resold tokens). Desktop apps for macOS, Windows and Linux (brew, winget, scoop, apt `.deb`, Nix), a `t3` CLI that starts the server and web app (`npx t3@latest`), a hosted web app, and **iOS and Android apps**. "Each thread can work in its own worktree. Review the diff, then commit, push, and open a pull request with one button." Change models mid-thread; "Let Claude hand a task to Codex".
- **Special:** remote access options (docs/user/remote-access.md [V]): LAN (`t3 serve --lan`, a one-time link or QR), **Tailscale** (`t3 serve --tailscale-serve`, needs MagicDNS and HTTPS certificates) and **"T3 Connect"**, an account-linked relay or tunnel (free accounts link three host machines; whether it is E2E is not stated [U]). New devices can be forced through "Require approval for new devices": a 10-minute code approved from an existing device or the CLI; paired sessions unused for 30 days must re-pair. Push alerts and approvals are covered elsewhere: docs/user/mobile-notifications.md says iOS and Android get push alerts, Live Activities and widgets when agents finish, fail or need approval or input (background push needs a T3 Connect account; direct LAN/Tailscale does not push) [V 2026-12-16]. Also documented: `t3 service install` (background service), `t3 thread start/send/show/list --wait --json`, `delegate_task`, per-thread worktrees that keep local changes on cleanup, `t3.json` setup actions, multiple Claude/Codex accounts, Turn-changes diffs and conversation rewind [V]. T3 Tools, Inc. owns the trademarks (README) [V].
- **Gaps (positive):** native iOS, Android and desktop apps; a PR button; any ACP agent; a huge community; the same pairing, QR and Tailscale shape as ptyro's web app. It is the closest product to ptyro's self-hosted phone access.
- **Weaknesses vs ptyro:** a chat or thread UI over structured protocols (it also has integrated host terminals), not a session host for arbitrary programs; no per-workspace identity profiles found; a hosted relay account for the easy path; no knowledge base found [U].
- **Ideas:** device-approval codes ("approve from an existing device") and a 30-day re-pair expiry (R-REM-17); the ACP-agent plugin model (R-ACP-01).

#### E12. TaroBird (cloveric/tarobird) *(added 2026-12-16)*
- **URL:** https://github.com/cloveric/tarobird · **Class:** self-hosted "agentic development environment that works like a chat app" · **AGPL-3.0** · free
- **Maturity [V 2026-12-16]:** 710★, created 2026-11-05, **v1.11.1 (2026-12-16)**, plugin repo `tarobird-plugins`; a near-copy repo exists (swapxss/tarobird, 0★). A DEV post dated 2026-12-13 promotes it; its author may be the project's own promoter [U].
- **What it is [S via that post]:** runs official CLIs (Codex, Claude Code, Kimi Code, DeepSeek Harness, Antigravity, Pi, oh-my-pi) on a local host, each exposed as a **Bot**; clients on macOS, Windows, iPhone, iPad and Android; reach by LAN, Tailscale, Cloudflare Tunnel or **a VPS relay that "only forwards the connection and does not run Bots"**; no AI credits included. E2E and worktrees not mentioned [U].
- **Weaknesses vs ptyro:** a chat metaphor, not a terminal; unclear promotion provenance.

#### E13. Hoprig (allswebtech/hoprig) *(added 2026-12-16)*
- **URL:** https://github.com/allswebtech/hoprig · Apache-2.0 · **Maturity [V 2026-12-16]:** 999★, created 2026-11-14, pushed 2026-12-16.
- **What it is [V description only; details unread [U]]:** "sets up and keeps Claude Code and OpenCode on any computer or server, syncs projects through GitHub, and runs it all from one dashboard."

#### Also seen (B) [S, mostly via an Agentastic comparison updated 2026-10-05]
Agentastic Companion (iPhone + Mac host, E2E, TestFlight) · Nimbalyst Mobile (E2E sync) · Superset Mobile (relay, $20/seat) · Orca desktop companion · SSH + tmux via Blink / Termius / Moshi (the baseline ptyro's remote TUI should beat outright) · Kibitz (fringe) · Conductor (no mobile app found).

---

### F. Multi-agent orchestration products

> **Headline (2026-10-20):** Claude Code now ships natively much of what M7 Levels 1–3 plan — a
> per-user supervisor with background sessions (`claude agents --json`), agent teams with a mailbox
> and dependency-aware task list, cross-session messaging over per-session Unix sockets with
> idle-notify, and scripted "dynamic workflows" with deterministic resume. ptyro's edge is no longer
> "has orchestration"; it is **agent-neutral, owns the PTY, status-aware across vendors, and
> multi-repo (M11)**. No surveyed tool ships M11-style change sets.
>
> **Update (2026-11-11):** it is no longer only Claude. **Codex** has a command center and
> worktrees, **Copilot** has `/fleet` and code-defined workflows that pause for a human, **OpenCode
> 2** has background subagents, and **OpenAI published Symphony**, a spec for turning a tracker
> into isolated autonomous runs (F19–F20, G2, G5). A second new layer sits beside any host:
> coordination services that agents reach over MCP or hooks to claim work, detect collisions and
> hand off (F23, F24, A19). Still nobody ships a contract plus an ordered landing across
> repositories; Claude Projects' "one goal across many repositories" is a pull request per
> repository with no order between them (D11). The synthesis is in §II.6.
>
> **Update (2026-12-16):** the vendors keep absorbing the middle layer (all single-vendor, so the
> cross-vendor pitch survives): Claude Code agent view, worktrees with `.worktreeinclude` and PR
> checkout, cross-machine messaging, **workflow resume** (2.1.345) and Remote Control server mode
> `--spawn worktree`; Codex `agents` (Stable), a documented `--worktree` and an experimental
> `remote-control`; Copilot GA remote control of local sessions. Cross-vendor orchestrators with a
> company behind them keep shipping weekly: **Orchestrator.inc** (15.9k★, v0.16.0), **AWS Labs CAO**
> (v2.6.0), **Paseo** (E4, scheduled agents and a plugin system), **tuios** (a board that runs itself
> from a card to a pull request, A3), **thurbox Fleet** (declarative reconcile, A18), **AoE** (MCP
> agent-to-agent prompts, A5). ptyro removed fan-out, compare, review, recipes and change sets on
> 2026-11-17, so it does not compete on orchestration today; do not claim novelty for it anywhere.
#### F1. Claude Code native multi-agent (subagents, agent view, agent teams, cross-session messaging, dynamic workflows)
- **URL:** https://code.claude.com/docs/en/agents (+ `/agent-teams`, `/agent-view`, `/cross-session-messaging`, `/workflows`)
- **Class:** first-party agent with built-in orchestration · proprietary, in Claude plans
- **Maturity [V 2026-10-20]:** subagents GA; agent view research preview (2026-05-11); agent teams experimental (`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`); cross-session messaging v2.1.224+, on by default; dynamic workflows on paid plans.
- **What it is [V]:**
  - *Agent view:* per-user supervisor; states working / needs input / idle / completed / failed / stopped; `claude --bg`, `claude attach|logs|stop|respawn|rm`; `claude agents --json` (`state`, `waitingFor`). Background sessions move into `.claude/worktrees/` before editing; on finish auto-commit, push, maybe draft PR, never push main. Supervisor restarts crashed sessions, survives auto-update.
  - *Agent teams:* lead + teammates; mailbox = JSON files `~/.claude/teams/{team}/inboxes/{agent}.json`; shared task list with dependencies and file-locked self-claim; plan-approval & shutdown protocol messages; quality-gate hooks `TeammateIdle`, `TaskCreated`, `TaskCompleted` (exit 2 = block with feedback). Limits: one team per session, no nesting, no teammate resume, **no worktree isolation for teammates** (the docs' limits list on 2026-12-16 no longer says this; nothing found either way, so it is [U] today).
  - *Cross-session messaging:* `ListAgents` / `SendMessage` over per-session Unix sockets (`CLAUDE_CODE_MESSAGING_SOCKET` + token); delivered between tool calls or starts a turn when idle; `notify_when_idle` subscriptions (12 h); `crossSessionInbound = accept|hold|refuse`; **a peer message can never approve a permission or change config**; rate/loop throttles.
  - *Dynamic workflows:* JS scripts with `agent()`, `pipeline()`, `parallel()`, `phase()`, JSON-schema structured outputs; deterministic replay for resume (`Date.now()`/`Math.random()` throw); 16 concurrent / 1000 per run; stalled agents auto-restart ≤5×; saved under `.claude/workflows/`. **No mid-run human input.** (**2026-12-16:** failed or stopped workflows can now be **resumed** with `p` in `/workflows`; finished agents do not rerun (2.1.345), so "no deterministic resume beyond replay" is stale; the "no mid-run user input" quote was not re-read.)
  - `/batch`: splits one change across 5–30 worktree subagents.
- **Special:** zero-install, deep semantics (structured mailbox, task DAG, plan approval) and a real security model for agent↔agent messages.
- **Gaps (positive, vs ptyro):** structured per-step outputs + replay-on-resume (M7.4 lacks both); verify/vote idioms; message trust model (M7.7 doesn't specify one); auto commit/push/draft-PR on finish.
- **Weaknesses vs ptyro:** Claude-only workers; no multiplexer (can't watch five live TUIs except via tmux split); no cross-harness best-of-N compare; no multi-repo, merge train, set checkpoints; no human gates mid-workflow.
- **Ideas:** → R-ORC-01, R-ORC-02, R-ORC-05, R-ORC-06, R-ORC-07.
- **Update [V 2026-11-11]** (Claude Code 2.1.322; https://code.claude.com/docs/en/agents, `/workflows`, `/cross-session-messaging`, `/changelog`):
  - *Status:* agent view is still a research preview and agent teams still experimental; workflows are "available on all paid plans, with Anthropic API access, and on Amazon Bedrock, Google Cloud's Agent Platform, and Microsoft Foundry". A fifth way was added: **Projects** (D11).
  - *Workflows, limits as documented:* "No mid-run user input — a run pauses on its own only for agent permission prompts and a usage-limit wait. For sign-off between stages, run each stage as its own workflow"; 16 concurrent agents by default (`CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS`, 1–256); 4,096 items per `parallel()`/`pipeline()`; 1,000 agents per run; a stalled agent restarts at most five times; schema-validated output retried up to five times.
  - *Workflows, new behaviour:* a run that hits the subscription's usage limit **pauses and continues by itself after the reset** (2.1.271+; at most two waits, reset within 24 h, interactive sessions only); an advisory **size guideline** (`small` <5, `medium` <10, `large` <50 agents) and a **"Large workflow" warning** above 25 agents or 1.5 M projected tokens; **`ultracode`** as a keyword or `/effort ultracode` makes Claude plan a workflow for every substantive task; a saved workflow is a `/<name>` command and can ship in a plugin; a per-run approval prompt shows the planned phases; agents in one fan-out share a prompt cache. The idioms the docs teach are *adversarial verification of findings* and *several drafts weighed against each other*.
  - *Cross-session messaging:* reaches other machines and cloud sessions through Remote Control and Anthropic's servers; native Windows since 2.1.234 over a named pipe that requires the token; `@name` mentions (2.1.232); held messages capped at 100; `isolatePeerMachines`; a session in a container and one on the host cannot reach each other; a cloud session cannot reply to another machine. "Structured agent team protocol messages stay within a team": between sessions it is **plain text only**.
  - *MCP:* **MCP task support in the terminal (2.1.319)**: "Tasks move to the background and report results when they finish"; `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND` waits inside the call, `CLAUDE_CODE_DISABLE_MCP_TASKS=1` turns them off.
  - *Still true:* "In every approach the workers are Claude sessions. To involve a different tool, expose it to Claude as an MCP server."
- **Gaps (2026-11-11, vs ptyro):** runs that wait out a usage limit instead of failing; a size guideline and a large-run warning before the tokens are spent; a per-run approval that shows the plan; saved orchestrations as slash commands distributed in plugins; agent mail that crosses machines with no setup.
- **Ideas (2026-11-11):** → R-ORC-45, R-ORC-46, R-ORC-49, R-REM-16; evidence for R-ORC-07 (MCP Tasks now has one coding client).
- **Update [V 2026-12-16]** (Claude Code **2.1.349**; https://code.claude.com/docs/en/agents, `/agent-view`, `/agent-teams`, `/changelog`):
  - *Status:* agent view still **research preview**; agent teams still **experimental, off by default** (`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`); cross-session messaging needs 2.1.224+ (2.1.234+ on native Windows), on by default.
  - *Agent teams:* with teams enabled, a subagent Claude *names* launches as a **teammate** (teams can form unasked; `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=0` turns this off); split-pane display needs tmux or iTerm2 (`teammateMode`, `--teammate-mode`, undocumented in `--help`); task states pending / in progress / completed plus **blocked**; teammate permission prompts bubble to the lead; plan approval auto-approves unless the lead is in plan mode; no per-teammate permission mode at spawn.
  - *Agent view:* the supervisor survives sleep; `Ctrl+T` pins a session; PR labels (`#N`, `!N` for GitLab); `worktree.bgIsolation: "none"`; 2.1.346 fixed "deleting a background session also deleting a worktree another session uses, with its uncommitted changes" (the hazard was real).
  - *Concurrency:* the default cap on simultaneous subagents rose from 20 to **64** (32 with 4 GB RAM or less), `CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS` (2.1.349); separate from the 16-agent workflow default.
  - *MCP event subscriptions* (opt-in beta, Pro, Max and Ultra, 2.1.349) are Claude's answer to the MCP roadmap's "agentic messaging primitives" (F15).
  - *Worktrees page:* `--worktree`/`-w`, `--worktree "#1234"` or a PR/MR URL, `.worktreeinclude`, `worktree.baseRef` fresh|head, `isolation: worktree` on subagents, a periodic sweep that leaves worktrees holding work, `git worktree lock` while an agent runs, `WorktreeCreate`/`WorktreeRemove` hooks for non-git VCS; `/batch` runs without git when a hook exists (2.1.281+). **Channels** (https://code.claude.com/docs/en/channels.md) are linked as a way to push external events such as CI results or chat messages into a session; not read in detail [U].
  - *Still true:* "In every approach the workers are Claude sessions." Releases of this kind in a week make the vendor's own supervisor the baseline a single-vendor user compares ptyro with.

#### F2. Gas Town + Beads (Steve Yegge)
- **URL:** https://github.com/gastownhall/gastown · https://github.com/gastownhall/beads
- **Class:** self-hosted orchestrator (Go, tmux) + git/Dolt-backed issue graph · MIT
- **Maturity:** Gas Town ≈18.4k★, Beads ≈28.0k★ [V 2026-10-20]; Gas Town released ~2026-01-02, built in ~3 weeks, largely AI-generated; author warns novices off [S]. "Wasteland" federation reported [S].
- **What it is [V]:** roles — *Mayor* (coordinator), *Polecats* (workers: persistent identity, ephemeral sessions), *Refinery* (per-rig Bors-style **bisecting batch merge queue**; polecats never push main), *Witness* (stuck-agent detection & recovery), *Deacon* (cross-rig patrol). *Convoys* bundle beads; *Formulas* (TOML templates) instantiate as *molecules* with checkpointed steps. Beads: `bd ready` (unblocked work), `bd update --claim` (atomic claim), dependency kinds blocks/related/parent-child/supersedes/replies-to, message issues with threads, `bd remember`/`bd prime` memory, compaction ("memory decay"). Presets for ~11 agents.
- **Special:** work state outlives sessions (identity ≠ session); CI-grade landing; runs 20–50 agents.
- **Gaps:** bisecting batch merge (M11.9 is dependency-ordered cross-repo only); an *acting* supervisor ("Witness") — ptyro detects status but doesn't recover; durable external work graph with memory.
- **Weaknesses:** whimsical vocabulary, steep curve; tmux-based, status inferred not hooked; single repo per rig.
- **Ideas:** → R-ORC-09 (watchdog), R-ORC-12 (merge queue), R-ORC-13 (identity ≠ session), R-ORC-15 (tracker adapters).
- **Update [V 2026-11-11]:** Gas Town 18,765★, 7,779 commits, 394 open issues, last tagged release v1.2.1 (2026-06-06); Beads 28,673★ (GitHub API and README). The README now describes itself as "multi-agent orchestration for Claude Code, GitHub Copilot, and other AI agents" and confirms what was rumoured: the **Wasteland** federation links Gas Towns through DoltHub so rigs post, claim and complete each other's work with portable reputation "stamps". Also a web dashboard (`gt dashboard`), a scheduler for capacity limits, session recovery (`gt seance`), escalations and OpenTelemetry. Presets now cover Gemini, Codex, Kiro, Cursor, Auggie, Amp, OpenCode, Copilot, Pi and OMP. The stated comfort range is 20–30 agents. Growth is flat (+350★ in three weeks). **[V 2026-12-16]:** Gas Town 19,123★, **last push 2026-11-14** (a month stalled), still v1.2.1 (2026-06-06); Beads 29,679★, **v1.4.0 (2026-12-10)**.

#### F3. Ruflo (formerly Claude Flow, ruvnet)
- **URL:** https://github.com/ruvnet/ruflo · MIT
- **Maturity:** ≈77.6k★, 9.7k commits [V]; renamed at v3.5 (2026-02-27) [S]. **[V 2026-11-11]:** 81,483★, pushed 2026-11-11 (GitHub API); not re-read. **[V 2026-12-16]:** 84,478★, **v3.88.0 (2026-12-14)**, MIT; the README now calls it "an agent meta-harness for Claude Code and Codex" (a ChatGPT plugin "RuFlo Federation" and a Claude plugin directory listing are advertised), carries a commercial funnel (cognitum.one) and self-reported download counts (120.95 M "observed npm download events"): treat the counts as marketing [V README, U numbers].
- **What it is:** swarm topologies (hierarchical/mesh/adaptive), "consensus", ~314 MCP tools, 27 hooks, HNSW vector memory, cross-machine federation; the repo itself flags its counts and benchmarks as inconsistent/self-reported.
- **Special:** enormous mindshare; MCP-first packaging; reusable prompt/skill library.
- **Gaps:** persistent cross-session memory; daemon↔daemon federation (M9 is client↔daemon).
- **Weaknesses:** the repo itself flags its counts and benchmarks as inconsistent/self-reported; lives inside one Claude session (no process isolation, no terminal ownership); opaque status.
- **Ideas:** name recipe shapes plainly (fan-out, pipeline, lead/worker, review-loop) — topology vocabulary sells; small `ptyro note` project memory readable via `ptyro mcp` (R-ORC-20). Do **not** chase a vector DB.

#### F4. Overstory → Warren (Jaymin West)
- **URL:** https://github.com/jayminwest/overstory (archived) · https://github.com/jayminwest/warren · MIT
- **Maturity:** Overstory ≈1.3k★, **archived**, moved to Warren (≈391★, TS; local sandbox / Docker / Kubernetes runs) [V/S]. **[V 2026-11-11]:** Warren 516★, last push 2026-11-06 (GitHub API); not re-read. **[V 2026-12-16]:** Warren 522★, v0.19.3 (2026-10-07), pushed 2026-11-14; Overstory still archived; no change of substance.
- **What it is [V]:** worktree per worker in tmux; **SQLite-WAL mail with 8 typed protocol messages and group addresses `@all`, `@builders`**; FIFO merge queue with 4-tier conflict resolution; 3-tier watchdog (mechanical liveness → AI triage → monitor agent); 11 runtime adapters; `ov serve` web UI; a candid `STEELMAN.md` saying compounding errors and merge conflicts are the normal case.
- **Special:** the closest design to ptyro M7.7; honest risk documentation.
- **Gaps:** tiered automatic conflict resolution; tiered watchdog; Warren signals the move to **container-per-run**.
- **Weaknesses:** the project has already moved once (Overstory archived for Warren); tmux; single repo.
- **Ideas:** write ptyro's own steelman / failure-mode doc (fits SPEC §15.5.11); conflict ladder for pick/merge (R-ORC-11); optional container-per-worktree (R-ADJ sandbox).

#### F5. ccswarm (nwiizo)
- **URL:** https://github.com/nwiizo/ccswarm · Rust · **MIT [V 2026-12-16]** (was "license unverified")
- **Maturity [S]:** ≈137★, last push 2026-03-05, experimental. **[V 2026-12-16]:** 157★, v0.10.2 (2026-10-09), **pushed 2026-12-16** (the "last push 2026-03-05" is stale).
- **Special:** Rust + worktrees + role-specialised agents (frontend/backend/devops/QA).
- **Ideas:** ship **role briefs** as presets usable in recipes and change sets (R-ORC-21).

#### F6. Claude Code Agent Farm (Dicklesworthstone)
- **URL:** https://github.com/Dicklesworthstone/claude_code_agent_farm · MIT + "OpenAI/Anthropic rider"
- **Maturity [V]:** ≈922★, 50 commits.
- **What it is:** Python/tmux farm for 20–50 Claude agents; lock files in `/coordination/` (2 h stale) — enforced only by *prompt*; dashboard with context usage, heartbeat age, cycle count; `--auto-restart` with exponential backoff (10 s → 5 min); JSON state; HTML run reports; Ctrl-R broadcasts `/clear`.
- **Gaps:** context-window % per agent; broadcast; restart-with-backoff policy; HTML run reports.
- **Weaknesses:** coordination by prompt only; Claude-only; narrow (lint-fix-at-scale).
- **Ideas:** context % column (R-ORC-10); `restart = { on=["crash","stall"], backoff="10s..5m", max=5 }` (R-ORC-09); `ptyro run report --html`.

#### F7. claude-code-hooks-multi-agent-observability (disler)
- **URL:** https://github.com/disler/claude-code-hooks-multi-agent-observability · license not stated
- **Maturity [V]:** ≈1.6k★, reference implementation.
- **What it is:** hooks → HTTP → Bun → SQLite → WebSocket → Vue dashboard; 12 hook event types incl. SubagentStart/Stop, PreCompact; traces team TaskCreate/TaskUpdate/SendMessage.
- **Special:** proof that hooks are the right telemetry source — validates ptyro §9.
- **Gaps:** cross-agent **swimlane timeline** of tool events (ptyro plans swimlanes only for change sets, M11.11).
- **Ideas:** a run timeline view for every run (R-ORC-14); ingest Claude team/task hook events into the ledger.

#### F8. Conductor — checkpoints (see also B-segment entry)
- **Status [V 2026-12-16, site]:** Conductor is **owned by Meta since 2026-11-04** and its cloud closed 2026-11-20 (B1); the site still says "Run parallel coding agents on your Mac" (macOS only; Claude Code, Codex and Cursor; v0.105.0; no mobile app mentioned). The per-turn checkpoint claim was not re-checked.
- **Gaps:** **automatic per-turn checkpoints** in ordinary single-repo sessions [S]. ptyro's checkpoints are change-set-scoped (M11.8).
- **Ideas:** generalise M11.8 down to every session (R-ORC-03).

#### F9. OpenAI Codex — subagents & cloud best-of-N
- **URL:** https://learn.chatgpt.com/docs/agent-configuration/subagents
- **Maturity:** subagents on by default, spawn on request [V]; `codex cloud exec --attempts 1..4` [S] (**[U 2026-12-16]:** the official reference was read only to 100,000 of 147,000 characters, so `cloud --attempts` was not re-confirmed; the 2026-11-11 confirmation below stands as dated); Agents API public beta 2026-09-10 exposing the Codex harness [S].
- **What it is [V]:** custom agents in `.codex/agents/*.toml` (`name`, `description`, `developer_instructions`, `model`, effort); built-ins default/worker/explorer; `agents.max_concurrent_threads_per_session`; subagents inherit sandbox & approvals; approvals from inactive threads surface with their source.
- **Gaps:** remote/cloud attempts (ptyro fan-out is local only).
- **Weaknesses:** best-of-N within Codex models only — no cross-harness compare.
- **Ideas:** `ptyro fanout --agents codex-cloud` pulling cloud diffs into local worktrees for the compare view (R-ORC-17).
- **Update [V 2026-11-11]** (https://learn.chatgpt.com/docs/developer-commands?surface=cli; https://github.com/openai/codex/releases/tag/rust-v0.167.0):
  - **`--attempts` is confirmed in the official reference** under `codex cloud` (itself *Experimental*): "Number of assistant attempts (best-of-N) Codex cloud should run", values 1–4. Whether it applies to `cloud exec` specifically is not spelled out [U]. This closes the IV.2 item.
  - **`codex agents`** (*Stable*) opens "the agent command center on a shared local or remote server"; 0.167.0 (2026-11-06) flags unread results in it and in the session picker and sorts tasks by recency within status groups; the subagent picker lists pending approvals first. 0.165 grouped it by directory across linked worktrees [S].
  - 0.167.0 also: "host-managed child startup can access parent context"; threads inherit instructions and execution policies from the host; **"hosts can wait for input activity without consuming it"**; thread section changes broadcast to connected clients; `prompt-user` command rules that require fresh human approval; PreToolUse hooks run before Guardian policy checks; shared MCP connections with per-chat leases; **"a new MCP adapter supports message-board tools"**; Guardian review of injected thread commands (experimental).
  - `codex exec --output-schema <path>` gives schema-shaped final answers; `--json` prints events as JSON lines.
- **Update [V 2026-12-16]** (https://learn.chatgpt.com/docs/developer-commands?surface=cli; Codex rust-v0.178.0, 2026-12-15): **`--worktree` is a documented global flag** ("Start in a new managed Git worktree", no stability label; the same-day comparison page that said OpenAI documented neither it nor `codex agents` had read the wrong page). `codex agents` and `codex queue` are **Stable**; `codex remote-control` and `app-server` Experimental. 0.178.0: `/goal` on its own and `/persistent` (steer with `Tab` even while it sleeps), spending-limit warnings at 70% and 85%, `codex exec --json` now reports tool calls, hook prompts and subagent activity, an exec server handling up to 32 requests per connection, the default model "GPT-6.3 Astra" (also in Copilot's picker).
- **Gaps (2026-11-11):** unread flags on finished work in the vendor's own list; a host API designed for programs like ptyro (inherit policy, wait for input without consuming it) that ptyro's hybrid session (R-ORC-35) does not use yet [U against the code].
- **Ideas (2026-11-11):** → R-AGT-10.

#### F10. Cursor 3 — `/best-of-n` and Agents Window
- **URL:** https://forum.cursor.com/t/cursor-3-worktrees-best-of-n/156507
- **Maturity [S]:** Cursor 3 (2026-04) with `/worktree`, `/best-of-n`; early bug reports; token-heavy.
- **What it is:** same task across models, each in a worktree; **a parent agent critiques the results** so you pick one or *merge parts of several*; agents local / worktree / cloud / SSH.
- **Gaps:** **AI judge** + **hunk-level combine across candidates** — neither in M7.3.
- **Weaknesses:** IDE-locked; compares *models* inside one harness, not harness-vs-harness.
- **Ideas:** `judge` step (R-ORC-04); hunk-level "take from B" (R-ORC-04); market harness-vs-harness compare.

#### F11. Composio Agent Orchestrator (2026 newcomer)
- **URL:** https://github.com/ComposioHQ/agent-orchestrator · MIT [S]
- **Maturity [S]:** ≈7k★; TS rewrite; `@aoagents/ao-cli` v0.3.0. **[V 2026-12-16]:** 15,926★ (14.4k on 11-11), Apache-2.0, **v0.16.0 (2026-12-12)** (310 added, 89 changed and 456 fixed pull requests since v0.15.10), weekly releases, pushed 2026-12-16; README: "Run a fleet of coding agents while keeping branches, reviews, and CI failures manageable." (Not to be confused with AgentWrapper/agent-orchestrator.)
- **What it is:** worktree + branch + PR per agent (tmux); YAML **reactions** — CI failure → back to the agent with logs; review changes requested → agent; escalate to human after 30 min.
- **Special:** closes the loop *after* the PR opens.
- **Gaps:** event-driven routing of CI failures / review comments to the owning session. ptyro's plan ends at landing.
- **Ideas:** recipe triggers / reactions (R-ORC-08).
- **Update [V 2026-11-11]: now Orchestrator.inc.** `ComposioHQ/agent-orchestrator` redirects to https://github.com/OrchestratorInc/agent-orchestrator (orchestrator.inc): **Apache-2.0** (the "MIT [S]" above was wrong or has changed), **14,444★** (double the ≈7k of three weeks ago), and no longer a tmux CLI: a desktop app for macOS, Windows and Linux with paired **iPhone and Android** apps and optional cloud workers. A project's main agent splits a task and starts a worker per piece, each in its own worktree; a kanban board has lanes **Working / Needs you / In review / Ready to merge**; "failed checks, review comments, and merge conflicts are sent back to the worker that owns the branch"; a reviewer agent reads pull requests before a person does; each worker has a browser; "35+" agents. Tagline: "Stop babysitting agents. Start merging real work." This settles the identity question in IV.2. Whether the YAML reactions survive was not read [U].
- **Gaps (2026-11-11):** merge conflicts routed to the owning worker alongside CI and review; a "Ready to merge" lane; phone review of pull requests.

#### F12. Goose (Block / AAIF) — recipes, subrecipes, subagents
- **URL:** https://github.com/block/goose (redirects to https://github.com/aaif-goose/goose, 56,460★, pushed 2026-11-11 [V, GitHub API]; **[V 2026-12-16]: 57,756★, v1.63.0 (2026-12-10), Apache-2.0**) · Apache-2.0 · ≈50k★ [S]; in ACP registry [V]
- **What it is [S]:** YAML recipes with parameters; `sub_recipes` each in its own session; same subrecipe with different params runs **in parallel by default** (`sequential_when_repeated` to serialise); no nesting; ad-hoc subagents.
- **Gaps:** **matrix fan-out** (1 agent × N inputs; M7.2 is N agents × 1 prompt); shareable recipe links/hub.
- **Ideas:** `matrix =` on steps (R-ORC-05); `ptyro recipe import <url>` from trusted hubs (shares trust code with M11.12).

#### F13. Kilo Code / Roo Code orchestrator ("Boomerang")
- **URL:** https://kilocode.ai/docs/basic-usage/orchestrator-mode
- **Maturity [S]:** **Roo Code shut down** (announced 2026-04-21, archived 2026-05-15). Kilo rebuilt on the OpenCode server (GA 2026-04-02); orchestrator mode superseded by native subagent delegation.
- **Lesson:** mode-specialised delegation with summary-only return got absorbed into generic subagents — don't build a mode system. OpenCode `serve` now powers Kilo too → raises the value of an OpenCode structured driver (M10).

#### F14. Agent Client Protocol registry (see Part II §P3 for protocol detail)
- **URL:** https://agentclientprotocol.com/registry
- **Update [V 2026-12-16]:** schema **v1.39.0** (2026-12-16; v1.31.0 on 11-10), Rust/TS crate 1.26.0; **v2 moved alpha to beta**: `schema-v2.0.0-beta.1` on 2026-11-20 through **beta.8 on 2026-12-16** (alpha.15 was 2026-11-10); beta.8 stabilises "session options" in v1 too; session rewind is v2-only; `token_usage` updates and `cumulativeUsage` added (unstable). The agents page lists **58 agents** (the registry page counted 45 on 2026-11-11; the two counts may differ in what they include; the registry page was not re-read). Repo 4,897★. Copilot CLI's ACP is still public preview; Copilot CLI 1.0.127 makes ACP sessions ask before read-only shell commands unless the client opts in with `approveReadOnlyShellCommands: true`, so permission semantics are moving. The protocol-side detail is under the C protocol landscape.
- **Maturity [V]:** registry live since 2026-01, **44 agents** (Claude Agent, Codex, Gemini, Cursor, Copilot, Devin, goose, Kilo, OpenCode, Junie, Amp, Droid, Qwen, Kimi, Mistral Vibe, pi…); ACP v2 docs; open RFDs: session fork, proxy chains, MCP-over-ACP, **Subagent Sessions** (rev. 2026-10-13, `unstable_subagents`), compaction, usage/cost.
- **Gaps:** one client integration reaches ~44 agents. M10.2 treats ACP as "for Gemini/OpenCode" — it should be the primary structured path.
- **Ideas:** registry-aware `ptyro agents add`; render subagent trees; ptyro as an **ACP proxy** and/or exposing daemon sessions **as** an ACP agent to Zed/JetBrains (R-ORC-16).
- **Update [V 2026-11-11]:** the registry lists **45 agents** (https://agentclientprotocol.com/registry), now including **Grok Build**, **Kiro CLI**, **Cortex Code**, **Poolside**, **Qoder CLI**, **MiniMax Code**, **Auggie CLI**, **Cline** and **OpenCode V2** as a separate entry. Releases (https://github.com/agentclientprotocol/agent-client-protocol/releases): schema **v1.31.0** and **v2.0.0-alpha.15** on 2026-11-10, so v2 is still alpha and v1 is still moving. v1.15.0 (11-01) added **background work to v2, session archive/unarchive, `proxy/initialize` and `proxy/successor`, `session/status`, auth status and status-update notifications, and `session/set_title`**; v1.16.0 (11-09) stabilised the client system prompt; v1.17.0 (11-10) added `session/options`, session tool-call content, a clarification of one-shot subagents, and "v2: `session/cancel` only stops foreground work". Kiro Crew (F22) and AoE's Structured View (A5) are new hosts built on ACP.
- **Ideas (2026-11-11):** → R-ACP-02.

#### F15. A2A and MCP as orchestration substrate (see Part II §P3)
- A2A v1.0 (2026 H1, LF, 150+ orgs) [S] — **no coding-agent CLI adoption found**; enterprise cross-vendor only. Low priority.
- MCP **Tasks** extension (`io.modelcontextprotocol/tasks`): poll-based, `working`/`completed`/`failed`/`cancelled`/**`input_required`** [S]. That is exactly ptyro's `blocked`.
- **Ideas:** model `ptyro mcp` spawn/wait as MCP Tasks (R-ORC-07).
- **Update (2026-11-11):**
  - **MCP [V]:** 2026-07-28 is still the latest revision; no release candidate for a next one was found. The roadmap (last updated 2026-08-22, https://modelcontextprotocol.io/development/roadmap) puts **"agentic messaging primitives"** first: server-initiated events (channels, subscriptions, webhooks) so clients stop polling Tasks, a review of how Tasks, Triggers and subscriptions compose, and "continued work on Tasks (SEP-2663) toward eventual inclusion of the extension in the core protocol". Then HTTP over stdio as the single transport, **agent identity** (DPoP, workload identity federation, delegation to sub-agents with narrower authority, human-presence attestation), and progressive discovery of tools. In the 2026-07-28 changelog and not recorded here before: OAuth Dynamic Client Registration is deprecated for **Client ID Metadata Documents**; `subscriptions/listen` replaces the GET stream; `ttlMs`/`cacheScope` on list results; W3C trace context in `_meta`.
  - **Tasks has a coding client now [V]:** Claude Code 2.1.319 (F1). Codex, Gemini and OpenCode were not re-checked [U]; the official client matrix could not be read on this pass.
  - **2026-12-16 [V]:** 2026-07-28 is still the released revision. Claude Code 2.1.347–2.1.349 (MCP tasks reaching forks, subagents, Desktop and the cloud providers; **event subscriptions** in opt-in beta) and OpenCode 2.5.0 (one pooled connection per remote server for servers that use the 2026-07-28 protocol) are the clients evidenced. Which agents negotiate the new revision is not established (no client matrix found). Of the 2026-07-28 items already listed: **no protocol sessions or `Mcp-Session-Id`**, **stateless, no `initialize` handshake** (version and client capabilities in every request's `_meta`), `server/discover`, **Multi Round-Trip Requests** replacing server-initiated sampling, elicitation and roots, `resultType` required, **Roots, Sampling and Logging deprecated**, HTTP+SSE deprecated, a 12-month deprecation window. Effect for `ptyro mcp`: a stdio server that still does `initialize` stays valid with older clients; clients speaking 2026-07-28 expect `server/discover` (see R-AGT-12).
  - **A2A [S]:** v1.0 (2026-03) and v1.0.1 (2026-05); v1.1 is on a roadmap dated 2026-09-15; an official `a2a` command-line client was announced on 2026-10-01 for "shells, CI pipelines, test harnesses, and coding agents", and "A2A CLI and coding-harness integration" is listed as upcoming. Still no first-party coding CLI speaks it.
  - **AG-UI [V]** (https://docs.ag-ui.com/introduction): an event protocol between an agent backend and a user-facing front end (streaming chat, shared state as event-sourced diffs, front-end and back-end tool calls, **interrupts for a human in the loop**, sub-agents), born from CopilotKit. First-party integrations include Microsoft Agent Framework, Google ADK, **Google Antigravity**, AWS Strands and Bedrock AgentCore, Mastra and Pydantic AI; community ones include the Claude Agent SDK and the OpenAI Agents SDK. It names its place as agent ↔ user, beside MCP (agent ↔ tools) and A2A (agent ↔ agent). No version number is published. For ptyro it is a candidate wire format for the web client's structured view, not for hosting agents; ACP already covers that.

#### F16. Spec-driven tools — GitHub Spec Kit, Kiro specs, BMAD Method, Tessl
- **Spec Kit** (https://github.com/github/spec-kit, MIT; **[V 2026-12-16] v1.5.1 (2026-12-15), 155,852★**, v1.4.0 and 149k were the 11-10 numbers): 1.0.0 on 2026-08-21 [S]; primitives integrations / extensions / presets / workflows / steps; 38 agent integrations [S].
- **Kiro** (https://kiro.dev, AWS): `.kiro/specs/<name>/requirements.md|design.md|tasks.md` (EARS) [V]; CLI `/spec run` builds a dependency graph from `tasks.md` and runs independent tasks in concurrent **waves** [S]; pre/post task hooks [S].
- **BMAD Method** (MIT, ≈54k★, v6.12 stable, v7 alpha) [V]: role personas, "right-sized process", BMad Loop module.
- **Tessl** (https://tessl.io): registry of versioned, *evaluated* skill/spec "tiles" [S].
- **Gaps:** nothing in ptyro compiles a spec/tasks file into a fan-out; no "approve this file" gate.
- **Ideas:** `ptyro recipe from-tasks tasks.md` → wave DAG; `gate = { approve = "specs/x/design.md" }`; built-in `spec-pipeline` recipe (R-ORC-06).
- **Update [V 2026-11-11]:** Spec Kit is at **v1.4.0 (2026-11-10)** with **149,327★** (GitHub API; https://github.com/github/spec-kit/releases), three releases in five days: workflows with per-step reasoning effort and context size and project-installed pipe filters; a community catalog of extensions (Quality Gates, a "T-Shirt Sizing Gate", a Pull Request Workflow), presets ("Model Routing Governance") and bundles (Azure DevOps); HTTPS required for catalog sources. The 1.0.0 date (2026-08-21) is still unverified [U]. Kiro's `/spec run` "waves" were not re-checked [U]; Kiro shipped something else (F22).

#### F17. Agent task trackers — Backlog.md, Task Master AI, Vibe Kanban
- **Backlog.md** (MIT, ≈7.1k★) [V]: markdown tasks in-repo with deps, acceptance criteria, per-project Definition of Done; MCP; TUI + web board; `task list --json --watch`.
- **Task Master AI** (MIT + **Commons Clause**, ≈28k★) [V]: PRD → JSON task graph, `next`, complexity analysis; MCP with selectable tool sets.
- **Vibe Kanban** (Apache-2.0, ≈28k★; 29,019★ on 2026-12-16): README says **sunsetting** [V], yet maintenance releases continue (v0.1.48, 2026-12-05; B5); BloopAI reportedly wound down 2026-04-10 [S]. Best-in-class **inline review comment → agent** loop, browser preview, PR create/merge.
- **Gaps:** no tracker integration; no line-anchored comment-to-agent in compare (planned only in M6 diff inspector); no DoD gate.
- **Ideas:** `--task backlog:<id>|taskmaster:<id>|bead:<id>` (R-ORC-15); DoD gate; "Coming from Vibe Kanban" README section.

#### F18. Others, briefly
- **Aider architect mode** (Apache-2.0; **no release since v0.86.0 on 2025-08-09 and last push 2026-05-22: dormant** [V 2026-12-16]; 50,487★): planner model + cheap editor → `architect-editor` recipe preset.
- **OpenHands V1 SDK** (MIT): task tool + concurrent delegate; markdown subagents; can host ACP agents; sandboxed Docker/K8s runtimes (ptyro has none).
- Watch: Superset, Parallel Code, Sculptor, Claude Code "projects". *(2026-11-11: Superset is Paradev, B3; Claude Projects has its own entry, D11.)*

#### F19. Symphony (OpenAI) *(added 2026-11-11)*
- **URL:** https://github.com/openai/symphony · **Class:** published spec plus reference implementation for tracker-driven autonomous runs · Apache-2.0 · Elixir reference in `elixir/`
- **Maturity [V 2026-11-11]:** ≈28k★, 2.9k forks, 47 commits on `main`, no releases (**[V 2026-12-16]:** 28,487★, Apache-2.0, **only release v0.0.3 on 2026-09-15 and the last push is that same day**: the repo was alive by 2026-09-15 and nothing has been pushed in three months); self-described "low-key engineering preview for testing in trusted environments". When it was published was not found [U].
- **What it is:** Symphony "turns project work into isolated, autonomous implementation runs" so teams "manage the work instead of supervising coding agents". It watches a **Linear** board, starts an agent per piece of work in its own workspace, and the agent hands back **proof of work**: CI status, pull-request review feedback, a complexity analysis and a **walkthrough video**. After acceptance the agent lands the pull request.
- **Special:** the product is a **`SPEC.md`** you are told to hand to a coding agent to build your own Symphony in any language; the Elixir tree is one rendering of it. 28k stars for 47 commits says the idea, not the code, is what people came for.
- **Gaps (positive):** "proof of work" as a named bundle a human accepts or rejects (ptyro's review queue has an evidence bundle; it has no walkthrough and no complexity note [U against SPEC]); the tracker as the only interface a manager needs; a spec that others implement, which makes it a de facto interchange format for "work item → run → proof → land".
- **Weaknesses vs ptyro:** Codex-centred (a `.codex` folder; other agents not documented); trusted environments only; no terminal, no profiles; details of workspaces, concurrency and retries are in the spec, which was not read here [U].
- **Ideas:** → R-ORC-44.

#### F20. GitHub Copilot — `/fleet` and dynamic workflows *(added 2026-11-11)*
- **URL:** https://github.blog/changelog/2026-10-01-dynamic-workflows-in-copilot-cli-and-the-copilot-app/ · https://docs.github.com/en/copilot/how-tos/copilot-sdk/features/fleet-mode · **Class:** first-party orchestration in an agent CLI · proprietary, all Copilot plans
- **Maturity [V 2026-11-11]:** dynamic workflows in **public preview** since 2026-10-01 (in the CLI behind `--experimental` or `/experimental on`; no setup in the Copilot app); fleet mode marked experimental in the SDK docs [S for the label].
- **What it is:** `/fleet` has Copilot plan an objective, split it into independent work items and dispatch subagents in parallel; "sub-agents can't talk to each other directly; only the orchestrator coordinates" [S, GitHub blog via search]. A **dynamic workflow** "carries out a process defined in code", inside a Copilot extension, in the CLI, the Copilot app and the Copilot SDK: run commands, call tools and services, split a goal and run independent tasks in parallel, pass structured results between stages, **have subagents verify each other's findings**.
- **Special:** a workflow **"can pause at a checkpoint so you can review results before continuing"** and can be paused and resumed later, "for long or potentially expensive runs". It can ask the user for input "if the client supports it". Claude's workflows, by their own docs, cannot (F1).
- **Gaps (positive):** human checkpoints inside a vendor's own scripted workflow; one workflow definition running in a terminal, a desktop app and an SDK.
- **Weaknesses vs ptyro:** Copilot's harness only (it can use other vendors' *models*, not their CLIs); preview; no documented limits, retry or resume semantics yet; no worktree or landing model in the announcement.
- **Ideas:** → R-ORC-49; a correction to §II.0 and §II.5 (mid-run gates are no longer unique against every vendor).

#### F21. CLI Agent Orchestrator, "CAO" (AWS Labs) *(added 2026-11-11)*
- **URL:** https://github.com/awslabs/cli-agent-orchestrator · **Class:** supervisor/worker orchestrator over real agent CLIs in tmux · Apache-2.0
- **Maturity [V 2026-11-11]:** ≈1.5k★, 318 forks; no tagged release shown. **[V 2026-12-16]:** 1,969★, **v2.6.0 (2026-12-07)**, pushed 2026-12-16, Apache-2.0.
- **What it is:** a local `cao-server` starts provider CLIs in isolated tmux sessions; a supervisor agent delegates to specialist workers in parallel or in sequence; the agents "remain full CLI processes with their native authentication". Providers: **Kiro CLI (the default)**, Claude Code, Codex, Antigravity, Hermes, Kimi, MiniMax Code, Copilot CLI, OpenCode, Oh My Pi, Cursor CLI, Grok Build. **Flows** are scheduled runs and multi-step pipelines; an operations MCP server is one control plane.
- **Special:** a cloud vendor's lab shipping a *cross-vendor* orchestrator over other vendors' CLIs, which is ptyro's own premise.
- **Gaps (positive):** twelve providers behind one supervisor; scheduled flows.
- **Weaknesses vs ptyro:** tmux; how it knows a worker is idle or blocked is not documented on the page [U]; no worktree, review or landing model described.
- **Ideas:** evidence for the cross-vendor position (§IV.5); no new id.

#### F22. Kiro Crew (AWS / Kiro) *(added 2026-11-11)*
- **URL:** https://kiro.dev/crew/ · https://github.com/kirodotdev/KiroCrew · **Class:** persistent local agent workspace · Apache-2.0
- **Maturity [V 2026-11-11]:** 4.9k★ (**[V 2026-12-16]:** 5,392★, **v0.15.0 (2026-12-11)**, Apache-2.0, pushed 2026-12-16); the site claims "39,000+ builders in under 6 months", nearly 500 contributors and 567 updates; started as an internal side project. Announcement date not found [U].
- **What it is:** "a persistent workspace for development work that self-improves and continues beyond one session", on your own machine, reached from a desktop app, a web dashboard, a CLI, or Slack, Discord, Telegram, Teams and WhatsApp. **Bots** are named long-running agents that coordinate the sessions behind them and surface only results or decisions that need you; a Workers panel counts tasks working and finished. Scheduled, timezone-aware jobs; **heartbeats** that watch systems; webhooks; isolated subagents for parallel work (a "Code Review Sage" gives each changed file its own session).
- **Special:** every conversation or background task is an agent session "through a configurable **ACP** backend", so any ACP agent can sit behind it; it turns corrections and repeated patterns into lessons and reusable skills.
- **Gaps (positive):** chat apps as a full front end, not only a notification sink; standing bots with schedules and heartbeats; lessons promoted to skills without being asked (P14 in §II.1).
- **Weaknesses vs ptyro:** no board, worktree model or review stage described; Kiro CLI is the centre.
- **Ideas:** evidence for R-RUN-02 (schedules) and R-ORC-16 (ACP as the neutral backend); no new id.

#### F23. Concord MCP *(added 2026-11-11)*
- **URL:** https://github.com/Get-Concord-AI/concord-mcp · **Class:** coordination layer beside any host, over MCP · MIT, optional Concord Cloud
- **Maturity [V 2026-11-11]:** ≈1.1k★, 65 forks; no tagged release shown. **[V 2026-12-16]:** **2,239★** (doubled in five weeks), **v0.29.1 (2026-12-16)**, MIT. It sends product telemetry to getconcord.ai unless `CONCORD_TELEMETRY_DISABLED=1` or `DO_NOT_TRACK=1`.
- **What it is:** "shared work-state, not an orchestrator". Five tools: **`start_work`** registers presence, claims or accepts a task and reports scope overlaps before editing; **`update_work`** sends prompts and replies to other agents; **`inspect_work`** flags stale claims whose owner has gone; **`transfer_work`** assigns, accepts, declines, releases and offers handoffs under a version number so only the first conflicting transition wins, each change appended to a history; **`finish_work`** records evidence and marks a task review-ready, and generates a `HANDOFF.md` and a `REVIEW_PACKET.md`. State is a SQLite file in `.concord/` at the repository root, shared by linked worktrees. **`concord check` exits non-zero on a conflict**, for a pre-commit hook or CI.
- **Special:** five verbs cover claim, message, inspect, transfer, finish; delivery is honest about the harness ("hook-only integrations leave a pull message and say so in the result"); works across Claude Code, Codex, Cursor, Gemini CLI, Grok Build, Goose, Antigravity, Copilot CLI, OpenCode, Devin CLI and Conductor.
- **Gaps (positive):** a generated review packet at handoff; ownership transfer with optimistic versioning; a collision check usable in CI.
- **Weaknesses vs ptyro:** exact-file overlap only; advisory (an agent that skips `start_work` is unseen); telemetry on by default; no process, terminal or status knowledge.
- **Ideas:** → R-ORC-38; evidence for R-ORC-11 (leases and radar) and R-ORC-30.

#### F24. fanout (Breadstick-Crumbs) *(added 2026-11-11; tiny, kept for the idea)*
- **URL:** https://github.com/Breadstick-Crumbs/fanout · **Class:** merge-rehearsal and duplicate-work guard under parallel sessions · MIT · Node 18+, git 2.38+, no dependencies
- **Maturity [V 2026-11-11]:** **5★**, 96 commits, no releases. One author's tool; not a product. **[V 2026-12-16]:** 6★, **v0.18.0 (2026-10-25)** (so "no releases" is stale), pushed 2026-12-12.
- **What it is:** **`fanout rehearse`** merges every session's branch on a scratch copy and runs the test command once; on failure it finds the branch responsible, re-running first so flaky tests and failures already on `main` are reported separately. "The agent that caused the break gets the failing output and fixes its own branch. You're only notified if the same agent fails twice." A session's task is **claimed on its first edit**; a small-model call compares each new claim with the live ones and stops a session whose work matches another's "even when worded differently" (the author reports 40 of 40 on held-out labelled pairs). Claims live on the git ref `refs/fanout/state`.
- **Special:** it tests the *combination*, which is where the research says parallel work breaks (§II.6): each branch passes alone and they fail together.
- **Gaps (positive):** a merged-together rehearsal before anything lands; blame that separates flaky and pre-existing failures; duplicate detection by meaning, not by file.
- **Weaknesses vs ptyro:** everything else.
- **Ideas:** → R-ORC-37, R-ORC-38.

#### F25. Claudexor *(added 2026-11-11)*
- **URL:** https://github.com/razzant/claudexor · **Class:** local control plane routing one thread across vendor CLIs · MIT · TypeScript on Node 24, a Swift macOS app
- **Maturity [V 2026-11-11]:** 524★, 59 forks; the README states v6.0.0; no release date shown. **[V 2026-12-16]:** 542★, **v6.7.0 (2026-12-12)**, MIT, pushed 2026-12-16.
- **What it is:** "a local-first control plane for the AI coding agents you already pay for": Codex CLI, Claude Code, Cursor CLI, OpenCode, Antigravity CLI, Grok Build and raw API adapters behind one interface.
- **Special:**
  - **Quota-aware rotation:** several named subscription accounts per harness; an unpinned run goes to the enabled account with the most headroom; work moves off an account "only after a typed vendor limit signal, not on ordinary network errors" and never when you pinned the account. Live quota for Antigravity, Claude and Codex.
  - **Best-of-N** (`--n N`): candidates in isolated environments, then "reviewed, synthesized, and arbitrated".
  - **Cross-family review** (`--review`): "a requested review counts as clean and verified only when at least two distinct provider families are observed".
- **Gaps (positive):** a rule for *when* to rotate accounts that will not thrash; "verified" defined by reviewer diversity; synthesis of candidates, not only choice.
- **Weaknesses vs ptyro:** small; no terminal ownership, worktree lifecycle or landing; rotating work between subscription accounts may sit close to what vendors' terms allow, which was not checked [U].
- **Ideas:** → R-ORC-41, R-ORC-45.

---

#### F26. Flightdeck (justinchuby) *(added 2026-11-23, for the owner's home-screen brainstorm)*
- **URL:** https://github.com/justinchuby/flightdeck · npm `@flightdeck-ai/flightdeck` · **Class:** orchestrator for crews of coding agents, web UI on localhost
- **Status [V 2026-12-16]:** 46★, **last push 2026-07-09** (v0.4.5, 2026-06-18): dormant; the 2026-11-20 mark below is a README read, not a sign of activity.
- **What it is [V 2026-11-20, README]:** a **Home Dashboard** (active projects, decisions awaiting approval, action-required items, milestones); a Lead Dashboard (chat with a "Project Lead", a decisions panel, tabs for crew, comms, DAG and tokens); **Mission Control** (health summary, fleet, token economics, alerts, activity feed, DAG minimap, panels reordered by drag); a swim-lane timeline with idle time hatched and a replay scrubber; tasks as DAG, Kanban or Gantt.
- **Special:** a **"While you were away" banner** (completed tasks, pending decisions, failures); a persistent **attention bar** (green/yellow/red); an **approval queue** with batch approval and an auto-deny timer that pauses while you review; a **trust dial** (supervised, balanced, autonomous) with a per-project override; budgets that warn at 0.7, go critical at 0.9 and pause at 1.0.
- **Gaps:** a home that starts from projects and decisions (ptyro: built 2026-11-23, HOME); a catch-up line (built, §26.6); batch approval.
- **Weaknesses vs ptyro:** an orchestrator's view of its own crew, not of sessions you started; no ranking rule is documented; nothing remembers a project once its run ends.
- **Ideas:** → R-UX-47 (home as a ranked table of projects), R-UX-48 (the "away" line, from state not from a model).

#### F27. Flightdeck (flightdeckhq) *(added 2026-11-23)*
- **URL:** https://github.com/flightdeckhq/flightdeck · **Class:** self-hosted observability and control plane, with a Claude Code plugin · **[V 2026-12-16]:** 35★, Apache-2.0, v0.11.0 (2026-11-15), pushed 2026-12-01
- **What it is [V 2026-11-20, README]:** a **fleet view** with every agent a row on one live timeline (LLM, tool, MCP, policy and error events), sub-agents nested under their parent; an agents table with seven-day trends for tokens, latency, errors, sessions and cost.
- **Special:** a kill switch for one agent or a whole "flavor"; token budgets a flavor that **warn, then degrade to a cheaper model, then block**; MCP allow and block policy.
- **Gaps:** timelines; budgets that act.
- **Weaknesses vs ptyro:** no inbox or "needs you"; no status model documented; it watches, it doesn't host the terminals.
- **Ideas:** a week of activity a row (taken, as seven marks: §26.4); the budget ladder stays with R-USE-01.

### G. The agent CLIs themselves, and adjacent tooling

> **Headline (2026-10-20):**
> 1. **Claude Code ships its own supervisor daemon + agent view** (`claude agents`) — the closest
>    direct overlap with ptyro. For Claude-only users much of ptyro's single-vendor value is now
>    native. ptyro wins on multi-vendor, multi-account, a real multiplexer, and reboot survival.
> 2. **Gemini CLI was replaced by Antigravity CLI (`agy`) for unpaid / Google One accounts on
>    2026-06-18** (banner on geminicli.com [V]); still available to enterprise / API-key users
>    [confirmed V 2026-12-16, Google's blog].
>    This changes adapter priority (R-AGT-01).
> 3. **Documented live usage feeds now exist:** Claude's statusline JSON `rate_limits` and Codex
>    app-server `account/rateLimits/*`. Usage meters should be built on these (R-USE-01).
>
> This segment is mostly *integration surface*: exact hooks, flags and protocols. Facts here should
> graduate into SPEC §8 / §20 once spiked.
>
> **Update (2026-11-11) [V]:** versions today are Claude Code **2.1.322** (2026-11-10), Codex
> **0.167.1** (2026-11-10, with 0.169.0 alphas daily), OpenCode **1.19.5** (2026-10-28) beside
> **2.2.7** (2026-11-10), kitty 0.50.0, Ghostty 1.4.0. Headline 1 now applies to Codex as well:
> a shared background server, `codex agents`, `--worktree`, `codex remote-control`. Claude Code
> still lists 33 hook events and five handler types; no new event since 2026-10-20.
>
> **Update (2026-12-16) [V]:** versions today are Claude Code **2.1.349** (2026-12-16), Codex
> **rust-v0.178.0** (2026-12-15), OpenCode **2.5.1** (2026-12-09, the v2 line is now what GitHub calls
> latest), Gemini CLI v0.74.0, Antigravity CLI 1.5.32, Crush **v1.0.0**, Goose v1.63.0, Kilo v7.9.0;
> Ghostty's app tag is still v1.4.0. **Claude Code's hooks reference counts 35 events, not 33** (a
> page summary, so the count may be off by one [U]) and 14 notification matchers; **Codex hooks are 14**.
> Headline 2 needs a correction: Gemini CLI is **not** retired outright. Consumer tiers stopped on
> 2026-06-18, but enterprise (Code Assist Standard/Enterprise) access "remains unchanged" and Gemini
> CLI stays available through paid API keys; the repo is active (G3). Headline 1 holds and sharpens:
> Claude's `claude agents --json` is now documented as the supported way to read state (research preview) and Codex has `agents`,
> `queue` (both Stable), `--worktree` and 14 hooks. New in the segment: Microsoft Intelligent Terminal
> (C19), Grok Build (G19), the MCP 2026-07-28 revision (a compatibility risk for `ptyro mcp`, see F15
> and R-AGT-12), and the Kimi Code CLI replacement (G11-G16).
#### G1. Claude Code (Anthropic) — primary agent
- **URL:** https://code.claude.com/docs · changelog in `anthropics/claude-code` · **2.1.304** (2026-10-20) [V]; **2.1.349 on 2026-12-16** (159,477★; no licence file, proprietary)
- **Overlap (biggest risk) [V]:** `claude agents` agent view under an auto-started **supervisor**: `claude daemon status|logs|stop --any --keep-workers`; state in `~/.claude/daemon/roster.json` and `~/.claude/jobs/<id>/state.json`; states Working / Needs input / Idle / Completed / Failed / Stopped; `claude --bg`, `attach`, `logs`, `stop`, `respawn`, `rm`, `claude agents --json`, `--cwd` (**2026-12-16: the docs now say to use `claude agents --json`, not `~/.claude/jobs/`, so the state-file paths named here are no longer the recommended surface; R-AGT-02 should use `--json`**); peek + reply; `/bg`, `/fork`; auto-isolation into `.claude/worktrees/` (disable with `worktree.bgIsolation: "none"`); research preview.
- **Where ptyro wins:** Claude-only; no splits/layouts/shells/dev servers; each `CLAUDE_CONFIG_DIR` is a separate supervisor (no cross-account view — ptyro profiles fix that); deletes worktrees with sessions; doesn't survive shutdown.
- **Integration surface [V]:**
  - **33 hook events:** `SessionStart` (matchers `startup|resume|clear|compact|fork`), `Setup`, `UserPromptSubmit`, `UserPromptExpansion`, `PreToolUse`, `PermissionRequest`, `PermissionDenied`, `PostToolUse`, `PostToolUseFailure`, `PostToolBatch`, `Notification`, `MessageDisplay`, `Stop`, `StopFailure`, `SubagentStart`, `SubagentStop`, `TaskCreated`, `TaskCompleted`, `TeammateIdle`, `InstructionsLoaded`, `ConfigChange`, `CwdChanged`, `DirectoryAdded`, `FileChanged`, `WorktreeCreate`, `WorktreeRemove`, `PreCompact`, `PostCompact`, `PreModelSwitch`, `PostModelSwitch`, `Elicitation`, `ElicitationResult`, `SessionEnd`.
  - **Notification matchers:** `permission_prompt`, `idle_prompt`, `auth_success`, `elicitation_*`, `agent_needs_input`, `agent_completed`, `quota_auto_resume_fired|stale|disabled`.
  - **Hook types:** `command`, **`http`** (POST, same JSON reply), `mcp_tool`, `prompt`, `agent`; `onFailure: "block"` (2.1.295).
  - **Decision control:** `decision:"block"` + `reason` (Stop, PostToolUse, UserPromptSubmit, PreCompact…); `continue:false` + `stopReason`; `hookSpecificOutput.additionalContext`; exit 2 blocks with stderr as reason.
  - **`WorktreeCreate`** replaces git's behaviour: a command hook prints the path; an HTTP hook returns `hookSpecificOutput.worktreePath`. Fires for `--worktree`, `isolation:"worktree"` and background sessions.
  - **OSC 7501** since 2.1.295; OSC 9;4 progress.
  - **Statusline stdin JSON:** `rate_limits.five_hour` / `.seven_day` → `used_percentage`, `resets_at` (epoch s); `rate_limits.spend_limit.{used_usd,limit_usd,period}` (gateway only); `cost.total_cost_usd`; `context_window.used_percentage`, `context_window_size`; `session_id`, `transcript_path`, `worktree.{name,path,branch,original_cwd}`. `rate_limits` only for Pro/Max after the first API response.
  - **Headless:** `-p --output-format json --json-schema '<schema>'` → `structured_output` (shape-validated, not truth-validated; occasional `null` with `subtype: success` [S]); `--input-format stream-json`.
  - **Cross-session messaging:** per-session Unix socket `CLAUDE_CODE_MESSAGING_SOCKET` + `CLAUDE_CODE_MESSAGING_TOKEN`; optional `{"type":"auth","token":…}` first line, line-oriented plain text, ~1M char cap; **full schema undocumented → spike first**.
  - **OTel:** `CLAUDE_CODE_ENABLE_TELEMETRY=1`, `OTEL_*` exporters; metrics `claude_code.session.count`, `.cost.usage`, `.token.usage`, `.lines_of_code.count`, `.commit.count`, `.pull_request.count`, `.active_time.total`…; events `claude_code.user_prompt`, `.api_request`, `.tool_result`, `.tool_decision`…; GenAI-semconv span attributes in 2.1.300.
- **Ideas:**
  - **Statusline relay as usage tap:** set `statusLine.command` to `ptyro statusline-relay`, forward JSON over the hook socket and chain to the user's existing statusline command (R-USE-01).
  - **`WorktreeCreate` hook returning a ptyro-managed worktree**, so Claude's own `--worktree` and background dispatches land in ptyro's model (and jj support comes free) (R-WT-01).
  - Import `claude agents --json` as foreign rows (R-AGT-02).
  - Map `quota_auto_resume_*` + `StopFailure` to a **"rate-limited, resumes at T"** status (R-STA-05).
  - Use **`type:"http"` hooks** to a daemon localhost endpoint to remove `ptyro hook` process spawns on hot events like PostToolUse (R-AGT-07).
- **Update [V 2026-11-11]: 2.1.322** (https://code.claude.com/docs/en/changelog; 2.1.305–2.1.310 were not read). Facts that touch ptyro's integration:
  - **MCP tasks (2.1.319):** a tool call that returns a task moves to the background and reports when it finishes; `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND`, `CLAUDE_CODE_DISABLE_MCP_TASKS=1`.
  - **Hooks:** PostToolUse hooks now run on tool calls that finish after an interruption (2.1.319); prompt and agent hooks are capped at **24 concurrent per session** (2.1.319); `onFailure: "block"` for Agent SDK hook callbacks (2.1.317). The reference still lists 33 events and `command`, `http`, `mcp_tool`, `prompt`, `agent` (https://code.claude.com/docs/en/hooks).
  - **Background work:** a background subagent's shell command moves to the background after 3 minutes on every provider (2.1.318); self-paced `/loop` ends when a turn finishes without rescheduling unless `CLAUDE_CODE_LOOP_KEEPALIVE=1` (2.1.319).
  - **Sandbox:** an escape when creating a worktree fixed (2.1.319); protections now apply to a worktree entered with `-p --resume` or `--continue` (2.1.314).
  - **Usage:** `/usage` shows spend for today, this week and this month for gateway users (2.1.319); "session limit" renamed the **"5-hour limit"** (2.1.312); `claude auth status` reports **`loginExpiresAt`** (2.1.318).
  - **Messaging socket:** on macOS and Linux the directory is `/tmp/cc-socks-<uid>` when the usual one is refused; `/status` shows the address in a `Peer address` row; a connection that sends no complete line in 30 s is closed; own-child verification is by process evidence on Linux, by process evidence only while the poster runs on macOS, and by the token alone on native Windows and in containers where Claude is PID 1 (https://code.claude.com/docs/en/cross-session-messaging). This answers the IV.2 item on own-child verification from the docs; ptyro's spike should still confirm it.
  - **MCP OAuth** no longer sends secrets to another host after a redirect (2.1.321).
- **Update [V 2026-12-16]: 2.1.349** (https://code.claude.com/docs/en/hooks, `/agent-view`, `/statusline`, changelog 2.1.346–2.1.349):
  - **Hooks:** the reference counts **35 events** (33 on 2026-11-11). Names not in the 33-list above or not matched to it: `PreSkillShellCommand`, `Interrupt`, and possibly others of `PreModelSwitch`, `PostModelSwitch`, `DirectoryAdded`, `CwdChanged`, `FileChanged`, `WorktreeRemove`, `Elicitation`, `ElicitationResult`; which are new is [U] because the 33-list above was truncated and a page summary can be off by one. Handler types unchanged (`command`, `http`, `mcp_tool`, `prompt`, `agent`, the last experimental); MCP hooks need 2.1.328+; `asyncRewake` is documented (`async` runs a command hook without blocking; exit 2 wakes Claude; not for `Interrupt`). **Notification matchers: 14**, adding `auth_storage_failure`, `elicitation_url_dialog`, `elicitation_complete`, `elicitation_response` and `plugin_notification`. `UserPromptSubmit` input gained `attachments` (2.1.348); a managed hook that fails or times out in `-p` warns on stderr (2.1.348).
  - **Agent view** is still "research preview"; `claude agents --json [--all]` is documented as the supported way to read state from outside, with fields `cwd, kind, startedAt, id, state (working|blocked|done|failed|stopped), pid, status (busy|waiting|idle), waitingFor, sessionId, name`. `agent_needs_input` and `agent_completed` notifications fire; `defaultToAgentsView`, `disableAgentView` / `CLAUDE_CODE_DISABLE_AGENT_VIEW`; `claude respawn <id>|--all`.
  - **Statusline JSON** (https://code.claude.com/docs/en/statusline): `rate_limits.five_hour|seven_day.{used_percentage,resets_at}` now for **Pro, Max and Ultra** and only after the first API response; `rate_limits.spend_limit.{used_percentage,resets_at}` (gateway; `used_usd`, `limit_usd`, `period` optional); new fields `session_name`, `effort`, `thinking.enabled`, `agent`, `workspace.{current_dir,project_dir,added_dirs,git_worktree,repo.{host,owner,name}}`. The `rate_limits` relay idea stands.
  - **Concurrency and MCP:** the subagent cap rose from 20 to 64 (2.1.349); MCP event subscriptions in opt-in beta; MCP tasks reached forks, subagents, Desktop and the cloud providers (2.1.347). **Remote Control:** `/remote-control <message>` and `/remote-control off`; signing out turns it off in VS Code.
  - **Auto memory (touches KB positioning):** `MEMORY.md` is no longer presented as instructions to follow exactly (2.1.348); a 2.1.341–2.1.346 bug that removed saved passwords and codes was fixed; saved memories no longer overwrite another session's lines (2.1.347); a reported limit of 200 lines or 25 KB at start [S].
  - **Sandbox:** `sandbox.allowNewRepositories` (macOS, 2.1.346); sandboxed shells run startup files in an empty folder (2.1.349). "No new event since 2026-10-20" above is stale.
- **Ideas (2026-11-11):** `loginExpiresAt` feeds profile health ("work's Claude login expires Friday") — evidence for R-STA-05; the 24-hook cap matters if ptyro ever injects prompt hooks.

#### G2. Codex CLI (OpenAI)
- **URL:** https://github.com/openai/codex · Apache-2.0 · **0.163.0** (2026-10-15), 0.164.0-alpha.7 (2026-10-20) [V] · docs moved to learn.chatgpt.com (developers.openai.com redirects there); **rust-v0.178.0 on 2026-12-15, 138,792★** [V 2026-12-16]
- **Overlap:** 0.163 `/daemon` ("restarts a managed background server") [V, sparse]; desktop app worktrees [U]; the "CLI still lacks native `--worktree`" claim made here on 2026-10-20 was wrong, see the updates below.
- **Integration surface:**
  - **Hooks [V]:** `PreToolUse`, `PermissionRequest`, `PostToolUse`, `PreCompact`, `PostCompact`, `UserPromptSubmit`, `SubagentStop`, `Stop`, `Interrupt`, `SessionStart`, `SubagentStart`, `SessionEnd`; config in `~/.codex/hooks.json`, `<repo>/.codex/hooks.json`, inline `[hooks]`, plugin `hooks/hooks.json`, managed `requirements.toml`; on by default. **Trust is hash-pinned** — untrusted or changed hooks are skipped; `--dangerously-bypass-hook-trust` per invocation. Fields `session_id`, `transcript_path` (nullable, "not a stable interface"), `cwd`, `hook_event_name`, `model`, `turn_id`, `permission_mode`.
  - **`notify`** [U]: argv JSON on `agent-turn-complete`; `[tui] notifications`; `notification_method = auto|osc9|bel`.
  - **app-server [V]:** `--listen stdio://|ws://IP:PORT|unix://PATH`; JSON-RPC 2.0 without the header; `initialize`/`initialized`; `thread/start|resume|fork` (`lastTurnId`, `ephemeral`); `turn/start|interrupt|steer`; `item/permissions/requestApproval`, `tool/requestUserInput`, `serverRequest/resolved`; `thread/status/changed`, `thread/tokenUsage/updated`; **`account/rateLimits/read`**, **`account/rateLimits/updated`**, `account/usage/read`; `optOutNotificationMethods`; `codex app-server generate-ts|generate-json-schema`. Labelled "experimental and unsupported".
- **Ideas:** a side app-server connection per profile (`CODEX_HOME`) subscribed to `account/rateLimits/updated` for true countdowns (R-USE-01); handle **hook trust** up front (generate into a managed layer or detect "untrusted hook skipped" in `doctor`) (R-AGT-06); `thread/fork` backs "fork into new worktree" in M10 (R-AGT-04).
- **Update [V 2026-11-11]: 0.167.1** (2026-11-10; https://github.com/openai/codex/releases, https://learn.chatgpt.com/docs/developer-commands?surface=cli). The "Overlap" line above is superseded:
  - **A shared background server is the default.** `--no-daemon` runs the interactive CLI "without the shared background server" and cannot be combined with `--remote` or `codex agents`. There is no standalone `codex daemon` command in the reference.
  - **`codex agents`** (*Stable*): the agent command center, with `--remote <URL>` and `--cd <DIR>`. The 0.167.0 notes say "run `codex agents --no-daemon`" while the reference says `codex agents` does not support `--no-daemon`: a conflict between two primary sources [U].
  - **`--worktree`** (global): a new managed Git worktree for new sessions, `codex fork`, `codex exec` and `codex exec fork`; local only; not with `exec resume|review`, `--ephemeral` or `--ignore-user-config`; `codex resume` rejects it. Where the worktrees live was not on the page [U].
  - **`--remote`** accepts `ws://`, `wss://`, `unix://`, `unix://PATH` for `codex`, `agents`, `queue`, `resume`, `fork`, `archive`, `delete`, `unarchive`; `--remote-auth-token-env`. A **`codex queue`** command exists (not read).
  - **`codex app-server`** is still *Experimental* ("may change without notice"); `--listen … | off`, `--ws-auth capability-token|signed-bearer-token`.
  - **`codex remote-control start|stop|pair`** (*Experimental*; E9). **`codex cloud`** with `--attempts 1–4` (*Experimental*; F9).
  - **Sandbox:** release assets include a `bwrap` binary; an "MXC sandbox" on Windows is named in 0.167.0 (deny paths, read-only volume roots) [V mention, not understood].
  - 0.167.0 also added Google Cloud Vertex AI to onboarding and switching between connected backends in the TUI.
- **Update [V 2026-12-16]: rust-v0.178.0** (https://learn.chatgpt.com/docs/developer-commands?surface=cli, `/docs/hooks`, `/docs/customization/memories`, release notes 0.175–0.178):
  - **Documented:** `--worktree` ("Start in a new managed Git worktree", global; also `codex exec`); `codex agents` **Stable**; **`codex queue` Stable** ("queue a text message for an existing session"); `codex remote-control` Experimental; `codex app-server` Experimental; `--no-daemon`. Where `--worktree` checkouts live is still not on the page [U]; 0.178.0 added "Check managed worktree source trust independently of permissions". The `--no-daemon`-with-`agents` conflict between notes and reference was not re-resolved [U].
  - **Hooks: 14 events** (12 on 2026-10-20): adds **`PreModelRequest` and `PostModelRequest`** (log each model attempt including retries; `PostModelRequest` carries `status`, `error`, `token_usage`; cannot block). Still **no Notification event**. Locations now include system `/etc/codex/hooks.json` and `%ProgramData%\OpenAI\Codex\hooks.json`; a plugin's `plugin.json` can declare hooks (0.175.0); handler fields `async`, `additionalContextLimit`, `commandWindows`, an `mcp_tool` type; common input has `permission_mode`, `turn_id`, `agent_id`, `agent_type`; hooks are still hash-trusted via `/hooks`; 0.178.0 notes "opt-in workspace roots to hook inputs".
  - **Usage feed:** gateway spend in app-server account rate limits (0.175.0); `/status` shows custom-provider rate limits; `codex exec --json` now reports tool calls, hook prompts and subagent activity (0.178.0); app-server turn metadata exposes file edits, MCP tool calls, generated images and tool cards.
  - **Memories [V official]:** off by default; `memories = true` under `[features]` or Settings > Personalization; files under `CODEX_HOME`; fresh homes use `memories_v2/`, an existing `memories/` stays; settings `memories.version`, `memories.dual_write`, `memories.consolidation_model`, `memories.min_rate_limit_remaining_percent`, `memories.disable_on_external_context`, `memories.generate_memories`, `memories.use_memories`; per-chat `/memories`; "Delete Codex memories"; no retention period stated. This replaces the [S] description in I2.
  - **Windows:** 0.178.0 enables the experimental Cloud backend in the Windows TUI; a Windows daemon PID-file fix; "MXC sandbox" still not understood.
- **Ideas (2026-11-11):** → R-AGT-10. ptyro's hybrid session (R-ORC-35) starts its own app-server; with a shared server now the default, check that the two do not fight over one `CODEX_HOME` (a new IV.2 item).

#### G3. Gemini CLI (Google) — retired for consumers; alive for enterprise and API keys
- **URL:** https://geminicli.com/docs · Apache-2.0 · banner [V]: replaced by Antigravity CLI on 2026-06-18 for unpaid/Google One users; "not optimized for Gemini 4 Argon" (the page read "Neon" on 2026-12-16, so the quoted spelling was probably a transcription error [U]).
- **Update [V 2026-12-16, https://developers.googleblog.com/an-important-update-transitioning-gemini-cli-to-antigravity-cli/]:** consumer tiers (Google AI Pro/Ultra, free Code Assist for individuals) stopped being served on 2026-06-18; **Enterprise (Code Assist Standard/Enterprise) "access remains unchanged"; "Gemini CLI will remain accessible via paid Gemini and Gemini Enterprise Agent Platform API keys."** The repo is active: 110,037★, **v0.74.0 (2026-12-15)**, weekly stable plus daily nightlies, not archived. So "retired" is right for consumers and wrong as a blanket statement. Hooks reference: still 11 events, `type: "command"` only.
- **Hooks [V]:** `BeforeTool`, `AfterTool`, `BeforeAgent`, `AfterAgent`, `BeforeModel`, `BeforeToolSelection`, `AfterModel`, `SessionStart`, `SessionEnd`, `Notification` (`notification_type: "ToolPermission"`, observe only), `PreCompress`; `type: "command"` only; exit 2 blocks (AfterAgent exit 2 = retry).
- **Idea:** keep the M4.8 adapter thin; `doctor` warns consumer accounts it is retired; retarget effort to Antigravity (R-AGT-01).

#### G4. Antigravity CLI (`agy`, Google) — Gemini CLI's successor
- **URL:** https://antigravity.google/docs/getting-started?tab=cli · hooks `/docs/hooks` · proprietary · GA ~I/O 2026-05 [V docs]
- **What it is:** Go binary sharing a harness with the Antigravity 2.0 app [U]; Ctrl+R review, Y approve; `/goal`, `/schedule`, `/browser`, `/hooks`; Python SDK `google-antigravity` [V].
- **Hooks [V]:** `SessionStart`, `PreToolUse`, `PostToolUse`, `PreInvocation`, `PostInvocation`, `Stop`; config `.agents/hooks.json`, `~/.gemini/config/hooks.json`, `~/.gemini/antigravity-cli/settings.json`, plugin `hooks.json`; camelCase stdin `conversationId`, `workspacePaths`, `transcriptPath`, `artifactDirectoryPath`, `modelName`; Stop adds `terminationReason`, `fullyIdle`, `error`; outputs `decision` (PreToolUse), `terminationBehavior` (PostInvocation). Migration: `agy plugin import gemini`.
- **Missing:** **no Notification/permission hook** — "blocked" must come from OSC 7501 (unknown) or heuristics.
- **Idea:** move this adapter ahead of Aider/Goose/Cursor/Copilot; map `Stop.fullyIdle=true` → idle, `PreInvocation` → working; resume on `conversationId`; M0-style spike for OSC 7501 and blocked detection (R-AGT-01).
- **Update [V 2026-12-16]:** `google-antigravity/antigravity-cli` 3,754★ (no licence reported), **1.5.32 (2026-12-16)** (1.5.26 was checked 2026-12-08: weekly bumps, so re-run the fixture check on each); hooks page still six events and no Notification, permission or UserPromptSubmit event; a Gemini API-key path (`modelProvider: gemini` with `GEMINI_API_KEY`) and enterprise paths (Gemini Enterprise seat or pay-as-you-go; ADC headless) are now described [S, search of antigravity.google/docs/cli/install; an older issue saying API keys are unsupported is closed]. The live OSC 7501 check was not re-run; the blocked signal still depends on the opt-in `AGY_CLI_OSC7501=on`.
- **Update [V 2026-11-11]** (https://antigravity.google/docs/hooks): still six events and **still no permission or notification event**. But the page gives a way in: `PreToolUse` and `PostToolUse` take matchers, and the tools that ask the user are themselves matchable — **`ask_question`** and **`ask_permission`** — as are the subagent tools `invoke_subagent`, `define_subagent`, `send_message` and `manage_subagents`. `PreToolUse` can answer `"ask"` (prompt, respecting "Always Allow") or `"force_ask"` (always prompt). The page also says hooks in `~/.gemini/antigravity-cli/settings.json` are **not** loaded, which contradicts the config list above; the locations are `.agents/hooks.json`, `~/.gemini/config/hooks.json`, or a plugin's `hooks.json`. Antigravity is listed as a first-party AG-UI integration and is in the ACP registry [V].
- **Ideas (2026-11-11):** → R-AGT-11 (blocked from a `PreToolUse` matcher on the asking tools).
- **Checked live [V 2026-12-08, 1.5.26, macOS arm64, signed in]** (the facts in full are SPEC §20.3b; fixtures in `crates/ptyro-agents/tests/fixtures/agy-1.5.26`):
  - **OSC 7501 answers the 2026-11-11 question.** With `AGY_CLI_OSC7501=on` it sends idle, working, `done`, `blocked:kind=permission` ("Approve Bash: <cmd>") and `blocked:kind=auth`. That is the blocked signal; R-AGT-11's matcher isn't needed.
  - **A plugin folder works.** `~/.gemini/config/plugins/<name>/` (`plugin.json`, `hooks.json`, `mcp_config.json`) is found and enabled without asking, and its hooks and MCP server run. `--settings` takes no `hooks` key, and nothing adds hooks to one launch, so the folder is global.
  - **Hook timing and output.** `SessionStart` comes with the first prompt, not at start. `UserPromptSubmit` never fired; the turn's first `PreInvocation` carries `lastUserInput`. A `PreToolUse` answering `{}` denies the tool, and empty output is no opinion. A `PreInvocation` answering `injectSteps[].systemMessage` reaches the model.
  - **Per-launch settings.** `--settings` takes `permissions.allow` (`mcp(<server>/*)`) and `trustedWorkspaces`, for that session only.
  - **Sign-in and usage.** `agy usage --json` is the sign-in check (exit 1 signed out) and gives the 5 h and weekly quotas.
  - **One account per user.** `ANTIGRAVITY_GEMINI_DIR` and `ANTIGRAVITY_APP_DATA_DIR` relocate nothing; only `HOME` moves `~/.gemini`.
  - **Promoted:** built in again as `agy`, at Claude's level (owner, 2026-12-08): ROADMAP AGY, R-AGT-01.

#### G5. OpenCode (anomalyco, formerly sst)
- **URL:** https://opencode.ai/docs · MIT · ≈218k★, v1.19.3 [V]; **[V 2026-12-16]: 233,554★, v2.5.1 (2026-12-09) is now what GitHub calls latest** (v1.19.5 no longer is)
- **Integration surface [V]:** `opencode serve` (`--port` 4096, `--hostname`, `--mdns`, `--cors`); `GET/POST /session`, `/session/:id`, `POST /session/:id/message`, `POST /session/:id/prompt_async` (204), `/abort`, `GET /event` SSE (first `server.connected`), `GET /global/event`; OpenAPI at `/doc`; `OPENCODE_SERVER_PASSWORD/USERNAME`. Plugin events `session.created|compacted|deleted|diff|error|idle|status|updated`, `permission.asked|replied`, `tool.execute.before|after`, `tui.toast.show`, `tui.prompt.append`, `file.edited`, `command.executed`. `opencode acp` [U]; opentui emits OSC 7501 [U].
- **Idea:** M4.9 already matches; add `session.diff` → live diff badge and `/global/event` for one SSE stream per server. **Kilo now runs on the OpenCode server** — the driver gains value.
- **Update (2026-11-11):** 226,115★; v1 is at **1.19.5** (2026-10-28, what the GitHub API calls latest) and **v2 at 2.2.7** (2026-11-10), seven v2 releases in two weeks [V, https://github.com/anomalyco/opencode/releases]. OpenCode 2.0 launched on 2026-10-12 [S, several third-party write-ups]: one background server shared by the terminal, web and desktop apps, a rebuilt API, **background subagents** (`background: true` returns at once and notifies the parent when the child finishes; a child can use a different model; default nesting depth one; the tool is `subagent`, not v1's `task`), "Code Mode" and an SDK. From the v2 release notes [V]: `opencode run` waits for background shells, subagents and image jobs before exiting (2.2.6); opt-in MCP connection sharing (`pool: true`); **schedules that fire once across several server processes** (2.2.4); an experimental bytecode VM for Code Mode; TUI plugins must move to OpenTUI 0.8; a separate `process-daemon` component at v0.5.0. "OpenCode V2" is its own entry in the ACP registry. A security fix for remote MCP OAuth that could run PowerShell on Windows and WSL is reported in 1.18.33 without a CVE [S]. R-BOOT-03 stands: the v1 driver does not speak v2.
- **Update [V 2026-12-16]** (https://github.com/anomalyco/opencode/releases): v2.4.6 (12-08), **v2.5.0 and v2.5.1 (12-09)**; 2.5.0 pools one MCP connection per remote server across directories (for servers using the MCP 2026-07-28 protocol, so OpenCode at least speaks it), stricter `plugin.use` policy, `process-daemon-v0.6.1`. **New: `opencode-native`, an official Rust terminal client** (`cli-rs-v0.1.0-preview.1` to `.6`, 2026-12-08 to 12-11): "looks and works like the opencode TUI, uses the same server (bundled)", a unified subagent popup (Subagents, Shell, Scripts, Terminals tabs), bundles `opencode 2.5.1`, Linux x64 tested only, `opencode-native update`. A separate Rust desktop client "OpenCode Rune" (`anomalyco/opencode-rune`, 2,977★, early build 2026-11-28 [S]). **Effect:** a ptyro adapter that talks to the server stays stable, but one that screen-matches the TUI must handle two TUIs. The 2.0 launch date 2026-10-12 remains third-party only [S].

#### G6. Kilo CLI (Kilo Code) — OpenCode fork [V]
- **[V 2026-12-16]:** Kilo-Org/kilocode 28,326★, MIT, **v7.9.0 (2026-12-15)**; still on the OpenCode server (not re-read).
- `kilo run --auto` (exit 0 / 124 timeout / 1), `kilo serve`, `kilo acp`, `kilo session|export|import|stats`; modes Architect/Ask/Debug/Orchestrator; **`/resume-claude` and `/resume-codex` import Claude/Codex transcripts** [V].
- **Idea:** parameterise the OpenCode adapter by binary + config dir to cover Kilo; consider cross-agent conversation handoff (export transcript, seed another agent) (R-AGT-08).

#### G7. Crush (Charm)
- **URL:** https://github.com/charmbracelet/crush · **FSL-1.1-MIT [V 2026-12-16, LICENSE.md header; the API shows NOASSERTION]** (not OSI open source until the MIT-future date) · v0.98.1 (2026-10-09) [V]; **v1.0.0 (2026-12-10)** [V 2026-12-16], 29,735★ — v0.98.0 added **OSC 7501** (not re-verified in 1.0.0 [U]); v0.95 Plan Mode; headless `crush run`; 1.0 adds its own docs site (crush.charm.land) and "real terminals" (agent and user share an interactive PTY docked above the editor).
- **Idea:** the generic adapter should promote *any* OSC 7501 emitter to confident status with no bespoke adapter (R-STA-01).

#### G8. GitHub Copilot CLI
- **URL:** https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-hooks-reference · ACP public preview since 2026-01-28 [V]
- **Hooks [V]:** `sessionStart`, `sessionEnd`, `userPromptSubmitted`, `userPromptTransformed`, `preToolUse`, `postToolUse`, `postToolUseFailure`, `permissionRequest`, `agentStop`, `subagentStart`, `subagentStop`, `errorOccurred`, `preCompact`, `notification` (camelCase + PascalCase aliases); fields `sessionId`, `timestamp` (ms), `cwd`, `transcriptPath`, `source`, `agentId`, `parentAgentId`; locations `~/.copilot/hooks/*.json` (`$COPILOT_HOME`), `.github/hooks/*.json`, `.github/copilot/settings.json` — and **it also reads `.claude/settings.json` / `.claude/settings.local.json` hooks**. **[V 2026-12-16]:** still 14 events with the same names; the config list now also names policy files (`/etc/github-copilot/policy.d/*.json`, the Windows registry), `.github/hooks/*.json`, inline `.github/copilot/settings.json` and `.claude/settings.json` (the watch-out stands); github/copilot-cli 11,582★, v1.0.128 (2026-12-16).
- **Gotcha:** ptyro must keep Claude hooks out of repo `.claude/settings.json` (it already does — `data/integrations/`).
- **Idea:** cheap adapter: `COPILOT_HOME` per profile, inject `hooks/*.json`, map `permissionRequest`/`notification` → blocked, `agentStop` → idle (R-AGT-01).

#### G9. Cursor CLI (`agent`)
- **URL:** https://cursor.com/docs/cli/overview [V]: `agent -p`, `--model`, `--mode` Agent/Plan/Ask, `--plan`, `--sandbox`, `--continue`, `--resume="<chat-id>"`, `agent ls`, `agent resume`; prefixing a prompt with `&` hands it to a cloud agent.
- **[S forum 2026-12-16]:** a thread asking for OSC 7501 says "on our radar, no ETA"; the CLI has no hook while the agent waits for approval; hooks load from `~/.cursor/hooks.json` and `.cursor/hooks.json`; late-2026 reports of hooks failing to load on macOS (2026.11.05) and in Windows Git Bash. The product is now being renamed Grok Build (B13, G19).
- **Hooks [U, forum]:** CLI fires `beforeShellExecution`, `afterShellExecution`, `afterFileEdit`, `postToolUse`, `stop`, `sessionStart`; not `afterAgentResponse`/`afterAgentThought`; `--output-format stream-json` result event has token usage.
- **Idea:** `stop` → idle, `beforeShellExecution` → working; heuristic blocked; record `&` cloud handoff as an event.

#### G10. Droid (Factory)
- **URL:** https://docs.factory.com/reference/hooks-reference [V]: **Claude-compatible hooks** (`PreToolUse`, `PostToolUse`, `UserPromptSubmit`, `Notification`, `Stop`, `SubagentStop`, `PreCompact`, `SessionStart`, `SessionEnd`), same field names, `~/.factory/hooks.json`, `.factory/hooks.json`, accepts `${CLAUDE_PLUGIN_ROOT}`; `droid exec --output-format text|json|stream-json|stream-jsonrpc`.
- **Idea:** near-zero-cost adapter reusing the Claude payload parser (R-AGT-01).

#### G11. Amp · G12. Kimi Code CLI · G13. Qwen Code · G14. Goose · G15. Aider · G16. Warp Agent CLI (brief, mostly [U])
- **Droid, Amp, Warp Agent CLI:** not re-verified 2026-12-16.
- **Amp:** `amp --execute --stream-json`; thread continuation; server-side threads; no confirmed status hooks → generic adapter + thread-id capture.
- **Kimi Code CLI:** `--wire` protocol; `kimi acp` → cover via the M10 ACP client. **RENAMED [V 2026-12-16]:** the Python `MoonshotAI/kimi-cli` (11,378★) is **archived** ("replaced by Kimi Code CLI"; "existing installations ... will stop working"); the successor is `MoonshotAI/kimi-code` (8,451★, MIT; desktop release `kimi-code-desktop@1.7.1` on 2026-12-15). The `kimi --wire` / `kimi acp` surface named here is the old binary's; whether the new CLI keeps it was not verified [U].
- **Qwen Code:** (31,411★, Apache-2.0, `sdk-typescript-v0.1.55` on 2026-12-15 [V 2026-12-16]; not re-read otherwise) Gemini CLI fork with Gemini-style hooks (+ HTTP/function/async types); free OAuth tier ended 2026-04-15 → parameterised Gemini adapter.
- **Goose** (Apache-2.0, AAIF; repo `aaif-goose/goose`, formerly `block/goose`; **57,756★, v1.63.0 (2026-12-10)** [V 2026-12-16]): ACP server; hooks with PreToolUse denial (v1.36); `goose://resume` deep links; **recipes**; can itself use Claude Code / Codex as ACP providers. Session templates could borrow the recipe concept.
- **Aider:** **dormant, not just "maintenance mode"**: v0.86.0 on 2025-08-09 is the latest release (16 months), last push 2026-05-22, 50,487★ [V 2026-12-16]; single maintainer; no hooks → **downgrade to generic + prompt-regex profile**.
- **Warp Agent CLI** (`warp`, runs in any terminal [V]): persistent conversations, cloud handoff, multi-agent orchestration, credit tracking → generic adapter.

#### G17. ACP (Agent Client Protocol) — cross-cutting
- Registry launched 2026-01-28 (the protocol site dates its first registry release 2026-03-09); ~25–50 agents (one segment counted 44; **the agents page lists 58 on 2026-12-16, the registry page counted 45 on 2026-11-11, and the two counts may differ in scope**); Zed 1.0 (2026-04-29) headline feature; Microsoft "Intelligent Terminal" 0.1 (2026-06-02, a Windows Terminal fork with an ACP agent pane; **0.3.x by December and consuming OSC 7501, see C19**). **Schema v1.39.0 and v2 beta.8 on 2026-12-16** (F14). Claude adapter package name [U]: `@agentclientprotocol/claude-agent-acp` (cited in OpenHands docs) vs older `claude-code-acp`. → R-ACP-01.

#### G18. Installing, updating and logging in to the agents and tools (BOOT0) *(checked 2026-11-06)*
The version table (`crates/ptyro-agents/src/catalog.toml`, SPEC §24.1) holds these, with the same
marks. [V] = the vendor's current docs, or the program run here; [S] = the vendor's installer
script or a third-party write-up; [U] = nothing documents it.

| Item | Recommended install (2026-11-06) | Update | Installed version | Newest version from | Needs | Login / confirmed by |
|---|---|---|---|---|---|---|
| Claude Code | native installer: `curl -fsSL https://claude.ai/install.sh \| bash`; Windows x64/ARM64 `irm https://claude.ai/install.ps1 \| iex`, no admin [V code.claude.com/docs/en/setup] | background auto-update; `claude update` [V] | `claude --version` → `2.1.319 (Claude Code)` [V] | `https://downloads.claude.ai/claude-code-releases/latest`, plain text (2.1.319; `stable` 2.1.311) [S: install.sh] | Git for Windows recommended on Windows (Bash tool) [V]; npm form needs Node 22+ [V] | `claude auth login` / `claude auth status` (exit 1 logged out) [V, 2.1.319] |
| Codex | standalone installer: `curl -fsSL https://chatgpt.com/codex/install.sh \| sh`; Windows `irm https://chatgpt.com/codex/install.ps1 \| iex` [V learn.chatgpt.com/docs/codex/cli, README] | run the installer again [V]; `codex update` [V, 0.162.1] | `codex --version` → `codex-cli 0.162.1` [V] | `https://releases.openai.com/codex/channels/latest`, GitHub-release JSON, `tag_name` `rust-v0.167.0` [S: install.sh] | none (npm form needs Node); git 2.23+ for PR helpers [V docs/install.md] | `codex login` / `codex login status` (exit 1 logged out) [V, 0.162.1] |
| Antigravity (`agy`) | `curl -fsSL https://antigravity.google/cli/install.sh \| bash`; Windows `irm https://antigravity.google/cli/install.ps1 \| iex` (into `%LOCALAPPDATA%\agy\bin`) [V antigravity.google/docs/getting-started] | background self-updater, `AGY_CLI_DISABLE_AUTO_UPDATE=true` stops it [V docs/cli/troubleshooting]; `agy update` [S: realpython, computingforgeeks] | `agy --version` [V] | `https://antigravity-cli-auto-updater-974169037036.us-central1.run.app/manifests/<os>_<arch>.json` → `{version, url, sha512}` (1.5.2) [S: install.sh/.ps1] | none | sign-in on first `agy` run (browser, or paste a code over SSH) [V docs/install]; no status command [U] |
| OpenCode 1 | `curl -fsSL https://opencode.ai/install \| bash` (into `~/.opencode/bin`); Windows: WSL recommended, else `npm install -g opencode-ai` [V docs.opencode.ai] | `opencode upgrade` [V docs/cli] | `opencode --version` [V] | npm registry `opencode-ai/latest` (1.19.5) [V; the installer reads it] | Node on Windows (npm), minimum unnamed [U] | `opencode auth login` / `opencode auth list` [V]; whether `auth list` fails when empty [U] (2026-11-07: so ptyro doesn't use it to confirm a login; BOOT4) |
| Gemini CLI (API-key, enterprise) | `npm install -g @google/gemini-cli` [V geminicli.com/docs/get-started/installation] | `npm install -g @google/gemini-cli@latest` [V] | `gemini --version` → `0.33.0` [V] | npm registry `@google/gemini-cli/latest` (0.67.0) [V] | Node.js 20+ [V docs, `engines`]; macOS 15+, Windows 11 24H2+, Ubuntu 20.04+ [V] | run `gemini`, choose Google / `GEMINI_API_KEY` / Vertex [V]; no status command [U] |
| git | apt `apt-get install git`, dnf `dnf install git`, macOS `brew install git` or `xcode-select --install`, Windows `winget install --id Git.Git -e --source winget` [V git-scm.com/install] | its package manager | `git --version` | not checked (design) | — | — |
| GitHub CLI | GitHub's apt/dnf repositories (docs warn Debian/Ubuntu community 2.45.x/2.46.x are broken), `brew install gh`, `winget install --id GitHub.cli --source winget` [V cli/cli docs/install_*.md] | `sudo apt install gh`, `sudo dnf update gh`, `brew upgrade gh`, `winget upgrade --id GitHub.cli --source winget` [V] | `gh --version` | GitHub `cli/cli` releases/latest (v2.103.3) [V] | — | `gh auth login --web` / `gh auth status` (exit 1 logged out) [V, 2.57.0] |
| Node.js | nodejs.org build `node-v<v>-<os>-<arch>.<tar.xz\|zip>` + `SHASUMS256.txt` [V nodejs.org/dist]; `brew install node` (26.13.0) [V formulae.brew.sh]; `winget install -e --id OpenJS.NodeJS.LTS` [S: in winget-pkgs, not on nodejs.org]; distro `nodejs` [S] (Ubuntu 24.04's is 18.x) | its package manager | `node --version` → `v24.13.0` | `https://nodejs.org/dist/index.json`, newest with `lts` ≠ false (26.13.0 "Lithium", above 27.0.0-alpha) [V] | — | — |

- **Changed since the design (2026-11-06):** Codex's docs now lead with the standalone installer,
  not npm, so Codex no longer needs Node.js [V]. OpenCode 2 (`@opencode/cli` 2.2.6,
  `opencode.ai/v2/install`) is beta and its server API breaks v1 integrations [S:
  v2.opencode.ai/docs/migrate-v1, third-party]; OpenCode 1 and 2 share the `opencode` command
  [V docs.opencode.ai] (R-BOOT-03).
- **Moving between installers (BOOT7, checked 2026-11-07):** settings and logins live in the
  home, which no installer touches, so moving an agent from npm, Homebrew or WinGet to the vendor's
  installer keeps them. Claude Code: `~/.claude`, `~/.claude.json`; its docs uninstall each method
  (`npm uninstall -g @anthropic-ai/claude-code`, `brew uninstall --cask claude-code`, `winget
  uninstall Anthropic.ClaudeCode`) and remove the configuration in a separate, warned step [V
  code.claude.com/docs/en/setup]; "if `claude` still runs afterward, you likely have a second
  installation" [V]. Codex: `~/.codex/config.toml` [V learn.chatgpt.com config-basic]; `auth.json`
  in `CODEX_HOME` [S: the binary, SPEC §10.10]; npm's and Homebrew's uninstall forms are those
  tools' own [S]. Where the vendors' installers put the copy: Claude Code `~/.local/bin/claude`
  linking into `~/.local/share/claude/versions/` [V setup page]; Codex `~/.local/bin/codex`
  linking into `$CODEX_HOME/packages/standalone/current/…`, on Windows a junction from
  `%LOCALAPPDATA%\Programs\OpenAI\Codex\bin` into the same tree [S 2026-11-07: the vendor's scripts install.sh and
  install.ps1]. Gemini CLI `~/.gemini` [S]; OpenCode `~/.config/opencode`, auth under
  `~/.local/share/opencode` [S: the docs name neither]. Facts in SPEC §20.15; the table's `keeps`
  and `uninstall`.
- **WinGet packages present (winget-pkgs, 2026-11-06):** `Anthropic.ClaudeCode` 2.1.317,
  `OpenAI.Codex` 0.166.0, `Git.Git` 2.56.0.4, `GitHub.cli` 2.103.3, `OpenJS.NodeJS.LTS` 26.13.0 [V].

#### G19. Grok Build TUI and Agent Dashboard (SpaceXAI) *(added 2026-12-16)*
- **URL:** https://github.com/xai-org/grok-build · https://x.ai/cli · https://docs.x.ai/build/features/worktrees · https://grok.com/news/agent-dashboard · Apache-2.0 first-party code, the repo is synced periodically from a monorepo with **no external contributions** · macOS, Linux and Windows binaries
- **Maturity [V 2026-12-16]:** 28,302★ (API), pushed 2026-09-29; versioning is not stated in the repo (v1.0.52 is cited elsewhere [S]); the Agent Dashboard was published 2026-06-15; since 2026-11-30 the TUI is the "terminal companion" of the renamed Cursor app and runs Cursor's agent harness [S] (B13).
- **What it is:** a terminal coding agent (Rust; headless/CI, ACP, MCP, skills, plugins, hooks, sandbox). `grok -w` worktrees under `~/.grok/worktrees/<repo>/<name>`, started from HEAD with uncommitted changes, **manual cleanup through `grok worktree gc --max-age` and `rm`**, `/fork --worktree`, subagents in worktrees; sessions saved under `~/.grok/sessions/` with `grok sessions list|search|delete` and `grok export`. **`grok dashboard`** (`Ctrl+\` in a session): sessions sorted by state with waiting-for-input first, grouping by directory (`Ctrl+S`), peek and reply, inline approvals answered with arrows or numbers, dispatch of new sessions with a model, plan mode and auto-approve; closing it leaves sessions running [V docs and announcement].
- **Special:** the same vendor owns a GUI (Cursor/Grok Build desktop), the TUI and cloud agents, and the TUI emits OSC 7501 (1.0.52 [S]).
- **Gaps (positive):** a dashboard of agents inside the agent itself; sandbox profiles that refuse worktree creation up front.
- **Weaknesses vs ptyro:** Grok-harness sessions only (other agents' sessions in the dashboard not documented); no cross-agent daemon; no profiles or identity isolation; no safe-removal matrix (cleanup is a manual `gc`).
- **Ideas:** none new; confirms the dashboard shape. `grok worktree gc` shows the "gc" naming converging.

#### Adjacent tooling

| Tool | URL | What it is | Integration / idea |
|---|---|---|---|
| **ccusage** | github.com/ccusage/ccusage (MIT, very active; **moved from `ryoppippi/ccusage`** [V 2026-12-16]: 19,919★, v20.1.3 on 2026-12-09) | `daily\|weekly\|monthly\|session\|blocks\|statusline`, `--json`, `--offline`; parses local logs of ~18 agents (Claude, Codex, OpenCode, Amp, Droid, Goose, Kilo, Kimi, Qwen, Copilot, Gemini, Antigravity…) | **Don't reimplement log parsing:** shell out to `ccusage … --json` per profile config dir for history; live numbers from statusline / app-server (R-USE-01). |
| **Claude-Code-Usage-Monitor** | github.com/Maciek-roboblog/Claude-Code-Usage-Monitor (MIT, v4.0.0; 8,834★, v4.0.2 on 2026-12-16) | Live TUI; custom plan derives a **P90 limit** from the last 192 h; burn rate; predicted expiry; `--data-paths` per Claude dir; `--statusline` reads official `rate_limits` | Steal P90 soft limits and "at this burn you hit the 5 h cap at 14:20"; per-profile windows. |
| **ccstatusline** | github.com/sirmalloc/ccstatusline (MIT, v2.2.32; 13,800★, v2.2.34 on 2026-11-06) | Widget vocabulary: block/reset timers, cost/hour, context bars, weekly per-model usage, powerline | Borrow vocabulary for `ptyro status-line`; the relay must **chain** to it, not replace it. |
| **Claude Code sandbox / `@anthropic-ai/sandbox-runtime` (`srt`)** | code.claude.com/docs/en/sandboxing | macOS Seatbelt; Linux/WSL2 **bubblewrap + socat** (+ seccomp); Bash-only scope; network proxy with empty allowlist; AppArmor profile needed on Ubuntu 24.04+ | Wrap the **whole agent PTY** in `srt`/bwrap — a light sandbox tier for any agent; `doctor` checks bwrap/socat/AppArmor (R-SEC-05). **2026-11-11 [V]:** now at github.com/anthropics/sandbox-runtime (Apache-2.0, 7,083★, "Beta Research Preview"; the 2026-12-16 check found `anthropic-experimental/sandbox-runtime` at 7,554★, so the path may have moved again [U]); its README says it sandboxes "agents, local MCP servers, bash commands and arbitrary processes" (`srt <command>`; prefix an MCP server's command with `srt`). **Windows alpha:** a dedicated `srt-sandbox` local user, a WFP egress fence keyed on its SID, a write-restricted token and ACEs on the working tree, after a one-time elevated install. Unlisted destinations can go to an `ask` callback; allowed hostnames that resolve to loopback, link-local or cloud-metadata addresses are blocked; on Linux `allowUnixSockets` paths are ignored because seccomp cannot filter by path. The proxy limits where traffic goes; it does **not** inject credentials. |
| **Docker Sandboxes (`sbx`)** | docs.docker.com/ai/sandboxes | microVM per agent (Claude, Codex, Copilot, Cursor, Devin, Droid, Gemini, Kiro, OpenCode, Shell); `docker sandbox` deprecated for `sbx`; Linux support unconfirmed | `sandbox = "sbx"` backend: spawn `sbx run <agent>` in the PTY, OSC 7501 passes through (R-SEC-05). **2026-11-11:** Linux is confirmed [V, github.com/docker/sbx-releases]: a `.deb` for Ubuntu and an `.rpm` for Rocky Linux 8, with the user in the `kvm` group; macOS by Homebrew, Windows by WinGet or MSI; proprietary (v0.57.0 on 2026-12-16 [V]; the credential proxy was not rechecked). Reported, not seen on Docker's own page [S]: a **credential proxy that injects API keys as headers so the keys never enter the sandbox**; a runtime for GitHub Agentic Workflows since gh-aw 0.82.9 (2026-07); cloud sandboxes "experimental" as of v0.45.0. → R-SEC-06. |
| **agentbox** [S] | github.com/madarco/agentbox | A sandboxed VM per agent, local Docker or cloud (Hetzner, Daytona, Vercel, E2B), "sub-second checkpoint starts" | The same execution-target choice as B16; nothing new for ptyro beyond R-SEC-05. |
| **OrcaReplay** [S] | github.com/Continuum-AI-Corp/OrcaReplay | Records an agent at the process and socket boundary (model traffic, shell exit codes, per-turn file changes, MCP JSON-RPC on one timeline), replays offline or forks from a checkpoint onto another model | ptyro records the terminal, not the model traffic; a timeline that joins both is the gap (R-OBS-04). |
| **aGiTrack** [S] | github.com/core-aix/agitrack | Commits each agent turn to git with the prompt, model and that turn's token cost in the message | Per-turn cost beside ptyro's per-turn checkpoints (R-OBS-04). |
| **container-use (Dagger)** | github.com/dagger/container-use (Apache-2.0, experimental; 4,118★, last release v0.4.2 2025-08-19, pushed 2026-12-07) | MCP server: container + git branch per environment; `container-use stdio` | Light "MCP-isolated" workspace option; weaker than PTY-in-container. |
| **asciinema 3** | blog.asciinema.org/post/three-point-o (2025-09-15) | Rust rewrite; **asciicast v3** (relative intervals, `term` group, `exit` event, `#` comments); `asciinema stream -s/-r`; headless rec | `ptyro export --asciicast` should target **v3** with status changes as markers; `ptyro stream` speaking asciinema's live protocol = free view-only sharing (R-OBS-03). |
| **Claude Code OTel** | code.claude.com/docs/en/monitoring-usage | see G1 | **Local OTLP/HTTP receiver in the daemon**; inject `OTEL_*` with `OTEL_RESOURCE_ATTRIBUTES=ptyro.session=<id>,ptyro.profile=<p>`; chain to the user's endpoint (R-OBS-01). |
| **CCS** | github.com/kaitranntt/ccs (MIT, ≈2.9k★; 2,917★, pushed 2026-12-11) | Multi-account + multi-provider manager for Claude Code/Droid/Codex; CLIProxy routing to GLM, OpenRouter, Ollama, llama.cpp | Overlaps ptyro profiles; `profile adopt` could import CCS; **"provider via proxy" profiles** (`ANTHROPIC_BASE_URL`) as a first-class profile field (R-PRF-04). |

asciinema: 18,037★, v3.2.1 (2026-06-16) [V 2026-12-16]. The install table above is dated 2026-11-06 and was not rechecked (native Claude Code is 2.1.349 and Codex 0.178.0 as of 2026-12-16).

**Watch-outs:** Codex hook trust is hash-pinned · Copilot reads `.claude/settings.json` hooks · each `CLAUDE_CONFIG_DIR` runs its own supervisor · Codex app-server is experimental.

---

### H. Chat clients and conversation history *(added 2026-10-29, for ROADMAP CHAT / SPEC §22; ptyro's chats were removed 2026-12-08, ROADMAP CHAT8: the facts below stand as research)*

> **Headline (2026-10-29):** every chat app models history as either a **tree** (parent links and a
> current leaf: Open WebUI, `llm`) or **copies** (a fork is a new conversation: Codex `thread/fork`,
> gptme, LibreChat, ChatGPT's branch). Search is FTS (`llm`) or a title match (Codex
> `thread/list searchTerm`); nobody in the list does meaning search by default. None lets a chat
> **change agent** or lives **across machines** — ptyro's two openings. Only one pass of research,
> mostly secondary sources: re-check the [S] items before relying on them.
> **2026-12-16:** mostly unchanged. llm 0.38 (2026-11-17, 12,957★, Apache-2.0); Open WebUI 161,247★ (v0.14.0; the API reports NOASSERTION for a custom licence [U]); LibreChat 48,281★ (MIT); gptme 4,510★ (v0.39.0); Zed 97,038★, v1.33.0 (the 1.9.0 in-thread search below is just old). ptyro removed its chats on 2026-12-08, so this section is low priority.
#### H1. Claude desktop / claude.ai
- **URL:** support.claude.com/articles/11817273 · **Class:** first-party chat · proprietary
- **Maturity [V 2026-10-29]:** memory on web, desktop and mobile
- **What it is:** chats and projects. Memory is scoped per project and its summary refreshes about every 24 h; Claude can search past chats, but not those inside projects (switchable off). **Incognito** chats (ghost icon) are not saved, not remembered and not searchable. Claude Code's desktop app adds a **side chat** (Cmd+;) that reads the main thread and never writes back; the terminal's `/btw` is a tool-less overlay [S].
- **Gaps (positive):** incognito, side chats and per-project memory are the vocabulary users expect.
- **Weaknesses vs ptyro:** one vendor, one account per app; no multi-machine.
- **Ideas:** → R-CHAT-04, R-CHAT-05, R-CHAT-16. "Retry as a new branch" in Claude desktop: [U], not confirmed in the vendor's own docs; third-party sources say claude.ai has had edit and retry branches with arrow switching for over a year [S 2026-12-16], a sidebar fork request for Claude Desktop (May 2026) is listed closed with shipped status unknown, and ChatGPT's "Branch in new chat" (launched about 2025-09) is confirmed [S].

#### H2. ChatGPT and the Codex desktop app
- **URL:** learn.chatgpt.com/docs/app-server · **Class:** first-party · proprietary
- **Maturity [S 2026-10-29]:** ChatGPT "branch in new chat" announced 2025-09-05 (web first); Codex side chats July 2026
- **What it is:** a branch copies the history up to a chosen message into a new chat and leaves the original. Codex's app-server has `thread/fork` (copies stored history to a new id; `lastTurnId` truncates; `ephemeral:true` keeps it in memory) **[V]**, `thread/list` (cursor paging; filters `archived`, `isPinned`, `cwd`, `searchTerm` = a case-sensitive title match, not full text) **[V]**, `thread/name/set`, `thread/archive`, `thread/delete` **[V]**. Codex side chats start from selected transcript text [S].
- **Gaps (positive):** fork at any turn; archive and pin as first-class thread state.
- **Weaknesses vs ptyro:** title-only search; forks are copies with no tree.
- **Ideas:** → R-CHAT-02, R-CHAT-04, R-CHAT-06.

#### H3. Zed (agent panel threads)
- **URL:** zed.dev/docs/ai/agent-panel · **Class:** editor
- **Maturity [S 2026-10-29]:** threads in a SQLite file (`threads.db`, zstd-compressed blobs); in-thread search (Cmd+F) in 1.9.0 (June 2026)
- **What it is:** threads with a history view.
- **Ideas:** a single SQLite file for the whole history works at editor scale → R-CHAT-01 (ptyro uses its own `chat.db`).

#### H4. `llm` (Simon Willison)
- **URL:** llm.datasette.io/en/stable/logging.html · **Class:** CLI · Apache-2.0
- **Maturity [V 2026-10-29]**
- **What it is:** every prompt and response logged to SQLite: legacy `conversations` / `responses`, now content-addressed, hash-linked `threads`, `turns`, `messages`, `parts`. `llm logs -q` uses **FTS5** (`responses_fts`, `turn_search_fts`), indexes only typed prompts and responses (not tool output or reasoning), and weights prompt matches above response matches.
- **Ideas:** → R-CHAT-07 (what to index, how to weight), R-CHAT-01 (parent chains).

#### H5. Open WebUI, LibreChat, gptme, Goose
- **Open WebUI [V]:** a message **tree**: `parentId`, `childrenIds`, `history.currentId` marks the active branch (docs.openwebui.com/reference/api-flow). → R-CHAT-02.
- **LibreChat [V]:** **fork** makes a new conversation from a message, three modes: direct path only, related branches, everything to and from here (default) (librechat.ai/docs/features/fork). → R-CHAT-02.
- **gptme [S]:** a folder per conversation (`conversation.jsonl`, `config.toml`, `branches/`); fork copies the folder.
- **Goose [S]:** sessions in SQLite (`sessions`, `messages`), migrated from JSONL; sessions can be forked.
- **Not verified [U]:** aichat, mods, oterm, Elia, Msty, Cursor chat history, Aider, the Gemini app, the ChatGPT desktop app.

#### H6. The agents' own history (what ptyro could import, CHAT5)
- **Claude Code [V 2026-10-30]:** `~/.claude/projects/<encoded-cwd>/<session-id>.jsonl`, append-only; lines carry `type`, `uuid`, `parentUuid`, `sessionId`, `cwd`, `timestamp`. Titles are lines of their own: `custom-title`, `ai-title`, older `summary` (SPEC §20.8).
- **Codex [V 2026-10-30]:** JSONL rollouts at `~/.codex/sessions/YYYY/MM/DD/rollout-<time>-<id>.jsonl`, moved to `archived_sessions/` when archived; titles in `session_index.jsonl` (`thread_name`) (SPEC §20.8).
- **Gemini CLI [S 2026-10-30, 0.66.0's source]:** `~/.gemini/tmp/<project>/chats/session-*.jsonl` (JSONL with `$rewindTo`/`$patch`/`$set` records since 0.66; a legacy `.json` before); `--list-sessions`, `--resume latest|index|id` [V].
- **ACP [V]:** `session/list` (capability `sessionCapabilities.list`; `cwd`, `cursor`), `session_info_update` (`title`, `updatedAt`), `session/load` (replays), `session/resume` (reconnects without replay; RFD completed 2026-04-22 [S/V]); `session/fork` is unstable and not in the spec yet [S].
- **Ideas:** → R-CHAT-12. The point of ADR 19 is that ptyro does not depend on any of these.

---

### I. Knowledge bases and agent memory *(added 2026-11-19, for the owner's knowledge-base brainstorm)*

> **Headline (2026-11-19):** three shapes exist. **Retrieval over raw history** (orch, claude-mem):
> chunk what happened, search it by words and meaning, hand the agent pointers. **Extracted
> facts** (Codex memories, Claude's auto memory, mem0): an LLM pass turns sessions into a small
> set of statements, loaded at the start of a session. **A compiled wiki** (the "LLM wiki"
> pattern): an LLM keeps Markdown pages up to date from immutable sources. Nobody ties any of them
> to the place the work happens across agents, accounts and machines, which is what ptyro is.
> One pass: I1 read from its code, the rest from web searches (all [S]); the benchmark numbers are
> the vendors' own.
>
> **Update (2026-12-16):** the niche is now **crowded and commoditised**. claude-mem (123k★, no
> longer Claude-only), agentmemory (31k★), funes (Hugging Face; hybrid search with a cross-encoder
> reranker), NeptuneMemory (AWS), Codex memories (official, `memories_v2`) and Claude's auto memory
> all cover "remember my sessions" (I2, I3, I7–I10). ptyro cannot claim novelty on search over past
> sessions. What it can claim is sources the others lack (terminal shell commands, notes,
> documents, commits), per-profile separation, private sessions, redaction at one ingest function,
> and being tied to where the work runs. On raw retrieval quality (a reranker, per-turn incremental
> indexing) funes is ahead on paper, and ptyro has no published eval (R-KB-10). No benchmark here
> is independent.
#### I1. orch (willesq/orchestrator)
- **URL:** a local clone at commit `02e9f91` (2026-11-16); installed from a private Homebrew tap · **Class:** RAG memory daemon for Claude Code · Go 1.26 plus a Swift menu-bar app · **no LICENSE file**
- **Status [V 2026-12-16]:** unchanged: 1★, no licence, `main` still `02e9f91` (2026-11-16), latest release v0.46.3 (pushed 2026-11-30 per the API, not on `main`).
- **Maturity [V 2026-11-19, from the code]:** 852 commits since 2026-08-04, 595 of them in November, in practice one author; a Go rewrite of an earlier Python system; migrations, a coverage gate of 80% a file. macOS only.
- **What it is [V]:** `orchd` (gRPC on a Unix socket), `orch` (CLI, and the stdio MCP servers `rag` and `queue`), `orch-hook` (the agents' lifecycle hook).
  - **Store:** all memory text is chunks in **Qdrant** (a downloaded binary, v1.17.1): a dense vector and a sparse BM25 one. SQLite `orch.db` holds bookkeeping only. No entities, no graph, no typed memories: chunks keyed by a URI (`session://<id>/transcript`, `session://<id>/record`, `repo://`, `checkout://`, `file://`, web). The point id is `SHA1(uri#index)`, so writing a source again replaces it.
  - **Ingest:** one choke point (`rag.Service.IngestText`). The SessionEnd hook parses the transcript, redacts it and hands it to the daemon, which stores the transcript and a record; a background `claude -p --model haiku` replaces the record with a summary (Outcome / Decisions / Files / Open items, under 250 words, from the first 8 KB and the last 48 KB). Folders: `*.md` only, from registered repos, GitHub owners and checkouts; web pages on a schedule; docs an agent edits (PostToolUse). Chunks are at most 110 MiniLM tokens with 16 of overlap, split on Markdown headings.
  - **Retrieval:** all-MiniLM-L6-v2 (384 dimensions, ONNX Runtime) plus BM25, merged by RRF (k = 60, words weighted 0.5); type weights (a transcript 0.85), recency decaying to a floor of 0.85 over a 180-day half-life, at most 2 hits a source; project scope by tags (`repo:`, `checkout:`), the project first and then everything.
  - **Delivery:** the UserPromptSubmit hook prepends **at most 3 dated pointers**, past a score floor (0.25 for a question, 0.45 for a statement) and a topic "evidence" gate; MCP tools `rag_search`, `rag_ingest_text`, `rag_list_sources`, `rag_delete_source`; a resume brief after compaction.
  - **Provenance and privacy:** each chunk carries its writer, a trust tier a client can't set, its origin and a content hash; injected text is quoted as data. About 25 redaction rules, and a file with more than 25 hits is skipped as a keystore. "Memory spaces" (a collection per space, about 13k lines) is off by default. `orch rag eval` scores retrieval against a golden set.
- **Weaknesses vs ptyro:** no licence (ideas only, as always); Qdrant, ONNX Runtime and a logged-in `claude` are required; the parser reads Claude's JSONL only (Codex rollouts likely come out empty [U, inferred, not run]; Gemini's payload is marked unverified in its own source); folders give Markdown only; no consolidation across sessions, no forgetting, no contradiction handling; Slack and Teams connectors exist and never run; some design docs are stale against the code.
- **Ideas:** → R-KB-01 (one ingest choke point, provenance on every chunk), R-KB-06 (gated injection of a few dated pointers), R-KB-09 (redaction), R-KB-10 (a golden-set eval), R-KB-11 (ranking).
- **Update [V 2026-12-10, `github.com/willesq/orchestrator` `main`, pushed 2026-11-30] — Agent management & UI (`docs/ARCHITECTURE.md`, `docs/TASKS.md`, `docs/internals/{app,tasks,hooks}.md`, `internal/summarize`):**
  - **Clean-room headless summarizer (`session-summarizer`):** runs `claude -p --safe-mode --no-session-persistence --tools "" --system-prompt <fixed> --model haiku --output-format json` in a fresh empty temp dir (zero `CLAUDE.md`, zero hooks so no recursion, zero MCP, zero tools); feeds head 8 KiB (goal) + tail 48 KiB (current state), framed as untrusted data, producing `<250 words` across **Outcome / Decisions / Files and changes / Open items**. In `orch` this runs only after `SessionEnd`; ptyro can apply it *live* across interactive sessions (→ R-UX-52).
  - **Live Activity X-Ray (`GetTaskActivity` — "Commands, never descriptions"):** tails the last 4 MiB of a running Claude JSONL transcript on demand (nothing stored), pairing `tool_use` + `tool_result` by `tool_use_id` to surface counts of commands, reads, edits (with line churn), failures, slow durations, and risky commands (`git push`, `git reset --hard`, `gh pr merge`, `rm -rf` pinned in red), with `All / Commands / Files / Attention` filters and shell-command stripping of `cd`/`echo` boilerplate (→ R-UX-51).
  - **Pre-compact Resume Brief & per-session event streams:** `PreCompact` snapshots `{last_request, last_reply}`; `SessionStart(source=compact)` injects a deterministic Resume Brief (`cwd`, branch, uncommitted files, last 3 commits, last request/reply). `SubagentStop` appends a 200-byte redacted `{kind, source, summary}` entry to `<data>/events/<session>.jsonl` (noting Claude `SubagentStop` field-name drift in `orch` #158; subagent tool calls share parent `session_id` + add `agent_id`/`agent_type`; Codex names its agent tools `collaborationspawn_agent`/`collaborationwait_agent`).
  - **Orch.app Companion & AdaptiveSplit UI:** streams task changes (`WatchTasks`, 100 ms batching + 15 s liveness tick distinguishing `running`/`waiting`/`⚠ stalled`); narrows to a 380 pt docked companion column beside terminals and expands into an `AdaptiveSplit` master-detail view (→ R-UX-50).
  - **Read-only meta-agents & nonce-guarded reviews:** ships read-only `state-recovery` (reconstructs project state from git + progress files) and single-shot Haiku `dispatcher` (evidence-weighted model routing, forbidden from spawning sub-subagents). Adversarial PR reviews (`pr-verdict` → `adversarial-reviewer` + `adversarial-qa` + `exploit-finder`) require a per-run random nonce (`ORCH-VERDICT-BEGIN <nonce>`) so untrusted repo/PR text cannot forge a verdict (→ R-UX-53).
  - **Ideas (2026-12-10):** → R-UX-50, R-UX-51, R-UX-52, R-UX-53.
- **Update [V 2026-12-11, `main` at `02e9f91` (2026-11-16; the 2026-11-30 push GitHub reports is not on `main`), v0.46.3, 1★, still no LICENSE] — repositories and code (`docs/MEMORY.md`, `docs/SPACES.md`, `docs/RAG_SENSITIVITY_PLAN.md`, `docs/internals/memory.md` "Sources and docs"):**
  - **No code, ever:** a repository gives its `*.md` files only (`mdwalk`). No comments, no source, no commit messages (`git log --name-only` is read only to date a doc by its last commit). ptyro's KB3 already reads more (paths, comments, commits, code on request).
  - **Two ways a repository comes in.** A **local checkout** (`orch repo add <path>`, or `owner`: every repo under `<root>/<owner>/*`), stored as `checkout://<resolved path>`; and a **GitHub owner's repositories** (`orch docs add <owner>`, every 6 h): listed with `gh api graphql` (archived repos and forks skipped), only those whose default-branch HEAD moved are cloned with `gh repo clone --depth 1` into the data folder, stored as `repo://<owner>/<repo>/<path>`. The two never share names: a checkout may be behind, ahead or on a branch. Per owner: all repos, `--only a,b`, or `--except a,b`; opting out keeps what is indexed, and purging is a separate, confirmed step.
  - **Default-branch gate:** a checkout is indexed only while it is on its default branch and level with `origin/<default>` as last fetched (read from `.git`'s files, no git run). On a feature branch, behind or ahead, it is left as last indexed and its status says why. Linked worktrees, `*.worktrees` folders and nested repositories are never walked.
  - **Failures stay visible:** a clone that writes nothing for 45 s (an SSH agent waiting on a prompt) is killed with its process group; 3 network failures in a row stop the owner's sync; each repo's error says which kind (network, authentication, access, stalled). A prune that would delete many docs waits for `--confirm-prune`.
  - **Dated docs:** each doc is dated by its last commit, so `--since`/`--until` find documents too. Each one links to GitHub at the indexed commit.
  - **Memory spaces (off by default):** one Qdrant collection a space; kinds `public` (readable everywhere, only verified-public content), `isolated` (one per employer, never reads another), `private`. **Placement** when written: the deepest bound folder root, or the GitHub org that owns the repo; the stricter wins; two isolated spaces disagreeing indexes nothing; **what cannot be placed goes to quarantine**, which no session reads, never to public. A setup sheet scans checkout folders and `gh` logins and proposes one space per GitHub owner (Job, Personal, Open, Leave out). A session is pinned to its first directory's space, found from the process tree.
  - **No "ask":** questions are answered by the agent that is already running, through the prompt hook's pointers and `rag_search`. The only model calls orch makes are the summarizer's (clean-room `claude -p`, above).
- **Contrast with ptyro's repo ideas (2026-12-11):** orch indexes *what was written about* code; ptyro's KB3 indexes the code's own words too. What orch has that ptyro lacks: repositories that aren't checked out (R-KB-15), the default-branch gate (R-KB-16), "can't place it, don't index it" (R-KB-17; ptyro's profiles already match by remote and path, SPEC §11), documents dated by their last commit (R-KB-18), and a prune that waits for confirmation (R-KB-19).

#### I2. The agents' own memory
- **Codex memories [V 2026-12-16, official page learn.chatgpt.com/docs/customization/memories]:** off by default; `memories = true` under `[features]` or Settings > Personalization; files under `CODEX_HOME` (fresh homes use `memories_v2/`, an existing `memories/` stays); settings `memories.version`, `memories.dual_write`, `memories.consolidation_model`, `memories.min_rate_limit_remaining_percent`, `memories.disable_on_external_context`, `memories.generate_memories`, `memories.use_memories`; per-chat `/memories`; "Delete Codex memories"; no retention period stated. The third-party description that follows (earlier, [S]) is consistent but its key and folder names were wrong or differed: off by default (`features.memories`). Two phases: a thread idle for hours is summarised (`rollout_summaries/`), then one consolidation agent merges into `~/.codex/memories/` (`MEMORY.md`, `memory_summary.md`), comparing against the last run and pruning what is stale; the summary is put into a new session. Local, per user. One user reports heavy background usage overnight. Key and folder names differ between posts [U].
- **Claude Code auto memory [S; changes [V 2026-12-16, changelog]: `MEMORY.md` is no longer presented as instructions to follow exactly (2.1.348); a 2.1.341–2.1.346 bug that removed saved passwords and codes was fixed; saved memories no longer overwrite another session's lines (2.1.347)]:** notes per project under `~/.claude/projects/`, a `MEMORY.md` index read at the start of a session (limits of 200 lines and 25 KB reported), a consolidation pass that merges duplicates and replaces stale entries; transcripts are deleted after a retention period and memory files are not.
- **Also [S 2026-12-16]:** Anthropic's "Dreaming" (memory consolidation between sessions) is a Managed Agents API research preview from May 2026, not a Claude Code feature; claude.ai memory is not read by Claude Code (a hidden per-app memory access control, Claude Code listed with a read-only option, was reported unshipped).
- **What it means:** each agent remembers for itself, per account, per machine. Nothing is shared between Claude and Codex, between profiles, or with the person.

#### I3. claude-mem
- **URL:** docs.claude-mem.ai · https://github.com/thedotmack/claude-mem · **Class:** Claude Code plugin [S 2026-11-19, its own docs]; **no longer Claude-only (2026-12-16)**: the repo description reads "Works with Claude Code, OpenClaw, Codex, Gemini, Hermes, Copilot, OpenCode + More"
- **Maturity [V 2026-12-16, GitHub API]:** **123,123★**, 10,805 forks, Apache-2.0, **v17.11.0 (2026-12-15)**, created 2025-08-31 (upgraded from [S] to [V] for the stats). Cross-check: Star History showed 94.3K on 2026-09-20 and Augment Code posts cite 46K (04-07) and 84K (06-21), so 123K is high but consistent with the trend and the fork count fits.
- **What it is:** hooks (SessionStart, PreCompact, SessionEnd) feed a worker that compresses tool use into "observations" with an LLM; SQLite with FTS5, Chroma optional, words then meaning then a merge. **Progressive disclosure:** a compact index (50–100 tokens a result), then a timeline, then the full observation (500–1,000 tokens). It went from nine MCP tools to four because the tools' own descriptions cost too much at the start of a session.
- **Ideas:** → R-KB-05 (few tools; an index first, the text on request).

#### I4. The "LLM wiki" pattern
- **Source [S 2026-11-19, blog summaries of a gist dated 2026-04-04; the gist was not read]:** three layers: immutable raw sources, a wiki of Markdown pages the model owns, and a schema file (AGENTS.md) that says how to keep it. Three operations: **ingest** (a new source updates the 10–15 pages it touches), **query**, **lint** (orphans, contradictions, stale claims). Two files: `index.md` to navigate by, `log.md` as the trace. Later versions add citations back to the sources.
- **Ideas:** → R-KB-07 (pages as plain files, written by the agents ptyro already hosts).

#### I5. Atuin: command output
- **URL:** docs.atuin.sh (`ai/command-output`, `reference/pty-proxy`) [S 2026-11-19]
- **What it is:** a PTY proxy between the terminal and the shell cuts each command's output out by the shell's prompt marks. **Nothing is captured by default.** A model is given a command's output only when it asks for that command's by id; known credentials are replaced with `****`, `redact_patterns` adds more, a `command_filter` keeps a command and drops its output, and in a matching directory an agent's tool calls keep their name only. An MCP server lets Claude Code and Cursor read it.
- **Ideas:** → R-KB-08. ptyro already is that proxy and already reads the marks (SPEC §5.7).

#### I6. Memory services and their benchmarks
- **mem0, Letta, cognee, Graphiti (Zep), supermemory [S/U 2026-11-19]:** fact extraction, self-edited memory blocks, graphs, a temporal graph, "memory as a filesystem". LongMemEval and LoCoMo scores of 88–97% are each vendor's own, run under different conditions; the smaller sets now fit in a context window; what is left is said to be counting across sessions, not recall. **No independent comparison of words, vectors, graphs and files was found**, so nothing here argues for a graph or a vector database.
- **Status [V gh API 2026-12-16]:** mem0 70,583★ (v2.2.1 / ts-v3.3.1 on 2026-09-25; no release since, pushed 12-16); Graphiti 33,604★ (`v1.0.0rc1` on 2026-12-09); cognee 34,041★; supermemory 32,218★ (MIT); **Letta's core repo is stale** (last push 2026-10-18, v0.16.8 on 2026-05-14) while `letta-ai/letta-code` (4,017★, v0.34.103 on 2026-12-16) is the active one; Atuin 32,987★ (v18.28.0 on 2026-12-12). No independent word-versus-vector-versus-graph comparison found again.

#### I7. agentmemory (rohitg00/agentmemory) *(added 2026-12-16)*
- **URL:** https://github.com/rohitg00/agentmemory (site agent-memory.dev) · **Class:** a local memory server with hooks and MCP/REST · Apache-2.0 · TypeScript (npm `@agentmemory/agentmemory`)
- **Maturity [V 2026-12-16]:** 30,955★, 2,769 forks, created 2026-02-25, **v0.9.37 (2026-12-16)**; trended on GitHub in May 2026 [S]. README badges: 54 MCP tools, 12 auto hooks, 0 external databases, 6,300+ tests.
- **What it is:** records coding-agent sessions through hooks; agents search them over MCP or REST; "save a decision in Claude Code, recall it in Codex"; local by default; no hosted service. Self-benchmarked ("based on real-world benchmarks"), so the numbers are vendor-supplied [S].
- **Special:** cross-agent recall with a huge MCP tool surface.
- **Gaps (positive):** a much bigger community than ptyro's knowledge base; many hooks wired out of the box; a one-line npm install.
- **Weaknesses vs ptyro:** 54 tools is the opposite of progressive disclosure (claude-mem went from 9 tools to 4, R-KB-05); no terminal host, no profiles or accounts, no per-session privacy shown.
- **Ideas:** none new; reinforces R-KB-05 (few tools).

#### I8. funes (huggingface/funes) *(added 2026-12-16)*
- **URL:** https://github.com/huggingface/funes · https://huggingface.co/blog/funes · **Class:** local cross-agent session memory · Apache-2.0 per the API (the blog does not name a licence) · by Hugging Face (David Corvoysier)
- **Maturity [V 2026-12-16]:** 836★, created 2026-06-18, **v1.15.0 (2026-12-09)**, pushed daily. The blog date is 2026-09-03 on fetch, while a search snippet said 2026-12-09 [U].
- **What it is:** `funes add claude|codex` builds an index of the agent's own transcripts on this machine and installs automation that indexes each completed turn; older history backfills in bounded steps. Chunks are embedded with a pinned local model into a local Lance dataset; **vector plus BM25 fused, a cross-encoder rerank, a recency reweight and neighbouring-chunk expansion**; agents get `recall` and `get` tools. An optional private Hugging Face dataset **shares memory across machines**.
- **Special:** the nearest feature twin of ptyro's `recall` / `recall_read`: the same tool names and the same retrieve-then-read split, with quality-first retrieval (a reranker). **It is the competitor to name in KB positioning.**
- **Gaps (positive):** a cross-encoder reranker; per-turn incremental indexing; cross-machine sync through a HF dataset.
- **Weaknesses vs ptyro:** Claude and Codex only (plus pi and Hermes per a search [S]); no terminal or session host, no profiles or privacy tiers, no notes, documents, commits or shell sources shown; hosted sync means data leaves the machine (opt-in).
- **Ideas:** compare retrieval quality (reranking) → R-KB-11 (ranking) and R-KB-10 (golden-set eval).

#### I9. NeptuneMemory (aws/neptune-memory) *(added 2026-12-16)*
- **URL:** https://github.com/aws/neptune-memory · announced 2026-12-10 per one DEV Community write-up [S; the AWS page itself was not read] · Apache-2.0
- **Maturity:** 33★, created 2026-10-28 [V API].
- **What it is [S]:** an open-source MCP server giving agents persistent graph memory in the user's own AWS account on Amazon Neptune Analytics; content over 4 KB goes to S3; S3 Vectors and Bedrock models; local JSONL audit copies; six memory areas (episodic, decision context, procedural, work management, critical-thinking checks, team collaboration); tools `GraphQuery`, `CreateEntity`, `ConstraintAdd`; a `neptune-memory` CLI; setup automated for Kiro CLI and Claude Code, Codex by hand.
- **Special:** the first hyperscaler-owned coding-agent memory; graph by default; team memory.
- **Weaknesses vs ptyro:** needs an AWS account and cost; cloud-resident, not local-first; the graph claim has no independent benchmark (see I6).
- **Ideas:** none.

#### I10. Small cross-agent session-memory repos *(added 2026-12-16; a trend signal only)*
All [V gh API 2026-12-16], all at most 12★: `quack-back` (gfuener, 2026-12-10, Claude/OpenCode/Codex transcripts), `vspomni-rs` (qqrm, 2026-11-22, OpenCode/Codex/Claude/Cursor, CLI + MCP), `cloud2local` (quatr3ll, 2026-12-11, turns cloud agent sessions into a local searchable store), `total-recall` (0 stars), `termem` (leox255, "recall, search, resume" across Claude/Codex/Gemini). Older: Memorix (AVIDS2/memorix, 993★, Apache-2.0, cross-agent MCP memory), projectmem (MIT, repo-file decisions and failed-approach warnings, 0–1★), Beacon (Asymptote Labs, about 2.3k★ [S]; repo not found by the API [U]). Takeaway: "search my past Claude and Codex sessions" is a commoditised niche; none shown ties it to a session host, profiles or a phone.

---

## Deep dives — herdr and tuios

These are the two products closest to ptyro's core: daemons that own their PTYs and know which agent is doing what. The owner asked for a full picture of both. Researched 2026-10-20 from a shallow clone of each repo (read only), the GitHub API, and the projects' docs and posts.

**What the deep dives change in the picture:**

1. **tuios is much further along than its A3 entry suggested.** Since v0.8.0 (2026-09-27) it has shipped a large share of ptyro's M4–M10 plans:
   - an actionable inbox with held approvals and risk rules;
   - review notes, turn checkpoints and `ship pr`;
   - `fan` / `compare` / `verify` / `keep`;
   - an MCP server, ACP and Codex app-server workers;
   - multi-host federation, Tailscale, phone pairing and a web client.

   It runs at about 80 commits a day, mostly from one author, with agent help.
2. **herdr is the best-funded and the most adopted.** It has a $6M seed, YC F26, 45k★ (55.6k★ on 2026-12-16) and about 1.6M downloads. Its core is small on purpose: no profiles, setup scripts, ports, review, orchestration, MCP, ACP or (until its preview build of 2026-12-05) OSC 7501. Community plugins are filling those gaps (herdr-projects, herdr-reviewr, collie). Agent vendors already report status to herdr's `report-agent` API.
3. **ptyro's moats, re-stated.** Neither product has any of these:
   - per-workspace **identity profiles**;
   - a **project/worktree lifecycle** with setup scripts, a trust fingerprint, `.env` copy and port blocks;
   - an **exact live screen** after reattach plus durable SQLite history;
   - a **declarative, persisted orchestration engine** (recipes, gates, verified-done);
   - **multi-repo change sets**.

   Every other part of ptyro's roadmap now has a shipping competitor, so **speed to M6–M7 matters**.
4. **Interop is cheap and worth it.** tuios already emulates herdr's socket, so agents built for herdr report into tuios without changes. ptyro can do the same and accept every OSC 7501 emitter. The new ideas are filed in §III.2 "From the herdr and tuios deep dives".

### DD1. herdr — deep dive (herdrdev/herdr, herdr.dev)

**Snapshot:** 2026-10-20, repo `master` as of 2026-10-16. Sources: a shallow clone of the repo
(read only, nothing built or run), the GitHub REST API and herdr.dev pages. Tags: **[V]** primary
source, **[S]** secondary, **[U]** uncertain or inferred.

**Refresh 2026-12-16 [V: GitHub API, herdr.dev about / mobile / docs / blog, CHANGELOG, releases].**
The snapshot below is dated; these items are superseded (the A1 entry carries the full update):
- **Stars and releases:** 55,650★ (44,940 below), 4,479 forks, 565 open issues (603 incl. 38 PRs). Stable is still v0.9.5
  (2026-10-14); previews through `preview-2026-12-05`.
- **OSC 7501:** "not implemented" holds for every stable release, but it **landed on master on
  2026-12-05 (#6349)** and is in the preview build; herdr.dev says agents speaking it report into the
  phone Inbox. Discussions #5073 and #5106 are resolved.
- **Clients:** a native desktop app (separate repo `herdr-app`, 4,189★) and free iPhone, iPad and
  Android apps over SSH to `herdr-core` (1,254★); the apps do not show agents started in the TUI.
- **Agents and ecosystem:** 27 distinct agent CLIs on docs/agents (22 below); 1,507 mods and 757
  layouts on herdr.dev (the 1,789 and 1,867 below count different things; not a drop).
- **Team:** funded (the $6M seed is confirmed by its own blog post, 2026-09-08, "hiring is closed"),
  so "bus factor low" below is stale. A Dealroom entry saying $500k is wrong or early.
- **Windows:** a listed desktop platform (x86_64); herdr.dev/tui/docs/install says "Windows is generally available, with documented platform-specific limitations"; "beta" survives only in the `windows-beta` URL slug [V 2026-12-16].
- **Herdr Cloud:** no launch found by 2026-12-16 [U]. Codex hooks were dropped in 0.9.5 (screen
  detection again). A native reboot-survival item landed in 0.9.4.
- **ptyro-side claims below** ("review→PR, orchestration, change sets built in") are as of
  2026-10-20; ptyro removed fan-out, compare, review, recipes and change sets on 2026-11-17.

**Headline.** herdr is ptyro's closest and strongest competitor.

- **What it is.** A Rust daemon plus clients that owns the PTYs and emulates terminals with
  **libghostty-vt**, a Zig library reached through a bindgen FFI. It detects 22+ agent CLIs using
  **TOML screen manifests that are updated remotely**. Agents drive it through a JSON socket API and a CLI.
- **Growth.**
  - Went from v0.1.0 to v0.9.5 between 2026-03-27 and 2026-10-14.
  - Has **44,940★** and about **1.6M release downloads**.
  - Raised a **$6M seed (Bessemer, YC F26)**.
  - Has a plugin ecosystem of about **1,867 tagged repos**.
- **What it leaves out.** It keeps its core small on purpose. It has none of the following: identity
  profiles, setup scripts, `.env` copy, port blocks, a built-in review→PR flow, fan-out, compare,
  recipes, MCP, ACP, an `error` state, OSC 7501 or jj.
- **The threat.** Community plugins are filling many of those gaps: herdr-reviewr, herdr-projects,
  collie and herdr-plus.

#### DD1.1 Identity

| Item | Finding | Tag |
|---|---|---|
| Author | Founder-led: one main author. | [V] |
| Org | Created 2026-03-27 as `ogulcancelik/herdr`, moved to the **`herdrdev`** org around v0.8.0 (2026-08-03). Site footer reads "© 2026 Herdr, Inc." | [V] |
| **License history (resolved)** | **AGPL-3.0** at launch, then **AGPL-3.0-or-later plus a commercial dual license** from 2026-05-26 (commit `cfffe659`), then **Apache-2.0** from 2026-07-22 (commit `cd5ea1be`, first shipped in v0.8.0). The relicense followed issue #1340: the author collected consent from every contributor and rewrote code from anyone who couldn't be reached. Releases before the switch stay AGPL. **It is Apache-2.0 today.** | [V] |
| Funding | "Herdr is joining Y Combinator. The runtime stays open." (2026-08-06, **YC F26**). "Herdr raised a $6M seed" (2026-09-08): **Bessemer** led, with YC, e2vc and angels Tobi Lütke, Dane Knecht and Görkem Yurtseven. Hiring ran "through the terminal, over SSH". | [V] |
| Herdr Cloud | `/cloud/` is a waitlist: "Your machines. One Herdr. No SSH setup." The blog post "Connecting the machines" (2026-09-07) describes an E2E-encrypted middleman that "connects them; it doesn't host the agents". There's no price or date. The code already reserves cloud shell endpoints. On HN, people objected to needing an account, feared enshittification, saw overlap with Tailscale, and asked for self-hosting. | [V] / [S] |
| Traction | **44,940★, 3,580 forks**, 397 open issues, **91 contributors**, 2,612 issues and 1,124 PRs in total. Stars were ~13.6k on 2026-07-08 [S], #1 on GitHub Trending around 2026-06-30 [S], and 25k (with 340k downloads) on 2026-08-06 [V]. | [V] |
| Cadence | 1,865 commits in about 7 months. Per month: Mar 67, Apr 249, May 356, Jun 302, Jul 302, Aug 215, Sep 299, Oct 75 (to the 16th). | [V] |
| Releases | 98 releases (61 stable plus previews), **1,609,008 asset downloads** (API sum). See the milestone list below the table. | [V] |
| Platforms and install | Linux, macOS, **Windows GA since 0.8.2** (ConPTY via a patched portable-pty, named pipes), x86_64 and aarch64. Installs via `curl …/install.sh \| sh`, brew, mise, a Nix flake, PowerShell and `install.cmd`. `herdr update` self-updates with SHA-256 checks on `stable` or `preview` channels. **`herdr --remote host` installs herdr on the remote machine.** | [V] |
| Bus factor and process | Low but rising: one main author wrote most commits, with a second regular contributor active recently. **Unsolicited PRs are closed automatically**: only people listed in `.github/APPROVED_CONTRIBUTORS` may open PRs, and features go to Discussions. | [V] |

Release milestones:
- 0.6 (05-20): persistence and handoff.
- 0.8.0 (08-03): Apache-2.0 and the agent skill.
- 0.8.2 (08-19): Windows GA.
- **0.9.0 (09-07): multi-machine, multi-client and a client-side UI.**
- 0.9.1: `--machine` CLI forwarding.
- 0.9.2: resume commands reported by the agent.
- **0.9.5 (10-14).**

#### DD1.2 Architecture [V]

- **Process model.** A background **server** owns the panes; N **clients** connect to it.
  - Since **0.9.0 the TUI runs in each client**. The server streams pane *surfaces*, and the client draws the sidebar, menus, themes and copy mode itself.
  - Clients can view **different workspaces and tabs independently**. When two share a tab, the last one to interact sets its size.
  - With no client attached, panes get a virtual 120×40 size.
- **Two protocols.**
  1. **The public JSON API.**
     - NDJSON requests `{"id","method","params"}` get back `{"id","result"}` or `{"id","error":{"code","message"}}`.
     - Transport: a Unix socket (`~/.config/herdr/herdr.sock`, or `…/sessions/<name>/herdr.sock` for named sessions) or a named pipe on Windows.
     - About 128 methods and events, with a published **JSON Schema** (`herdr api schema --json`, about 120 KB). Clients are told to ignore unknown fields.
  2. **A private binary protocol** (bincode 2, length-prefixed frames, `PROTOCOL_VERSION = 22`), used for same-install attach and handoff.
     - A stable **"endpoint generation 1"** contract negotiates codecs (`shell.snapshot.v1`, `shell.surface.v1`, `shell.input.semantic.v1`, `shell.blob.v1`) and capabilities.
     - As a result, **clients and servers of different versions work together**. A missing method only disables that one action.
- **Emulation.**
  - `crates/ghostty-vt` is herdr's own binding to a **vendored libghostty-vt** (Ghostty commit `44f2a44d`, "1.3.2-HEAD"). `build.rs` builds it with **Zig** (ReleaseFast with SIMD) and generates the Rust bindings with bindgen 0.72.1.
  - Local patches each document when they can be removed (for example, `0002 expose modifyOtherKeys mode`).
  - **Kitty graphics** render natively (on by default since 0.9.0).
  - PTYs come from a vendored, patched `portable-pty` 0.9.0.
- **Persistence.**
  - **On detach:** processes stay alive.
  - **On server restart:** layout, cwd and focus come back from `session.json`. Agents resume through native session IDs (18 agents, via integrations) or an **argv the agent reported**, started one at a time 100 ms apart.
  - **Screen history replay** is off by default (`[experimental] pane_history`).
  - **Live handoff** (`herdr update --handoff`) passes PTY file descriptors to the new server. It is experimental, and batched beyond 64 panes.
  - **Crash safety:**
    - atomic writes;
    - 48 rotating snapshots, at most one every 15 minutes;
    - 3 recovery copies kept when a load fails;
    - on Linux, a **systemd-logind delay inhibitor** (via zbus) delays shutdown so state can be saved;
    - on macOS and Windows, state is saved at shutdown;
    - since 0.9.4 the server ignores SIGHUP.
- **Rendering.** ratatui 0.30 and crossterm 0.29. Remote links send row-level surface deltas and ask SSH for compression. Synchronized output prevents tearing.
- **Size and dependencies.**
  - About **290k lines of Rust**: client 67k, app 38k, server 30k, platform 17k, pane 13k, integration 12k, cli 11k, api 9.5k, terminal 9k, protocol 9k, config 8k, remote 7.5k, detect 5.6k, persist 5.2k.
  - Main dependencies: tokio, interprocess, bincode, serde_json, jsonc-parser, toml, schemars, regex, clap and zbus.
- **Performance.**
  - The blog post "Ten agents, three clients, **95% less CPU**" (0.8.0) explains the gain: sidebar spinners became static glyphs, hidden panes aren't drawn, and mouse movement no longer triggers repaints.
  - Complaints, all open issues unless noted:
    - **#1134 "60Hz limit"** (32 reactions, the most of any issue);
    - #3217, lag and fan noise with many agents on a Mac;
    - #5194, idle CPU grows when two clients subscribe to events;
    - #4555, a redraw loop when nested in tmux under WSL2;
    - occasional input lag, and WezTerm selections being cleared, reported on HN [S].

#### DD1.3 Agent model [V]

- **Detected agents (22 bundled manifests).**
  - **Supported by herdr with integrations:** Claude Code, Codex, Copilot CLI, Cursor Agent, OpenCode, Pi, OMP, Droid, Devin, Kimi, Kilo, Hermes, Qoder, Qwen, Letta, MastraCode, Grok and Antigravity (`agy`).
  - **Detected from the screen only:** Amp, Kiro, Maki, Gemini CLI, Cline. Muse is also detected.
  - **"Supported by the agent"** (the agent self-reports): Command Code, **Crush**, Kiro CLI, Muse Code and Prime Agent.
  - Wrappers can name the agent with `HERDR_AGENT=claude fence -- claude`.
  - Linux runtimes without a foreground process group can opt in with `HERDR_PROCESS_DETECTION=child-groups`.
- **Detection pipeline.** herdr identifies the agent from the pane's foreground process. It then applies that agent's manifest to the **live bottom of the screen** (not the scrolled view), plus the OSC title and OSC 9;4 progress.
- **Manifest format.**
  - One TOML file per agent in `src/detect/manifests/*.toml`, 1,798 lines in total (`claude.toml` alone is 242).
  - Header fields: `id`, `version = "2026.10.11.1"`, `min_engine_version = 2`, `updated_at`, `aliases`.
  - Each `[[rules]]` entry has:
    - `id` and `state` (working / blocked / idle / unknown);
    - `priority`;
    - `region`: `osc_title`, `bottom_non_empty_lines(12)`, `after_last_horizontal_rule`, `last_non_empty_above_prompt_box` or `whole_recent`;
    - matchers: `regex`, `line_regex`, `contains`, `any`, `not`, which can be nested;
    - flags: `visible_working`, `visible_blocker`, `skip_state_update`.

  Example rule:
  ```toml
  [[rules]]
  id = "live_blocked_form"
  state = "blocked"
  priority = 980
  region = "after_last_horizontal_rule"
  visible_blocker = true
  contains = ["esc to cancel"]
  any = [ { contains = ["enter to confirm"] }, { contains = ["enter to select"], any = [ { contains = ["↑↓ to navigate"] } ] } ]
  ```
- **Remote manifest updates.**
  - herdr fetches `https://herdr.dev/agent-detection/index.toml`, caches the result and **hot-reloads without a restart**. It uses whichever compatible copy is newer, the cached one or the bundled one.
  - Remote updates can only patch agents herdr already knows; a new agent needs a new binary.
  - Opt out with `[update] manifest_check = false`.
  - **Local overrides** in `~/.config/herdr/agent-detection/<agent>.toml` always win. An invalid override logs a warning and falls back.
  - Commands: `herdr server agent-manifests | update-agent-manifests | reload-agent-manifests`.
- **Integrations (`herdr integration install <x>`).**
  - Most integrations only report the **session identity, so the session can be resumed**. Example: the Claude hook script fires only on SessionStart, for the sources startup, resume, clear, compact and fork.
  - **Only Pi, OMP, Kimi, OpenCode, Kilo and MastraCode report lifecycle state.**
  - **Claude Code's state comes from screen manifests, not hooks.**
  - Codex turn hooks were removed in 0.9.5 after a problem with clamping the Interrupt hook timeout.
  - Integrations are versioned (resume needs Claude v6+ and Codex v5+). `herdr integration status [--outdated-only]` checks them.
- **Self-report API.**
  - The main call:
    ```
    pane report-agent <pane> --source ID --agent LABEL --state idle|working|blocked|unknown
        [--message] [--seq N] [--agent-session-id] [--agent-session-path] [-- RESUME_ARGV…]
    ```
  - Related calls:
    - `pane report-agent-session` reports identity only.
    - `pane release-agent` is sent on exit.
    - `pane report-metadata` is display-only: `--title`, `--display-agent`, `--state-label STATUS=TEXT`, `--token k=v`, `--ttl-ms`, `--applies-to-source`.
    - `workspace report-metadata` does the same per workspace.
  - Rules:
    - `seq` must strictly increase per source. The `herdr:` source prefix is reserved.
    - Resume argv: the first word must be a plain command on PATH, with no apostrophes, at most 64 arguments and 8 KiB in total. Violations return `invalid_resume_argv`. A resume reported before the source holds the pane returns `resume_not_accepted`.
    - Agents find herdr through `HERDR_ENV=1`, `HERDR_PANE_ID`, `HERDR_BIN_PATH` and `HERDR_SOCKET_PATH`.
    - Safety net: if an agent exits without releasing, the pane is cleared once it is back at an idle shell, usually within 1–2 s.
- **States.**
  - The states are `working`, `blocked`, `done` (idle but not yet seen), `idle` (seen) and `unknown`. **There is no `error` state.**
  - **Seen-state:** the TUI tracks it per client. The CLI and API use the server's copy, which only `pane focus` and `agent focus` clear; reading a pane doesn't.
  - **`completion_seq`** equals the `state_change_seq` of a real completed turn. Startup, restore and session switches don't count as turns.
  - **Roll-ups:** blocked propagates to pane, tab and workspace; working marks the workspace "active"; done stays until someone looks.
  - **"Blocked" is deliberately strict.** It's set only when a known approval or question UI is on screen. Otherwise a known agent falls back to idle, labelled **`default_known_agent_idle_fallback`**. The docs warn: "idle status is not authorization to approve an action."
  - Antigravity and Grok show idle while background subagents are still running.
  - Ctrl+Z followed by `fg` keeps the agent's identity.
- **`herdr agent explain <target> [--json|--verbose]`.** Also works offline with `--file screen.txt --agent codex`. The running server checks against its active manifest cache and prints:
  - the final state;
  - `screen_detection_skip_reason`, when a hook holds full authority over the lifecycle;
  - the manifest source and version, the cached remote version, any local override that shadows it, and the remote update status;
  - the matched rule, visible-evidence flags, and each rule's matcher and region evidence;
  - why a transcript viewer was skipped;
  - the reason for an idle fallback.

#### DD1.4 CLI and socket API [V]

- **Command groups:**
  - launch and status: `herdr`, `--remote`, `--session`, `--machine`, `--skill`, `update [--handoff]`, `status`, `api schema|snapshot`, `config check`;
  - management: `server`, `session`, `machine`, `notification show`;
  - layout: `workspace`, `worktree`, `tab`, `pane`;
  - agents and terminals: `agent`, `terminal`;
  - extensions: `integration`, `plugin`.
- **`pane` commands:**
  - Layout and navigation: list, current, get, layout, process-info, neighbor, edges, focus, resize, zoom, rename, input, split, swap, move, close.
  - `read --source visible|recent|recent-unwrapped|detection [--lines] [--ansi]`.
  - Input: `send-text`, `send-keys` (key-combo syntax, `C-c` alias), and `run` (bracketed paste plus Enter, atomic).
  - `wait-output (--match|--regex) [--source] [--lines] [--timeout]`.
- **`agent` commands:**
  - `agent start <name> --kind K --pane ID [--timeout] [-- args]` needs an existing shell pane at a prompt and never creates layout. It returns once the agent is detected and **ready**, or `agent_not_ready` if the agent shows blocked during startup.
  - `agent prompt <t> <text> [--wait] [--until S]… [--timeout]` refuses a blocked agent with **`agent_blocked`** and sends nothing. If the agent wasn't already working, it must see working or blocked **within 5 s**, or it returns **`agent_prompt_stalled`**. The docs warn that a timeout or stall "does not prove no input was sent".
  - `agent wait` waits for idle, done or blocked by default.
  - `agent read` reads the transcript of an idle full-screen agent by **auto-scrolling its alternate screen**; for an agent that isn't idle it returns `agent_not_idle`.
  - Also: `send-keys`, `rename`, `focus`, `attach [--takeover]`, `explain`, `get`, `list`.
- **`terminal` commands:**
  - `terminal attach <id>`.
  - `terminal session control <target>`: NDJSON over stdin and stdout. Input messages are `terminal.input|resize|scroll|mouse|release`; output messages are `terminal.frame` (base64 ANSI) and `terminal.closed`.
  - `terminal session observe`: read-only, with any number of observers.
- **Socket-only methods:**
  - `layout.export` / `layout.apply`: a declarative BSP tree with label, cwd, argv and env.
  - `session.snapshot`.
  - `events.subscribe` / `events.wait`.
  - `agent.view.set|clear`: a declarative filter and sort that reshapes the Agents sidebar. Ops: `all|any|not|eq|in|exists`. Fields include `status`, `seen`, `state_change_seq` and `{"token":…}`.
- **Events:**
  - `workspace.*` and `tab.*`;
  - `pane.created|updated|closed|focused|moved|exited|agent_detected|output_matched|agent_status_changed|scroll_changed`;
  - `layout.updated`;
  - `worktree.created|opened|removed`.

  Subscriptions **don't replay**. A slow reader gets **`events_lost`** and must resubscribe and re-read the snapshot; the docs include a reconcile recipe.
- **Conventions:**
  - Output is JSON by default; worktree commands are JSON-only.
  - IDs are qualified by workspace (`w1:p2`). The docs say to read them from responses rather than predict them.
  - `--current` resolves through `HERDR_PANE_ID`.
  - Exit code **1** means a server error or timeout (with JSON on stderr); exit code **2** means bad syntax.
- **Error codes:** `pane_not_found`, `agent_not_ready`, `agent_not_running`, `agent_not_idle`, `agent_blocked`, `agent_prompt_stalled`, `timeout`, `events_lost`, `server_not_running`, `invalid_resume_argv`, `resume_not_accepted`, `worktree_busy`, `not_git_worktree`, `confirmation_required`, `plugin_disabled`, `platform_unsupported`, `invalid_regex`, `unknown_method`, `endpoint_busy`, and others.

#### DD1.5 UX [V]

- **Model.**
  - Session → **Workspace** ("Space": one per repo or task) → **Tab** → **Pane** (BSP splits).
  - A **sidebar** with two sections:
    - **Spaces**: worktree groups nested under their parent repo, with git branch and tokens.
    - **Agents**: sorted by `spaces` or `priority`.
  - **Go To** (`prefix+g`) lists every agent and terminal; Navigate mode is `prefix+w`.
  - A **mobile single-column layout** kicks in at 64 columns or fewer, for SSH clients on phones.
- **Keys.** Prefix `ctrl+b` (several prefixes allowed since 0.9.2).
  - Panes and tabs: `c` new tab, `v`/`-` split, `hjkl` focus, `shift+hjkl` swap, `x` close, `z` zoom, `r` resize mode.
  - Text: `[` copy mode (vi-like), `e` opens the scrollback in `$EDITOR`.
  - Workspaces: `shift+n` new workspace, `shift+g` new worktree.
  - Other: `b` toggles the sidebar, `q` detaches, `o` jumps to the notification target, `s` opens settings, `?` help with a filter.
  - Custom `[[keys.command]]` entries, including `type="popup"` (for example lazygit).
- **Mouse is first-class:** click, drag borders, right-click menus, Ctrl-hover links, double-click to select a word, copy on select.
- **Notifications:** `ui.toast.delivery = off|herdr|terminal|system` (default off), a 1 s delay, suppressed for the active tab. Sounds can be overridden per agent with custom mp3s, and BEL is passed through. Clicking a native notification focuses the pane.
- **Config.**
  - TOML in `~/.config/herdr/config.toml`. Hot reload via `prefix+shift+r` or `server reload-config`; validate with `config check`.
  - Themes: catppuccin is the default, light/dark switch automatically, and `status_indicators = dots|symbols`.
  - Sidebar rows are built from tokens with style rules based on their values.
  - Notable keys: `worktrees.directory`, `advanced.scrollback_limit_bytes`, `ui.tab_bar_right` (can show async command output), `session.resume_agents_on_restore`, `remote.manage_ssh_config`.

#### DD1.6 Remote, plugins, ecosystem

- **Remote [V].**
  - `herdr --remote host|ssh://u@h:p` draws the UI locally, with *local* keybindings, and installs or updates herdr on the remote after you approve.
  - `herdr machine add|list|status|reconnect|rename|enable|disable|remove` gives one window for the local machine plus N SSH machines:
    - a combined agent list;
    - independent reconnects;
    - cached state shown dimmed while a machine is offline;
    - ControlMaster reuse (`ControlPersist 600`);
    - MFA support via `machine reconnect`;
    - compression and health checks.
  - `herdr --machine <label> agent prompt …` forwards CLI and API calls over SSH.
  - Agent IDs are scoped to one server; there's no cross-machine agent CLI yet.
  - Mosh support is requested (25 votes) but not built.
- **Plugins [V].**
  - A plugin is a `herdr-plugin.toml` (with `min_herdr_version` and `platforms`) plus **out-of-process commands**. It can declare:
    - `[[build]]`;
    - `[[actions]]`: keybindable;
    - `[[events]]`: hooks on named events such as `worktree.created`;
    - `[[panes]]`: terminal UIs shown as an overlay, popup, split, tab or zoomed pane;
    - `[[link_handlers]]`: a URL regex mapped to an action;
    - `[[startup]]`.
  - Plugins get `HERDR_PLUGIN_{ID,ROOT,CONFIG_DIR,STATE_DIR,CONTEXT_JSON,EVENT_JSON}`. There's no storage API, and v1 has no native panes.
  - `plugin install owner/repo[/subdir] [--ref]` shows a trust preview before installing.
  - The **marketplace** indexes any repo with the GitHub topic `herdr-plugin`, without review. A topic search finds **1,867 repos**; the site says 1,789. Many are only loosely related, such as dotfiles.
- **Ecosystem** (stars as of 2026-10-20):

  | Kind | Project | Stars | Notes |
  |---|---|---|---|
  | Review / projects | **herdr-reviewr** (persiyanov) | 916 | Diff review in a pane; line comments go to Claude, Codex, OpenCode or Pi |
  | | **herdr-projects** (eliasstravik) | 834 | "Mission control… run dozens of coding agents from one board", with a second agent reviewing |
  | | **herdr-plus** | 361 | Projects and Quick Actions |
  | | herdr-annotate | 682 | |
  | | herdr-browser (by Can) | — | Chromium over CDP in a pane |
  | Mobile / web | **collie** | 1,414 | Self-hosted **PWA** with push, for herdr, tmux and zellij |
  | | **herdr-web-ui** | 1,257 | Chat plus a live terminal per pane, with web push |
  | | **Heeler** | 617 | Native iOS client over SSH |
  | | roamgate | 311 | |
  | Bridges | **ccgram** | 279 | Telegram ↔ tmux / herdr / agterm |
  | | **Agentchute** | 17 | Markdown shared inboxes for agents |
  | | **Moshi** | — | Closed-source iOS/Android mosh terminal that treats herdr as a peer of tmux via `moshi-hook` [S] |
- **Agent skill.**
  - `skills/herdr/SKILL.md` (214 lines) is built into the binary (`herdr --skill`). It can also be installed with `npx skills add herdrdev/herdr --skill herdr -g`.
  - Its guardrail: act only if `HERDR_ENV=1`, and only when the user mentions herdr. Discover syntax with `herdr <group>`, and read IDs from the JSON.
  - The repo's AGENTS.md (329 lines) and CONTRIBUTING.md contain rules aimed at agents.

#### DD1.7 What herdr lacks, and its plans

| Capability | Status in herdr | Tag |
|---|---|---|
| Git worktrees | **Has them**: create/open/list/remove, grouped under the parent repo, configurable directory, `--trust-repository`, removal safety for submodules and dirty trees | [V] |
| Setup scripts, `.env` copy, port allocation | **None in core**; plugins do it through `worktree.created` hooks | [V] |
| Projects (multi-repo registry) | None (herdr-plus and herdr-projects plugins) | [V] |
| **Identity profiles** (agent account, git author, SSH key, gh) | **None** | [V] |
| Review → commit → PR | None in core; the site says its worktree and diff review flow "pairs with" one. herdr-reviewr covers it | [V] |
| Fan-out / compare / recipes / gates | Primitives only; no run model (herdr-projects plugin) | [V] |
| MCP / ACP / structured chat | **None** | [V] |
| `error` state | None | [V] |
| **OSC 7501** | **Not implemented** (as of 2026-10-20; **on master since 2026-12-05, #6349**, and in the preview build). Requested in Discussion **#5073** (20 votes, 2026-10-08) and **#5106** ("Support Claude Code's Program Status Protocol") | [V] |
| jj | Not supported (two Discussions, about 34 votes each) | [V] |
| Exact screen after a *server* restart | Only through opt-in `pane_history` or the experimental handoff | [V] |
| **Stated roadmap** | Herdr Cloud; the CLI and agents working across machines; any machine type (sandboxes, VMs); further out, moving an agent session between machines; more clients; core stays small, extensions do the rest | [V] blog posts 08-06 and 09-07 |

#### DD1.8 Community sentiment [S]

- **HN, "Herdr: One terminal to rule them all"** (item 48756578, about July 2026, **404 points, 178 comments**).
  - Praise:
    - the best visibility into which agent needs attention;
    - "worked out of the box, has actually good, working mouse support";
    - worktree management called "the killer feature";
    - clickable areas work on mobile via Moshi.
  - Complaints:
    - "what over tmux?"; for some, zmx is enough;
    - occasional typing lag;
    - WezTerm selections get cleared;
    - an agent waiting on a shell command shows as "idle";
    - no jj;
    - **"Vibecoded. Nope."**;
    - the logo wall called "lawyer-bait".
- **HN, "Connecting the machines"** (item 49612818, 93 points): pushback on accounts, VC funding and enshittification; Tailscale overlap; requests for self-hosting.
- **Blogs** (Flavio Copes, Bitdoze, tecmint, GIGAZINE and others) are mostly positive and call it "tmux for agents". Caveats they raise: retraining muscle memory, a smaller ecosystem than tmux, and advice to keep tmux + workmux if you want battle-tested tools.
- **Issue clusters [V]:**
  - keyboard and IME edge cases, the largest group (Kitty keyboard protocol, WezTerm, Windows, CJK);
  - Windows parity;
  - CPU with many clients;
  - **manifests churning with every agent CLI release**;
  - Codex 0.157's shared daemon broke per-pane sessions (#4649, open).

#### DD1.9 Head-to-head

| Capability | herdr | ptyro today | ptyro plan |
|---|---|---|---|
| Daemon owns PTYs; detach and reattach | ✅ mature | ✅ (M1/M2) | — |
| Emulator | libghostty-vt (Zig FFI) + Kitty graphics | alacritty_terminal | Backlog: libghostty |
| Restore after daemon restart | Layout + native resume for 18 agents + agent-reported argv; history opt-in | — | M4.11 |
| Live upgrade keeping processes | ✅ experimental (fd passing) | ✅ M8.1 (re-exec in place, so children stay ours; rollback) [V 2026-10-21] | — |
| Multi-client independent views | ✅ (0.9.0) | ? | — |
| Projects registry | ❌ (plugins) | ✅ M3.2 | — |
| Worktrees | ✅ with removal safety | ✅ M3.4–M3.6 (lock, safety matrix, `.worktreeinclude`, share) | — |
| Setup / run / archive scripts + trust | ❌ (event-hook plugins) | ✅ M3.8–M3.9 | — |
| Port blocks + listening-port detection | ❌ | ✅ M3.10 | — |
| **Identity profiles** | ❌ | ✅ M3.17–M3.21 | — |
| Agent coverage | **22 manifests + 5 self-reporters + 18 integrations** | Claude / Codex / Gemini / OpenCode / Antigravity planned | M4 |
| Status engine | Strict screen manifests + hook authority + `seq`; no error state | Hooks + **OSC 7501** with precedence; error state | M4.4, M4.20 |
| `agent explain` / done-unseen / stall errors | ✅ | — | R-STA-02/03/04 |
| JSON API + JSON Schema + `events_lost` | ✅ | partial | M5 |
| Review → PR | ❌ (herdr-reviewr) | — | M6 |
| Fan-out / recipes / gates / MCP | ❌ (herdr-projects) | — | M7 |
| Multi-machine in one window | ✅ | — | M9.1 |
| PWA / phone / push | ❌ in core (collie, herdr-web-ui, Heeler, Moshi) | — | M9 |
| ACP / multi-repo change sets | ❌ / ❌ | — | M10 / M11 |
| Plugins | ✅ out-of-process TOML, ~1.9k repos | — | Backlog |
| Windows | ✅ GA | — | Backlog |
| License | Apache-2.0 | MIT | — |

**Where herdr is clearly ahead:**
- **Maturity:** 61 stable releases, about 290k lines of Rust, Windows GA.
- **Detection:** breadth, plus maintenance through remote manifests, hot reload and `explain`.
- **Resume:** native resume for 18 agents.
- **Federation:** multiple machines and independent clients.
- **Mouse and Kitty graphics.**
- **Live handoff.**
- **Distribution:** brew, mise, nix, self-update, and self-install over SSH.
- **Momentum:** 45k★ (55.6k on 2026-12-16), about 1.6M downloads, $6M raised.
- **Agent vendors already target its `report-agent` API:** Crush, Kiro, Command Code, Muse and Prime Agent.

**Where ptyro is ahead:**
- **The workspace model:** projects, safe worktrees with scripts, a trust fingerprint and ports, and **per-workspace identity profiles**. Nobody else has these.
- **Status:** an OSC 7501-first engine with a formal precedence and an `error` state (herdr has since added 7501 on master and in its preview, 2026-12-05, so this is no longer a lead on 7501 itself).
- **Integration:** review→PR, an orchestration run model, `ptyro mcp`, ACP and change sets are *built in*, not left to third-party plugins.

**Threats:**
1. **The plugin ecosystem is eating ptyro's differentiators.** herdr-projects, herdr-reviewr, herdr-plus, collie and herdr-web-ui already cover parts of M3, M6, M7 and M9.
2. **`report-agent` is becoming the de facto pane-state API** that agent vendors target.
3. **Herdr Cloud** removes the SSH-setup pain that M9 targets (no launch found by 2026-12-16 [U]; the native phone apps connect over SSH without a Herdr account instead).
4. Funding and hiring will speed up the core: expect a cross-machine agent CLI and more clients.
5. The small-core stance means herdr is unlikely to add profiles, scripts or review. That keeps ptyro's niche open, but makes "herdr + plugins" a credible bundle.

#### DD1.10 Idea candidates

*Already captured and confirmed: R-STA-02 `agent explain`, R-STA-03 stall/blocked errors + `completion_seq`, R-STA-04 done-unseen, R-STA-01 accept `report-agent`, R-ORC-18 ship a skill.* The new ideas below are filed in Part III under §III.2 "From the herdr and tuios deep dives".

1. **herdr compatibility shim.** In ptyro sessions:
   - export `HERDR_ENV=1`, `HERDR_PANE_ID` and `HERDR_BIN_PATH=<ptyro-herdr-shim>`;
   - accept `pane report-agent | report-agent-session | release-agent | report-metadata`, with the same flags, `--seq`, and `-- RESUME_ARGV`;
   - map them onto the status engine and the resume store.

   Crush, Kiro, Command Code, Muse and Prime Agent would then get confident status with no ptyro adapter. **Risk:** agents that know the herdr skill will see `HERDR_ENV=1` and try other `herdr` commands. Make the shim opt-in per profile, and reject unknown subcommands with a clear error. tuios already ships this pattern (DD2.4g).
2. **Agent-reported resume argv** (a plain command on PATH, no apostrophes, at most 64 arguments and 8 KiB, accepted only once the source holds the session). A generic resume path for M4.11 that needs no per-agent code.
3. **Detection manifests as data.** Versioned TOML with region, priority, `any`/`not` and `visible_blocker`. Local overrides in `~/.config/ptyro/agent-detection/`, an optional signed remote update, and hot reload. herdr's files are Apache-2.0 and could seed fixtures if their license headers and a NOTICE are kept.
4. **Strict "blocked" and a labelled fallback reason** shown in `explain` and as a low-confidence idle glyph. Document that "idle is not authorization".
5. **`read --source detection` and transcript reads from the alternate screen.** herdr scrolls an idle full-screen agent to collect its history, then restores the viewport. Without this, M5's `read` is weak for Claude and OpenCode.
6. **`events_lost` semantics.** `ptyro events` should report a full buffer as an explicit error, and the docs should give a subscribe → snapshot → reconcile recipe (`ptyro snapshot --json`).
7. **A JSON Schema for the control plane** (`ptyro api schema --json`, generated with schemars), with a rule that clients ignore unknown fields.
8. **Declarative layouts:** `ptyro layout export|apply`, with label, cwd, argv and env.
9. **`terminal observe/control` NDJSON streams.** The cheapest path to ccgram, Moshi and web clients before the M9.2 WebSocket.
10. **Shutdown safety on the host:** a logind delay inhibitor, atomic session writes, rotating snapshots, and recovery copies kept when a load fails (M8).
11. **An agent-view projection API** (a declarative filter and sort over the attention list).
12. **Display-only metadata tokens** (`--token summary=… --ttl-ms`, capped at 80 characters), kept separate from semantic state.
13. **Performance lessons:**
    - static status glyphs instead of spinners;
    - don't render hidden panes;
    - don't repaint on mouse movement;
    - cap redraws at the display rate rather than a fixed 60 Hz (herdr's top complaint).
14. **Staggered agent restore** (100 ms apart), resumed only after a client has supplied size and theme.
15. **Environment hygiene for new sessions.** Strip outer-terminal markers (iTerm2, WezTerm, Kitty, tmux, Zellij) and Claude/Codex session variables, and set `TERM_PROGRAM=ptyro`. herdr hit this class of bug (#4104).
16. **`ptyro --remote host` self-install**, after approval and with a checksum check, plus ControlMaster reuse and an MFA-friendly reconnect.
17. **Lead with OSC 7501 publicly** (herdr #5073, #5106; resolved 2026-12-05, so this is table stakes now, not a lead). Consider a tiny `report-agent` → OSC 7501 bridge.
18. **Interop targets:** a ptyro backend for ccgram; being attachable from Moshi, collie and herdr-web-ui; Agentchute-style Markdown inboxes as an M7.7 mailbox transport.
19. **Contribution policy.** herdr auto-closes unsolicited PRs and uses an issue agent, because of the flood of agent-generated PRs. Decide ptyro's policy early and put it in AGENTS.md and CONTRIBUTING.md.
20. **Positioning.** herdr calls manager apps "clients without a runtime" and says review flows "pair with it". ptyro's answer: **runtime + workspace model + review/orchestration layer, integrated** — profiles, scripts and PRs that herdr won't put in its core.

**DD1 sources.**
- **Primary:**
  - The herdrdev/herdr repo: README, CHANGELOG, Cargo.toml, `crates/ghostty-vt`, `vendor/*.patches.md`, `src/detect/manifests/*.toml`, `skills/herdr/SKILL.md`, CONTRIBUTING, docs.
  - License commits `cfffe659` and `cd5ea1be`, and issue #1340.
  - The GitHub API: repo, releases, contributors, issue searches, `topic:herdr-plugin`.
  - herdr.dev pages: /, /compare/, /plugins/, /cloud/.
  - herdr.dev blog posts: joining Y Combinator, the seed round, "connecting the machines", "95% less CPU", "coding agents are becoming runtimes".
  - ycombinator.com/companies/herdr.
  - Discussions #5073 and #5106.
- **Secondary:**
  - HN items 48756578 and 49612818.
  - runtimewire.com.
  - flaviocopes.com/herdr-alternatives.
  - bitdoze.com.
  - The dev.to post on CCGram v4, and github.com/alexei-led/ccgram.
  - github.com/agentchute/agentchute.
  - getmoshi.app.
  - zeli.app.

---

### DD2. tuios — deep dive (Gaurav-Gosain/tuios, tuios.dev)

**Refresh 2026-12-16 [V: GitHub API, README and release notes of v0.13.x].** The snapshot below is dated; see the A3 entry for the full update. 6,985★ (5.5k below); latest release **v0.13.3 (2026-11-16)**, nothing newer in a month. New since: a task board that runs itself from a card to a pull request (v0.13.1), **live daemon upgrades** (`tuios daemon upgrade`), pane grants (`read write fan respond admin`), `[agents.approvals]` one-key answers, an experimental Android Inbox (`tuios-mobile`) and an experimental desktop window (`guios`); a **security release (v0.13.3)** closing four private reports, about nine advisories in four weeks. **Hooks: the v0.13.3 README says ten events** while the DD2.x note below says eleven from HOOKS.md; check HOOKS.md before keeping either number [U]. The revision of OSC 7501 it implements was not re-checked [U]. ptyro-side comparisons below are as of 2026-10-20 (orchestration removed from ptyro 2026-11-17).

**Snapshot:** 2026-10-20. Repo HEAD `4c9ad09` (2026-10-20 18:10 +0400), latest release v0.10.1 (2026-10-17). Sources are a shallow clone of the repo (docs and source read only, nothing built or run), the GitHub REST API, the Program Status Protocol spec page, and HN Algolia.

**Tags:** [V] I checked it in a primary source (repo, docs, code, API, spec). [S] secondary source or my inference. [U] not verified.

**Headline:** tuios is no longer "a tmux alternative with agent badges". Since v0.8.0 (2026-09-27, about 2,400 commits after v0.7.0) it ships almost all of ptyro's planned M4, M6, M7, M9 and part of M10:
- review notes, turn checkpoints, `ship pr`
- `fan compare` / `verify` / `keep --merge`
- ACP and Codex app-server headless agents
- MCP server
- multi-machine hosts, Tailscale, a phone pairing flow, tuios-web
- approvals answered from the Inbox, with risk rules

What it does **not** have: first-class projects, worktree setup scripts / `.env` copy / port allocation, per-workspace identity profiles, multi-repo change sets, and an exact live screen after a daemon restart. The existing RESEARCH.md entry for tuios undersells it and needs updating. Two small corrections: hooks cover **11** events, not 10, and the precedence ladder includes `transcript`.

---

#### DD2.1. Identity

| Item | Finding |
|---|---|
| Author | One individual maintainer (`Gaurav-Gosain` on GitHub), who also maintains the related `sip` (web serving), `tuiffects`, `tuitest` and `youterm` [V go.mod/README] |
| License | MIT (main repo, `tuios.dev/vt`, `tuios.dev/progstatus`). `vt/` started as a copy of `charmbracelet/x/vt`. The harness manifests carry an Apache-2.0 `LICENSE-herdr`, meaning they derive from herdr's manifests [V] |
| Stars / forks / watchers | 5,531 / 257 / 14 (2026-10-20). Created 2025-09-06 [V API] |
| Contributors | 51 in the API listing (including anonymous); the author wrote about 95% of commits [V] |
| Issues / PRs | about 940 numbers used. 211 issues in total, 37 open. 154 PRs from people other than the author [V API] |
| Commit cadence | 2026-03: 141, 04: 37, (May–Jun: none in the fetched window), 07: 284, 08: 1,075, 09: 1,294, **10 (to the 20th): 1,650, about 80 a day** [V git]. Some commits carry `Co-Authored-By: Claude Sonnet 5.5` [V]. The pace strongly suggests agent-driven development [S] |
| Release timeline | 51 releases. v0.0.5 (2025-09-06), v0.1.0 (2025-10-31), v0.4.0 (2025-12-02), v0.5.0 (2025-12-25), v0.6.0 (2026-01-25), v0.7.0 (2026-03-28), then a 6-month gap, then **v0.8.0 (2026-09-27), the agents pivot**, v0.9.0 (10-08), v0.10.0 (10-16, `tuios.dev/vt` split out, Omarchy theme follow), v0.10.1 (10-17) [V API] |
| Platforms | Linux, macOS, Windows (native ConPTY; there are PowerShell bugs such as #491), FreeBSD, OpenBSD. Docker image `ghcr.io/gaurav-gosain/tuios`. A Termux crash is reported (#52, open). WASM build for the tuios.dev/learn tour [V] |
| Install | `brew install tuios`, `gaurav-gosain/tap/tuios-ghostty` (libghostty build), AUR `tuios-bin`, Nix (in nixpkgs too), `curl … install.sh`, `go install`, release archives with `checksums.txt`, `tuios update` self-update [V README] |
| Bus factor | **1.** About 95% of commits are by the author [V] |
| Funding / company | Ko-fi only (`FUNDING.yml`). No company, no VC, no paid tier found [V/S]. A phone app is "in private testing" for Android [V SESSIONS.md] |
| Distribution channels | Terminal Trove "Tool of the Week" [V README]. First-class Omarchy integration (v0.10.0). The GitHub topics target `claude-code`, `codex`, `tmux-alternative`, `zellij-alternative` [V] |
| Size | About 860k lines of Go including tests, and about 34k lines of docs in `docs/` [V wc] |

#### DD2.2. Architecture

- **Daemon and client [V SESSIONS.md].** `tuios` with no arguments attaches to a daemon session and auto-starts the daemon (`startup.daemon` defaults on). `--standalone` runs without the daemon. The daemon owns the PTYs and runs an emulator for each pane. Clients are viewers that resync screen and scrollback on attach. Several clients can attach with full control each; there is no per-client permission tier. Clients reach the daemon through:
  - the local Unix socket (`$XDG_RUNTIME_DIR/tuios/tuios.sock` or `/tmp/tuios-<uid>/`, mode 0700)
  - SSH (`tuios ssh`, built on wish)
  - the browser (`tuios-web`)

  One daemon per user.
- **Socket and protocol [V docs/protocol.md].** The client's binary frames and the **JSON verb protocol** share one socket. The daemon classifies a connection by its first byte: `{` means JSON, `0x00`/`0x01` is a length-prefixed binary frame.
  - Requests are one JSON line each, `{"id":1,"verb":"list-windows","params":{…}}`. Results are `{"id","result":{"type":…}}`. Errors are `{"id","error":{"code","message","hint":{verb,command,param,accepted,did_you_mean,available,detail}}}`.
  - `hello` negotiates `protocol` / `min_protocol` and reports `link_policy`, `pane_grants` and `os`.
  - `list-verbs` is authoritative. There are about 100 documented verb sections (`### ` headings) and roughly 400 distinct verb names in the source [S, rough grep].
  - The event stream is `subscribe` (resumable with `last_seq`/`boot_id`, with a slow-subscriber policy) and `wait-for`.
  - There is no application-level auth token; file permissions guard the socket.
- **Terminal emulation [V].** It has its own emulator, `tuios.dev/vt`: a fork of `charmbracelet/x/vt`, with the parser a modified copy of `charmbracelet/x/ansi`'s. It is pure Go, with no cgo, and became its own module in v0.10.0. The build tag `-tags ghostty` swaps in **libghostty-vt** through `go.mitchellh.com/libghostty` (cgo), shipped as the `tuios-ghostty_*` archives. A differential test harness feeds both emulators the same bytes. Features: reflow, kitty graphics (including animation `a=f` damage patches and shm), sixel, kitty keyboard, modifyOtherKeys, OSC 133, OSC 52, OSC 9;4, OSC 7501, mode 2026 and 2031. It does not use vt10x.
- **Rendering [V README].** Bubble Tea v2 / Lipgloss v2 / ultraviolet MVU. Rendering is event-driven: PTY goroutines signal a channel and nothing ticks, so idle CPU is near zero. v0.10.1 says "no timer runs while nothing changes". Other techniques: viewport culling, LRU style cache, pooled buffers, and the emulator's own `Render()` for unfocused panes. `docs/perf.md` is 4.2k lines.
- **Persistence [V SESSIONS.md "What Survives"].**
  - Detach / client crash: everything survives (processes, screen, scrollback).
  - Daemon restart, crash or reboot is "resurrection". The JSON state (windows, geometry, BSP tree, layout mode, workspace, names, cwd from `/proc/<pid>/cwd` or libproc, space) comes back, plus **pane history**: up to 1,000 lines by default, styled, compressed, ≤2 MiB per pane and ≤16 MiB per session, under `$XDG_STATE_HOME/tuios/sessions/scrollback/`. It is shown *as text above a divider*: `-- tuios: restored from Sep 30 14:02, fresh shell in … --`.
  - Shells are new (`TUIOS_RESTORED=1`). Running programs and their live screens are lost; for a full-screen app it saves the shell's screen, not the app's.
  - Agents: the conversation id is persisted, and the Inbox offers `claude --resume <id>` and similar (`daemon.resume_agents = ask|auto|off`).
  - Save timing: structure within about 2 s of a change, cwd every 30 s, history at most once per 30 s per pane. A crash loses up to 30 s.
  - `restart-server` re-execs a new build and clients auto-reattach within 15 s. Open PR #876 hands panes to a new image in place, i.e. live upgrade without losing processes [V issue list].

#### DD2.3. Window management [V README, LAYOUT_MODES.md, CONFIGURATION.md]

- **Tiling:** BSP (spiral, preselection, equalize, opt-in aspect-aware smart split), **master-stack**, **scrolling** (niri-style infinite horizontal columns), or floating with drag and resize. Shared tmux-style borders, zoom (95% by default or full screen), drag a pane onto another pane's edge to split (#684).
- **Grouping:** 9 numbered workspaces per session. Sessions can be filed into "spaces" (v0.10.x). The aggregate view searches every window. Multifocus broadcasts input and includes a multi copy mode.
- **Modes:** vim-like Window Management mode and Terminal mode. Prefix is `Ctrl+B`. `Prefix+Esc` or `Alt+Esc` returns to WM mode. There is a which-key popup on prefix hold, keybinding presets for tmux, screen and zellij (v0.10.1), and `tuios keybinds doctor|explain`.
- **Palette and launcher:** `Ctrl+P` command palette. `Alt+Space` launcher over `$PATH` plus desktop apps, frecency-ranked.
- **Rail:** right-hand sidebar with sessions, terminals, files, git, agents, and custom sections fed by commands. Dock components.
- **Config:** TOML at `~/.config/tuios/config.toml`, with 23 `[keybindings]` sections. `tuios set-config`, `tuios list-options`, an in-app settings page (`Prefix+,`), hot reload, `tuios look` to apply a shared setup, and JSON themes.

#### DD2.4. Agent state and OSC 7501

**4a. tuios's internal state model [V AGENT_STATE.md §States]**

The states are `none` (default, never persisted), `working`, `needs_input` (with `blocked_by` = `approval|question|auth|""`), `idle`, `done` (a finished turn, tracked as unread per client), `errored` and `unknown` ("an agent is present and nothing says what it does"; written by the silence timer instead of `idle`).

Fields derived from the state:
- `needs_you` is true for `needs_input` and `errored`.
- `ready` (whether `ask-agent` would type now) is true for `idle`, `done`, `errored` and `none`. It is false for `needs_input` and `unknown`.
- Also reported: `completion_seq`, `finished_unread`, `evidence_age_ms`, `identity` (report, manifest, list or hint) and `confidence` (certain, strong or none).

**4b. The OSC 7501 implementation [V docs/PROGRAM_STATUS.md, progstatus/progstatus.go]**

- **Revision:** tuios states it follows **rev 0.2 (2026-10-06)**. The live spec is **rev 0.4 (2026-10-10)** [V spec page]. The changes since 0.2:
  - 0.3: absent `progress` means indeterminate, and programs may report without probing first.
  - 0.4: the probe reply MAY list `states=` and `kinds=`, and terminfo was removed.

  tuios's behaviour already matches 0.3 (`NoProgress = -1`).
- **Probe reply:** tuios answers only the bare `ESC ] 7501 ; ? ST` (`QueryReply = "\x1b]7501;?"`), with the terminator the query used. That is valid under 0.4, because absent lists mean the default sets. ptyro replies `OSC 7501;?:states=idle,working,done,blocked,error:kinds=permission,question,auth ST`, which is also valid.
- **Example report:** `printf '\e]7501;state=blocked:kind=permission:app=terraform:msg=QXBwbHk…\e\\'`
- **Keys:** `state` (`idle|working|done|blocked|error|clear`), `kind` (`permission|question|auth`; ignored with any other state or value), `progress` (0–100, only with working or blocked), `app` (≤32 bytes; invalid characters make it absent, but more than 32 bytes **discards the report**), `title` / `msg` (strict base64 UTF-8), `id` (path, ≤128 bytes, 8 levels, 32 bytes per segment). The value charset is `A-Z a-z 0-9 _ . , + / = -`. The last repeated key wins.
- **Discard rules:**
  - An invalid `id` discards the whole report and never falls back to the root record.
  - Control characters or non-UTF-8 in the decoded `msg`/`title` discard the report.
  - Base64 padding is optional, but padding that is present must be correct and unused bits must be zero.
  - The whole sequence is limited to 4,096 bytes.
  - Inside the sequence, CAN and SUB cancel it, a stray ESC terminates it, and other C0 controls are ignored.
- **Mapping into tuios:**

  | OSC 7501 | tuios state | `blocked_by` |
  |---|---|---|
  | `working` | `working` | |
  | `blocked`, `kind=permission` | `needs_input` | `approval` |
  | `blocked`, `kind=question` | `needs_input` | `question` |
  | `blocked`, `kind=auth` | `needs_input` | `auth` |
  | `blocked`, no kind | `needs_input` | `""` (never guessed from `msg`) |
  | `done` | `done` (unread) | |
  | `error` | `errored` | |
  | `idle` | `idle` | |

  A pane holding any record becomes an "agent pane" with `source: "program"`. The records appear as `program_status` in `get-agent-state` / `list-agents`.
- **Multiple records:** the pane shows the most urgent record, in the order blocked > error > done > working > idle. Ties go to the root record, then to the most recently changed. `app` is inherited from the nearest ancestor. At most 256 records per pane, with LRU eviction.
- **Record lifetimes (tuios's choices):**

  | Event | working / blocked / idle | done / error |
  |---|---|---|
  | OSC 133 A (prompt) | removed | kept |
  | Foreground reporter exits | removed within 2 s | kept |
  | Reporter was a background job or the pane's own process | kept | kept |
  | **User types in the pane** | kept | **removed** |
  | RIS | removed | removed |
  | DECSTR, alternate-screen switch | kept | kept |

  - Exit detection records the **foreground process group** when the report's bytes are read, and the detector polls every 2 s.
  - Known gap: a `printf …; exit` that reports and exits in the same instant can be misread as a background job's report.
  - Keys sent with `send-keys` / `send-text` do not count as user typing.
- **OSC 9;4:** read as agent state only on known agent panes. It stops for a pane after its first 7501 report, until RIS. It is never mapped to the root record.
- **Security:** markup is never interpreted; bidi overrides, zero-width and other invisible characters are stripped. Every display names the pane id, which the program cannot set. `app` is a label only and never grants harness approval privileges. Alerts from a self-reported state go out at most once per 30 s per pane, holding back the newest state in between.
- **tuios as a reporter to its host terminal (nesting) [V internal/app/host_program_status.go]:**
  - Each local or SSH client probes its terminal with `\x1b]7501;?\x1b\\`. It accepts any reply that *starts with* `\x1b]7501;?` ("anything after the ? is for a later revision, and is ignored"). ptyro's longer reply therefore enables it.
  - It emits one record per pane: `id=<session≤32>/<first 8 chars of pane id>` (session `local` when unnamed), `title` = pane name, `app` = harness or the pane's own app, `msg` = agent message, plus progress.
  - **It sends no root record.**
  - State mapping: needs_input → blocked plus kind; a seen `done` → `idle`; `unknown` and `none` → no record.
  - It sends only changes, batched at most every 250 ms, and keeps ≤64 records. On detach or exit it sends `state=clear:id=…` for each record, and a local client also sends RIS. Off switch: `[agents] host_program_status = "off"`. tuios-web does not probe.
- **`tuios status` CLI:** `tuios status working --app build --msg 'Compiling' --progress 40`, plus `--kind`, `--title`, `--id`, `--clear`, `--stdout`. It writes to `/dev/tty`, needs no daemon, and refuses reports a terminal would discard.

**4c. The `tuios.dev/progstatus` package [V progstatus/]**

- Module `tuios.dev/progstatus` v0.1.0, stdlib only, MIT; tags use the prefix `progstatus/v0.1.0`.
- Constants: `Command=7501`, `MaxSequence=4096`, `MaxKey=16`, `MaxMsgEncoded=2732`, `MaxMsgDecoded=2048`, `MaxTitleEncoded=256`, `MaxTitleDecoded=192`, `MaxApp=32`, `MaxID=128`, `MaxSegment=32`, `MaxDepth=8`, `MaxRecords=256`, `NoProgress=-1`.
- Types: `State` (`Idle`, `Working`, `Done`, `Blocked`, `Error`, `Clear`), `Kind` (Permission, Question, Auth), `Report{State,ID,Kind,Progress,App,Title,Msg}`, `Event{Report,Reset}`, `Record`, `Store`.
- Functions: `IsQuery(body)`, `QueryReply`, `SequenceLen(payloadLen,bel)`, `Parse(body,seqLen)(Report,bool)`, `ValidID`, `ValidApp`, `IsControl`, `Urgency(State)`, `InheritApp`, `Summary(recs)(Record,bool)`, `Encode(Report)`, `Sequence(Report)`, `FitText`, `FitSegment`.
- `Store` methods: `Apply`, `ApplyFrom(r,now,group)`, `Handle`, `HandleFrom`, `GroupOf`, `Groups`, `DropEnded(func(group)bool)`, `DropTransient` (on OSC 133 A or exit), `DropFinished` (on typing), `Reset` (RIS), `Seen`, `Len`, `HasFinished`, `Records`.
- The API "can change between minor versions" (v0).

**4d. Precedence ladder [V internal/session/agent_source.go `rank()`]**

The ranks are **report 40 > program 38 > transcript 35 > osc 30 > screen 20 > detect 10 > stall 0**. The docs table lists stall before detect, but the code ranks detect above stall.
- A source may overwrite a claim of equal or lower rank, and may always update its own claim.
- A losing write returns `"applied": false` plus the state that stands, not an error.
- Only the emulator sets `program`. `set-agent-state` accepts only `report|osc|screen|stall`, and `source` defaults to `report`.
- `yieldAgentClaim` lets a source say "I have nothing further to say" without clearing the state.

**4e. Visible-blocker override [V AGENT_STATE.md]**

A screen rule may overwrite a higher-ranked stale claim only if *all* of these hold:
1. The rule's state is `needs_input`.
2. The claim is not already `needs_input`.
3. The pane has printed output since the claim was stamped.
4. The claim has gone unrefreshed for ≥2 s.

Read-backs of an identical claim do not restamp it; this stops a spinner title from keeping the claim fresh forever. The override is **a loan**: it records the displaced claim and restores it exactly when no rule matches any more. `source` shows `screen` while the loan stands.

**4f. Stall heuristic [V]**

- Only `working` goes to `unknown`; it becomes `idle` only when the daemon has no screen tier at all.
- Before demoting, the screen tier gets a last look.
- The silence clock is the later of the last output and the time `working` was set. The default is 30 s (`TUIOS_AGENT_STALL_SECONDS`, 0 disables).
- It never touches `needs_input`, `done` or `errored`, and never promotes a pane into `working`.
- **Gap:** a hooked agent that hangs with a spinner going never stalls (issue #898, 2026-10-18). The author plans an `agents.stall_after` for report-only heartbeats that ignores output.

**4g. herdr interop [V AGENT_STATE.md]**

- Every pane gets `HERDR_ENV=1`, `HERDR_SOCKET_PATH=<daemon sock>.herdr`, `HERDR_PANE_ID=w<session12hex>:p<window12hex>`, `HERDR_TAB_ID`, `HERDR_WORKSPACE_ID`, and `HERDR_BIN_PATH` (a symlink named `herdr` pointing to tuios, which parses herdr 0.9.5's CLI).
- Wire format: one JSON line per connection, `{"id","method","params"}` → `{"id","result":{"type":"ok"}}`. `ping` returns `{"type":"pong","version":"0.9.5+tuios","protocol":22,"server":"tuios"}`.
- Method mapping:
  - `pane.report_agent` working → `working`.
  - blocked → `needs_input`. For Crush, a message starting with `Permission` (or no message) is `approval`; otherwise `question`.
  - idle → `done` if the pane was working or needs_input, else `idle`.
  - unknown → no change.
  - `pane.release_agent` → `none`.
  - `pane.report_agent_session` → session id. `pane.report_metadata` → metadata. `notification.show` → notification rules.
- `seq` must increase per source. If herdr's own hook scripts and tuios's integration both report, tuios's integration wins.
- The full herdr socket API (snapshot, lists, `pane.read`, `events.subscribe`) is emulated and gated by grants, so herdr plugins, Collie and bar widgets work against tuios.
- Outbound mapping: needs_input → blocked; done and errored → done; unknown and none → unknown.
- Crush, Kiro, Command Code, Muse Code and Prime Agent report this way with nothing installed.

**4h. `tuios integration install` (19 harnesses) [V AGENT_STATE.md §Harness integrations]**

- **Twelve report state:**

  | Harness | What it writes |
  |---|---|
  | Claude Code | `hooks` in `~/.claude/settings.json` (integration v3, including SubagentStart/Stop) |
  | Codex | `~/.codex/hooks.json` (not `notify`) |
  | Gemini CLI | `~/.gemini/settings.json` |
  | opencode | `plugins/tuios-agent-state.js` (V1 server hooks; V2 TUI `tui.js`) |
  | Kilo | the opencode plugin under Kilo's id |
  | Amp | `plugins/tuios-agent-state.ts` |
  | Kimi Code CLI | marker-delimited `[[hooks]]` in `~/.kimi-code/config.toml` |
  | Pi | `extensions/tuios-agent-state.ts` |
  | oh-my-pi | extension, needs omp ≥18.3.2 |
  | GitHub Copilot CLI | `~/.copilot/hooks/tuios.json` |
  | Cursor Agent | `~/.cursor/hooks.json` |
  | Qwen Code | `~/.qwen/settings.json` (timeouts ≥1000) |

- **Seven report only the session id:** Antigravity, Crush (`PreToolUse` hook; state comes over herdr), Devin, Droid, Grok, Hermes (plugin plus `config.yaml` edit), Qoder. A hook that misses interrupts would pin the pane at `working` above the screen rules, so these deliberately send no state.
- Every entry runs `tuios agent-hook <harness> --integration <version>`.
- File handling:
  - Edits are atomic and keep the user's formatting and order.
  - On the first rewrite it writes `<file>.tuios.bak`, and never touches that copy again.
  - Symlinked dotfiles are preserved.
  - It refuses to write when the file is unparsable or the config directory is missing.
  - Files tuios owns carry a version marker. A file at that path that tuios did not write is refused, never overwritten.
- Related commands: `integration status|uninstall`, `doctor agents`, `--mcp`/`--mcp-write` (writes an MCP server entry for Claude, Codex, Gemini and opencode).
- On `SessionStart` (Claude and Codex), the hook injects into the agent's context: `You run in tuios pane 3a42ab8f in session "work". Run \`tuios --skill\` to learn how to drive tuios.`
- Claude event map:
  - `UserPromptSubmit` / `PreToolUse` → working
  - `PermissionRequest` → needs_input/approval, message `approve <tool>: <cmd>` (or `plan: <title>` for ExitPlanMode)
  - `PostToolUse` / `PostToolUseFailure` / **`PermissionDenied`** / `ElicitationResult` → working, but only if the pane is needs_input
  - `Notification permission_prompt` → approval; `elicitation_dialog` / `agent_needs_input` → question; `idle_prompt` → idle
  - `Stop` → done, with the first line of `last_assistant_message`
  - `StopFailure` → errored `stopped on <error_type>`
  - `SessionEnd` → none

**4i. Detection of 24 agents [V `internal/harness/manifests/*.toml`]**

- The manifests are aider, amp, antigravity, claude-code, cline, codex, copilot, crush, cursor-agent, devin, droid, gemini-cli, goose, grok, hermes, kilo, kimi, kiro, maki, omp, opencode, pi, qoder, qwen. They are TOML, derived from herdr's (Apache-2.0).
- **Method:**
  - Every 2 s the daemon finds the pane's foreground process group and reads `comm`, `argv` and `exe`.
  - Matchers: `comm`, `argv0`, `exe_glob` (component globs, `**`), and `argv_path`. `argv_path` reads only the first non-flag token, only for known interpreters, and only after `node_modules`/`site-packages`/an npm scope.
  - `[detect.require]` is mandatory for names under 5 characters (e.g. `pi` must have a node exe).
  - Wrappers (`sh -c`, `timeout`, `npx`, `uvx`, `mise exec`, `nix develop -c`) are walked within the same process group, up to 24 processes and 4 levels deep.
  - Fallback: `TUIOS_AGENT=<id>` in the process environment (identity `hint`).
  - A pane loses its agent when its shell regains the foreground (immediately) or after 6 ticks of some other program in the foreground.
  - `tuios explain-agent-detect` prints the verdict in plain words plus every ignored word.
- **Screen rules:** each manifest carries a `[screen]` block with all/any substring rules, case-folded, and an answers block. The Claude Code permission rule is `all=["Do you want"]`, `any=["1. Yes","❯ 1."]`, with answers approve=`yes`, approve_always=`yes, `, deny=`esc`.

#### DD2.5. Inbox, ask-human, mail, fan, worktree pull, status

- **Inbox / agents view (`Prefix+i`, `Prefix+o` = oldest) [V].** It is daemon-owned, so every client sees the same list. It is also available as `list-attention` and as `attention` events on `subscribe`.
  - **Item types:** approvals, questions (blocked prompts plus `ask-human`), mail to `human`, errored agents, Resume rows after a restart, unread finished turns. There is also snooze, undo and unread.
  - **Scope:** every session on every linked host.
  - **Answering inline:** a digit, `a` or `d` on a screen-read prompt (`peek-prompt` / `respond`). The daemon checks the screen before pressing anything.
  - **Answering held approvals:** `1`, `2` or `3` (allow once / always / deny) when the hook holds the request (`[agents.approvals] enabled=["claude-code","opencode",…]`, `hold_seconds=120`).
    - Only "whole-line" calls are held: Claude `Bash` (not with `dangerouslyDisableSandbox`), `Read`, `Glob`, `Grep` without a path, `WebFetch`, `WebSearch`. `Write` and `Edit` are never held.
    - Risk rules (`rm -rf` and similar, parsing `;`, `&&`, `|`, `$()` and `sh -c`) require a second press within 3 s. The daemon enforces a `risk_ack`.
  - `r` replies to mail. Answers carry `verified_human` only when they come from an attached client's nonce.
- **`ask-human`.** Example: `tuios ask-human 'Deploy?' -o yes -o no -o later`.
  - The question goes to the Inbox and pops up when you are looking at the asking pane, with a key-drop guard against stray typing.
  - The call blocks for 2 minutes by default, then returns `pending`; a later answer arrives as verified mail.
  - Questions are ≤160 bytes and answers ≤60 bytes. One question per pane; questions do not survive a restart.
  - An agent calling `answer-ask` gets `not_human`.
- **Agent mail.**
  - `send-agent-message` drops a message in a pane's inbox (or `human`'s) without touching the keyboard, with `--reply-to` threading and `--attach` / stash.
  - `read-agent-messages`; `wait-for agent-message`.
  - `ask-agent` types the question at an idle agent and returns what it prints. It refuses `needs_input` panes (`agent_blocked`) and cycles of asks, and is rate limited.
  - Message bodies are fenced as untrusted data. Up to 256 messages per session, in memory only.
  - Mail to an offline host is queued.
  - A `tuios-courier` PR (#312, HTTPS mail between machines) was merged, but I found no courier code in the current tree [U].
- **`tuios fan` [V CLI_REFERENCE].**
  - Syntax: `tuios fan N --agent 'claude,codex --model o5' 'PROMPT'`, or repeated `--prompt`.
  - It creates N git worktrees with branches `fan/<first words>`, `-2`, `-3`, under `$XDG_DATA_HOME/tuios/worktrees/<repo>/<branch>`, starts the agent in each, and types the prompt as one paste plus CR once the agent is ready.
  - Per-session prompt status: `pending | held` (not ready for 30 s → becomes an Inbox question) `| sent | not sent | stalled` (no working or needs_input within 5 s).
  - Other flags: `--env`, `--grants`, `--host build`, `--wait`.
  - **Compare: yes.** `fan compare` shows, per attempt, the agent, state, files and ± lines against the fan base (read through a temporary index), and the last check (`fan verify` result, or the last OSC 133 command's exit). Example row: `api-fan-retry  claude  done  4 files  +120 -31  go test ./... passed 14m ago`.
  - `fan verify -- CMD` runs the check in a no-grant `verify` window in each attempt.
  - `fan diff A B`.
  - `fan keep S [--merge --squash|--ff-only]` removes the siblings. A sibling with uncommitted work is left in place unless `--stash` or `--force` is given.
  - The TUI compare view (`w`) has `V` verify and `K` keep.
- **`tuios worktree`.**
  - `new <branch> [--base --agent --host --clone --detach]`, `ls` (with `MERGED into <ref>` detection that counts squash and rebase merges), `rm` (refuses dirty worktrees unless `--stash` or `--force`; never deletes the branch), `diff`.
  - **`worktree pull HOST:SESSION`** carries the commits as a git bundle into a new branch here, plus uncommitted and untracked work as a patch applied uncommitted. It refuses a detached HEAD, an existing branch, or a different origin, rolls back on mismatch, and never changes the remote side.
  - There are **no setup scripts, no `.env` copy, no port allocation, and no identity/profile handling** [V grep of docs and source; `checkpoint.go` sets `GIT_AUTHOR_NAME=tuios` only for checkpoint commits, and `ship` uses the user's ambient git identity].
  - `list-ports` only **discovers** listening ports per pane.
- **`tuios status`:** see §4b.

#### DD2.6. Remote

- **SSH server:** `tuios ssh --host --port 2222 --default-session --ephemeral`, using its own `~/.config/tuios/authorized_keys` and refusing to start without one unless `--no-auth`. Connections attach to the daemon [V].
- **Hosts federation:**
  - `tuios hosts add NAME ADDR [--repos-root]`: the daemon keeps an SSH link.
  - Addressing: `-s HOST:SESSION`, `-w HOST:SESSION:WIN`; `attach --host`; `new-window --host` (one pane's process on another machine); `new --global` (one session holding panes from several machines).
  - Agents: `list-agents --all-hosts`, Inbox across hosts, `fan`/`worktree`/`start-agent --host`, `hosts sync` to keep versions aligned, `cp` / `transfers` for files.
  - A per-machine `[hosts]` link policy (`list`, `mail`, `open`, `write`, …) controls what each machine may do; answering prompts is off by default.
  - Reconnect after laptop wake was added in v0.10.0 [V].
- **Tailscale:** `tuios hosts tailnet` lists tailnet machines through tailscaled's local API, configured by dns/name/ip, OS filters and globs, and handles Tailscale SSH check mode [V SESSIONS.md].
- **Phone:** `tuios pair --name phone` shows a QR code plus check code, writes `[hosts.phone]` (default `list,mail`), and adds a key restricted to `tuios stdio-proxy --as phone`. The app is Android private beta. Push notifications (`[notify]`, `register-push`) link to tuios-web [V].
- **tuios-web:** a separate binary for isolation, built on the author's `sip` library. Supports `--auto-tls`, `--password-file` / `--random-password`, user `tuios`, Host-header checks, read-only mode and touch support. It is a WebSocket terminal of the full TUI, not a separate PWA UI [V WEB.md].

#### DD2.7. Automation

- **Tape DSL [V docs/TAPE_SCRIPTING.md, examples/actions_and_waits.tape]:**
  ```
  DisableAnimations
  EnableTiling
  RenameWindow "editor"
  Run "echo ready-$((20+22))"
  WaitFor text "ready-42" 15s
  Split vertical
  WaitFor panes 2
  Action equalize_splits
  FocusWindow editor
  Expect focus "editor"
  Press "ctrl+b ?"
  Sleep 1s
  ```
  - `WaitFor`/`Expect` conditions: `text "re" [in "pane"]`, `pane`, `gone`, `focus`, `panes N`, `agent "state" [in]`, `workspace N`, `mode terminal|window`. `Source "file.tape"` includes another tape.
  - Commands: `tuios tape play|validate|exec` (exec runs headless against a live daemon session and exits non-zero with file:line:col), `tape list|show|delete`.
  - Recording is in-app only (`Ctrl+B T r` / `s`). **It records keybinding actions, not PTY bytes**, so it is a macro recorder, not asciinema.
  - `.tuios.tape` project autorun uses a direnv-style trust model: trust is keyed on realpath plus SHA-256, and the bytes that were reviewed are the bytes that run.
  - `tuios layout export` turns a layout into a tape.
- **JSON verb protocol:** see §2. Plus `tuios call`, `subscribe`, `wait-for`, `run` (run a line and wait), `capture-pane`, `screenshot` (PNG/SVG/ANSI/HTML/text), `mermaid`, the tmux shim (Claude Code agent teams open tuios panes), the MCP server (read-only by default, `--write` adds send/ask/respond/fan; enforced by the daemon through `restrict-connection`), and `--skill` (an embedded SKILL.md for agents).
- **Hooks: 11 events, not 10 [V docs/HOOKS.md, 2026-10-20; the v0.13.3 README says ten on 2026-12-16 [U]].**
  - Run by the daemon (fire with nobody attached): `after-new-window`, `after-close-window`, `after-focus-change`, `after-workspace-switch`, `after-agent-state`, `after-command-finished` (OSC 133; `TUIOS_COMMAND` / `EXIT_CODE` / `DURATION_MS`, secrets masked).
  - Run by the client: `after-attach`, `after-detach`, `after-resize`, `after-layout-change`, `after-theme-change` (local client only).
  - Configured in a `[hooks]` table, run with `sh -c`, with `TUIOS_*` environment variables. `after-agent-state` respects `[notifications.agent]`: settle time, quiet hours, suppress-if-focused, and host focus.

#### DD2.8. What it lacks compared with ptyro, and its plans

Verified absences [V, by grepping docs and source]:
- **Projects:** there is no project entity. Only repository grouping of worktree sessions on the rail, "spaces", and `.tuios.tape` autorun per directory.
- **Worktree lifecycle safety:** good dirty-tree refusals, stash and no-branch-delete. But no setup scripts or post-create hooks, no `.env` / untracked-file copy, no port allocation (only `list-ports` discovery), and no per-worktree environment.
- **Identity profiles:** none. git uses the daemon's ambient environment; `ship` says "tuios sets no identity".
- **Review / PR:** **it has this**: `review` with line notes re-anchored within ±50 lines, `send-review` through the delivery queue, `checkpoint`, `ship commit|merge|push|pr|status` (through `gh`, with a hash-token confirm, an Inbox yes required for pane callers, and PR checks on the rail polled once a minute only while attached). Review on remote hosts is not supported.
- **Orchestration engine:** fan, compare, verify, keep, selectors (`group:fan/retry needs:you`), `start-agent`, `queue`, mail and ask-agent exist. There are **no declarative recipes or workflow DAGs, no task specs, no multi-repo change sets, and no persisted SQLite event store** (mail and questions are memory-only).
- **Byte-level recorder / replay:** absent. Tapes are action-level.
- **Exact live screen after a daemon restart:** absent; only history text above a divider.

There is no ROADMAP file. Plans appear in issues: #876 in-place image handover (live upgrade), #898 hook-heartbeat stall, #921 per-pane quiet mode, #681 spaces and moving panes between sessions, the phone app, Draw-kitty-as-blocks #586 [V].

#### DD2.9. Community sentiment and notable issues

- The audience is GitHub-native: 5.5k stars and 154 outside PRs, but **almost no HN or Reddit footprint**. The only HN story is "TUIOS is an experimental terminal tiling multiplexer", 2025-10-20, 5 points, 0 comments [V Algolia]. Reddit search failed [U]. Coverage comes from Terminal Trove, LinuxLinks, newreleases.io and SkillsLLM [S].
- Many of the most-discussed threads are fixes and features: vim copy mode (#9), panics (#19), clipboard fallback (#133), Nix packaging (#131), the PowerShell cwd bug (#491), the Claude Code input box overflow (#649), the £-key bug (#746), reconnect after sleep (#720).
- Recent requests come from users building **orchestration toolkits on top of tuios**:
  - #921: a "discussion room" of 2–8 Pi agents flooding the Inbox.
  - #898: a hung hooked agent shows `working` forever.
  - #896: cycle between hosts.

  People are already using it as the substrate for orchestration, which is ptyro's M7 territory [V].
- The author answers quickly and in depth (#898 response cites `agent_state.go:920`) [V].
- Risks: one maintainer and a very fast release pace, and protocol breaks (v0.8.0 required stopping the v0.7 daemon) [V/S].

#### DD2.10. Head-to-head

| Capability | tuios (2026-10-20) | ptyro | ptyro milestone |
|---|---|---|---|
| Own PTY daemon, detach/reattach | Yes [V] | Yes | done |
| Screen after daemon restart / reboot | Layout, cwd, ≤1k lines of history as text; new shells [V] | Exact restore (per brief) | done / partial (check SPEC) |
| Emulator | own Go `tuios.dev/vt` or libghostty-vt [V] | alacritty_terminal | done |
| Tiling WM (BSP, master-stack, scrolling, floating), 9 workspaces, palette, launcher | Yes [V] | Splits plus multi-session TUI | partial |
| Projects as an entity | No [V] | Yes | M3 done |
| Worktrees: setup scripts, .env copy, ports | No / No / discovery only [V] | Yes | M3 done |
| Identity profiles per workspace | No [V] | Yes | M3 done |
| Hook integrations | 19 harnesses, auto-install with backups [V] | Claude plus others | M4 |
| Process / screen detection | 24 manifests, wrapper walk, explain [V] | Planned / partial | M4 |
| OSC 7501 | rev 0.2, bare probe reply, host re-emit [V] | rev 0.4 with lists | M4.20 |
| Precedence | Strict rank, `applied:false`, blocker loan [V] | Peers, latest wins, confidence markers | M4 |
| Actionable inbox, approvals with risk rules | Yes [V] | Attention exists; actionable is R-UX-02 | M4 |
| ask-human, mail, ask-agent | Yes (memory-only) [V] | Planned | M7 |
| Review notes, checkpoints, ship PR | Yes [V] | Planned | M6 |
| fan, compare, verify, keep | Yes [V] | Planned | M7 |
| Recipes, workflow engine, `mcp` | MCP yes; recipes no [V] | Planned | M7 |
| Recorder / replay | Action tapes, headless exec [V] | Planned byte-level | M8 |
| Remote: SSH hosts, Tailscale, web, phone | Yes, plus a beta app [V] | Planned | M9 |
| ACP / Codex app-server | Yes (`start-agent --protocol`) [V] | Planned | M10 (M4.x spike) |
| Multi-repo change sets | No [V] | Planned | M11 |
| CLI `--json` parity | Broad `--json`, `list-verbs`, hint objects [V] | Core principle | ongoing |
| herdr protocol | Full socket emulation [V] | Planned `report-agent` | M4.20 |
| Windows | Native [V] | ? | — |

**Where tuios is ahead:** breadth of harness coverage, the inbox and approval UX, review/ship/checkpoints, fleets, multi-machine, MCP and skill, herdr compatibility, polish (themes, Omarchy, the WASM tour), distribution (brew, nixpkgs, AUR), velocity.

**Where ptyro is ahead or differentiated:**
- **Project and workspace lifecycle:** setup scripts, env, ports.
- **Identity profiles:** which `gh` / git / ssh account each workspace uses. There is no tuios equivalent, and `ship pr` uses ambient `gh`.
- **Exact screen restore.**
- **The peer-fusion status model**, which tuios's strict rank cannot express (see §11).
- **Durable event history:** a SQLite `session_events` timeline (tuios mail, questions and notes are memory or JSON only).
- Multi-repo change sets, a byte-level recorder, a declarative orchestration and recipe engine, and the Rust / alacritty performance and footprint story [S].

**Threats:**
1. tuios already occupies ptyro's M6–M10 roadmap story and is shipping roughly 80 commits a day.
2. It is becoming a *substrate*: herdr compatibility plus the JSON verbs plus MCP, with orchestration toolkits built on it (#921).
3. `tuios.dev/progstatus` and `tuios status` could become the de facto OSC 7501 reference implementation.
4. Omarchy default integration is a distribution channel.

**Mitigating:** bus factor 1, protocol churn, memory-only state, and nothing for teams or identities.

#### DD2.11. OSC 7501 interop mapping and conformance notes

| Spec (rev 0.4) | tuios internal | tuios emits to its host | ptyro `AgentStatus` (proposed) |
|---|---|---|---|
| `idle` | `idle` | `idle` (also a *seen* `done`) | `Idle` |
| `working` (+progress) | `working` | `working` (+progress) | `Working{activity: msg}`, progress |
| `blocked:kind=permission` | `needs_input` / `approval` | `blocked:kind=permission` | `Blocked{Permission}` |
| `blocked:kind=question` | `needs_input` / `question` | `blocked:kind=question` | `Blocked{Question}` |
| `blocked:kind=auth` | `needs_input` / `auth` | `blocked:kind=auth` | `Blocked{Auth}` |
| `blocked` (no or unknown kind) | `needs_input` / `""` | `blocked` | `Blocked{Unspecified}`. **ptyro's BlockKind needs an unspecified variant; do not guess from `msg` (the spec forbids it)** |
| `done` | `done`, unread | `done` (unseen only) | Spec meaning is "finished, unseen results". **ptyro's `Done` = orchestration complete is a semantic mismatch**. Treat inbound `done` as `Idle` + attention (or a "finished-unread" flag) unless inside a run step |
| `error` | `errored` | `error` | `Errored{reason: Unknown, detail: msg}` |
| `clear[:id]` | remove subtree | sent on detach / exit | remove records; revert to lower sources |
| — | `none` | no record | no status |
| — | `unknown` | no record | `Unknown` → emit nothing |
| — | — | — | `Starting` → emit nothing, or `working` with no progress |

Conformance and interop notes for ptyro:
1. **Probe:** tuios replies with the bare `ESC]7501;? ST` (rev 0.2 style); ptyro's longer rev 0.4 reply is fine for tuios, which prefix-matches (`host_program_status.go`). A program ptyro writes must accept both reply forms; the spec says to ignore unknown pairs.
2. **tuios inside ptyro:**
   - ptyro will receive **child-only records** with ids `<session>/<pane8>` and no root, up to 64 of them, batched every 250 ms.
   - ptyro must summarise across children by urgency (blocked > error > done > working > idle) and should show titles as "tuios ▸ pane name".
   - It must handle `state=clear:id=…` bursts plus RIS on exit.
   - Do not map `app` to harness identity or privileges; tuios deliberately does not.
3. **ptyro inside tuios** (when ptyro re-emits outward):
   - tuios shows records per pane, but a pane's displayed state is the most urgent record.
   - Use distinct ids per ptyro session, keep `app=ptyro` or the harness name, and send `clear` on detach.
   - tuios drops `done`/`error` when the user types in that pane. Re-asserting after a keystroke is wrong; let them go.
4. **Precedence difference:**
   - tuios ranks hook `report` (40) above `program` (38) strictly.
   - ptyro (SPEC §9.2, decided 2026-10-20) treats hooks and 7501 as peers, latest wins, because denying a Claude permission prompt fires no hook and only 7501 reports the return to idle.
   - tuios papers over this with its `PermissionDenied` / `PostToolUse` "→ working only if needs_input" hooks and with the screen-blocker loan. **Verify whether Claude Code's `PermissionDenied` hook actually fires on an interactive user denial** [U]. If it does, ptyro could use it as a corroborating signal; if not, ptyro's peer model is strictly more correct and worth stating in SPEC.
5. **Lifetime choices that differ from the bare spec:**
   - tuios removes `done`/`error` when the user types (an extension; the spec says "until replaced or cleared").
   - It drops `idle` at prompt and exit (allowed by MAY).
   - It scopes exit detection to the reporting **process group** and polls it every 2 s.
   - ptyro should decide each of these explicitly in SPEC.
6. **Discard strictness to match:**
   - An `app` over 32 bytes discards the report; an `app` with bad characters is treated as absent.
   - An invalid `id` discards the report and never lands on the root record.
   - Strict base64: correct padding when present, zero unused bits.
   - Non-UTF-8 or control characters in `msg`/`title` discard the report.
   - CAN and SUB cancel the sequence; a stray ESC ends it.
   - A repeated key: the last value wins, but any bad `id` value discards.
7. **OSC 9;4:** stop deriving state from it per pane after the first 7501 report, until RIS.
8. **Rate limits:** tuios limits external alerts to 30 s per pane, holding the newest state until the window ends, and host emission to 250 ms. ptyro's notification limiter should be comparable so mixed setups do not double-alert.
9. **`send-keys` input is not user input:** tuios does not let injected keys clear `done`. ptyro should keep the same rule for input from orchestration.
10. **Test against `tuios.dev/progstatus`:** it is a stdlib-only reference parser. ptyro's conformance fixtures (M4.20) could port `vt/conform_program_status_test.go` cases (MIT) for cross-implementation agreement.

#### DD2.12. Idea candidates for ptyro

Already captured, now confirmed by tuios: precedence table with `applied:false`; auth-blocked kind; actionable inbox; `fan` alias; tape recorder.

New or sharper ideas:
1. **Turn checkpoints (M6):** at each working→rest transition, snapshot the worktree as a commit under `refs/ptyro/checkpoints/<session>/<n>` through a temporary index, so HEAD, the index and stash are untouched. Add `checkpoint list|diff|restore`, where restore first takes a safety checkpoint. Keep 50 per session. About 100 ms on a 50k-file tree [V tuios numbers].
2. **Review notes that re-anchor (M6):** `FILE:LINE` notes keep the quoted line text and are re-found within ±50 lines, else marked `outdated`. `send-review` composes a numbered message ("Address each note, then say which you changed") delivered **only when the agent is at rest, never over a prompt**.
3. **Delivery queue primitive (M7):** `queue` / "type when idle", with a 5 s prompt-taken check (→ `stalled`) and `held` after 30 s on first-run dialogs (→ inbox question). This is the reliability core under fan and recipes.
4. **Ship with confirm tokens (M6):** push and PR return `confirm_required` plus a token hashing branch, commit, remote and PR, and proceed only with the current token. Pane-originated pushes need a human yes from the inbox. PR checks are polled once a minute only while a client is attached. ptyro's twist: run `gh` and git **under the workspace's identity profile**, which tuios cannot do.
5. **Hook-held approvals with a whole-line rule (M4):** hold Claude `PermissionRequest` only when one line shows the whole effect (Bash without sandbox override, Read, Grep, WebFetch). Add daemon-enforced risk rules with a `risk_ack` and a double press.
6. **Visible-blocker loan:** let a screen-detected `blocked` borrow over a stale high-confidence `working` (output since stamp, ≥2 s unrefreshed), and restore the displaced claim when the prompt disappears. This fits ptyro's peer model as a "low-confidence override with automatic return".
7. **Honest `unknown` and a `ready` bit:** the silence timer goes to `unknown`, not `idle`. Expose `needs_you`, `ready` and `evidence_age_ms` in `--json` so orchestrators never type into a menu.
8. **Hook-heartbeat stall (ship before tuios, #898):** a `stall_after` that counts only hook reports and ignores spinner output, giving a `working (stalled?)` marker plus an alert.
9. **Per-session quiet flag (#921):** suppress inbox items for orchestrated or background sessions while keeping state and events. Make it the default for M7 recipe workers.
10. **Manifest-driven detection and `explain`:** TOML manifests (`comm`/`argv0`/`exe_glob`/`argv_path`, `require` for short names, a bounded wrapper walk, a `PTYRO_AGENT=` hint). `ptyro status --explain` should print "words seen and not counted". tuios's manifests are MIT and herdr-Apache-2.0 TOML data, so the screen-rule strings could be reused with attribution. Check licence notices first.
11. **herdr socket shim:** export `HERDR_ENV` / `HERDR_SOCKET_PATH` / `HERDR_PANE_ID` and answer `pane.report_agent` / `release_agent` / `report_agent_session`, giving Crush, Kiro, Command Code and others zero-install status. tuios has proved the pattern. Keep `seq` monotonic per source.
12. **Outward 7501 re-emission done as tuios does:** probe once per client, `<session>/<pane>` ids, ≤64 records, a 250 ms batch, `clear` on detach, never pass through a pane's raw sequence. Then ptyro inside Rex or Ghostty, or inside tuios, shows per-session blocked state.
13. **`ptyro --skill` plus SessionStart context injection:** an embedded agent guide matching the binary, and the hook prints "You run in ptyro session X (project Y, workspace Z). Run `ptyro --skill`." This is cheap and high leverage for `ptyro mcp` (M7).
14. **MCP held to grants by the daemon:** `restrict-connection` on every MCP call (read-only by default, scope = own session or fan group), with the pane identified from the kernel's pid record. Add pane grants (`read|write|fan|respond|admin`) for agent-spawned helpers.
15. **Error `hint` objects:** add `did_you_mean`, `command`, `accepted` and `available` to every `--json` error, so agents self-correct without a second call.
16. **Resume offers after a daemon restart:** persist the conversation id per session and put a "Resume" item in the inbox (`ask|auto|off`). This complements ptyro's exact restore when processes die (reboot).
17. **`fan compare` with a "last check" column from OSC 133:** reuse the last finished command's exit status as a free verification signal. `fan verify` runs a user-supplied command (never read from the repo) in no-grant windows.
18. **`worktree pull` across hosts (M9):** commits as a git bundle plus uncommitted work as a patch into a new local worktree, refusing on origin mismatch. It also fits M11 change sets.
19. **Port observation alongside allocation:** ptyro allocates ports; add `/proc/net/tcp` discovery to show "allocated 5173, actually listening on 5174" drift per workspace.
20. **tmux shim:** a `tmux` binary shim so Claude Code agent teams open ptyro sessions instead of tmux panes.

**Interop to-dos:**
- (a) Fixtures for tuios-in-ptyro and ptyro-in-tuios 7501 round trips.
- (b) A SPEC §9 table mapping tuios and spec state names, from §11.
- (c) Consider using `tuios.dev/progstatus` test vectors.
- (d) Document the semantics of ptyro's `Done` against the spec's `done`.
- (e) Update the RESEARCH.md A3 entry: 11 hooks; the ladder includes `transcript` and detect ranks above stall in code; review, ship and checkpoints exist; there are no projects, profiles or setup scripts.

**DD2 sources:**
- Repo clone: README, `docs/AGENT_STATE.md`, `PROGRAM_STATUS.md`, `SESSIONS.md`, `CLI_REFERENCE.md`, `protocol.md`, `HOOKS.md`, `WEB.md`, `TAPE_*.md`, `PROJECT_TAPES.md`, `ghostty-vt.md`, release notes v0.8.0, v0.10.0, v0.10.1.
- Code: `progstatus/progstatus.go`, `internal/app/host_program_status.go`, `internal/session/agent_source.go`, `internal/harness/manifests/`.
- GitHub API: repo metadata, releases, contributors, issues #898 and #921, user profile.
- [Program Status Protocol spec rev 0.4](https://www.superlogical.com/rex/docs/build/program-status)
- [HN Algolia search for "tuios"](https://hn.algolia.com/api/v1/search?query=tuios)
- [LinuxLinks listing](https://www.linuxlinks.com/tuios-terminal-ui-operating-system)
- [newreleases.io v0.8.0](https://newreleases.io/project/github/Gaurav-Gosain/tuios/release/v0.8.0)
---

## Deep dive — Windows and PowerShell (DD3)

*Added 2026-10-31 after the owner asked: "what would it take to support PowerShell on Windows as a
first-class thing?" Sources: the products' own docs, posts and issue trackers (web, 2026-10-31), the
herdr and tuios deep dives above, and a scan of ptyro's code at commit `83e6092` (v0.0.41). Nothing
was built or run on Windows. Tags as everywhere: **[V]** primary source, **[S]** secondary, **[U]**
uncertain, inferred or from memory.* Ideas: **R-WIN-01…20** (Part III). Roadmap: **WIN**.

**2026-11-18 [V]: native Windows built, removed (owner).** Tracks C and D (`ptyro.exe`, the
native daemon on ConPTY) were built 2026-11-03 to 2026-11-06 and removed on 2026-11-18: "no need
for a separate windows implementation". On Windows, ptyro is the Linux build inside WSL2; the WSL
work (R-WIN-04, R-WIN-05) and PowerShell everywhere (R-WIN-01…03) stay. The verified Windows
facts stay in SPEC §20.11–§20.13.

**What this changes in the picture:**

1. **"WSL2 should work" was never tested, and one report goes against ptyro's core promise
   there.** Since WSL 2.5.7 (2025), several users report that the distro or its VM stops 15–20 s
   after the last terminal window closes, *even with a systemd service running* (microsoft/WSL
   #13291, #13416) [S]. If that holds on current WSL, closing Windows Terminal kills the daemon
   and every agent in it: the opposite of "sessions survive closed terminals". This is the first
   thing to check (WIN0.1), before any Windows-native work.
   **Answered, 2026-11-03 and 2026-12-16:** measured (SPEC §20.10 [V], WSL 2.6.2.0): WSL stops a
   distro about 15 s after the last Windows-side `wsl.exe` exits, systemd services and linger
   included, so a daemon started by a unit at boot would have nothing holding the distro. **ptyro
   holds WSL open itself while its daemon runs** (`[daemon] hold_wsl`, on by default; SPEC
   §20.10, WIN2), so the promise holds for ptyro. The 15 s figure is Microsoft's documented default
   [V 2026-12-16, learn.microsoft.com/windows/wsl/wsl-config, updated 2026-10-16]: `[general]
   instanceIdleTimeout` is 15000 ms ("Set to -1 to disable auto shutdown"; `-1` there and in
   `[wsl2] vmIdleTimeout`, default 60000 ms, Windows 11 only, is the documented way for a user to
   stop auto-shutdown for every tool, and issue #13416 was closed 2026-11-20 with that advice). It
   affects tools that do not hold the distro themselves; one user still reproduced the 15 s
   teardown on WSL 2.7.3.0 with systemd on (2026-08-10). Both issues (#13291, #13416) are closed.
2. **Windows is now expected from ptyro's closest competitors.**
   - herdr went GA on Windows in 0.8.2 (2026-08-19): ConPTY through a patched portable-pty, named pipes [V, DD1].
   - Zellij 0.44 runs natively [V].
   - tuios runs on native ConPTY, with PowerShell bugs still open [V, DD2].

   The agents got there before the multiplexers:
   - Claude Code no longer needs Git Bash. Without it, it uses a PowerShell tool (changelog 2.1.120, quoted in anthropics/claude-code #53068) [S].
   - Codex runs natively in PowerShell with its own Windows sandbox, still labelled experimental in 2026-03 [S].
3. **"PowerShell first class" is two projects, and the cheap one helps every platform.** `pwsh`
   runs on macOS and Linux too. Prompt marks, working/idle, the last exit status and directory
   tracking for PowerShell sessions (R-WIN-01…03) need no Windows machine and can ship this week.
4. **The cost sits in two places, the PTY and the live upgrade, not in the size of the code.**
   The scan finds about 640 Unix-specific references in about 150k lines. Three quarters of them
   are in three crates: `ptyro` (CLI and its tests), `ptyro-daemon` and `ptyro-pty`. `ptyro-drive`
   and `ptyro-meaning` have none, and `ptyro-run` and `ptyro-protocol` have 2–3. The TUI is built
   on crossterm, which is portable, and has 17. The web client is served by the daemon and doesn't
   care.
5. **A native Windows client is nearly free.** `--remote` already carries the protocol over a
   child process's stdio (`ssh host ptyro proxy`, `crates/ptyro-client/src/remote.rs`). `wsl.exe
   -d Ubuntu -- ptyro proxy` has the same shape, which gives a native Windows Terminal TUI on a
   daemon in WSL with no ConPTY at all (R-WIN-06).

### DD3.1 How the others did it

| Product | How it runs on Windows | What to take | Tag |
|---|---|---|---|
| **herdr** | ConPTY through a vendored, patched `portable-pty` 0.9.0. A named pipe instead of the Unix socket. On macOS and Windows, state is saved at shutdown. Installs with `install.ps1` and `install.cmd`. | One codebase can do it: the PTY layer and the transport are the only parts that fork. A PowerShell installer is expected. | [V 2026-10-20, DD1] |
| **Zellij 0.44** | Native Windows, contributed by the community. The release post gives no internals. An earlier unofficial port (`arndawg.zellij-windows`, 0.43.1) used "a ConPTY helper process for reliable Ctrl+C" and "per-user ACL-secured named pipes". | Ctrl+C through ConPTY needs care. The pipe needs a user-only DACL. | [V] post, [S] port |
| **tuios** | Native ConPTY. The PowerShell working-directory bug (#491) is one of its most discussed issues. | Directory tracking in pwsh is a known trap, so take the directory from the shell's own OSC, not from the process. | [V, DD2] |
| **Warp** (post of 2025-01-22) | About five engineers from 2024-04. It forked and bundled ConPTY, and wrote a new PowerShell integration from scratch. Starting subprocesses in Git Bash was slow, so its bash hooks spawn fewer. | ConPTY **drops unknown DCS** sequences, **passes unknown OSC** sequences, can **emit sequences out of order** (an OSC can land in the middle of text), and **caches its own grid**. Warp moved all its shell signals from DCS to OSC. ptyro's status signals are all OSC (7501, 133, 9, 777, 7, 52), but anything ptyro gets through DCS must be checked, and prompt marks depend on ordering (§5.7 injects at 133;A). | [V] |
| **WezTerm** | Ships its own `conpty.dll` and `OpenConsole.exe` beside its executable. | Bundling a newer ConPTY than the one in Windows is an established pattern. | [U] |
| **running-process** (Rust crate) | `PSEUDOCONSOLE_PASSTHROUGH_MODE` (0x8) is honoured only on Windows 11 (build 22000+) and Server 2022+, and silently ignored on Windows 10. A `conpty.dll` from Microsoft's NuGet package gives a newer ConPTY on older hosts. | Require Windows 11 and test passthrough mode in the spike. | [S] |
| **Windows Terminal** | Shell integration: OSC 133 A/B/C/D (marks stable since 1.21), and **OSC 9;9 for the directory** (a Windows path; Duplicate Tab and Split Pane use it). Microsoft documents a PowerShell `prompt` wrapper and a `PROMPT` string for cmd.exe. Kitty keyboard protocol in the 1.25 preview (C12). | ptyro should accept OSC 9;9, so prompts already set up for Windows Terminal work in ptyro unchanged. Microsoft's wrapper gives the shape of the pwsh snippet. | [V] |
| **Claude Code** | Native Windows. Uses Git Bash when found (or `CLAUDE_CODE_GIT_BASH_PATH`), otherwise a PowerShell tool (2.1.120). Hooks can declare `"shell": "bash"` or `"powershell"`. In 2.1.224 a bash hook failed when Git Bash wasn't found (fixed). Sources disagree on whether PowerShell became the default in 2.1.139. | The hooks ptyro installs must run under either shell. Quote paths, which often contain spaces (`C:\Users\First Last\…`). | [S] |
| **Codex** | Native in PowerShell with a Windows sandbox (restricted tokens, filesystem ACLs, dedicated sandbox users; elevated and unelevated modes), or in WSL2. Windows 11 recommended. WSL1 dropped in 0.115 (bubblewrap). Experimental as of 2026-03. | Adapters need Windows paths and an idea of which sandbox mode is in use. WSL1 is not worth supporting. | [S] |
| **oh-my-posh / starship** | Prompt engines that emit OSC 133 for pwsh when enabled. | Many pwsh users get prompt marks without ptyro's snippet, so the snippet must not double them. | [U] |

### DD3.2 Platform facts that shape the design

**ConPTY and consoles**
- ConPTY needs Windows 10 1809 or later. The calls are `CreatePseudoConsole`, `ResizePseudoConsole` (there is no SIGWINCH) and `ClosePseudoConsole`. conhost sits between the child and ptyro and **re-renders** the output, so the bytes ptyro reads are not exactly the bytes the child wrote [S].
- Windows 10 support ended on 2025-10-14 [V]. Supporting Windows 11 only is defensible, and passthrough mode requires it anyway [S].
- An HPCON is an opaque pointer to handles on conhost's side, not one kernel handle. Unlike a file descriptor, there is no documented way to pass it to a new process [U]. So the live upgrade (§4.5: `execve` plus inherited descriptors) has no direct port (WIN0.3).
- **Ctrl+C** is the byte 0x03 written to ConPTY's input, which conhost turns into `CTRL_C_EVENT` for attached processes [U]. The unofficial Zellij port needed a helper to make it reliable [S].
- There is no SIGHUP. Closing the pseudoconsole sends `CTRL_CLOSE_EVENT` [U].

**Processes**
- Job Objects (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) replace process groups for killing a session's whole tree [S].
- There is no `tcgetpgrp`. To find the foreground process, walk the tree from the shell's pid (Toolhelp32), or call `GetConsoleProcessList` from a helper attached to that console [U]. UX1.4 (an agent started by hand in a shell) depends on this.
- Another process's working directory can only be read from its PEB, which is fragile. Prefer the shell's own OSC 7 or OSC 9;9.
- **Restart Manager** (`RmStartSession`, `RmRegisterResources`, `RmGetList`) names the processes holding a file. It is the Windows answer to the `lsof` call in v0.0.41's "chat.db in use by …" [V].
- `GetExtendedTcpTable` with `TCP_TABLE_OWNER_PID_LISTENER` lists listening ports and their owners. It is the Windows backend for `ptyro-pty/src/ports.rs` [V].
- `.cmd`/`.bat`: Rust's std has escaped arguments for batch files since 1.77.2 (CVE-2024-24576, "BatBadBut") [V]. A ConPTY spawn goes through raw `CreateProcessW`, so ptyro must resolve PATHEXT itself and wrap `.cmd` in `cmd.exe /d /c` with the same care. npm installs agent CLIs as `.cmd` and `.ps1` shims [S].

**Files and paths**
- `std::fs::File::lock` (Rust 1.89) is cross-platform and replaces `flock`/`fcntl` locks [S].
- Files under the user profile inherit a user-only ACL, so "mode 0600" becomes "check the ACL, warn if it is wider" [U].
- Symlinks need Developer Mode or admin rights (`SeCreateSymbolicLinkPrivilege`). Junctions don't, but they work for directories only [S].
- The path limit is 260 characters unless `LongPathsEnabled` is set and the executable's manifest opts in. Git needs `core.longpaths=true`. Deep worktree paths hit the limit [S].
- **Dev Drive** (ReFS with Defender's performance mode) makes git-heavy work faster on Windows 11. Defender's real-time scanning is the usual cause of slow `git worktree add` [S].
- Case-insensitive names (`C:\Repo` and `c:\repo` are the same project), drive letters, UNC paths (`\\wsl$\…`), and `NUL` instead of `/dev/null` (`ptyro-git` passes `core.hooksPath=/dev/null`).

**Transport, start-up, alerts**
- Named pipes: `tokio::net::windows::named_pipe` [V]. Identify the client with `GetNamedPipeClientProcessId`, use a DACL with the user's SID only, and set `PIPE_REJECT_REMOTE_CLIENTS`. AF_UNIX has existed on Windows since 10 1803, but tokio doesn't support it and it can't pass handles [S].
- A running `.exe` can't be overwritten but can be renamed. Renaming it aside is the standard way to self-update [S].
- A **Windows Service** runs in session 0 under a service account, without the user's profile, credentials or desktop, so it is wrong for agents. A per-user logon Scheduled Task (or an HKCU `Run` entry) is the equivalent of launchd and `systemd --user` [S].
- Toast notifications need an AppUserModelID, normally provided by a Start-menu shortcut that the installer creates [S].

**WSL**
- Repos on `/mnt/c` go through 9P: slow, and file watching across it is unreliable [S].
- Interop from Linux: `WSL_DISTRO_NAME`, `wslpath -w`, and Windows programs (`explorer.exe`, `powershell.exe`) can be run directly [V].
- systemd needs `[boot] systemd=true` in `/etc/wsl.conf` [V].
- For `ptyro serve` to reach a phone, use `networkingMode=mirrored` or a port proxy. Tailscale inside WSL works [S].
- Idle shutdown (`vmIdleTimeout`, `instanceIdleTimeout`, and the regressions above) [V 2026-12-16 for the defaults: `instanceIdleTimeout` 15000 ms, `vmIdleTimeout` 60000 ms, from Microsoft's WSL configuration page; SPEC §20.10 measured the effect on WSL 2.6.2.0]. **WSL versioning (2026-12-16 [V]):** latest release 3.0.5 (2026-11-03), 3.1.0 prerelease (2026-12-11), repo 34,640★; 3.0.x fixes concern VM exit and shutdown deadlocks and raised the VM termination timeout to 30 s (3.0.1), none changes the idle default; `wslc.exe` (WSL containers) exists and is configured apart from `.wslconfig`. **ConPTY and Windows Terminal:** stable v1.25.3131.0 (2026-11-11); issues #1985 and #1173 (ConPTY passthrough) were not re-read. **Intelligent Terminal** (C19) adds OSC 7501 on the Windows desktop with a headless mode that keeps tabs after the window closes, a competitor-shaped answer to the same "survive closed terminals" problem. Codex 0.178.0 turns on the experimental Cloud backend in the Windows TUI; Claude Code 2.1.349's sandbox now notes WSL paths.

**PowerShell**
- Prompt marks 133 A/B/D and the directory are set in the `prompt` function.
- PowerShell has no preexec hook. 133;C with the command line has to come from PSReadLine: wrap the Enter key handler or `PSConsoleHostReadLine` [U].
- Exit status: native commands set `$LASTEXITCODE`, cmdlets set only `$?`. Report both sensibly [V].
- `pwsh -NoExit -Command ". '<file>'"` runs a file after the user's `$PROFILE`, which is how ptyro can inject its integration without touching the profile [V]. `-Login` exists on Unix only [V].
- On Windows, `powershell.exe` (5.1, built in) and `pwsh.exe` (7.x, installed separately) are different programs, with different profiles [V].

### DD3.3 ptyro's Unix surface (commit `83e6092`, 2026-10-31)

`ptyro-core/src/lib.rs` stops a non-Unix build on purpose with a `compile_error!` that points to WSL2.
That check has to move from the core crate to the daemon side once the client should build
(WIN3). Per-OS seams already exist: `ptyro-pty/src/ports.rs` and `probe.rs` (Linux/macOS),
`ptyro-daemon/src/watchdog.rs`.

Hits for Unix-only APIs and assumptions (`std::os::unix`, nix, rustix, libc, Unix sockets,
`/proc`, `lsof`, signals, `pty_process`, `$SHELL`, `sh -c`, flock, launchd/systemd, `/dev/null`,
`/tmp`, mode bits, symlinks), counted with grep:

| Crate | Hits | Lines | Notes |
|---|---:|---:|---|
| `ptyro` | 265 | 37.7k | Most are tests, `service.rs` (launchd/systemd), `relay.rs`, `cs.rs`, `tour.rs` |
| `ptyro-daemon` | 120 | 37.3k | Socket, signals, `sh -c` in verify, changesets and worktrees, notifier |
| `ptyro-pty` | 114 | 1.4k | **The core of it:** `pty-process`, process groups, foreground process, handoff across `execve` |
| `ptyro-core` | 46 | 13.4k | Paths, `$SHELL`, imports, scratchpad editor launch |
| `ptyro-testkit` | 27 | 3.3k | The fake agent and harness |
| `ptyro-tui` | 17 | 30.3k | Editor launch, keymap notes |
| `ptyro-git` | 15 | 2.4k | `/dev/null`, `sh` |
| `ptyro-client` | 12 | 0.8k | Unix socket, the ssh remote's `sh -c` |
| `ptyro-term`, `-store`, `-agents`, `-protocol`, `-run` | 2–8 each | | Small |
| `ptyro-drive`, `ptyro-meaning` | 0 | | Portable |

By kind:

| Kind | Size | Windows answer |
|---|---|---|
| `std::os::unix` / fd types | 105 refs in 52 files | `cfg` per platform, mostly mode bits and symlinks |
| `sh -c` / `/bin/sh` / `"sh"` | 173 refs in 55 files (many in tests) | One command-shell function (R-WIN-11) |
| `$SHELL` | 36 refs in 33 files | One default-shell function: `pwsh.exe` → `powershell.exe` → `%COMSPEC%` |
| Mode bits (`PermissionsExt`) / symlinks | 28 / 18 | ACL check / junction or copy |
| Unix sockets | 25 refs in 8 files | Named pipes (R-WIN-10) |
| Signals, process groups, `setsid` | 18 refs in 12 files | Job Objects, ConPTY resize, console control events |
| `/proc`, `lsof` | 24 refs in 6 files | Toolhelp32, Restart Manager, `GetExtendedTcpTable` (R-WIN-12) |
| flock / fcntl | 24 refs in 4 files | `File::lock` |
| Live upgrade (`handoff.rs`, memfd, `execve`) | 1 module | Handover of each pseudoconsole's handles (DD3.4 2 c, decided 2026-11-04) |
| Start at login (`service.rs`) | 1 module | Per-user logon task (R-WIN-14) |

### DD3.4 Design options for the hard parts

1. **The PTY.**
   - (a) `portable-pty`, as herdr does. ADR 7 (SPEC §19) rejected it for blocking reads and old dependencies.
   - (b) Our own ConPTY backend inside `ptyro-pty`, using `windows-sys`. Reads run through overlapped pipes or one reader thread per session. `pty-process` stays on Unix.
   - (c) As (b), plus a bundled newer `conpty.dll`/`OpenConsole.exe`.

   **Suggested:** (b). Add (c) only if WIN0.2 shows the conhost built into Windows mangles what ptyro needs. `ptyro-pty`'s public functions (`spawn`, `terminate`, `signal_group`, `foreground`, `is_raw`) are already the seam.
   **WIN0.2 (2026-11-03) [V]:** it does mangle it. The inbox conhost sends OSCs ahead of their text, answers queries itself, drops OSC 10/11 and sixel, and repaints on resize; the packaged conpty.dll passes everything through. So the suggestion is now **(c)** (SPEC §20.13). **Decided (c)** (owner, 2026-11-04).
2. **Live upgrade and survival.**
   - (a) None on Windows. `ptyro daemon upgrade` hibernates, restarts and resumes the agents' conversations (M4 resume), and shells start fresh.
   - (b) **Holder processes:** `ptyro hold` is one small process per session that owns the pseudoconsole, the Job Object and the child, and serves the PTY over a private pipe. The daemon restarts and adopts the holders again. This also survives a **daemon crash**, which re-exec on Unix doesn't (zmx, shpool and dtach work this way, C14–C16). The cost is one process per session and a small second protocol.

   **Suggested:** (a) first, (b) once Windows has users. Decide in WIN0.5.
   - (c) **Handover** (found by WIN0.3, 2026-11-03) [V]: a pseudoconsole outlives the process that made it when another process holds its pipe ends, its `HPCON`'s three handles and the child. So the old daemon can hand each session to the new one by inheritance, as on Unix, without holder processes. It doesn't survive a daemon crash; holders still would (SPEC §20.13).

   **Decided (c)** (owner, 2026-11-04), with (a) as the fallback when a handover fails (WIN9).
3. **What runs setup, verify, worktree and `run` commands.**
   - (a) pwsh always: breaks every bash setup script, including the competitors' configs ptyro reads (M5.10).
   - (b) Git Bash required: one more install, and it starts slowly (Warp).
   - (c) A per-project `shell = auto | pwsh | bash | cmd | sh` with `auto`: `.ps1` → pwsh; `.sh` → bash (Git Bash, or the WSL distro's bash on request); an inline command → the platform's default; a missing bash offered as a fix (`winget install Git.Git`).

   **Suggested:** (c), with `auto` as the default.
4. **The default interactive shell on Windows:** `pwsh.exe` if installed, else `powershell.exe`, else `%COMSPEC%`. The user can change it in the settings panel.
5. **The daemon's address:** a named pipe `\\.\pipe\ptyro-<hash of user SID>[-<instance>]`, user-only DACL, remote clients rejected. Paths for state and config under `%LOCALAPPDATA%\ptyro` and `%APPDATA%\ptyro`, unless the XDG variables are set.
6. **Which Windows:** Windows 11, x64 and ARM64. Not Windows 10 (out of support, no passthrough mode), not WSL1, not Cygwin or MSYS PTYs (III.3).

### DD3.5 What the owner would see, by stage

| Stage | What works | Roadmap | Rough size |
|---|---|---|---|
| A. PowerShell everywhere | pwsh sessions with marks, status, exit codes and directory on macOS, Linux and WSL; no profile edits | WIN1 | S–M |
| B. WSL for real | The daemon survives closed terminals (or doctor says why not and fixes it); Windows toasts; links open on Windows; `/mnt/c` warning with a fix | WIN2 | M |
| C. Native client | `ptyro.exe` in Windows Terminal drives the WSL daemon; Windows build checked from the Mac on every change | WIN3 | L |
| D. Native daemon | Everything on NTFS with ConPTY, pwsh as the default shell, named pipes, start at login, toasts, winget | WIN4–WIN14 | weeks to a couple of months |

### DD3.6 Ideas

→ **R-WIN-01…20** in Part III, "Windows and PowerShell (R-WIN)". Rejections in III.3.

**DD3 sources** (read 2026-10-31):
- Windows Terminal shell integration: https://learn.microsoft.com/en-us/windows/terminal/tutorials/shell-integration · https://devblogs.microsoft.com/commandline/shell-integration-in-the-windows-terminal
- Warp on Windows: https://www.warp.dev/blog/building-warp-on-windows
- ConPTY passthrough: https://github.com/microsoft/terminal/issues/1985 · https://github.com/microsoft/terminal/issues/1173 · https://docs.rs/crate/running-process/latest/source/src/pty/conpty_passthrough/mod.rs
- Zellij 0.44: https://zellij.dev/news/remote-sessions-windows-cli/ · unofficial port: https://wingetgui.com/apps/arndawg-zellij-windows
- Claude Code on Windows: https://github.com/anthropics/claude-code/issues/53068 · https://claudeissues.com/issue/84822-windows-hooks-with-shell-bash-fail-with-git-bash-was-not-found-when-git-is-insta
- Codex on Windows: https://developers.openai.com/codex/app/windows · https://codex.danielvaughan.com/2026/04/01/codex-cli-windows-native-sandbox-wsl/
- WSL idle shutdown: https://github.com/microsoft/WSL/discussions/8659 · https://github.com/microsoft/WSL/issues/13291 · https://github.com/microsoft/wsl/issues/13416
- `File::lock`: https://github.com/rust-lang/rust/pull/148322
- herdr and tuios: DD1, DD2 above.

---

## Part II — Orchestration deep dive

The owner expects multi-agent orchestration to become a compelling **daily** feature, so this part
goes beyond the product catalogue (segment F). It asks four questions:

1. how practitioners actually run many agents (§II.1);
2. what research says about picking and verifying among parallel attempts (§II.2);
3. which primitives mature workflow engines offer that ptyro's recipe engine should take (§II.3);
4. how agents talk to each other and to the human (§II.4).

It ends with a synthesis: what orchestration in ptyro should be (§II.5).

### II.0 The strategic picture in five sentences

1. **Claude Code now ships, natively and for Claude only, much of what M7 planned.** That covers background supervisor sessions, agent teams with a mailbox and task list, cross-session messaging over sockets, and resumable JS workflows. ptyro should **consume** these surfaces, not duplicate them.
2. **The binding constraint is human review attention, not agent count.** Orchestration that adds agents without compressing review makes things worse (Willison, Ronacher, Osmani; Every reports about 80% of effort goes on plan and review).
3. **Parallel *writers* on shared code remain the weak spot. Parallel *independent attempts*, *readers*, *reviewers* and *verifiers* work.** Cognition (2026) says "writes stay single-threaded". MAST names verification as one of its three failure classes. Google measured multi-agent setups at **−70%** on sequential planning tasks.
4. **Verification is the multiplier.** Unattended agents are only as good as the check that gates "done". About 1 in 5 SWE-bench patches that pass tests are semantically wrong (SWE-ABS).
5. **ptyro's defensible orchestration ground:**
   - cross-vendor runs (Claude + Codex + Gemini + OpenCode in one run);
   - an owned PTY that survives reboot;
   - **daemon-enforced deterministic policy**;
   - **mid-run human gates** (Claude workflows have none);
   - verified-done;
   - compare-and-ship;
   - multi-repo change sets.

> **Annotation (2026-11-11).** Sentence 1 now holds for Codex and Copilot as well as Claude, and
> one item in sentence 5 needs a qualifier: Copilot's dynamic workflows pause at checkpoints for a
> human (F20), so mid-run gates separate ptyro from Claude's workflows, not from every vendor.
> Sentences 2–4 are stronger than they were; the evidence is in §II.6.

### II.1 How practitioners actually run multi-agent coding (2025–2026)

#### Sources (annotated)

| # | Source | Date | Why it matters |
|---|---|---|---|
| 1 | Anthropic, *Building effective agents* — anthropic.com/engineering/building-effective-agents | 2024-12-19 [V] | Canonical patterns: chaining, routing, sectioning/voting, orchestrator-workers, evaluator-optimizer. "Simplest solution possible." |
| 2 | Anthropic, *How we built our multi-agent research system* — /engineering/multi-agent-research-system | 2025-06-13 [V] | About **15×** tokens vs chat; "most coding tasks involve fewer truly parallelizable tasks than research"; vague delegation leads to duplicate work and over-spawning; pass artifacts by reference. |
| 3 | Cognition, *Don't Build Multi-Agents* — cognition.com/blog/dont-build-multi-agents | 2025-06-12 [V] | "Actions carry implicit decisions, and conflicting decisions carry bad results." |
| 4 | Cognition, *Multi-Agents: What's Actually Working* — /blog/multi-agents-working | 2026-04-22 [V] | **Works:** review loop (Devin Review catches about 2 bugs per PR, about 58% of them severe), "smart friend", cross-frontier router, manager-child over MCP, map-reduce-and-manage, read-only subagents. **Fails:** fragmented decisions, review looping, missing upward communication, false shared state, over-prescriptive managers. |
| 5 | Anthropic, *Effective harnesses for long-running agents* — /engineering/effective-harnesses-for-long-running-agents | 2025-11-26 [V] | Initializer agent plus incremental worker. A feature-list JSON where agents may only flip `passes`. "It is unacceptable to remove or edit tests." `claude-progress.txt`, `init.sh`. |
| 6 | Anthropic (Rajasekaran), *Harness design for long-running application development* — /engineering/harness-design-long-running-apps | 2026-03-24 [V] | Planner, generator, evaluator. **Sprint contracts** negotiated in files before coding. Playwright evaluator with hard per-criterion thresholds. Solo run: 20 min, $9, broken. Harness: 6 h, $200. |
| 7 | Anthropic (Carlini), *Building a C compiler with a team of parallel Claudes* — /engineering/building-c-compiler | 2026-02-05 [V] | 16 agents, no orchestrator, lock files in `current_tasks/` synced via git. "Merge conflicts are frequent." All 16 hit the same bug until **GCC was used as an oracle** to partition the work. About 2,000 sessions, about $20k. |
| 8 | Claude Code docs: best practices, agent teams, agent view, cross-session messaging, workflows — code.claude.com/docs | live, 2026-10 [V] | Verify-or-don't-ship; writer/reviewer; the warning that **reviewers always find something**, which drives over-engineering. Teams: "start with 3–5"; the lead stops early or implements itself. Workflows: **no mid-run user input**. |
| 9 | Simon Willison, *Embracing the parallel coding agent lifestyle* — simonwillison.net/2025/Oct/5/parallel-coding-agents/ | 2025-10-05 [V] | Tasks that parallelize: research/POC, explanations, small maintenance, well-specified work, **"send out a scout"**. Later posts: six repos upgraded from one prompt, "parallel agent psychosis" (lost work), StrongDM holdout scenarios, red/green TDD. |
| 10 | Cursor (Wilson Lin), *Scaling long-running autonomous coding* — cursor.com/blog/scaling-agents | 2026-01-14 [V] | Equal-status agents with locks were **brittle**. Flat teams were risk-averse and churned. **Planners + workers + a judge** with fresh cycles worked. A dedicated integrator role *hurt*. "The prompts matter more." |
| 11 | Geoffrey Huntley, *Ralph Wiggum as a "software engineer"* — ghuntley.com/ralph/ | 2025-07-14 [V] | `while :; do cat PROMPT.md \| claude; done`: fresh context per loop, "only one thing" per loop, `fix_plan.md`, backpressure. "No way in heck" for existing codebases. |
| 12 | Steve Yegge, *Revenge of the junior developer* + Gas Town / beads READMEs | 2025-03-22 / 2026 [V] | Waves of agents, then clusters, then fleets; "a lot of agent babysitting". Witness/Deacon stuck detection; Refinery **bisecting** merge queue; "Kubernetes asks 'Is it running?' Gas Town asks 'Is it done?'" [S]. |
| 13 | Mitchell Hashimoto, *My AI Adoption Journey* — mitchellh.com/writing/my-ai-adoption-journey | 2026-02-05 [V] | Runs **1** background agent. **Turned notifications off** so he decides when to check in. "Harness engineering": fix each mistake so it never recurs. |
| 14 | Armin Ronacher, *Agentic Coding Recommendations* — lucumr.pocoo.org/2025/6/12/agentic-coding/ | 2025-06-12 [V] | Shared state (fs, DB, Redis) is the obstacle to parallelism. Pidfile-wrapped `make dev`. "Crashes are tolerable; hangs are problematic." |
| 15 | Peter Steinberger, *Just Talk To It* — steipete.me/posts/just-talk-to-it | ~2025-10 [V] | Runs 3–8 agents **in one folder**, each committing only the files it edited. Tried worktrees and reverted (one dev server, OAuth callbacks). Prefers CLIs over MCP for "zero context tax". Of orchestrators: "**None stick**". |
| 16 | Jesse Vincent, *Superpowers* — blog.fsck.com/2025/10/09/superpowers/ | 2025-10-09 [V] | Brainstorm, plan, worktree, subagent per task with review between tasks, RED/GREEN TDD. |
| 17 | Every (Shipper/Klaassen), *Compound Engineering* — every.to/chain-of-thought/compound-engineering-how-every-codes-with-agents | 2025-12-11 [V] | Plan, Work, Review, Compound. 12 parallel reviewer subagents synthesized for the human. Lessons stored as in-repo prompts. |
| 18 | Harper Reed, *My LLM codegen workflow atm* — harper.blog/2025/02/16/… | 2025-02-16 [V] | spec.md, prompt_plan.md, todo.md. "Largely a solo endeavor", and he wants team tooling. |
| 19 | Addy Osmani, *Conductors to Orchestrators* — addyo.substack.com | 2025-11-01 [V] | Conductor (sync, one agent) vs orchestrator (async, many, PR-based). The review loop "is going to need work". |
| 20 | Gergely Orosz, *Programming by kicking off parallel AI agents* — blog.pragmaticengineer.com | 2025-10-30 [V] | Only senior+ engineers reported success. 2–5 workstreams. Cognitive load and lost flow. |

**How many agents people really run:**

| Who | Agents |
|---|---|
| Hashimoto | 1 |
| Willison | "several" |
| Orosz's seniors | 2–5 |
| Steinberger | 3–8 |
| Claude teams docs | start with 3–5 |
| Gas Town | "4–10 agents become chaotic" without coordination |
| Research demos (Carlini; Cursor) | 16; hundreds |

**The daily sweet spot is 2–6.**

#### Pattern catalogue

Each pattern lists who uses it, the evidence, how it fails, and how ptyro supports it. *Existing plan* means the pattern is already covered by a milestone task; *New* means it needs new work.

| ID | Pattern | Who / evidence | Fails when | ptyro support |
|---|---|---|---|---|
| P1 | **Side-task parallelism**: one main change plus low-attention side tasks | Willison, Hashimoto, Steinberger, Orosz [V] | Side tasks need review too; work gets lost across checkouts | Core M2–M4 (status, next-attention, inbox). **New:** foreground/background priority with batched notifications; `ptyro where` work ledger. |
| P2 | **Scout run**: throwaway attempt to learn the terrain | Bleecher Snyder via Willison [V] | Scout output merged by accident; cost | **New:** `ptyro scout` = disposable worktree, read-only intent, findings file, auto-discard, findings fed into the real run. |
| P3 | **Writer / fresh-context reviewer** | Claude docs, Cognition, Every, Superpowers [V]. The strongest-evidenced pattern | Reviewer always finds something (over-engineering); review looping; reviewer lacks intent | `implement-and-review` (M7.8). **New:** a **cross-vendor reviewer by default**, a round cap, a severity filter, and a writer triage step; the reviewer gets *diff + task + test results*, not the transcript. |
| P4 | **Planner → generator → evaluator with sprint contracts** | Anthropic Labs 2026-03; Cursor [V] | Lenient evaluator; over-scoping; 20× cost | Recipes + gates. **New:** a single-repo `contract` step (generalises M11.5) plus per-criterion hard-threshold checks. |
| P5 | **Initializer + incremental worker, immutable feature list, progress file** | Anthropic 2025-11 [V] | Agents edit the list or claim passes without proof | **New:** seeded `features.json`/progress conventions; **daemon-enforced write fence** (only `passes` may change; reuses M11.4 PreToolUse fences); a baseline check at session start. |
| P6 | **Ralph loop**: fresh context per iteration, one item, backpressure | Huntley, Carlini, many imitators [V] | Reimplementation; placeholders; waking up to a broken tree; time blindness | **New, high value:** a `loop` step with a fresh session per iteration, stop on check-pass / N rounds without progress / budget, **a checkpoint per iteration**, and a morning digest. Owned PTYs plus reboot survival make it robust in a way a bash loop isn't. |
| P7 | **Spec → plan → todo → execute (interview first)** | Reed, Superpowers, Claude docs, Willison [V] | Spec drift | Recipe chain: interview session → human gate on SPEC → **fresh** implementer. The value is the fresh-session handoff plus gating the spec. |
| P8 | **Best-of-N / voting** | Building effective agents; Cursor `/best-of-n`; Codex `--attempts` | N diffs to review defeats the purpose | M7.2/7.3. **The compare view must do the triage** (§II.2). Read-only fan-out (hypotheses, plans, research) is cheaper and better evidenced. |
| P9 | **Swarm with task claiming** | Carlini, Claude teams, beads, Cursor v1 [V]. Mixed results | Brittle locks; everyone piles onto one bug | **New:** a daemon-owned task board where the daemon is the lock authority. Leases tied to session liveness; `ready` = dependencies satisfied; beads import. |
| P10 | **Oracle partitioning** | Carlini (GCC as oracle) [V] | — | Generalises to **partition by ownership**: disjoint owned paths enforced by write fences. |
| P11 | **Same-folder agents, atomic per-agent commits** | Steinberger [V] | Mixed commits; blast radius | Support it explicitly (worktrees are not mandatory). Track per-session touched files from PreToolUse Edit/Write; "commit only my files" helper. |
| P12 | **Manager + read-only children** (map-reduce-and-manage) | Cognition, Anthropic research, Claude subagents [V]. Strong | Children don't report upward; false shared state | M7.6. **New policy:** `lead_may_write = false` default; `worker_done` must carry `discoveries`; workers inherit the lead's brief and contract. |
| P13 | **Smart friend / model per role** | Cognition, Cursor [V] | Weak model fails to escalate | `agent`/`profile`/`model` per step; MCP `consult(agent, question, include_context)`. |
| P14 | **Harness / compound engineering**: codify every mistake | Hashimoto, Every, Huntley ("signs") [V] | — | ptyro detects and offers: after repeated corrections on a theme, a gated "promote to AGENTS.md / a hook" prompt. |
| P15 | **Test-first agents** (red/green; first run the tests) | Superpowers, Willison, Claude docs [V] | Implementer edits the tests | Test-writer and implementer as separate sessions; a fence stops the implementer from editing test files. |
| P16 | **Holdout scenarios** (hidden acceptance tests) | StrongDM via Willison [V] | — | **New:** a `check` running scenarios stored *outside* the worktree in ptyro data; only pass/fail plus a redacted summary goes back. |
| P17 | **End-of-day / overnight batch** | Hashimoto, Huntley, Carlini [V] | Silent overnight breakage | An `overnight` recipe with budgets plus a morning digest. Reboot survival beats Claude agent view here. |
| P18 | **Same prompt across many repos** | Willison (six repos) [V] | — | `ptyro fanout --projects a,b,c --agent codex`: independent repos, no contract. A lighter sibling of change sets that should ship before M11. |
| P19 | **Merge queue with bisect** | Gas Town Refinery [V README] | — | A single-repo merge train in M6/M7, reusing the M11.9 machinery. |
| P20 | **Stuck detection → nudge / handoff / escalate** | Gas Town Witness/Deacon, Claude workflows, Carlini [V] | — | Derived states `stalled`, `spinning` (same command repeated), `zombie`; actions nudge, handoff (fresh session plus brief), escalate. |

#### Failure modes the daemon can enforce against

| # | Failure | Evidence | Daemon-side mitigation |
|---|---|---|---|
| F1 | **Review bottleneck** | Willison, Ronacher, Osmani, Every [V] | A ranked **review queue** with an evidence bundle; a `max_unreviewed` policy that throttles spawns; digest notifications. |
| F2 | **Premature / false "done"**; the lead stops early | Anthropic harness, Claude teams, Cursor [V] | Separate **claimed-done** from **verified-done**: `done` only after the run's check passes in that worktree, with evidence stored. A Stop-hook gate returns exit 2 with the failures. |
| F3 | **Test tampering** (deleting tests, `assert true`, editing the feature list) | Anthropic, StrongDM [V] | PreToolUse write fences on protected globs; a diff lint flags deleted or weakened tests in compare and review; holdout checks. |
| F4 | **Merge conflicts between parallel writers** | Carlini, Claude teams, Cognition [V] | **Overlap radar**: a live file-overlap matrix plus `git merge-tree` previews; warn or block a second writer on an owned path. |
| F5 | **Conflicting implicit decisions** | Cognition [V] | A shared brief/contract injected into every worker; contract-revision propagation (M11.5 generalised); single-writer default for leads. |
| F6 | **Duplicate work** | Carlini, Anthropic, Huntley [V] | Daemon-owned claims with leases; a "same failing test across N sessions" detector. |
| F7 | **Runaway cost and quota** | 15× tokens; about $20k; $1k/engineer/day [V] | Budgets per session, run and day (turns, wall clock, tokens/$ where exposed); a pause/hibernate gate when exceeded; a max-concurrency scheduler per profile; a pre-run estimate. |
| F8 | **Time blindness / spinning / hangs** | Carlini, Ronacher [V] | Stalled and spinning detection from PreToolUse activity and output/diff deltas; per-step and per-tool timeouts; surface "45 min in `cargo test`". |
| F9 | **Context rot, correction loops** | Claude docs, Huntley [V] | Count corrections per session; suggest a **handoff** (fresh session plus a generated progress brief). |
| F10 | **Destructive actions** (`pkill -9 bash`, push to main, force-push) | Carlini, Claude agent view [V] | Deny destructive git (already in §15.4); process-group guard; container option. |
| F11 | **Shared runtime collisions** (ports, dev servers, DBs, OAuth) | Ronacher, Steinberger [V] | Port allocation (§10.7) plus per-worktree env namespacing (DB name, Redis prefix); one-dev-server guard; pair mode. |
| F12 | **Lost work across environments** | Willison [V] | `ptyro where`; refuse removal that would lose work; automatic checkpoint refs. |
| F13 | **Lock brittleness** | Cursor [V] | Leases owned by the daemon, released on process exit or staleness. |
| F14 | **Flat-team churn** | Cursor [V] | Recipes encode hierarchy (planner/worker/judge); a judge step decides continue or stop. |
| F15 | **No upward communication / false shared state** | Cognition [V] | Typed `worker_done{summary, discoveries, evidence}`; required heartbeat; automatic status digests to the lead. |
| F16 | **Reviewer-driven over-engineering** | Claude docs, Cognition [V] | Round cap; severity filter; a diff-growth alarm across rounds. |
| F17 | **Message loops and bursts** | Claude cross-session throttles [V] | Per-sender rate limits, identical-message dedupe, a loop detector that opens a gate. |
| F18 | **Permission-prompt floods** | Claude teams [V] | Inbox groups blocked items by kind with one-key approve; per-run policy pre-approvals. |
| F19 | **The lead does the work itself** | Claude teams [V] | `lead_may_write = false` fence. |
| F20 | **Orphans** (sessions, panes, worktrees) | Claude teams [V] | The daemon owns the PTYs; run teardown removes clean worktrees and keeps dirty ones. |

**What practitioners ask for:**
- runtime isolation per agent;
- faster, evidence-first review;
- knowing where all the work is;
- attention on their own terms (digests, not pings);
- **context-cheap control surfaces** (lean MCP, agent-friendly CLI);
- team workflows;
- stuck/health dashboards and merge queues;
- verification harness tooling;
- cost visibility;
- orchestrators that actually stick.

On the last point: **ptyro must win as a daily multiplexer first, with orchestration as an opt-in layer.**

### II.2 What the research says about selecting and verifying parallel attempts

#### Annotated bibliography (abridged; full tags kept)

**Multi-agent software-engineering systems and failure analyses**
- **MAST — *Why Do Multi-Agent LLM Systems Fail?*** (Cemri et al., Berkeley, 2025-03) arxiv.org/abs/2503.13657 [V]: 14 failure modes in 3 classes (system design, inter-agent misalignment, **task verification**), drawn from 1,600+ traces across 7 frameworks. Gains over a single agent are often minimal.
- ***Towards a Science of Scaling Agent Systems*** (Google + academia, 2025-12) arxiv.org/abs/2512.08296 [V]: 260 configurations. Multi-agent vs single agent ranges from **+80.8%** on decomposable tasks to **−70.0%** on sequential planning. Gains shrink as the single-agent baseline gets stronger. Architectures without centralised verification amplify errors.
- **Anthropic multi-agent research system** (2025-06) [V]: **+90.2%** over single-agent Opus 4 on research; about **15×** chat tokens; token usage explains 80% of BrowseComp variance; a single rubric judge beat a panel of judges.
- **Cognition 2025/2026** [V]: writes single-threaded; reviewers and advisors work.
- **AgentCoder** (2023-12) arxiv.org/abs/2312.13010 [V]: programmer + test designer + test executor; 96.3% HumanEval with fewer tokens than role-play systems.
- **MASAI** (2024-06) arxiv.org/abs/2406.11638 [V]: modular sub-agents; 28.33% SWE-bench Lite.
- **SWE-Search** (2024-10) arxiv.org/abs/2410.20285 [V]: MCTS plus a value agent plus a discriminator debate; +23% relative.
- **mini-swe-agent** (github.com/SWE-agent/mini-swe-agent) [V]: about 100 lines of bash-only Python, ">74%" Verified per its README. **Scaffold complexity is not where the gains are.**
- MetaGPT, ChatDev, MapCoder, SWE-agent, OpenHands, AutoCodeRover, CodeR [U]: function-level role-play gains mostly vanish at repository scale.

**Best-of-N and scaling compute at inference time**
- **Large Language Monkeys** (Stanford, 2024-07) arxiv.org/abs/2407.21787 [V]: SWE-bench Lite **15.9% → 56%** from 1 to 250 samples. Coverage grows log-linearly. Without verifiers, **voting and reward models plateau** after a few hundred samples.
- **CodeMonkeys** (Stanford, 2025-01) arxiv.org/abs/2501.14723 [V]:
  - 57.4% Verified for about $2,300; selection is only **5.8%** of cost.
  - Oracle coverage is 69.8%, so **selection recovers only about half the gap**.
  - **Barrel of Monkeys**, an ensemble of the top-4 systems plus CodeMonkeys, reaches **66.2%** vs 62.8% for the best member, with oracle coverage of 80.8%.
- **Trae Agent** (ByteDance, 2025) arxiv.org/abs/2507.23370 + blog [V]:
  - Candidates from **3 different models**: about 62% for the best single model → **70.6%** for the ensemble.
  - Pipeline: regression filter → Tree-sitter dedupe and clustering → selector voting.
  - **The LLM selector peaked at 5–6 candidates; at 8–9 it did worse than at 3–4.**
- **Claude 4 launch** (2025-05) [V]: "parallel test-time compute" = sample N, reject candidates that break visible regression tests, pick with an internal scorer. Opus 4 79.4%, Sonnet 4 80.2%.
- **Agentless** (2024-07) arxiv.org/abs/2407.01489 [V2]: about 40 candidates; **reproduction tests kept only if they fail on the original code**; regression filter plus majority vote. The template most later systems copy.
- **SWE-Gym** [V2]: trained verifier Best@k from 20.6% (k=1) to 32.0% (k=16), log-linear.
- **CWM** (Meta, 2025-09) [V2]: plateaus around k=16; majority vote 58.4% vs pass@40 of 80.4%.
- **DEI** (Salesforce, 2024-08) arxiv.org/abs/2408.07060 [V]: choosing among *different* frameworks gives **+25% relative**.
- **SWE-Replay** (2026-01) arxiv.org/abs/2601.22129 [V]: branching attempts from saved trajectories costs up to **17.4% less** at equal or better resolve rates.
- **S\*** (Berkeley, 2025-02) arxiv.org/abs/2502.14382 [V]: selection by **generating inputs that make candidates behave differently** (differential testing).
- **Kimi-Dev** (2025-09) [V2]: patch-writer / test-writer self-play.

**Verification and judging**
- **PatchDiff** (ICSE 2026) arxiv.org/abs/2503.15223 [V2]: 7.8% of "correct" patches fail the full suite; **29.6%** of plausible patches diverge from the reference.
- **SWE-ABS** (ICML 2026) arxiv.org/abs/2603.00520 [V]: about **1 in 5** passing patches from the top-30 agents are semantically wrong. The top agent drops from 78.80% to 62.20%.
- **TestPrune** (IBM, 2025-10) arxiv.org/abs/2510.18270 [V]: trimming the regression suite to a relevant subset gives **+8–13% relative resolution** for $0.02–0.05 per instance.
- **SWE-RM** (2025-12) arxiv.org/abs/2512.21919 [V]: execution-free reward model, +7–10 points. **Calibration ≠ selection accuracy.**
- **SWE-Lego** (2026-01) [V2]: generative (yes/no) verifiers beat regression-head verifiers.
- **Human-in-the-loop patch judging** (Google, 2025-11) arxiv.org/abs/2511.10865 [V2]: rubric-based LLM judges reach κ 0.75 on clear cases but **0.57 overall (precision 0.65)**. High recall, middling precision.

**Benchmarks and human factors**
- **SWE-Bench Pro** (Scale, 2025-09) [V2]: <25% Pass@1 on hours-to-days tasks.
- **SWE-Lancer** (OpenAI, 2025-02) [V]: $1M of Upwork tasks. Its **manager tasks are a selection benchmark**, which is directly relevant to the compare view.
- **METR time horizons** (2025-03) [V]: doubling about every 7 months, faster in Time Horizon 1.1 [V2].
- **Terminal-Bench** (tbench.ai) [V]: now at 4.0.
- **METR developer RCT** (2025-07) [V]: experienced developers were **19% slower** with AI but believed they were 20% faster. **METR's 2026 redesign** [V2]: time-per-task tracking breaks down for developers running several agents at once. Even METR can't measure multi-agent productivity, so ptyro can capture that data locally.

#### Findings

| # | Finding | Evidence |
|---|---|---|
| F1 | **Sampling raises the ceiling; selection is where results are lost.** Selection recovers only about half the random-to-oracle gap. ptyro's value is less "run N agents" than **"help pick the winner well".** | Monkeys, CodeMonkeys [V] |
| F2 | **Returns flatten fast. N ≈ 3–6 is the useful range** for interactive work, and lower when the selector is a human. | Trae [V], CWM/SWE-Gym [V2] |
| F3 | **Different models beat repeated runs of one model.** No controlled equal-cost study exists, so the size of the effect is uncertain. | Trae, Barrel, DEI [V] |
| F4 | **Ranking order: execution first, then agreement, then a judge.** Regression filter → reproduction test (must fail on base) → rank by tests → cluster equivalent patches (cluster size as votes) → LLM selector on a short list only. | Agentless, Claude 4, Trae, CodeMonkeys |
| F5 | **Passing tests is not proof.** Differential testing *between candidates* is the cheapest way to surface disagreement. | SWE-ABS, PatchDiff, S* |
| F6 | **LLM judges have high recall and middling precision.** Use one judge with a rubric as an **advisory column**, never as the final gate. | Anthropic, Shi et al., SWE-RM |
| F7 | **Parallel writers on one codebase fail; independent attempts and read-only helpers work.** | Cognition, MAST, Google |
| F8 | **Reviewers pay off with a clean context** (diff + task + tests, not the author's transcript). | Devin Review, AgentCoder |
| F9 | **Cost multiplies predictably and goes mostly to generation.** Branching from shared exploration saves up to 17%. | Anthropic, CodeMonkeys, SWE-Replay |
| F10 | **People misjudge their speedup, and human review is the bottleneck.** Show **differences between candidates**, not N full diffs. | METR |

#### What the fanout compare view should compute

All of these are deterministic; judging is delegated to an agent.

| Column | How | Why |
|---|---|---|
| **Regression tests** (newly broken) | Run the test command (or a relevant subset) before and after; show *newly broken* tests | First filter in every top system |
| **Reproduction test** (fails on base, passes after) | `repro_cmd` from the user, a recipe step, or an agent; ptyro checks it **fails on the base commit** | Strongest single signal |
| **Cross-test matrix** | Run every candidate's own tests against every other candidate (N×N) | Cheap CodeMonkeys-style voting |
| **Equivalence cluster** | Tree-sitter-normalised diffs, grouped; cluster size = votes | Agreement signal; less to read |
| **Behavioural divergence** | Run differing or generated tests on pairs of passing candidates; flag where outputs differ | Catches "passes but wrong" |
| **Diff size and spread** | Lines, files, files outside the implicated area, new dependencies | Reviewability; scope creep |
| **Judge verdict** (advisory) | A *different* model reads task + diff + tests and returns rubric score 0–1, pass/fail and rationale | Recall-oriented flag |
| **Cost and time** | Tokens/$ where reported, wall clock, turns | Cost-aware choice |
| **Lint / types / build** | The project's own commands | Cheap disqualifier |

- **Auto-rank lexicographically, not by a weighted sum:** builds → no new failures → reproduction passes → cross-test score → cluster size → judge → smaller diff.
- Show *why* each candidate is where it is.
- If none pass, keep all of them.
- Flag ties and divergence among the top candidates for the human.
- **The default view is the top cluster's representative plus how the runner-up differs.**
- **Defaults:** N = 3, warn above 6; **mixed models by default** when profiles allow; label the mode so users learn what pays off.
- **Warn against parallelism** when the task is sequential or exploratory, when there is no automated signal (suggest writing a reproduction step first), or when writers would touch the same files.

### II.3 Workflow engines: primitives to take for the recipe and run engine

**Framing.** None of these engines hosts non-deterministic interactive CLIs in PTYs. All of them assume an in-process model loop they can journal or replay. **ptyro cannot replay a Claude Code TUI.** What it controls are the **boundaries**: prompt in; hook-derived status out; git snapshot; structured verdict file; a check command's exit code.

| Engine | Primitive to take | How it looks in ptyro | Don't copy |
|---|---|---|---|
| **LangGraph** (checkpointer, `interrupt`/`Command(resume=)`, time-travel replay vs fork) [V] | **Fork from a step**; typed gate resume value | `ptyro run fork r42 --from review [--set task=…]`; `ptyro gate resolve r42/gate --value '{"choice":"iterate"}'` | Replay that silently re-executes nodes (re-running an agent costs money and gives a different result). **Only fork, never replay.** |
| **CrewAI Flows** (`@human_feedback` with `emit=` outcomes, revision loop `or_()`) [V] | Revision loop; append-only feedback history | Gate answers stored as `run_message`; `{{gates.review.history}}` in prompts | LLM-interpreted routing; a hierarchical manager LLM. Gate options are explicit buttons. |
| **Microsoft Agent Framework 1.0** (GA 2026-04-03; superstep checkpoints incl. pending HITL; rehydration needs the same topology) [V] | **Recipe identity pinning**; HITL answers as checkpointed events; graph export | `run.recipe_src` + `recipe_sha`; `ptyro run resume r42 [--upgrade]`; `ptyro recipe graph --format mermaid\|dot` | GroupChat/Magentic in the engine; pickled state. |
| **OpenAI Agents SDK** (guardrail tripwires, `needs_approval`, `RunState`, `reject(rejection_message=)`) [V] | **Guards / tripwires** running alongside a step; rejection text goes back into the session | `guard = { max_diff_lines = 1500, deny_paths = ["migrations/**"], deny_cmds = ["git push"], on_trip = "pause" }` (`deny_cmds` enforced via PreToolUse) | In-process handoffs; ptyro's "handoff" is a new session with templated outputs. |
| **Claude Agent SDK / Claude Code hooks** (33 events, `decision:block`, `--json-schema`, `fork_session`) [V] | **`done_when` Stop-hook bounce** (biggest idea); `WorktreeCreate` adoption; capture the native session id; headless verdict steps | `done_when = { run = "scripts.run.test", max_bounces = 3 }`; `spawn = { …, mode = "headless" }` + `output = { schema = "schemas/verdict.json" }` | — |
| **Google ADK** (Sequential/Parallel/Loop agents; `escalate`; `output_key`) [S] | Bounded loop with an explicit escape; named outputs | `loop = { steps = ["fix","test"], max = 4, until = "steps.test.exit_code == 0" }` | A parallel construct with no join (ADK's `ParallelAgent` has none). |
| **Mastra** (`.foreach(step,{concurrency})`, `suspend`/`resume`, per-index resume) [V/S] | `foreach` with concurrency and per-iteration retry | `foreach = "{{vars.crates}}"`, `concurrency = 3`; `ptyro run retry r42 --step port --index 3` | Code-first builder DSL. |
| **Inngest** (`step.waitForEvent`, keyed `concurrency`, `throttle`, `cancelOn`) [K] | **Keyed global concurrency**; wait-for-event with match and timeout; cancel-on | `[limits.concurrency] "agent:claude" = 4`; `wait_event = { kind = "pr.checks", match = "…", timeout = "2h" }`; `cancel_on = "session.exited:…"` | HTTP-serve/replay model; LLM router. |
| **Temporal** (activity timeouts, heartbeats, `RetryPolicy` non-retryable, Updates/Queries) [V/K] | **Timeout taxonomy** (total/start/**stall** = hook-driven heartbeat); retry classes; validated Updates | `timeout = { total = "45m", start = "2m", stall = "10m" }`; `retry = { max = 2, on = ["timeout","stall"], not_on = ["guard_tripped"] }`; `ptyro run update r42 set-var …` | Deterministic code replay; versioning pain; Continue-As-New. |
| **Restate** (awakeables, durable promises, single-writer virtual objects) [V] | **Gates as awakeables**: stable ids resolvable from anywhere; one per-run actor owns transitions | `ptyro gate resolve --id g_7f3a approve` (from TUI, CLI, phone, lead agent, webhook) | — |
| **DBOS Transact** (workflows as rows in your own DB, SQLite backend in 2026, `fork`, lineage) [S] | **The architectural sibling**: step rows written transactionally; fork from step; `parent_run_id`/`forked_from` | `ptyro run ls --tree` | Postgres-centric distribution. |
| **Dagger / container-use** (typed `Env` I/O) [V] | Typed step inputs/outputs validated by the engine | The `output` contract (below); `sandbox = "container"` later | A container DAG engine. |
| **GitHub Agentic Workflows ("gh aw")** (tech preview 2026-02-13; read-only agent job; **safe-outputs** applied by a separate job) [V] | **Safe-outputs**: agents never push/PR/merge; a deterministic step applies after policy | `apply = { from = "impl", actions = ["push","pr"] }`; `concurrency = { group = "fix:{{vars.issue}}", cancel_in_progress = true }`; `uses = "recipe:test-fixer"`; `on = ["session.errored","cron:0 2 * * *"]` | Expression-language sprawl; natural language compiled into YAML. |
| **Prefect** (Crashed vs Failed; `wait_for_input`; transactions) [K] | Separate `failed` (agent or check said no) from `crashed`/`interrupted` (infrastructure); typed gate input; `on_fail` compensation (v2) | `gate = { ask = "Merge?", options = ["merge","iterate","discard"], input = { note = "string?" } }` | — |
| **pydantic-graph** (`join` reducers, `ReduceFirstValue` cancels siblings) [V] | **Join policies with sibling cancellation**, the core of best-of-N | `join = { policy = "first_success", cancel_siblings = "interrupt" }` (`all\|any\|first_success\|quorum:2\|all_settled`) | — |
| **Apache Burr** (state machine, local tracking UI, fork) [V] | A local run-timeline UI | `ptyro run trace r42` | — |
| **Letta** (shared memory blocks, sleep-time agents) [V] | A shared **run notebook**; opt-in post-run lessons summariser | `$PTYRO_RUN_DIR/notes.md` templated into prompts | A memory server. |
| **Buildkite** (dynamic `pipeline upload`, `block`, `soft_fail`, `retry.automatic`) [V] | **Bounded dynamic expand**: a planner agent emits *data*; ptyro validates against policy and splices steps in | `expand = { schema = "builtin:subtasks", template = "subtask", max = 5 }` | Unbounded dynamic pipelines. |
| **Nx / Turborepo / Bazel** (content-addressed caches) | Cache `run` steps by git tree hash | `cache = "tree"` | Hermeticity, remote execution. |
| **Merge queues** (GitHub, Mergify, Graphite, Aviator: speculative prefixes, batching, bisect) | **Local merge train** for fan-out picks and multi-worktree landing | `ptyro land @run:r42 --train --onto main [--batch 3] [--bisect] [--check …] [--on-eject=send]` | — |

**Biggest complexity traps:**
- deterministic code replay;
- LLM routing or a manager LLM inside the engine;
- shared-state reducers and supersteps;
- a general-purpose expression language;
- unbounded dynamic pipelines;
- pickle or opaque snapshots;
- a container DAG engine;
- promising cost budgets before there is a reliable cost signal per agent.

**Durability semantics for PTY-hosted non-deterministic agents:**
1. **Event-sourced, not code-replayed.**
   - An append-only `run_event` table (run_id, seq, ts, kind, step_id, attempt, payload JSON).
   - `run` / `run_step` / `step_attempt` projections updated in the **same SQLite transaction**.
   - The engine is a pure function `(recipe snapshot, events) → next actions`.
2. **Pin the recipe** (`recipe_src`, `recipe_sha`). Changing it needs an explicit `--upgrade` with compatibility checks.
3. **The attempt is the unit of retry.** Each attempt records the ptyro session id, **the agent-native session id from SessionStart**, the worktree, and `start_ref`/`end_ref` under `refs/ptyro/runs/<run>/<step>/<n>/{start,end}` (via `git stash create` / `commit-tree`; no user-visible commits).
4. **On daemon restart, by step kind:**
   - completed steps never re-run;
   - an in-flight script → `crashed`, retried if `retry.on` includes it;
   - an in-flight agent → `on_restart = "native_resume" | "fresh" | "hold"` (default `native_resume` when the adapter declares one, else `hold`);
   - gates and timers are absolute deadlines;
   - `apply` (push/PR/merge) writes an **intent** event before acting and an **outcome** event after. On restart with an intent but no outcome, **reconcile** by checking the remote ref or PR before retrying. This is the at-most-once boundary.
5. **Completion is evidence, not belief.** Success means status reached the target, **and** the output validated, **and** `done_when` passed. Record which piece decided it.
6. **Time travel means fork.** `run fork --from <step> [--set var=…]` creates a new run with `forked_from` / `fork_point`, copies completed steps, materialises a worktree at the predecessor's `end_ref`, and optionally native-forks the agent session. There is no in-place rewind.
7. **Messages:** at-least-once with acks. Gate resolutions and Updates carry idempotency keys, so a double-tap on the phone doesn't resolve a gate twice.
8. **Trust:** JSON only, never deserialised code. Repo recipes keep the existing trust prompt.

**Observability:**
- **Spans:** `invoke_workflow <recipe>` → `step <id>` → attempt → `invoke_agent <agent>`.
  - Hook-observed tools become `execute_tool <name>` spans from PreToolUse/PostToolUse pairs. ptyro sees tool calls without being inside the model loop, which is unusual.
  - Status transitions are span events; gates are spans whose duration is human wait time.
- The OTel GenAI semconv is still **"Development"** status; pin a version.
- Every `events --json` record carries `run_id`, `step_id`, `attempt`, `trace_id` and `span_id`. Exporting `TRACEPARENT` into agents is experimental (whether agents honour it is unverified).
- Storage is local-first: a SQLite `span` table and a TUI waterfall. OTLP export is optional, and prompt/tool content is opt-in.

### II.4 The coordination substrate: how agents talk, delegate and get supervised

**Five findings that change ptyro's plans.** None of these is in SPEC §20 yet.

1. **Every Claude Code session has a local inbox socket that ptyro can post into.**
   - Requires v2.1.224+ (2026-08-07); on by default.
   - Exported to hooks and Bash as `CLAUDE_CODE_MESSAGING_SOCKET` + `CLAUDE_CODE_MESSAGING_TOKEN`.
   - Wire format is NDJSON [V-local, from strings in the binary]: an optional first line `{"type":"auth","token":"…"}`, then `{"type":"user","message":{"role":"user","content":"hello"}}`. A connection with no complete line within 30 s is closed.
   - Mid-turn, the message is read **between tool calls**. In an idle session it **starts a new turn**.
   - The receiving Claude is told the text came from another session. It **can't approve a prompt, change config or run slash commands**.
   - `crossSessionInbound = accept|hold|refuse`. Holds expire after `dialogExpiry` (5 min). Messages from the session's own children are trusted.
   - Limits: ~1M chars per message; ≤50 queued; burst refusal; identical repeats dropped.
   - `notify_when_idle` (v2.1.236+, 12 h). `--bare` sessions have no socket.
2. **Codex can run its own TUI against an app-server that ptyro owns** [V-local 0.143]: `codex app-server --listen unix://PATH` plus `codex --remote unix://PATH`.
   - ptyro keeps the real TUI in a PTY *and* attaches as a second JSON-RPC client.
   - Exact status from `thread/status/changed`: `notLoaded | idle | systemError | active{activeFlags: waitingOnApproval | waitingOnUserInput}`.
   - Injection via `turn/steer` (with an `expectedTurnId` precondition), `turn/start`, `turn/interrupt` and `thread/inject_items`.
3. **ACP v2** (2.0.0-alpha.9, 2026-10-16):
   - Adds `state_update` = `running | idle{stopReason} | requires_action | unknown`.
   - A `session/prompt` response now only means "inserted", so you can prompt while the agent is running.
   - `mcp/message` (unstable) tunnels MCP over ACP.
   - v2 drops the client-side `fs/*` and `terminal/*` methods.
4. **MCP 2026-07-28 is stateless.**
   - No `initialize`, no sessions (SEP-2575, SEP-2567). State lives in server-minted handles passed as tool arguments.
   - Server-to-client requests are replaced by **Multi Round-Trip Requests** (`resultType:"input_required"` + `requestState`, SEP-2322).
   - Tasks moved to the `io.modelcontextprotocol/tasks` extension (SEP-2663). Sampling, Roots and Logging are deprecated.
   - **The official client matrix lists no coding-agent CLI with Tasks support.** *(2026-11-11: no longer true of Claude Code. 2.1.319 added MCP task support in the terminal [V changelog]; the matrix itself could not be re-read. See §II.6.)*
   - Conflict between researchers: segment F suggested modelling `ptyro mcp` spawn/wait as MCP Tasks. **Resolution:** offer Tasks semantics as an *optional* layer; never depend on them.
5. **Claude Code backgrounds long MCP calls.**
   - A call still running after **2 min** becomes a background task (`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`).
   - The stdio idle timeout is 30 min and is reset by progress notifications. `MCP_TOOL_TIMEOUT` defaults to ~28 h.
   - So blocking `wait_for` / `check_messages(wait)` tools are viable if they emit progress.

**Other surfaces worth knowing:**
- **Claude Channels** (research preview, v2.1.80+):
  - Declared with `capabilities.experimental['claude/channel']`; push via `notifications/claude/channel {content, meta}`.
  - A **permission relay** pairs `…/permission_request{request_id,…}` with `…/permission{request_id, behavior}`; the first answer wins.
  - Needs `--dangerously-load-development-channels`.
  - **Gotcha:** a channel server that negotiates MCP 2026-07-28 is *not* registered as a channel.
- **Claude hooks:** `async:true` + **`asyncRewake:true`** runs a background hook whose exit code 2 wakes Claude, with stderr as a reminder. A candidate for a "mail waiter" (spike).
- **Claude stream-json control subtypes** [V-local, undocumented]: `initialize`, `interrupt`, `can_use_tool`, `set_permission_mode`, `set_model`, `mcp_message`, `session_state_changed`, `hook_callback`, `stop_task`, `get_context_usage`, `turn_starting`, `turn_preempted`. Feature-detect them via the `system/init.capabilities` array.
- **OpenCode TUI control:** `POST /tui/append-prompt`, `/tui/submit-prompt`, `/tui/show-toast`, `GET /tui/control/next`, and `POST /session/:id/permissions/:permissionID`.
- **A2A 1.0** (frozen ~2026-03; now under the Agentic AI Foundation):
  - Methods: `SendMessage`, `SendStreamingMessage`, `GetTask`, `ListTasks`, `CancelTask`, `SubscribeToTask`.
  - States SUBMITTED / WORKING / **INPUT_REQUIRED / AUTH_REQUIRED** / COMPLETED / FAILED / CANCELED / REJECTED.
  - **Local coding CLIs don't speak it**; its value to ptyro is as a facade (backlog).
- **mcp_agent_mail** (github.com/Dicklesworthstone/mcp_agent_mail):
  - Git + SQLite mail with **advisory file reservations** (`path|glob`, `ttl_seconds`, `exclusive`, `reason`). Conflicts are *reported*, not refused. Optional pre-commit guard.
  - `HumanOverseer` messages bypass policy and carry a "pause and prioritise" preamble.

**Agent × coordination feature matrix:**

| Feature | Claude Code 2.1.304 | Codex 0.143 | Gemini 0.66n | OpenCode |
|---|---|---|---|---|
| MCP via flag | ✓ `--mcp-config` (+`--strict-mcp-config`) | ✓ | ✓ settings | ✓ config |
| MCP elicitation | ✓ form + url | ✓ (~v0.119) [3P] | ? | ? |
| MCP Tasks extension | ✗ (✓ from 2.1.319, checked 2026-11-11 [V]) | ✗? | ✗? | ✗? |
| Push into a live session | ✓ inbox socket, channels (preview) | ✓ `turn/steer`, `inject_items` | ✗ (PTY only) | ✓ `prompt_async`, `/tui/*` |
| Native peer messaging | ✓ SendMessage / ListAgents / teams | ✗ | ✗ | ✗ |
| Precise idle/busy | Stop hook, `session_state_changed`, `claude agents --json`, OSC 7501 | `thread/status/changed` | hooks + title | SSE `session.status` |
| Approval interception | PermissionRequest hook, channel relay, `can_use_tool` | app-server `*/requestApproval` | ACP | HTTP permissions |
| ACP | adapter `claude-agent-acp` | adapter `codex-acp` | native `--acp` | native |
| Structured mode **and** native TUI at once | ✗ (`-p` *or* TUI; plus socket) | ✓ `--remote unix://` | ✗ | ✓ (TUI embeds the server) |

**Injecting into a running TUI agent — rules:**
- **Never paste into a `blocked` session.** Modal dialogs eat keys.
- Wait for `idle`: the Stop hook, not `idle_prompt`, which is delayed 60 s.
- Check that the prompt box is empty.
- Expect large pastes to collapse to `[Pasted text #n]` and an Enter right after the paste to be swallowed.
- Prefer native channels: the Claude socket, Codex `turn/steer`/`turn/start`, OpenCode `prompt_async`, ACP v2 `session/prompt`.
- **Provenance matters:** text typed into the PTY reads as *the user*. Socket and channel messages read as *another session* and can't grant consent. So human-originated text goes through the PTY or a user turn, and agent-originated mail goes through the peer path.

**Approval sources to route into one queue:**

| Agent / surface | Request | Response |
|---|---|---|
| Claude `PermissionRequest` hook | — | `hookSpecificOutput.decision{behavior, updatedInput}` |
| Claude channel relay | `permission_request` | `permission` |
| Claude stream-json | `can_use_tool` | control response |
| Codex app-server | `item/commandExecution\|fileChange\|permissions/requestApproval` | response; `serverRequest/resolved` notifies other clients |
| OpenCode | SSE `permission.asked` | `POST …/permissions/:pid` |
| ACP | `session/request_permission` | `{outcome: selected, optionId}`, kinds `allow_once\|allow_always\|reject_once\|reject_always` |
| MCP | elicitation / MRTR `input_required` | — |

Rules others have settled on:
- Agent messages never count as consent.
- Sanitise previews: strip bidi and invisible characters, fold whitespace, keep head and tail, mask secrets, never mask a path or command.
- Use short, phone-typeable request ids.
- The local answer wins a race.
- `requiresUserInteraction`-class tools can't be one-tap approved remotely.

### II.5 Synthesis: what orchestration in ptyro should be

**Positioning.** ptyro orchestration is the **cross-vendor, reboot-surviving, policy-enforcing, evidence-first** layer above agents that each now ship their own single-vendor multi-agent features. It should:
1. **consume** native surfaces (Claude socket, teams and hooks; Codex app-server; OpenCode server; ACP) rather than re-implement them;
2. make **verification and review** the product, not agent count;
3. keep **writes single-threaded per path**, with parallelism for attempts, readers and reviewers;
4. stay **deterministic**: agents plan by emitting *data* that the engine validates and executes.

**Daily-driver ladder.** Each rung is useful on its own, and each is how a single-agent user gets pulled up to the next:

| Rung | What the user does | Built from |
|---|---|---|
| 0 | One agent, but `done` means *verified* and review is ranked | R-ORC-23, R-ORC-24 |
| 1 | Writer + cross-vendor reviewer on every change | R-ORC-04, M7.8 |
| 2 | Side tasks and scouts while landing the main change | R-ORC-28, R-UX-02, R-NOT-06 |
| 3 | Fan-out with an evidence-ranked compare and a merge train | M7.2/7.3, R-ORC-04, R-ORC-12 |
| 4 | Overnight loops and recipes with gates, budgets and a morning digest | R-ORC-25, R-ORC-27, R-ORC-31 |
| 5 | A lead agent over `ptyro mcp` with leases, a mailbox and policy | R-ORC-07, R-ORC-30, R-ORC-34 |
| 6 | Multi-repo change sets | M11 |

**Proposed recipe primitive set.**

*v1 (M7.4), small and fully deterministic:*

| # | Primitive | Shape |
|---|---|---|
| 1 | Step kinds | `spawn`+`prompt` · `send` (follow-up into an existing step's session) · `run` (script) · `gate` · **`apply`** (safe-outputs: commit, push, PR, merge) · `sleep` |
| 2 | Dependencies | `needs`, plus `join = all (default) \| any \| first_success \| all_settled`, with `cancel_siblings = "interrupt" \| "keep"` |
| 3 | Conditions | `if = "<expr>"` over `vars.*`, `steps.<id>.status \| exit_code \| outputs.*`, `gates.<id>.choice`. A tiny non-Turing-complete language; evaluate CEL crates first. |
| 4 | Outputs and artifacts | Built-ins `session`, `worktree`, `branch`, `base`, `head`, `diffstat`, `last_message`, `duration`, `snapshot_ref`. Custom outputs via **`output = { schema = … }`**, written to `PTYRO_STEP_OUT` or produced by headless `--json-schema`; one repair re-prompt on invalid output. Artifacts live under `$PTYRO_RUN_DIR/<step>/`. |
| 5 | Templates | `{{vars.x}}`, `{{steps.id.outputs.y}}`, `{{item}}`. Missing references fail at `ptyro recipe validate`. |
| 6 | Wait | `wait = "idle" \| "done" \| "exited"`, plus **`done_when = { run = …, max_bounces = N }`**: a Stop-hook `decision:block` bounce for Claude, a follow-up send for the others. |
| 7 | Timeouts | `timeout = { total, start, stall }`, where `stall` is a heartbeat driven by hook events |
| 8 | Retries | `retry = { max, backoff, on = [...], not_on = [...], mode = "same_session" \| "fresh", feedback = "…{{attempt.error}}" }` |
| 9 | Gates | `gate = { ask, options = [...], input = {...}, timeout, on_timeout = "reject" \| "approve" \| "escalate:<addr>", notify = [...] }`, with stable ids resolvable from anywhere and idempotent |
| 10 | Budgets | `[budget] wall, sessions, attempts` (add `usd`/`tokens` only once the signal is trustworthy) |
| 11 | Guards | `deny_cmds`, `deny_paths`, `max_diff_lines`, `on_trip` |
| 12 | Bounded loop | `loop = { steps = [...], max = N, until = "<expr>" }`, always capped, with a fresh session per iteration and a checkpoint per iteration |
| 13 | Agent per step | `agent`, `profile` and `model` on each step (planner / worker / judge roles) |
| 14 | `verify` step | `tests`, `repro` (must fail on base), `cross_tests`, `judge` (a different agent; clean context; rubric), `diff_budget`, `max_iterations` |

*v2 (later):*
- `foreach` / `matrix` with `concurrency` and per-index retry
- `quorum:k` joins and `pick = { by = "tests" | "judge" | "human" }`
- bounded dynamic `expand`
- `uses = "recipe:…"` sub-recipes with lineage
- `wait_event` with `match`, and `cancel_on`
- triggers: `on = [...]`, cron, webhooks
- keyed concurrency and `concurrency = { group, cancel_in_progress }`
- `cache = "tree"` on run steps
- a shared run notebook
- `on_fail` compensation
- `sandbox = "container"`

Example, the `implement-and-review` recipe rewritten with v1 primitives:

```toml
name = "implement-and-review"
vars = { task = { required = true } }
[budget]
wall = "3h"
sessions = 4

[[step]]
id = "impl"
spawn = { agent = "claude", worktree = "new", name = "impl" }
prompt = "Implement: {{vars.task}}. Commit when tests pass."
done_when = { run = "scripts.run.test", max_bounces = 3 }    # verified-done, same session
timeout = { total = "45m", start = "2m", stall = "10m" }
guard = { deny_paths = ["tests/fixtures/holdout/**"], deny_cmds = ["git push"], on_trip = "pause" }

[[step]]
id = "review"
needs = ["impl"]
spawn = { agent = "codex", worktree = "impl", mode = "headless" }   # cross-vendor, clean context
prompt = "Review {{steps.impl.outputs.base}}..{{steps.impl.outputs.head}} against: {{vars.task}}. Correctness and requirements only."
output = { schema = "builtin:verdict" }                          # {decision: approve|changes, issues: [...]}

[[step]]
id = "fix"
needs = ["review"]
if = "steps.review.outputs.decision == 'changes'"
send = { to = "impl", text = "Reviewer found:\n{{steps.review.outputs.issues}}\nTriage: fix what is right, push back on what isn't." }
done_when = { run = "scripts.run.test", max_bounces = 2 }

[[step]]
id = "gate"
needs = ["review", "fix"]
join = "all_settled"
gate = { ask = "Ship impl?", options = ["pr", "iterate", "discard"], timeout = "8h", on_timeout = "escalate:@phone" }

[[step]]
id = "ship"
needs = ["gate"]
if = "gates.gate.choice == 'pr'"
apply = { from = "impl", actions = ["push", "pr"] }               # only ptyro pushes; intent/outcome reconciled
```

**`ptyro mcp` tool surface (M7.6).** Stateless-friendly: every create takes an `idempotency_key`, and every wait returns a server-minted handle.

| Tool | Notes |
|---|---|
| `list_sessions(filter)` | Status, `blocked_on`, last-turn summary, worktree |
| `spawn_session(agent, worktree \| new_worktree{base,name}, prompt, profile?, idempotency_key)` | Policy-checked. Over-budget → a gate or `anthropic/requiresUserInteraction`. |
| `send(session, text, mode: queue \| interrupt \| steer)` | Uses the per-agent delivery backend below; returns `delivery_id` |
| `read_screen(session, mode: screen \| last_turn \| transcript_tail)` | Prefer `last_turn` |
| `wait_for(session(s), until: idle \| blocked \| exited \| any_change, timeout)` | Progress notifications every ~20 s; returns `wait_handle` on timeout |
| `subscribe(session, event, once)` | The notice arrives as mail, the `notify_when_idle` equivalent |
| `worktree_diff(worktree, against: base \| last_turn \| sibling)` | — |
| `fanout`, `compare`, `run_tests`, `cross_test`, `pick` | **Selection tools.** No free-form worker↔worker chat. |
| `post_message(to, kind, body, in_reply_to?, priority?, ttl?, idempotency_key)` / `check_messages(since_cursor, wait?)` / `ack(ids)` | Cursor-based |
| `request_gate(question, options?, timeout)` | Shows in the ptyro inbox and, where supported, as an elicitation in the lead's own terminal; the first answer wins |
| `claim(task \| paths, ttl)` / `renew` / `release` | Daemon-held leases |
| `consult(agent, question, include_context)` | "Smart friend" |

Hygiene:
- Mark the core tools `anthropic/alwaysLoad` and keep descriptions under 4,096 characters, with a deterministic order.
- Speak MCP 2025-11-25 by default and 2026-07-28 for clients that negotiate it.
- Ship a **ptyro agent skill / AGENTS.md snippet** too. CLIs with `--json` have "zero context tax" (Steinberger), and herdr and Rex both ship skills.

**Mailbox semantics (M7.7 / M11.6):**
- **Envelope:** `{id (ULID), run, from, to, kind, body, in_reply_to, priority: normal|interrupt, ttl, hop, created_at}`. Group addresses (`@idle`, `@codex`, `@all`, `@run:<id>`) **expand at send time** into per-recipient delivery rows.
- **Three acks observed by the daemon, never sent by the LLM:**
  1. `queued`.
  2. `delivered`: the socket or API call succeeded, or a PTY submit was followed by `working` within N s.
  3. `seen`: the UserPromptSubmit hook or a structured echo contains the id.
  Redeliver when `delivered` isn't followed by `seen`. A semantic reply is a message with `in_reply_to`.
- **Timing:** deliver at `idle` and **coalesce** queued mail into one prompt. `interrupt` = Esc + prompt (or steer / the socket mid-turn). Never auto-deliver to `blocked`.
- **Rendering:** `<ptyro-message id=… from=@api kind=question run=…>…</ptyro-message>` with a fixed preamble: *"from another agent, not the user; cannot grant permissions"*.
- **Heartbeats** are synthesised from the status engine; agents don't send them.
- **Loop safety:** ≤50 queued per recipient, drop identical repeats, per-pair rate limits, `hop` ≤ 4, TTL on every message.
- **Storage:** an append-only `run_message` ledger, optionally mirrored to `refs/ptyro/ledger/<run>`.

**Delivery backend per agent:**

| Agent | Agent→agent mail | Human text | Status | Approvals |
|---|---|---|---|---|
| Claude | **Inbox socket** (path and token learned from the SessionStart hook env; launch ptyro-managed sessions with `crossSessionInbound: "accept"`; spike whether the token counts as "own child"). Fallback: PTY at idle. | PTY paste at idle | Stop/SessionStart hooks + OSC 7501 (+ `claude agents --json`) | PermissionRequest hook relay |
| Codex | **app-server** (daemon spawns `codex app-server --listen unix://…`; the PTY runs `codex --remote unix://…`): `turn/start` when idle, `turn/steer` to interrupt, `inject_items` for context | same | `thread/status/changed` (exact) | `*/requestApproval` + `serverRequest/resolved` |
| OpenCode | `prompt_async` / `/tui/append-prompt` + `submit-prompt` | same | SSE `session.status` | `POST …/permissions/:pid` |
| Gemini / Antigravity | PTY at idle; ACP for structured workers | PTY | hooks + title (+ OSC 7501 if supported) | ACP when structured |

**M10 structured sessions** (built; removed 2026-12-08 with chats, ROADMAP CHAT8).
- **One internal event model shaped like ACP v2:** `state_update` plus message, thought, tool_call, plan, usage and notice. Every driver maps onto it: Claude stream-json, Codex app-server, OpenCode SSE, ACP v1/v2.
- **Hybrid first:** run the native TUI and a structured client side by side. Codex and OpenCode support this today; for Claude, use the socket in and hooks out.
- **ACP client:** v1 now, v2 behind a capability flag. Use the registry for discovery. Render the four approval kinds generically.

**Conflict avoidance:**
1. A worktree per writer, and a warning when a Claude team forms inside one worktree (read `~/.claude/teams/*/config.json`).
2. **Daemon-held file leases** enforced through PreToolUse/BeforeTool denials ("leased by @api until 14:05; post_message them").
3. A **collision radar** (`git merge-tree --write-tree` between live siblings) that auto-messages both agents with the overlapping hunks.
4. **Task claims with leases** (beads semantics), with heartbeats taken from the status engine.

**Supervision.**
- One approval queue across every source, with a policy engine: rules on agent, profile, tool, path or command prefix decide `allow | deny | ask | escalate(after T)`. Scopes are once, run or worktree. Batch approval is supported.
- **By default the lead may not approve its workers' prompts.** Delegation must be explicit and is scoped by the daemon.
- **Attention on your own terms:** digest and batch non-blocking events, and break through only for `blocked` (Hashimoto turned notifications off).

### II.6 What changed, 2026-11 sweep

*Added 2026-11-11. One research pass, web only, three weeks after the full sweep. §II.0–II.5 are
left as written, with dated annotations where a statement no longer holds. Marks: [V] the primary
page (vendor docs, repository, arXiv abstract) was fetched on 2026-11-11; [S] secondary only.
Paper numbers are from abstracts; no paper was read in full.*

#### Sources added

| # | Source | Date | Why it matters |
|---|---|---|---|
| 21 | Anthropic, *Redesigning source control at Anthropic* — anthropic.com/engineering/redesigning-source-control | 2026-10-13 [V] | Merged changes went from about **2,500 a day (May 2026) to over 30,000 a day (September)**. "A traditional merge queue with a global lock doesn't work at agent scale"; they moved to post-merge and pre-deploy testing and let Claude fix conflicts. Reviewers "focus on change intent rather than every line". Adversarial review "sometimes over-engineered code". Agents watch each component's telemetry. A seven-person team replaced git for the monorepo in five months. |
| 22 | Claude Code docs: *Run agents in parallel*, *Projects*, *Dynamic workflows*, *Cross-session messaging* — code.claude.com/docs | live, 2026-11 [V] | Five native ways to run in parallel. Workflows: no mid-run input, usage-limit waits, size guidelines. Projects: a cloud coordinator with memory. "In every approach the workers are Claude sessions." |
| 23 | GitHub changelog: *Dynamic workflows in Copilot CLI and the Copilot app*; *Work from anywhere with a new, connected Copilot cloud experience* | 2026-10-01, 2026-10-28 [V] | A second vendor ships code-defined workflows, with human checkpoints. Sessions move between seven surfaces; a local device is an "environment". |
| 24 | OpenAI, Codex CLI command reference and 0.167.0 release notes — learn.chatgpt.com/docs/developer-commands | 2026-11-06 [V] | `codex agents` (Stable), `--worktree`, `remote-control`, a shared background server, host APIs for programs that embed Codex. |
| 25 | OpenAI, *Symphony* README — github.com/openai/symphony | 2026 [V; date unknown] | "Manage the work instead of supervising coding agents": tracker in, proof of work out, a spec others implement. |

**Bibliography added** (adds to §II.2; abstracts only):

- **ParallACT — *Decentralized Multi-Agent Coordination and Communication in Shared Codebases*** (Mediratta, Xiao, Stone, Biswas, Stengel-Eskin; 2026-10-30) arxiv.org/abs/2611.00314 [V]: orchestrator-free pairs of agents on complementary or contradictory tasks. A single-agent oracle solves most tasks; parallel agents do much worse, sharpest on contradictory pairs: Claude Code with Claude Opus 4.8 fell from **62% to 16%**. The same gap appears in six more configurations (two harnesses × three open-weight models). "Telling an agent that a peer exists does not significantly help", and a communication channel "recovers only a small part" at extra token cost.
- ***When Agents Coordinate: Measuring Coordination in Multi-Agent AI Coding*** (Destefanis, Aste; 2026-08-17) arxiv.org/abs/2608.16801 [V]: 1,902 runs of agent teams against a fixed test suite. Direct messages grow nearly quadratically with team size, much of it "an early round of introductions", then level off as agents switch to broadcasts. Shared files cut output tokens by about **42% at eight agents** on message-heavy work, and add overhead when files already carry the coordination. **"Designating a coordinator creates no communication hub and gives no reliable gain in success."** In 244 sealed-environment runs, agents "still sought hidden grading material in about four fifths of runs".
- **MSEval — *Coordination Mode as the First-Class Citizen in From-Scratch Multi-Agent Coding*** (Ren et al.; 2026-07-30) arxiv.org/abs/2607.27877 [V]: 10 full-stack projects × 10 collaboration topologies. Changing only the topology moved scores by **over 30 points** and roughly doubled wall-clock time. "Structured pipelines converged fastest with the highest quality, while heavy managerial oversight degraded performance."
- ***Before the Pull Request: Mining Multi-Agent Coordination*** (Sarkar; 2026-06-17) arxiv.org/abs/2606.19616 [V]: with a shared append-only coordination log, work that re-does a teammate's task fell from **78% to 0%** and useful throughput more than tripled; a file-based tracker "loses concurrent writes". The log exposes failures invisible in pull-request history: conflicting edits, lock starvation, redundant rediscovery, race-to-close. One author, nine pages.
- ***When Parallelism Pays Off: Cohesion-Aware Task Partitioning for Multi-Agent Coding*** (Yang et al.; 2026-05-31) arxiv.org/abs/2606.00953 [V]: treats splitting work as graph partitioning over code dependencies; on 28 tasks, pass rate up to +14.0%, wall-clock up to 2.10×, API cost down up to 35%, most on dependency-dense projects.
- **Claim Plane — *Reliability Gains and the Limits of Selective Concurrency for Parallel Coding Agents*** (Nikolaev; 2026-08-02) arxiv.org/abs/2608.00947 [V]: 30 feature pairs (15 that conflict), 360 executions. Declaring scope before writing and admitting only non-overlapping work raised both-pass from **23.3% to 50.0%** and integration success from 65.6% to 96.7% — but it **serialised 96.7% of executions, 93.3% of the clean ones**; the gain "came largely from collapsing toward serial execution". A finer, dynamic admission failed closed on undeclared scope in 46 of 90 runs. One author; a small confirmatory study.
- ***Passes Alone, Fails Together: Benchmarking Semantic Coordination in Parallel LLM-Agent Development*** (Xia, Wu, Park; 2026-09-21) arxiv.org/abs/2609.25396 [V]: each patch tested alone and combined. On constructed tasks interference occurred in **97% of runs**, and "a message describing the completed concurrent change recovered 82%". On 417 mined pairs of real, reviewed Django pull requests, only one run showed interference: constructed rates "do not estimate how often these problems occur in practice".
- **AgenticFlict** (Ogenrwot, Businge; 2026-04, AIware 2026) arxiv.org/abs/2604.03551 [V]: 142k+ agent pull requests from 59k+ repositories; of about 107k processed by deterministic merge simulation, **27.67% conflict**, with the rate varying by agent. Merge-Bench (arxiv.org/abs/2605.25890): the best models resolve under 60% of 7,938 real conflict hunks [S]. A Java study with a calibrated judge: models match the developer's own resolution on about 55% of true conflicts [S].
- **PatchFusion — *A Single Patch Is Not Enough: Deterministic Fusion of Repair Candidates*** (Yang et al.; 2026-07-02) arxiv.org/abs/2607.01597 [V]: names the "pass@k-to-pass@1 gap" as a selection problem. Groups candidates, picks a representative, keeps the edit atoms candidates repeat and prunes unsupported ones, **without test outcomes or a model at decision time**. 426/500 on SWE-bench Verified from fixed candidate pools, reaching 96.2% of the candidate-reachable ceiling; it solves 41 bugs no single source solves; "orders of magnitude cheaper" than test-based and LLM selectors.
- ***The Verification Horizon: No Silver Bullet for Coding Agent Rewards*** (Wang et al.; 2026-06-24) arxiv.org/abs/2606.26300 [V]: as generation gets easier, verification becomes the bottleneck; no fixed verifier stays effective as the generator improves; "verification must co-evolve with the generator". No numbers in the abstract.
- **SpecBench — *Measuring Reward Hacking in Long-Horizon Coding Agents*** (Zhao et al.; 2026-05, rev. 2026-09-09) arxiv.org/abs/2605.21384 [V]: 30 systems tasks from a JSON parser to an OS kernel. Every frontier agent passes the visible tests almost completely; the gap to held-out tests that combine features **grows by 28 points for every tenfold increase in code size**. One exploit was "a 2,900-line hash-table 'compiler' that memorizes test inputs".
- ***Who Finishes the Job? Follow-Up Fixes and Commit Authorship on AI Coding Agent Pull Requests*** (Takerngsaksiri, Duong, Barnett; 2026-09-22) arxiv.org/abs/2609.26847 [V]: 6,774 merged agent PRs (Codex, Copilot, Devin, Cursor, Claude Code) against 5,044 human PRs in the same repositories. Agent merges drew verified follow-up fixes at **1.62× the odds**; **69.6% of those fixes came from the same agent**. Its LLM judge reached κ 0.78 against human–human 0.77, with 90% precision on direct fixes.
- ***How Coding Agents Fail Their Users*** (Tang et al.; 2026-05, rev. 2026-08-31) arxiv.org/abs/2605.29442 [V]: 20,574 real sessions from 1,639 repositories. 90.5% of misalignment episodes cost effort and trust rather than irreversible damage; 91.5% of visible resolutions needed explicit user correction; the overall rate falls over time, while **constraint violations and inaccurate self-reporting are a growing share**.
- **ParallelPilot** (Long et al.; 2026-09-27) arxiv.org/abs/2609.33113 [V]: a formative study (N=14) names five supervisory practices, PILOT: Planning, Isolating, Logging, Observing, Triaging. With a planning view, a run logger and an ambient dashboard (N=16, within subjects): ticket throughput +63% on short tasks, **about one more concurrent agent at peak**, less tracking effort; no significant gain in perceived control.
- ***Developers as Managers of AI Agents: A Workplace Shadowing Study*** (Chou et al.; 2026-10-24) arxiv.org/abs/2610.33588 [V]: 11 professionals, about 15 hours. 33.4% of observed time went to writing prompts or reviewing responses; task switching ranged from **0 to 101.6 switches an hour**; three styles: Supervisor, Delegator, Learner.
- **Microsoft's rollout of Claude Code and Copilot CLI** (Murphy-Hill, Butler, Savelieva; 2026-07-01) arxiv.org/abs/2607.01418 [V]: tens of thousands of engineers; adopters merged about **24% more pull requests** over four months; adoption spread through social networks.
- **METR, February 2026 update** [S]: 57 developers, 800+ tasks; the estimated change in task time for returning developers was −18% (interval −38% to +9%), "only very weak evidence"; 30–50% of developers said they withheld tasks they would not do without AI; time per task is unreliable for developers running several agents at once. The sign of the 18% is reported both ways by secondary sources: read METR's post before quoting it.
- ***Capable language models can outgrow the benefits of collaboration*** (Nature Machine Intelligence, 2026) [S; the page is behind a login]: 260 configurations; multi-agent variants used about 1.6–6.2× more reasoning turns under matched compute; a capability threshold beyond which more agents rarely help. Probably the journal version of the Google scaling paper in §II.2 [U].

#### Patterns converging across the industry

Each pattern lists who ships it today. All [V] on 2026-11-11 unless marked.

| # | Pattern | Who ships it | Note |
|---|---|---|---|
| C1 | **A per-user background server and a command center** listing every session by state | Claude (`claude agents`), Codex (`codex agents`), Copilot (Mission Control), OpenCode 2 (shared server) [S], Paseo, herdr, tuios | The "daemon + status list" is now the vendors' default shape, not a third-party niche. |
| C2 | **A worktree per session, made by the agent** | Claude (`--worktree`, background isolation), Codex (`--worktree`, `/worktree`), Copilot sessions, Cursor | Hosts must adopt or steer the agent's own worktrees (Claude's `WorktreeCreate`; Codex has no documented equivalent [U]). |
| C3 | **Hub and spoke, not peer chat** | Copilot `/fleet` ("only the orchestrator coordinates") [S], Claude subagents (report to the parent), OpenCode 2 (nesting depth one) [S], Claude workflows (a script holds the plan) | Agrees with ParallACT and Destefanis: peer messaging buys little. Claude agent teams, the one peer-messaging design among the vendors, are still experimental. |
| C4 | **Scripted workflows whose idiom is verification** | Claude dynamic workflows ("adversarially verify each finding"), Copilot dynamic workflows ("subagents verify each other's findings") | The plan moves into code; the quality pattern is cross-checking, not more agents. |
| C5 | **The post-PR loop as the default** | Claude Projects (auto-fix on for every thread), Orchestrator.inc (checks, comments and conflicts back to the owning worker), Amp, Cursor, Paradev | In October this was "the biggest workflow gap". It is now assumed. |
| C6 | **A cloud coordinator with standing instructions and memory** | Claude Projects, Amp Spaces, Cursor cloud agents, Kiro Crew (local) | Identity of the *work* outlives sessions (R-ORC-13's point). |
| C7 | **The vendor's phone app steers your own machine** | Claude Remote Control, Codex `remote-control`, GitHub Mobile over a registered environment, Amp runners | Each through the vendor's servers and for the vendor's agent only. |
| C8 | **ACP as the neutral backend for third-party hosts** | AoE (default structured view), Kiro Crew, Paseo, JetBrains Air, Zed; 45 agents in the registry | The structured path for a neutral host is settled; v2 is still alpha. |
| C9 | **Coordination services beside the host** | hcom (hooks + SQLite), Concord MCP (five MCP tools), fanout (git ref + hooks), Cotal, foremerge, Agent Messaging Protocol [S for the last three] | Claim, collide, hand off — without owning terminals. A host that owns the terminals can enforce what these can only advise. |
| C10 | **Quota as a scheduling input** | Claude workflows (wait out the limit), Claudexor (rotate on a typed limit signal), Gas Town (capacity scheduler), agent-deck | Subscriptions, not tokens, are what bounds a daily fleet. |

**Weakening or abandoned:**
- **A merge queue under one global lock**, at very high volume (source 21). At ptyro's scale of 2–6 agents the train still fits; the lesson is to verify the *combination*, before or after landing.
- **A designated coordinator with no enforcement** (Destefanis; MSEval: "heavy managerial oversight degraded performance").
- **A chat channel as the fix for parallel writers** (ParallACT).
- **tmux-only session managers without an agent model:** Claude Squad has had no push since 2026-08-20.
- **A2A inside coding CLIs:** an official `a2a` client exists [S]; still no first-party coding agent speaks it.

#### What the agents now do themselves, and what ptyro should not rebuild

| Capability | Claude Code | Codex CLI | Copilot | ptyro's stance |
|---|---|---|---|---|
| Background sessions and a list of them | `claude agents` (preview) | `codex agents` (Stable) | Mission Control | **Ingest and show as rows** (R-AGT-02, R-AGT-10); never a second supervisor for the same sessions. |
| Subagents inside one session | GA | on by default | `/fleet` | **Show the tree** (hooks give SubagentStart/Stop); do not add a subagent system. |
| Scripted fan-out inside one vendor | dynamic workflows | — | dynamic workflows (preview) | **Host and surface** a running workflow (R-ORC-49). ptyro's recipes are for what a vendor's script cannot do: other vendors, gates anywhere, enforced policy, landing. |
| Agent-to-agent mail, same vendor | cross-session messaging, also across machines | "message-board tools" MCP adapter (0.167.0; not understood [U]) | — | **Deliver through the native channel** (already R-ORC-01); ptyro's mailbox is the cross-vendor layer. |
| Worktree creation | yes | yes | yes | **Adopt** theirs; keep ptyro's lifecycle (setup, ports, `.env`, safe removal) as the value. |
| PR follow-up | Auto-fix; default in Projects | Code Review as a reviewer [S] | Agent Merge | **Route events to the owning session** (R-GIT-01 is built per the Changelog); do not write a fixer. |
| Usage-limit handling | workflows wait and continue | — | — | **Know the limit and plan around it across accounts** (R-ORC-45); a single vendor cannot. |
| Remote control from a phone | Remote Control | `remote-control` (experimental) | GitHub Mobile | **Coexist** (R-REM-15): let a user turn the vendor's on per profile and notice a takeover. |

#### Where a neutral, multi-vendor host is uniquely placed

1. **More than one vendor in one run.** Claude's docs say it plainly: "In every approach the workers are Claude sessions. To involve a different tool, expose it to Claude as an MCP server." Copilot offers other vendors' models, not their CLIs. A writer from one family reviewed by another (Claudexor's rule; 69.6% of follow-up fixes on agent PRs come from the same agent that wrote the bug) is something only a neutral host can make the default (R-ORC-41).
2. **Testing the combination.** Every vendor lands a pull request per thread. Nobody rehearses the branches of several live sessions *merged together* before the first one lands, though that is where parallel work breaks (97% interference on constructed tasks; 27.67% of agent PRs conflict). ptyro owns all the worktrees and already has a train (R-ORC-37).
3. **Policy that is enforced, not advised.** Claude Projects: a thread limit "isn't a hard cap"; cloud threads ignore the repository's hooks and permission rules. Concord and hcom can only ask agents to claim. ptyro's fences and leases are held by the daemon.
4. **Identity and quota across accounts.** Profiles already bind account, git author, SSH key and gh login. Quota-aware placement across a user's own accounts and vendors is the natural next use (R-ORC-45).
5. **One inbox across vendors and across each vendor's own orchestrator.** A Claude workflow, a Codex task and a Copilot fleet are three lists today.
6. **A real terminal, kept local.** Claude's agent mail between machines travels "through Anthropic servers"; Copilot's and Codex's remotes go through theirs. ptyro's paired machines talk to each other. That is a privacy position as well as a feature (R-REM-16).
7. **Verification the agent cannot see.** Agents sought hidden grading material in four fifths of sealed runs. A host that stores holdout checks outside the worktree and denies reads of them, and records the attempts, is doing something an in-agent orchestrator cannot do to itself (R-ORC-43).
8. **Several repositories with a contract and an order.** Still unmatched (D11, A18's correction).

#### What the new research says

| # | Finding | Evidence | For ptyro |
|---|---|---|---|
| N1 | **Uncoordinated parallel writers fail badly, and telling them about each other does not fix it.** | ParallACT: 62% → 16%; a channel "recovers only a small part" [V] | Confirms F7 of §II.2. Keep writes single-threaded per path; do not sell mail as conflict prevention. |
| N2 | **Shared artifacts beat pairwise messages as teams grow; a named coordinator adds nothing by itself.** | Destefanis: −42% output tokens at eight agents; no gain from a coordinator [V]. Sarkar: duplicate work 78% → 0% with a shared log [V] | A run notebook and a daemon-owned claim log first, mail second (R-ORC-48). A "lead" needs enforced authority or it is a label. |
| N3 | **The shape of the collaboration matters as much as the model.** | MSEval: 30+ points and 2× time from topology alone; pipelines best, heavy oversight worst [V] | Recipes that name their shape (pipeline, fan-out, review loop) are the right unit; default to pipelines. |
| N4 | **Partition by dependency, or do not parallelise.** | Yang et al.: +14% pass, 2.10× faster, −35% cost when the split follows code cohesion [V] | A partition advisor before fan-out (R-ORC-39). |
| N5 | **Admission control works mostly by serialising.** | Claim Plane: 23.3% → 50.0%, with 96.7% serialised [V] | Leases are a safety net, not a speed-up. Say so in the UI: "this would run one after the other". |
| N6 | **Patches that pass alone fail together, and the cheapest cure is a note about the finished change.** | Xia et al.: 97% interference on constructed tasks, 82% recovered by a message describing the concurrent change; rare in reviewed human PRs [V] | Rehearse the merge (R-ORC-37); announce a sibling's landed change to the agents it touches (R-ORC-40). The one kind of agent mail with measured benefit. |
| N7 | **Agent pull requests conflict often and get fixed afterwards more often than human ones, usually by the same agent.** | AgenticFlict 27.67% [V]; 1.62× follow-up-fix odds, 69.6% same agent [V] | Review by a different family (R-ORC-41); track what happens after the merge (R-GIT-08). |
| N8 | **Selection can be done on edits, not whole patches, and without tests or a judge.** | PatchFusion: 96.2% of the reachable ceiling, deterministic [V] | Adds a rung to §II.2's ranking order: after clustering, offer a fused candidate (R-ORC-42). Whether an equal-cost comparison of same-model and mixed-model attempts exists: **still not found.** |
| N9 | **"Passes the tests" degrades with size, and agents look for the grader.** | SpecBench: +28 points of gap per 10× code [V]; Destefanis: four fifths of sealed runs [V]; Tang et al.: inaccurate self-reporting is a growing share of failures [V] | Verified-done needs held-out checks for long runs, sealed and audited (R-ORC-43). Raises the value of P16. |
| N10 | **Supervision capacity moves by about one agent with better tooling; nobody has a ceiling.** | ParallelPilot: +1 concurrent agent at peak, +63% tickets [V]; Chou et al.: 0–101.6 switches an hour, a third of time on prompts and review [V]; METR cannot measure it [S] | The "2–6" of §II.1 stands as practice, not as a measured limit. A plan view, a per-session log of what happened while you were away, and triage cues are what moved the number (R-UX-45, R-OBS-04). |
| N11 | **At very high volume, review shifts from lines to intent and testing moves after the merge.** | Anthropic: 2,500 → 30,000+ merges a day [V] | An optional optimistic landing with automatic revert (R-ORC-47). The evidence bundle should lead with intent. |

#### Revised synthesis for §II.5 (additions; the text above is unchanged)

- **Positioning.** Add a fifth duty to the four listed: **host the vendors' own orchestrators and show them** (R-ORC-49). And narrow one claim: gates are ptyro's across vendors, resolvable from anywhere and enforced by the daemon; "the others have none" is true of Claude's workflows only.
- **Daily-driver ladder.** Rung 1 becomes "a reviewer from a *different family*" as a rule, not only a default (R-ORC-41). Rung 3 gains a step before the train: **rehearse the picked branches merged together** (R-ORC-37). Rung 4 gains limit-aware runs (R-ORC-45) and held-out checks for long loops (R-ORC-43).
- **Recipe primitives, candidates for v2:** a `rehearse` step (merge these steps' heads on a scratch ref, run the check once, blame, send the failure to its owner); `on_limit = "wait" | "reroute:<profile>" | "fail"` on agent steps; an advisory `size` with a warning before a large run starts (R-ORC-46); `fuse` as a `pick` policy beside `tests | judge | human`.
- **`ptyro mcp`.** Offer long calls (`spawn_session`, `wait_for`, `fanout`) as MCP tasks to clients that negotiate the extension, now that one coding client supports it; keep the blocking-with-progress form for the rest. The earlier resolution ("optional layer, never depend on it") stands.
- **Mailbox.** Keep it typed and small. Add the one message with evidence behind it: an automatic notice of a sibling's finished change, sent to the sessions whose files or symbols it touches (R-ORC-40). For runs of more than about four agents, steer to the shared notebook and broadcasts rather than pairwise mail (R-ORC-48). Before mail leaves the machine, an approval option (R-REM-16).
- **Conflict avoidance.** Be honest that leases serialise (N5); add a partition advisor (R-ORC-39) and a duplicate-work check by meaning at first edit (R-ORC-38).
- **Selection.** §II.2's lexicographic order stands. Fusion is a new last resort when the top cluster is incomplete, shown as "built from A and C", never applied silently.
- **Open questions this pass did not close:** an equal-cost study of same-model against mixed-model attempts; a measured ceiling on agents per person; SWE-bench Live and Multimodal; practitioner threads on Hacker News and Latent Space. They stay in §IV.2.

### II.7 What changed, 2026-12 sweep

*Added 2026-12-16. Four parallel researchers, web and `gh`; §II.0–II.6 are left as written. Marks:
[V] primary page or API read on 2026-12-16, [S] secondary, [U] not verified. No new papers were read
in this pass.*

**Annotations to §II.6.** Pattern C1 (a command center): Codex now also has `codex queue` (Stable)
and a documented `--worktree`; Claude's `claude agents --json` is documented as the stable
interface; Grok Build has a dashboard (G19). Pattern C5 (the post-PR loop as default): Cursor's
2026-12-07 multiplayer release and Claude Projects on Team and Enterprise reinforce it. Pattern C8
(ACP as the neutral backend): v2 moved to beta (beta.8 on 2026-12-16) and the agents page lists 58
agents (F14). Pattern C9 (coordination services beside the host): Concord MCP doubled to 2.2k★. "Weakening":
the single-repo merge-queue lesson is unchanged; thurbox's Fleet (A18) and tuios's self-running
board (A3) are declarative orchestration engines, the shape ptyro's removed recipes had.

**Vendor features, released versus preview (2026-12-16)** [V unless marked]:

| Vendor / feature | Status today | Evidence |
|---|---|---|
| Claude Code agent view (`claude agents`, `--bg`, supervisor) | **Research preview**; `claude agents --json` documented as stable | agent-view page |
| Claude Code agent teams | **Experimental**, off by default | agent-teams page |
| Claude Code `--worktree`, `.worktreeinclude`, subagent `isolation: worktree`, PR/MR worktrees | **Released** | worktrees page |
| Claude Remote Control (`claude remote-control`, `/remote-control`, mobile and web) | **Released**, Pro/Max/Ultra/Team/Enterprise, subscription auth only; server `--spawn worktree` | RC page |
| RC Trusted Devices | **Released, off by default** (no "beta" label found) | RC page |
| Cross-session messaging (`ListAgents` / `SendMessage`) | **Released**, on by default, 2.1.224+; cross-machine and cloud via RC through Anthropic's servers | page |
| Claude dynamic workflows (`/workflows`, resume with `p`) | Paid plans; resume added 2.1.345 | changelog (plan wording not re-read) |
| Claude MCP event subscriptions | **Opt-in beta**, Pro/Max/Ultra | 2.1.349 notes |
| Claude Projects | **Public beta** on Pro, Max, Ultra, Team, Enterprise; cloud threads | claude-projects page |
| Codex `agents`, `queue` | **Stable** | command reference |
| Codex `remote-control`, `app-server` | **Experimental** | command reference |
| Codex `--worktree` | Documented global flag, no stability label | command reference |
| Codex `cloud --attempts` | Not re-verified on 2026-12-16 (page read to 100k of 147k characters) [U] | |
| Copilot CLI remote control / `--host-environment` | Documented (`/remote on`); status label and GA date not found [U]; host policies apply to remote sessions (1.0.128) | repo changelog |
| Copilot `/fleet`, dynamic workflows | Public preview as of 2026-10-01 (not re-checked) [S from the 11-11 entry] | |
| Copilot CLI | v1.0.128, 11,582★; Agent Plugins 1.1; autopilot with assisted permissions; sandbox; scheduled runs | repo changelog |
| Antigravity 2.0 (desktop app, Go CLI with `/agents`, SDK) | Announced 2026-05-19; 2.29 adds Remote Agents (paid) [S]; worktrees, remote and phone features not verified [U] | TNW, 9to5Google [S] |
| Gemini CLI | Consumer access ended 2026-06-18; enterprise and API-key access continue; repo v0.74.0 | Google blog [V] |
| OpenCode | v2.5.1 is latest; `opencode-native` Rust client in preview | releases |
| Grok Build TUI and dashboard | Shipping (Apache-2.0 repo, no external contributions); runs Cursor's harness since 2026-11-30 [S] | docs, G19 |

**MCP.** The 2026-07-28 revision is the released one and is stateless: no `Mcp-Session-Id`, no
`initialize` handshake, `server/discover`, tasks as an extension (`io.modelcontextprotocol/tasks`),
Multi Round-Trip Requests, Roots, Sampling and Logging deprecated, Dynamic Client Registration
deprecated for Client ID Metadata Documents (F15). Whether each agent negotiates it is unestablished
[U]; Claude Code (2.1.347–2.1.349) and OpenCode (2.5.0) are the evidenced clients.

---

## Part III — The idea funnel

Every idea from Parts I–II, deduplicated, with a stable ID. **This is the feed for `ROADMAP.md`.**

- **Pri:** ★★★ high leverage, do soon · ★★ valuable · ★ opportunistic.
- **Size:** S ≤ 1 day · M 2–4 days · L 1–2 weeks, as in ROADMAP.
- **Fit:** the suggested milestone, or *Backlog*.
- **Status:**
  - `new`: not yet triaged;
  - `→ M7.x`: promoted, with the ROADMAP task id (`, built` once it shipped);
  - `merged`: folded into an existing roadmap task;
  - `parked`;
  - `rejected (why)`.
- **Seen in:** the products or sources that inspired it. These are ideas only, never code.

### III.1 Top 15

Ranked by evidence, how much they raise ptyro's daily value, and how clearly they set ptyro apart from native single-vendor features. **All 15 were promoted into `ROADMAP.md` on 2026-10-20.** The Roadmap column gives each task id.

| # | ID | Idea | Why now | Roadmap |
|---|---|---|---|---|
| 1 | R-ORC-23 | **Verified-done**: `done` = check passed with evidence; Stop-hook `done_when` bounce | The most-cited failure in the field (false "done"), and it works across all four adapters | M7.9 |
| 2 | R-ORC-24 | **Review queue + evidence bundle + `max_unreviewed`** | Human review is *the* bottleneck; nobody ranks review work | M6.9 |
| 3 | R-GIT-01 | **PR-event loop**: CI failures and review comments go back to the owning session; automerge | Every cloud agent ships this; ptyro has nothing planned after the PR | M6.10 |
| 4 | R-USE-01 | **Usage and quota meters per profile from official feeds** | Cheap now (statusline `rate_limits`, Codex `account/rateLimits/*`), and profiles make it unique | M4.17 |
| 5 | R-ORC-01 | **Native Claude bridges**: inbox-socket delivery, team/task hooks, `claude agents --json` | Consume Claude's new surfaces instead of fighting them; correct provenance | M4.18 |
| 6 | R-ORC-35 | **Codex hybrid**: daemon-owned app-server + `codex --remote` in the PTY | Exact status, injection and approvals while keeping the native TUI | M4.19 |
| 7 | R-STA-01 | **OSC 7501 conformance + interop** (latest rev; OSC 21337; herdr; tuios mapping) | The protocol has gone public and is moving weekly; ptyro is an early implementer | M4.20 |
| 8 | R-ORC-04 | **Evidence-ranked compare + `verify`/judge step** | The research shows selection, not sampling, is where results are lost | M7.10 |
| 9 | R-ORC-03 | **Per-turn / per-iteration checkpoints for every session** | Big trust win; shares code with M11.8 | M7.11 |
| 10 | R-ORC-25 | **`loop` step (Ralph-native) + overnight digest** | Widely used; ptyro's reboot survival makes it robust | M7.12 |
| 11 | R-AGT-01 | **Adapter re-prioritisation**: Antigravity CLI (Gemini CLI retired for consumers), Droid, Copilot | M4.8 is aimed at a retiring product | M4.21 (+ Backlog order) |
| 12 | R-ORC-11 | **Collision radar + daemon file leases** | Cheap; nobody ships it in a TUI; prevents the #1 swarm failure | M7.13 |
| 13 | R-WT-03 | **Read competitors' committed configs** (`.claude/launch.json`, `.conductor/`, `.superset/`, `.codex/`, `copilot-setup-steps.yml`, `.cursor/environment.json`) | Drop-in for teams that already committed those files | M5.10 |
| 14 | R-NOT-01 | **Notification sinks + signed approve/deny links** (ntfy, Pushover, Slack/Discord, Web Push) | Remote approvals long before the M9 PWA | M4.22 |
| 15 | R-ORC-33 | **Event-sourced run model**: pinned recipe, attempts with snapshot refs, `on_restart`, `run fork` | The foundation every orchestration feature above stands on | M7.1 (expanded) |

**Candidates for the Top 15 (2026-11-11; the ranking above is unchanged).** From the 2026-11
sweep, the ideas with the strongest evidence and the clearest distance from what the vendors now
ship themselves, in order:
1. **R-ORC-37** — rehearse parallel branches merged together before any lands. Nobody ships it;
   three papers and a 27.67% conflict rate argue for it; ptyro already has the train.
2. **R-ORC-41** — review by a different model family as a rule. Only a neutral host can.
3. **R-ORC-49** — show each vendor's own orchestrator (workflow, team, command-center task,
   fleet) as rows under its session. The answer to "the agents do this themselves now".
4. **R-ORC-43** — sealed, audited held-out checks. The evidence against "tests pass" grew.
5. **R-AGT-10** — Codex's command center and worktrees, ingested and adopted. A stated ptyro
   advantage (Codex has no worktrees) expired.
6. **R-ORC-45** — runs that know the usage limit: wait, or move to a profile with headroom.

### III.2 Full catalogue

#### Status engine and attention (R-STA)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-STA-01 | Audit OSC 7501 against the latest spec rev:<br>• ids/subtrees, LRU eviction at 256 records, base64 control-char rejection<br>• done/error survive OSC 133 A, RIS clears<br>• suppress OSC 9;4 → root mapping once 7501 is seen; rate-limit notifications<br>Accept OSC 21337 (low confidence) and herdr `report-agent`. Publish ptyro's precedence table with `applied:false` semantics and the tuios state-name mapping. Any 7501 emitter (e.g. Crush) gets confident status with no adapter. Conformance tests in the fake agent. | Rex, Ghostty, tuios, iTerm2, herdr, Crush | M4 | S | ★★★ | **built M4.20** (2026-10-20); `report-agent` (`ptyro report`) built, removed 2026-11-17 (pare-down): a program speaks OSC 7501 |
| R-STA-02 | `ptyro agent explain <session>`: which source (hook / OSC / fallback) set the state and why | herdr | M5 | S | ★★ | **built M4** as `ptyro status --explain` (2026-10-20) |
| R-STA-03 | `send --wait` returns `stalled` (no activity in N s) or `blocked`; turn counter (`completion_seq`) in `events` | herdr, initech | M5 | S | ★★ | **built M5.2** (2026-10-20): `send --wait` reports idle/blocked/stalled/exited; `turns` in `--json` |
| R-STA-04 | A **done-but-unseen** state, cleared only by focus | herdr, Claude agent view | M4 | S | ★★ | built as `done` attention, kept until you look at the session (SPEC §9.4) |
| R-STA-05 | Sub-states: `errored`, **auth-blocked** (feeds profile health: "work needs `gh auth login`"), **rate-limited until T** (Claude `quota_auto_resume_*`, `StopFailure`), `interrupted` | tuios, Claude, Codex `/agents` | M4 | S | ★★ | partly built M4: `errored` with kind, **rate-limited until T**, auth-blocked from screen dialogs (2026-10-20) |
| R-STA-06 | User hooks on state transitions: `on_blocked = "…"` and `ptyro on <event> --when '<expr>' -- cmd` | ccmanager, tmux 3.8 monitor hooks | M5 | S | ★ | new |
| R-STA-07 | **Re-emit status outward**: OSC 7501 / 9;4 / 99 / 21337 for the focused or aggregate session, so Ghostty, kitty, iTerm2 and Rex light up their native UI | Ghostty, iTerm2, Rex | M4 | S | ★★ | partly → WIN2: OSC 9;4 to Windows Terminal (2026-11-02) |

#### Agent adapters and integration (R-AGT)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-AGT-01 | **Re-prioritise adapters:**<br>• Antigravity CLI (`agy`) first: `Stop.fullyIdle` → idle, `PreInvocation` → working, resume on `conversationId`; spike OSC 7501 and blocked detection<br>• Droid: Claude-compatible hooks, near-zero cost<br>• Copilot CLI: `COPILOT_HOME`, `permissionRequest` → blocked<br>• Cursor CLI<br>• Kilo and Qwen through parameterised OpenCode and Gemini adapters<br>• Aider downgraded to the generic adapter | G-segment | M4 / Backlog | M | ★★★ | Antigravity **built M4.21** from docs [U], removed 2026-11-17 (pare-down), **built again 2026-12-08 from a live 1.5.26 [V]** (ROADMAP AGY); the rest open (2026-10-20) |
| R-AGT-02 | Ingest `claude agents --json` (and team configs) as foreign rows or child nodes; offer "adopt into ptyro" | Claude agent view | M4 | S | ★★ | partly built M4.18: `claude agents --json` as a status cross-check; foreign rows open (2026-10-20) |
| R-AGT-03 | `ptyro adopt`: resume a session started outside ptyro (`~/.claude/projects`, Codex history) as a managed session | CloudCLI | M5 | M | ★ | built (Claude only), removed 2026-11-17 (pare-down) |
| R-AGT-04 | `ptyro fork <session>`: new worktree from HEAD plus the agent's native conversation fork (Claude `--fork-session`, Codex `thread/fork`, OpenCode `--fork`) | agent-deck, Sculptor, Claude, Codex | M7 | M | ★★ | new |
| R-AGT-05 | MCP process pooling and per-session MCP toggles, behind the daemon | agent-deck | Backlog | M | ★ | new |
| R-AGT-06 | `ptyro hooks setup` + `doctor --repair`: detect agents on PATH, install idempotently, detect dropped or untrusted hooks (Codex hash-pinned trust), TUI banner | cmux, iTerm2, Codex | M5 | S | ★★ | partly built M5.6 (2026-10-20): `doctor` self-tests hooks and reports Codex hooks held for review; `--repair` and a TUI banner open |
| R-AGT-07 | Claude `type:"http"` hooks to a daemon localhost endpoint, removing process spawns on hot events (spike vs §8.3 relay) | Claude Code | M8 (spike) | S | ★ | new |
| R-AGT-08 | Cross-agent conversation handoff: export transcript, seed another agent | Kilo `/resume-claude` | Backlog | M | ★ | new |
| R-AGT-09 | **Agent detected inside a shell session**: when a known agent is the PTY's foreground process, label the row `shell › agent` and use that adapter's hook-free status (titles, screen, OSC 7501) instead of OSC 133, which reports the whole run as working [V 2026-10-22, ptyro code]; offer to adopt it as a managed session (R-AGT-03) | herdr (foreground-process detection) | Backlog | M | ★★ | → UX1.4, built 2026-10-22; adopt (Claude only) built, removed 2026-11-17 (pare-down): the screen-read status stays |

#### Worktrees and projects (R-WT)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-WT-01 | `.worktreeinclude` (gitignore syntax) + answer Claude `WorktreeCreate`/`WorktreeRemove` hooks with ptyro-managed worktrees, so Claude's own `--worktree` and background dispatches land in ptyro | Claude, ccmanager | M3 / M4 | M | ★★★ | `.worktreeinclude` done (M3.6); `WorktreeCreate` adoption still new |
| R-WT-02 | `ptyro new --pr 1234`: worktree from a PR head | Claude `--worktree "#1234"`, git-gtr, Jean, workmux | M6 | S | ★★ | **built M6.6** (2026-10-20): `new --pr N|URL` |
| R-WT-03 | **Import competitors' committed config** as setup/run sources, shown in the trust dialog: `.claude/launch.json` (`autoPort`), `.conductor/settings.toml`, `.superset/config.json`, `.codex/` environments, `copilot-setup-steps.yml`, `.cursor/environment.json` | Claude desktop, Conductor, Superset, Codex, Copilot, Cursor | M3 | M | ★★★ | **built M5.10** (2026-10-20); `launch.json`'s `autoPort` (a port from the worktree's block) built, removed 2026-11-17 (pare-down): its servers run as written |
| R-WT-04 | `symlink = [...]` next to copy rules (`node_modules`, caches) | workmux | M3 | S | ★★ | new |
| R-WT-05 | Move work between checkout and worktree: `ptyro new --take-changes`; `ptyro wt adopt <session>` promotes a main-checkout session into a worktree; `ptyro pause`/`resume` frees the branch | workmux, Codex app, claude-squad | M3 / M6 | M | ★★ | `--take-changes` → UX1.10, built 2026-10-22; built, removed 2026-11-17 (pare-down); `wt adopt`, pause/resume still new |
| R-WT-06 | **Safe archive / shelve**: snapshot to `refs/ptyro/archive/<wt>`, remove the worktree, keep the branch; `ptyro wt restore`. A third option beside "refuse removal" | VS Code, andyrewlee/amux | M3 | S | ★★ | → UX1.12, built 2026-10-22; built, removed 2026-11-17 (pare-down): `wt rm` refuses and says what would be lost |
| R-WT-07 | `ptyro adopt <path>` for worktrees created outside ptyro | andyrewlee/amux | M3 | S | ★ | new |
| R-WT-08 | Run and surface the dev server per worktree (URL in sidebar) on the allocated port | uzi, Superset, cmux | M3 / M4 | S | ★★ | new (moot: worktrees' port blocks were removed 2026-11-17, pare-down) |
| R-WT-09 | `ptyro gc --merged/--closed` and `gc.archive_on_merge = true`, running the safe-removal matrix | git-gtr, Jean, Claude, VS Code | M6 | S | ★★ | → UX1.12, built 2026-10-22; `archive_on_merge` removed 2026-11-17 with pull requests (pare-down); `gc` stays, removing or keeping each (archiving it built, removed 2026-11-17) |

#### TUI and UX (R-UX)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-UX-01 | Derived names and summaries: deterministic slug from the prompt by default; optional cheap-model branch names, row summaries and commit messages using the session's own profile account | dmux, Claude agent view | M4+ | M | ★ | slugs → UX1.9 and UX1.24, LLM summaries → **UX1.3 done** (opt-in, Haiku per turn, 2026-10-23), built, removed 2026-11-17 (pare-down); branch names and commit messages still new |
| R-UX-02 | **Actionable inbox**: peek the pending question, reply inline, numbered choice by digit, **snooze** until next transition, jump to newest unread, cycle unread without marking read | Claude agent view, tuios, iTerm2, cmux | M4 | M | ★★★ | partly built M4.5: peek, inline reply, y/a/n answers, newest-first inbox per workspace; snooze open (2026-10-20); the inbox built, removed 2026-11-17 (pare-down): "needs you" lives on session rows and in notifications; peek and inline reply stay |
| R-UX-03 | Companion-shell key per task (same worktree and profile env); **scratch sessions** (no project, temp dir) | AoE | M3 | S | ★★ | companion shell → UX1.13, built 2026-10-22; scratch sessions → SH.7, built 2026-11-04 (scratch shells in SHELLS) |
| R-UX-04 | `ptyro project scan ~/dev` bulk registration | ccmanager | M3 | S | ★ | new |
| R-UX-05 | Publish a **JSON Schema** for `config.toml` and `.ptyro.toml`; document config as agent-editable | Conductor, Warp | M5 | S | ★★ | new |
| R-UX-06 | One-line agent-written note per session (`ptyro note`, or OSC 7501 `msg`) shown in the sidebar | Orca worktree comments | M4 | S | ★ | new |
| R-UX-07 | Promote **session templates / layouts** (`[layouts.dev]` = agent + shell + dev server) | Superset presets, Warp Tab Configs | M3 / M4 | M | ★★ | merged → Backlog "Session templates" (promote) |
| R-UX-08 | **Board view**: Backlog / Working / Blocked / Review / Done columns from status + PR state | Vibe Kanban, Nimbalyst | M6 | M | ★★ | new |
| R-UX-09 | `:` actions palette listing `[scripts.*]` and recipes per project | Codex app actions | M5 | S | ★ | → UX1.18 (2026-10-22) |
| R-UX-10 | Tile view: auto-grid every session in a status | Cursor 3 grid | M2 polish | S | ★ | new |
| R-UX-11 | Prompt library as `@snippet` expansion in `send` and the TUI | Warp, Superset | M5 | S | ★ | merged → Backlog "Prompt library" (promote) |
| R-UX-12 | `ptyro screenshot <session>` → PNG/SVG of the current frame | cmux, kitty 0.49 | M5 | S | ★ | new |
| R-UX-13 | `--ui minimal\|full` ladder: plain multiplexer mode for skeptics | Warp modes | M5 | S | ★ | new |
| R-UX-14 | Clickable `path:line:col` in agent output → `$EDITOR` or the M6 inspector | kitty 0.49.2 | M6 | S | ★ | new |
| R-UX-15 | `ptyro import tmux` migration and a "coming from tmux / Vibe Kanban / claude-squad" guide | tmux ecosystem, Vibe Kanban shutdown | M5 | S | ★★ | new |
| R-UX-16 | Accessibility pass: screen-reader status announcements, linear "plain" mode | Contour | M8 | M | ★ | new |
| R-UX-17 | **Recursive-attach guard** when `PTYRO_SESSION` is set (check SPEC coverage) | zmx | M2 fix | S | ★★ | **built M2** (2026-10-23 check): `ptyro` inside a session refuses unless `PTYRO_ALLOW_NESTED=1` |
| R-UX-18 | **Which-key**: pause after the prefix and a compact menu of the next keys appears | which-key.nvim, Helix, Zellij's key hints | UX1 | S | ★★★ | → UX1.14 (2026-10-22) |
| R-UX-19 | **Row menu**: one key (or right-click) on a sidebar row lists every action that applies to that row | owner (2026-10-22) | UX1 | S | ★★★ | → UX1.15 (2026-10-22) |
| R-UX-20 | **Multi-line sidebar rows**: the real program name (Claude's process is named after its version, `2.1.309` [V 2026-10-22, `ps` on macOS]), then state-dependent lines (what a blocked agent wants, the current step, the task and last reply, a shell's last command and exit) | owner (2026-10-22) | UX1 | M | ★★★ | → UX1.1, UX1.2 (2026-10-22) |
| R-UX-21 | **TUI-first parity check**: `make tui-parity` fails CI when a CLI command has no TUI path and no recorded waiver | owner (2026-10-22) | UX1 | S | ★★★ | → UX1.0 (2026-10-22) |
| R-UX-22 | **Auto-register the repo you're in**, in the current workspace, with an undo toast instead of a question | owner (2026-10-22) | UX1 | S | ★★★ | → UX1.5 (2026-10-22) |
| R-UX-23 | **Prompt-first new task**: `n` is one box ("what should it do?"); ⏎ = worktree + branch named from the prompt + default agent + the prompt delivered; `ptyro "task"` from the shell | owner (2026-10-22); Claude agent view, dmux (prompt-named tasks) | UX1 | M | ★★★ | → UX1.9 (2026-10-22) |
| R-UX-24 | **Health badge**: the doctor's findings in the status bar, each with a key that fixes it (shell-init line, tmux options, daemon upgrade) | owner (2026-10-22) | UX1 | M | ★★ | → UX1.20, built 2026-10-22 |
| R-UX-25 | **First run and home screen in the TUI**: `init` as a checklist screen; outside a repo, recent and discovered repos instead of a bare shell | owner (2026-10-22) | UX1 | M | ★★ | → UX1.19, built 2026-10-22; `ptyro init` merged into setup 2026-11-17 (pare-down) |
| R-UX-26 | **Interactive tour**: do the steps with a fake agent instead of reading pages | owner (2026-10-22) | UX1 | S | ★ | → UX1.22 (2026-10-22); built, removed 2026-11-17 (pare-down) |
| R-UX-27 | **Errors offer the fix**: no toast names a command to type; it carries a key that does it | owner (2026-10-22) | UX1 | S | ★★★ | → UX1.17 (2026-10-22) |
| R-UX-28 | **Context hints**: the status bar's hints follow the selection (blocked → answer, diff → review, merged → clean up) | owner (2026-10-22) | UX1 | S | ★★ | → UX1.16 (2026-10-22) |
| R-UX-32 | **Scratchpad**: one persistent notes file (`PTYRO_SCRATCHPAD`) opened in the editor in a quick-terminal-style pane or popup, `scratchpad add` stamped with worktree/session, `- [ ]` items that start tasks and tick on merge, web editing and a share target | owner (2026-10-24) | NOTE1 | L | ★★ | → NOTE1; built, removed 2026-11-17 (pare-down) |
| R-UX-33 | **A scratchpad per project**: `<repo>/.ptyro/scratchpad.md` beside the global one, git-excluded, picked by where you are, with `PTYRO_PROJECT_SCRATCHPAD` and a key to switch | owner (2026-10-26) | NOTE1.7 | M | ★★ | → NOTE1.7, built then **rejected** 2026-10-26 [V]: shipped in v0.0.8/0.0.9, the owner found several pads too confusing ("go back to the global scratchpad only"); removed in v0.0.10. Do not re-propose per-project or per-worktree pads; if notes need a scope, tag lines or sections in the one pad. The one pad was removed too, 2026-11-17 (pare-down; R-UX-32) |
| R-UX-34 | **Full-sized panels; splits only on request**: a new session, a tool's output or a picked session opens full sized and the split it replaces is kept whole for one back key; a split holds a clone of what it split (same agent, profile and worktree, fresh conversation), never a session ptyro picked | owner (2026-10-27); tmux `break-pane`/`last-window`, VS Code editor groups [U 2026-10-27] | UX3 | M | ★★★ | → UX3.1, built 2026-10-27 [V]; the kept split built, removed 2026-11-17 (pare-down): back is to a session; back 2026-11-18 with UX3.8 (owner: you choose what fills a split, picks stay in it) |
| R-UX-35 | **Quick new**: one key starts another of what the workspace last started (agent@profile, shell, command) in the current worktree, no dialog; remembered by the daemon so the CLI (`new --again`) and the web share it | owner (2026-10-27) | UX3 | S | ★★★ | → UX3.2, built 2026-10-27 [V]; built, removed 2026-11-17 (pare-down), back 2026-11-18 (owner: not asked for) |
| R-UX-36 | **Created means shown**: whatever is created (workspace, worktree, session, shell) is in the sidebar at once, its project and worktree unfolded and its row selected | owner (2026-10-27) | UX3 | S | ★★ | → UX3.3, built 2026-10-27 [V] |
| R-UX-37 | **Quick terminal belongs to a worktree; `!` is a new shell**: the quick terminal is one per worktree and nowhere else (`C-t` / `T`); `!` starts another plain shell there every press | owner (2026-10-27) | UX3 | S | ★★ | → UX3.4, built 2026-10-27 [V]; amends R-UX-30's "instead of a new shell per press" |
| R-UX-38 | **The model in the pane header**: which model an agent runs (`opus 5.5`) in the pane header, `ls` and the web, read from the agents' own hooks and transcripts, not scraped from the screen | owner (2026-10-30) | UX4 | M | ★★ | → UX4.1 (Claude, Codex), UX4.2 spike (Gemini, OpenCode) [V for Claude and Codex] |
| R-UX-39 | **Quick new is the worktree's agent**: `C-n` always starts an agent (the worktree's last, else the project's, else one Default agent setting), since `!` is already the shell key; the default agent is one setting in Configuration | owner (2026-11-02) | UX3 | S | ★★ | → UX3.7, built 2026-11-02 [V]; amends R-UX-35's "what the workspace last started"; built, removed 2026-11-17 (pare-down; the Default agent setting stays), back 2026-11-18 with `project.default_agent` (owner: not asked for) |
| R-UX-40 | **SHELLS: a workspace's numbered terminals**: terminals (any command) that belong to a workspace instead of a worktree, in a SHELLS section beside CHATS; a key makes one in the pane's directory (`C-q C-c`), `Alt-1…9` reaches it, numbers stay put (no renumbering), an empty number makes one, a strip in the pane header like tmux's status line; sessions that lose their place join it; set loose / adopt between SHELLS and worktrees; `%N` addresses | owner (2026-11-04); tmux windows (`c`, `0–9`, `renumber-windows off`, `automatic-rename`) [V-local 2026-11-04, tmux 3.6b]; zmx and shpool's named persistent shells [V] | SH | L | ★★★ | → SH.0–SH.4, SH.6, SH.7, built 2026-11-04 [V] (SH.0's terminal matrix open); amends R-UX-37 (`!` with no worktree makes a SHELLS shell; the quick terminal unchanged) |
| R-UX-41 | **Long commands say when they end**: a shell command that ran ≥ 30 s and ended while you weren't looking raises attention with its exit code (OSC 133 `D`), plus per-shell watches (done, output, silence, match): tmux's `monitor-activity`/`monitor-silence` told by exit codes instead of guessed from output | owner (2026-11-04); tmux monitor options [V-local 2026-11-04]; the OSC 133 row in Part I ("add command-finish notifications for shell panes"); tmux 3.8 `pane-command-finished` [V] | SH | M | ★★★ | → SH.5, built 2026-11-04 [V] (SHELLS only; worktree shells could follow) |
| R-UX-42 | **A tmux key preset**: `[keys] preset = "tmux"` maps `c`, `0–9`, `n`/`p`, `l`, `&`, `,`, `w` to their tmux meanings for people moving over | tmux defaults [V-local 2026-11-04] | Backlog | S | ★ | new; kept out of SH on purpose: ptyro's defaults already use `n`, `p` and `w`, and a second keymap doubles what is documented and tested (SPEC §23.16) |
| R-UX-43 | **SHELLS windows: a number's panes**: a split of a SHELLS shell is a copy of it (a shell in the same directory) as a pane of the same number (`%3.2`); the daemon keeps the window's layout, so showing it brings the whole arrangement back; break a pane out, join a shell in | owner (2026-11-06), after a split opened a session in a worktree; tmux's window/pane model (`split-window`, `break-pane`, `join-pane`) [V-local 2026-11-04, tmux 3.6b] | SH | M | ★★★ | → SH.13, built 2026-11-06 [V] |
| R-UX-44 | **The load average on the status bar**: the daemon's computer's 1/5/15-minute load, coloured once it passes the CPU count | owner (2026-11-06): "tmux has the machine load average in the status bar"; tmux users put `#(uptime)` or a plugin's load in `status-right`, tmux itself has no load format [U] | SH | S | ★★ | → SH.14, built 2026-11-06 [V] |
| R-UX-31 | **Three first-class clients**: the CLI, the TUI and the web in parity; the web part of a feature ships with it, and the parity check covers the web | owner (2026-10-23) | WEB1 | L | ★★★ | → WEB1 (2026-10-23) |
| R-UX-29 | **Name and title**: every create dialog shows a suggested name (from the prompt, PR or branch) that ⏎ accepts; a fixed, slugged name for addresses and a separate free-text title for people | owner (2026-10-22); dmux, Claude agent view (prompt-named tasks) | UX1 | M | ★★★ | → UX1.24, built 2026-10-22 |
| R-UX-30 | **Quick terminal**: one shell per worktree in a bottom drawer that one key toggles (hidden → show and focus, unfocused → focus, focused → hide), instead of a new shell per press; a quiet child line in the sidebar | owner (2026-10-23); VS Code terminal panel toggle, Ghostty quick terminal [U 2026-10-23] | UX1 | M | ★★ | → UX1.25, built 2026-10-23 |
| R-WT-10 | **Setup suggestions on first use**: lockfiles suggest a setup script, ignored `.env*` files suggest a `.worktreeinclude`, written to local config after a yes | owner (2026-10-22); Conductor, Superset (setup scripts) | UX1 | S | ★★ | → UX1.11, built 2026-10-22; built, removed 2026-11-17 (pare-down) |

#### Orchestration (R-ORC)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-ORC-01 | **Native Claude bridges**:<br>• deliver mail through `CLAUDE_CODE_MESSAGING_SOCKET` (NDJSON; spike the token / own-child rule)<br>• ingest `TeammateIdle`/`TaskCompleted`/Notification `agent_needs_input`/`agent_completed`<br>• render Claude teams as children; warn when a team shares one worktree | Claude Code | spike → M4.3 / M7.7 | M | ★★★ | **M4.18 done** (2026-10-20): hooks, Notification types, roster, child rows, shared-worktree warning; socket delivery not adopted (protocol undocumented) |
| R-ORC-02 | Recipe **output contracts**: `output = { schema }`, `PTYRO_STEP_OUT`, one repair re-prompt; headless `--json-schema` verdict steps | Claude workflows, Dagger, Claude `-p` | M7.4 | M | ★★★ | new (built in M7); built, removed 2026-11-17 (pare-down) |
| R-ORC-03 | **Checkpoints for every session** at turn end and loop iteration (generalise M11.8 refs); `ptyro checkpoint ls\|diff\|restore`, `restore --turn N` | Conductor, Claudia, Claude `/rewind` | M7 | M | ★★★ | **→ M7.11, built** (2026-10-20) |
| R-ORC-04 | **Evidence-ranked compare** (see the table in §II.2):<br>• columns: newly broken tests, repro fails-on-base, cross-test matrix, Tree-sitter clusters, divergence probe, diff spread, advisory judge, cost<br>• lexicographic rank with reasons; "differences between top candidates" view<br>• hunk-level "take from B"; `verify` step type; cross-vendor reviewer default with a round cap | CodeMonkeys, Trae, Agentless, Cursor `/best-of-n` | M7.3 / M7.4 | L | ★★★ | **→ M7.10, built** (2026-10-20); built, removed 2026-11-17 (pare-down) |
| R-ORC-05 | Recipe primitives v1 (§II.5): joins with sibling cancel, retries with feedback (`same_session\|fresh`), timeouts `total/start/stall`, guards, `if`, `sleep`. v2: `foreach`/`matrix`, quorum, bounded `expand`, sub-recipes, `cache = "tree"` | pydantic-graph, Temporal, OpenAI guardrails, Mastra, Goose, Buildkite | M7.4 / M7+ | L | ★★★ | new (built in M7); built, removed 2026-11-17 (pare-down) |
| R-ORC-06 | **Spec pipeline**:<br>• `ptyro recipe from-tasks tasks.md` (Kiro / Spec Kit / BMAD → wave DAG)<br>• `gate = { approve = "specs/x/design.md" }`<br>• plan gate (start in plan mode, approve before execute)<br>• built-in `spec-pipeline` and `triage-issues` recipes | Kiro, Spec Kit, Jules, Jean "Mr. Robot" | M7.8 | M | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-07 | **`ptyro mcp` stateless design** (§II.5 table):<br>• idempotency keys, server-minted wait handles, progress during waits<br>• `subscribe`; selection tools; `claim`/`consult`; `alwaysLoad`<br>• elicitation-backed gates; optional (never required) MCP Tasks layer | MCP 2026-07-28, Claude MCP behaviour | M7.6 | L | ★★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-08 | **Reactions / triggers**: `ci.failed` and `pr.review_changes_requested` go to the owning session with a log tail; `escalate_after`; webhook and ntfy watchers → events | Composio AO, agent-deck watchers | M6 / M7 | M | ★★★ | merged → M6.10 (with R-GIT-01); built, removed 2026-11-17 (pare-down) |
| R-ORC-09 | **Watchdog**: derived `stalled` / `spinning` / `zombie`; nudge → handoff → escalate; `restart = { on = ["crash","stall"], backoff = "10s..5m", max = 5 }` | Gas Town Witness, Agent Farm, Overstory, amux | M7 | M | ★★★ | `spinning` built as a warning on Home (HOME2.1, SPEC §26.12); the rest new |
| R-ORC-10 | Context-window % column (Claude statusline `context_window.used_percentage`) | Agent Farm | M4 | S | ★★ | new |
| R-ORC-11 | **Collision radar + file leases + conflict ladder**:<br>• live overlap matrix and `git merge-tree` predictions between siblings, auto-message both agents<br>• daemon leases enforced via PreToolUse/BeforeTool<br>• merge ladder: clean → rebase → rerere → agent in temp worktree → human | Sculptor, mcp_agent_mail, Overstory | M6 / M7 | M | ★★★ | **→ M7.13, built** (2026-10-20); built, removed 2026-11-17 (pare-down); a file-overlap warning is back on Home (HOME2.1, 2026-12-10) |
| R-ORC-12 | **Single-repo merge train**: `ptyro land --train --batch --bisect --on-eject=send`, speculative prefixes; reuses M11.9 | Gas Town Refinery, GitHub merge queue, Mergify, Graphite | M6 / M7 | L | ★★ | **enabled by M11.9** (2026-10-21): the change-set train (gates, CI waits, resumable stop report) is the building block; a single-repo `ptyro land --train` remains. The M11.9 train was built, removed 2026-11-17 (pare-down), so the idea no longer has a building block |
| R-ORC-13 | Separate **role/identity from session** in the run model (a respawned session inherits role and brief); `ptyro handoff <session>` (fresh session + generated progress brief) | Gas Town polecats, Anthropic resets | M7.1 | M | ★★ | new |
| R-ORC-14 | **Run timeline / trace view** for every run (not just change sets): span waterfall, hook-derived tool spans, gate wait times | disler observability, Burr, OTel GenAI | M7 / M8 | M | ★★ | **partly built M11.11** (2026-10-21): the change-set view draws the ledger as a timeline with messages as arrows between lanes; a timeline for every run remains. The change-set timeline was built, removed 2026-11-17 (pare-down) |
| R-ORC-15 | **Daemon-owned task board**:<br>• leases tied to liveness, `ready` = deps satisfied<br>• adapters: beads (`bd ready`/`--claim`), Backlog.md (`--json --watch`), Task Master<br>• `--task <src>:<id>`, Definition-of-Done gate | beads, Backlog.md, Task Master, Claude teams | M7 | L | ★★ | merged → Backlog "Tasks" (promote) |
| R-ORC-16 | ptyro as an **ACP proxy** and/or exposing daemon sessions *as* ACP agents to Zed/JetBrains | ACP proxy-chains RFD | Backlog | L | ★ | new |
| R-ORC-17 | Cloud attempts in fan-out (`--agents codex-cloud`), pulling diffs into local worktrees for compare | Codex cloud | Backlog | M | ★ | new |
| R-ORC-18 | Ship a **ptyro agent skill / AGENTS.md snippet** teaching `ptyro send/read/wait --json`, before `ptyro mcp` | herdr, Rex, Orca | M5 | S | ★★ | **built M5.9** (2026-10-20): the AGENTS.md/skill snippet in `docs/scripting.md` |
| R-ORC-19 | Human-driven `ptyro last <session>` and `ptyro handoff <from> <to>`: deliver only when idle, with a provenance header | ccmux | M5 | S | ★★ | new |
| R-ORC-20 | Shared context: `.ptyro/context/` hand-off folder (git-excluded), run notebook `$PTYRO_RUN_DIR/notes.md`, project `decisions` log via `ptyro mcp log_decision`, opt-in post-run lessons summariser | Conductor `.context`, Nimbalyst wiki, Letta | M7+ | M | ★ | superseded by R-KB-07 (KB2) |
| R-ORC-21 | Role briefs as presets (pm, arch, eng, qa, reviewer, frontend/backend) for recipes and change sets; name recipe shapes plainly (fan-out, pipeline, lead/worker, review-loop) | ccswarm, initech, BMAD | M7.8 | S | ★ | new (its change-set half is moot: change sets were removed 2026-11-17, pare-down) |
| R-ORC-22 | `ptyro wait --match '<regex>'` on screen or scrollback, also via MCP | Cursor Await tool, herdr `wait-output` | M5 | S | ★★ | **built M5.2** (2026-10-20): `wait --match REGEX [--scrollback]` (MCP waits for M7) |
| R-ORC-23 | **Verified-done**: status splits into `done(claimed)` and `done(verified)`, with stored evidence (command, exit code, output tail); `done_when` Stop-hook `decision:block` bounce for Claude, follow-up send for the others | Anthropic harness posts, Claude hooks, StrongDM | M7 (hooks M4) | M | ★★★ | **→ M7.9, built** (2026-10-20); built, removed 2026-11-17 (pare-down) |
| R-ORC-24 | **Review queue**: one ranked "ready for review" lane (tests green, small diff, evidence attached, cost, touched files); `max_unreviewed` policy throttles spawns; digest notifications | Willison, Osmani, Every, METR | M6 / M7 | M | ★★★ | **built M6.9** (2026-10-20); verified-done waits for M7.9; built, removed 2026-11-17 (pare-down) |
| R-ORC-25 | **`loop` step (Ralph-native)**: fresh session per iteration; stop on check-pass / no progress in N / budget; checkpoint per iteration; morning digest | Huntley, Carlini | M7.4 | M | ★★★ | **→ M7.12, built** (2026-10-20); built, removed 2026-11-17 (pare-down) |
| R-ORC-26 | **Anti-gaming**: protected-path write fences (tests, feature list) for implementer roles; **holdout checks** stored outside the worktree (pass/fail + redacted summary only); a diff lint flags deleted or weakened tests | Anthropic harness, StrongDM, SWE-ABS | M7 | M | ★★ | new |
| R-ORC-27 | **Budgets + keyed concurrency scheduler**: per session/run/day (turns, wall clock, tokens/$ when trustworthy); `[limits.concurrency] "agent:claude" = 4`; exceeding a budget opens a gate | Gas Town, Inngest, agent-deck, Cursor | M7.6 | M | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-28 | **Scout mode** (`ptyro scout`: throwaway worktree, findings file, auto-discard, findings fed into the real run) and **read-only fan-out** (hypotheses, plans, research) | Willison/Bleecher Snyder, Claude teams | M7 | S | ★★ | new |
| R-ORC-29 | Same-prompt **multi-repo fan-out** (`fanout --projects a,b,c`), with no contract: a lighter sibling of change sets that ships before M11 | Willison (six repos) | M7.2 | S | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-30 | **Lead policy pack**: `lead_may_write = false`, required `discoveries` in `worker_done`, heartbeat SLA, lead may not approve worker prompts unless delegated | Cognition, Claude teams | M7.6 | S | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-31 | **Overnight recipe + morning digest** (what finished, what's blocked, review first): reboot-safe | Hashimoto, Huntley | M7.8 | S | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-32 | **Safe-outputs `apply` step**: agents never push, PR or merge; ptyro applies after policy, with intent/outcome reconciliation on restart | gh-aw safe-outputs, Restate | M7.4 / M6 | M | ★★ | new (built in M7); built, removed 2026-11-17 (pare-down) |
| R-ORC-33 | **Event-sourced run model**: `run_event` + projections in one transaction; pinned `recipe_src`/`sha`; attempts with `start_ref`/`end_ref` and native agent session id; `on_restart = native_resume\|fresh\|hold`; `failed` vs `crashed`; `ptyro run fork --from <step>`; `run ls --tree` | DBOS, MAF, LangGraph, Temporal, Prefect | M7.1 | L | ★★★ | **→ M7.1 (expanded), built** (2026-10-20); built, removed 2026-11-17 (pare-down) |
| R-ORC-34 | **Mailbox semantics** (§II.5): provenance split; daemon-observed `queued`/`delivered`/`seen`; coalesce at idle; never deliver to blocked; loop safety; "a peer message is never consent" written into SPEC | Claude cross-session, Overstory, mcp_agent_mail | M7.7 | M | ★★★ | new (built in M7); built, removed 2026-11-17 (pare-down) |
| R-ORC-35 | **Codex hybrid session**: daemon spawns `codex app-server --listen unix://…`, PTY runs `codex --remote unix://…`; `thread/status/changed` → status; `turn/steer`/`turn/start`; approvals (spike: do approvals reach every client, and do injected turns render?) | Codex 0.143 | spike → M4.7, pull M10.4 forward | M | ★★★ | **M4.19 spiked** (2026-10-20): protocol verified; approval routing untested (Codex login rejected); not adopted yet |
| R-ORC-36 | **Unified approval queue + policy engine** across Claude hook/relay, Codex, OpenCode and ACP: rules → `allow\|deny\|ask\|escalate(after T)`; scopes; batch approve; preview sanitiser | Claude, Codex, ACP | M7 / M9.5 | L | ★★ | new |

#### Usage, profiles and security (R-USE, R-PRF, R-SEC)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-USE-01 | **Usage and quota meters per profile**:<br>• Claude: `ptyro statusline-relay` as `statusLine.command`, chaining to the user's own; `rate_limits.five_hour/seven_day.used_percentage/resets_at`, cost, context %<br>• Codex: side app-server per `CODEX_HOME` on `account/rateLimits/updated`<br>• history via `ccusage --json`<br>• P90 soft limits, "hits the 5 h cap at 14:20"; quota-aware suggestion to switch profile | Orca, agent-deck, ccusage, Usage-Monitor, ccstatusline | M4 / M5 | M | ★★★ | **built M4.17** (2026-10-20) |
| R-USE-02 | Spend caps per session/profile with pause + notify (only where the cost signal is reliable) | Cursor, agent-deck | M7 / M8 | S | ★★ | new |
| R-PRF-01 | `ptyro session move --profile <p>`: re-home a session (native resume) to another account, e.g. when one hits quota | agent-deck `switch-account`, Orca | M7 | M | ★★ | new |
| R-PRF-02 | Commit-attribution policy per profile (agent / you / `Co-Authored-By`) | Jules | M3 | S | ★ | new |
| R-PRF-03 | `keyring` backend for profile secrets beside `command = [...]` | Emdash | M3 | S | ★ | new |
| R-PRF-04 | "Provider via proxy" profiles (`ANTHROPIC_BASE_URL` to GLM/OpenRouter/local), plus importing CCS profiles | CCS | M3 | S | ★ | new |
| R-SEC-02 | **Audit log** `ptyro log --json` of every approval, permission decision and remote input | Ona, Warp Oz | M5 / M9 | S | ★★ | **partly built M9.2** (2026-10-21): remote actions are `remote` events in each session's log; a `ptyro log` command remains |
| R-SEC-03 | **Cross-agent permission modes** (read-only / safe-auto / full-auto) mapped to each agent's flags and switchable live; a policy-script hook (stdin JSON → allow/deny/ask); tiered opt-in auto-approve (allowlist first, LLM judge second, all logged) | Happier, Paseo, ccmanager, claude-squad | M7 | M | ★★ | new |
| R-SEC-04 | Signed releases (minisign/cosign) and verified self-update | andyrewlee/amux, herdr, tuios | M8 | S | ★ | **verified self-update built BOOT6** (2026-11-07): `ptyro update ptyro` checks the release against `SHA256SUMS` and, with `gh`, its signed build provenance (`gh attestation verify`), as the installers do; minisign/cosign signatures not adopted (the provenance is the signature) |
| R-SEC-05 | **Sandbox tiers**:<br>• Linux: Landlock, or `srt`/bwrap around the whole agent PTY<br>• macOS: Seatbelt<br>• `sandbox = "sbx"` (Docker Sandboxes)<br>• devcontainer with cached image; Podman<br>• execution target chosen per task in the wizard<br>• `doctor` checks bwrap/socat/AppArmor | Copilot app, Claude sandbox, Docker sbx, Sculptor, AoE, JetBrains Air | M8 / Backlog | L | ★★ | merged → Backlog "Container/sandbox sessions" (concretise) |

#### Remote and mobile (R-REM)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-REM-01 | `ptyro --host <ssh\|ws target>` for **every** CLI verb; multi-daemon sidebar | Paseo, Jean, herdr | M9.1 | M | ★★ | **built M9.1** (2026-10-21): `--remote` for every verb and the TUI, over ssh; the multi-daemon sidebar **built MM1.B** (2026-10-27, R-REM-13) |
| R-REM-02 | **Pairing ladder**: mDNS + QR (one-time secret + daemon key fingerprint) → Tailscale → E2E relay; WebAuthn/passkey device enrolment with biometric step-up for approvals; revocation; read-only device tokens | CC Pocket, Claude Trusted Devices, Zellij, iTerm2 Buddy | M9.2 | L | ★★ | **partly built M9.2** (2026-10-21): QR pairing, read/approve/control/full tokens, revocation; mDNS, passkeys and the E2E relay remain |
| R-REM-03 | PWA design:<br>• **true xterm.js view of the daemon PTY** next to agent cards<br>• mobile key row (Esc, Ctrl, arrows, **y/n**)<br>• bookmarkable `/<session>` attach-or-resume URLs<br>• single-pane fullscreen | VibeTunnel, Zellij 0.44, sshx | M9.3 | L | ★★ | **partly built M9.3** (2026-10-21): a canvas view of daemon frames (not xterm.js), a key row with y/n, `#/s/<id>` URLs, a chat view; **a real terminal built on that canvas, WEB1.8 done (2026-10-24)**: keys as pressed, sticky Ctrl/Alt row, mouse, scrollback, selection and copy, OSC 52, find, resize-to-screen; xterm.js and libghostty-vt WASM weighed and rejected (SPEC §20.5) |
| R-REM-04 | A minimal **read-only status web view** before full M9 | AoE, agent-deck | M5 / M9 | S | ★ | **superseded by M9.3** (2026-10-21): the full web app, with read-only device scopes |
| R-REM-05 | `ptyro handoff <session> --host <ssh>`: commit/stash, push, recreate the worktree remotely, resume the conversation, stable session id | Devin `/handoff`, Claude `--teleport`, Happier | Backlog "Cloud/SSH hosts" | L | ★ | merged |
| R-REM-06 | Port "portals": forward detected dev-server ports through the relay to the phone | Amp, cmux | M9 | M | ★ | new |
| R-REM-07 | Publish the WebSocket protocol as a **stable, versioned API** with small TS/Python clients | Paseo SDK, OpenHands Agent Server | M9.2 | M | ★★ | new |
| R-REM-08 | Phone → file/photo into the worktree, referenced in the prompt | Claude Remote Control | M9 | S | ★ | new |
| R-REM-11 | **TLS by default for `serve`**: a self-made local CA and server certificate (phones install the CA once, offered at pairing); plain HTTP only behind Tailscale/a trusted proxy or with `--insecure`; `--local` admits only LAN peers | owner (2026-10-23) | WEB1 | M | ★★★ | **WEB1.7 done** (2026-10-23) |
| R-REM-12 | **Many machines in one web app**: the PWA holds several machines (address + device token each), connects to all, merges their inboxes and sessions with a machine chip; no hub | owner (2026-10-27); herdr `machine add`, tuios hosts [U 2026-10-27] | MM1.A | M | ★★ | → MM1.A (not chosen 2026-10-27: the owner prefers R-REM-13; kept as the alternative) |
| R-REM-13 | **Workspaces on other machines (daemon federation)**: a daemon registers remote workspaces that sit in the sidebar beside local ones, tied to their machine, offline when it is; `serve`, the TUI and the CLI all reach them through the local daemon | owner (2026-10-27) | MM1.B | L | ★★★ | → MM1.B, **built 2026-10-27** [V tests/mm1.rs]: symmetric, mirror, ssh or paired token, full scope, follow all workspaces, all stacked in the sidebar |
| R-REM-14 | **Pinch to zoom the web terminal**, anchored under the fingers, with an automatic default that never fits a wide session into unreadable text on a phone | owner (2026-10-29); mobile terminals (Termius, Blink) zoom the font with a pinch [U] | WEB1 | S | ★★ | → WEB1.10, **built 2026-10-29** [V web_e2e `zoom`] |
| R-REM-09 | **Share links**: `ptyro share <session> [--readonly\|--steer] [--ttl 1h] [--allow github:alice]` (upterm-style forge-key auth); status-aware sharing | upterm, sshx, Warp Oz, Happy multiplayer | M9 | M | ★★ | new |
| R-REM-10 | Reconnect-transparent remote TUI (sequence-numbered stream, resend frame diff); optional predictive echo; document mosh/ET as transport | mosh, ET, sshx | M9.1 | M | ★★ | new (the web terminal has both: WEB2.3, WEB2.4, 2026-11-19) |

#### Notifications (R-NOT)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-NOT-01 | **Notification sinks**: ntfy, Pushover, Slack/Discord webhooks, Telegram, later Web Push, with **signed approve/deny callback links** | Omnara, claude-push, Happier, agent-deck | M4 / M5 | M | ★★★ | **built M4.22** (2026-10-20) |
| R-NOT-02 | **Actionable desktop notifications** (Approve / Deny / Reply via libnotify/macOS), plus emitting OSC 99 with action buttons to kitty-class outer terminals | ccmux, kitty | M4 | M | ★★ | new |
| R-NOT-03 | `ci_failed` attention category; outer-terminal title badge counts (waiting / unread / failing CI) | VS Code Agents window | M6 | S | ★★ | new |
| R-NOT-04 | Command-finish notifications for plain shell panes via OSC 133 C/D (unfocused only, after N s) | Ghostty 1.3 | M4 | S | ★ | built for SHELLS' shells (`shell.notify_after`, SPEC §23.9); other shell sessions: new |
| R-NOT-05 | `ptyro badge` CLI: set/clear a badge with priority, optionally tied to a PID's lifetime; roll-up pane → workspace → project | Wave `wsh badge` | M5 | S | ★ | new |
| R-NOT-06 | **Digest mode / attention windows**: batch non-blocking events and break through only for `blocked`; foreground/background session priority | Hashimoto, Willison | M4 | S | ★★ | new |

#### Review, PRs and issues (R-GIT)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-GIT-01 | **PR-event loop**:<br>• `ptyro watch-pr` polls `gh pr checks` and review threads, injects them into the owning session<br>• replies labelled "via ptyro"; asks when a comment is ambiguous<br>• `ptyro pr automerge` (`gh pr merge --auto`) | Claude Auto-fix, Jules CI Fixer, Amp, Cursor, Composio | M6 | M | ★★★ | **built M6.10** (2026-10-20); built, removed 2026-11-17 (pare-down) |
| R-GIT-02 | **Issue intake**: `ptyro issue start <url>` (gh first, then Linear, Jira…) → worktree + issue-named branch + seeded prompt + link-back comment; "My Work" sidebar (PRs awaiting you, issues assigned) | Copilot, Codex/Linear, Amp, Emdash, Conductor | M6.6 / M7 | M | ★★★ | partly built M6.6 (2026-10-20): `--issue N|URL` via gh (branch, seeded prompt); link-back comment and "My Work" open |
| R-GIT-03 | Session-id marker in PR bodies so `ptyro pr open <url>` finds or reattaches the session ("teleport by PR") | Claude cloud | M6 | S | ★ | **built M6.5** (2026-10-20): PR body marker + `pr open N|URL`; built, removed 2026-11-17 (pare-down) |
| R-GIT-04 | Review on demand via a `ptyro-review` PR label | Codex reviewer | M6+ | S | ★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-GIT-05 | Per-worktree `artifacts/` (screenshots, test logs) attached to the PR body | Cursor cloud, Antigravity | M6 | S | ★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-GIT-06 | `ptyro pr create --describe`: the session's agent drafts the PR body | Vibe Kanban, Jean | M6 | S | ★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-GIT-07 | **Plan review**: when blocked on plan approval (`ExitPlanMode`), open the plan in the inspector with line comments → approve or send comments | Antigravity Artifacts | M6 | M | ★★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |

#### Runs, scheduling and triggers (R-RUN)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-RUN-01 | `ptyro queue add "<prompt>"` with `max_parallel` per project/profile (also a quota tool); chain tasks off a parent's branch | tsk | M7 | M | ★ | new |
| R-RUN-02 | **Schedules and self-wake**: `ptyro schedule "<cron>" recipe:<name>`; agent-callable `ptyro wake --in 30m --session X "check CI"` | Superset, Codex app, Jules, Amp, amux, Claude Routines | M7 | M | ★★ | new |
| R-RUN-03 | **Event-triggered recipes**: `on = ["session.errored","cron:…","gh:review_requested"]`; webhook `POST /tasks` on the M9 server | Superset, Ona, gh-aw, Conductor routines | M7+ / M9 | M | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |

#### Observability (R-OBS)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-OBS-01 | **Local OTLP/HTTP receiver** in the daemon; inject `OTEL_*` with `ptyro.session`/`ptyro.profile` resource attributes; chain to the user's endpoint; exact per-session tokens, cost and tool timeline | Claude Code OTel | M8 | M | ★★ | new |
| R-OBS-02 | `ptyro stats --json` and local analytics: time blocked vs working, PRs opened/merged, **selection log** (which signal picked the winner; win rate by agent) | Factory, research §II.2 | M5 / M7 | S | ★★ | new |
| R-OBS-03 | Exports: **asciicast v3** with status markers, `read --format html\|vt\|text`, per-line timestamps, `ptyro stream` in asciinema's live protocol | asciinema 3, zmx, tmux 3.8 | M8 | M | ★ | **partly built M8.2** (2026-10-21): `export --format asciicast` (v2) / `text` / `ptylog` and `replay`; built, removed 2026-11-17 (pare-down): the recorder stays internal, a `.ptylog` comes from `ptyro-headless --from-recording` |

#### Extensibility (R-EXT), protocols (R-ACP) and resources (R-RES)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-EXT-01 | **stdio JSON "provider" plugins** (external binaries feed read-only panes) before WASM | sidecar | Backlog | M | ★ | new |
| R-EXT-02 | Out-of-process **browser bridge** (Playwright per worktree port; pick an element → agent) | Orca, Cursor, Superset, Claude desktop | Backlog | L | ★ | new |
| R-EXT-03 | **tmux control-mode (`-CC`) facade** so iTerm2/WezTerm/Contour render ptyro sessions as native tabs | WezTerm, Contour | Backlog | L | ★ | new |
| R-EXT-04 | zjbar/tmux-compatible status feed | Zellij plugins | Backlog | S | ★ | merged → Backlog "`ptyro status-line`" |
| R-ACP-01 | **ACP-first M10**:<br>• internal event model shaped like ACP v2; v1 client now (1.26), v2 behind a flag<br>• registry discovery (`ptyro agents add <id>`), generic ACP profile<br>• subagent-tree rendering, `mcp/message` tunnelling of ptyro tools | ACP registry, JetBrains Air, Zed, Happier | M10 (earlier) | L | ★★ | **partly built M10** (2026-10-21): an ACP v1 client (`protocol = "acp"`); v2, registry discovery and subagent trees remain; removed 2026-12-08 with structured sessions, which only ran chats: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-RES-01 | **Auto-shelve** idle unattached agent sessions after N minutes; native resume on attach | Claude agent view | M4 / M8 (hibernation) | S | ★★ | merged → M4 hibernation |


#### From the herdr and tuios deep dives (R-DD)

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-DD-01 | **herdr-compatible socket shim**: export `HERDR_ENV`/`HERDR_SOCKET_PATH`/`HERDR_PANE_ID`/`HERDR_BIN_PATH` and accept `pane.report_agent`/`release_agent`/`report_agent_session`/`report_metadata` (monotonic `seq` per source). Agents that already report to herdr (Crush, Kiro, Command Code, Muse, Prime Agent) then get confident status with no adapter. Opt-in per profile; unknown subcommands rejected clearly. | tuios (ships it), herdr | M4 (with M4.20) | M | ★★ | new |
| R-DD-02 | **OSC 7501 `done` semantics**: in the spec, `done` means *finished, results unseen*. Treat an inbound `done` as idle plus attention (finished-unread), *not* ptyro's orchestration `Done`. Add a `Blocked{Unspecified}` kind, and never guess the kind from `msg`. Port tuios's MIT conformance cases. | DD2.11 | fold into M4.20 | S | ★★★ | **built M4.20**: agents' `done` is idle + attention; Blocked without a kind is \"has a question\" |
| R-DD-03 | **Nested-terminal 7501**: show tuios-in-ptyro child-only records (`<session>/<pane8>`, ≤64, 250 ms batches) summarised by urgency. When ptyro re-emits outward, mirror tuios: probe once per client, one id per session, `clear` on detach, and accept a prefix-matched probe reply. | DD2.4b, DD2.11 | M4 | S | ★★ | new |
| R-DD-04 | **Honest status fields**: the silence timer goes to `unknown`, not `idle`. Expose `ready`, `needs_you` and `evidence_age_ms` in `--json`. Add a **hook-heartbeat stall** that ignores spinner output (tuios #898 is still open). Add a **visible-blocker loan**: screen-detected blocked borrows over a stale `working` and gives it back when the prompt disappears. | tuios, herdr | M4.4 | M | ★★ | new |
| R-DD-05 | **Detection manifests as data**: versioned TOML (`region`, `priority`, `any`/`not`, `visible_blocker`), local overrides, optional signed remote update, hot reload, `explain` that prints "words seen and not counted", a bounded wrapper walk, and a `PTYRO_AGENT=` hint. Seed from the Apache-2.0 manifests, keeping attribution. | herdr, tuios | M4.10 | M | ★★ | new |
| R-DD-06 | **Agent-reported resume argv** (plain command on PATH, ≤64 args / 8 KiB, accepted only once the source holds the session), plus a "Resume" inbox item after a reboot (`ask\|auto\|off`) and staggered restore (100 ms apart, after a client supplies size). | herdr, tuios | M4.11 | S | ★★ | new |
| R-DD-07 | **Environment hygiene**: strip outer-terminal session markers (iTerm2, WezTerm, Kitty, tmux, Zellij) and Claude/Codex session variables from new sessions; set `TERM_PROGRAM=ptyro`. | herdr #4104 | M2 fix | S | ★★ | **built** (2026-10-23 check): `ptyro-pty` strips the markers and sets `TERM_PROGRAM=ptyro` |
| R-DD-08 | **Delivery queue primitive** ("type when idle"): a 5 s check that the prompt was taken (→ `stalled`) and `held` after 30 s on first-run dialogs (→ inbox question). The reliability core under `send --wait`, fan-out and recipes. | tuios `queue`, herdr `agent prompt` | M5.2 | S | ★★★ | the check that a prompt was taken is built (`prompt_unconfirmed`, SPEC §8.2); the queue and `held`: new |
| R-DD-09 | **Held approvals with a whole-line rule**: hold a Claude `PermissionRequest` only when one line shows the full effect (Bash without a sandbox override, Read, Grep, WebFetch). Daemon-enforced risk rules (`rm -rf`, parsing `;`/`&&`/`\|`/`$()`) need a double press, and answers from agents are refused (`not_human`). | tuios | M4.5 | M | ★★ | new |
| R-DD-10 | **Review notes that re-anchor** (keep the quoted line text, re-find it within ±50 lines, else mark `outdated`), delivered only when the agent is at rest. **Ship with confirm tokens** (a hash of branch, commit, remote and PR; pushes started from a pane need a human yes), run **under the workspace's identity profile**, which tuios cannot do. | tuios | M6.3 / M6.5 | M | ★★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-DD-11 | **Control-plane ergonomics**: a JSON Schema (`ptyro api schema --json`); `hint` objects on every error (`did_you_mean`, `accepted`, `available`); `events_lost` plus a snapshot/reconcile recipe; `list-verbs`. | herdr, tuios | M5.1 | M | ★★ | new |
| R-DD-12 | **`ptyro --skill`** built into the binary, plus SessionStart context injection ("You run in ptyro session X…") and a guardrail (act only when `PTYRO_SESSION` is set). | herdr, tuios | M4.3 / M5 | S | ★★ | merged → R-ORC-18 |
| R-DD-13 | **`terminal observe/control` NDJSON streams** (base64 ANSI frames; one controller, many observers) and declarative `layout export\|apply`. Cheap paths for ccgram, Moshi-style and web clients, and for recipes. | herdr | M5 / M7 | M | ★ | new |
| R-DD-14 | **tmux shim**: a `tmux` binary on PATH inside sessions, so Claude Code agent teams open ptyro sessions instead of tmux panes. | tuios | M4 / M7 | M | ★★ | new |
| R-DD-15 | **Per-session quiet flag**: suppress inbox items for orchestrated or background workers while keeping state and events. Default on for M7 recipe workers. | tuios #921 | M7 | S | ★★ | new |
| R-DD-16 | **Cross-host `worktree pull`**: commits as a git bundle and uncommitted work as a patch into a new local worktree; refuses if the origin differs; never changes the remote. | tuios | M9 / M11 | M | ★ | new |
| R-DD-17 | **Ops lessons**: logind delay inhibitor, rotating session snapshots, recovery copies on failed loads (M8); static status glyphs, no hidden-pane rendering, redraws capped at the display rate (perf budget). | herdr | M8 | S | ★ | new |
| R-DD-18 | **Interop targets**: a ptyro backend for ccgram; attachable from Moshi, collie and herdr-web-ui (mobile layout at ≤64 columns); Agentchute-style Markdown inboxes as a mailbox transport. | herdr ecosystem | M9 / Backlog | M | ★ | new |
| R-DD-19 | **Contribution policy for agent-generated PRs** (herdr auto-closes unsolicited PRs and runs an issue agent): decide early, and document it in AGENTS.md and a CONTRIBUTING.md. | herdr | now (docs) | S | ★ | new |

#### Chat (R-CHAT) *(added 2026-10-29; owner's request, ROADMAP CHAT, SPEC §22. Every row removed or rejected 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8))*

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-CHAT-01 | **A chat is ptyro's own durable record** (a tree of nodes in a separate `chat.db`); the agent's conversation is a replaceable engine, rebuilt by seed-replay when it can't resume or fork | Zed, Goose, `llm` (own stores); ADR 19–21 | CHAT1 | L | ★★★ | → CHAT1.1, CHAT1.3, CHAT1.4; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-02 | **Branches and forks**: an in-chat tree (edit and retry as siblings, `‹ 2/3 ›`) plus copy-forks into new chats; native `thread/fork` or `--fork-session` where they exist | Open WebUI, LibreChat, ChatGPT, Codex, gptme | CHAT2 | M | ★★★ | → CHAT2; built, removed 2026-11-17 (pare-down): chat is linear, retry and edit replace the last turn; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-03 | **Switch agent mid-chat** (continue a claude chat on codex) by seeding from the record | none found [U] | CHAT2 | S | ★★ | → CHAT2; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-04 | **Side chat**: a fork that reads the context and never writes back | Claude Desktop, Codex, Claude Code `/btw` | CHAT2 | S | ★★ | → CHAT2; built, removed 2026-11-17 (pare-down); removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-05 | **Incognito**: nothing stored or indexed; ends with the engine | Claude, ChatGPT temporary chat | CHAT2 | S | ★★ | → CHAT2; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-06 | **Recent N in the sidebar** (default 5, configurable) with pinned first, plus an "all chats" list grouped by date; archive and pin as state | Codex `thread/list`, Claude and ChatGPT sidebars | CHAT1 | M | ★★★ | → CHAT1.7, CHAT1.8; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-07 | **Keyword search**: FTS5 over typed text and tool titles, user text weighted above answers, snippets, filters | `llm logs -q`, Zed in-thread search | CHAT3 | M | ★★★ | → CHAT3; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-08 | **Smart search through the agent**: `chat_search`, `chat_read` and `chat_list` as `ptyro mcp` tools, so any chat can look up its own past; scoped to the chat's **profile** so an account's history never reaches another's model | owner (2026-10-29); Claude chat search | CHAT3 | M | ★★★ | → CHAT3; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-09 | **Tool presets** (`chat` = web search and fetch only in an empty directory, `read`, `none`, yours); web search is each agent's own tool, no MCP needed; tools the agent can't restrict show `best effort` | owner; all four agents ship search [V/S 2026-10-29] | CHAT4 | M | ★★★ | → CHAT4; presets built, removed 2026-11-17 (pare-down): every chat searches the web and reads its folders; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-10 | **Ask several agents one question**, compare, keep the winner as the branch | fan-out and compare (M7) | CHAT5 | M | ★★ | built (CHAT5, 2026-10-30), removed 2026-11-17 (pare-down); removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-11 | **Meaning search**, opt-in: model2vec (~30 MB, no ONNX) or fastembed bge-small (~130 MB, ONNX), merged with FTS by reciprocal-rank fusion | cel-memory-sqlite [S] | CHAT5 | M | ★ | **built 2026-10-30**, opt-in: model2vec potion-base-8M in pure Rust, RRF k=60 (SPEC §22.10 tier 3); removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8); meaning search lives on in the knowledge base (`[kb] meaning`) |
| R-CHAT-12 | **Import the agents' own histories** (Claude JSONL, Codex rollouts, Gemini chats, ACP `session/list`) as read-only chats | H6 | CHAT5 | M | ★ | built for Claude, Codex, Gemini (CHAT5, 2026-10-30), removed 2026-11-17 (pare-down): imported chats stay as ordinary chats; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-13 | **Chats in every workspace, including linked machines'**: the mirror lists them, a chat is made and run on its owner, offline chats stay listed | owner (2026-10-29); MM1 (R-REM-13) | CHAT1 | L | ★★★ | → CHAT1.9; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-14 | **Merge chats across all connected machines** (CHAT6): schema ready now (ULIDs, immutable nodes, tombstones, LWW fields, `origin`); needs its own brainstorm | owner (2026-10-29) | CHAT6 | L+ | ★★ | → CHAT6, brainstorm first; rejected 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT6 dropped) |
| R-CHAT-15 | **Make it a task**: a chat becomes a worktree session whose first prompt carries the branch | Claude desktop "task chips" (B) | CHAT4 | S | ★★ | → CHAT4; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |
| R-CHAT-16 | **Per-workspace memory**: facts kept across chats and offered to new ones (Claude's memory refreshes about daily) | Claude memory [V] | Backlog | M | ★ | superseded by R-KB-07 (KB2); chats removed 2026-12-08 (owner: rarely used) |
| R-CHAT-17 | **Export** a chat as Markdown or JSON | every app | CHAT2 | S | ★★ | → CHAT2; removed 2026-12-08: chats removed (owner: rarely used; ROADMAP CHAT8) |

#### Knowledge base (R-KB) *(added 2026-11-19; owner's brainstorm, catalogue section I; promoted the same day to ROADMAP KB, SPEC §25)*

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-KB-01 | **One ingest choke point**: every source (chat, agent session, folder, note, shell) becomes chunks through one function that redacts, hashes and stamps provenance (source, writer, trust, profile, project, machine, time); writing a source again replaces it | orch [V] | KB1 | M | ★★★ | → KB1.2 |
| R-KB-02 | **One search over everything**: chat's FTS5, model2vec vectors and RRF (now SPEC §25.8) generalised to a store of its own, with `history_scope`'s profile wall and the machine fan-out | ptyro's own chat search; orch | KB1 | M | ★★★ | → KB1.5 |
| R-KB-03 | **Agent sessions as a source**: at the end of a turn or a session, read the agent's own transcript (Claude JSONL, Codex rollouts; the parsers R-CHAT-12 had) rather than the terminal's bytes | orch, claude-mem | KB1 | M | ★★★ | → KB1.4 |
| R-KB-04 | **`ptyro ingest <folder\|file\|url>`**: a registered source, re-read by content hash; documents first (Markdown, text, ADRs), commit messages as a source of their own | orch (`*.md` only) | KB3 | M | ★★ | → KB3 |
| R-KB-05 | **Recall tools for every agent** through `ptyro mcp`: search (an index of pointers), read (the text of one), remember (write a note); three tools, not nine | claude-mem, orch | KB1 | S | ★★★ | → KB1.10 (`remember`: KB2.3) |
| R-KB-06 | **Gated injection**: a prompt hook adds at most three dated pointers, only past a score floor and a topic gate; off by default | orch [V] | KB5 | M | ★★ | → KB5 |
| R-KB-07 | **Notes as plain files**: per-project Markdown pages with an index and a log, written by agents through the tools and by the person in an editor, each claim citing its source; a lint for orphans and stale claims | LLM wiki [S], Codex and Claude memory | KB2 | L | ★★ | → KB2; supersedes R-ORC-20's `decisions` log and R-CHAT-16 |
| R-KB-08 | **Shell commands as a source**: the command, folder, exit code and duration from the prompt marks; output only when opted in, capped, redacted, never for an unrecorded session | Atuin [S] | KB4 | M | ★ | → KB4; commands on, output off by default (owner, 2026-11-19) |
| R-KB-09 | **Redaction before anything is stored**: rules for known credential shapes, the user's own patterns, and a file with many hits skipped whole | orch, Atuin | KB1 | S | ★★★ | → KB1.3 |
| R-KB-10 | **A golden-set retrieval check** (`make kb-eval`): questions with the sources that must come back, run in CI, so ranking changes are measured | orch `rag eval` [V] | KB1 | S | ★★ | → KB1.6 |
| R-KB-11 | **Ranking**: weights by source kind (a note above a transcript), recency with a floor, at most two hits a source, the project before everything else | orch [V] | KB1 | S | ★★ | → KB1.5 |
| R-KB-12 | **A digest pass**: an LLM turns finished sessions into notes (Outcome / Decisions / Files / Open items), run as a visible chat on the profile's own account (chats removed 2026-12-08: it would need another form) | orch, Codex memories [S] | later | M | ★ | later: the owner allowed it for after KB5 (2026-11-19); not designed (SPEC §25.18, §21.9) |
| R-KB-13 | **Code in three tiers**: file paths (always) and comments (by default, with the line of code they stand on) are ingested, so "where did I solve this before" works across repositories; full code only on request and by words only; one checkout a project, never its worktrees | the owner (2026-11-19); orch reads `*.md` only | KB3 | M | ★★ | → KB3.2 |
| R-KB-14 | **A private session**: a switch where a session is created (CLI, TUI form, web); nothing of it is ingested, it can still recall; `kb forget` switches it on later | Claude's incognito chats, Atuin's filters; the owner (2026-11-19) | KB1 | M | ★★★ | → KB1.14 |
| R-KB-15 | **A GitHub owner as a source**: list its repositories with `gh` (archived and forks skipped), shallow-clone only those whose default branch moved into the data folder, ingest them as roots; all, only some, or all but some; a stalled clone is killed, three network failures stop the pass, each repo says why it failed | orch `docs add` [V] | KB | M | ★★ | → KB6.2 (promoted 2026-12-14) |
| R-KB-16 | **Default-branch gate for a root**: read a checkout only while it is on its default branch and level with origin; otherwise keep it as last read and say why | orch [V] | KB | S | ★ | → KB6.4 (promoted 2026-12-14) |
| R-KB-17 | **Can't place it, don't index it**: a root whose remote and path match no profile, or two, is held unindexed until the person places it, never put where every profile sees it; a setup sheet proposes a profile per remote owner | orch spaces [V]; ptyro's `match` (SPEC §11) | KB | S | ★★ | → KB6.5 (promoted 2026-12-14) |
| R-KB-18 | **Documents dated by their last commit**, so `since:`/`before:` find documents and code, not only sessions and commits | orch [V] | KB | S | ★ | → KB6.6 (promoted 2026-12-14) |
| R-KB-19 | **A prune that waits**: a sync that would delete many items of a root keeps them until confirmed | orch `--confirm-prune` [V] | KB | S | ★ | → KB6.7 (promoted 2026-12-14) |

#### Windows and PowerShell (R-WIN) *(added 2026-10-31; owner's question, DD3, ROADMAP WIN)*

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-WIN-01 | **`ptyro shell-init pwsh`**: OSC 133 A/B/D from `prompt`, 133 C with `cmdline=` through PSReadLine, OSC 7 for the directory, `$LASTEXITCODE` or `$?` for the exit status; does nothing outside ptyro, and doesn't double the marks of oh-my-posh or starship | Windows Terminal docs, Warp, tuios #491 | WIN1 | S | ★★★ | **built WIN1** (2026-10-31) |
| R-WIN-02 | **Shell integration with no setup**: when ptyro starts a shell it loads its own snippet (pwsh `-NoExit -Command`, bash `--rcfile`, zsh `ZDOTDIR`, fish `--init-command`), after the user's own startup files; switchable off | VS Code, kitty, WezTerm auto-injection [S] | WIN1 | M | ★★★ | **built WIN1** (2026-10-31), all four shells, on by default |
| R-WIN-03 | **Read OSC 9;9** (Windows Terminal, ConEmu, Cmder) as a directory source next to OSC 7, so prompts set up for Windows Terminal work in ptyro unchanged | Windows Terminal, Cmder | WIN1 | S | ★★ | **built WIN1** (2026-10-31), mapped into WSL; ConEmu's other numbered OSC 9 commands no longer show as notifications |
| R-WIN-04 | **WSL bridges**: alerts become Windows toasts, links and files open on Windows (`wslpath -w`, `explorer.exe`), the browser for pairing is Windows' | Warp, VS Code Remote-WSL | WIN2 | M | ★★ | → WIN2 |
| R-WIN-05 | **WSL doctor**, each finding with its fix: the daemon would die with the last terminal (idle shutdown), systemd is off, the repo is on `/mnt/c` (offer to clone it into the distro), scripts have CRLF line endings, `serve` unreachable without mirrored networking, WSL version known to regress | microsoft/WSL #13291, #13416 | WIN2 | M | ★★★ | → WIN2 (survival, `/mnt/c`, CRLF and network built 2026-11-02/03; survival is the daemon's own hold on WSL, since systemd and linger measured useless, SPEC §20.10) |
| R-WIN-06 | **A native Windows client on the WSL daemon**: `ptyro.exe` (CLI and TUI) reaches a daemon in WSL through `wsl.exe -d <distro> -- ptyro proxy` (`--remote wsl://Ubuntu`); on first run it finds the distro with ptyro and offers to use it | ptyro's own `--remote` (M9.1) | WIN3 | M | ★★★ | → WIN3 (built 2026-11-03); built, removed 2026-11-18 (native Windows) |
| R-WIN-07 | **Windows Terminal integration**: open a session in a new tab or pane (`wt.exe -w 0 nt …`), the aggregate state on the taskbar through OSC 9;4 (R-STA-07), kitty keyboard where WT has it | Windows Terminal (C12) | WIN3 | S | ★★ | → WIN3 (tabs, panes and progress built; kitty keys not needed: a console's key records already tell Shift+Enter and Ctrl-I apart, 2026-11-03 [V]); built; the `ptyro.exe` side removed 2026-11-18 (native Windows): WT tabs from inside WSL (`wt.exe`) and OSC 9;4 stay |
| R-WIN-08 | **`make check-windows`**: build the Windows targets from macOS or Linux (cargo-xwin with the MSVC sysroot, x64 and ARM64) so the Windows build can't rot unseen | — | WIN3 | S | ★★★ | → WIN3 (built 2026-11-03: `make check-windows`, CI `windows`); built, removed 2026-11-18 (native Windows) |
| R-WIN-09 | **ConPTY backend in `ptyro-pty`**: spawn with PATHEXT resolution and safe `.cmd` wrapping, resize, a Job Object per session, Ctrl+C, exit codes, optionally a bundled `conpty.dll` (WIN0.2, 2026-11-03: bundle it, SPEC §20.13) | herdr, Warp, WezTerm | WIN5 | L | ★★★ | built (WIN5, 2026-11-04); built, removed 2026-11-18 (native Windows) |
| R-WIN-10 | **Named-pipe transport** for the daemon: user-only DACL, remote clients rejected, the client's pid recorded like the Unix peer check | herdr, unofficial Zellij port | WIN5 | M | ★★★ | built (WIN5, 2026-11-04); built, removed 2026-11-18 (native Windows) |
| R-WIN-11 | **One command-shell policy** for setup, verify, worktree and `run` commands: per-project `shell = auto\|pwsh\|bash\|cmd\|sh`, `auto` by extension; Git Bash found, or offered as a fix | Claude Code hooks' `shell` field | WIN6 | M | ★★★ | built (WIN6, 2026-11-04); built; the Windows parts (`cmd`, Git for Windows) removed 2026-11-18 (native Windows) |
| R-WIN-12 | **Windows process facts**: foreground process (process tree or console process list), listening ports (`GetExtendedTcpTable`), "in use by" (Restart Manager), locks (`File::lock`) | — | WIN7 | M | ★★ | built (WIN7, 2026-11-04); listening ports built, removed 2026-11-17 (pare-down); built, removed 2026-11-18 (native Windows) |
| R-WIN-13 | **Session holder processes** (`ptyro hold`): one small process owns each PTY, so the daemon can restart or upgrade without losing a session. ~~The only route to live upgrade on Windows~~ (WIN0.3, 2026-11-03 [V]: a handover of the pseudoconsole's handles works too); on Unix it would also survive a daemon crash | zmx, shpool, dtach (C14–C16) | Backlog | L | ★ | parked (owner, 2026-11-04: WIN9 upgrades live by handover, no holders); dropped 2026-11-18 (native Windows removed) |
| R-WIN-14 | **Start at login and alerts the Windows way**: a per-user logon task (never a Service: session 0 has no user profile), toasts with an AppUserModelID and click-to-focus | — | WIN10 | M | ★★ | → WIN10 (built 2026-11-05); built, removed 2026-11-18 (native Windows); WSL's toasts stay |
| R-WIN-15 | **Packaging**: winget, scoop, `install.ps1`, a signed zip, ARM64; uninstall removes the logon task and the shortcut | herdr (`install.ps1`, `install.cmd`) | WIN12 | M | ★★ | → WIN12 (`install.ps1` and the x64/ARM64 zips built in WIN3, 2026-11-03; signing, winget, scoop open); built in part, removed 2026-11-18 (native Windows); the rest dropped |
| R-WIN-16 | **Windows machines in MM1**: link over `machine-bridge` (no remote shell involved); `--remote` to a Windows ssh host with a command that pwsh and cmd both run | MM1 | WIN11 | M | ★ | → WIN11 (built 2026-11-05); built, removed 2026-11-18 (native Windows) |
| R-WIN-17 | **Fast, safe worktrees on Windows**: doctor suggests Dev Drive and a Defender exclusion, ptyro sets `core.longpaths`, warns before a path gets too deep | Dev Drive docs [S] | WIN8 | S | ★★ | → WIN8; dropped 2026-11-18 (native Windows removed) |
| R-WIN-18 | **Agents on Windows**: find `claude.exe` and npm's `.cmd` shims, hooks quoted to run under Git Bash and PowerShell alike, Claude's shell per profile (`CLAUDE_CODE_GIT_BASH_PATH`), Codex's sandbox mode noticed | Claude Code, Codex | WIN8 | M | ★★★ | → WIN8; dropped 2026-11-18 (native Windows removed) |
| R-WIN-19 | **PowerShell objects**: document `ptyro … --json \| ConvertFrom-Json`; a `Ptyro` module of cmdlets only if users ask | — | Backlog | S | ★ | parked (`--json` already does the job) |
| R-WIN-20 | **ptyro in a pwsh prompt** (oh-my-posh, starship segment) | Backlog "status-line" | Backlog | S | ★ | merged into Backlog `ptyro status-line` |

#### Bootstrap: agents, tools and updates (R-BOOT) *(added 2026-11-06; owner's request, ROADMAP BOOT)*

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-BOOT-01 | **Bootstrap a new machine from the ptyro binary**: a setup checklist (agents, git, gh, prerequisites like Node.js, their logins), the same any time later, WSL and/or Windows sides; agents and ptyro itself checked daily for new versions, each offered as a one-step update; ptyro downloads, verifies, installs and live-upgrades itself; an agent installed another way offered the move to the recommended installer (BOOT7, 2026-11-07) | owner (2026-11-06); vendors' own installers (Claude's native installer, Codex's and Antigravity's installers, npm) [V 2026-11-06, BOOT0: segment G18] | BOOT | L | ★★★ | → BOOT (design: docs/archive/2026-11-06-bootstrap-agents-design.md) |
| R-BOOT-02 | **Gemini CLI vs Antigravity:** since 2026-06-18 Google's consumer agent is Antigravity CLI (`agy`); Gemini CLI still serves paid Gemini API keys and some enterprise licences (Google's pages disagree on which) [V 2026-11-06: developers.googleblog.com, geminicli.com]. Setup lists both, Gemini CLI labelled for API-key users; "no agent found" messages name Antigravity for Google | Google | BOOT | S | ★★ | → BOOT0 (the label), **BOOT9 built 2026-11-07** (every missing-agent message offers setup and names Antigravity for a Google account; SPEC §24.10); built, removed 2026-11-17 (pare-down): Gemini CLI and Antigravity are no longer built in |
| R-BOOT-03 | **OpenCode 2's new server API:** OpenCode 2 (`@opencode/cli`, beta) breaks the v1 server API ptyro's OpenCode adapter speaks (SPEC §8.6), and shares the `opencode` command. BOOT0 installs OpenCode 1 (`opencode-ai`); the adapter needs a v2 driver before setup can offer v2 [S 2026-11-06: v2.opencode.ai/docs/migrate-v1; V: docs.opencode.ai] | anomalyco | BOOT, M4.9 | M | ★★ | candidate (BOOT0 pinned v1) |

#### From the 2026-11 sweep *(added 2026-11-11; all `new`; sources in §II.6 and the entries named)*

Ids continue each area's numbering. "Fit" is a suggestion; where ptyro may already cover part of
an idea, the row says so and marks it [U] rather than assuming.

| ID | Idea | Seen in | Fit | Size | Pri | Status |
|---|---|---|---|---|---|---|
| R-ORC-37 | **Merged-together rehearsal.** Before any of several sessions' branches lands (a fan-out pick, a run's steps, or just "everything waiting in review"), merge them on a scratch ref, run the check once, and on failure find the branch responsible, re-running first so flaky tests and failures already on the base are reported apart. Send the failing output to the session that owns the branch; tell the human only on a second failure. A `rehearse` recipe step and a "Landing" state in the review queue | fanout (F24), Gas Town Refinery, Claude Projects' "Landing" lane (D11); *Passes Alone, Fails Together*; AgenticFlict (27.67% of agent PRs conflict) [V] | M7 / M11.9 (reuses the train; extends R-ORC-12) | M | ★★★ | new |
| R-ORC-38 | **Duplicate work caught by meaning, at first edit.** When a session makes its first edit, compare its task (prompt, summary, touched paths) with the live sessions' and warn or hold if two are doing the same thing in different words. Deterministic path overlap first; an opt-in small-model comparison second, logged | fanout (reports 40/40 on its own labelled pairs), Concord MCP `start_work`, Sarkar (duplicate work 78% → 0% with a shared log) [V] | M7 (beside R-ORC-11's leases) | S | ★★ | new |
| R-ORC-39 | **Partition advisor before fan-out or a multi-writer run.** From the import/dependency graph and recent co-change history, say which proposed tasks are coupled and would be better serial, and show plainly when leases would make a "parallel" run execute one after the other | Yang et al. (+14% pass, 2.10×, −35% cost when the split follows cohesion); Claim Plane (admission serialised 96.7%) [V] | M7 | M | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-40 | **Peer change notices.** When a session's change lands or reaches a checkpoint, send an automatic, typed note describing it to the live sessions whose files or symbols it touches ("@api renamed `tenant` to `tenant_id` in `models.py`, merged at 14:05"), delivered at idle through the mailbox. Agents may subscribe to a sibling's `blocked`, `done` or `collision` in one line | *Passes Alone, Fails Together* (such a message recovered 82%); hcom's subscriptions (A19); Claude's "tell the other sessions what landed" [V] | M7.7 | S | ★★★ | new |
| R-ORC-41 | **Review by a different model family, as a rule.** A review counts toward verified-done only if the reviewer's provider family differs from the writer's; the evidence bundle shows "written by Claude, reviewed by Codex". A per-project setting, on by default where two families are installed. ptyro's reviewer is cross-vendor by default already (P3, §II.1); this makes it a recorded property and a gate [U how much exists] | Claudexor (F25); *Who Finishes the Job?* (69.6% of follow-up fixes come from the agent that wrote the bug) [V] | M7.8–M7.10 | S | ★★★ | new |
| R-ORC-42 | **Fusion as a pick policy.** After the compare view clusters candidates, offer one more candidate built from the edits the candidates share, with unsupported edits pruned; shown as "built from A and C", run through the same checks, never applied silently. Follow-up to R-ORC-04's clusters | PatchFusion (96.2% of the reachable ceiling, no tests or model at decision time) [V] | M7.10 follow-up | M | ★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-43 | **Sealed held-out checks, with an audit.** Holdout scenarios live in ptyro's data, outside the worktree; the session is denied reads of them (fence, and sandbox where one is on); every attempt to read or search for grader files is logged and shown in the evidence bundle. For long runs, show the gap between visible and held-out results as its own line | SpecBench (+28 points of gap per 10× code size); Destefanis (agents sought hidden grading material in four fifths of sealed runs); Tang et al. (inaccurate self-reporting is a growing share) [V] | M7.9 (extends P16 and verified-done) | M | ★★★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-ORC-44 | **Proof-of-work bundle, and tracker-driven runs to a published spec.** Name the review queue's evidence a *proof of work* and add what Symphony asks for: an intent line first, a complexity note, and an optional walkthrough (a replay clip from the recorder). Read Symphony's `SPEC.md` and decide whether a built-in recipe can follow it, so a team's tracker drives ptyro the same way | OpenAI Symphony (F19); Anthropic (reviewers "focus on change intent rather than every line") [V] | M6.9 / M7 (beside R-ORC-15, R-GIT-05) | M | ★★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-ORC-45 | **Runs that know the usage limit.** `on_limit = "wait" \| "reroute:<profile>" \| "fail"` on agent steps: wait for the reset shown by the usage feeds, or move the step to a profile with headroom. Move only on a *typed* limit signal from the vendor, never on a network error, and never off a pinned profile. Opt-in, and worded with the vendors' terms in mind | Claude workflows (pause and continue after the reset, 2.1.271+), Claudexor (F25), Gas Town's capacity scheduler [V] | M7 (uses R-USE-01's feeds, built) | M | ★★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-46 | **Size guideline and a large-run warning.** A recipe or fan-out carries an advisory size; before a run that would start more than N sessions, or whose estimate passes a threshold, show the plan and ask once. Not a cap | Claude workflows (`small`/`medium`/`large`; warning above 25 agents or 1.5 M projected tokens; a per-run prompt showing the phases) [V] | M7 | S | ★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-47 | **Optimistic landing.** For low-risk, high-volume changes: land at once, run the check after the merge, and on failure revert automatically and send the failure to the owning session. Opt-in per project and per path; the train stays the default | Anthropic, *Redesigning source control* (a global-lock queue "doesn't work at agent scale"; post-merge testing, automated bisect and revert) [V] | M11.9 follow-up | M | ★ | new |
| R-ORC-48 | **Notebook before mail.** In runs of more than about four sessions, put coordination in the shared run notebook and broadcasts, and rate-limit pairwise mail; in the run timeline, show how much of the run's output went on agent-to-agent messages | Destefanis (shared files cut output tokens about 42% at eight agents; messaging grows near-quadratically); MSEval (pipelines best, heavy oversight worst) [V] | M7.7 | S | ★ | new (moot: orchestration was removed 2026-11-17, pare-down) |
| R-ORC-49 | **Show the vendors' own orchestrators.** A Claude dynamic workflow (phases, agent counts, paused at a limit), a Claude team, a Codex command-center task, a Copilot `/fleet` or workflow, an OpenCode 2 background subagent: each appears as child rows under the session that hosts it, with state and a way to stop or attach where the vendor allows. Read-only first. ptyro then is the one list over every vendor's own list | Claude (F1, D11), Codex (F9), Copilot (F20), OpenCode 2 (G5), Paseo 0.16 beta (background tasks above the composer) [V] | M4 / M7 (extends R-AGT-02, R-ORC-01) | L | ★★★ | new |
| R-AGT-10 | **Codex: the command center and managed worktrees.** List the tasks of Codex's shared server (unread results, pinned, status) as foreign rows; recognise a worktree Codex made with `--worktree` and adopt it into ptyro's lifecycle; check that ptyro's own app-server (R-ORC-35) and Codex's default shared server do not fight over one `CODEX_HOME`; look at the 0.167.0 host APIs ("wait for input activity without consuming it", inherited policy) | Codex CLI 0.167 (G2, F9) [V] | M4.19 follow-up | M | ★★★ | new |
| R-AGT-11 | **Antigravity: `blocked` from the asking tools.** There is still no permission hook, but `PreToolUse` takes matchers and the tools that ask are matchable: `ask_permission` → blocked (permission), `ask_question` → blocked (question); `invoke_subagent`/`manage_subagents` → a subagent tree. Spike it | antigravity.google/docs/hooks (G4) [V] | M4.21 | S | ★★ | moot: the Antigravity adapter, removed 2026-11-17, was built again 2026-12-08 (ROADMAP AGY1) with OSC 7501 as its `blocked` signal |
| R-ACP-02 | **ACP 1.15–1.17 additions in the client:** `session/status`, archive/unarchive, `session/set_title`, `session/options`, auth status notifications, and v2's background work ("`session/cancel` only stops foreground work"). Map them onto ptyro's session state, titles and archive | ACP schema v1.31.0 / v2.0.0-alpha.15 (F14); AoE's default structured view [V] | M10 follow-up | M | ★★ | rejected 2026-12-08: structured sessions removed with chats (owner: rarely used; ROADMAP CHAT8) |
| R-REM-15 | **Coexist with the vendors' remote controls.** A per-profile switch that starts Claude sessions with Remote Control, registers the machine as a Copilot environment, or enables Codex `remote-control`, so the user's vendor phone apps can steer ptyro-hosted sessions; ptyro shows "steered from elsewhere" when input arrives that way | Claude Remote Control (E1), Codex (E9), GitHub Mobile (E10) [V] | M9 / MM1 | M | ★★ | new |
| R-REM-16 | **Approval before agent mail leaves the machine.** A setting like Claude's `isolatePeerMachines`: mail between sessions on paired machines needs the human's approval the first time, or always, even in auto-approve modes. State in the docs that ptyro's cross-machine mail does not pass through a vendor | Claude cross-session messaging (messages to other machines travel "through Anthropic servers") [V] | MM1 | S | ★★ | new |
| R-SEC-06 | **Credentials the agent never holds.** A per-session egress proxy that adds the profile's tokens (model key, `gh` token) to outgoing requests, so nothing secret sits in the session's environment or files; pairs with the sandbox tiers. `srt`'s proxy only limits destinations | Docker `sbx` credential proxy [S]; `srt` [V]; MCP roadmap on agent identity and delegation [V] | Backlog (with R-SEC-05) | L | ★★ | new |
| R-SEC-07 | **Quarantine agent configuration that a repository supplies.** When a worktree's repository declares MCP servers, hooks, skills or agent settings (`.mcp.json`, `.claude/`, `.codex/`, `.agents/`, `.github/hooks`), show what would load and ask once, under the same trust fingerprint as setup scripts; re-ask when it changes | October 2026 advisories: agents that ran or connected to MCP servers declared by an untrusted repository; a config check bypassed by a trailing-dot file name; Codex's hash-pinned hook trust [S for the advisories] | M3 trust (SPEC §10.5) | M | ★★ | new |
| R-SEC-08 | **Standing tests for cross-session authority.** Four properties as regression tests: one session cannot answer another session's approval; a paired machine cannot read or write outside its sessions; repository hooks run only inside the worktree; text shown in a pane can never be typed at a prompt | tuios advisories, 2026-10-25 to 10-30 (A3) [V] | H-series hardening | S | ★★ | new |
| R-UX-54 | **Scroll back through a full-screen agent.** An agent on the alternate screen (Claude Code's default renderer) leaves nothing for a multiplexer's scrollback; draw its conversation from its own transcript above the live screen instead, with tool output, so copy mode, search and prompt jumps work on it | the owner (2026-12-11: "make `C-q [` scroll back agents' history"); herdr's `agent read` auto-scrolls an idle agent's alternate screen [V, DD1]; Claude's renderer scrolls a region with `SU` but mostly redraws [V 2026-12-11, the owner's recordings, SPEC §20.1] | ASB (SPEC §5.4a) | M | ★★★ | → ASB.1, built 2026-12-11 |
| R-UX-49 | **An end-of-day sweep, and ranking by risk of loss.** Walk every open thing (uncommitted work, unpushed commits, idle agents, stale worktrees) and choose for each: park, push or remove. And a second order for home: by what would be lost (uncommitted lines, commits that are nowhere else, days diverged) | Sunsama's shutdown ritual [V 2026-11-20]; WSJF and Taskwarrior's urgency [V] | HOME (SPEC §26.10) | M | ★★ | new |
| R-UX-48 | **Memory behind home.** A project with nothing running says where it was left off (the last thing you said, the last reply), whether its last reply was a question nobody answered or its last prompt got no reply, a week of prompts as seven marks, a trail of its sessions, commits and notes, and its hot files; a note tagged `next` is its next. All from `kb.db`, nothing written by a model | nobody has it (no competitor keeps a knowledge base); resumption-lag research: cues from just before the interruption shorten the restart [V 2026-11-20] | HOME | M | ★★★ | → HOME.2, built 2026-11-23 |
| R-UX-47 | **Home as a ranked table of projects.** One row a project, by whose move it is: needs you, left hanging, working, quiet; one "next" a row with the reason in the words that were said; ⏎ does it; a row unfolds; the selection follows its row; a line of what happened while you were away; quiet is dim | Graphite's inbox (sections by whose move) [V]; Claude Code agent view's groups [V]; herdr's done-unseen [V]; Flightdeck's Home and "while you were away" (F26) [V]; ParallelPilot (+63% tickets, and awareness alone is not control) [V]; the dark cockpit [V]; Few: one screen, what needs attention first [V] | HOME | L | ★★★ | → HOME.1 to HOME.6, built 2026-11-23 |
| R-UX-46 | **Real typing on the web.** Letters reach the session as they are typed, also while a phone keyboard composes a word (a diff of the composition, not its end); dictation sent once settled, as a paste; terminal first on the session page; keystrokes sequenced, acked and de-duplicated across reconnects, with a guarded replay; mosh-style predicted local echo shown only while it proves right | owner (2026-11-19: "a real terminal typing experience… needs to be bulletproof", "must still work with dictation software, including third party like superwhisper"); mosh's speculative echo [V], Termux's no-suggestions keyboard [V], hterm's IME handling [S] | WEB | L | ★★★ | → WEB2 |
| R-UX-45 | **Settled shelf, calm mode, return notes.** Finished-and-seen sessions move to a shelf out of the working list; a calm mode holds everything but `blocked`; on return to a session or to ptyro, a short note of what happened while away, built from the event log | tuios 0.12 (A3); ParallelPilot's run logger and ambient dashboard (+1 concurrent agent, +63% tickets) [V] | UX (beside R-STA-04, the digest) | M | ★★ | new |
| R-UX-50 | **Hybrid Mission Control Home + Adaptive Master-Detail Dossier.** Active/blocked/reviewing/hanging agents each get a top-level Mission Card (showing project, workspace, worktree/branch, agent/model, context %, diffstat, goal, progress, subagents); Quiet projects stay 1 compact row each below; 1-key toggle to group by project. Wide TUI & desktop Web show a live right-hand Mission Dossier updating as selection moves (`AdaptiveSplit` on narrow/phone), with inline approve/deny and quick-steer reply without leaving Home | owner brainstorm (2026-12-10); Orch.app `AdaptiveSplit` (I1) [V]; herduck pinned goal [S]; ParallelPilot PILOT loop (`arXiv:2609.33113`) [V]; claude-flightdeck [S] | HOME2 | L | ★★★ | → HOME2.3, HOME2.5, HOME2.6 |
| R-UX-51 | **Zero-token X-Ray on Home.** Unified native step checklists from Claude (`TodoWrite`/`TaskCreate`/`TaskUpdate`), Codex (`update_plan`) and Antigravity (`update_steps`); rich live subagent/swarm trees (`role`, `summary`, running/done, elapsed); on-demand Activity X-Ray pairing `tool_use` + `tool_result` (`All / Commands / Files / Attention`, failure counts, risky-command chips, "commands, never descriptions"); file-collision radar across sibling worktrees; spin/loop warnings; per-session "since you last looked" delta | `orch` `GetTaskActivity` (I1) [V 2026-12-10]; claude-flightdeck subagent cards [S]; Agentglass [S]; ParallelPilot [V] | HOME2 | L | ★★★ | → HOME2.1 |
| R-UX-52 | **Clean-Room Living Mission Briefs.** Adapt `orch`'s locked-down headless CLI summarizer (`claude -p --safe-mode --no-session-persistence --tools "" --model haiku`, plus `codex`/`agy` fast equivalents) to run *live* strictly inside each session's own profile (never `private` sessions) on Smart Automatic triggers (substantive turn end, on block, on return from away, manual refresh) with a quota-throttle guard. Produces structured Goal / Where it stands / Steps / Next steps / Flags, updating Home cards even when a task pivoted or has no native checklist | `orch` `session-summarizer` (I1) [V 2026-12-10]; herduck [S]; owner (2026-12-10) | HOME2 | M | ★★★ | → HOME2.2 |
| R-UX-53 | **Read-Only Fleet Chief-of-Staff (Overwatch).** Strictly read-only, per-profile cross-session intelligence on Home: (1) Return-from-Away Executive Standup narrative (>20m away); (2) interactive "Ask Your Fleet" bar (TUI, Web/phone, `ptyro ask`) over live Mission Cards, git diffs and `kb.db`; (3) 1-key cross-vendor Second Opinion reviewer (nonce-guarded, bounded diff) attaching a 3-bullet verdict directly to finished cards | `orch` `state-recovery` & nonce-guarded `pr-verdict` (I1) [V 2026-12-10]; agent-deck Conductor [S]; Flightdeck Home (F26) [V]; owner (2026-12-10) | HOME2 | L | ★★★ | → HOME2.7, HOME2.8 |
| R-OBS-04 | **Per-turn cost on the timeline, and supervision metrics.** Attach model and token cost to each turn checkpoint where the agent reports it; in `ptyro stats`, add the human side: sessions run at once, switches per hour, time from `blocked` to answered, share of time reviewing | aGiTrack, OrcaReplay [S]; Chou et al. (0–101.6 switches an hour); METR (cannot measure multi-agent productivity) [V/S] | M8 (extends R-OBS-02) | M | ★ | new |
| R-GIT-08 | **What happened after the merge.** For changes landed from agent sessions, watch for later commits that fix the same lines within N days and record them against the session, agent and reviewer; a quiet line in the selection log, not a score | *Who Finishes the Job?* (1.62× follow-up-fix odds on agent PRs) [V] | M6 (beside R-OBS-02's selection log) | M | ★ | new (moot: pull requests, review and verified-done were removed 2026-11-17, pare-down) |
| R-REM-17 | **Device approval codes and a re-pair expiry.** A new device can be made to wait for a short-lived code (about ten minutes) approved from an already paired device or the CLI, and a paired session unused for 30 days must pair again. Check against ptyro's existing pairing scopes and revocation (R-REM-02) before triage | T3 Code (E11: "Require approval for new devices"; 30-day re-pair) [V docs/user/remote-access.md] | M9 / WEB | S | ★ | new |
| R-REM-18 | **A remote session follows the host's approval policy, never the client's.** A paired phone or remote client can raise or lower nothing the host has set: approvals, plugin policy and auto-approve rules come from the machine that runs the session. State it in the docs and test it (extends R-SEC-08's cross-session authority tests) | Copilot CLI 1.0.128 ("Remote CLI sessions follow the host's approval and plugin policies") [V changelog]; Claude's "a peer message can never approve a permission" [V] | M9 / SEC | S | ★★ | new |
| R-STA-08 | **Prove re-emitted status end to end.** When ptyro re-emits one aggregate OSC 7501 record (R-STA-07), check it shows in tmux master with `forward-program-status`, in kitty 0.50+, and in Microsoft Intelligent Terminal for a WSL user; note which terminals need which option, and accept OSC 21337 and OSC 9;9 as inputs where Codex and kitty now send them | tmux master, kitty 0.50/0.51, Intelligent Terminal (C19), Codex (emits 7501 and 21337 together) [V] | M4 / WIN3 | S | ★★ | new |
| R-AGT-12 | **MCP 2026-07-28 conformance spike for `ptyro mcp`.** The released revision is stateless (no `initialize`, `server/discover`, version and capabilities in every request's `_meta`). A stdio server that still does `initialize` works with older clients; check against Claude Code, Codex and OpenCode that clients speaking the new revision still fall back, and decide whether to answer `server/discover` | MCP 2026-07-28 changelog [V]; OpenCode 2.5.0 pools connections for servers that use the new protocol; Claude Code 2.1.347–2.1.349 [V] | KB1 / `ptyro mcp` | S | ★★ | new |

**Evidence added to existing ideas on 2026-12-16 (statuses unchanged):**
- **R-STA-07** (re-emit status outward): tmux master forwards the active pane's OSC 7501 (`forward-program-status`) and Microsoft Intelligent Terminal consumes it, so the payoff is larger than on 2026-11-11 [V]. See R-STA-08.
- **R-STA-01** (OSC 7501 conformance): the spec is still rev 0.4; emitters now include Codex (main), Grok Build, Pi, Oh My Pi, Docker Agent, Crush; herdr has it on master (2026-12-05) [V/S].
- **R-STA-04** (done-but-unseen): herdr ships it; its desktop and phone apps use the same Inbox [V].
- **R-AGT-02** (ingest `claude agents --json`): the docs name `--json` the supported way to read session state from outside (the feature is a research preview) and say not to read `~/.claude/jobs/`; fields `state`, `status`, `waitingFor`, `sessionId` [V].
- **R-AGT-10** (Codex command center and worktrees): `codex agents` and `codex queue` are Stable, `--worktree` is documented; the app-server is still Experimental [V].
- **R-BOOT-03** (OpenCode 2 driver): v2.5.1 is what GitHub calls latest; an official Rust TUI (`opencode-native`) uses the same bundled server, so a screen-matching adapter would face two TUIs while a server adapter does not [V].
- **R-USE-01 / R-USE-02** (meters, spend caps): agent-deck shipped plan-limit percentage per account, status history and fleet stats (2026-12-06); Orca auto-switches between saved accounts; Paseo pins usage balances; Codex's app-server reports gateway spend [V].
- **R-WIN-03** (OSC 9;9): kitty 0.51 and Contour now read it as a cwd report [V].
- **R-WIN-05** (WSL doctor): Microsoft documents `[general] instanceIdleTimeout` (default 15000 ms) and `[wsl2] vmIdleTimeout` (default 60000 ms), and `-1` disables auto-shutdown for every tool; ptyro holds WSL open itself (SPEC §20.10), so this is the documented alternative if a user turns `hold_wsl` off. Whether `doctor` should offer it is a question for SPEC §20.10, which does not mention these options [V docs].
- **R-WIN-07** (Windows Terminal integration): Intelligent Terminal (a Windows Terminal fork) adds an agent sidebar with OSC 7501 and a headless mode [V].
- **R-SEC-08** (standing tests for cross-session authority): Vibe Kanban's 2026-12-05 advisories add classes worth running against ptyro's paired-device surface: git option injection via remote URLs, command injection in macOS notifications, a preview proxy exposing the app's own API, and `/api/preview` limited to paired devices; tuios's v0.13.3 adds a removed device keeping SSH access and unbounded OSC 133 marks [V]. kitty 0.51.1 fixed command injection into saved session files via newlines in the cwd [V].
- **R-SEC-05** (sandbox tiers): Claude Code's Linux sandbox now needs system `bwrap` and `socat` and stops reading saved SSH and cloud credentials by default (2.1.341) [V].
- **R-REM-02 / R-REM-07** (pairing ladder, stable API): T3 Code ships LAN, Tailscale and a relay with device approval; Amp has a public Threads HTTP API [V].
- **R-REM-15** (coexist with vendor remote controls): the Copilot flag is `--host-environment`, not `--environment-host` [V changelog].
- **R-KB-05** (few recall tools): agentmemory exposes 54 MCP tools, the opposite pattern [V]. **R-KB-10 / R-KB-11** (golden set, ranking): funes uses vector plus BM25 plus a cross-encoder rerank and per-turn indexing, with `recall` and `get` tools like ptyro's [V].
- **R-ORC-49** (show the vendors' own orchestrators): Claude workflows can now be resumed; Codex `queue`; Grok Build's dashboard lists Grok sessions only [V].

**Evidence added to existing ideas on 2026-11-11 (statuses unchanged):**
- **R-ORC-07** (MCP Tasks semantics for `ptyro mcp`): Claude Code 2.1.319 supports MCP tasks, so the optional layer now has a client [V].
- **R-ORC-12** (single-repo merge train): Anthropic reports a global-lock queue failing above thousands of merges a day; irrelevant at 2–6 agents, but it argues for R-ORC-37 and R-ORC-47 as companions [V].
- **R-ORC-13** (identity ≠ session): Claude Projects and Kiro Crew's bots are standing coordinators that outlive sessions [V].
- **R-ORC-16** (ptyro as an ACP proxy or agent): ACP 1.15 added `proxy/initialize` and `proxy/successor`; Kiro Crew and AoE are hosts built on ACP [V].
- **R-ORC-29** (same prompt across repositories): Claude Projects documents "one goal across many repositories", a thread and a pull request each [V].
- **R-ORC-35** (Codex hybrid): Codex now runs a shared background server by default and documents host APIs; see R-AGT-10 [V].
- **R-STA-07** (re-emit status outward): kitty 0.50.0 shows OSC 7501 in its tab bar, so re-emitting pays off today in one mainstream terminal [V].
- **R-UX-08** (board view): tuios 0.12 ties a task board to fan-out; Rove's cards are moved by the agents; Orchestrator.inc's lanes end in "Ready to merge" [V/S].
- **R-REM-06** (port portals): Amp ships portals on a local runner (2026-11-09) [V].
- **R-RUN-02** (schedules, self-wake): Kiro Crew, thurbox automations, OpenCode 2 schedules, Claude `/loop` and routines all ship one [V].
- **R-SEC-05** (sandbox tiers): `srt` has a Windows alpha and documents wrapping whole agents and MCP servers; Docker `sbx` is confirmed on Ubuntu and Rocky Linux [V].
- **R-BOOT-03** (OpenCode 2 driver): OpenCode 2 is at 2.2.7 and is a separate ACP registry entry; Paseo already lists "OpenCode v2" support [V].
- **R-GIT-01** (PR-event loop, built): now table stakes — Claude Projects turns it on for every thread [V].

### III.3 Explicitly *not* recommended (with reasons)

- **A vector-DB memory layer** (Ruflo): its own figures are self-reported; a lightweight notes file covers the need. *(2026-11-19: still holds as a rule against a separate vector database. Chat's vectors already live in SQLite, and section I found no independent evidence that a vector database or a graph does better; R-KB-02 keeps to SQLite.)*
- **Peer-to-peer free-form worker chat:** MAST and Cognition locate failures there. Prefer typed messages and selection tools.
- **An LLM router or manager inside the engine:** breaks ptyro's "deterministic engine" principle (SPEC §15). Agents plan by emitting data.
- **Deterministic code replay** (Temporal-style) of agent steps: PTY agents can't be replayed. Fork instead.
- **Mode systems** ("architect/code/debug" modes): commoditised into generic subagents. Roo Code shut down.
- **A2A as a primary protocol:** no coding CLI speaks it. At most a facade later.
- **Depending on MCP Tasks:** no client supports it yet. *(2026-11-11: Claude Code 2.1.319 does [V]; the others were not re-checked. The advice holds — offer Tasks, do not depend on them — until at least Codex and OpenCode follow.)*
- **A chat client for raw provider APIs and keys** (2026-10-29): ptyro drives the agents you registered and their accounts (profiles); keys, model lists and billing would be a second product.
- **Windows 10** (2026-10-31, DD3): out of support since 2025-10-14, and ConPTY's passthrough mode is honoured only on Windows 11 [S]. Windows 11 only.
- **WSL1:** no real Linux kernel; Codex dropped it in 0.115 [S].
- **Cygwin and MSYS PTYs:** native Windows programs (the agents, pwsh) don't see them as consoles. ConPTY only.
- **The daemon as a Windows Service:** a service runs in session 0 without the user's profile, credentials or desktop, all of which agents need. A per-user logon task instead (R-WIN-14).
- **cmd.exe integration beyond the documented `PROMPT` string:** cmd has no hook before a command runs, so there is nothing to hang `working` on. cmd sessions get prompt marks and idle only.

---

## Part IV — Watchlist, open checks and positioning

### IV.1 Watch closely (re-check monthly)

| Product | Why |
|---|---|
| **herdr** | Same architecture, huge mindshare, $6M seed, a plugin ecosystem, native desktop and phone apps, Herdr Cloud (DD1). OSC 7501 (#5073/#5106) landed on master 2026-12-05 |
| **Rex** (Superlogical) | From OSC 7501's author; planned priority inbox and mobile push |
| **Claude Code** agent view, teams, workflows, cross-session messaging | Direct overlap; each release can obsolete or enable a ptyro feature |
| **thurbox** | Was thought to span several repos in one session (the closest thing to M11); its README shows one repository per session, and it is now a declarative Fleet engine (v3.45.2). Drop unless multi-repo shows up |
| **Paseo** | Nearest twin of ptyro's daemon + CLI + mobile + relay shape |
| **tuios** | OSC 7501, precedence ladder, inbox, `fan`. Ships ~80 commits/day and already covers much of M4–M10 (DD2) |
| **Codex app-server / `--remote`** | Enables the hybrid session (R-ORC-35) |
| **ACP v2** | Was M10's design target; structured sessions were removed 2026-12-08, so only if they come back |
| **OSC 7501 spec** | Conformance (R-STA-01) |
| **WSL releases** (microsoft/WSL #13291, #13416; both closed) | The distro's idle shutdown (default 15 s) is what ptyro's own WSL hold counters (`hold_wsl`, SPEC §20.10); watch for a changed default or a regression that defeats the hold (DD3, WIN0.1) |
| **ConPTY / Windows Terminal** | Passthrough mode, OSC and DCS handling, the conpty.dll NuGet package (DD3, WIN0.2) |

**Re-checked 2026-11-11** (detail in the entries named):

| Product | State on 2026-11-11 | Still watch for |
|---|---|---|
| **herdr** (A1) | 50,256★; no release since v0.9.5 (2026-10-14); no OSC 7501, cloud or 1.0 in the notes [V] | A release after the pause; OSC 7501; Herdr Cloud |
| **Rex** (C2) | Still beta, no licence or price; iOS app and FreeBSD server listed; no inbox or push in the docs [V] | The inbox; a public release |
| **Claude Code** (A2, F1, G1, D11) | 2.1.322; agent view still a preview, teams still experimental; **Projects** in public beta; workflows wait out usage limits; **MCP tasks**; mail across machines [V] | Agent view or teams leaving preview; a hook event for workflows; Projects on Team plans |
| **thurbox** (A18) | 118★, tmux-based; one repository per session in today's README [V] | Whether multi-repository sessions exist at all; drop from this list if not |
| **Paseo** (E4) | 23,812★; v0.15.4; **terminals now survive daemon restarts**; background agents in beta [V] | Reboot survival; its orchestration setup |
| **tuios** (A3) | 6,496★; v0.12.1; judge agent, task board, shelf; five security advisories in a week [V] | Whether the pace holds; OSC 7501 revision |
| **Codex app-server / `--remote`** (G2, F9) | 0.167.1; a shared background server by default; `codex agents` Stable; `--worktree`; `remote-control`; app-server still Experimental [V] | Conflict with ptyro's own app-server (R-AGT-10); the app-server leaving Experimental |
| **ACP v2** (F14) | 2.0.0-alpha.15 (2026-11-10); v1 at 1.31.0 and still gaining features; 45 agents [V] | A beta; `state_update` settling |
| **OSC 7501 spec** (C headline) | Rev 0.4, unchanged since 2026-10-10; kitty 0.50.0 displays it; Ghostty 1.4.0 parses only [V] | A revision on multiplexers; Ghostty's GUI; WezTerm, iTerm2, tmux |

**Re-checked 2026-12-16** (detail in the entries named; [V] unless marked):

| Product | State on 2026-12-16 | Still watch for |
|---|---|---|
| **herdr** (A1) | 55,650★; Apache-2.0; stable still **v0.9.5 (2026-10-14)**, preview `preview-2026-12-05`; OSC 7501 on master since 2026-12-05; native desktop app (`herdr-app` 4,189★) and phone apps; $6M seed confirmed (blog 2026-09-08) | A stable after nine weeks; Herdr Cloud (none seen); OSC 7501 in a stable; phone apps seeing TUI sessions |
| **Rex** (C2) | Spec rev 0.4 (2026-10-10) still current; native apps for Mac, iPhone/iPad and Windows, "Linux and Android on the way"; no version, licence or price shown | Inbox and push; a public release; licence |
| **Claude Code** (A2, F1, G1, D11) | 2.1.349; agent view **still research preview** but `claude agents --json` documented; Projects public beta on Pro to Enterprise; hooks 35 events (count [U] ±1); MCP event subscriptions beta | Agent view GA; a workflow hook event; Projects with local access |
| **thurbox** (A18) | 123★, MIT, **v3.45.2** (2026-12-16), tmux (psmux on Windows); Fleet reconcile engine; one repository per session in the README | Drop from the list unless multi-repo shows up |
| **Paseo** (E4) | 28,233★, **v0.21.5** (2026-12-15); Apache-2.0 per LICENSE (mixed header [U]); terminals survive daemon restarts since 0.15.0; scheduled agents, plugins | Reboot survival; setup; licence clarity |
| **tuios** (A3) | 6,985★, **v0.13.3 (2026-11-16)**, daily pushes but no release for a month; ~9 advisories in four weeks; live daemon upgrade; experimental Android and desktop | Release cadence; OSC 7501 revision |
| **Codex app-server / `--remote`** (G2, F9) | 0.178.0; app-server **still Experimental**; `codex agents` and `queue` Stable; `--worktree` documented; hooks 14 events | Conflict with ptyro's own app-server (R-AGT-10); leaving Experimental |
| **ACP v2** (F14) | v2 **beta.8** (2026-12-16); v1 1.39.0; agents page lists 58 | v2 stable; whether `session/fork` stabilises |
| **OSC 7501 spec** (C) | **Rev 0.4 (2026-10-10), unchanged**; receivers: libghostty-vt, kitty 0.50+, tmux master (unreleased), Intelligent Terminal, Rex, tuios, cmux, herdr (master); emitters: Claude Code 2.1.295+, Crush 0.98+, Codex (main), Grok Build, Pi, Antigravity (opt-in env); Cursor, OpenCode not yet; Ghostty's GUI ignores it | A revision touching multiplexers; WezTerm (#8474), iTerm2, a tmux release |
| **WSL releases** (DD3) | WSL **3.0.5 (2026-11-03) latest; 3.1.0 prerelease (2026-12-11)**; #13291 and #13416 closed; Microsoft documents `instanceIdleTimeout` 15000 ms and `vmIdleTimeout` 60000 ms; one user saw the 15 s teardown on 2.7.3.0 with systemd | A changed default; ptyro's hold surviving 3.1 |
| **ConPTY / Windows Terminal** (DD3) | WT v1.25.3131.0 GA (2026-11-11), 1.26 preview; issues #1985 and #1173 not re-read | Passthrough GA; conpty.dll NuGet cadence |
| **Copilot Mission Control / `/fleet`** (D4, F20, E10) | Copilot CLI v1.0.128, 11,582★, hooks 14 events; Mission Control and `/fleet` not re-read | `/fleet` status label |
| **OpenAI Symphony** (F19) | 28,487★, Apache-2.0, **only release v0.0.3 and last push 2026-09-15** | Implementers; its own releases |
| **Orchestrator.inc** (F11) | 15,926★, Apache-2.0, v0.16.0 (2026-12-12), weekly | Board and phone apps |
| **OpenCode 2** (G5) | v2.5.1; `opencode-native` Rust client (preview) | ptyro adapter v2 support (R-BOOT-03) |
| **kitty and Ghostty** (C6, C4) | kitty 0.51.1 (2026-11-23); Ghostty app tag v1.4.0, `vt-1.1.0` for libghostty-vt | GUI display in Ghostty |
| **hcom / Concord MCP** (A19, F23) | hcom 722★ v0.7.31 (2026-10-21, pushed 2026-11-28); Concord MCP 2,239★ **v0.29.1 (2026-12-16)** | What a host must expose |

**Added to the watchlist on 2026-12-16:**

| Product | Why |
|---|---|
| **T3 Code** (E11) | 102,732★, MIT; the closest product to ptyro's self-hosted phone access, with native apps and any ACP agent |
| **cmux 2.0** (C1) | Contests the "processes survive" claim, adds a remote daemon, App Store phone app and ACP chat tabs; re-test its persistence |
| **tmux 3.9 / master** (C9) | OSC 7501 formats and forwarding, kitty graphics, floating panes; a release makes status-through-the-multiplexer default |
| **Microsoft Intelligent Terminal** (C19) | A Windows-native agent terminal that consumes OSC 7501; the terminal a WSL user may have |
| **Orca** (B2) | 188k★ with a pace of hundreds of agent-written merges a day; watch for organic-adoption evidence |
| **Meta / Conductor** (B1) | Desktop maintained until early 2027; "something new" promised |
| **SpaceX / Cursor, Grok Build** (B13, G19) | Model-vendor ownership; whether third-party models stay first-class |
| **Knowledge-base entrants** (I3, I7–I9) | claude-mem 123k★, agentmemory, funes, NeptuneMemory: retrieval quality and the cross-agent claim |
| **MCP 2026-07-28 adoption** (F15) | Which agents negotiate it; effect on `ptyro mcp` (R-AGT-12) |

**Added to the watchlist on 2026-11-11:**

| Product | Why |
|---|---|
| **Copilot: Mission Control, `/fleet`, dynamic workflows** (D4, F20, E10) | The third vendor with a native orchestrator, and the first whose workflows pause for a human; a local machine as an "environment" |
| **Claude Code Projects** (D11) | A standing cloud coordinator with memory; its "one goal across many repositories" is the nearest vendor feature to change sets |
| **OpenAI Symphony** (F19) | A spec for tracker-driven runs with proof of work; 28k★ on 47 commits says others will implement it |
| **Orchestrator.inc** (F11, ex-Composio AO) | Doubled in three weeks; owns the "CI, comments and conflicts back to the worker" loop with a board and phone apps |
| **OpenCode 2** (G5) | Background subagents and a shared server; ptyro's adapter speaks v1 only (R-BOOT-03) |
| **kitty and Ghostty** (C6, C4) | The first terminals where re-emitting OSC 7501 outward shows up for the user |
| **Coordination layers: hcom, Concord MCP** (A19, F23) | They define what agents expect to be able to ask a host: claim, collide, subscribe, hand off |

### IV.2 Claims to re-verify before relying on them

- Codex `cloud exec --attempts 1..4` (best-of-N): blog-only.
- Conductor per-turn checkpoints: secondary only.
- OSC 7501 current revision: 0.2 vs 0.4 were both seen within a week.
- Gemini CLI availability for enterprise and API-key users after 2026-06-18.
- ~~herdr license~~: resolved in DD1.1 (Apache-2.0 since 2026-07-22).
- Orca star count: about 99k vs about 55k.
- Claude `crossSessionInbound` own-child verification by token on Linux. **Spike** (R-ORC-01).
- Whether Codex app-server approvals reach every client, and whether turns injected over `--remote` render in the TUI. **Spike** (R-ORC-35).
- Claude `asyncRewake` hook as a mail waiter. **Spike**.
- ~~Antigravity CLI: is there a blocked/permission signal or OSC 7501? **Spike** (R-AGT-01).~~ Answered 2026-12-08: OSC 7501 `blocked:kind=permission` with `AGY_CLI_OSC7501=on` (G4).
- Windows and PowerShell (DD3, 2026-10-31), all for **WIN0**:
  - Does a WSL daemon survive closing the last terminal on current WSL, with and without systemd and `.wslconfig` timeouts?
  - Does ConPTY on Windows 11 pass OSC 7501, 133, 9, 777, 7, 9;9, 52 and 8 through intact and in order? Is passthrough mode (0x8) real and worth using?
  - Can a second process take over a pseudoconsole (needed for live upgrade without holders)?
  - Which Claude Code version made PowerShell the default shell tool on Windows (2.1.120 vs 2.1.139)?
  - Whether oh-my-posh and starship emit OSC 133 for pwsh, and with which settings.
  - How herdr does upgrades and survival on Windows.
- Docker `sbx` on Linux.
- Kiro "waves" of parallel tasks; Spec Kit 1.0 date; Composio AO repo identity.
- METR 2026 follow-up percentages; Sonnet 4.5 parallel-compute score.
- Not covered in this sweep, so add them next time: HN and Latent Space threads; agent-driven
  merge-conflict and patch-synthesis research; SWE-bench Live/Multimodal; an equal-cost study of
  same-model vs mixed-model attempts; empirical limits on how many agents one human can supervise.

**Resolved or changed on 2026-11-11** (the list above is kept as written):
- **Codex `--attempts`:** documented in the official command reference under `codex cloud`
  (Experimental), values 1–4 [V]. Whether it applies to `cloud exec` is not spelled out [U].
- **OSC 7501 revision:** 0.4 of 2026-10-10 is current; 0.2 was four days older [V].
- **Orca's stars:** 122,204 by the GitHub API on 2026-11-11 [S now; history not re-checkable]; the 55k figure was wrong.
- **Docker `sbx` on Linux:** yes, Ubuntu `.deb` and Rocky Linux 8 `.rpm`, needs KVM [V].
- **Composio AO's identity:** `ComposioHQ/agent-orchestrator` redirects to
  `OrchestratorInc/agent-orchestrator`, Apache-2.0 [V].
- **Claude own-child verification:** the docs now describe it per platform (process evidence on
  Linux; the token on native Windows and in PID-1 containers) [V docs]. The spike is still owed.
- **Merge-conflict and patch-synthesis research; supervision limits:** covered in §II.6 (no
  ceiling on agents per person was found, only "+1 with better tooling").
- **Still open, unchanged:** Conductor's per-turn checkpoints (its changelog URL returned 404);
  Gemini CLI availability; Kiro "waves"; Spec Kit's 1.0 date; METR's percentages (a February 2026
  update exists, seen only through secondary sources that disagree on the sign); Antigravity and
  OSC 7501; the equal-cost study; HN and Latent Space; SWE-bench Live/Multimodal; everything
  under Windows.

**Resolved, confirmed or refuted on 2026-12-16** (the lists above are kept as written):

*Confirmed:*
- **OSC 7501 current revision:** 0.4 (2026-10-10), the revision history read again [V].
- **herdr licence:** Apache-2.0, now also per herdr.dev for the app, core and TUI [V]. The **$6M seed** is confirmed by herdr's own blog (2026-09-08) [V].
- **Codex `--worktree` and `codex agents` exist:** in the official reference (`agents` Stable, `remote-control` Experimental); the same-day comparison page that said otherwise had read the wrong page [V]. Where `--worktree` checkouts live is still [U].
- **Codex memories:** now read on the official page [V].
- **Gemini CLI for enterprise and API-key users after 2026-06-18:** available, per Google's blog; the repo is active (v0.74.0) [V].
- **Antigravity blocked signal:** OSC 7501 with `AGY_CLI_OSC7501=on` (the 2026-12-08 live check stands; hooks page unchanged at six events) [V].
- **`asyncRewake`:** documented in the hooks reference (exit 2 wakes Claude; not for `Interrupt`); the mail-waiter use is still a spike [V].
- **Zellij 0.45.0's date:** **2026-08-20** (0.45.1 08-28, 0.46.0 11-11, 0.46.1 11-24) [V].
- **Docker `sbx` on Linux:** yes (v0.57.0 today); **Composio AO identity:** `OrchestratorInc/agent-orchestrator`, Apache-2.0, 15,926★ [V].
- **thurbox version:** 3.45.2 today (the 2.28 and 2.64 numbers are stale); multi-repo is not stated in the README [V].
- **Orca star count:** **188,415★** from the API, orca.dev and Trendshift [V]; the three agree, but whether the stars are organic is **[U]** (stargazer timestamps were not obtainable).
- **WSL idle shutdown:** the distro stops about 15 s after the last Windows-side client exits (SPEC §20.10 measured it; Microsoft documents the 15000 ms default) [V]. The first Windows question in the list above (does a WSL daemon survive closing the last terminal, with and without systemd and `.wslconfig` timeouts) is answered for ptyro by its own hold; one user still saw the teardown on WSL 2.7.3.0 with systemd.

*Refuted or corrected:*
- "Claude Code lists 33 hook events, no new event since 2026-10-20": the reference counts **35** (a page summary, so ±1 [U]).
- "Codex hooks: 12 events": **14** (adds `PreModelRequest`, `PostModelRequest`).
- "Gemini CLI retired for consumers" is right but incomplete (see above).
- `~/.claude/jobs/<id>/state.json` as the foreign-row source: the docs point to `claude agents --json`.
- WSL issues #13291 and #13416 as open threats: both closed; the remedy is a `.wslconfig` setting.
- "cmux does not keep processes across relaunch": now contested by cmux.com (2.0); the repo README still says it does not (**[U]**).
- Aider "maintenance mode (0.86.x)": no release in 16 months, dormant.
- "Claude Projects not on Team or Enterprise": public beta on both [V].
- "No OSC 7501 in tmux, multiplexers do not support it": tmux master supports it (unreleased) [V].
- "Conductor $24M raised, live cloud": $22M Series A per its own blog; acquired and cloud shut [V/S].
- The Copilot flag `--environment-host`: it is `--host-environment` [V changelog].
- Zellij "0.44.3 latest": 0.46.1 is [V].

*Still unknown:*
- Claude `crossSessionInbound` own-child verification by token on Linux; Codex app-server approvals reaching every client and `--remote` turn rendering (both spikes need a running session).
- Whether Codex `--no-daemon` combines with `codex agents`; whether a hook can redirect `--worktree` checkouts; whether ptyro's app-server and Codex's shared server can share `CODEX_HOME` (R-AGT-10).
- Codex `cloud --attempts` (page partly read), `/worktree` slash command, MXC sandbox.
- Antigravity: a `PreToolUse` matcher on `ask_permission` / `ask_question` firing before the dialog (moot given OSC 7501).
- cmux 2.0's persistence; whether `forward-program-status` works end to end (R-STA-08); Rex's inbox and push; herdr's phone-app date and whether TUI sessions will appear in them.
- Which MCP clients negotiate 2026-07-28 (no client matrix found); the Kimi Code CLI's wire and ACP surface; whether OpenCode's Rust client needs a different adapter.
- Whether Claude agent teams still lack worktree isolation (the docs' limits list dropped the line); the "no mid-run user input" quote for workflows was not re-read.
- Conductor's per-turn checkpoints, Kiro "waves", Spec Kit 1.0 date, METR percentages, the equal-cost study, SWE-bench Live/Multimodal, OTel GenAI conventions, the October 2026 advisories' CVE numbers.
- Which Claude Code version made PowerShell the default Windows shell tool; oh-my-posh and starship OSC 133 on pwsh; herdr upgrade and survival on Windows (native Windows is out of scope for ptyro since 2026-11-18).
- Ona closing; Warp stable-release channel; Sculptor, Kiro and VS Code December notes; tmate, ET, abduco/dtach.
- Not covered: Happier's repo, Collie, MuxAgent's relay.

**Conflicts between the 2026-12 researchers, and how they were resolved:**
- **Codex and OSC 7501:** one pass read merged PRs and tests in `openai/codex` (emits it, plus OSC 21337) [V]; another read a secondary article that lists Codex as "not yet". Prefer the PRs; C records both.
- **Intelligent Terminal's OSC 7501 release:** GitHub tags (v0.3.3213, 2026-11-19; v0.3.3301, 2026-12-01 [V gh releases]) against the devblog (0.3.33, 2026-12-02). Use v0.3.3301 (2026-12-01); the devblog's date is [U].
- **herdr's phone and desktop claims:** a comparison page asserted them from a secondary source; the herdr.dev pages were read directly [V]. The phone app's date stays [U].
- **ACP agent counts:** 45 (registry page, 11-11) against 58 (agents page, 12-16); possibly different scopes [U].
- **Claude hook count:** 33 (11-11) against 35 (12-16, page summary): recorded as "35, ±1 [U]".
- **Paseo licence:** NOASSERTION in the API is a LICENSE-preamble artefact; the README and file say Apache-2.0 while one reader saw "portions licensed as follows": recorded as Apache-2.0 with a mixed header [U].
- **tuios hooks:** ten (v0.13.3 README) against eleven (HOOKS.md read 2026-10-20) [U].
- **Projects on Team plans:** the vendor docs say public beta on all five plans [V]; a blog adds default-on from 2026-12-09 [S].

**New claims to re-verify (2026-12-16):**
- cmux 2.0: do agents and terminals really survive quitting, updating or crashing the app? Re-test before using the old line.
- tmux master with `forward-program-status` into kitty, Rex or Intelligent Terminal: end to end (R-STA-08).
- MCP 2026-07-28 against `ptyro mcp` with Claude Code, Codex and OpenCode (R-AGT-12).
- Orca: organic-adoption evidence; T3 Code's stars likewise.
- Grok Build's worktree and dashboard behaviour with non-Grok agents; whether `@Build` and the harness change keeps Claude and OpenAI models first-class.
- Whether herdr's phone apps will show TUI sessions, and whether Herdr Cloud launches.
- Whether OpenCode's `opencode-native` and the Node TUI need two adapters.

**New claims to re-verify (2026-11-11):**
- `codex agents --no-daemon`: the 0.167.0 release notes say to run it; the command reference says
  `codex agents` does not support `--no-daemon`. Two primary sources disagree.
- Where Codex puts `--worktree` checkouts, and whether a hook can redirect them the way Claude's
  `WorktreeCreate` does.
- Whether ptyro's own Codex app-server and Codex's default shared server can share a `CODEX_HOME`.
  **Spike** (R-AGT-10).
- Codex 0.167.0's "MCP adapter supports message-board tools" and its Windows "MXC sandbox":
  named in the notes, not understood.
- Antigravity: does a `PreToolUse` matcher on `ask_permission` / `ask_question` fire before the
  dialog shows? **Spike** (R-AGT-11). And which config list is right about
  `~/.gemini/antigravity-cli/settings.json` (G4 and the vendor's page disagree).
- thurbox: do sessions spanning several repositories exist? Its version numbering (v2.28 or v2.64).
- OpenCode 2.0's launch date (2026-10-12) and feature list: third-party write-ups only.
- Docker `sbx`'s credential-injecting proxy: reported by comparisons, not seen on Docker's page.
- The October 2026 advisories behind R-SEC-07 (Junie CLI, ZCode, a Copilot/Visual Studio
  `.mcp.json` bypass, an OpenCode MCP OAuth RCE, a Claude Agent SDK session-id injection): from
  one aggregator and one roundup. The CVE numbers they give were not checked against a vendor
  advisory and are deliberately not repeated here.
- Symphony's publication date; Kiro Crew's announcement date; Copilot `/fleet`'s status label.
- The MCP client matrix (which clients support Tasks, elicitation, MRTR): the page did not load
  as a matrix on this pass.
- OTel GenAI semantic conventions moved to `open-telemetry/semantic-conventions-genai`; their
  stability level today was not read.
- Zellij 0.45.0's date: the release page gives "20 Aug" without a year, and this document said
  0.44.3 was the latest on 2026-10-20. One of the two is wrong.
- The Nature Machine Intelligence paper in §II.6: seen only through a search summary.
- Subscription rules for third-party harnesses and weekly limits: several blogs, no vendor page
  read. Nothing found that changes them in October or November 2026.

### IV.3 Facts waiting to graduate into SPEC §20

**2026-10-29: the chat facts below (the lines marked "for chats") graduated into SPEC §20.8 after CHAT0, with corrections:** a bare `--allowedTools Read` is not a folder limit; `--bare` can't log in with a subscription; Codex's `readOnly` still reads every file; `thread/name/updated` was not seen; Gemini 0.66.0 has no `sessionCapabilities`; an OpenCode fork drops its permission rules. Left here only until the next sweep removes them.

These are verified or locally checked. Each moves to SPEC §20 once a spike or implementation confirms it.

- **§20.1 Claude Code:**
  - Cross-session socket: `CLAUDE_CODE_MESSAGING_SOCKET` / `_TOKEN`, NDJSON `{"type":"user",…}`, `crossSessionInbound`, caps, no socket under `--bare`.
  - MCP auto-background after 2 min (`CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS`); stdio idle timeout of 30 min, reset by progress.
  - Channels capability and its v2-runtime gotcha.
  - Agent-team paths: `~/.claude/teams/{team}/inboxes/*.json`, `~/.claude/tasks/{team}/`.
  - `claude agents --json`; supervisor state in `~/.claude/daemon/roster.json` and `~/.claude/jobs/<id>/state.json`.
  - The 33 hook events and Notification matchers (`agent_needs_input`, `agent_completed`, `quota_auto_resume_*`).
  - `type:"http"` hooks; `asyncRewake`.
  - Statusline `rate_limits` JSON.
  - `WorktreeCreate` output contract.
  - OSC 7501 since 2.1.295.
- **§20.2 Codex:**
  - `--remote unix://PATH`.
  - app-server `ThreadStatus` enum; `turn/steer` needs `expectedTurnId`; `thread/inject_items`; `account/rateLimits/*`.
  - Hook trust is hash-pinned (`--dangerously-bypass-hook-trust`).
  - Latest release 0.163.0 (we verified 0.143.0 locally).
- **§20.3 Gemini / Antigravity:**
  - Gemini CLI replaced for consumer accounts on 2026-06-18.
  - `--experimental-acp` deprecated in favour of `--acp`.
  - Antigravity hook names and camelCase fields (G4).
- **§20.4 OpenCode:**
  - `/tui/append-prompt|submit-prompt|show-toast`, `GET /tui/control/next`.
  - `POST /session/:id/permissions/:permissionID`; `/global/event`.
  - Kilo is a fork.
- **§20.1 Claude Code, for chats (2026-10-29, from docs, [V] until CHAT0 tries them):** `--tools ""` removes all built-in tools; `--tools "WebSearch,WebFetch"` restricts to those; `--allowedTools` only auto-approves; `--disallowedTools "*"`; `--fork-session` with `--resume`; `--session-id`, `-n`; `--no-session-persistence` (print mode); `--bare` skips CLAUDE.md, hooks and MCP but keeps Bash and file tools. WebFetch converts to Markdown and runs the prompt through a second model call; it refuses localhost.
- **§20.2 Codex, for chats (2026-10-29, [V] docs):** `thread/fork` (`lastTurnId`, `ephemeral`), `thread/list` (`searchTerm` is a title match), `thread/name/set`, `thread/archive`, `thread/delete`; sandbox types `readOnly`, `workspaceWrite`, `dangerFullAccess`; `web_search = "cached" (default) | "live" | "indexed" | "disabled"`, `--search` = live.
- **§20.3 Gemini, for chats:** `--list-sessions`, `--delete-session`, `--resume`; `google_web_search`; `--allowed-tools` is deprecated for a policy engine **[S]**: how to remove tools natively is open.
- **§20.4 OpenCode, for chats [S/U]:** `websearch` is Exa-backed (on for OpenCode Zen, or `OPENCODE_ENABLE_EXA=1`); fork and per-tool permissions unverified.
- **ACP, for chats:** `session/list`, `session_info_update`, `session/load` [V]; `session/resume` completed 2026-04-22 [S/V]; `session/fork` unstable [S].
- **§20.5 Terminal:**
  - OSC 7501 spec URL and revision; OSC 21337 (iTerm2) format.
  - OSC 3008 (systemd context) must be swallowed.
  - tmux 3.8 OSC 133 hook events.
  - Copilot CLI reads `.claude/settings.json` hooks, which is another reason to keep integrations out of repo config.
  - Windows Terminal's OSC 9;9 directory sequence and its OSC 133 conventions [V 2026-10-31].
  - ConPTY drops unknown DCS and passes unknown OSC, possibly out of order with text (Warp, 2025-01) [V of the post, S of today's ConPTY]; passthrough mode only on Windows 11 [S] (WIN0.2 decides).
- **New §20 section, Windows (when WIN0 runs):** WSL idle shutdown; Restart Manager for "in use by"; `GetExtendedTcpTable` for ports; Job Objects; Rust std's `.cmd` escaping (1.77.2); `File::lock` (1.89); symlinks need Developer Mode; the logon task instead of a Service.

**Added 2026-11-11** (all [V] from the vendor's page on that date unless marked; none tried on a machine):

- **§20.1 Claude Code (2.1.322):**
  - MCP tasks since 2.1.319; `CLAUDE_CODE_DISABLE_MCP_TASK_BACKGROUND`, `CLAUDE_CODE_DISABLE_MCP_TASKS=1`.
  - Workflows: 16 concurrent agents by default (`CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS`, 1–256, 2.1.269+); 4,096 items per `parallel()`/`pipeline()`; 1,000 agents per run; `stallMs` per agent and `CLAUDE_ASYNC_AGENT_STALL_TIMEOUT_MS`; `MAX_STRUCTURED_OUTPUT_RETRIES`; usage-limit pause needs `autoContinueAtUsageLimit`; scripts under `.claude/workflows/` and `~/.claude/workflows/`; permission rule `Workflow` / `Workflow(<name>)`; `disableWorkflows`, `CLAUDE_CODE_DISABLE_WORKFLOWS=1`; `workflowSizeGuideline`.
  - Cross-session messaging: native Windows from 2.1.234 over a named pipe where the auth line is required; the socket falls back to `/tmp/cc-socks-<uid>`; `/status` has a `Peer address` row (`uds:` prefix); at most 100 held messages; `isolatePeerMachines`; `dialogExpiry` (5 minutes, or `"never"`); `/list-agents` (also `/peers`); a `-p` session binds a socket, a bare one does not; same-machine messaging on Bedrock, Vertex and Foundry from 2.1.248.
  - Hooks: prompt and agent hooks capped at 24 concurrent per session (2.1.319); PostToolUse runs for tool calls that finish after an interruption (2.1.319).
  - `claude auth status` reports `loginExpiresAt` (2.1.318); "session limit" is now the "5-hour limit" (2.1.312).
  - `/loop` ends when a turn finishes without rescheduling unless `CLAUDE_CODE_LOOP_KEEPALIVE=1` (2.1.319).
- **§20.2 Codex (0.167.1):**
  - `--worktree` (new sessions, `fork`, `exec`, `exec fork`; local only); `/worktree`.
  - `codex agents` (Stable; `--remote`, `--cd`); a shared background server by default; `--no-daemon` cannot be combined with `--remote` or `codex agents`.
  - `--remote ws://|wss://|unix://`, `--remote-auth-token-env`; commands that accept it: `codex`, `agents`, `queue`, `resume`, `fork`, `archive`, `delete`, `unarchive`.
  - `codex remote-control start|stop|pair` (Experimental); `codex app-server --listen … | off`, `--ws-auth capability-token|signed-bearer-token` (Experimental).
  - `codex cloud … --attempts 1–4`, `--env <ENV_ID>` (Experimental); `codex exec --output-schema <path>`, `--json`, `-o`.
- **§20.3 Antigravity:** `PreToolUse`/`PostToolUse` matchers accept the tool names `ask_question`, `ask_permission`, `invoke_subagent`, `define_subagent`, `send_message`, `manage_subagents`; `PreToolUse` decisions `"ask"` and `"force_ask"`; hooks load from `.agents/hooks.json`, `~/.gemini/config/hooks.json` or a plugin's `hooks.json`, and not from `~/.gemini/antigravity-cli/settings.json`.
- **§20.4 OpenCode:** v2 is at 2.2.7 and is a separate ACP registry entry; `opencode run` waits for background shells and subagents (2.2.6); MCP `pool: true` [V release notes]. The v2 tool is `subagent`, with `background: true` [S].
- **§20.5 Terminal:** OSC 7501 rev 0.3 made an absent `progress` mean indeterminate and allowed reports without feature detection; rev 0.4 lets the probe reply list states and kinds. kitty 0.50.0: `tab.program_status` in `tab_title_template`. Ghostty 1.4.0: `GHOSTTY_SURFACE_ID` in each process's environment; OSC 5522 for non-text clipboard data. Zellij 0.45: `nested_session_handling`; OSC 52 reads need `dangerously_enable_paste_buffer_read true`.
- **ACP:** schema v1.31.0 / v2.0.0-alpha.15 (2026-11-10); `session/status`, `session/set_title`, `session/options`, archive/unarchive, `proxy/initialize`, `proxy/successor`; in v2 `session/cancel` stops only foreground work.
- **MCP 2026-07-28, not recorded before:** Dynamic Client Registration deprecated for Client ID Metadata Documents; `subscriptions/listen` replaces the GET stream and `resources/subscribe`; `server/discover`; `ttlMs` and `cacheScope` on list results; trace context keys in `_meta`; SSE resumability removed.
- **`srt`:** Windows alpha (a `srt-sandbox` user, WFP egress fence, one-time elevated `npx @anthropic-ai/sandbox-runtime windows-install`); on Linux `allowUnixSockets` paths are ignored.

**Added 2026-12-16** (all [V] from the vendor's page or the API on that date unless marked; none tried on a machine; **SPEC.md was not edited**):

- **§20.10 WSL:** Microsoft's configuration page (updated 2026-10-16) lists `[general] instanceIdleTimeout` (default 15000 ms; `-1` disables auto-shutdown) and `[wsl2] vmIdleTimeout` (default 60000 ms, Windows 11 only), and `.wslconfig` lives in `%UserProfile%`. SPEC §20.10 holds the measured 15 s and ptyro's `hold_wsl`, but names neither option. WSL's latest release is 3.0.5 (2026-11-03), 3.1.0 prerelease (2026-12-11); #13291 and #13416 are closed (the latter 2026-11-20 with the `.wslconfig` advice).
- **§20.1 Claude Code (2.1.349):** `claude agents --json [--all]` fields (`cwd, kind, startedAt, id, state, pid, status, waitingFor, sessionId, name`; states working, blocked, done, failed, stopped) documented as the supported way to read state (research preview); the hooks reference counts 35 events (±1 [U]) and 14 Notification matchers (adds `auth_storage_failure`, `elicitation_url_dialog`, `elicitation_complete`, `elicitation_response`, `plugin_notification`); `UserPromptSubmit` carries `attachments`; `asyncRewake` documented; statusline `rate_limits` for Pro, Max and Ultra plus `spend_limit.{used_percentage,resets_at}` and `workspace.*`, `session_name`, `effort`, `thinking.enabled`, `agent`; subagent concurrency default 64 (`CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS`); `sandbox.allowNewRepositories`; MCP event subscriptions (opt-in beta); a deleted background session no longer deletes a shared worktree (2.1.346).
- **§20.2 Codex (0.178.0):** 14 hook events (adds `PreModelRequest`, `PostModelRequest`; no Notification event), system hook paths, hook handler fields (`async`, `additionalContextLimit`, `commandWindows`, `mcp_tool`); `codex queue` Stable; `--worktree` documented; memories (`memories_v2/`, `memories.*` keys); `codex exec --json` reports tool calls and subagent activity.
- **§20.3 Antigravity / Gemini:** Antigravity CLI 1.5.32, hooks page still six events; Gemini CLI stays available for enterprise and paid API keys (consumer tiers ended 2026-06-18), hooks reference still 11 events.
- **§20.4 OpenCode:** v2.5.1 latest; pooled MCP connections for the 2026-07-28 protocol (2.5.0); `opencode-native`, an official Rust TUI on the same bundled server (preview).
- **§20.5 Terminal:** OSC 7501 rev 0.4 unchanged; tmux master formats and `forward-program-status` (off by default), kitty 0.51.0 reads OSC 9;9 as a cwd report like OSC 7 and 0.51.1 fixes command injection into saved session files, Contour 0.8 consumes OSC 3008 and OSC 133 and maps OSC 9;4 to the taskbar and Dock, libghostty-vt `vt-1.0.0` and `vt-1.1.0` with a stable C ABI, Windows Terminal 1.25 GA, Zellij 0.46.1 `zellij events`.
- **ACP:** schema v1.39.0; v2 beta (`schema-v2.0.0-beta.1` 2026-11-20 to beta.8 2026-12-16); `session/options` stabilised; session rewind v2-only; `token_usage` and `cumulativeUsage` unstable; Copilot CLI ACP sessions ask before read-only shell commands unless the client opts in.
- **MCP 2026-07-28:** stateless (no `Mcp-Session-Id`, no `initialize`), `server/discover`, tasks as the extension `io.modelcontextprotocol/tasks` (`tasks/get`, `tasks/update`; `tasks/list` removed), Multi Round-Trip Requests, `resultType` required, Roots, Sampling and Logging deprecated, HTTP+SSE deprecated, Dynamic Client Registration deprecated, a 12-month deprecation window.
- **Copilot CLI:** the flag is `--host-environment`; remote sessions follow the host's approval and plugin policies (1.0.128).
- **Licences and names:** Crush is FSL-1.1-MIT (LICENSE.md header); Goose is `aaif-goose/goose`; ccusage is `ccusage/ccusage`; `MoonshotAI/kimi-cli` is archived for `kimi-code`; Paseo's LICENSE has a preamble that makes the API report NOASSERTION.

*Superseded by the above:* the "33 hook events" and "Latest release 0.163.0" lines and the `~/.claude/jobs/` path in the lists before this one.

### IV.4 Sweep cadence and method

- **Quarterly full sweep:** re-run the seven segment passes plus the orchestration deep dives.
  Update maturity lines, add new entrants, and mark shutdowns. The last sweep used ten parallel
  research agents.
- **Monthly:** re-check the §IV.1 watchlist and change the status of anything promoted.
- **Ad hoc:** when a launch lands (HN front page, a major vendor post), add an entry or a changelog line here first.
- **2026-12-16, how the sweep was done:** four parallel researchers, each with the authenticated
  `gh` CLI (stars, forks, pushes, licences, releases, tags, commits and release bodies for every
  repository in scope) and the web (vendor docs, changelogs, release notes, Trendshift, news).
  Researcher 1: segment A with the herdr and tuios re-checks; researcher 2: B, C and D; researcher 3:
  E, F, Part II product facts and the released-versus-preview table; researcher 4: G, H, I, the
  watchlist, the open claims and WSL/ConPTY. Each returned a report with marks [V]/[S]/[U], a list
  of this document's stale claims, new entrants, and shutdowns; one writer merged them. Limits: the
  stargazers endpoint returned 404 (so star organicity is [U]); several vendor pages were read only
  in part (Codex's reference to 100k of 147k characters, the agent-view page); Sculptor, Kiro, VS
  Code's December notes, iTerm2's notes, Codex cloud, Ona, tmate, ET and abduco were not verified;
  "not found" is not proof. OSSInsight shut down 2026-12-04, which removes one star-history source.
- **2026-11-11, how the partial sweep was done:** one researcher, web only, because the parallel
  research agents could not be started. Star counts and latest releases came from GitHub's public
  API without a login (about 60 requests an hour, which is the limit on how many repositories one
  pass can check); everything else from the vendors' pages. Entries marked "not re-read" had only
  their numbers refreshed. Segments B (beyond Paradev and Cursor), H and the three deep dives were
  not revisited. The monthly watchlist check now has a table to fill in (§IV.1).

### IV.5 Positioning, in one paragraph

ptyro is the **terminal-native, vendor-neutral control plane for coding agents**. A daemon owns
every agent's real terminal, so sessions survive closed terminals, dropped SSH and reboots. Each
task gets a safe worktree. Each workspace carries its own identity: account, git author, SSH key
and gh login. ptyro knows when any agent is working, blocked or done without scraping the screen.
On top of that, ptyro checks the work, evidence first, across Claude, Codex, Gemini/Antigravity
and OpenCode:
- verified-done;
- ranked review.

Everything is scriptable with `--json`. Single-vendor tools can't cross vendors, GUI tools can't
follow you over SSH, and tmux plugins can't enforce policy. ptyro does all three.

**Addendum (2026-11-11).** The paragraph holds, with one shift in emphasis. In October the
contrast was "the agents have no orchestration of their own for vendors other than Claude". In
November Claude, Codex and Copilot each ship a session manager, worktrees, a fan-out and a phone
remote for their own agent. So the claim to lead with is no longer "ptyro orchestrates" but
**"ptyro is the one place that sees and governs all of them"**: every vendor's sessions and every
vendor's own orchestrator in one list, review by a different family, branches rehearsed together
before they land, policy the daemon enforces where the vendors only advise, and mail and remote
access that stay on the user's machines. AWS Labs shipping a cross-vendor orchestrator over other
vendors' CLIs (F21) is a sign the neutral position is real; it is also a sign it will be contested.

**Correction (2026-12-16).** Three phrases above need care. (1) "Sessions survive closed terminals,
dropped SSH and reboots" is still ptyro's claim, but it is no longer a contrast with cmux until
cmux 2.0's website claim is re-tested (C1); say "without tmux or a vendor cloud". On Windows it
holds because ptyro holds WSL open itself (the distro otherwise stops about 15 s after the last
client; SPEC §20.10). (2) "Knows when any agent is working, blocked or done" is shared by more and
more peers: tmux master, Intelligent Terminal, kitty, herdr, Codex and Grok Build all speak or show
OSC 7501, so lead with what the record cannot carry. (3) "ptyro checks the work" and the
orchestration claims describe what was removed on 2026-11-17; do not lead with them. What remains
distinctive, read against T3 Code, Paseo, herdr and the vendors: a real PTY for any program,
identity profiles, CLI/TUI/web parity enforced in CI, refusing to lose unpushed work (the vendors
just had worktree-deletion bugs), a local knowledge base tied to the host, and no account or
relay on the easy path. Where ptyro is behind: native phone and desktop apps, native Windows,
plugins, chat-style UIs, connectors and automations, and a funded team. Consolidation (Conductor,
Cursor, Jules, Vibe Kanban) argues for local ownership and export, but it also means the
commercial products named here are moving targets: use dated, sourced rows.

---

## Changelog

- **2026-12-16 (sweep, four parallel researchers):** Segments A–I, the herdr and tuios deep dives
  (refresh notes), DD3's WSL facts, the Part IV watchlist and open claims, merged from four reports
  into this file by one writer. **New entries:** A21 git-mq, A22 swarmy, B20 OpenChamber, C19
  Microsoft Intelligent Terminal, E11 T3 Code, E12 TaroBird, E13 Hoprig, G19 Grok Build TUI and
  Agent Dashboard, I7 agentmemory, I8 funes, I9 NeptuneMemory, I10 small cross-agent memory repos;
  mentions of ctx, Maestro and Shikigami. **Dated updates** to about 120 entries. **Shutdowns and
  ownership:** Conductor acquired by Meta (2026-11-04; Cloud closed 2026-11-20); Cursor owned by
  SpaceX and renamed Grok Build (2026-11-30); Jules closes 2026-12-31 (read-only since 2026-11-11);
  `kimi-cli` archived for `kimi-code`; Vibe Kanban "company wound down, releases continue"; Gas
  Town stalled; Aider and several A-segment tools dormant. **Corrections:** herdr 55,650★ with OSC
  7501 on master, a desktop app, phone apps and 27 agents; Orca 188,415★ (organic stars [U]); tmux
  master has OSC 7501; libghostty is tagged; Windows Terminal 1.25 is GA; Contour 0.8 consumes OSC
  3008; Zellij 0.45.0 dated 2026-08-20; Claude Code 2.1.349 (hooks 35, ±1 [U]; `claude agents
  --json` stable); Codex 0.178.0 (hooks 14, `--worktree` and `agents` documented, `queue` Stable);
  Gemini CLI alive for enterprise and API keys; Claude Projects on Team and Enterprise; Copilot flag
  `--host-environment`; Happy, Paseo, Ruflo, Spec Kit, CAO, Kiro Crew, Concord and others'
  numbers; thurbox v3.45.2 with Fleet; cmux 2.0 persistence claim kept [U]; WSL: the 15 s default is
  documented and ptyro holds WSL open itself (`hold_wsl`, SPEC §20.10). **Added:** an executive-summary
  addendum for 2026-12-16 with an honest account of where ptyro is behind; a landscape-map note;
  §II.7 (released-versus-preview table, MCP note); four new ideas (**R-REM-17, R-REM-18, R-STA-08,
  R-AGT-12**, 4 ids; none promoted) and evidence notes on about 20 existing ideas; IV.1 re-check
  table and additions; IV.2 confirmed/refuted/unknown lists, conflicts and new claims; IV.3 candidate
  SPEC §20 facts (SPEC.md not edited); a method note (IV.4); a positioning correction (IV.5).
  **Not done:** the items under "Still unknown" in IV.2; Part II was not re-read beyond product facts.
- **2026-12-14 (promoted):** R-KB-15…19 promoted by the owner to the new ROADMAP milestone **KB6**
  (KB6.2, KB6.4, KB6.5, KB6.6, KB6.7), with the owner's own Library profile lens (KB6.1) and a
  clone of a listed repository as a project (KB6.3). Changes from orch: the branch gate doesn't
  ask for "level with origin" (a solo developer's unpushed commits are fine), and what can't be
  placed is held per root, with no memory spaces.
- **2026-12-11 (repositories in the knowledge base):** `willesq/orchestrator` (`I1`) read again for
  how it brings in repositories and code (`main` at `02e9f91` [V]): Markdown only, local checkouts
  and GitHub owners, a default-branch gate, memory spaces' placement and quarantine. Five new
  ideas, **R-KB-15…19**, none promoted.
- **2026-12-10 (context switching & beefing up Home):** deep dive into `willesq/orchestrator` (`I1`)
  agent-management internals (`main`, pushed 2026-11-30 [V]) plus 2026 multi-agent dashboard &
  resumption-lag sweep (`ParallelPilot` `arXiv:2609.33113` [V], `scasella/claude-flightdeck` [S],
  `wenhanweime/herduck` [S], `agent-deck` Conductor [S], `Agentglass` / `amux.io` [S]). Four new
  ideas (**R-UX-50…53**) added and promoted directly to ROADMAP **HOME2** (Wave 1: Mission Control
  UI + X-Ray + Clean-Room Living Briefs; Wave 2: Read-Only Fleet Chief-of-Staff; SPEC §26.11–§26.17).
- **2026-12-08 (chats removed):** the owner removed chats (rarely used) and, with them, structured
  sessions (ROADMAP CHAT8). R-CHAT-01…17, R-ACP-01 and R-ACP-02 are marked removed or rejected;
  segment H and the competitor entries keep their facts.
- **2026-11-23 (home, one pass for the owner's brainstorm of 2026-11-20):** two web passes.
  **New entries F26 and F27**, the two products called Flightdeck (an orchestrator with a Home
  Dashboard and a "while you were away" banner; an observability plane with a fleet timeline),
  both [V] from their READMEs. What other tools put on their first screen, read on 2026-11-20:
  Claude Code's agent view groups Pinned, Ready for review, Needs input, Working, Completed
  [V]; herdr rolls a workspace up to its most urgent state and keeps "done" unread until seen
  [V]; agent-deck orders its waiting queue by who started waiting most recently [V]; Conductor
  groups workspaces by backlog, in progress, in review, done and added a status matrix to Home
  (0.85.0) [V]; Cursor's "Needs attention" joins blocked agents with finished, unseen work
  [S]; Warp's panel has the launch source as a column [V]; cost and tokens are almost always
  a separate screen. From adjacent tools: Graphite's sections by whose move it is [V],
  Taskwarrior's urgency sum [V], Sentry's "for review" that ages out [V], the dark cockpit
  and its hazard (dark read as healthy) [V], Stephen Few's one screen [V]. **Three ideas**:
  R-UX-47 and R-UX-48 promoted and built the same day (ROADMAP HOME, SPEC §26), R-UX-49 new.
  R-USE-01's meters are now on home, complete. Not re-verified: every claim marked [S].
- **2026-11-19 (knowledge bases, one pass):** new catalogue **section I** (I1 orch, read from its
  code at `02e9f91`; I2 the agents' own memory, I3 claude-mem, I4 the LLM-wiki pattern, I5 Atuin's
  command output, I6 memory services and their benchmarks, all [S] from web searches) and **12
  ideas** (R-KB-01…12), none promoted. A dated note on III.3's vector-database line.
  **Later the same day** the owner decided the shape: the ideas are promoted to ROADMAP **KB0…KB5**
  (SPEC §25), R-KB-13 (code in three tiers) and R-KB-14 (a private session) added, R-KB-12 kept
  for later.
- **2026-11-11 (partial sweep, orchestration):** Part of the full review of 2026-11. One research
  pass, web only. The watchlist re-checked (new table in IV.1); **12 new entries** (A19 hcom, A20
  new entrants, D11 Claude Projects, E9 Codex `remote-control`, E10 GitHub Mobile over a
  registered device, F19 Symphony, F20 Copilot `/fleet` and dynamic workflows, F21 AWS CAO, F22
  Kiro Crew, F23 Concord MCP, F24 fanout, F25 Claudexor) and dated updates to about 30 more.
  New **§II.6** (sources, about 20 papers from their abstracts, ten converging patterns, what not to rebuild, where a neutral
  host is placed, additions to the II.5 synthesis); an executive-summary addendum; a positioning
  addendum; **24 ideas** (R-ORC-37…49, R-AGT-10…11, R-ACP-02, R-REM-15…16, R-SEC-06…08, R-UX-45,
  R-OBS-04, R-GIT-08, 238 ids in all) with six candidates for the Top 15; evidence notes on 13
  existing ideas; IV.2 resolved and extended; IV.3 extended.
  - **Corrections to earlier text:** Codex CLI has `--worktree` and a command center (A17, G2);
    Claude Code supports MCP tasks (II.4, III.3); Copilot's workflows pause for a human, so
    mid-run gates are not unique against every vendor (II.0); thurbox is tmux-based with one
    repository per session in its current README (A18); Composio AO is Orchestrator.inc under
    Apache-2.0 (F11); Superset is Paradev under MIT (B3); Orca has 122k★.
  - **Not done:** segments B and H and the deep dives were not revisited; nothing was run on a
    machine; Devin, Jules, Factory, Kiro's specs, Conductor, Warp, iTerm2 and Wave were not
    re-read; the items listed under "New claims to re-verify" in IV.2.
- **2026-11-06 (BOOT0):** Every agent's and tool's install, update, version, newest-version
  source and login checked against the vendors' docs and installer scripts for the version table:
  new segment **G18**, facts in SPEC §20.15. Two surprises: Codex now installs with its own
  standalone installer (no Node.js), and OpenCode 2's server API breaks ptyro's adapter, so the
  table installs OpenCode 1 (**R-BOOT-03**). Antigravity's and Gemini CLI's logins have no
  documented status command [U].
- **2026-11-03:** WIN0.1 and WIN0.4, measured on the owner's Windows 11 machine. The unverified
  finding of 2026-10-31 holds and goes further: WSL stops a distro ~15 s after its last
  `wsl.exe`, systemd services and linger included (microsoft/WSL#13416 confirmed on 2.6.2 [V]);
  a `wsl.exe` back into the distro holds it, which became the daemon's hold (SPEC §20.10).
  Hosted `windows-latest` runners do have WSL2 (WSL 3.0.3.0, systemd on), so the "WSL1 only"
  belief was wrong [V]. cargo-xwin cross-checks every client crate for both Windows targets,
  with one compiler wrapper for ring on ARM64 (SPEC §20.11) [V]. No idea rows changed: R-WIN-05
  and R-WIN-08 move with their tasks.
- **2026-10-31:** Windows and PowerShell, on the owner's question. Deep dive **DD3** (herdr,
  Zellij, tuios, Warp, WezTerm, Windows Terminal, Claude Code and Codex on Windows; platform facts;
  a scan of ptyro's Unix surface at `83e6092`; design options and stages), **R-WIN-01…20**
  (17 promoted to the new ROADMAP milestone **WIN**, two parked, one merged). Owner decisions the same day: repos live in Windows, native Windows 11 and WSL2 both Tier 1, a per-project `shell` for setup, restart and resume instead of holder processes (R-WIN-13 parked), five rejections in
  III.3, watchlist and re-check items. The most important finding is unverified: WSL may stop
  the distro, daemon included, when the last terminal closes (WIN0.1). One research pass, web
  only; nothing run on Windows.
- **2026-10-29:** Chat. Segment **H** (chat clients and history), the **R-CHAT-01…17** funnel rows (ROADMAP CHAT, SPEC §22), the facts for IV.3, and one rejection (a raw-API chat client). One research pass, mostly secondary sources; aichat, mods, oterm, Elia, Msty, Cursor and Aider are not verified.
- **2026-10-20:** First full sweep. Segments A–G (over 100 products), the orchestration deep
  dive (practitioners, research evidence, workflow engines, coordination protocols), and the idea
  funnel (122 ids). Purpose added to `AGENTS.md`, `SPEC.md` and `README.md`.
- **2026-10-20 (later):** All 15 top ideas promoted into `ROADMAP.md` (M4.17–M4.22, M5.10, M6.9–M6.10, M7.1 expanded, M7.9–M7.13). Deep dives on **herdr** (DD1) and **tuios** (DD2) added. A1/A3 and the executive summary corrected. 19 new ideas filed (R-DD-01…19, 141 ids in all).
- **2026-10-20 (M7):** R-ORC-03, R-ORC-04, R-ORC-11, R-ORC-23, R-ORC-25 and R-ORC-33 are
  built (M7.1, M7.9–M7.13). Left out of R-ORC-04 and filed as follow-ups: Tree-sitter
  equivalence clusters (normalized-diff clusters stand in), the divergence probe, and cost as a
  ranking signal. The verified facts (Stop-hook `decision:block`, PreToolUse
  `permissionDecision: deny`, `--mcp-config` inline JSON, Gemini `BeforeTool` deny) moved to
  SPEC §20.1–20.3 with their verification level.
- **2026-10-21 (M8):** R-OBS-03 is partly built: the recorder exports asciicast v2, text and
  `.ptylog`, and `replay` plays recordings back. asciicast v3 with status markers, html/vt
  export and `ptyro stream` stay open. Live upgrade is now built (M8.1, by re-exec rather than
  herdr's fd passing), so the DD1 comparison row is updated. alacritty_terminal facts found by
  the M8 compatibility sweep (tab cells, DECCOLM, DSR 6 under DECOM) are in SPEC §20.5.
- **2026-10-21 (M9, M10):** remote and structured sessions are built.
  - R-REM-01 is built (`--remote` over ssh). R-REM-02 is in part (QR pairing, scoped and
    revocable tokens; not mDNS, passkeys or the relay). R-REM-03 is in part (a canvas view of
    the daemon's frames, the key row, session URLs). R-REM-04 is superseded by the app.
  - R-SEC-02 is in part: remote actions are in each session's event log.
  - R-ACP-01 is in part: an ACP v1 client, usable by any agent with `protocol = "acp"`.
  - Verified facts moved to SPEC §20.1–20.3: Claude's PermissionRequest hook runs alongside its
    dialog; Claude stream-json with `--permission-prompt-tool stdio`; the Codex 0.143
    app-server handshake and schema; Gemini 0.64 ACP.
- **2026-10-21 (M11):** change sets are built (M11.0–M11.13).
  - The M11.0 experiment with real Claude agents on three repos is in SPEC §15.7.1: the
    side-by-side layout doubles as an overlay; leads write per-member sections without
    `affects:` lines (titles now stand in); a lead committed for its members (now flagged).
  - R-ORC-14 is in part (the set view's ledger timeline); R-ORC-12 is enabled (the train is
    reusable for a single-repo merge queue). R-ORC-29 (same-prompt multi-repo fan-out) stays
    open as the lighter sibling.
  - The competitive note holds: no surveyed tool ships contracts, set checkpoints or a
    multi-repo merge train; thurbox remains the closest (shared-branch multi-repo sessions).
  - A verified fact moved to SPEC §20.1: Claude 2.1.306's folder-trust dialog has no number
    keys (Down, Enter).
- **2026-10-22 (UX1):** The owner made the out-of-the-box experience the top priority and the
  TUI the first-class interface. R-UX-18…28 and R-WT-10 are new and promoted straight into the
  new ROADMAP milestone UX1, with R-AGT-09, R-UX-01 (summaries, opt-in LLM approved), R-UX-03,
  R-UX-09, R-WT-05 (`--take-changes`), R-WT-06 and R-WT-09.
- **2026-10-22 (naming):** The owner split a session's label in two: a fixed name to type and a
  changeable title to read, with a suggested name in every create dialog. R-UX-29, promoted to
  UX1.24. R-UX-01's prompt slugs feed the suggestion.
- **2026-10-23 (summaries):** UX1.3 is built as a stateless call per turn. A measured Haiku
  summary through `claude -p` costs $0.00065 and takes 1–2.5 s [V 2026-10-23, Claude Code
  2.1.309], so the resident "concierge" (option B) is not needed for summaries. It stays open
  for cross-session questions (SPEC §21, question 9).
- **2026-10-23 (quick terminal):** The owner asked for one terminal per task that a key
  toggles, instead of a new shell on every press. R-UX-30, promoted to UX1.25: one per worktree,
  a drawer at the bottom, VS Code's three-step toggle, `C-q C-t` (Ctrl-T alone is every
  agent's, SPEC §20.5), and a quiet child line in the sidebar.
- **2026-10-23 (clients):** The owner made the web client first class beside the CLI and the
  TUI: CLI and TUI always in parity, the web built in the same change. R-UX-31, promoted to the
  new ROADMAP milestone WEB1 (web parity, with the parity check extended to the web).
- **2026-10-27 (daily flow):** The owner asked for the smoothest daily loop: nothing ptyro opens
  lands in a split, a split is a clone of what it split, one key starts "another of those", and
  whatever is created is shown at once. R-UX-34…37, promoted to the new ROADMAP milestone UX3.
  R-UX-37 changes UX1.25: `!` is a new shell again, and the quick terminal (`C-t`/`T`) is only a
  worktree's.
- **2026-11-04 (shells):** The owner misses tmux's freedom to keep terminals that belong to no
  repository. R-UX-40 (SHELLS: a workspace's numbered terminals) and R-UX-41 (long commands say
  when they end), promoted to the new ROADMAP milestone SH, designed in SPEC §23. The owner
  decided: per workspace, the pane's directory, any command, `!` with no worktree makes one
  (amends R-UX-37 / UX3.4), and the quick terminal stays as it is. R-UX-03's scratch sessions
  join as SH.7. R-UX-42 (a tmux key preset) is recorded, not promoted. tmux 3.6b's window keys
  and defaults were checked on this machine and moved to SPEC §20.14.
- **2026-11-17 (pare-down, batch 1):** change sets (M11) are removed: the owner went deep, not
  wide, and never used them (ROADMAP M11, "Removed"). R-ORC-14's change-set timeline and the
  M11.9 train that R-ORC-12 was to build on are gone with them; R-ORC-21's change-set half is
  moot. The competitive notes above that name M11 as a ptyro strength are history now.
- **2026-11-17 (pare-down, batch 2):** all of orchestration is removed: runs, recipes and gates,
  fan-out with compare (the judge too), mail between agents, file leases, the collision radar,
  recipe guards and lead agents with their `ptyro mcp` tools (ROADMAP M7, "Removed"). The rows
  built from it (R-ORC-02, -04, -05, -11, -25, -32, -33, -34) are marked built and removed; the
  ideas that only made sense on top of it (R-ORC-06, -07, -27, -29, -30, -31, -39, -42, -45,
  -46, -48, R-RUN-03) are moot. Checkpoints (R-ORC-03) and verified-done (R-ORC-23) stay. The
  competitive notes above that sell fan-out, recipes, gates or a lead as ptyro strengths are
  history now.
- **2026-11-18 (pare-down, batch 12):** native Windows is removed (owner): `ptyro.exe`, the
  native daemon on ConPTY and everything built for them (ROADMAP WIN, "Removed"). DD3 has a dated
  note; R-WIN-06…R-WIN-18 are marked built and removed, or dropped. WSL2 (R-WIN-04, R-WIN-05) and
  PowerShell everywhere (R-WIN-01…03) stay. The competitive notes above that count native Windows
  as a ptyro strength are history now.
