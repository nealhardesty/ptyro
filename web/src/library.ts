// The Library (SPEC §25.10, ROADMAP KB1.9): what the knowledge base kept of your work, searched
// and read on one page (More → Library), as the TUI's Library does it. A search box and a row of
// filters (kind, project, since, and the machine when others are linked); the hits, or with
// nothing typed the history by day; a tap opens the reader (`#/library/k/<address>`): the piece
// with what was said around it, then all of it, with a find box, the way to the session it
// happened in, copying and forgetting. On a phone the list and the reader are two steps.
//
// Three tabs: Search; Notes (KB2, `#/library/notes`): the notes by project, New note (every
// option the command takes), a tap edits one in the page (`#/library/note/<address>`: its file
// as it is, Save, Delete…); and Sources (KB3.7, `#/library/sources`): what is read into the
// knowledge base (every project, every folder or file given to it), how each stands and how far
// a read of it is, Read a folder… (every option `ptyro ingest` takes), Agents' history…, and
// on a root's own sheet Look at it again and Stop reading it…. With machines linked, the
// machine pick says whose roots are listed and acted on.
//
// What it shows is asked of the daemon (`kb_search`, `kb_recent`, `kb_read`, `kb_status`), and
// asked again when the daemon says the knowledge base changed (`kb_updated`).

import { conn, host } from "./conn.js";
import { data, can } from "./data.js";
import { Cache, actions, ago, ask, badge, bar, confirm, enc, errText, facts, form, go, h, menu, pending, profileChoices, row, safeDecode, sheet, tipOf, ui, views } from "./kit.js";
import type { Child, Field } from "./kit.js";
import { currentTab } from "./sessions.js";
import { HISTORY_SINCE, PAGE, countLabel, SINCE, TIERS, WROTE, byProject, lensOf, lensTabs, profileCss, seenBy, todayOf, whose, withLens, bytes, clock, conversation, day, forgetAddr, found, historyRequest, historyText, ingestRequest, keepDraft, kindsOffered, lit, matched, noDraft, noFilters, noteDraft, noteRequest, notesRequest, planLine, plural, question, request, rootBad, rootBusy, rootHolds, rootReads, rootState, rootsRequest, offered, saveRequest, searching, shellsKept, snippetParts, split, tiersOf, when, wroteBy, accountRequest, accountTakes, arrangeRoots, cloneRequest, NO_PIN, repoOf, repoOfUri, reposDir, rootHeld, rootSeen, rootWaiting, placeGroups, placeRequest, confirmRequest } from "./libkit.js";
import type { Filters, Of, Offer, Part, ProfileCount, Root, ShellSwitch } from "./libkit.js";

const ACTIONS = {
  "kb.open": "The Library: everything ptyro kept of your work, searchable in one place (More → Library)",
  "kb.search": "Search what was kept: words (all must match), \"a phrase\", prefix*, -word, kind:session, project:NAME, since:7d, before:30d, agent:codex, machine:NAME, by:meaning. The filters under the box narrow it: kind, project, since, and which machine",
  "kb.recent": "The history: what was kept, newest first, by day (shown while nothing is typed); Older… brings more",
  "kb.history": "The history of this one alone: the Library with only what was kept of this session, worktree or project",
  "kb.show": "Open it in the reader: the piece that matched with what was said around it, then all of it; find in it, go to the session it happened in (resumed when it is hibernated), copy its address or its text",
  "kb.forget": "Forget it: its text is deleted for good, and nothing of it is kept again (the computer says what will go, and asks first)",
  "kb.meaning": "Switch meaning search on: also find what is about the words, not only what holds them (downloads a 31 MB model once)",
  "kb.status": "How the knowledge base stands: on or off, what it holds, its size, how long sessions are kept, what was not kept and why",
  "kb.enable": "Switch the knowledge base on: agent sessions are kept from then on",
  "kb.notes": "The notes: what you and your agents wrote down, by project. A tap opens one to edit; ⋯ deletes it. They are Markdown files in ptyro's notes folder on the computer",
  "kb.note": "Write a note (a decision, a fact, a how-to): its text, its title, the project it is about, whose agents may see it, its tags. Every search and every agent's recall finds notes first",
  "kb.sync": "Look again now: the notes folder is read (what was written, changed or deleted there by hand is found), and every project and folder is looked at for files that changed (the computer also does both by itself)",
  "kb.sources": "The Library's Sources: what is read into the knowledge base (every project, and every folder or file given to it), what each holds, how it stands and how far a read of it is. A tap shows one in full, with Look at it again and Stop reading it…",
  "kb.ingest": "Read a folder or a file on the computer into the knowledge base, and keep reading it: its documents, its files' names, its source comments, its commits. The form has every option: its name, its project, whose agents may see it, which files, comments, code, commits, only now, and the machine",
  "kb.backfill": "Read what your agents kept before ptyro did: every conversation in Claude Code's and Codex's own folders that isn't kept yet. Whose, which profile's, how far back; it says how many first, and asks",
  "kb.remove": "Stop reading a folder or file, and drop what was kept of it (the files themselves aren't touched); the computer says what goes and asks first",
  "kb.lens": "Search as one profile's agents would (◆ is where you are): what that profile's agents may find, its own and what is no profile's. Everything is every profile's at once, each row naming whose it is. While you search, each tab says how many of the best hits it would show",
  "kb.account": "Read a GitHub account into the knowledge base: its repositories are listed with gh (signed in as the profile), each cloned shallow and read, and listed again every few hours. Every option: the account, only these, all but these, whose agents may see it, comments, code, commits, the machine",
  "project.clone": "Clone a repository (owner/repo or a URL) as a project of yours: where it goes, the workspace it joins and the profile it is pinned to (whose gh login and git identity clone it)",
  "kb.place": "Say whose agents see a project or folder: a profile, every profile, or the profiles' rules again. One that no profile's rules (match) place, or that several do, is held, seen by no agent, until you do; Place them lists those first, by who owns them",
  "kb.confirm": "Remove what a read kept because so much of a project or folder was gone at once (a disk not there, a checkout in the middle of something): it waits for you",
} as const;
const tip = actions(ACTIONS);

interface Hit { addr: string; item: string; kind: string; part: string; title?: string | null; snippet: string; at_ms: number; project_name?: string | null; agent?: string | null; machine?: string | null; how: string; profile?: string | null }
interface Item { id: string; uri: string; kind: string; title?: string | null; rel?: string | null; agent?: string | null; writer?: string | null; session?: string | null; chunks: number; started_ms?: number | null; ended_ms?: number | null; ingested_ms?: number | null; profile?: string | null }
interface Listed { addr: string; item: Item; project_name?: string | null }
interface Chunk { idx: number; kind: string; heading?: string | null; text: string }
interface Doc { item: Listed; chunks: Chunk[]; at?: number | null; stale?: boolean }
interface Status { enabled: boolean; sessions: boolean; shell?: string | null; retain_days: number; error?: string | null; path: string; notes?: string; bytes: number; kinds: { kind: string; items: number; chunks: number }[]; vectors: number; meaning?: string | null; forgotten: number; queued: number; skipped: { uri: string; why: string; at_ms: number }[]; inject?: boolean; offered?: Offer[]; profiles?: ProfileCount[] }
/// What the list holds: hits, the history, or what the daemon said instead of answering.
type Rows =
  | { t: "hits"; hits: Hit[]; wordsOnly: string; leftOut: string[]; counts: ProfileCount[] }
  | { t: "items"; items: Listed[] }
  | { t: "said"; code: string; text: string };

const state = {
  /// The box and the filters; `f.query` is asked a moment after the typing stops, `typed` is
  /// what the box holds meanwhile.
  f: noFilters(), typed: "",
  /// More of the history ("Older…"), for the list `olderFor` names; `more`: there may be more yet.
  older: [] as Listed[], olderFor: "", more: true,
  /// The words that found the hit the reader shows: marked in it.
  lit: [] as string[],
  /// The reader: all of the item (not only the piece and its neighbours), what `find` looks for,
  /// which of the pieces that hold it is shown, and the piece last scrolled to.
  all: false, find: "", foundAt: 0, scrolled: "",
  /// The lens was set: by the address, a tab of the strip, or opening on where you are.
  lensSet: false,
};

