// The Library's logic with no DOM in it (web/test/library.mjs runs it): what the list asks the
// daemon for, the days of the history, the words a hit matched and where they are in a text,
// an address's parts, the daemon's question before it forgets, the notes (what their list
// asks, how they are grouped, what a new one sends), and the sources: what is read, how each
// root stands, what the ingest form and the agents' history ask, and what is kept of shells.

import { indexed } from "./color.js";

/// A search starts at this many characters (a shorter prefix matches everything), as the TUI's
/// Library does; fewer is the history.
export const MIN_QUERY = 3;
/// How many items of the history one ask brings ("Older…" brings the next).
export const PAGE = 50;

/// `kind:`'s words, and the kind of item each is kept as.
export const KINDS: Record<string, string> = {
  session: "session", note: "note", doc: "file", comment: "file", code: "file", path: "file", commit: "commit", command: "shell",
};
/// How far back `since` may look: what the pick offers.
export const SINCE: [string, string][] = [["1d", "The last day"], ["7d", "The last week"], ["30d", "The last 30 days"], ["90d", "The last 90 days"], ["365d", "The last year"]];

/// A row's history: only what was kept of this session or worktree.
export interface Of { t: "session" | "worktree"; id: string; name: string }
/// The search box and the filters. `machine`: "" every machine, "here" this computer, else a
/// linked machine's name. `wrote`: "" anyone, "you", or "agent". `as`: the lens (SPEC §25.10),
/// the profile whose agents' view is shown; "" everything, every profile's.
export interface Filters { query: string; kind: string; project: string; since: string; wrote: string; machine: string; of: Of | null; as: string }

export const noFilters = (): Filters => ({ query: "", kind: "", project: "", since: "", wrote: "", machine: "", of: null, as: "" });

// ── the lens (SPEC §25.10, KB6.1) ───────────────────────────────────────────────────────────

/// The lens as a request carries it: none for everything.
const lens = (as: string): { profile?: string } => (as ? { profile: as } : {});

/// The lens an address names (`#/library?as=work`, `as=all` for everything): the profile, ""
/// for everything, or null when it names none (the Library then opens on where you are).
export function lensOf(hash: string): string | null {
  const m = /[?&]as=([^&]*)/.exec(hash);
  if (!m) return null;
  let v = m[1];
  try { v = decodeURIComponent(v); } catch { /* as typed */ }
  return v === "all" ? "" : v;
}

/// An address with its lens: `#/library/notes?as=work`, `?as=all` for everything.
export const withLens = (hash: string, as: string): string => `${hash.replace(/\?.*$/, "")}?as=${as ? encodeURIComponent(as) : "all"}`;

/// The strip's profiles in order: where you are first, then the others as they are defined,
/// then any profile only the knowledge base still names. (Everything comes after them.)
export function lensTabs(here: string, defined: string[], held: (string | null | undefined)[]): string[] {
  const out: string[] = here ? [here] : [];
  // (Held roots' items carry "(held)", which is no profile: no tab of its own.)
  for (const p of [...defined, ...held]) if (p && p !== "(held)" && !out.includes(p)) out.push(p);
  return out;
}

/// One profile's count, as a search's `by_profile` or the status's `profiles` gives it.
export interface ProfileCount { profile?: string | null; items: number; today?: number }

/// What `as`'s lens holds of `counts`: its own and those of no profile; "" (everything): all.
export const seenBy = (counts: ProfileCount[], as: string): number =>
  counts.filter((c) => !as || !c.profile || c.profile === as).reduce((n, c) => n + c.items, 0);

/// A profile's own items of the last 24 hours, from the status.
export const todayOf = (counts: ProfileCount[] | undefined, profile: string): number =>
  counts?.find((c) => c.profile === profile)?.today ?? 0;

