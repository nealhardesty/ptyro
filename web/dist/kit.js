// What every view shares: the DOM helper, sheets (the web's dialogs and menus), forms, and the
// hooks the app wires up (re-render, toast, header). No dependencies.
import { conn } from "./conn.js";
export function h(tag, attrs = {}, ...kids) {
    const el = document.createElement(tag);
    for (const [k, v] of Object.entries(attrs)) {
        if (k.startsWith("on") && typeof v === "function")
            el.addEventListener(k.slice(2), v);
        else if (k === "class")
            el.className = v;
        else if (v === true)
            el.setAttribute(k, "");
        else if (v !== false && v != null)
            el.setAttribute(k, String(v));
    }
    for (const c of kids)
        if (c)
            el.append(c);
    return el;
}
export function ago(ms) {
    const s = Math.max(0, Math.round((Date.now() - ms) / 1000));
    if (s < 60)
        return `${s}s`;
    if (s < 3600)
        return `${Math.floor(s / 60)}m`;
    if (s < 86400)
        return `${Math.floor(s / 3600)}h`;
    return `${Math.floor(s / 86400)}d`;
}
/// Make `kids` the children of `parent`, in order, without moving nodes already there in that
/// order (a moved node loses focus and composition).
export function patch(parent, kids) {
    const keep = new Set(kids);
    for (const c of [...parent.childNodes])
        if (!keep.has(c))
            c.remove();
    let at = parent.firstChild;
    for (const k of kids) {
        if (k === at) {
            at = at.nextSibling;
            continue;
        }
        parent.insertBefore(k, at);
    }
}
/// How long a press holds the page back at most (a long press, a drag that never ends).
export const HELD_MS = 1000;
/// A press in progress (a pointer down anywhere) holds back drawing the page again: drawn now,
/// the control under the pointer would be a new one and the click on it lost (the release lands
/// on another element). What waited is drawn once, after the release and its click, or once the
/// press has been held HELD_MS.
export class PressGate {
    draw;
    now;
    down = 0;
    waiting = false;
    timer;
    constructor(draw, now = () => Date.now()) {
        this.draw = draw;
        this.now = now;
    }
    pressed() { this.down = this.now(); }
    released() {
        this.down = 0;
        if (!this.waiting)
            return;
        clearTimeout(this.timer);
        this.waiting = false;
        // (After the click, which the same release dispatches.)
        this.timer = setTimeout(this.draw, 0);
    }
    /// True when a draw must wait (it happens later by itself).
    hold() {
        const held = this.now() - this.down;
        if (!this.down || held >= HELD_MS)
            return false;
        if (!this.waiting) {
            this.waiting = true;
            this.timer = setTimeout(() => { this.waiting = false; this.draw(); }, HELD_MS - held);
        }
        return true;
    }
}
// ── actions: the controls, by name, and their tooltips ────────────────────────────────────
const tips = {};
/// Register a module's `ACTIONS` and get its typed `tip`. The Web column of docs/parity.md names
/// these, and `make parity` checks every name it uses is registered in some module's `ACTIONS`.
export function actions(a) {
    Object.assign(tips, a);
    return (k) => a[k];
}
/// Another module's action, by name.
export const tipOf = (k) => tips[k] ?? "";
// ── hooks the app sets ──────────────────────────────────────────────────────────────────────
export const ui = {
    render: () => { },
    toast: (_text) => { },
    /// A request refused: its message, with what fixes it where there is one (BOOT9: an agent that
    /// isn't installed offers setup), else a toast.
    fail: (text) => ui.toast(text),
    /// A page's top bar: the title, a back arrow, and extra controls on its right.
    header: (title, _back, ..._extra) => h("header", {}, h("h1", {}, title)),
    /// Turn notifications on for this device.
    push: () => { },
    /// Forget this device's pairing.
    forget: () => { },
    /// Make a link that pairs this iPhone's or iPad's Home Screen app (its own sign-in).
    pairHomeScreen: () => { },
    /// Whether that's offered here: Safari on an iPhone or iPad, not the Home Screen app.
    homeScreenOffer: () => false,
};
export const views = new Map();
// ── polling: data that changes without an event ─────────────────────────────────────────────
const polls = new Map();
/// Call `fn` every `ms` while the page is the one that asked (any other page clears it).
export function poll(name, fn, ms = 4000) {
    if (polls.has(name))
        return;
    polls.set(name, window.setInterval(() => { if (document.visibilityState === "visible")
        fn(); }, ms));
}
window.addEventListener("hashchange", () => { for (const t of polls.values())
    clearInterval(t); polls.clear(); });
