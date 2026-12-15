// The Library's logic (web/dist/libkit.js): what the list asks the daemon for under the box and
// the filters, the kinds on offer, the days of the history, a snippet's matches and where they
// are in a text, an address's parts, what forgetting names, and the daemon's question.
//   node web/test/library.mjs
import assert from "node:assert/strict";
import { PAGE, SHELL_OUTPUT_ASK, TIERS, asksFirst, byProject, lensOf, lensTabs, profileCss, seenBy, todayOf, whose, withLens, clock, conversation, day, forgetAddr, found, historyRequest, historyText, ingestRequest, keepDraft, kindsOffered, lit, matched, noDraft, noFilters, noteDraft, noteRequest, notesRequest, offered, planLine, question, request, rootBad, rootBusy, rootHolds, rootReads, rootState, rootsRequest, saveRequest, searching, shellsKept, snippetParts, split, tagsOf, tiersOf, when, wroteBy, accountRequest, accountTakes, arrangeRoots, cloneRequest, NO_PIN, LIST, countLabel, reposDir, repoOf, repoOfUri, rootHeld, rootSeen, rootWaiting, placeGroups, placeRequest, confirmRequest } from "../dist/libkit.js";

const DAY = 86_400_000;
const f = (o = {}) => ({ ...noFilters(), ...o });

// ── what is asked ───────────────────────────────────────────────────────────────────────────
assert.ok(!searching("re") && !searching("  re  ") && searching("ret") && searching("日本語"), "a search starts at 3 characters");
// Nothing typed, no filter: the history, a page of it; fewer than 3 letters are not a search.
assert.deepEqual(request(f(), 0), { t: "kb_recent", kinds: [], project: null, limit: PAGE });
assert.equal(request(f({ query: "re" }), 0).t, "kb_recent");
// The history under the filters: a hit's kind is its item's, since is a time, and a row's
// history is that session's or worktree's alone.
assert.deepEqual(
  request(f({ kind: "comment", project: "p1", since: "7d", of: { t: "worktree", id: "w1", name: "feeder/fix" } }), 10 * DAY),
  { t: "kb_recent", kinds: ["file"], project: "p1", limit: PAGE, worktree: "w1", since_ms: 3 * DAY });
assert.equal(request(f({ of: { t: "session", id: "s1", name: "brisk-rook" } }), 0).session, "s1");
// The next page: older than what is shown.
assert.equal(request(f(), 0, 1234).before_ms, 1234);
// A linked machine's history is asked of it; this computer's own needs no name.
assert.equal(request(f({ machine: "laptop2" }), 0).machine, "laptop2");
assert.ok(!("machine" in request(f({ machine: "here" }), 0)));
// A search: the box's words, `since:` in them, the kind and the project beside them; every
// linked machine too unless one is picked; within a row's history, that row's alone.
assert.deepEqual(request(f({ query: "  retry policy ", kind: "comment", project: "p1", since: "7d" }), 0),
  { t: "kb_search", query: "retry policy since:7d", project: "p1", kinds: ["comment"], limit: 30, machines: true, by_profile: true });
assert.deepEqual(request(f({ query: "retry", machine: "laptop2" }), 0),
  { t: "kb_search", query: "retry", project: null, kinds: [], limit: 30, machines: false, machine: "laptop2", by_profile: false });
assert.equal(request(f({ query: "retry", machine: "here" }), 0).machine, "here");
// Review D3: the computer keeps a search within a row's history to that row (the page used to
// filter what was found against the first page of the history, and said "Nothing matches").
assert.deepEqual(request(f({ query: "retry", of: { t: "session", id: "s1", name: "x" } }), 0),
  { t: "kb_search", query: "retry", project: null, kinds: [], limit: 30, machines: true, session: "s1", by_profile: true });
