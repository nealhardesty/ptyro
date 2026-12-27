// Many machines in one web app (ROADMAP MM1.A, SPEC §16.4b). This page is served by one machine
// (home), and can be paired with others' `ptyro serve` directly: each is an address and a device
// token kept here in IndexedDB. All of them are watched at once, so the session list is one list
// ("who needs you" first) with a machine chip on every row, and either laptop asleep leaves the
// other reachable. Showing a machine (the switcher) reloads the page onto it: everything the app
// does then (sessions, settings, terminal) is that machine's, with its own scope.
//
// What this is not: MM1.B (the daemon links machines, and the web sees a linked machine's
// workspaces through its one daemon). That stays; this adds a page that talks to machines itself.

import { Conn, conn, homeToken, host, setActive, store } from "./conn.js";
import type { Target } from "./conn.js";
import { accent } from "./machine.js";
import { mergeOrder, nameFromUrl, parsePairLink, uniqueName, withPeer } from "./peerkit.js";
import type { Elsewhere, Peer } from "./peerkit.js";
import type { Session } from "./screen.js";
import { actions, ago, badge, bar, confirm, errText, form, h, menu, row, section, ui } from "./kit.js";

const ACTIONS = {
  "peer.add": "Pair this app with another machine's web app (the link from `ptyro pair` there): its sessions then show here with the others, and either machine asleep leaves the other reachable",
  "peer.switch": "Show this machine: the whole app (sessions, projects, settings, terminals) is then that machine's",
  "peer.open": "Open this session on its machine",
  "peer.remove": "Forget this machine in this app, and revoke the device it made there",
} as const;
const tip = actions(ACTIONS);

// ── storage: IndexedDB's `kv` (the service worker's database), the token with its machine ──────

const db = (): Promise<IDBDatabase> => new Promise((ok, err) => {
  const r = indexedDB.open("ptyro", 1);
  r.onupgradeneeded = () => r.result.createObjectStore("kv");
  r.onsuccess = () => ok(r.result);
  r.onerror = () => err(r.error);
});
async function idbGet(key: string): Promise<string | null> {
  const d = await db();
  return new Promise((ok, err) => {
    const q = d.transaction("kv").objectStore("kv").get(key);
    q.onsuccess = () => ok(typeof q.result === "string" ? q.result : null);
    q.onerror = () => err(q.error);
  });
}
async function idbPut(key: string, value: string): Promise<void> {
  const d = await db();
  await new Promise<void>((ok, err) => {
    const tx = d.transaction("kv", "readwrite");
    tx.objectStore("kv").put(value, key);
    tx.oncomplete = () => ok();
    tx.onerror = () => err(tx.error);
  });
}

let peers: Peer[] = [];
/// The machine shown: a peer's id, or "" for this page's own server.
let activeId = "";
export const hasPeers = (): boolean => peers.length > 0;
export const activePeer = (): Peer | undefined => peers.find((p) => p.id === activeId);
/// This page's own machine, as it called itself last time (shown before it answers).
export const homeName = (): string => store.get("ptyro.home") ?? "this machine";
/// Said once, when the app has drawn: the outcome of an add that reloaded the page.
let notice = "";
export const takeNotice = (): string => { const n = notice; notice = ""; return n; };

async function save(): Promise<void> { await idbPut("peers", JSON.stringify(peers)); }

const PENDING = "ptyro.peer.pending";

/// Before anything connects: read the machines, finish an add that reloaded the page (its code
/// is claimed here, at the other machine, now that this page's policy lets it), and aim the
/// app at the machine that was showing.
export async function bootPeers(): Promise<void> {
  try { peers = (JSON.parse((await idbGet("peers")) ?? "[]") as Peer[]).filter((p) => p && p.id && p.url && p.token); } catch { peers = []; }
  await finishAdd();
  const want = store.get("ptyro.active") ?? "";
  const p = peers.find((x) => x.id === want);
  if (p) { activeId = p.id; setActive({ base: p.url, token: p.token }); }
  else { activeId = ""; store.remove("ptyro.active"); setActive(null); }
  startWatches();
}

/// The machine the app has connected to says what it is called: remembered (home), or kept as
/// the peer's name.
export function learnName(machine: string): void {
  if (!machine) return;
  const p = activePeer();
  if (!p) { store.set("ptyro.home", machine); return; }
  rename(p, machine);
}
function rename(p: Peer, machine: string): void {
  const name = uniqueName(machine, [homeName(), ...peers.filter((x) => x !== p).map((x) => x.name)]);
  if (name === p.name) return;
  p.name = name;
  void save();
  ui.render();
}

// ── adding a machine ───────────────────────────────────────────────────────────────────────────