/// How the knowledge base stands: asked for once the connection is open (a request made before
/// that is refused at once), and again when it changes.
const home = new Cache<Status>(async () => (await conn.request({ t: "kb_status" })).status as Status);

/// The list, by what was asked (the request, as text). What the daemon says of a query (it is
/// still being typed, meaning search is off) is an answer; a lost connection is a failure, with
/// Retry.
const lists = new Cache<Rows>(async (key) => {
  try {
    const r = await conn.request(JSON.parse(key));
    if (r.t === "kb_items") return { t: "items", items: r.items as Listed[] };
    return { t: "hits", hits: r.hits as Hit[], wordsOnly: (r.words_only as string | undefined) ?? "", leftOut: (r.left_out as string[] | undefined) ?? [], counts: (r.by_profile as ProfileCount[] | undefined) ?? [] };
  } catch (e) {
    const code = (e as { code?: string }).code ?? "";
    if (!["invalid", "needs_confirmation", "unsupported", "not_found", "permission_denied"].includes(code)) throw e;
    return { t: "said", code, text: errText(e) };
  }
});

/// An item or a piece of one, by what was asked.
const docs = new Cache<Doc>(async (key) => await conn.request(JSON.parse(key)) as Doc);

/// The notes, by what was asked; and a note's file, by its address.
const notes = new Cache<Listed[]>(async (key) => (await conn.request(JSON.parse(key))).items as Listed[]);
interface NoteFile { item: Listed; text: string; path: string; version?: string }
const files = new Cache<NoteFile>(async (addr) => await conn.request({ t: "kb_note_read", addr }) as NoteFile);

const about = (...parts: (string | null | undefined)[]): string => parts.filter(Boolean).join(" · ");
const titleOf = (i: Listed): string => (i.item.title ?? i.item.rel ?? i.item.uri).replace(/\n/g, " ");

/// The page shown is `hash`, whatever lens its address names.
const onPage = (hash: string): boolean => location.hash.replace(/\?.*$/, "") === hash;

// ── the lens (SPEC §25.10, KB6.1) ───────────────────────────────────────────────────────────

/// This computer's profiles, with their colours.
interface Prof { name: string; color?: string | null; machine?: string | null }
const profs = new Cache<Prof[]>(async () => ((await conn.request({ t: "profile_list" })).profiles ?? []) as Prof[]);
const defined = (): Prof[] => (profs.get("") ?? []).filter((p) => !p.machine);

/// The profile of where you are: the sidebar's tab when it is one of this computer's
/// profiles, else the first workspace's.
function here(): string {
  const t = currentTab();
  if (t && !t.machine) return t.profile;
  const ws = [...data.workspaces.values()].filter((w) => !(w as { machine?: string | null }).machine);
  return (ws.find((w) => w.name === "main") ?? ws[0])?.profile ?? "default";
}

/// The lens from the address (`?as=`), else, the first time, where you are. Where you are is
/// only known once the workspaces are in: until then it is a guess, not kept. Kept, the address
/// names it (replaced, not pushed: Back still leaves the Library).
function syncLens(): void {
  const named = lensOf(location.hash);
  if (named !== null) [state.f.as, state.lensSet] = [named, true];
  else if (!state.lensSet) {
    state.f.as = here();
    if (data.workspaces.size === 0) return;
    state.lensSet = true;
    history.replaceState(history.state, "", withLens(location.hash, state.f.as));
  }
}

/// The strip: `◆` where you are, each profile in its colour, the lens pressed; while a search is
/// typed each tab says how many hits its list would show (`30+`: a full one), else what is new
/// today.
function strip(s: Status, counts: ProfileCount[] | null): HTMLElement {
  profs.get("") ?? void pending(profs, "");
  const now = here();
  const tab = (as: string, label: string, color: string, n: string): HTMLElement => {
    const on = state.f.as === as;
    const b = h("button", { class: `small${on ? " on" : ""}`, "aria-pressed": String(on), title: tip("kb.lens"),
      onclick: () => { state.f.as = as; go(withLens(location.hash, as)); } }, label, n ? h("small", {}, ` ${n}`) : null);
    if (color) b.style.color = color;
    return b;
  };
  const names = lensTabs(now, defined().map((p) => p.name), (s.profiles ?? []).map((c) => c.profile));
  const tabs = names.map((p) => {
    const color = profileCss(defined().find((x) => x.name === p)?.color);
    const today = todayOf(s.profiles, p);
    const n = counts ? countLabel(seenBy(counts, p)) : today ? `+${today} today` : "";
    return tab(p, `${p === now ? "◆ " : ""}${p}`, color, n);
  });
  return h("div", { class: "kb-lens", role: "tablist", "aria-label": "Search as" },
    h("span", { class: "sub" }, "as"), ...tabs, tab("", "∗ everything", "", counts ? countLabel(seenBy(counts, "")) : ""));
}

/// Text with its matches as <mark>.
function marks(parts: Part[]): Node[] {
  return parts.map((p) => (p.on ? h("mark", {}, p.text) : document.createTextNode(p.text)));
}

// ── the list ────────────────────────────────────────────────────────────────────────────────

let timer = 0;
const findBox = h("input", { class: "search", type: "search", placeholder: "Search what was kept…", "aria-label": "Search the Library", title: tip("kb.search"), autocomplete: "off", spellcheck: false });
findBox.addEventListener("input", () => {
  state.typed = findBox.value.trim();
  clearTimeout(timer);
  timer = window.setTimeout(() => { state.f.query = state.typed; ui.render(); }, 250);
});

/// What a list under `f` asks, as its cache key.
function keyFor(f: Filters): string {
  // (The history's `since` is a moment: to the minute, so the same list is the same ask.)
  return JSON.stringify(request(f, Math.floor(Date.now() / 60_000) * 60_000));
}
const listKey = (): string => keyFor(state.f);

/// A filter as a pick: `any` first.
function pick(label: string, value: string, any: string, options: [string, string][], set: (v: string) => void): HTMLSelectElement {
  const el = h("select", { "aria-label": label, onchange: (e: Event) => { set((e.target as HTMLSelectElement).value); ui.render(); } },
    h("option", { value: "" }, any), ...options.map(([v, text]) => h("option", { value: v }, text)));
  el.value = value;
  return el;
}

function filters(s: Status): HTMLElement {
  const f = state.f;
  const projects = [...data.projects.values()].filter((p) => !(p as { machine?: string | null }).machine).map((p): [string, string] => [p.id, p.slug]);
  const machines = [...data.machines.keys()].sort();
  return h("div", { class: "kb-filters", title: tip("kb.search") },
    pick("Kind", f.kind, "Every kind", kindsOffered(s.kinds).map((k): [string, string] => [k, k]), (v) => { f.kind = v; }),
    pick("Project", f.project, "Every project", projects, (v) => { f.project = v; }),
    pick("Since", f.since, "Any time", SINCE, (v) => { f.since = v; }),
    pick("Wrote", f.wrote, "Anyone wrote", WROTE, (v) => { f.wrote = v; }),
    machines.length || f.machine ? pick("Machine", f.machine, "Every machine", [["here", "This computer"], ...machines.map((m): [string, string] => [m, m])], (v) => { f.machine = v; }) : null,
    f.of ? h("button", { class: "small on", title: tip("kb.history"), onclick: () => { f.of = null; ui.render(); } }, `Only ${f.of.t} ${f.of.name} ✕`) : null);
}

/// The reader, at `addr`; `words`: what found it, marked there.
function open(addr: string, words: string[] = []): void {
  state.lit = words;
  [state.all, state.find, state.foundAt, state.scrolled] = [false, "", 0, ""];
  go(`#/library/k/${enc(addr)}`);
}