// ── asking the daemon ───────────────────────────────────────────────────────────────────────
export const errText = (e) => e?.message || String(e);
export const fixOf = (e) => e?.fix;
/// `req` again with `f` said, where the request keeps that field; `null` when it has none.
export function withFix(req, f) {
    const r = JSON.parse(JSON.stringify(req));
    for (const o of [r, r.opts]) {
        if (o && typeof o === "object" && f.fix in o) {
            o[f.fix] = true;
            return r;
        }
    }
    return null;
}
/// Run a request; on failure toast why and resolve `undefined`. A refusal with a way through
/// asks whether to take it, and resolves with what that answered (so the caller goes on).
export async function ask(req, ok) {
    try {
        const r = await conn.request(req);
        if (ok)
            ui.toast(ok);
        return r;
    }
    catch (e) {
        const f = fixOf(e), again = f && withFix(req, f);
        if (f && again)
            return (await confirmed(f.label, errText(e), f.label)) ? ask(again, ok) : undefined;
        ui.fail(errText(e));
        return undefined;
    }
}
/// A keyed cache of loaded data for views, which render synchronously: `get` returns what's
/// loaded (and starts loading what isn't, re-rendering when it arrives); `reload` forgets it.
export class Cache {
    fetcher;
    data = new Map();
    loading = new Set();
    errors = new Map();
    /// Bumped when a key is forgotten or replaced: a reply to an older fetch is dropped.
    gen = new Map();
    constructor(fetcher) {
        this.fetcher = fetcher;
    }
    start(key, keepErrors) {
        this.loading.add(key);
        const g = (this.gen.get(key) ?? 0) + 1;
        this.gen.set(key, g);
        this.fetcher(key).then((v) => { if (this.gen.get(key) === g) {
            this.data.set(key, v);
            if (keepErrors)
                this.errors.delete(key);
        } }, (e) => { if (this.gen.get(key) === g && !keepErrors)
            this.errors.set(key, errText(e)); })
            .finally(() => { if (this.gen.get(key) === g)
            this.loading.delete(key); ui.render(); });
    }
    get(key) {
        if (!this.data.has(key) && !this.loading.has(key) && !this.errors.has(key) && conn.state === "open")
            this.start(key, false);
        return this.data.get(key);
    }
    error(key) { return this.errors.get(key); }
    set(key, v) { this.data.set(key, v); this.gen.set(key, (this.gen.get(key) ?? 0) + 1); }
    /// Fetch `key` again, keeping what's shown until the new data arrives (no flicker).
    refresh(key) {
        if (this.loading.has(key) || conn.state !== "open")
            return;
        this.start(key, true);
    }
    /// Forget `key` (everything without one) and load again. A fetch still in flight is ignored
    /// when it lands, so it can't put the data from before the change back.
    reload(key) {
        const keys = key === undefined ? [...new Set([...this.data.keys(), ...this.loading, ...this.errors.keys()])] : [key];
        for (const k of keys) {
            this.gen.set(k, (this.gen.get(k) ?? 0) + 1);
            this.loading.delete(k);
            this.data.delete(k);
            this.errors.delete(k);
        }
        ui.render();
    }
}
/// What a cached value shows while it loads, or when it failed.
export function pending(c, key, what = "Loading…") {
    const err = c.error(key);
    if (err)
        return h("p", { class: "empty err" }, err, " ", h("button", { class: "small", onclick: () => c.reload(key) }, "Retry"));
    return c.get(key) === undefined ? h("p", { class: "empty" }, what) : null;
}
let openSheets = [];
const FOCUSABLE = "a[href], button:not([disabled]), input:not([disabled]):not([type=hidden]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex='-1'])";
/// A dialog that slides up on a phone and sits in the middle on a desktop. It lives outside the
/// page (so re-renders leave it alone) and closes on Esc or a tap outside it. Focus moves into
/// it and comes back to where it was; the page behind is inert while it is open, and Tab stays inside.
export function sheet(title, body, foot = []) {
    const scrim = h("div", { class: "scrim" });
    const el = h("div", { class: "sheet", role: "dialog", "aria-modal": "true", "aria-label": title }, h("div", { class: "sheet-head" }, h("h2", {}, title), h("button", { class: "icon", "aria-label": "Close", onclick: () => s.close() }, "✕")), h("div", { class: "sheet-body" }, ...body), foot.length ? h("div", { class: "sheet-foot" }, ...foot) : null);
    scrim.append(el);
    const before = document.activeElement;
    const closers = [];
    const onKey = (e) => {
        if (openSheets[openSheets.length - 1] !== s)
            return;
        if (e.key === "Escape") {
            s.close();
            return;
        }
        if (e.key === "Tab") {
            const f = [...el.querySelectorAll(FOCUSABLE)].filter((x) => x.offsetParent !== null);
            if (!f.length)
                return;
            const first = f[0], last = f[f.length - 1];
            if (e.shiftKey && (document.activeElement === first || !el.contains(document.activeElement))) {
                e.preventDefault();
                last.focus();
            }
            else if (!e.shiftKey && (document.activeElement === last || !el.contains(document.activeElement))) {
                e.preventDefault();
                first.focus();
            }
        }
    };
    const s = {
        el: scrim,
        close: () => {
            if (!openSheets.includes(s))
                return;
            scrim.remove();
            document.removeEventListener("keydown", onKey);
            openSheets = openSheets.filter((x) => x !== s);
            setInert(openSheets.length > 0);
            if (before?.isConnected)
                before.focus();
            for (const f of closers.splice(0))
                f();
        },
        onClose: (fn) => { closers.push(fn); },
    };
    scrim.addEventListener("mousedown", (e) => { if (e.target === scrim)
        s.close(); });
    document.addEventListener("keydown", onKey);
    document.body.append(scrim);
    openSheets.push(s);
    setInert(true);
    // Into the first field, else its first button (a menu, a confirmation).
    requestAnimationFrame(() => {
        if (!openSheets.includes(s) || el.contains(document.activeElement))
            return;
        (el.querySelector("input:not([type=checkbox]), textarea, select") ?? el.querySelector(".sheet-body button, .sheet-foot .primary, .sheet-foot button") ?? el.querySelector(FOCUSABLE))?.focus();
    });
    return s;
}
/// The page behind a sheet can't be reached while one is open (focus, screen readers).
function setInert(on) {
    const app = document.getElementById("app");
    if (!app)
        return;
    if (on)
        app.setAttribute("inert", "");
    else
        app.removeAttribute("inert");
}
// A sheet belongs to the page it was opened on.
window.addEventListener("hashchange", () => { for (const s of [...openSheets])
    s.close(); });