/// Pair with the machine whose link `ptyro pair` printed there. This page's policy has to name
/// it first (its own server says so, `full` scope), which a page loads once: so the page tells
/// its server, keeps the code, and reloads; `finishAdd` claims it from there.
export async function addMachine(link: string): Promise<void> {
  const l = parsePairLink(link);
  if (!l) throw new Error("that isn't a pairing link: run `ptyro pair` on the other machine and paste the link it prints (https://HOST:PORT/#pair=…)");
  if (peers.some((p) => p.url === l.url)) throw new Error(`${l.url} is already paired here: remove it first to pair it again`);
  if (l.url === location.origin) throw new Error("that is this machine's own address: it is already here");
  if (location.protocol === "https:" && l.url.startsWith("http:")) throw new Error("this page is https: a browser won't let it reach a plain http address");
  await host("web.peer.add", { url: l.url }, true);
  sessionStorage.setItem(PENDING, JSON.stringify(l));
  location.reload();
}

async function finishAdd(): Promise<void> {
  const raw = sessionStorage.getItem(PENDING);
  if (!raw) return;
  sessionStorage.removeItem(PENDING);
  let l: { url: string; code: string };
  try { l = JSON.parse(raw); } catch { return; }
  try {
    const r = await fetch(`${l.url}/api/pair`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ code: l.code }) });
    if (!r.ok) throw new Error(r.status === 401 ? "that code isn't valid any more (used, expired, or wrong): run `ptyro pair` there again" : (await r.text()) || `answered ${r.status}`);
    const { token, device } = await r.json();
    const name = uniqueName(nameFromUrl(l.url), [homeName(), ...peers.map((p) => p.name)]);
    const made = withPeer(peers, { id: crypto.randomUUID(), name, url: l.url, token, device: device?.id, added: Date.now() });
    if (made.error) throw new Error(made.error);
    peers = made.peers;
    await save();
    navigator.serviceWorker?.controller?.postMessage({ t: "refresh" });
    notice = `${name} is paired: its sessions show with this machine's`;
  } catch (e) {
    // Nothing was kept there: this page's policy forgets the address again.
    void host("web.peer.remove", { url: l.url }, true).catch(() => {});
    notice = `Pairing with ${l.url} failed: ${errText(e)}${e instanceof TypeError ? " (is its web app on, and does this page's browser trust its certificate? open it once: " + l.url + ")" : ""}`;
  }
}

/// Forget a machine here, and revoke the device the pairing made there while it answers.
export async function removeMachine(id: string): Promise<void> {
  const p = peers.find((x) => x.id === id);
  if (!p) return;
  if (p.device) {
    const c = id === activeId ? conn : watches.get(id)?.conn;
    try { await c?.request({ t: "device_revoke", id: p.device }, 5000); } catch { /* it isn't reachable: revoke it there yourself */ }
  }
  peers = peers.filter((x) => x.id !== id);
  await save();
  watches.get(id)?.stop();
  watches.delete(id);
  void host("web.peer.remove", { url: p.url }, true)
    .then(() => navigator.serviceWorker?.controller?.postMessage({ t: "refresh" }))
    .catch(() => {});
  if (activeId === id) { store.remove("ptyro.active"); location.hash = "#/"; location.reload(); return; }
  ui.render();
}

/// Whether this device has `full` scope on home (whose `web.peer.add` updates the page's CSP).
export function canManagePeers(activeScope: string): boolean {
  return activeId ? watches.get("")?.scope === "full" : activeScope === "full";
}

/// Show another machine: the page reloads onto it (`""` is this page's own).
export function switchTo(id: string, hash = "#/"): void {
  if (id) store.set("ptyro.active", id); else store.remove("ptyro.active");
  location.hash = hash;
  location.reload();
}

// ── watching every other machine ───────────────────────────────────────────────────────────────

/// One other machine, watched: its sessions, kept current by its events.
class Watch {
  conn: Conn;
  sessions = new Map<string, Session>();
  private timer: number;
  constructor(readonly id: string, public name: string, at: () => Target) {
    this.conn = new Conn(at);
    this.conn.onState = () => ui.render();
    this.conn.listeners.add((m) => this.heard(m));
    this.conn.connect();
    // A phone that slept holds sockets that look open: ask now and then.
    this.timer = window.setInterval(() => { if (document.visibilityState === "visible") this.conn.check(); }, 30_000);
  }
  stop(): void { clearInterval(this.timer); this.conn.reset(); }
  get scope(): string { return this.conn.scope; }
  private heard(m: any): void {
    if (m.t === "connected") {
      if (this.conn.machine && this.id) { const p = peers.find((x) => x.id === this.id); if (p) rename(p, this.conn.machine); }
      else if (this.conn.machine && !this.id) store.set("ptyro.home", this.conn.machine);
      this.conn.request({ t: "list" }).then((r) => { this.sessions = new Map((r.sessions as Session[]).map((s) => [s.id, s])); ui.render(); }, () => {});
    } else if (m.t === "disconnected") {
      this.sessions.clear();
      ui.render();
    } else if (m.t === "event") {
      const e = m.event;
      if (e.info && ["session_created", "session_updated", "session_exited", "session_restarted"].includes(e.t)) { this.sessions.set(e.info.id, e.info); ui.render(); }
      else if (e.t === "session_removed") { this.sessions.delete(e.id); ui.render(); }
    }
  }
}