function hitRows(r: Extract<Rows, { t: "hits" }>): Child[] {
  const hits = r.hits;
  const notes = [
    r.wordsOnly ? h("p", { class: "sub" }, `(${r.wordsOnly})`) : null,
    ...r.leftOut.map((m) => h("p", { class: "sub" }, `(not searched: ${m})`)),
  ];
  if (!hits.length) return [h("p", { class: "empty" }, "Nothing matches."), ...notes];
  return [...hits.map((x) => {
    const sub = h("span", { class: "snippet" }, x.how === "meaning" ? h("span", { title: "Found by meaning: none of the words is in it" }, "≈ ") : null, ...marks(snippetParts(x.snippet)));
    const title = h("span", {}, badge(x.kind), " ", (x.title ?? x.addr).replace(/\n/g, " "), h("small", {}, ` ${about(x.machine, state.f.as ? null : whose(x.profile), x.project_name, x.agent, `${ago(x.at_ms)} ago`)}`));
    return h("div", { title: tip("kb.show") }, row(title, sub, null, { onclick: () => open(x.addr, matched(x.snippet)), cls: "wrap" }));
  }), ...notes];
}

function historyRows(items: Listed[], s: Status): Child[] {
  const f = state.f;
  if (!items.length) {
    const none = f.of ? `Nothing is kept of ${f.of.t} ${f.of.name}.`
      : f.kind || f.project || f.since || f.wrote || f.machine ? "Nothing kept matches these filters."
      : "Nothing is kept yet. Agent sessions are, as they happen: what you asked, what the agent answered and what it ran.";
    return [h("p", { class: "empty" }, none), s.sessions ? null : h("p", { class: "sub" }, "Agent sessions are not kept (Settings → Knowledge → sessions is off).")];
  }
  const out: Child[] = [];
  const now = Date.now();
  let last = "";
  for (const i of items) {
    const at = when(i.item);
    const d = day(at, now);
    if (d !== last) { out.push(h("h3", { class: "day" }, d)); last = d; }
    out.push(h("div", { title: tip("kb.show") }, row(h("span", {}, badge(i.item.kind), " ", titleOf(i)),
      about(clock(at), f.as ? null : whose(i.item.profile), i.project_name, i.item.kind === "note" ? wroteBy(i.item) : i.item.agent, plural(i.item.chunks, "piece")), null, { onclick: () => open(i.addr) })));
  }
  return out;
}

/// The next page of the history, under what is shown.
async function older(key: string, shown: Listed[]): Promise<void> {
  const before = Math.min(...shown.map((i) => when(i.item)));
  const r = await ask<{ items: Listed[] }>(request(state.f, Date.now(), before));
  if (!r || listKey() !== key) return;
  const have = new Set(shown.map((i) => i.item.id));
  const fresh = r.items.filter((i) => !have.has(i.item.id));
  state.older = [...(state.olderFor === key ? state.older : []), ...fresh];
  [state.olderFor, state.more] = [key, r.items.length >= PAGE && fresh.length > 0];
  ui.render();
}

/// Meaning search on, in your config (as the settings panel would): the daemon downloads its model.
async function meaningOn(): Promise<void> {
  try {
    await host("settings.apply", { scope: "user", change: { t: "set", key: "kb.meaning", value: "true" } });
    ui.toast("Meaning search is on: its model is downloading, then what is kept is read (the status shows how far)");
    lists.reload();
  } catch (e) { ui.toast(errText(e)); }
}

function listRows(s: Status): Child[] {
  const f = state.f;
  const key = listKey();
  const wait = pending(lists, key, searching(f.query) ? "Searching…" : "Loading…");
  const r = lists.get(key);
  if (wait || !r) return [wait];
  if (r.t === "said") {
    // `by:meaning` while it is off: offer to switch it on.
    if (r.code === "needs_confirmation") return [h("p", { class: "sub" }, `${r.text}. `, can("full") ? h("button", { class: "small", title: tip("kb.meaning"), onclick: () => void meaningOn() }, "Switch it on") : null)];
    return [h("p", { class: "sub" }, r.text)];
  }
  // (Within a row's history the computer itself keeps a search to that row: `request`.)
  if (r.t === "hits") return hitRows(r);
  const items = [...r.items, ...(state.olderFor === key ? state.older : [])];
  const more = r.items.length >= PAGE && (state.olderFor !== key || state.more);
  return [...historyRows(items, s), more ? h("button", { class: "small", title: tip("kb.recent"), onclick: () => void older(key, items) }, "Older…") : null];
}

function showStatus(s: Status): void {
  const pieces = s.kinds.reduce((n, k) => n + k.chunks, 0);
  const gave = offered(s.inject, s.offered);
  const sh = sheet("The knowledge base", [facts([
    ["It is", s.enabled ? "on" : "off"],
    ["Kept", s.kinds.length ? s.kinds.map((k) => `${plural(k.items, k.kind)} (${plural(k.chunks, "piece")})`).join(", ") : "nothing yet"],
    ["In", `${s.path} (${bytes(s.bytes)})`],
    ["Notes", s.notes ? `Markdown files in ${s.notes}` : null],
    ["By meaning", s.vectors ? `${s.vectors} of ${plural(pieces, "piece")}` : null],
    ["Meaning search", s.meaning ?? null],
    ["Agent sessions", s.sessions ? null : "not kept (Knowledge → sessions is off)"],
    ["Shells", shellsKept(s.shell)?.says ?? null],
    ["Sessions are kept", s.retain_days ? `${plural(s.retain_days, "day")}, then deleted` : "for good"],
    ["Forgotten", s.forgotten ? `${s.forgotten}: never kept again` : null],
    ["Waiting to be read", s.queued ? String(s.queued) : null],
    ["Offered at a prompt", gave.says],
  ]),
  // What agents were given without asking is never out of sight: each offer, and what it
  // pointed at (a tap opens it).
  gave.rows.length ? h("h3", {}, `Offered at a prompt (${gave.rows.length})`) : null,
  ...gave.rows.map((o, i) => h("p", { class: "sub" }, `${ago(s.offered?.[i]?.at_ms ?? 0)} ago · ${o.to}: `,
    ...o.pointers.flatMap((p, n) => [n ? ", " : "", h("a", { href: `#/library/k/${enc(p.addr)}`, onclick: () => sh.close() }, p.addr), ` (${p.label})`]))),
  s.skipped.length ? h("h3", {}, `Not kept (${s.skipped.length})`) : null,
  ...[...s.skipped].reverse().map((k) => h("p", { class: "sub" }, `${k.uri}: ${k.why} (${ago(k.at_ms)} ago)`))]);
}

async function enable(): Promise<void> {
  try {
    await host("settings.apply", { scope: "user", change: { t: "set", key: "kb.enabled", value: "true" } });
    ui.toast("The knowledge base is on: agent sessions are kept from here on");
    home.reload("");
  } catch (e) { ui.toast(errText(e)); }
}

/// Switched off, or `kb.db` can't be opened: what that means and the way out. `null`: it is on.
function offBody(s: Status): Child[] | null {
  if (!s.enabled) return [h("div", { class: "empty" },
    h("p", {}, "The knowledge base is off: nothing is kept and nothing is searched.", s.bytes > 0 ? ` What was kept before stays on the computer (${bytes(s.bytes)}).` : ""),
    can("full") ? h("button", { class: "primary", title: tip("kb.enable"), onclick: () => void enable() }, "Switch it on")
      : h("p", { class: "sub" }, "Switching it on needs a device paired with ", h("code", {}, "ptyro pair --scope full"), " (Settings → Knowledge on the computer)."),
    h("p", { class: "sub" }, "Agent sessions are kept from then on, searchable here and by your agents. A private session is never kept."))];
  if (s.error) return [h("p", { class: "banner warn" }, `The knowledge base can't be read. ${s.error}`)];
  return null;
}