/// A list of things to do; choosing one closes the sheet and runs it. Falsy entries are skipped,
/// so a menu can say `cond && {…}`.
export function menu(title, items) {
    const list = items.filter(Boolean);
    const s = sheet(title, [h("div", { class: "menu" }, ...(list.length ? list.map((it) => h("button", {
            class: it.danger ? "danger" : "", disabled: it.disabled, title: it.title,
            onclick: () => { s.close(); void it.run(); },
        }, h("span", {}, it.label), it.hint ? h("small", {}, it.hint) : null)) : [h("p", { class: "empty" }, "Nothing to do here.")]))]);
    return s;
}
/// Ask before doing something that can't be undone.
export function confirm(title, message, label, run, danger = true) {
    const s = sheet(title, [h("p", { class: "confirm" }, message)], [
        h("button", { onclick: () => s.close() }, "Cancel"),
        h("button", { class: danger ? "deny" : "primary", onclick: () => { s.close(); void run(); } }, label),
    ]);
    return s;
}
/// `confirm`, as a question: true when its button was pressed, false however else it closed.
export function confirmed(title, message, label, danger = true) {
    return new Promise((ok) => {
        let said = false;
        const s = confirm(title, message, label, () => { said = true; ok(true); }, danger);
        // Cancel, Esc, ✕ and a tap outside all answer "no" (after the button's own handler had its turn).
        s.onClose(() => setTimeout(() => { if (!said)
            ok(false); }, 0));
    });
}
/// Show text (a command's output, a file) in a sheet, with a copy button.
export function textSheet(title, text) {
    return sheet(title, [h("pre", { class: "block" }, text || "(empty)")], [
        h("button", { onclick: () => void navigator.clipboard?.writeText(text).then(() => ui.toast("Copied"), () => ui.toast("Couldn't copy")) }, "Copy"),
    ]);
}
// ── forms ───────────────────────────────────────────────────────────────────────────────────
/// What a name field says under itself (`names::TYPED_HINT` in ptyro-core, word for word).
export const NAME_HINT = "A space or other odd character becomes - (a-z 0-9 . _ -)";
/// `[ui] confirm_kill` (default on), from the user settings' entries: whether Stop, Kill, and
/// Stop and remove ask first. A device that may not read the config always asks.
export function confirmsKill(scope, entries) {
    if (scope !== "full")
        return true;
    const e = entries?.find((x) => x.key === "ui.confirm_kill");
    return !e || String(e.value) !== "false";
}
/// What a project-name field says under itself (`names::SLUG_HINT`, word for word).
export const SLUG_HINT = "A space or other odd character becomes - (a-z 0-9 -)";
/// What a name can't hold becomes `-` as it is typed, and what it can't start with is dropped
/// at the start (the same rule as `names::typed` and `names::slug_typed` in ptyro-core).
export function slugify(kind, raw) {
    let out = "";
    for (const c of raw) {
        if (kind === "project") {
            const l = c.toLowerCase();
            if (out === "" && !/^[a-z0-9]$/.test(l))
                continue;
            out += /^[a-z0-9-]$/.test(l) ? l : "-";
        }
        else {
            const l = c.toLowerCase();
            if (out === "" && !/^[a-z0-9_]$/.test(l))
                continue;
            const bad = !/^[a-z0-9._-]$/.test(l) || (l === "." && out.endsWith("."));
            out += bad ? "-" : l;
        }
    }
    return out;
}
/// Keep `box` as a name while it is typed into. The cursor stays after what was
/// before it: slugify never looks ahead, so the text before the cursor, slugified, is where the
/// cursor goes (in UTF-16 units, as an emoji turned into one `-` shrinks).
export function slugInput(box, kind) {
    box.addEventListener("input", () => {
        const fixed = slugify(kind, box.value);
        if (fixed === box.value)
            return;
        const at = slugify(kind, box.value.slice(0, box.selectionStart ?? box.value.length)).length;
        box.value = fixed;
        box.setSelectionRange(at, at);
    });
}
/// A form in a sheet. `go` gets the values; if it throws, the message shows in the form and the
/// sheet stays; if it returns, the sheet closes. Empty text fields are left out of the values.
/// `input(key)` is a field's element, for a form whose fields follow each other.
export function form(title, fields, label, go, opts = {}) {
    const inputs = new Map();
    const groups = new Map();
    const rows = fields.map((f) => {
        let input;
        if (f.type === "checks") {
            const boxes = f.options.map((o) => { const [v, l] = typeof o === "string" ? [o, o] : o; const c = h("input", { type: "checkbox", value: v }); c.checked = !!f.value?.includes(v); return [c, l]; });
            groups.set(f.key, boxes.map(([c]) => c));
            return h("div", { class: "field", role: "group", "aria-label": f.label }, h("span", {}, f.label), ...boxes.map(([c, l]) => h("label", { class: "field check" }, c, h("span", {}, l))), f.hint ? h("small", {}, f.hint) : null);
        }
        if (f.type === "textarea") {
            input = h("textarea", { rows: f.rows ?? 4, placeholder: f.placeholder, autocapitalize: "off" });
            input.value = f.value ?? "";
        }
        else if (f.type === "select") {
            input = h("select", {}, ...f.options.map((o) => { const [v, l] = typeof o === "string" ? [o, o] : o; return h("option", { value: v }, l); }));
            input.value = f.value ?? (typeof f.options[0] === "string" ? f.options[0] : f.options[0][0]);
        }
        else if (f.type === "check") {
            input = h("input", { type: "checkbox" });
            input.checked = !!f.value;
        }
        else {
            input = h("input", { type: f.type ?? "text", placeholder: f.placeholder, autocapitalize: "off", autocomplete: "off", spellcheck: "false", inputmode: f.type === "number" ? "numeric" : undefined });
            input.value = f.value == null ? "" : String(f.value);
            if (f.slug)
                slugInput(input, f.slug);
        }
        inputs.set(f.key, input);
        return f.type === "check"
            ? h("label", { class: "field check" }, input, h("span", {}, f.label), f.hint ? h("small", {}, f.hint) : null)
            : h("label", { class: "field" }, h("span", {}, f.label), input, f.hint ? h("small", {}, f.hint) : null);
    });
    const err = h("p", { class: "form-err" });
    const submit = h("button", { class: opts.danger ? "deny" : "primary" }, label);
    let busy = false;
    const run = async () => {
        // A second Enter or tap while the first is being answered does nothing.
        if (busy)
            return;
        const v = {};
        for (const f of fields) {
            if (f.type === "checks") {
                const on = groups.get(f.key).filter((c) => c.checked).map((c) => c.value);
                if (!on.length && f.required) {
                    err.textContent = `Pick at least one: ${f.label}.`;
                    groups.get(f.key)[0]?.focus();
                    return;
                }
                v[f.key] = on;
                continue;
            }
            const i = inputs.get(f.key);
            if (f.type === "check")
                v[f.key] = i.checked;
            else if (i.value.trim() !== "" || f.type === "select")
                v[f.key] = i.value.trim();
            else if ("required" in f && f.required) {
                err.textContent = `${f.label} is needed.`;
                i.focus();
                return;
            }
        }
        err.textContent = "";
        busy = true;
        submit.disabled = true;
        try {
            await go(v);
            s.close();
        }
        catch (e) {
            err.textContent = errText(e);
            submit.disabled = false;
        }
        finally {
            busy = false;
        }
    };
    submit.addEventListener("click", () => void run());
    const more = rows.filter((_, i) => fields[i].more);
    const fold = more.length ? h("details", { class: "more" }, h("summary", { style: "cursor: pointer; color: var(--muted)" }, "More options"), h("div", { style: "display: grid; gap: 12px; padding-top: 10px" }, ...more)) : null;
    const s = sheet(title, [opts.intro ? h("p", { class: "intro" }, opts.intro) : null, ...rows.filter((_, i) => !fields[i].more), fold, err], [h("button", { onclick: () => s.close() }, "Cancel"), submit]);
    // Enter in a single-line field submits.
    s.el.addEventListener("keydown", (e) => {
        const t = e.target;
        if (e.key === "Enter" && t instanceof HTMLInputElement && t.type !== "checkbox" && !e.isComposing) {
            e.preventDefault();
            void run();
        }
    });
    requestAnimationFrame(() => s.el.querySelector("input:not([type=checkbox]), textarea")?.focus());
    return Object.assign(s, { input: (key) => inputs.get(key) });
}
/// A profile select's options: the profiles that live on `machine` (`null`: this one), by the
/// name their machine knows them by (a request about another machine's workspace or worktree
/// names its profile bare), labelled with their label.
export function profileChoices(profiles, machine) {
    return profiles.filter((p) => (p.machine ?? null) === machine).map((p) => {
        const bare = machine && p.name.startsWith(`${machine}:`) ? p.name.slice(machine.length + 1) : p.name;
        return [bare, p.label && p.label !== bare ? `${bare} (${p.label})` : bare];
    });
}
/// A line of arguments as words: spaces split them, except inside '…' or "…" (`--model "x y"`).
export function argWords(line) {
    const out = [];
    for (const m of line.matchAll(/"([^"]*)"|'([^']*)'|(\S+)/g))
        out.push(m[1] ?? m[2] ?? m[3]);
    return out;
}
/// The profile a new workspace starts with: the one named like it, else `default`.
export const profileFor = (names, workspace) => names.includes(workspace) ? workspace : "default";
/// The word a status is shown as: the selectors' and the CLI's (`error`; the wire says `errored`).
export const statusWord = (st) => (st === "errored" ? "error" : st);
// ── small parts ─────────────────────────────────────────────────────────────────────────────
export const badge = (text, kind = "") => h("span", { class: `badge ${kind}` }, text);
/// A titled block on a detail page.
export function section(title, ...kids) {
    return h("section", { class: "block-sec" }, h("h3", {}, title), ...kids);
}
/// A row of buttons.
export const bar = (...kids) => h("div", { class: "bar" }, ...kids);
/// `label: value` lines.
export function facts(rows) {
    return h("dl", { class: "facts" }, ...rows.filter(([, v]) => v != null && v !== false && v !== "").flatMap(([k, v]) => [h("dt", {}, k), h("dd", {}, v)]));
}
/// A tappable row: a title, a line under it, something on the right.
export function row(title, sub, right, opts = {}) {
    const kids = [h("div", { class: "main" }, h("div", { class: "name" }, title), sub ? h("div", { class: "sub" }, sub) : null), right ? h("div", { class: "right" }, right) : null];
    if (opts.href)
        return h("a", { class: `row ${opts.cls ?? ""}`, href: opts.href }, ...kids);
    return h("div", { class: `row ${opts.cls ?? ""} ${opts.onclick ? "tap" : ""}`, onclick: opts.onclick }, ...kids);
}
/// Save text as a file on this device.
export function download(name, text, type = "text/plain") {
    const url = URL.createObjectURL(new Blob([text], { type }));
    const a = h("a", { href: url, download: name });
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(url), 10_000);
}
/// Go to a route.
export const go = (hash) => { location.hash = hash; };
export const enc = encodeURIComponent;
/// `decodeURIComponent` that never throws: a malformed escape in a route (`%E0%A4%A`) is kept as typed.
export function safeDecode(s) {
    try {
        return decodeURIComponent(s);
    }
    catch {
        return s;
    }
}
/// An address that came from data (a PR link, a check's log, a message): only `http(s)://` is ever
/// followed. Anything else (`javascript:`, `data:`) is `null`, so it can't become a link.
export function webHref(u) {
    if (typeof u !== "string")
        return null;
    try {
        const url = new URL(u);
        return url.protocol === "https:" || url.protocol === "http:" ? url.href : null;
    }
    catch {
        return null;
    }
}
/// Same as `webHref` (the name the rest of the app reaches for).
export const safeHref = webHref;
/// `window.open` for a data-derived address, with the same rule as `webHref`.
export function openWeb(u) {
    const href = webHref(u);
    if (href)
        window.open(href, "_blank", "noopener,noreferrer");
}
/// Run `fn` once at a time: while one call is in flight, others return `undefined` (a double tap,
/// a second Enter). Wrap a form's or a button's handler with it.
export function once(fn) {
    let busy = false;
    return async (...a) => {
        if (busy)
            return undefined;
        busy = true;
        try {
            return await fn(...a);
        }
        finally {
            busy = false;
        }
    };
}
// ── pairing an iPhone's or iPad's Home Screen app ───────────────────────────────────────────
/// The pairing code in what was pasted: a link from `ptyro pair` (`…/#pair=ptp_…`) or the bare
/// code. Null when there is none.
export function pairCodeIn(text) {
    const m = text.trim().match(/[#&?]pair=([A-Za-z0-9_\-]+)/) ?? text.trim().match(/^(ptp_[A-Za-z0-9_\-]+)$/);
    return m ? m[1] : null;
}
/// An iPhone or iPad, from its user agent. iPadOS calls itself a Mac; a Mac has no touch screen.
export function isIos(ua, touchPoints) {
    return /iPhone|iPad|iPod/.test(ua) || (/Macintosh/.test(ua) && touchPoints > 1);
}
/// The name a Home Screen app is paired as: its own device, so pairing it never replaces Safari's.
export function homeAppName(ua) {
    return /iPhone|iPod/.test(ua) ? "iphone-app" : "ipad-app";
}