const watches = new Map<string, Watch>();

/// Every machine but the one shown has a watcher (home among them when a peer is shown).
function startWatches(): void {
  for (const w of watches.values()) w.stop();
  watches.clear();
  if (activeId && homeToken()) watches.set("", new Watch("", homeName(), () => ({ base: location.origin, token: homeToken() })));
  for (const p of peers) {
    if (p.id === activeId) continue;
    watches.set(p.id, new Watch(p.id, p.name, () => ({ base: p.url, token: peers.find((x) => x.id === p.id)?.token ?? null })));
  }
}

const labelOf = (w: Watch): string => w.id ? peers.find((p) => p.id === w.id)?.name ?? w.name : homeName();

// ── the screen ─────────────────────────────────────────────────────────────────────────────────

const dark = (): boolean => !(typeof matchMedia === "function" && matchMedia("(prefers-color-scheme: light)").matches);
const dot = (name: string): HTMLElement => { const d = h("span", { class: "machine-dot", "aria-hidden": "true" }, "●"); d.style.color = accent(name, dark()); return d; };
/// `● laptop2` in its colour.
export const peerChip = (name: string): HTMLElement => h("span", { class: "machine-chip" }, dot(name), ` ${name}`);

function stateOf(w: Watch): { words: string; bad: boolean } {
  switch (w.conn.state) {
    case "open": return { words: "online", bad: false };
    case "rejected": return { words: "pairing revoked", bad: true };
    case "connecting": return { words: "connecting…", bad: false };
    default: return { words: "offline", bad: true };
  }
}

const waiting = (s: Session): boolean => s.status?.status === "blocked" && s.state.t === "running";

/// The machines along the top of the list, once there is more than one: each with what needs you
/// on it, the one shown marked; a tap shows another. Null with only this machine.
export function machineSwitch(): HTMLElement | null {
  if (!peers.length) return null;
  const chip = (id: string, name: string, kids: Array<Node | string | null>, on: boolean): HTMLElement =>
    h("button", { class: on ? "on" : "", "aria-pressed": String(on), title: tip("peer.switch"), onclick: () => { if (!on) switchTo(id); } }, dot(name), ` ${name}`, ...kids);
  const marks = (w: Watch | undefined): Array<Node | string | null> => {
    if (!w) return [];
    const st = stateOf(w);
    const n = [...w.sessions.values()].filter(waiting).length;
    return [n ? h("span", { class: "glyph blocked" }, ` ⚠${n}`) : null, st.bad || w.conn.state === "connecting" ? h("span", {}, " ", badge(st.words, "bad")) : null];
  };
  const here = (id: string): boolean => id === activeId;
  return h("div", { class: "chips scope machines", title: tip("peer.switch") },
    chip("", homeName(), marks(watches.get("")), here("")),
    ...peers.map((p) => chip(p.id, p.name, marks(watches.get(p.id)), here(p.id))));
}