function listView(): HTMLElement {
  syncLens();
  const wait = pending(home, "");
  const s = home.get("");
  let body: Child[];
  if (wait || !s) body = [wait];
  else {
    if (findBox.value.trim() !== state.typed && document.activeElement !== findBox) findBox.value = state.typed;
    const kept = s.kinds.length ? s.kinds.map((k) => plural(k.items, k.kind)).join(", ") : "nothing kept yet";
    const r = lists.get(listKey());
    body = offBody(s) ?? [
      tabs("search"),
      // (Hits but no counts: an older computer's, or another machine's alone. No hits: 0s.)
      strip(s, searching(state.f.query) && r?.t === "hits" && (r.counts.length || !r.hits.length) ? r.counts : null),
      findBox,
      filters(s),
      h("p", { class: "sub" }, h("button", { class: "small", title: tip("kb.status"), onclick: () => showStatus(s) }, about(kept, bytes(s.bytes), s.queued ? `${s.queued} waiting to be read` : null))),
      h("div", { class: "rows", title: tip(searching(state.f.query) ? "kb.search" : "kb.recent") }, ...listRows(s)),
    ];
  }
  return h("div", {}, ui.header("Library", "#/more"), h("main", { class: "stack library", title: tip("kb.open") }, ...body));
}

/// The tabs, under the header.
function tabs(on: "search" | "notes" | "sources"): HTMLElement {
  const tab = (id: string, label: string, hash: string, title: string): HTMLElement =>
    h("button", { class: `small${on === id ? " on" : ""}`, title, "aria-pressed": String(on === id), onclick: () => go(withLens(hash, state.f.as)) }, label);
  return h("div", { class: "kb-tabs" }, tab("search", "Search", "#/library", tip("kb.search")), tab("notes", "Notes", "#/library/notes", tip("kb.notes")), tab("sources", "Sources", "#/library/sources", tip("kb.sources")));
}

// ── sources (SPEC §25.10, KB3.7) ────────────────────────────────────────────────────────────

/// What is read, by what was asked (this computer's roots, or a linked machine's).
const roots = new Cache<Root[]>(async (key) => (await conn.request(JSON.parse(key))).roots as Root[]);
/// The linked machine whose roots the tab lists ("": this computer's).
const onMachine = (): string => (state.f.machine && state.f.machine !== "here" ? state.f.machine : "");
const rootsKey = (): string => JSON.stringify(rootsRequest(onMachine(), state.f.as));
const far = (): { machine?: string } => (onMachine() ? { machine: onMachine() } : {});

/// What is read changed: asked for again, wherever it shows.
function sourcesChanged(): void {
  home.refresh(""); roots.refresh(rootsKey()); lists.reload(); docs.reload();
}

/// While something is being read or removed the tab asks again, once a second.
let polling = 0;
function poll(): void {
  if (polling) return;
  polling = window.setTimeout(() => {
    polling = 0;
    if (!onPage("#/library/sources")) return;
    roots.refresh(rootsKey());
    home.refresh("");
  }, 1000);
}

/// This computer's profiles, as a form's pick.
async function profilesHere(machine: string | null = null): Promise<[string, string][]> {
  let list: any[] = [];
  try { list = (await conn.request({ t: "profile_list" })).profiles ?? []; } catch { /* `default` is always there */ }
  const profiles = profileChoices(list, machine);
  if (!profiles.some(([v]) => v === "default")) profiles.unshift(["default", "default"]);
  return profiles;
}

/// The machine a form acts on, as its pick: only where others are linked.
function machineField(hint: string): Field[] {
  const machines = [...data.machines.keys()].sort();
  if (!machines.length) return [];
  return [{ key: "machine", label: "On", type: "select", options: [["", "This computer"], ...machines.map((m): [string, string] => [m, m])], value: onMachine(), hint }];
}

/// `kb.ingest`: everything `ptyro ingest PATH` takes. The switches start where the computer's
/// settings have them (Knowledge: comments, code, commits), where this device may read them.
async function ingest(): Promise<void> {
  const profiles = await profilesHere();
  const start = conn.scope === "full" ? tiersOf((await host("settings.view", { scope: "user" }).catch(() => null))?.entries) : null;
  const shown = start ?? TIERS;
  form("Read a folder", [
    { key: "path", label: "Folder or file", required: true, placeholder: "~/notes", hint: "A whole path on the computer, or one under ~. It is read now, and looked at again as it changes" },
    { key: "name", label: "Name", placeholder: "the folder's name", hint: "What this list calls it" },
    { key: "project", label: "Project", type: "select", options: [["", "None"], ...localProjects().map(([, slug]): [string, string] => [slug, slug])], value: "", hint: "The project it belongs to" },
    { key: "profile", label: "Seen by", type: "select", options: [["", "Whose the profiles' rules say"], ...profiles], value: "", hint: "Whose agents may find it with recall (you always find it). Left to the rules, one they don't place is held until you place it" },
    { key: "include", label: "Only", placeholder: "docs/**, *.md", hint: "Only files that match: globs, comma separated" },
    { key: "exclude", label: "Not", placeholder: "drafts", hint: "Not the files that match" },
    { key: "comments", label: "Source comments", type: "check", value: shown.comments },
    { key: "code", label: "Source code too (it makes the knowledge base large)", type: "check", value: shown.code },
    { key: "commits", label: "Commit messages", type: "check", value: shown.commits },
    { key: "once", label: "Only now: never look at it again", type: "check", value: false },
    ...machineField("The computer whose folder it is: read there, into its knowledge base"),
  ], "Read it", async (v) => {
    const r = await conn.request(ingestRequest(v, start));
    ui.toast(`${r.root.name}: ${planLine(r.plan)}`);
    // Shown where it was added.
    if (typeof v.machine === "string") state.f.machine = v.machine;
    if (!onPage("#/library/sources")) go("#/library/sources");
    sourcesChanged();
  });
}

/// `kb.account`: everything `ptyro ingest gh:OWNER` takes.
async function account(): Promise<void> {
  const profiles = await profilesHere();
  const start = conn.scope === "full" ? tiersOf((await host("settings.view", { scope: "user" }).catch(() => null))?.entries) : null;
  const shown = start ?? TIERS;
  form("Read a GitHub account", [
    { key: "owner", label: "GitHub account", required: true, placeholder: "acme", hint: "A user or an organization: its repositories are listed with gh, each cloned shallow and read (archived ones and forks aren't)" },
    { key: "only", label: "Repositories", placeholder: "every one", hint: "Only these repositories: names, comma separated (with Not these: these, less those)" },
    { key: "except", label: "Not these", placeholder: "none", hint: "All but these repositories" },
    { key: "all", label: "Every repository: start again from all of them (with Not these: all but those)", type: "check", value: false, hint: "Read again, it forgets the account's Repositories and Not these; off, empty fields keep what it had" },
    { key: "profile", label: "Seen by", type: "select", options: [["", "Whose the profiles' rules say"], ...profiles], value: "", hint: "Whose agents may find it with recall, and whose gh login lists and clones it (you always find it). Left to the rules, each repository goes by its owner, and one they don't place is held until you place it" },
    { key: "include", label: "Files", placeholder: "every file", hint: "Only files that match, in every repository: globs like docs/** or *.md, comma separated" },
    { key: "exclude", label: "Not files", placeholder: "none", hint: "Not the files that match: globs, comma separated" },
    { key: "comments", label: "Source comments", type: "check", value: shown.comments },
    { key: "code", label: "Source code too (it makes the knowledge base large)", type: "check", value: shown.code },
    { key: "commits", label: "Each repository's commit messages", type: "check", value: shown.commits },
    { key: "once", label: "Only now: list and read it once, never again", type: "check", value: false },
    ...machineField("The computer whose gh lists and clones it, into its knowledge base"),
  ], "Read it", async (v) => {
    const r = await conn.request(accountRequest(v, start));
    ui.toast(`${r.root.name}: ${planLine(r.plan)}`);
    if (typeof v.machine === "string") state.f.machine = v.machine;
    if (!onPage("#/library/sources")) go("#/library/sources");
    sourcesChanged();
  });
}