assert.equal(request(f({ query: "retry", of: { t: "worktree", id: "w1", name: "x" } }), 0).worktree, "w1");
assert.ok(!("session" in request(f({ query: "retry" }), 0)) && !("worktree" in request(f({ query: "retry" }), 0)));
// Who wrote it: the history asks for that writer's; a search says it in the query's own word.
assert.equal(request(f({ wrote: "you" }), 0).writer, "user");
assert.equal(request(f({ wrote: "agent" }), 0).writer, "agent");
assert.ok(!("writer" in request(f(), 0)));
assert.equal(request(f({ query: "retry", since: "7d", wrote: "agent" }), 0).query, "retry since:7d wrote:agent");

// ── notes ───────────────────────────────────────────────────────────────────────────────────
assert.deepEqual(notesRequest(f()), { t: "kb_notes" });
assert.deepEqual(notesRequest(f({ project: "p1", wrote: "you" })), { t: "kb_notes", project: "p1", writer: "user" });
{
  // By what they are about: the ones about nothing first, then each project's, as they came.
  const n = (title, project_name) => ({ title, project_name });
  const groups = byProject([n("a", "web"), n("b", null), n("c", "feeder"), n("d", "web"), n("e")]);
  assert.deepEqual(groups.map(([name, list]) => [name, list.map((i) => i.title).join("")]),
    [["Global (about no project)", "be"], ["feeder", "c"], ["web", "ad"]]);
  assert.deepEqual(byProject([]), []);
}
assert.deepEqual(tagsOf(" db, decision  #api,, "), ["db", "decision", "api"]);
assert.deepEqual(tagsOf(""), []);
// A new note sends its text, and only what was filled in.
assert.deepEqual(noteRequest({ text: "we chose X" }), { t: "kb_note", text: "we chose X" });
assert.deepEqual(noteRequest({ text: "x", title: "X", project: "p1", profile: "work", tags: "db decision" }),
  { t: "kb_note", text: "x", title: "X", project: "p1", profile: "work", tags: ["db", "decision"] });
// Review D2: a note edited in the page is saved from the text it was read as, and its file
// changing on the computer meanwhile is never written over without a choice.
{
  const file = (text, version) => ({ text, version });
  // Opened: the draft is the file.
  let { draft, stale } = noteDraft(noDraft(), "k:1", file("one", "v1"));
  assert.deepEqual([draft, stale], [{ of: "k:1", text: "one", base: "v1", from: "one" }, false]);
  assert.deepEqual(saveRequest("ID", { ...draft, text: "mine" }), { t: "kb_note", addr: "ID", text: "mine", base: "v1" });
  // The same file again (the list was refreshed): nothing moves, typed or not.
  assert.equal(noteDraft({ ...draft, text: "mine" }, "k:1", file("one", "v1")).draft.text, "mine");
  // The file changed and nothing was typed: the page follows it.
  ({ draft, stale } = noteDraft(draft, "k:1", file("two", "v2")));
  assert.deepEqual([draft.text, draft.base, stale], ["two", "v2", false]);
  // It changed under what was typed: the draft is kept, still from the old text, and said stale.
  const typed = { ...draft, text: "two and mine" };
  ({ draft, stale } = noteDraft(typed, "k:1", file("three", "v3")));
  assert.deepEqual([draft.text, draft.base, stale], ["two and mine", "v2", true]);
  // Keep mine: saved from the file as it is now, knowingly over it; and no longer stale.
  const kept = keepDraft(draft, file("three", "v3"));
  assert.deepEqual(saveRequest("ID", kept), { t: "kb_note", addr: "ID", text: "two and mine", base: "v3" });
  assert.equal(noteDraft(kept, "k:1", file("three", "v3")).stale, false);
  // Another note: its own draft. A computer that says no version is written to as before.
  assert.equal(noteDraft(kept, "k:2", file("other", "v9")).draft.text, "other");
  assert.deepEqual(saveRequest("ID", noteDraft(noDraft(), "k:1", { text: "x" }).draft), { t: "kb_note", addr: "ID", text: "x" });
}
// Reading a folder: its path, and only what was changed from how the form stood.
assert.deepEqual(ingestRequest({ path: " ~/notes ", comments: true, code: false, commits: true, once: false }, TIERS),
  { t: "kb_ingest", spec: { path: "~/notes", options: {} } });
