// The web app's shared helpers (web/dist/kit.js and conn.js) that need no browser: route decoding,
// the link rule, the one-at-a-time guard, the cache that drops a reply from before a change, and
// the connection's timeouts and keepalive. A few globals stand in for the page.
//   node web/test/kit.mjs
import assert from "node:assert/strict";

const listeners = [];
globalThis.window = { addEventListener: (...a) => listeners.push(a), open: () => {}, setTimeout, clearTimeout };
globalThis.document = { addEventListener: () => {}, visibilityState: "visible", getElementById: () => null };
globalThis.localStorage = { getItem: () => { throw new Error("blocked"); }, setItem: () => { throw new Error("blocked"); }, removeItem: () => {} };
globalThis.location = { origin: "http://x", hash: "" };
globalThis.WebSocket = class { static OPEN = 1; readyState = 1; send() {} close() {} };

const { safeDecode, webHref, once, Cache, slugify, statusWord, withFix, NAME_HINT, pairCodeIn, isIos, homeAppName } = await import("../dist/kit.js");
const { conn, store, token } = await import("../dist/conn.js");

// A malformed escape in a route is kept as typed instead of throwing.
assert.equal(safeDecode("a%20b"), "a b");
assert.equal(safeDecode("%E0%A4%A"), "%E0%A4%A");
// Only http(s) is ever followed from data.
assert.equal(webHref("https://example.com/a?b=1"), "https://example.com/a?b=1");
assert.equal(webHref("http://example.com/"), "http://example.com/");
for (const bad of ["javascript:alert(1)", "data:text/html,x", "ptyro://x", "/relative", "", null, undefined, 5]) assert.equal(webHref(bad), null, String(bad));
// A name field swaps what a name can't hold for - as it is typed, and drops what it can't start
// with (the same rule as ptyro-core's `names::typed`, whose tests use the same cases).
assert.equal(slugify("name", "My Feat/2"), "my-feat-2");
assert.equal(slugify("name", "-x"), "x");
assert.equal(slugify("name", ".hidden"), "hidden");
assert.equal(slugify("name", " x"), "x");
assert.equal(slugify("name", "_x"), "_x");
assert.equal(slugify("name", "x..y"), "x.-y");
assert.equal(slugify("name", "héllo"), "h-llo");
assert.equal(slugify("name", "my_fix"), "my_fix");
assert.equal(slugify("name", "brisk-rook.v1"), "brisk-rook.v1");
assert.equal(slugify("project", "My App_2."), "my-app-2-", "names::slug_typed");
assert.equal(slugify("project", "-x"), "x");
assert.equal(NAME_HINT, "A space or other odd character becomes - (a-z 0-9 . _ -)");
// A status is shown with the selectors' word: `error`, as `@error` and `ptyro ls --status error` say.
assert.equal(statusWord("errored"), "error");
assert.equal(statusWord("idle"), "idle");
// A refusal's way through is the same request with one field said (SPEC §6.6), wherever it sits.
assert.deepEqual(withFix({ t: "project_remove", addr: "p", release: false }, { fix: "release", label: "Let them go" }), { t: "project_remove", addr: "p", release: true });
assert.deepEqual(withFix({ t: "worktree_remove", addr: "w", opts: { force: false } }, { fix: "force", label: "x" }).opts, { force: true });
assert.equal(withFix({ t: "status" }, { fix: "release", label: "x" }), null, "a request without that field");
// localStorage that throws is not a crash.
assert.equal(token(), null);
store.set("k", "v");

// once(): a second call while the first is running does nothing.
{
  let calls = 0;
  const slow = once(async () => { calls++; await new Promise((r) => setTimeout(r, 20)); return "done"; });
  const [a, b] = await Promise.all([slow(), slow()]);
  assert.deepEqual([a, b, calls], ["done", undefined, 1]);
  assert.equal(await slow(), "done", "free again afterwards");
}

// Cache: a reply to a fetch that began before a reload doesn't put the old data back.
{
  conn.state = "open";
  let n = 0;
  const gates = [];
  const c = new Cache(() => new Promise((ok) => { const i = ++n; gates.push(() => ok(`v${i}`)); }));
  assert.equal(c.get("k"), undefined); // fetch 1 starts
  c.reload("k"); // the data changed meanwhile
  assert.equal(c.get("k"), undefined); // fetch 2 starts
  gates[0](); // the old reply lands late
  await new Promise((r) => setTimeout(r, 5));
  assert.equal(c.get("k"), undefined, "the stale reply was dropped");
  gates[1]();
  await new Promise((r) => setTimeout(r, 5));
  assert.equal(c.get("k"), "v2");
}