/// `project.clone`: everything `ptyro project clone` takes, the folder and the pin the computer
/// would choose shown. `repo`: the one to clone, when it is known; `workspace`: the one the
/// Projects page shows, which it joins unless another is picked.
export async function cloneRepo(repo = "", workspace = ""): Promise<void> {
  const plan = await conn.request(cloneRequest({ repo }, true)).catch(() => null) as { into?: string; pin?: string | null } | null;
  let list: any[] = [];
  try { list = (await conn.request({ t: "profile_list" })).profiles ?? []; } catch { /* none: the default */ }
  const profiles: [string, string][] = [[NO_PIN, "None (cloned as the default profile, unpinned)"], ...profileChoices(list, null).filter(([v]) => v)];
  const wss = [...data.workspaces.values()].filter((w) => !(w as { machine?: string | null }).machine).map((w) => w.name);
  if (!wss.includes("main")) wss.unshift("main");
  const ws = wss.includes(workspace) ? workspace : "main";
  form("Clone a repository", [
    { key: "repo", label: "Repository", required: true, placeholder: "owner/repo", value: repo, hint: "owner/repo (cloned with gh, signed in as the profile) or any git URL" },
    { key: "into", label: "Into", placeholder: plan?.into ?? "the folder that holds most of your projects", value: "", hint: `The folder it goes in, in a folder of its own name (empty: ${plan?.into ?? "Settings → projects.clone_into"})` },
    { key: "workspace", label: "Workspace", type: "select", options: wss.map((n): [string, string] => [n, n]), value: ws, hint: "The workspace the project joins" },
    { key: "pin", label: "Profile", type: "select", options: profiles, value: plan?.pin ?? NO_PIN, hint: "The profile it is pinned to: whose gh login and git identity clone it" },
  ], "Clone it", async (v) => {
    ui.toast(`Cloning ${String(v.repo)}…`);
    const r = await conn.request(cloneRequest(v));
    for (const n of r.notes ?? []) ui.toast(n);
    sourcesChanged();
    go(`#/proj/${enc(r.info.id)}`);
  });
}

/// `kb.backfill`: everything `ptyro ingest --history` takes; counted first, then asked.
async function backfill(): Promise<void> {
  const profiles = await profilesHere();
  form("Agents' history", [
    { key: "agent", label: "Whose", type: "select", options: [["", "Every agent's"], ["claude", "Claude Code's"], ["codex", "Codex's"], ["agy", "Antigravity's"]], value: "", hint: "Every conversation in the agents' own folders that isn't kept yet" },
    { key: "profile", label: "Profile", type: "select", options: [["", "Every profile's folders"], ...profiles], value: "" },
    { key: "since", label: "Since", type: "select", options: [["", "Everything not too old to keep"], ...HISTORY_SINCE], value: "", hint: "Only conversations written to since then" },
    { key: "dry", label: "Only count: read nothing", type: "check", value: false },
    ...machineField("The computer whose agents' folders are read"),
  ], "Count them", async (v) => {
    const p = (await conn.request(historyRequest(v, Date.now(), true))).plan;
    const text = historyText(p);
    if (v.dry === true || !p.new) { ui.toast(text); return; }
    confirm("Read your agents' history?", `${text}. They are read in the background, behind everything else.`, "Read them", async () => {
      if (await ask(historyRequest(v, Date.now(), false), `Reading ${plural(p.new, "conversation")}`)) sourcesChanged();
    }, false);
  });
}

/// `kb.remove`: the daemon says what goes, and is asked again with a yes.
async function removeRoot(root: Root): Promise<void> {
  const req = { t: "kb_remove", root: root.id, ...far() };
  try {
    await conn.request({ ...req, confirmed: false });
  } catch (e) {
    if ((e as { code?: string }).code !== "needs_confirmation") { ui.fail(errText(e)); return; }
    const q = question(errText(e));
    confirm(q?.[0] ?? `Stop reading ${root.name}?`, q?.[1] ?? errText(e), "Stop reading it", async () => {
      if (await ask({ ...req, confirmed: true }, `${root.name} is no longer read`)) sourcesChanged();
    });
  }
}

/// `kb.place`: whose agents see a root (a profile, `all`, or the rules again); for a held one,
/// also every held root of its owner at once.
async function placeRoot(root: Root, owner: Root[] = []): Promise<void> {
  if (root.profile) { ui.toast(`${root.name} is ${root.kind === "project" ? "pinned to" : "read for"} profile ${root.profile}: that says whose it is`); return; }
  // The profiles of the computer the root is on, by their names there.
  const profiles = await profilesHere(onMachine() || null);
  const place = async (roots: Root[], p: string): Promise<void> => {
    let said = "";
    for (const r of roots) {
      const done = await ask<{ root: Root }>(placeRequest(r.id, p, onMachine()));
      if (!done) return;
      said = roots.length > 1 ? `${roots.length} placed: ${rootSeen(done.root)}` : `${done.root.name}: ${rootSeen(done.root)}`;
    }
    ui.toast(said);
    sourcesChanged();
  };
  const all: [string, string][] = [...profiles, ["all", "Every profile's agents"]];
  const o = root.options?.facts?.owner ?? "";
  menu(`Whose agents see ${root.name}?`, [
    ...all.map(([p, label]) => ({ label: p === "all" ? label : `Profile ${label}`, hint: p === "all" ? "" : "only its agents find it", run: () => place([root], p) })),
    { label: "The profiles' rules", hint: "held while none of them, or several, take it", run: () => place([root], "auto") },
    ...(owner.length > 1 ? all.map(([p, label]) => ({ label: `${p === "all" ? label : `Profile ${label}`}: all ${owner.length} of ${o}`, hint: "every held one of this owner at once", run: () => place(owner, p) })) : []),
  ]);
}

/// `kb.confirm`: what a read kept for you to confirm is removed.
async function confirmRemoval(root: Root): Promise<void> {
  const n = rootWaiting(root);
  confirm(`Remove ${n} file${n === 1 ? "" : "s"} of ${root.name}?`, `They went from ${root.path} at once, so they were kept until you say. What was kept of them goes; your files aren't touched.`, "Remove them", async () => {
    if (await ask(confirmRequest(root.id, onMachine()), `${root.name}: removing what went`)) sourcesChanged();
  });
}

/// `kb.sync`, of the roots: one of them, or (none named) every one and the notes folder.
async function lookAgain(root?: Root): Promise<void> {
  const r = await ask<{ notes: number; changed: number; removed: number; roots: number }>({ t: "kb_sync", ...(root ? { roots: [root.id] } : {}), ...far() });
  if (!r) return;
  ui.toast(root ? `Looking at ${root.name} again` : `Looking at ${r.roots === 1 ? "1 project or folder" : `${r.roots} projects and folders`} again; ${plural(r.notes, "note")} in the folder: ${r.changed} read again, ${r.removed} gone`);
  sourcesChanged();
}

/// Whether agent sessions are kept as they happen (`kb.sessions`), in your config.
async function keepSessions(on: boolean): Promise<void> {
  try {
    await host("settings.apply", { scope: "user", change: { t: "set", key: "kb.sessions", value: String(on) } });
    ui.toast(on ? "Agent sessions are kept from here on" : "Agent sessions are no longer kept (what was kept stays)");
    home.refresh("");
  } catch (e) { ui.toast(errText(e)); }
}

/// What is kept of your shells (`kb.shell`), in your config. The switch that stores what
/// commands print asks first, and says what that is.
function keepShells(w: ShellSwitch): void {
  const set = async (): Promise<void> => {
    try {
      await host("settings.apply", { scope: "user", change: { t: "set", key: "kb.shell", value: w.to } });
      ui.toast(w.said);
      home.refresh("");
    } catch (e) { ui.toast(errText(e)); }
  };
  if (w.ask) confirm(w.ask[0], w.ask[1], w.ask[2], set); else void set();
}