assert.deepEqual(ingestRequest({ path: "/src/docs", name: "docs", project: "feeder", profile: "work", include: "*.md, guides/**", exclude: "drafts", comments: false, code: true, commits: false, once: true }, TIERS),
  { t: "kb_ingest", spec: { path: "/src/docs", name: "docs", project: "feeder", profile: "work", options: { include: ["*.md", "guides/**"], exclude: ["drafts"], comments: false, code: true, commits: false, once: true } } });
// Review B2: the switches start where the settings have them, whatever those are: left alone
// they say nothing, moved they say the opposite of the setting.
{
  const odd = tiersOf([{ key: "kb.comments", value: false }, { key: "kb.code", value: "true" }, { key: "kb.commits", value: false }, { key: "kb.shell", value: "off" }]);
  assert.deepEqual(odd, { comments: false, code: true, commits: false });
  assert.deepEqual(tiersOf([]), TIERS, "a key the list lacks is as built in");
  assert.equal(tiersOf(null), null);
  assert.deepEqual(ingestRequest({ path: "/x", comments: false, code: true, commits: false }, odd).spec.options, {});
  assert.deepEqual(ingestRequest({ path: "/x", comments: true, code: false, commits: true }, odd).spec.options, { comments: true, code: false, commits: true });
  // Settings this device can't read, or another computer's: what the form shows is what is asked.
  assert.deepEqual(ingestRequest({ path: "/x", comments: true, code: false, commits: true }, null).spec.options, { comments: true, code: false, commits: true });
  assert.deepEqual(ingestRequest({ path: "/x", machine: "laptop2", comments: false, code: true, commits: false }, odd).spec.options, { comments: false, code: true, commits: false });
}
// On a linked machine: named in the request; this computer needs no name.
assert.equal(ingestRequest({ path: "/x", machine: "laptop2" }).machine, "laptop2");
assert.ok(!("machine" in ingestRequest({ path: "/x", machine: "" })));