/// The other machines' sessions as rows for the merged list: what the list's filter keeps, in the
/// list's order (the caller merges them with its own by `status`).
export function elsewhere(keep: (s: Session) => boolean, statusOf: (s: Session) => string, glyph: (st: string) => string, matches: (s: Session) => boolean, word: (st: string) => string): { row: Elsewhere; node: HTMLElement }[] {
  const out: { row: Elsewhere; node: HTMLElement }[] = [];
  for (const w of watches.values()) {
    if (w.conn.state !== "open") continue;
    const machine = labelOf(w);
    for (const s of w.sessions.values()) {
      if (s.quick || !keep(s) || s.loose || !matches(s)) continue;
      const st = statusOf(s);
      const r: Elsewhere = { machine, peer: w.id, state: w.conn.state, status: st, blocked: waiting(s), id: s.id, name: s.name, since: s.status?.since_ms ?? s.created_ms, detail: s.status?.status === "blocked" ? s.status.detail ?? s.attention?.text ?? "" : s.activity ?? s.status?.detail ?? s.title ?? "" };
      const open = (e: Event): void => { e.preventDefault(); switchTo(w.id, `#/s/${encodeURIComponent(s.id)}`); };
      const card = h("a", { class: `card ${st}`, href: "#/", title: tip("peer.open"), onclick: open },
        h("span", { class: "glyph" }, glyph(st)),
        h("div", { class: "main" },
          h("div", { class: "name" }, s.name, s.agent ? h("small", {}, ` ${s.agent}`) : null, " ", peerChip(machine)),
          h("div", { class: "sub" }, [word(st), s.project, s.worktree].filter(Boolean).join(" · ")),
          r.detail ? h("div", { class: "detail" }, r.detail) : null),
        h("time", {}, ago(r.since)));
      if (r.blocked && ["approve", "control", "full"].includes(w.scope)) {
        const answer = (decision: string): void => {
          const expect = s.status?.status === "blocked" ? s.status.since_ms : undefined;
          w.conn.request({ t: "answer", addr: s.id, decision, expect }).then(() => ui.toast(`${decision === "deny" ? "Denied" : "Allowed"} on ${machine}`), (e) => ui.toast(errText(e)));
        };
        out.push({ row: r, node: h("div", { class: "blocked-wrap" }, card, h("div", { class: "actions", title: tip("peer.open") },
          h("button", { class: "allow", onclick: () => answer("allow") }, "Allow"),
          h("button", { class: "deny", onclick: () => answer("deny") }, "Deny"))) });
      } else out.push({ row: r, node: card });
    }
  }
  return out;
}

/// Where the elsewhere rows fall among `own` (statuses in list order): the same order as
/// everything else, this machine's first among equals.
export function merged<T>(own: { status: string; name: string; node: T }[], other: { row: Elsewhere; node: T }[]): T[] {
  const activeName = activePeer()?.name ?? homeName();
  const names = [activeName, homeName(), ...peers.map((p) => p.name)].filter((n, i, a) => a.indexOf(n) === i);
  const rows = mergeOrder<Elsewhere & { node: T }>([
    ...own.map((o) => ({ machine: activeName, peer: "own", state: "open", status: o.status, blocked: false, id: "", name: o.name, since: 0, detail: "", node: o.node })),
    ...other.map((o) => ({ ...o.row, node: o.node })),
  ] as (Elsewhere & { node: T })[], names);
  return rows.map((r) => r.node);
}

// ── More → Machines: the section for machines this app is paired with ──────────────────────────

export function peersSection(full: boolean): HTMLElement {
  const list = peers.map((p) => {
    const w = watches.get(p.id);
    const st = w ? stateOf(w) : { words: p.id === activeId ? "shown" : "…", bad: false };
    return row(h("span", {}, peerChip(p.name), " ", badge(p.id === activeId ? "shown" : st.words, st.bad ? "bad" : "ok")),
      `${p.url} · paired ${ago(p.added)} ago`, "⋯", { onclick: () => peerMenu(p) });
  });
  return section("Machines this app is paired with", h("div", {},
    h("p", { class: "sub" }, "This page talks to each of these itself, so a machine asleep leaves the others reachable, and all of their sessions show in one list. Pair with another machine's web app: run `ptyro pair` there and paste its link."),
    list.length ? h("div", { class: "rows" }, ...list) : null,
    bar(full ? h("button", { title: tip("peer.add"), onclick: addForm }, "Pair with another machine's app") : h("span", { class: "sub" }, "Pairing another machine needs a device paired with `ptyro pair --scope full`."))));
}

function addForm(): void {
  form("Pair with another machine's app", [
    { key: "link", label: "The link `ptyro pair` printed there", required: true, placeholder: "https://laptop2.tail1234.ts.net:7091/#pair=ptp_…", hint: "A link is for one device, used once, within 10 minutes. This page reloads once to be allowed to talk to that machine; if its certificate isn't trusted on this device yet, open its address once first." },
  ], "Pair", async (v) => {
    try { await addMachine(v.link as string); } catch (e) { ui.toast(errText(e)); }
  });
}

function peerMenu(p: Peer): void {
  menu(p.name, [
    p.id !== activeId && { title: tip("peer.switch"), label: "Show it", hint: "The whole app is then its", run: () => switchTo(p.id) },
    { title: tip("peer.remove"), label: "Remove it from this app", danger: true, hint: p.url, run: () => confirmRemove(p) },
  ]);
}

function confirmRemove(p: Peer): void {
  confirm(`Remove ${p.name}?`, "It leaves this app, and the device this app made there is revoked while it answers (else revoke it there: ptyro devices revoke).", "Remove", () => removeMachine(p.id));
}