/// A root, in full: what it is, where, how it stands, what is read of it; and what to do.
function showRoot(x: Root, owner: Root[] = []): void {
  const repo = repoOf(x), g = x.options?.github;
  const kind = repo ? "A repository of a GitHub account, cloned shallow and read" : x.kind === "account" ? "A GitHub account: each of its repositories, cloned and read" : x.kind === "project" ? "A project: read for as long as ptyro has it" : x.kind === "file" ? "A file you gave" : "A folder you gave";
  const s = sheet(x.name, [facts([
    ["It is", kind],
    ["Takes", g && !repo ? accountTakes(g) : null],
    ["Listed", g && !repo && g.listed_ms ? new Date(g.listed_ms).toLocaleString() : null],
    ["On GitHub", repo ? g?.url ?? null : null],
    ["Cloned", repo && g?.branch && g.cloned ? `${g.branch} at ${g.cloned.slice(0, 10)}` : null],
    ["At", x.path],
    ["State", rootState(x, ago)],
    ["Holds", rootHolds(x)],
    ["Project", x.project_name ?? null],
    ["Seen by", rootSeen(x)],
    ["Owner", x.options?.facts?.owner ?? null],
    ["Reads", rootReads(x) || "what your settings say (Knowledge: comments, code, commits)"],
    ["Last read", x.synced_ms ? new Date(x.synced_ms).toLocaleString() : null],
    [rootBad(x) ? "What went wrong" : "It says", x.error ?? null],
  ])], [
    x.kind !== "project" && can("full") ? h("button", { class: "deny", title: tip("kb.remove"), onclick: () => { s.close(); void removeRoot(x); } }, repo ? "Leave it out…" : "Stop reading it…") : null,
    repo && can("full") && !onMachine() ? h("button", { title: tip("project.clone"), onclick: () => { s.close(); void cloneRepo(repo); } }, "Clone as a project…") : null,
    rootWaiting(x) && can("full") ? h("button", { class: "deny", title: tip("kb.confirm"), onclick: () => { s.close(); void confirmRemoval(x); } }, `Remove the ${rootWaiting(x)} that went…`) : null,
    !x.profile && x.kind !== "account" && can("full") ? h("button", { class: rootHeld(x) ? "primary" : "", title: tip("kb.place"), onclick: () => { s.close(); void placeRoot(x, owner); } }, rootHeld(x) ? "Place it…" : "Whose it is…") : null,
    can("control") ? h("button", { class: "primary", title: tip("kb.sync"), onclick: () => { s.close(); void lookAgain(x); } }, "Look at it again") : null,
  ]);
}

function sourcesView(): HTMLElement {
  syncLens();
  const wait = pending(home, "");
  const s = home.get("");
  let body: Child[];
  if (wait || !s) body = [wait];
  else {
    const f = state.f;
    const key = rootsKey();
    const waitList = pending(roots, key);
    const list = roots.get(key);
    if (list?.some(rootBusy) || s.queued) poll();
    const machines = [...data.machines.keys()].sort();
    const shells = shellsKept(s.shell);
    const one = (x: Root, owner: Root[] = []): HTMLElement => row(h("span", {}, repoOf(x) ? "↳ " : null, badge(repoOf(x) ? "repo" : x.kind), " ", x.name, h("small", { class: rootBad(x) ? "err" : rootHeld(x) || rootWaiting(x) ? "warn" : "" }, ` ${rootState(x, ago)}`)),
      h("span", {}, about(rootHolds(x), (x.seen_by ?? x.profile) && (x.seen_by ?? x.profile) !== "all" ? `profile ${x.seen_by ?? x.profile}` : null, x.path), x.error ? h("span", { class: rootBad(x) ? "kb-root-err err" : "kb-root-err" }, x.error) : null),
      null, { onclick: () => showRoot(x, owner), cls: "wrap" });
    // "Place them": what no profile's rules place, by who owns it, first.
    const groups = list ? placeGroups(list) : { held: [], rest: [] };
    const heldCount = groups.held.reduce((n, [, rs]) => n + rs.length, 0);
    const placeThem: Child[] = heldCount ? [
      h("h3", { class: "kb-place", title: tip("kb.place") }, `Place them: ${heldCount === 1 ? "1 project or folder" : `${heldCount} projects and folders`} held, seen by no agent until you say whose`),
      ...groups.held.flatMap(([o, rs]) => [
        h("p", { class: "sub" }, o || "No remote", o && rs.length > 1 && can("full") ? h("button", { class: "small", title: tip("kb.place"), onclick: () => void placeRoot(rs[0], rs) }, `Place all ${rs.length}…`) : null),
        ...rs.map((x) => one(x, o ? rs : [])),
      ]),
      h("h3", {}, "The rest"),
    ] : [];
    const rows: Child[] = waitList || !list ? [waitList]
      : !list.length ? [h("p", { class: "empty" }, "Nothing is read yet. A project is read when ptyro knows it; a folder or a file when you give it here.")]
      : [...placeThem, ...arrangeRoots(groups.rest).map((x) => one(x))];
    body = offBody(s) ?? [
      tabs("sources"),
      strip(s, null),
      machines.length || onMachine() ? h("div", { class: "kb-filters", title: tip("kb.sources") },
        pick("Machine", onMachine(), "This computer", machines.map((m): [string, string] => [m, m]), (v) => { f.machine = v; })) : null,
      h("p", { class: "sub" }, onMachine() ? `What ${onMachine()} reads into its knowledge base. ` : "What is read: your projects by themselves, and the folders and files you add here. ",
        s.sessions ? "Agent sessions are kept as they happen. " : "Agent sessions are not kept. ",
        can("full") && !onMachine() ? h("button", { class: "small", title: tipOf("settings.set"), onclick: () => void keepSessions(!s.sessions) }, s.sessions ? "Stop keeping them" : "Keep them") : null),
      shells && !onMachine() ? h("p", { class: "sub kb-shells" }, `${shells.says} `,
        ...(can("full") ? shells.switches.map((w) => h("button", { class: "small", title: tipOf("settings.set"), onclick: () => keepShells(w) }, w.label)) : [])) : null,
      bar(can("control") ? h("button", { class: "primary", title: tip("kb.ingest"), onclick: () => void ingest() }, "Read a folder…") : null,
        can("control") ? h("button", { class: "small", title: tip("kb.account"), onclick: () => void account() }, "A GitHub account…") : null,
        can("control") ? h("button", { class: "small", title: tip("kb.sync"), onclick: () => void lookAgain() }, "Look at all again") : null,
        can("control") ? h("button", { class: "small", title: tip("kb.backfill"), onclick: () => void backfill() }, "Agents' history…") : null),
      s.queued && !onMachine() ? h("p", { class: "sub" }, `${s.queued} waiting to be read (agent sessions, and their history)`) : null,
      h("div", { class: "rows", title: tip("kb.sources") }, ...rows),
    ];
  }
  return h("div", {}, ui.header("Library", "#/more"), h("main", { class: "stack library", title: tip("kb.sources") }, ...body));
}

// ── notes ───────────────────────────────────────────────────────────────────────────────────

const localProjects = (): [string, string][] => [...data.projects.values()].filter((p) => !(p as { machine?: string | null }).machine).map((p): [string, string] => [p.id, p.slug]);

/// What changed in the notes is asked for again, wherever it shows.
function notesChanged(): void {
  home.refresh(""); notes.reload(); files.reload(); lists.reload(); docs.reload();
}

/// `kb.note`: everything `ptyro kb note` takes. `project`: the one to start on.
async function newNote(project = ""): Promise<void> {
  let list: any[] = [];
  try { list = (await conn.request({ t: "profile_list" })).profiles ?? []; } catch { /* `default` is always there */ }
  const profiles = profileChoices(list, null);
  if (!profiles.some(([v]) => v === "default")) profiles.unshift(["default", "default"]);
  form("New note", [
    { key: "text", label: "Note", type: "textarea", rows: 6, required: true, placeholder: "We chose X because Y", hint: "A decision and its reason, a fact, a how-to. Markdown" },
    { key: "title", label: "Title", placeholder: "its first line", hint: "Its heading, and what lists call it" },
    { key: "project", label: "About", type: "select", options: [["", "No project (a global note)"], ...localProjects()], value: project, hint: "The project it is about" },
    { key: "profile", label: "Seen by", type: "select", options: [["", "Every profile's agents"], ...profiles], value: "", hint: "Whose agents may find it with recall (you always see every note)" },
    { key: "tags", label: "Tags", placeholder: "db, decision", hint: "Words to find it by" },
  ], "Keep", async (v) => {
    const r = await conn.request(noteRequest(v as { text: string }));
    ui.toast(`Noted: ${titleOf(r.item as Listed)}`);
    notesChanged();
    if (!onPage("#/library/notes")) go("#/library/notes");
    ui.render();
  });
}