// ── sources ─────────────────────────────────────────────────────────────────────────────────
assert.deepEqual(rootsRequest(), { t: "kb_roots" });
assert.deepEqual(rootsRequest("here"), { t: "kb_roots" });
assert.deepEqual(rootsRequest("laptop2"), { t: "kb_roots", machine: "laptop2" });
{
  const root = (o = {}) => ({ id: "R1", name: "docs", kind: "folder", path: "/src/docs", state: "ok", files: 12, commits: 3, chunks: 40, ...o });
  const since = () => "2m";
  // How it stands: a read under way says how far, before anything else.
  assert.equal(rootState(root({ synced_ms: 5 }), since), "read 2m ago");
  assert.equal(rootState(root(), since), "not read yet");
  assert.equal(rootState(root({ state: "syncing" }), since), "being read");
  assert.equal(rootState(root({ state: "syncing", progress: [3, 10] }), since), "reading 3 of 10");
  assert.equal(rootState(root({ progress: [0, 0] }), since), "waiting to be read");
  assert.equal(rootState(root({ state: "missing", progress: [0, 0], removing: true }), since), "being removed");
  assert.equal(rootState(root({ state: "missing" }), since), "missing");
  assert.equal(rootState(root({ state: "error" }), since), "failing");
  assert.ok(rootBad(root({ state: "missing" })) && rootBad(root({ state: "error" })) && !rootBad(root({ state: "syncing" })));
  assert.ok(rootBusy(root({ progress: [0, 0] })) && rootBusy(root({ removing: true })) && !rootBusy(root()));
  assert.equal(rootHolds(root()), "12 files, 3 commits, 40 pieces");
  assert.equal(rootHolds(root({ files: 1, commits: 0, chunks: 1 })), "1 file, 1 piece");
  // What it says of its own reading; nothing where the settings decide.
  assert.equal(rootReads(root()), "");
  assert.equal(rootReads(root({ options: { include: ["*.md"], exclude: ["drafts", "old"], comments: false, code: true, once: true } })),
    "no comments · code · only *.md · not drafts, old · read once");
  // Held, and waiting (KB6.5, KB6.7): said where a read isn't under way.
  const held = (o = {}, owner = "github.com/acme") => root({ seen_by: null, options: { facts: { held: "no profile's rules (`match`) take it", owner } }, synced_ms: 5, ...o });
  assert.equal(rootState(held(), since), "held");
  assert.equal(rootState(held({ progress: [1, 4] }), since), "reading 1 of 4");
  assert.equal(rootHeld(held()), "no profile's rules (`match`) take it");
  assert.equal(rootHeld(root()), "");
  assert.equal(rootSeen(held()), "no agent: held, no profile's rules (`match`) take it");
  assert.equal(rootSeen(root({ seen_by: "work" })), "profile work's agents");
  assert.equal(rootSeen(root({ seen_by: "all" })), "every profile's agents");
  assert.equal(rootSeen(root()), "every profile's agents");
  assert.equal(rootSeen(root({ profile: "home" })), "profile home's agents", "a daemon from before KB6");
  const waits = root({ synced_ms: 5, options: { facts: { waiting: 65 } } });
  assert.equal(rootWaiting(waits), 65);
  assert.equal(rootWaiting(root()), 0);
  assert.equal(rootState(waits, since), "65 to remove");
  // "Place them": the held ones by owner (no remote last), then the rest as listed.
  const g = placeGroups([root({ name: "a" }), held({ name: "b" }, ""), held({ name: "c" }, "github.com/zed"), held({ name: "d" }), root({ name: "e" })]);
  assert.deepEqual(g.held.map(([o, rs]) => [o, rs.map((r) => r.name)]), [["github.com/acme", ["d"]], ["github.com/zed", ["c"]], ["", ["b"]]]);
  assert.deepEqual(g.rest.map((r) => r.name), ["a", "e"]);
  assert.deepEqual(placeGroups([]), { held: [], rest: [] });
  assert.deepEqual(placeRequest("R1", "work"), { t: "kb_place", root: "R1", profile: "work" });
  assert.deepEqual(placeRequest("R1", "all", "laptop2"), { t: "kb_place", root: "R1", profile: "all", machine: "laptop2" });
  assert.deepEqual(confirmRequest("R1"), { t: "kb_sync", roots: ["R1"], confirm_removal: true });
  assert.deepEqual(confirmRequest("R1", "here"), { t: "kb_sync", roots: ["R1"], confirm_removal: true });
}
// What is kept of your shells: the commands first; what they print only where the commands
// are kept, and only after it was said what that stores.
assert.equal(shellsKept(undefined), null);
assert.equal(shellsKept(""), null);
{
  const off = shellsKept("off"), commands = shellsKept("commands"), output = shellsKept("output");
  assert.equal(off.says, "Nothing of your shells is kept.");
  assert.deepEqual(off.switches.map((w) => [w.label, w.to, !!w.ask]), [["Keep shell commands", "commands", false]]);
  assert.equal(commands.says, "Shell commands are kept, not what they print.");
  assert.deepEqual(commands.switches.map((w) => [w.label, w.to, !!w.ask]), [["Stop keeping commands", "off", false], ["Keep what they print too…", "output", true]]);
  const [title, text, yes] = commands.switches[1].ask;
  assert.equal(title, "Keep what your commands print?");
  assert.ok(text.includes("the first 2 KiB and the last 6 KiB") && text.includes("the one place where what is on your terminal is stored") && text.includes("a private shell"));
  assert.equal(yes, "Keep it");
  assert.equal(output.says, "Shell commands are kept, and what they print.");
  assert.deepEqual(output.switches.map((w) => [w.label, w.to, !!w.ask]), [["Stop keeping what they print", "commands", false], ["Stop keeping both", "off", false]]);
}
// What agents are offered at a prompt (`kb.inject`): nothing is said of it while it is off
// and nothing was offered; on, the status says so; and every offer names its session and
// what each pointer is, also once it is off again.
assert.deepEqual(offered(undefined, undefined), { says: null, rows: [] });
assert.deepEqual(offered(false, []), { says: null, rows: [] });
assert.equal(offered(true, []).says, "Agents may be given up to three pointers with a prompt (Knowledge → inject)");
{
  const offers = [{ at_ms: 5, session: "01JB", name: "fix-login", pointers: [{ addr: "k:7f3k/4", kind: "session", title: "Retry policy" }, { addr: "k:9a2c/0", kind: "note", title: null }] }];
  assert.deepEqual(offered(true, offers).rows, [{ to: "fix-login", pointers: [{ addr: "k:7f3k/4", label: "session, Retry policy" }, { addr: "k:9a2c/0", label: "note" }] }]);
  assert.equal(offered(false, offers).says, "Off now (Knowledge → inject); what was offered before is below");
  assert.equal(offered(false, offers).rows.length, 1);
}
// What a read will take, as the command says it.
assert.equal(planLine({ files: 6, documents: 3, sources: 1, comments: true, code: false, commits: true }), "6 files: 3 documents, 1 source file (comments), its commits");
assert.equal(planLine({ files: 1, documents: 0, sources: 0, comments: true, code: false, commits: false, existing: true }), "1 file (read already: looked at again)");
assert.equal(planLine({ files: 2, documents: 0, sources: 2, comments: false, code: false, commits: false }), "2 files: 2 source files (names only)");
// The agents' history: counted first (`dry_run`), with only what was picked.
assert.deepEqual(historyRequest({ agent: "", profile: "", since: "", dry: false, machine: "" }, 0, true), { t: "kb_history", dry_run: true });
assert.deepEqual(historyRequest({ agent: "codex", profile: "work", since: "30d", machine: "laptop2" }, 40 * DAY, false),
  { t: "kb_history", dry_run: false, agent: "codex", profile: "work", since_ms: 10 * DAY, machine: "laptop2" });