// Connection: a request with no answer times out and says why; a dropped send is reported.
{
  conn.state = "open";
  conn.ws = new WebSocket();
  let dropped = 0;
  conn.onDropped = () => dropped++;
  const id = conn.nextId;
  const err = await conn.request({ t: "status" }, 30).catch((e) => e);
  assert.equal(err.code, "timeout");
  assert.ok(!conn.pending.has(id), "forgotten");
  conn.pending.clear(); // (the timeout asked the connection a question of its own)
  conn.ws.readyState = 3;
  assert.equal(conn.send({ t: "input" }), false);
  assert.equal(dropped, 1);
  // A request that says how long it will wait isn't cut short.
  conn.ws.readyState = 1;
  const lid = conn.nextId;
  const long = conn.request({ t: "send_text", wait_ready_ms: 1000 }, 10);
  await new Promise((r) => setTimeout(r, 40));
  assert.ok(conn.pending.has(lid), "still waiting");
  conn.pending.get(lid)({ t: "ok", reply: "r" });
  assert.equal(await long, "r");
  // reset() fails what waits and starts over.
  const waiting = conn.request({ t: "x" }).catch((e) => e.code);
  conn.reset();
  assert.equal(await waiting, "daemon_unavailable");
  assert.equal(conn.state, "closed");
}

// What is left to do with a worktree (UX2.2): the same rule as ptyro-core's `RepoStatus::left`.
{
  const { repoLeft, leftWords } = await import("../dist/data.js");
  const st = (o) => ({ ahead: 0, behind: 0, staged: 0, modified: 0, untracked: 0, conflicts: 0, base_ahead: 1, ...o });
  assert.equal(leftWords(repoLeft(st({ upstream: "origin/x", pushed: true }))), "✓ pushed");
  assert.equal(leftWords(repoLeft(st({ upstream: "origin/x", ahead: 2, modified: 1, untracked: 2 }))), "↑2 ● 3");
  assert.equal(leftWords(repoLeft(st({ unpushed: 3 }))), "not pushed ↑3");
  assert.equal(leftWords(repoLeft(st({ unpushed: 3, staged: 1 }))), "not pushed ↑3 ● 1");
  assert.equal(leftWords(repoLeft(null)), "", "nothing known, nothing said");
  assert.equal(leftWords(repoLeft(st({}))), "", "no commits of its own, nothing to say");
  // Old daemons' status has none of the new fields.
  assert.equal(repoLeft({ ahead: 0, behind: 0, staged: 0 }).pushed, false);
}

