// Machines this web app talks to itself (ROADMAP MM1.A, SPEC §16.4b): the pure parts. A "peer" is
// another machine's `ptyro serve`, reached straight from this page with a device token of its
// own; the page is served by one machine (home) and the others are only addresses and tokens.
// No DOM here, so node tests it.
/// `scheme://host[:port]` for an address a page may connect to, or null. The same rule as the
/// server's (`norm_origin` in `crates/ptyro/src/serve.rs`): `https`, or `http` to this computer or
/// a Tailscale address; no user, path or anything else that isn't an origin.
export function normOrigin(raw) {
    let u;
    try {
        u = new URL(raw.trim());
    }
    catch {
        return null;
    }
    if (u.username || u.password)
        return null;
    const host = u.hostname.toLowerCase();
    if (!host)
        return null;
    if (u.protocol === "https:")
        return u.origin.toLowerCase();
    if (u.protocol === "http:" && isPlainOk(host))
        return u.origin.toLowerCase();
    return null;
}
/// Plain HTTP goes only to this computer and Tailscale addresses (100.64.0.0/10,
/// fd7a:115c:a1e0::/48), as `machine add` does.
export function isPlainOk(host) {
    const h = host.replace(/^\[|\]$/g, "").toLowerCase();
    if (h === "localhost" || h.endsWith(".localhost") || h === "::1")
        return true;
    const v4 = /^(\d+)\.(\d+)\.(\d+)\.(\d+)$/.exec(h);
    if (v4) {
        const [a, b] = [Number(v4[1]), Number(v4[2])];
        return a === 127 || (a === 100 && b >= 64 && b <= 127);
    }
    return h.startsWith("fd7a:115c:a1e0:");
}
/// What a pairing link carries: the machine's address and the one-time code (`ptyro pair`'s
/// `https://HOST:PORT/#pair=ptp_…`). Null for a bare code (it doesn't say where) or anything else.
export function parsePairLink(text) {
    const t = text.trim();
    const m = t.match(/[#&?]pair=([A-Za-z0-9_\-]+)/);
    if (!m)
        return null;
    const url = normOrigin(t.split(/[#?]/)[0]);
    return url ? { url, code: m[1] } : null;
}
/// A name for a peer until its welcome says what it calls itself: the host, without the tailnet.
export function nameFromUrl(url) {
    try {
        return new URL(url).hostname.split(".")[0] || "machine";
    }
    catch {
        return "machine";
    }
}
/// Add a peer, refusing one at an address already there (the same machine twice).
export function withPeer(peers, p) {
    const same = peers.find((x) => x.url === p.url);
    if (same)
        return { peers, error: `${same.name} is already here (${same.url}): remove it first to pair it again` };
    return { peers: [...peers, p] };
}
/// The name a peer gets when it is added: its own name, numbered when another has it (or home).
export function uniqueName(want, taken) {
    const base = want.toLowerCase().replace(/[^a-z0-9._-]+/g, "-").replace(/^-+|-+$/g, "") || "machine";
    const used = new Set(taken.map((n) => n.toLowerCase()));
    if (!used.has(base))
        return base;
    for (let i = 2;; i++)
        if (!used.has(`${base}-${i}`))
            return `${base}-${i}`;
}
const RANK = ["blocked", "errored", "working", "starting", "done", "idle", "unknown", "shell", "dormant", "exited"];
/// The order of the list, the same as this machine's own: who needs you first, then by name,
/// machines in the order they were added.
export function mergeOrder(rows, machines) {
    const rank = (r) => { const i = RANK.indexOf(r.status); return i < 0 ? RANK.length : i; };
    return [...rows].sort((a, b) => rank(a) - rank(b) || machines.indexOf(a.machine) - machines.indexOf(b.machine) || a.name.localeCompare(b.name));
}