assert.equal(historyText({ found: 0, known: 0, old: 0, new: 0 }), "No conversations in your agents' folders");
assert.equal(historyText({ found: 12, known: 3, old: 1, new: 8 }), "12 conversations in your agents' folders: 3 kept already (or forgotten, or private), 1 too old to keep, 8 to read");
assert.equal(wroteBy({ writer: "user", agent: null }), "you");
assert.equal(wroteBy({ writer: "agent", agent: "claude@work" }), "claude@work");
assert.equal(wroteBy({ writer: "agent" }), "agent");

// ── the kinds on offer ──────────────────────────────────────────────────────────────────────
assert.deepEqual(kindsOffered([]), ["session"], "nothing that isn't kept yet");
assert.deepEqual(kindsOffered([{ kind: "session", items: 3 }, { kind: "note", items: 0 }]), ["session"]);
assert.deepEqual(kindsOffered([{ kind: "file", items: 2 }, { kind: "shell", items: 1 }]), ["session", "doc", "comment", "code", "path", "command"]);

// ── days ────────────────────────────────────────────────────────────────────────────────────
{
  // (In this device's time, whatever its zone: built from local parts.)
  const at = (y, m, d, hh = 12, mm = 0) => new Date(y, m - 1, d, hh, mm).getTime();
  const now = at(2026, 11, 19, 20);
  assert.equal(day(at(2026, 11, 19, 0, 5), now), "Today");
  assert.equal(day(at(2026, 11, 18, 23, 55), now), "Yesterday", "by the calendar, not by 24 hours");
  assert.equal(day(at(2026, 11, 17), now), "Tue 2026-11-17");
  assert.equal(day(at(2026, 1, 4), now), "Sun 2026-01-04");
  assert.equal(clock(at(2026, 11, 19, 9, 5)), "09:05");
  assert.equal(when({ ended_ms: 3, started_ms: 2, ingested_ms: 1 }), 3);
  assert.equal(when({ started_ms: 2, ingested_ms: 1 }), 2);
  assert.equal(when({ ingested_ms: 1 }), 1);
  assert.equal(when({}), 0);
}