async function syncNotes(): Promise<void> {
  const r = await ask<{ notes: number; changed: number; removed: number }>({ t: "kb_sync" });
  if (!r) return;
  ui.toast(`${plural(r.notes, "note")} in the folder: ${r.changed} read again, ${r.removed} gone`);
  notesChanged();
}

function notesView(): HTMLElement {
  syncLens();
  const wait = pending(home, "");
  const s = home.get("");
  let body: Child[];
  if (wait || !s) body = [wait];
  else {
    const f = state.f;
    const key = JSON.stringify(notesRequest(f));
    const waitList = pending(notes, key);
    const list = notes.get(key);
    const rows: Child[] = waitList || !list ? [waitList]
      : !list.length ? [h("p", { class: "empty" }, f.project || f.wrote ? "No note matches these filters." : "No notes yet. Write one here; your agents write them with their remember tool. Every search finds notes first.")]
      : byProject(list).flatMap(([name, group]): Child[] => [h("h3", { class: "day" }, name),
        ...group.map((i) => row(h("span", {}, badge("note"), " ", titleOf(i)), about(wroteBy(i.item), `${ago(when(i.item))} ago`), null, { href: `#/library/note/${enc(i.addr)}` }))]);
    body = offBody(s) ?? [
      tabs("notes"),
      strip(s, null),
      h("div", { class: "kb-filters", title: tip("kb.notes") },
        pick("Project", f.project, "Every project", localProjects(), (v) => { f.project = v; }),
        pick("Wrote", f.wrote, "Anyone wrote", WROTE, (v) => { f.wrote = v; })),
      bar(can("control") ? h("button", { class: "primary", title: tip("kb.note"), onclick: () => void newNote(f.project) }, "New note") : null,
        can("control") ? h("button", { class: "small", title: tip("kb.sync"), onclick: () => void syncNotes() }, "Read the folder again") : null),
      h("div", { class: "rows", title: tip("kb.notes") }, ...rows),
    ];
  }
  return h("div", {}, ui.header("Library", "#/more"), h("main", { class: "stack library", title: tip("kb.notes") }, ...body));
}

/// The note being edited (kept while the page redraws, and while its file is asked for again).
let draft = noDraft();

/// A note, edited in the page: its file as it is (its header too), Save, and ⋯.
function noteView(addr: string): HTMLElement {
  const wait = pending(files, addr);
  const n = files.get(addr);
  if (wait || !n) return h("div", {}, ui.header("Note", "#/library/notes"), h("main", { class: "stack library" }, wait));
  const i = n.item;
  // The file as it is now: a draft with no edits follows it; one with edits is kept, and the
  // page says the file changed under it.
  const now = noteDraft(draft, addr, n);
  draft = now.draft;
  const box = h("textarea", { class: "kb-note", rows: 16, "aria-label": "The note", spellcheck: "false", autocapitalize: "off", title: tip("kb.notes") });
  box.value = draft.text;
  box.readOnly = !can("control");
  box.addEventListener("input", () => { draft.text = box.value; });
  const save = async (): Promise<void> => {
    if (!box.value.trim()) { ui.toast("An empty note is not saved: ⋯ → Delete… removes it"); return; }
    if (now.stale) { ui.toast("This note changed on the computer: choose above which text to keep"); return; }
    draft.text = box.value;
    try {
      await conn.request(saveRequest(i.item.id, draft));
    } catch (e) {
      // Changed on the computer since it was read: nothing was written. Its file is asked for
      // again, and the page then says so, with the draft kept.
      if ((e as { code?: string }).code === "conflict") { ui.toast("Not saved: this note changed on the computer since you opened it"); files.refresh(addr); } else ui.fail(errText(e));
      return;
    }
    ui.toast("Saved");
    draft = noDraft();
    notesChanged();
  };
  const changed = now.stale ? h("div", { class: "banner warn kb-note-changed" },
    h("p", {}, "This note changed on the computer while you were editing it (an editor there, an agent, another page). Nothing is saved over it until you choose."),
    bar(h("button", { class: "small", onclick: () => { draft = noDraft(); ui.render(); } }, "Load it as it is now (drop my changes)"),
      h("button", { class: "small", onclick: () => { draft = keepDraft(draft, n); ui.render(); } }, "Keep mine (Save then writes over it)"))) : null;
  const more = (): void => void menu(titleOf(i), [
    { title: tip("kb.show"), label: "Read it", hint: "As it is kept and found", run: () => open(i.addr) },
    { title: tip("kb.show"), label: "Copy its address", hint: i.addr, run: () => copy(i.addr, "its address") },
    can("full") && { title: tip("kb.forget"), label: "Delete…", danger: true, hint: "Its file is deleted", run: () => forget(i, "#/library/notes") },
  ]);
  return h("div", {},
    ui.header(titleOf(i), "#/library/notes", h("button", { class: "icon", "aria-label": "More", title: tip("kb.notes"), onclick: more }, "⋯")),
    h("main", { class: "stack library", title: tip("kb.notes") },
      h("p", { class: "sub" }, about("note", i.project_name ?? "global", `written by ${wroteBy(i.item)}`, new Date(when(i.item)).toLocaleString(), i.addr)),
      changed,
      box,
      bar(can("control") ? h("button", { class: "primary", title: tip("kb.notes"), onclick: () => void save() }, "Save") : h("span", { class: "sub" }, "read only"),
        h("span", { class: "sub" }, n.path))));
}

/// `kb.history`: the Library with only what was kept of a session or a worktree (`of`), or of
/// a project; `machine`: the linked machine it is on.
export function historyOf(of: Of | null, project = "", machine = ""): void {
  // A row's history is all of it, whichever profile kept it: the row says what.
  [state.f, state.typed, state.lensSet] = [{ ...noFilters(), of, project, machine }, "", true];
  findBox.value = "";
  go(withLens("#/library", ""));
  ui.render();
}

// ── the reader ──────────────────────────────────────────────────────────────────────────────

const inBox = h("input", { class: "search", type: "search", placeholder: "Find in it…", "aria-label": "Find in it", autocomplete: "off", spellcheck: false });
inBox.addEventListener("input", () => {
  // (Looked for in all of it, not only the pieces shown first.)
  [state.find, state.foundAt, state.all, state.scrolled] = [inBox.value.trim(), 0, state.all || !!inBox.value.trim(), ""];
  ui.render();
});

/// What the reader asks for: the piece with its neighbours, an item's start, or all of it.
function docKey(addr: string): string {
  const { item, piece } = split(addr);
  if (state.all) return JSON.stringify({ t: "kb_read", addr: item });
  return JSON.stringify(piece === null ? { t: "kb_read", addr, after: 30 } : { t: "kb_read", addr, before: 3, after: 3 });
}

const copy = (text: string, what: string): void => void navigator.clipboard?.writeText(text).then(() => ui.toast(`Copied ${what}`), () => ui.toast("Couldn't copy"));

/// The session an item happened in (the shell a day's commands ran in): shown, resumed first
/// when it is hibernated.
async function toSession(i: Listed): Promise<void> {
  if (i.item.kind !== "session" && i.item.kind !== "shell") { ui.toast(`A ${i.item.kind} has no session to go to: this is what is kept of it`); return; }
  const gone = (): void => ui.toast(i.item.kind === "shell" ? "The shell those commands ran in is no longer in ptyro: this is what was kept of them"
    : `The session it happened in is no longer in ptyro: this is what was kept of it (its agent may still carry it on by its own id, ${conversation(i.item.uri)})`);
  if (!i.item.session) { gone(); return; }
  try {
    const s = (await conn.request({ t: "get", addr: i.item.session })).info;
    if (s.state?.t === "dormant" && can("control")) await conn.request({ t: "resume", addr: s.id });
    go(`#/s/${enc(s.id)}`);
  } catch (e) {
    if ((e as { code?: string }).code === "not_found") gone(); else ui.fail(errText(e));
  }
}