/// A profile's colour (`#rrggbb`, a 256-colour number, or a name) as CSS; "" when it has none.
export function profileCss(color: string | null | undefined): string {
  const c = (color ?? "").trim();
  if (!c || c === "default") return "";
  if (/^\d{1,3}$/.test(c)) return indexed(Number(c));
  if (/^#[0-9a-fA-F]{6}$/.test(c) || /^[a-z]+$/i.test(c)) return c.toLowerCase();
  return "";
}

/// Whose an item is, as a row in everything says it.
export const whose = (profile: string | null | undefined): string => (profile ? `@${profile}` : "@every profile");

/// Who wrote it, as the pick offers it.
export const WROTE: [string, string][] = [["you", "You"], ["agent", "Your agents"]];
/// `wrote`'s word as the writer a request names.
const writer = (wrote: string): { writer?: string } => (wrote ? { writer: wrote === "you" ? "user" : "agent" } : {});

/// The query is one to search for (else the list is the history).
export const searching = (q: string): boolean => [...q.trim()].length >= MIN_QUERY;

/// How many hits a search lists: a tab of the strip counts up to this many, then says `+`.
export const LIST = 30;

/// A tab's count as the strip says it: `30+` for a full list.
export const countLabel = (n: number): string => (n >= LIST ? `${LIST}+` : String(n));

/// What the list asks the daemon for: the search, or (nothing typed) the history, under the
/// filters; `before` is the next page of the history.
export function request(f: Filters, now: number, before?: number): Record<string, unknown> {
  const project = f.project || null;
  if (searching(f.query)) {
    const query = f.query.trim() + (f.since ? ` since:${f.since}` : "") + (f.wrote ? ` wrote:${f.wrote}` : "");
    // A search asks every linked machine that is up too, unless one is picked. Within a row's
    // history it asks for that session's or worktree's alone (the computer filters: what is
    // found is the row's, however much else holds the words).
    // Each tab of the lens's strip says how many hits its list would show: this computer's
    // own, so not while another machine alone is searched.
    const counted = !f.machine || f.machine === "here";
    return { t: "kb_search", query, project, kinds: f.kind ? [f.kind] : [], limit: LIST, machines: !f.machine, ...(f.machine ? { machine: f.machine } : {}), ...(f.of ? { [f.of.t]: f.of.id } : {}), ...lens(f.as), by_profile: counted };
  }
  const far = f.machine && f.machine !== "here" ? { machine: f.machine } : {};
  return {
    t: "kb_recent", kinds: f.kind ? [KINDS[f.kind]] : [], project, limit: PAGE,
    ...(f.of ? { [f.of.t]: f.of.id } : {}),
    ...(f.since ? { since_ms: now - parseInt(f.since, 10) * 86_400_000 } : {}),
    ...(before ? { before_ms: before } : {}),
    ...far,
    ...writer(f.wrote),
    ...lens(f.as),
  };
}

// ── notes (SPEC §25.6.4) ────────────────────────────────────────────────────────────────────

/// What the notes' list asks: all of them, or a project's, or one writer's.
export function notesRequest(f: { project: string; wrote: string; as?: string }): Record<string, unknown> {
  return { t: "kb_notes", ...(f.project ? { project: f.project } : {}), ...writer(f.wrote), ...lens(f.as ?? "") };
}

/// The notes under what they are about: the ones about no project first, then each project's by
/// its name; within one, as they came (newest first).
export function byProject<T extends { project_name?: string | null }>(items: T[]): [string, T[]][] {
  const groups = new Map<string, T[]>();
  for (const i of items) {
    const name = i.project_name ?? "";
    groups.set(name, [...(groups.get(name) ?? []), i]);
  }
  return [...groups.entries()].sort(([a], [b]) => (a < b ? -1 : a > b ? 1 : 0)).map(([name, list]): [string, T[]] => [name || "Global (about no project)", list]);
}

/// Tags as they are typed: `db, decision` or `#db #decision`.
export const tagsOf = (text: string): string[] => text.split(/[,\s]+/).map((t) => t.replace(/^#/, "")).filter(Boolean);

/// A new note, from the form's values: its text, and only what was filled in.
export function noteRequest(v: { text: string; title?: string; project?: string; profile?: string; tags?: string }): Record<string, unknown> {
  const tags = tagsOf(v.tags ?? "");
  return { t: "kb_note", text: v.text, ...(v.title ? { title: v.title } : {}), ...(v.project ? { project: v.project } : {}), ...(v.profile ? { profile: v.profile } : {}), ...(tags.length ? { tags } : {}) };
}

/// A note being edited in the page: the note it is of, what the box holds, and the file it
/// was started from (its text, and the version the computer knows that text by).
export interface NoteDraft { of: string; text: string; base: string; from: string }
export const noDraft = (): NoteDraft => ({ of: "", text: "", base: "", from: "" });

/// The draft for the note at `addr`, now that its file is `file`. A draft of another note
/// starts over from the file. The same note's file changed on the computer since the draft
/// was started (an editor there, another page): a draft with nothing typed in it follows the
/// file; one with edits is kept, and `stale` says the file moved under it (saving would
/// write over what changed, so the computer refuses until the reader chooses).
export function noteDraft(d: NoteDraft, addr: string, file: { text: string; version?: string }): { draft: NoteDraft; stale: boolean } {
  const fresh = { of: addr, text: file.text, base: file.version ?? "", from: file.text };
  if (d.of !== addr) return { draft: fresh, stale: false };
  if (file.text === d.from) return { draft: d, stale: false };
  return d.text === d.from ? { draft: fresh, stale: false } : { draft: d, stale: true };
}

/// The draft once the reader chose to keep it over the file as it is now: saved from that
/// file's version, knowingly over it.
export const keepDraft = (d: NoteDraft, file: { text: string; version?: string }): NoteDraft => ({ ...d, base: file.version ?? "", from: file.text });

/// `kb_note` for a note written again: the whole file, and the version it was read as (none
/// from a computer that says none: it writes as it always did).
export const saveRequest = (id: string, d: NoteDraft): Record<string, unknown> => ({ t: "kb_note", addr: id, text: d.text, ...(d.base ? { base: d.base } : {}) });

/// Who wrote an item, in a word: `you`, or the agent.
export const wroteBy = (i: { writer?: string | null; agent?: string | null }): string => (i.writer === "user" ? "you" : i.agent ?? i.writer ?? "");

/// The kinds the kind filter offers: sessions, and whatever else is kept.
export function kindsOffered(held: { kind: string; items: number }[]): string[] {
  const kept = new Set(held.filter((k) => k.items > 0).map((k) => k.kind));
  return Object.keys(KINDS).filter((k) => k === "session" || kept.has(KINDS[k]));
}

/// When an item happened: its end, else its start, else when it was kept.
export const when = (i: { ended_ms?: number | null; started_ms?: number | null; ingested_ms?: number | null }): number => i.ended_ms ?? i.started_ms ?? i.ingested_ms ?? 0;

const pad = (n: number): string => String(n).padStart(2, "0");
/// The day an item is listed under, in this device's time: `Today`, `Yesterday`, else
/// `Tue 2026-11-17`.
export function day(ms: number, now: number): string {
  const d = new Date(ms), n = new Date(now);
  const midnight = (x: Date): number => new Date(x.getFullYear(), x.getMonth(), x.getDate()).getTime();
  const days = Math.round((midnight(n) - midnight(d)) / 86_400_000);
  if (days === 0) return "Today";
  if (days === 1) return "Yesterday";
  return `${["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][d.getDay()]} ${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
}
/// `14:05`, in this device's time.
export const clock = (ms: number): string => { const d = new Date(ms); return `${pad(d.getHours())}:${pad(d.getMinutes())}`; };

/// A piece of text, and whether it is a match.
export interface Part { text: string; on: boolean }

/// A snippet as the daemon sends it (each match between the control characters 2 and 3), in
/// parts.
export function snippetParts(snippet: string): Part[] {
  const out: Part[] = [];
  let on = false;
  for (const text of snippet.replace(/\n/g, " ").split(/[\u0002\u0003]/)) {
    if (text) out.push({ text, on });
    on = !on;
  }
  return out;
}

/// The words a snippet marks as matched, lowercased, each once.
export function matched(snippet: string): string[] {
  const out: string[] = [];
  for (const p of snippetParts(snippet)) {
    const w = p.text.trim().toLowerCase();
    if (p.on && w && !out.includes(w)) out.push(w);
  }
  return out;
}

/// `text` in parts, every one of `words` in it a match (whatever its case).
export function lit(text: string, words: string[]): Part[] {
  const ws = words.map((w) => w.toLowerCase()).filter(Boolean);
  const low = text.toLowerCase();
  // (Lowercasing may change a character's length: then the text is shown plain.)
  if (!ws.length || low.length !== text.length) return text ? [{ text, on: false }] : [];
  const out: Part[] = [];
  let from = 0;
  while (from < text.length) {
    let at = -1, len = 0;
    for (const w of ws) {
      const i = low.indexOf(w, from);
      if (i >= 0 && (at < 0 || i < at)) { at = i; len = w.length; }
    }
    if (at < 0) break;
    if (at > from) out.push({ text: text.slice(from, at), on: false });
    out.push({ text: text.slice(at, at + len), on: true });
    from = at + len;
  }
  if (from < text.length) out.push({ text: text.slice(from), on: false });
  return out;
}

/// An address in parts: `laptop2:k:7f3k/12` is the item `laptop2:k:7f3k` and its piece 12; an
/// item's own address has no piece.
export function split(addr: string): { item: string; piece: number | null } {
  const i = addr.lastIndexOf("/");
  const n = i >= 0 ? Number(addr.slice(i + 1)) : NaN;
  return i >= 0 && Number.isInteger(n) ? { item: addr.slice(0, i), piece: n } : { item: addr, piece: null };
}

/// What `KbForget` takes for a listed item: its id here (exact, whatever is kept meanwhile); a
/// linked machine's by its address there (ids are each machine's own).
export const forgetAddr = (i: { addr: string; item: { id: string } }): string => (i.addr.startsWith("k:") ? i.item.id : i.addr);

/// The daemon's question before it forgets (`Forget 1 item: session “x”? The text is deleted…`)
/// as a dialog's title and what it says (which has no question in it, so a title that has one
/// stays whole); `null` when it isn't one.
export function question(message: string): [string, string] | null {
  const i = message.lastIndexOf("? ");
  return i > 0 ? [message.slice(0, i + 1), message.slice(i + 2)] : null;
}

/// The pieces that hold `text` (whatever its case), by their index in the item.
export function found(chunks: { idx: number; text: string; heading?: string | null }[], text: string): number[] {
  const t = text.trim().toLowerCase();
  return t ? chunks.filter((c) => c.text.toLowerCase().includes(t) || (c.heading ?? "").toLowerCase().includes(t)).map((c) => c.idx) : [];
}

/// The conversation an agent session's item is of, by the agent's own id (the end of its URI).
export const conversation = (uri: string): string => uri.slice(uri.lastIndexOf("/") + 1);

export const plural = (n: number, word: string): string => `${n} ${word}${n === 1 ? "" : "s"}`;
export const bytes = (n: number): string => (n >= 1 << 20 ? `${(n / (1 << 20)).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1024))} KB`);

// ── sources (SPEC §25.6.3, §25.10) ──────────────────────────────────────────────────────────

/// A root as `kb_roots` lists it: a project, or a folder or file given to be read.
export interface Root {
  id: string; name: string; kind: string; path: string; state: string; error?: string | null;
  project_name?: string | null; profile?: string | null; added_ms?: number | null; synced_ms?: number | null;
  options?: {
    include?: string[]; exclude?: string[]; comments?: boolean | null; code?: boolean | null; commits?: boolean | null; once?: boolean;
    github?: RootGithub | null;
    /// Whose agents see it, as you placed it (KB6.5): a profile, or `all`.
    place?: string | null;
    /// What the reads found: why it is held, who owns its remote, what waits to be removed.
    facts?: { held?: string | null; owner?: string | null; waiting?: number; off_branch?: [string, string] | null; branch_read_ms?: number | null };
  };
  files: number; commits: number; chunks: number; progress?: [number, number] | null; removing?: boolean;
  /// Whose agents see what it holds: a profile, `all`, or none while it is held.
  seen_by?: string | null;
}

/// A GitHub account's root, or one of its repositories' (SPEC §25.6.6).
export interface RootGithub { owner: string; repo?: string | null; only?: string[]; except?: string[]; listed_ms?: number | null; url?: string | null; branch?: string | null; cloned?: string | null; failure?: string | null }

/// The repository a root is a clone of (`acme/app`): a GitHub account's repository.
export const repoOf = (r: Root): string | null => {
  const g = r.options?.github;
  return g?.repo ? `${g.owner}/${g.repo}` : null;
};

/// The repository (`owner/repo`) whose clone holds the file at `uri`: an account's clones are
/// in ptyro's data folder, `kb/repos/<owner>/<repo>/…`.
export function repoOfUri(uri: string, repos: string | null): string | null {
  if (!repos || !uri.startsWith("file://")) return null;
  const at = `file://${repos.replace(/\/+$/, "")}/`;
  if (!uri.startsWith(at)) return null;
  const [owner, repo, ...rest] = uri.slice(at.length).split("/");
  return owner && repo && !repo.startsWith(".") && rest.length ? `${owner}/${repo}` : null;
}

/// Where the knowledge base clones a GitHub account's repositories: `<data>/kb/repos`, beside
/// the notes folder its status names (`<data>/kb/notes`).
export function reposDir(notes: string | null | undefined): string | null {
  if (!notes) return null;
  const at = notes.replace(/\/+$/, "").lastIndexOf("/");
  return at > 0 ? `${notes.slice(0, at)}/repos` : null;
}

/// The roots as Sources lists them: each GitHub account's repositories under it, the rest as
/// the computer gave them.
export function arrangeRoots(roots: Root[]): Root[] {
  const owner = (r: Root): string | null => r.options?.github?.owner.toLowerCase() ?? null;
  const repos = roots.filter((r) => r.kind !== "account" && repoOf(r));
  const out: Root[] = [];
  for (const r of roots.filter((r) => !repos.includes(r))) {
    out.push(r);
    if (r.kind === "account") out.push(...repos.filter((x) => owner(x) === owner(r)));
  }
  return [...out, ...repos.filter((r) => !out.includes(r))];
}

/// What an account takes, in words.
export function accountTakes(g: RootGithub): string {
  const only = g.only ?? [], except = g.except ?? [];
  if (only.length && except.length) return `Only ${only.join(", ")}, not ${except.join(", ")}`;
  if (only.length) return `Only ${only.join(", ")}`;
  if (except.length) return `All but ${except.join(", ")}`;
  return "Every repository (not archived ones or forks)";
}

/// `kb_ingest` of a GitHub account, from the form's values: what `ptyro ingest gh:OWNER` takes.
/// `Error`: what is wrong with the owner.
export function accountRequest(v: Record<string, unknown>, start: Tiers | null = null): object {
  const text = (k: string): string => (typeof v[k] === "string" ? (v[k] as string).trim() : "");
  const owner = text("owner").replace(/^gh:/, "").replace(/^@/, "");
  if (!/^[A-Za-z0-9-]+$/.test(owner)) throw new Error(`"${owner}" isn't a GitHub account's name (like acme)`);
  const list = (k: string): string[] => text(k).split(",").map((g) => g.trim()).filter(Boolean);
  const machine = far(text("machine"));
  const known = machine.machine ? null : start;
  const github: Record<string, unknown> = { owner, only: list("only"), except: list("except") };
  if (v.all === true) github.all = true;
  const options: Record<string, unknown> = { github };
  if (list("include").length) options.include = list("include");
  if (list("exclude").length) options.exclude = list("exclude");
  for (const k of ["comments", "code", "commits"] as const) {
    if (typeof v[k] === "boolean" && v[k] !== known?.[k]) options[k] = v[k];
  }
  if (v.once === true) options.once = true;
  const spec: Record<string, unknown> = { path: `gh:${owner}`, options };
  if (text("profile")) spec.profile = text("profile");
  return { t: "kb_ingest", spec, ...machine };
}

/// `project_clone`, from the form's values: what `ptyro project clone` takes. `plan`: only
/// where it would go.
export function cloneRequest(v: Record<string, unknown>, plan = false): object {
  const text = (k: string): string | null => (typeof v[k] === "string" && (v[k] as string).trim() ? (v[k] as string).trim() : null);
  const pin = text("pin");
  const req: Record<string, unknown> = { t: "project_clone", repo: text("repo") ?? "", into: text("into"), workspace: text("workspace"), pin: pin === NO_PIN ? null : pin, plan };
  if (pin === NO_PIN) req.no_pin = true;
  return req;
}

/// The clone form's "None": cloned without a pin (`no_pin`, 1.69), whatever the computer would
/// pin it to. (No profile is called this.)
export const NO_PIN = "\u0000none";
/// Why a root is held, seen by no agent (KB6.5): `""` when it isn't.
export const rootHeld = (r: Root): string => r.options?.facts?.held ?? "";

/// How many of its items a read kept for you to confirm their removal (KB6.7).
export const rootWaiting = (r: Root): number => r.options?.facts?.waiting ?? 0;

/// Whose agents see what a root holds, in words.
export function rootSeen(r: Root): string {
  const held = rootHeld(r);
  if (held) return `no agent: held, ${held}`;
  // (A daemon from before KB6 says no `seen_by`: the root's own profile, else every one.)
  const p = r.seen_by ?? r.profile;
  if (!p || p === "all") return "every profile's agents";
  return `profile ${p}'s agents`;
}

/// The Sources list as it is shown: the held roots first, by who owns their remote ("Place
/// them"), then the rest as the computer lists them.
export function placeGroups(roots: Root[]): { held: [string, Root[]][]; rest: Root[] } {
  const by = new Map<string, Root[]>();
  for (const r of roots.filter((x) => rootHeld(x))) {
    const o = r.options?.facts?.owner ?? "";
    by.set(o, [...(by.get(o) ?? []), r]);
  }
  const held = [...by.entries()].sort(([a], [b]) => (a || "\uffff").localeCompare(b || "\uffff"));
  return { held, rest: roots.filter((x) => !rootHeld(x)) };
}

/// `kb place ROOT PROFILE` (`all`: every profile's; `auto`: the profiles' rules again).
export const placeRequest = (root: string, profile: string, machine = ""): Record<string, unknown> => ({ t: "kb_place", root, profile, ...far(machine) });

/// `kb sync ROOT --confirm-removal`: what a read kept for you is removed.
export const confirmRequest = (root: string, machine = ""): Record<string, unknown> => ({ t: "kb_sync", roots: [root], confirm_removal: true, ...far(machine) });

/// The machine a pick names, as a request carries it: none for this computer.
const far = (machine: string | undefined): { machine?: string } => (machine && machine !== "here" ? { machine } : {});

/// What the Sources tab asks: this computer's roots, or a linked machine's.
export const rootsRequest = (machine = "", as = ""): Record<string, unknown> => ({ t: "kb_roots", ...far(machine), ...lens(as) });

/// Something of it is being read or removed: the list is asked for again until it is done.
export const rootBusy = (r: Root): boolean => !!r.progress || !!r.removing;

/// How a root stands, in a word or two. `since`: how long ago, in words (`2m`).
export function rootState(r: Root, since: (ms: number) => string): string {
  if (r.removing) return "being removed";
  if (r.progress) return r.progress[1] > 0 ? `reading ${r.progress[0]} of ${r.progress[1]}` : "waiting to be read";
  if (r.state === "missing") return "missing";
  if (r.state === "error") return "failing";
  if (r.state === "syncing") return "being read";
  if (rootHeld(r)) return "held";
  if (rootWaiting(r)) return `${rootWaiting(r)} to remove`;
  return r.synced_ms ? `read ${since(r.synced_ms)} ago` : "not read yet";
}

/// It is missing or could not be read.
export const rootBad = (r: Root): boolean => r.state === "missing" || r.state === "error";

/// What a root holds: `12 files, 40 commits, 300 pieces`.
export const rootHolds = (r: Root): string => [plural(r.files, "file"), r.commits ? plural(r.commits, "commit") : "", plural(r.chunks, "piece")].filter(Boolean).join(", ");

/// What is read of a root's files where it says so itself (else the settings decide).
export function rootReads(r: Root): string {
  const o = r.options ?? {};
  const out: string[] = [];
  for (const [what, v] of [["comments", o.comments], ["code", o.code], ["commits", o.commits]] as const) {
    if (v === true) out.push(what);
    if (v === false) out.push(`no ${what}`);
  }
  if (o.include?.length) out.push(`only ${o.include.join(", ")}`);
  if (o.exclude?.length) out.push(`not ${o.exclude.join(", ")}`);
  if (o.once) out.push("read once");
  return out.join(" · ");
}

/// What a root's read will take, as the command says it (`KbPlan::line`).
export function planLine(p: { files: number; documents: number; sources: number; comments: boolean; code: boolean; commits: boolean; existing?: boolean }): string {
  const parts: string[] = [];
  if (p.documents) parts.push(plural(p.documents, "document"));
  if (p.sources) parts.push(`${plural(p.sources, "source file")} (${p.comments && p.code ? "comments and code" : p.comments ? "comments" : p.code ? "code" : "names only"})`);
  if (p.commits) parts.push("its commits");
  return plural(p.files, "file") + (parts.length ? `: ${parts.join(", ")}` : "") + (p.existing ? " (read already: looked at again)" : "");
}

/// How far back the agents' history may be read: what the pick offers.
export const HISTORY_SINCE: [string, string][] = [["7d", "The last week"], ["30d", "The last 30 days"], ["90d", "The last 90 days"], ["365d", "The last year"]];

/// `kb_history`, from the form's values: what `ptyro ingest --history` takes. `dryRun`: count,
/// and read nothing (always asked first).
export function historyRequest(v: Record<string, unknown>, now: number, dryRun: boolean): Record<string, unknown> {
  const text = (k: string): string => (typeof v[k] === "string" ? (v[k] as string).trim() : "");
  return {
    t: "kb_history", dry_run: dryRun,
    ...(text("agent") ? { agent: text("agent") } : {}),
    ...(text("profile") ? { profile: text("profile") } : {}),
    ...(text("since") ? { since_ms: now - parseInt(text("since"), 10) * 86_400_000 } : {}),
    ...far(text("machine")),
  };
}

/// The count, in the words every client uses (`KbHistoryPlan::text`'s first line).
export function historyText(p: { found: number; known: number; old: number; new: number }): string {
  if (!p.found) return "No conversations in your agents' folders";
  const parts = [[p.known, "kept already (or forgotten, or private)"], [p.old, "too old to keep"], [p.new, "to read"]] as const;
  return `${plural(p.found, "conversation")} in your agents' folders: ${parts.filter(([n]) => n > 0).map(([n, what]) => `${n} ${what}`).join(", ")}`;
}

/// What the settings say is read of a source file (`kb.comments`, `kb.code`, `kb.commits`):
/// where the ingest form's switches start.
export interface Tiers { comments: boolean; code: boolean; commits: boolean }
/// The built-in settings: where the switches start when the computer's can't be read.
export const TIERS: Tiers = { comments: true, code: false, commits: true };

/// The tiers from the settings as `settings.view` lists them (each key's value in effect);
/// `null` when they can't be read (this device may not read the config).
export function tiersOf(entries: { key: string; value: unknown }[] | null | undefined): Tiers | null {
  if (!entries) return null;
  const on = (key: keyof Tiers): boolean => {
    const e = entries.find((x) => x.key === `kb.${key}`);
    return e ? String(e.value) === "true" : TIERS[key];
  };
  return { comments: on("comments"), code: on("code"), commits: on("commits") };
}

/// `kb_ingest`, from the form's values: what `ptyro ingest PATH` takes. A switch (comments,
/// code, commits) says something only when it was moved from where the settings had it
/// (`start`): one left as it stood leaves the settings deciding. Where the settings are not
/// known (`start` is `null`: this device can't read them), or are another computer's (a
/// machine is picked), every switch says what it shows.
export function ingestRequest(v: Record<string, unknown>, start: Tiers | null = null): object {
  const text = (k: string): string | undefined => (typeof v[k] === "string" && (v[k] as string).trim() ? (v[k] as string).trim() : undefined);
  const globs = (k: string): string[] => (text(k) ?? "").split(",").map((g) => g.trim()).filter(Boolean);
  const options: Record<string, unknown> = {};
  if (globs("include").length) options.include = globs("include");
  if (globs("exclude").length) options.exclude = globs("exclude");
  const known = far(text("machine")).machine ? null : start;
  for (const k of ["comments", "code", "commits"] as const) {
    if (typeof v[k] === "boolean" && v[k] !== known?.[k]) options[k] = v[k];
  }
  if (v.once === true) options.once = true;
  const spec: Record<string, unknown> = { path: text("path") ?? "", options };
  for (const k of ["name", "project", "profile"]) if (text(k)) spec[k] = text(k);
  return { t: "kb_ingest", spec, ...far(text("machine")) };
}

// ── shells (SPEC §25.6.5) ───────────────────────────────────────────────────────────────────

/// A switch of what is kept of your shells: its button, what `kb.shell` becomes, what is said
/// once it is, and (for the one that stores what is on your terminal) what is asked first.
export interface ShellSwitch { label: string; to: string; said: string; ask?: [title: string, text: string, yes: string] }
/// What one prompt was offered (`kb.inject`, SPEC §25.9): the session that was given it, and
/// the pointers.
export interface Offer { at_ms: number; session: string; name: string; pointers: { addr: string; kind: string; title?: string | null }[] }

/// What agents are offered at a prompt, for the status: the sentence that says whether they
/// are (`null`: they are not, and never were since the daemon started), and each offer as
/// who was given it and what each pointer is called (its address opens it).
export function offered(inject: boolean | undefined, offers: Offer[] | undefined): { says: string | null; rows: { to: string; pointers: { addr: string; label: string }[] }[] } {
  const rows = (offers ?? []).map((o) => ({
    to: o.name,
    pointers: o.pointers.map((p) => ({ addr: p.addr, label: p.title ? `${p.kind}, ${p.title}` : p.kind })),
  }));
  const says = inject ? "Agents may be given up to three pointers with a prompt (Knowledge → inject)"
    : rows.length ? "Off now (Knowledge → inject); what was offered before is below" : null;
  return { says, rows };
}

/// What is asked before `kb.shell` becomes `output`, wherever the page switches it (the
/// Library's Sources, and Settings → Knowledge → shell): the one setting that stores what is
/// on your terminal is never switched on by one tap.
export const SHELL_OUTPUT_ASK: [title: string, text: string, yes: string] = ["Keep what your commands print?",
  "What each command prints in a shell is then stored in the knowledge base beside its command line: the first 2 KiB and the last 6 KiB of it, with tokens and passwords redacted, for 30 days unless the settings say otherwise. This is the one place where what is on your terminal is stored. Never kept: a private shell, a command typed with a space before it, what a full-screen program (an editor, a pager) shows, and anything a command shows that you type into while it runs (a password prompt, a REPL, ssh).",
  "Keep it"];

/// Whether setting `key` to `value` is that switch: asked first, unless it is `output` already.
export const asksFirst = (key: string, value: string, current: unknown): boolean => key === "kb.shell" && value === "output" && current !== "output";

/// What is kept of your shells (`kb.shell`: off, commands, output), in a sentence, and the
/// switches that change it: the commands first, what they print second and only where the
/// commands are kept. `null`: a daemon from before shells were kept.
export function shellsKept(shell: string | null | undefined): { says: string; switches: ShellSwitch[] } | null {
  const off: ShellSwitch = { label: "", to: "off", said: "Nothing more of your shells is kept (what was kept stays until you forget it)" };
  if (shell === "off") return {
    says: "Nothing of your shells is kept.",
    switches: [{ label: "Keep shell commands", to: "commands", said: "Shell commands are kept from here on: the lines you run, not what they print (a private shell keeps nothing)" }],
  };
  if (shell === "commands") return {
    says: "Shell commands are kept, not what they print.",
    switches: [{ ...off, label: "Stop keeping commands" }, {
      label: "Keep what they print too…", to: "output", said: "What shell commands print is kept from here on",
      ask: SHELL_OUTPUT_ASK,
    }],
  };
  if (shell === "output") return {
    says: "Shell commands are kept, and what they print.",
    switches: [{ label: "Stop keeping what they print", to: "commands", said: "What shell commands print is no longer kept (the commands still are; what was kept stays)" }, { ...off, label: "Stop keeping both" }],
  };
  return null;
}