// ── matches ─────────────────────────────────────────────────────────────────────────────────
{
  const s = "a \u0002Retry\u0003 and\na \u0002retry\u0003 \u0002policy\u0003";
  assert.deepEqual(snippetParts(s).filter((p) => p.on).map((p) => p.text), ["Retry", "retry", "policy"]);
  assert.equal(snippetParts(s).map((p) => p.text).join(""), "a Retry and a retry policy", "the marks are never shown; a newline is a space");
  assert.deepEqual(matched(s), ["retry", "policy"]);
  assert.deepEqual(matched("nothing marked"), []);
  assert.deepEqual(lit("The Retry policy retries", ["retry", "policy"]), [
    { text: "The ", on: false }, { text: "Retry", on: true }, { text: " ", on: false }, { text: "policy", on: true }, { text: " retries", on: false },
  ]);
  assert.deepEqual(lit("plain", []), [{ text: "plain", on: false }]);
  assert.deepEqual(lit("", ["x"]), []);
  // A character whose lowercase is longer: shown plain, never cut in the wrong place.
  assert.deepEqual(lit("İstanbul retry", ["retry"]), [{ text: "İstanbul retry", on: false }]);
  const chunks = [{ idx: 0, text: "Task: the Feeder" }, { idx: 1, text: "nothing" }, { idx: 4, text: "x", heading: "SPEC › the feeder" }];
  assert.deepEqual(found(chunks, " feeder "), [0, 4]);
  assert.deepEqual(found(chunks, "  "), []);
}

// ── addresses ───────────────────────────────────────────────────────────────────────────────
assert.deepEqual(split("k:7f3k/12"), { item: "k:7f3k", piece: 12 });
assert.deepEqual(split("k:7f3k"), { item: "k:7f3k", piece: null });
assert.deepEqual(split("laptop2:k:7f3k/0"), { item: "laptop2:k:7f3k", piece: 0 });
assert.equal(forgetAddr({ addr: "k:7f3k", item: { id: "01JB7F3K" } }), "01JB7F3K", "an item here, by its id");
assert.equal(forgetAddr({ addr: "laptop2:k:7f3k", item: { id: "01JB7F3K" } }), "laptop2:k:7f3k", "another machine's, by its address there");
assert.equal(conversation("session://claude/1f3d-7b16"), "1f3d-7b16");

// ── the daemon's question ───────────────────────────────────────────────────────────────────
assert.deepEqual(question("Forget 1 item: session “why? because”? The text is deleted for good. Really."),
  ["Forget 1 item: session “why? because”?", "The text is deleted for good. Really."], "a title with a question in it stays whole");
assert.deepEqual(question("Forget 2 items: session “a”, session “b”? The text is deleted."), ["Forget 2 items: session “a”, session “b”?", "The text is deleted."]);
assert.equal(question("no question here"), null);


// Review D7: keeping what commands print is asked first wherever the page switches it on: the
// Library's switch and the settings' pick say the same words.
{
  const toOutput = shellsKept("commands").switches.find((w) => w.to === "output");
  assert.equal(toOutput.ask, SHELL_OUTPUT_ASK);
  assert.ok(asksFirst("kb.shell", "output", "commands") && asksFirst("kb.shell", "output", "off"));
  assert.ok(!asksFirst("kb.shell", "output", "output") && !asksFirst("kb.shell", "commands", "output") && !asksFirst("kb.sessions", "output", ""));
}