/// Forget an item: the daemon says what will go, in the words every client uses, and asks.
async function forget(i: Listed, then = "#/library"): Promise<void> {
  const req = { t: "kb_forget", addrs: [forgetAddr(i)], confirmed: false };
  const gone = (r: { items: number; chunks: number }): void => {
    ui.toast(`Forgot ${plural(r.items, "item")} (${plural(r.chunks, "piece")}): deleted for good, and never kept again`);
    notesChanged();
    go(then);
  };
  try {
    gone(await conn.request(req));
  } catch (e) {
    if ((e as { code?: string }).code !== "needs_confirmation") { ui.fail(errText(e)); return; }
    const q = question(errText(e));
    confirm(q?.[0] ?? "Forget 1 item?", q?.[1] ?? "The text is deleted from the knowledge base for good, and nothing of it is kept again. Your files and the agents' own transcripts aren't touched.", "Forget", async () => { const r = await ask({ ...req, confirmed: true }); if (r) gone(r); });
  }
}

/// Who a piece is by, for its label.
const by = (c: Chunk, i: Item): string => (c.kind === "user" ? "you" : c.kind === "assistant" ? i.agent ?? "the agent" : c.kind);

function readerView(addr: string): HTMLElement {
  const key = docKey(addr);
  const wait = pending(docs, key);
  const d = docs.get(key);
  if (wait || !d) return h("div", {}, ui.header("Library", "#/library"), h("main", { class: "stack library" }, wait));
  const i = d.item;
  const { piece } = split(addr);
  const at = d.stale ? null : piece ?? d.at ?? null;
  const hits = found(d.chunks, state.find);
  const shown = hits.length ? hits[state.foundAt % hits.length] : at;
  const words = state.find ? [state.find] : state.lit;
  if (inBox.value.trim() !== state.find && document.activeElement !== inBox) inBox.value = state.find;
  const step = (n: number): void => { [state.foundAt, state.scrolled] = [(state.foundAt + n + hits.length) % hits.length, ""]; ui.render(); };
  const whole = d.chunks.length >= i.item.chunks;
  // From a GitHub account's repository, cloned on this computer: it can be cloned as a project.
  const repo = i.addr.startsWith("k:") ? repoOfUri(i.item.uri, reposDir(home.get("")?.notes)) : null;
  const all = (label: string): HTMLElement => h("button", { class: "small", title: tip("kb.show"), onclick: () => { [state.all, state.scrolled] = [true, ""]; ui.render(); } }, label);
  // The piece asked for (or found) comes into view once it is drawn.
  const mark = `${key} ${shown ?? ""}`;
  if (state.scrolled !== mark) {
    state.scrolled = mark;
    requestAnimationFrame(() => document.querySelector(".kb-piece.at")?.scrollIntoView({ block: "center" }));
  }
  const more = (): void => void menu(titleOf(i), [
    i.item.kind === "session" && { title: tip("kb.show"), label: "Go to its session", hint: "Resumed when it is hibernated", run: () => toSession(i) },
    i.item.kind === "shell" && { title: tip("kb.show"), label: "Go to its shell", hint: "While ptyro still has it", run: () => toSession(i) },
    i.item.kind === "note" && i.addr.startsWith("k:") && { title: tip("kb.notes"), label: "Edit it", hint: "Its file, in the page", run: () => go(`#/library/note/${enc(i.addr)}`) },
    repo && can("full") && { title: tip("project.clone"), label: "Clone its repository…", hint: `${repo}, as a project of yours`, run: () => void cloneRepo(repo) },
    { title: tip("kb.show"), label: "Copy its address", hint: i.addr, run: () => copy(shown === null ? i.addr : `${i.addr}/${shown}`, "its address") },
    { title: tip("kb.show"), label: "Copy its text", hint: whole ? "All of it" : "The pieces shown", run: () => copy(d.chunks.map((c) => (c.kind === "user" ? `› ${c.text}` : c.text)).join("\n\n"), "its text") },
    can("full") && { title: tip("kb.forget"), label: "Forget…", danger: true, hint: "Deleted for good, and never kept again", run: () => forget(i) },
  ]);
  return h("div", {},
    ui.header(titleOf(i), "#/library", h("button", { class: "icon", "aria-label": "More", title: tip("kb.show"), onclick: more }, "⋯")),
    h("main", { class: "stack library reader", title: tip("kb.show") },
      h("p", { class: "sub" }, about(i.item.kind, i.project_name, i.item.kind === "note" ? `written by ${wroteBy(i.item)}` : i.item.agent, new Date(when(i.item)).toLocaleString(), plural(i.item.chunks, "piece"), i.addr), " · read only"),
      bar(inBox,
        hits.length ? h("span", { class: "sub" }, `${(state.foundAt % hits.length) + 1}/${hits.length}`) : state.find ? h("span", { class: "sub" }, "not in it") : null,
        hits.length > 1 ? h("button", { class: "small", "aria-label": "The one before", onclick: () => step(-1) }, "↑") : null,
        hits.length > 1 ? h("button", { class: "small", "aria-label": "The next", onclick: () => step(1) }, "↓") : null,
        i.item.kind === "session" ? h("button", { class: "small", title: tip("kb.show"), onclick: () => void toSession(i) }, "Its session") : null,
        i.item.kind === "shell" ? h("button", { class: "small", title: tip("kb.show"), onclick: () => void toSession(i) }, "Its shell") : null,
        i.item.kind === "note" && i.addr.startsWith("k:") ? h("button", { class: "small", title: tip("kb.notes"), onclick: () => go(`#/library/note/${enc(i.addr)}`) }, "Edit") : null),
      d.stale ? h("p", { class: "sub" }, "It was read again since: that piece is gone, so here it is from its start.") : null,
      !whole && (d.chunks[0]?.idx ?? 0) > 0 ? all("Earlier: all of it") : null,
      ...d.chunks.map((c) => h("div", { class: `kb-piece k-${c.kind}${c.idx === shown ? " at" : ""}` },
        h("small", {}, about(by(c, i.item), c.heading, `${i.addr}/${c.idx}`)),
        h("pre", { class: "block" }, ...marks(lit(c.text, words))))),
      !whole ? all(`All of it (${plural(i.item.chunks, "piece")})`) : null));
}

// What is kept changed (a turn was read, something was forgotten or expired), or the switch
// did: what is shown is asked for again.
conn.listeners.add((msg: any) => {
  if (msg.t !== "event" || !location.hash.startsWith("#/library")) return;
  // (A pass over a root: the Sources tab shows how far it is.)
  if (msg.event.t === "kb_progress" && onPage("#/library/sources")) { roots.refresh(rootsKey()); return; }
  if (msg.event.t !== "kb_updated" && msg.event.t !== "config_reloaded") return;
  home.refresh("");
  if (onPage("#/library/sources")) roots.refresh(rootsKey());
  lists.refresh(listKey());
  const m = /^#\/library\/k\/(.+)$/.exec(location.hash);
  if (m) docs.refresh(docKey(safeDecode(m[1])));
  if (onPage("#/library/notes")) notes.refresh(JSON.stringify(notesRequest(state.f)));
  // A note open in the editor: its file is asked for again (the page follows it, or says it
  // changed under what was typed).
  const note = /^#\/library\/note\/(.+)$/.exec(location.hash);
  if (note) files.refresh(safeDecode(note[1]));
});

views.set("library", (rest) => (rest.startsWith("k/") ? readerView(safeDecode(rest.slice(2)))
  : rest.startsWith("note/") ? noteView(safeDecode(rest.slice(5)))
  : rest === "notes" ? notesView()
  : rest === "sources" ? sourcesView() : listView()));
