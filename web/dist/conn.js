// The connection to `ptyro serve`: the ptyro protocol (JSON encoding) over one WebSocket, signed
// in with the device token from `ptyro pair`. Requests resolve with the reply or reject with the
// daemon's error (its `code` kept).
export const PROTO = { major: 1, minor: 8 };
/// `localStorage`, which can throw (blocked site data, a private window): nothing here may depend on it.
export const store = {
    get(k) { try {
        return localStorage.getItem(k);
    }
    catch {
        return null;
    } },
    set(k, v) { try {
        localStorage.setItem(k, v);
    }
    catch { /* private window */ } },
    remove(k) { try {
        localStorage.removeItem(k);
    }
    catch { /* private window */ } },
};
/// The machine the app is showing: this page's own server unless a machine paired in the app
/// (MM1.A, `peers.ts`) was picked.
let active = null;
export const setActive = (t) => { active = t; };
export const homeToken = () => store.get("ptyro.token");
export const target = () => active ?? { base: "", token: homeToken() };
export const token = () => target().token;
const wsUrl = (base) => (base || location.origin).replace(/^http/, "ws") + "/ws";
export class Conn {
    where;
    /// `where`: a machine of its own (a watcher of another machine, `peers.ts`); none: the active one.
    constructor(where) {
        this.where = where;
    }
    at() { return this.where ? this.where() : target(); }
    ws = null;
    nextId = 1;
    pending = new Map();
    listeners = new Set();
    state = "closed";
    reason = "";
    /// What this device may do (`read`, `approve`, `control`, `full`), from the welcome.
    scope = "";
    /// The daemon's machine, from the welcome; kept when the connection drops.
    machine = "";
    /// The features the daemon agreed to, from the welcome (`input_seq`: numbered keys, 1.52).
    features = [];
    backoff = 500;
    onState = () => { };
    /// A message that was meant for the daemon and couldn't be sent (the socket is down).
    onDropped = () => { };
    /// A message over the server's limit wasn't sent (H2.7): what it was, to say so.
    onTooBig = () => { };
    /// When anything last arrived: a long silence is checked with a question.
    lastRx = Date.now();
    connect() {
        const at = this.at();
        const t = at.token;
        if (!t)
            return;
        if (this.ws && this.ws.readyState <= WebSocket.OPEN)
            return; // already on its way, or there
        this.state = "connecting";
        this.onState();
        const ws = new WebSocket(wsUrl(at.base));
        this.ws = ws;
        ws.onopen = () => {
            ws.send(JSON.stringify({ t: "hello", proto: PROTO, client: { kind: "web", version: "web", pid: 0, token: t }, features: ["input_seq"] }));
        };
        ws.onmessage = (ev) => {
            this.lastRx = Date.now();
            let msg;
            try {
                msg = JSON.parse(typeof ev.data === "string" ? ev.data : "");
            }
            catch {
                return;
            }
            if (msg.t === "welcome") {
                this.state = "open";
                this.scope = msg.scope ?? "full";
                if (typeof msg.machine === "string")
                    this.machine = msg.machine;
                this.features = Array.isArray(msg.features) ? msg.features : [];
                this.backoff = 500;
                this.onState();
                ws.send(JSON.stringify({ t: "watch_events" }));
                for (const l of this.listeners)
                    l({ t: "connected" });
            }
            else if (msg.t === "reject") {
                this.state = "rejected";
                this.reason = msg.reason;
                this.onState();
            }
            else if (msg.t === "response") {
                const p = this.pending.get(msg.id);
                if (p) {
                    this.pending.delete(msg.id);
                    p(msg.outcome);
                }
            }
            else if (msg.t === "goodbye") {
                this.reason = msg.reason;
                this.backoff = 300; // an upgrade: the next image answers in a moment
            }
            else {
                for (const l of this.listeners)
                    l(msg);
            }
        };
        ws.onclose = () => this.lost(ws);
    }
    /// Drop the connection on purpose (a new pairing): what waits on it fails, and `connect()` starts afresh.
    reset() {
        const ws = this.ws;
        this.ws = null;
        try {
            ws?.close();
        }
        catch { /* already closing */ }
        for (const p of this.pending.values())
            p({ t: "err", error: { code: "daemon_unavailable", message: "connection lost" } });
        this.pending.clear();
        this.state = "closed";
        this.backoff = 500;
        for (const l of this.listeners)
            l({ t: "disconnected" });
    }
    /// The socket is gone (closed, or found dead): fail what waits on it and reconnect.
    lost(ws) {
        if (this.ws !== ws)
            return; // replaced by a newer connection (a new pairing), or already handled
        this.ws = null;
        for (const p of this.pending.values())
            p({ t: "err", error: { code: "daemon_unavailable", message: "connection lost" } });
        this.pending.clear();
        for (const l of this.listeners)
            l({ t: "disconnected" });
        if (this.state === "rejected")
            return;
        this.state = "closed";
        this.onState();
        this.retry = window.setTimeout(() => { this.retry = 0; this.connect(); }, this.backoff);
        this.backoff = Math.min(this.backoff * 2, 10_000);
    }
    retry = 0;
    /// Keys are waiting to be sent (WEB2.3): down, try again within half a second (not after a
    /// backoff grown to ten); up, ask whether the connection is alive.
    hurry() {
        if (this.state === "open") {
            this.check();
            return;
        }
        if (this.state !== "closed" || !this.retry)
            return;
        clearTimeout(this.retry);
        this.retry = window.setTimeout(() => { this.retry = 0; this.connect(); }, 400);
        this.backoff = 500;
    }
    checking = false;
    /// Is the connection alive? A phone that changed network or woke from sleep can hold a socket
    /// that looks open and carries nothing; ask something cheap and, with no answer, start over.
    check() {
        if (this.state !== "open" || !this.ws || this.checking)
            return;
        const ws = this.ws;
        this.checking = true;
        this.request({ t: "status" }, 4000).then(() => { this.checking = false; }, () => {
            this.checking = false;
            if (this.ws !== ws)
                return;
            try {
                ws.close();
            }
            catch { /* already closing */ }
            this.lost(ws);
        });
    }
    /// Send a message; false (and `onDropped`) when the socket isn't open, false (and
    /// `onTooBig`) when it is larger than the server takes, which would cost the connection.
    send(msg) {
        if (this.ws?.readyState === WebSocket.OPEN) {
            const text = JSON.stringify(msg);
            if (tooBig(text)) {
                this.onTooBig(msg);
                return false;
            }
            this.ws.send(text);
            return true;
        }
        this.onDropped(msg);
        return false;
    }
    /// A request and its reply. No answer within `timeoutMs` (default two minutes; none for a
    /// request that says how long it will wait) rejects, and checks the connection.
    request(req, timeoutMs = 120_000) {
        return new Promise((ok, err) => {
            if (this.state !== "open")
                return err(new Error("not connected"));
            if (tooBig(JSON.stringify({ t: "request", id: 0, req }))) {
                return err(Object.assign(new Error(`too large to send from here (over ${MAX_SEND >> 20} MiB)`), { code: "invalid" }));
            }
            const id = this.nextId++;
            const waits = "wait_ready_ms" in req || "timeout_ms" in req;
            const timer = waits ? 0 : window.setTimeout(() => {
                if (this.pending.delete(id)) {
                    err(Object.assign(new Error("no answer: the connection may be down"), { code: "timeout" }));
                    this.check();
                }
            }, timeoutMs);
            this.pending.set(id, (o) => { clearTimeout(timer); o.t === "ok" ? ok(o.reply) : err(Object.assign(new Error(o.error.message), { code: o.error.code, fix: o.error.fix })); });
            this.send({ t: "request", id, req });
        });
    }
}
/// The server's limit on what a browser sends (`MAX_CLIENT_MESSAGE` in ptyro-protocol).
export const MAX_SEND = 4 * 1024 * 1024 + 256 * 1024;
const encoder = new TextEncoder();
const tooBig = (text) => text.length > MAX_SEND / 4 && encoder.encode(text).length > MAX_SEND;
export const conn = new Conn();
// Back from sleep, on a new network, or quiet for a minute: is anyone there?
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "visible")
    conn.check(); });
window.addEventListener("online", () => conn.check());
setInterval(() => { if (document.visibilityState === "visible" && Date.now() - conn.lastRx > 60_000)
    conn.check(); }, 20_000);
/// Something the machine does for the app (`POST /api/host`, `crates/ptyro/src/host.rs`): the
/// config file, the doctor, profiles… A device with `full` scope only.
/// `home`: this page's own server, not the machine being shown (what a page's policy is, which
/// machines it may reach, is its server's).
export async function host(op, args = {}, home = false) {
    const at = home ? { base: "", token: homeToken() } : target();
    const r = await fetch(`${at.base}/api/host`, {
        method: "POST",
        headers: { "Content-Type": "application/json", Authorization: `Bearer ${at.token ?? ""}` },
        body: JSON.stringify({ op, ...args }),
    });
    if (!r.ok)
        throw new Error(r.status === 401 ? "this device isn't paired any more" : await r.text());
    const o = await r.json();
    if (o.t === "err")
        throw Object.assign(new Error(o.error.message), { code: o.error.code, fix: o.error.fix });
    return o.reply;
}
