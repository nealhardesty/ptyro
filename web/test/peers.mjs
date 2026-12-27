// Machines this web app talks to itself (MM1.A): the pure parts, which must agree with the server's
// `norm_origin` (crates/ptyro/src/serve.rs). No browser.
//   node web/test/peers.mjs
import assert from "node:assert/strict";
import { isPlainOk, mergeOrder, nameFromUrl, normOrigin, parsePairLink, uniqueName, withPeer } from "../dist/peerkit.js";

// An address is an origin: https, or plain http only to this computer and Tailscale.
assert.equal(normOrigin("https://Laptop2.tail1.ts.net:7091/"), "https://laptop2.tail1.ts.net:7091");
assert.equal(normOrigin("https://box:443"), "https://box", "the default port is how a browser writes the Origin");
assert.equal(normOrigin("http://127.0.0.1:7091"), "http://127.0.0.1:7091");
assert.equal(normOrigin("http://localhost:7091/#pair=x"), "http://localhost:7091");
assert.equal(normOrigin("http://100.101.102.103:7091"), "http://100.101.102.103:7091");
assert.equal(normOrigin("https://[::1]:7091"), "https://[::1]:7091");
for (const bad of ["http://192.168.1.5:7091", "http://example.com", "ftp://box", "box", "https://", "https://user@box", "javascript:alert(1)", "null", "", "*"]) assert.equal(normOrigin(bad), null, bad);
for (const ok of ["localhost", "127.0.0.1", "100.64.0.1", "100.127.255.255", "[fd7a:115c:a1e0::1]", "[::1]"]) assert.ok(isPlainOk(ok), ok);
for (const no of ["100.63.0.1", "100.128.0.1", "10.0.0.1", "192.168.0.1", "example.com", "fd7a:115c:a1e1::1"]) assert.ok(!isPlainOk(no), no);

// The link `ptyro pair` prints names the machine and the code; a bare code says nothing of where.
assert.deepEqual(parsePairLink("  https://bear.tail1.ts.net:7091/#pair=ptp_abc-DEF_123 "), { url: "https://bear.tail1.ts.net:7091", code: "ptp_abc-DEF_123" });
assert.deepEqual(parsePairLink("http://127.0.0.1:7091/#pair=ptp_x"), { url: "http://127.0.0.1:7091", code: "ptp_x" });
assert.equal(parsePairLink("ptp_abc"), null);
assert.equal(parsePairLink("https://bear.ts.net:7091/"), null);
assert.equal(parsePairLink("http://evil.example/#pair=ptp_x"), null, "plain http off this computer is never paired");
assert.equal(parsePairLink("https://bear.ts.net/#machine=ptp_x"), null, "a machine code is another thing (`ptyro machine add`)");

// Names: the host until it says its own; numbered when taken.
assert.equal(nameFromUrl("https://laptop2.tail1.ts.net:7091"), "laptop2");
assert.equal(nameFromUrl("http://127.0.0.1:7091"), "127");
assert.equal(uniqueName("Laptop 2", []), "laptop-2");
assert.equal(uniqueName("bear", ["Bear"]), "bear-2");
assert.equal(uniqueName("bear", ["bear", "bear-2"]), "bear-3");
assert.equal(uniqueName("", []), "machine");

// One machine once.
const p = (url, name = "x") => ({ id: url, name, url, token: "t", added: 0 });
const one = withPeer([], p("https://a.ts.net"));
assert.equal(one.peers.length, 1);
assert.match(withPeer(one.peers, p("https://a.ts.net", "again")).error, /already here/);
assert.equal(withPeer(one.peers, p("https://b.ts.net")).peers.length, 2);

// The merged list: who needs you first, whichever machine; then this machine's, then the others in
// the order they were added; then by name.
const r = (machine, status, name) => ({ machine, peer: machine, state: "open", status, blocked: status === "blocked", id: name, name, since: 0, detail: "" });
const order = mergeOrder([r("bear", "idle", "z"), r("walrus", "blocked", "b"), r("turkey", "working", "w"), r("bear", "blocked", "a"), r("turkey", "blocked", "c"), r("walrus", "idle", "a"), r("bear", "idle", "a")], ["turkey", "bear", "walrus"]);
assert.deepEqual(order.map((x) => `${x.machine}:${x.name}`), ["turkey:c", "bear:a", "walrus:b", "turkey:w", "bear:a", "bear:z", "walrus:a"]);
assert.deepEqual(mergeOrder([r("a", "weird", "x"), r("a", "exited", "y")], ["a"]).map((x) => x.name), ["y", "x"], "an unknown status goes last");
console.log("peers: ok");