// About (UX2.1): the constants match Cargo.toml, and a device that can't ask the machine still
// gets the daemon's facts and a block to copy.
{
  const { REPOSITORY, ISSUES, LICENSE, aboutDoc, aboutText } = await import("../dist/data.js");
  const { readFileSync } = await import("node:fs");
  const cargo = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8");
  assert.equal(cargo.match(/^repository = "(.+)"$/m)[1], REPOSITORY);
  assert.equal(cargo.match(/^license = "(.+)"$/m)[1], LICENSE);
  assert.equal(ISSUES, `${REPOSITORY}/issues`);
  const status = { version: "1.2.3", proto: { major: 1, minor: 18 }, pid: 7, started_ms: 1, socket: "/run/p.sock", log_dir: "/state", web: { wanted: true, up: true, url: "http://h:1" } };
  const doc = aboutDoc(null, status);
  assert.equal(doc.limited, true);
  assert.equal(doc.protocol, "1.18");
  const text = aboutText(doc);
  for (const want of ["ptyro", "1.2.3 (protocol 1.18)", REPOSITORY, ISSUES, "MIT", "up at http://h:1", "/run/p.sock", "/state"]) assert.ok(text.includes(want), `${want} in:\n${text}`);
  // The machine's own document wins, and its report is what is copied.
  assert.equal(aboutText(aboutDoc({ report: "R", version: "x" }, status)), "R");
  assert.equal(aboutDoc(undefined, null).daemon.running, false);
}
{
  // Creation forms' pickers: a profile select lists the machine's own profiles by their bare
  // names, a new workspace starts with the profile named like it, and agent arguments split as
  // a shell would.
  const { profileChoices, profileFor, argWords } = await import("../dist/kit.js");
  const ps = [{ name: "default", label: "default" }, { name: "work", label: "Acme" }, { name: "lap:home", label: "home", machine: "lap" }];
  assert.deepEqual(profileChoices(ps, null), [["default", "default"], ["work", "work (Acme)"]]);
  assert.deepEqual(profileChoices(ps, "lap"), [["home", "home"]]);
  assert.equal(profileFor(["default", "work"], "work"), "work");
  assert.equal(profileFor(["default", "work"], "play"), "default");
  assert.deepEqual(argWords(`--model opus  --name "a b" 'c d'`), ["--model", "opus", "--name", "a b", "c d"]);
  assert.deepEqual(argWords("   "), []);
}
// A refusal's way through (SPEC §6.6) becomes the same request with its field said, wherever
// the request keeps it; a request without that field gets no button.
{
  const { withFix, fixOf } = await import("../dist/kit.js");
  const err = Object.assign(new Error("x is still running: stop it first"), { code: "conflict", fix: { fix: "stop", label: "Stop and remove" } });
  assert.deepEqual(withFix({ t: "remove", addr: "x", stop: false }, fixOf(err)), { t: "remove", addr: "x", stop: true });
  assert.deepEqual(withFix({ t: "worktree_remove", addr: "w", opts: { force: false, stop_sessions: false } }, { fix: "force", label: "Remove anyway" }).opts, { force: true, stop_sessions: false });
  assert.equal(withFix({ t: "kill", addr: "x", signal: null }, { fix: "stop", label: "Stop and remove" }), null);
  assert.equal(fixOf(new Error("plain")), undefined);
}
// `[ui] confirm_kill` (default on) decides whether Stop, Kill, and Stop and remove ask, as in
// the TUI; a device that can't read the config always asks.
{
  const { confirmsKill } = await import("../dist/kit.js");
  assert.equal(confirmsKill("full", [{ key: "ui.confirm_kill", value: false }]), false);
  assert.equal(confirmsKill("full", [{ key: "ui.confirm_kill", value: "false" }]), false);
  assert.equal(confirmsKill("full", [{ key: "ui.confirm_kill", value: true }]), true);
  assert.equal(confirmsKill("full", []), true, "unset: the default, on");
  assert.equal(confirmsKill("full", null), true, "unread: asks");
  assert.equal(confirmsKill("control", [{ key: "ui.confirm_kill", value: false }]), true);
}
// A press holds back drawing the page: what waited is drawn once, after the release (and its
// click), or once the press has been held HELD_MS; with no press it draws at once.
{
  const { PressGate, HELD_MS } = await import("../dist/kit.js");
  let now = 1000, drawn = 0;
  const g = new PressGate(() => drawn++, () => now);
  const tick = () => new Promise((r) => setTimeout(r, 5));
  assert.equal(g.hold(), false, "no press: draw now");
  g.pressed();
  assert.equal(g.hold(), true);
  assert.equal(g.hold(), true, "a second draw waits with the first");
  g.released();
  assert.equal(drawn, 0, "not before the click");
  await tick();
  assert.equal(drawn, 1, "once, after the release");
  assert.equal(g.hold(), false);
  g.pressed(); g.released(); await tick();
  assert.equal(drawn, 1, "a press with nothing waiting draws nothing");
  g.pressed();
  now += HELD_MS;
  assert.equal(g.hold(), false, "held too long: draws");
}
// Pairing an iPhone's or iPad's Home Screen app: the code in a pasted link, which device it is,
// and the name it's paired as (never Safari's own, so pairing it never signs Safari out).
assert.equal(pairCodeIn("https://mac.tail1.ts.net:8443/#pair=ptp_AbC-1_x"), "ptp_AbC-1_x");
assert.equal(pairCodeIn("  ptp_AbC-1_x\n"), "ptp_AbC-1_x", "the bare code, as copied");
assert.equal(pairCodeIn("https://mac:8443/#/"), null);
assert.equal(pairCodeIn("hello"), null);
const IPHONE = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_1 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Mobile/15E148 Safari/604.1";
const IPAD = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.1 Safari/605.1.15";
assert.equal(isIos(IPHONE, 5), true);
assert.equal(isIos(IPAD, 5), true, "iPadOS says it's a Mac, with a touch screen");
assert.equal(isIos(IPAD, 0), false, "a Mac");
assert.equal(isIos("Mozilla/5.0 (Linux; Android 15; Pixel 9) Chrome/131.0 Mobile Safari/537.36", 5), false, "Android shares storage with its browser");
assert.equal(homeAppName(IPHONE), "iphone-app");
assert.equal(homeAppName(IPAD), "ipad-app");

console.log("ok");
process.exit(0);