// ── the lens (SPEC §25.10, KB6.1) ───────────────────────────────────────────────────────────
// A profile's lens is carried by every list: the search, the history, the notes, the roots;
// everything ("") carries none.
assert.equal(request(f({ query: "retry", as: "work" }), 0).profile, "work");
assert.equal(request(f({ as: "work" }), 0).profile, "work");
assert.equal(request(f({ as: "" }), 0).profile, undefined);
assert.deepEqual(notesRequest(f({ as: "work" })), { t: "kb_notes", profile: "work" });
assert.deepEqual(rootsRequest("", "work"), { t: "kb_roots", profile: "work" });
assert.deepEqual(rootsRequest("laptop2", ""), { t: "kb_roots", machine: "laptop2" });
// The address keeps it: `as=all` is everything, none means where you are.
assert.equal(lensOf("#/library?as=work"), "work");
assert.equal(lensOf("#/library/notes?as=all"), "");
assert.equal(lensOf("#/library"), null);
assert.equal(lensOf("#/library?as=a%20b"), "a b");
assert.equal(withLens("#/library/notes?as=x", "work"), "#/library/notes?as=work");
assert.equal(withLens("#/library", ""), "#/library?as=all");
// The strip: where you are first, then the others as defined, then those only kept items name.
assert.deepEqual(lensTabs("work", ["default", "work", "personal"], [null, "old", "default"]), ["work", "default", "personal", "old"]);
assert.deepEqual(lensTabs("", ["default"], []), ["default"]);
assert.deepEqual(lensTabs("default", ["default"], ["(held)", "old"]), ["default", "old"], "held is no profile");
// A tab's count is what its lens would show: its own hits and those of no profile; everything
// is all of them.
const counts = [{ profile: null, items: 4 }, { profile: "default", items: 12 }, { profile: "work", items: 3 }];
assert.equal(seenBy(counts, "work"), 7);
assert.equal(seenBy(counts, "default"), 16);
assert.equal(seenBy(counts, "commandlink"), 4);
assert.equal(seenBy(counts, ""), 19);
assert.equal(todayOf([{ profile: "work", items: 9, today: 2 }], "work"), 2);
assert.equal(todayOf(undefined, "work"), 0);
// Colours as a profile's config has them.
assert.equal(profileCss("#AABBCC"), "#aabbcc");
assert.equal(profileCss("magenta"), "magenta");
assert.equal(profileCss("1"), "#ff7b72");
assert.equal(profileCss("default"), "");
assert.equal(profileCss("rgb(1,2,3)"), "");
assert.equal(whose("work"), "@work");
assert.equal(whose(null), "@every profile");
// KB6.2, KB6.3: a GitHub account's repositories under it, its form's request, and cloning one.
{
  const r = (id, name, kind, github) => ({ id, name, kind, path: `/d/${name}`, state: "ok", files: 1, commits: 0, chunks: 1, options: github ? { github } : {} });
  const list = [
    r("R9", "acme/api", "folder", { owner: "acme", repo: "api" }),
    r("R1", "feeder", "project"),
    r("A1", "github.com/acme", "account", { owner: "Acme", only: ["api"] }),
    r("R8", "other/lone", "folder", { owner: "other", repo: "lone" }),
  ];
  assert.deepEqual(arrangeRoots(list).map((x) => x.name), ["feeder", "github.com/acme", "acme/api", "other/lone"]);
  assert.equal(repoOf(list[0]), "acme/api");
  assert.equal(repoOf(list[2]), null, "an account is no repository");
  assert.equal(accountTakes({ owner: "a" }), "Every repository (not archived ones or forks)");
  assert.equal(accountTakes({ owner: "a", only: ["x"], except: ["y"] }), "Only x, not y");
  const repos = reposDir("/d/kb/notes");
  assert.equal(repos, "/d/kb/repos");
  assert.equal(reposDir(""), null);
  assert.equal(repoOfUri("file:///d/kb/repos/acme/api/docs/x.md", repos), "acme/api");
  assert.equal(repoOfUri("file:///d/kb/repos/acme/.api.part-1/x.md", repos), null);
  assert.equal(repoOfUri("file:///src/app/README.md", repos), null);
  assert.equal(repoOfUri("session://x", repos), null);
  // A folder of yours that is only called kb/repos is no clone of ptyro's.
  assert.equal(repoOfUri("file:///home/me/kb/repos/acme/api/x.md", repos), null);
  assert.equal(repoOfUri("file:///d/kb/reposx/acme/api/x.md", repos), null);
  assert.equal(repoOfUri("file:///d/kb/repos/acme/api/x.md", null), null, "where they are isn't known yet");
  // The form's defaults send nothing but the account; what was changed is sent.
  assert.deepEqual(accountRequest({ owner: " gh:acme ", only: "", except: "", profile: "", comments: true, code: false, commits: true }, TIERS),
    { t: "kb_ingest", spec: { path: "gh:acme", options: { github: { owner: "acme", only: [], except: [] } } } });
  assert.deepEqual(accountRequest({ owner: "acme", only: "api, web", except: "old", profile: "work", comments: false, code: true, commits: true, machine: "laptop2" }, TIERS),
    { t: "kb_ingest", spec: { path: "gh:acme", profile: "work", options: { github: { owner: "acme", only: ["api", "web"], except: ["old"] }, comments: false, code: true, commits: true } }, machine: "laptop2" });
  assert.throws(() => accountRequest({ owner: "acme/x" }), /isn't a GitHub account/);
  // Every repository: `--all` (with Not these: all but those).
  assert.deepEqual(accountRequest({ owner: "acme", only: "", except: "old", profile: "", all: true }, TIERS),
    { t: "kb_ingest", spec: { path: "gh:acme", options: { github: { owner: "acme", only: [], except: ["old"], all: true } } } });
  // Which files of every repository, and once: as a folder's.
  assert.deepEqual(accountRequest({ owner: "acme", include: "docs/**, *.md", exclude: "vendor/**", once: true }, TIERS).spec.options,
    { github: { owner: "acme", only: [], except: [] }, include: ["docs/**", "*.md"], exclude: ["vendor/**"], once: true });
  assert.deepEqual(cloneRequest({ repo: "acme/api" }, true), { t: "project_clone", repo: "acme/api", into: null, workspace: null, pin: null, plan: true });
  assert.deepEqual(cloneRequest({ repo: " acme/api ", into: "~/code", workspace: "main", pin: "" }),
    { t: "project_clone", repo: "acme/api", into: "~/code", workspace: "main", pin: null, plan: false });
  // "None" clones it unpinned, whatever the computer would pin it to.
  assert.deepEqual(cloneRequest({ repo: "acme/api", pin: NO_PIN }),
    { t: "project_clone", repo: "acme/api", into: null, workspace: null, pin: null, plan: false, no_pin: true });
  assert.equal(cloneRequest({ repo: "acme/api", pin: "work" }).no_pin, undefined);
}
// A tab says what its list would show: up to a full list, then `+`. Another machine's search
// alone has no counts of this computer's.
assert.equal(LIST, 30);
assert.equal(countLabel(0), "0");
assert.equal(countLabel(29), "29");
assert.equal(countLabel(30), "30+");
assert.equal(countLabel(250), "30+");
assert.equal(request(f({ query: "retry" }), 0).by_profile, true);
assert.equal(request(f({ query: "retry", machine: "here" }), 0).by_profile, true);
assert.equal(request(f({ query: "retry", machine: "laptop2" }), 0).by_profile, false);
assert.equal(request(f({ query: "retry" }), 0).limit, LIST);

console.log("ok");
