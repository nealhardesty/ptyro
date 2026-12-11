// A real terminal in the web (ROADMAP WEB1.8). The daemon already emulates the program's
// terminal and sends row deltas, so this draws them (only the rows that changed) and adds what a
// viewer lacked: every key goes to the session as it is pressed (the daemon encodes it against
// the program's own modes), paste, IME and soft keyboards, a key row with sticky Ctrl and Alt,
// the mouse when the program asks for it, scrollback, selection and copy, OSC 52, and a size
// that follows this screen when the person asks. No dependencies (SPEC §16.4, §20).
import { css, F } from "./color.js";
import { READABLE_PX, cellAt, clampPx, docOf, findIn, fitCells, fitPx, fitted, lastUsed, maxOffset, otherView, pinchZoom, selText, span, splitPan, switchLabel, urlAt, viewBadge, windowOf, wordAt } from "./grid.js";
import { ordered } from "./grid.js";
import { MOD, MOUSE, Sticky, Typist, keyInput, mouseInput, pasteInput } from "./keys.js";
import { actions, form, h, menu, sheet } from "./kit.js";
import { describe, lostTitle, mask } from "./outbox.js";
import { Predictor } from "./predict.js";
const ACTIONS = {
    "term.type": "Type straight into the session: every key goes to it as you press it. With a keyboard just type (the terminal has the keys when the page opens); on a phone tap ⌨ Type or the screen",
    "term.keys": "Keys a phone's keyboard lacks: Esc, Tab, Ctrl and Alt (tap once for the next key, twice to hold), arrows, F-keys",
    "term.scroll": "Scroll back through the session's history: the wheel, or drag",
    "term.select": "Select text: long-press and drag, or drag with a mouse; double-click a word, triple-click a line",
    "term.copy": "Copy the selection",
    "term.paste": "Paste this device's clipboard into the session",
    "term.mouse": "Send clicks, drags and the wheel to the program, when it asks for the mouse (hold Shift to select instead)",
    "term.resize": "Make the session this screen's size (for everyone attached; the last to type decides)",
    "term.options": "Terminal options: text size, fit, follow the cursor, the keyboard, plain keys, predicted typing",
    "term.plain": "Plain keys: the keyboard sends letters exactly as pressed, with no suggestions or autocorrect; most keyboards then hide the microphone too, so dictation is off",
    "term.dictation": "Dictated text waits here, dim, until you pause; then it goes to the session as one paste (a spoken new line never presses Enter). ✕ drops it",
    "term.zoom": "Zoom the text: pinch (or Ctrl and the wheel); tap with two fingers to switch between fitting the width and full size",
    "term.find": "Find text in the session's history and screen; ↑ and ↓ go to the previous and next",
    "term.history": "An agent's history, two ways: its conversation (your prompts, its replies, each tool call with its output, from its transcript) or the terminal's own lines. The badge says which you're reading; its button shows the other",
    "term.link": "Open the link under the pointer (Ctrl or Cmd and click, or select it and tap Open)",
    "term.predict": "Predict typing: on a slow connection what you type shows at once, underlined, until the session's own echo confirms it; a wrong guess vanishes at once. Auto shows it only while the echo is slow and only after the session has echoed what you typed (so a password never shows); off never. It never changes what is sent",
    "term.waiting": "Keys typed while the connection is down wait here and go once it is back, each exactly once; if it was down more than 5 seconds, or the session changed meanwhile (a new question, a command started or finished), they are not sent and you are told, with a way to see them and type them again",
};
export const tip = actions(ACTIONS);
const FAMILY = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace";
const store = {
    get: (k, d) => { try {
        return localStorage.getItem(`ptyro.term.${k}`) ?? d;
    }
    catch {
        return d;
    } },
    set: (k, v) => { try {
        localStorage.setItem(`ptyro.term.${k}`, v);
    }
    catch { /* private window */ } },
};
export class Term {
    host;
    el;
    wrap;
    canvas;
    /// The hidden field that takes the keys: a textarea, or with plain keys a password input
    /// (the one kind of field keyboards don't predict, correct or dictate into).
    input;
    keybar;
    live;
    bar;
    badge;
    /// Keys waiting to be sent, and the last that weren't (WEB2.3).
    waitEl;
    lostEl;
    lostText;
    sticky = new Sticky();
    stickyBtns = new Map();
    /// Automatic, fitted to the width, or a size of its own: this device's choice (SPEC §16.4).
    zoom = zoomOf(store.get("zoom", ""), store.get("fit", ""));
    size = clampPx(+store.get("px", "13") || 13);
    follow = store.get("follow", "1") === "1";
    mouseApp = store.get("mouse", "1") === "1";
    match = false;
    keyboard = store.get("keyboard", "1") === "1";
    plain = store.get("plain", "0") === "1";
    typing = false;
    origSize = null;
    /// Scrolled back: the frozen document and how many rows up from the bottom the window is.
    doc = null;
    offset = 0;
    fetching = null;
    /// Which history scrolling back asks for: the daemon's pick until the badge's button chose.
    want = "auto";
    /// Which history this is (an agent's conversation, or the terminal), and a button for the other.
    viewEl;
    sel = null;
    /// The last thing searched for: the selection bar offers ↑ and ↓ while it is on.
    query = "";
    /// New output arrived while the view was frozen or scrolled back.
    stale = false;
    // drawing state
    drawn = [];
    drawnSel = [];
    geo = { cw: 0, ch: 0, px: 0, cols: 0, rows: 0, dpr: 0, bg: "", fg: "" };
    raf = 0;
    full = true;
    /// What painting costs, for the spike (SPEC §20) and anyone measuring on their own phone:
    /// `localStorage["ptyro.debug"] = "1"` then `ptyroTerm.stats` in the console.
    stats = { paints: 0, rows: 0, ms: 0, worst: 0, full: 0 };
    fling = 0;
    /// Soft keyboards, compositions and dictation: what the field's changes send (keys.ts).
    typist;
    typeTimer = 0;
    /// Held text (dictation, an input method's composition), dim at the cursor until it is sent.
    pending;
    pendingText;
    /// Held text is showing: nothing is predicted while it waits.
    held = false;
    /// Predicted echo (WEB2.4, `predict.ts`): typed text drawn at once on a slow link, a layer over
    /// the confirmed screen; never part of what is sent.
    predict;
    predictTimer = 0;
    /// The outbox's lost keys as last seen: a new refusal wipes the predictions.
    lostSeen = 0;
    constructor(host) {
        this.host = host;
        this.canvas = h("canvas", { class: "term", title: tip("term.type") });
        this.wrap = h("div", { class: "term-wrap" }, this.canvas);
        this.input = this.makeInput();
        this.pendingText = h("span", { class: "t" });
        this.pending = h("div", { class: "term-pending", title: tip("term.dictation") }, this.pendingText, h("button", { class: "x", title: "Don't send this", "aria-label": "Don't send this", onpointerdown: (e) => e.preventDefault(), onclick: () => { this.typist.discard(); this.focus(); } }, "✕"));
        this.pending.hidden = true;
        this.predict = new Predictor({
            now: () => performance.now(),
            later: (ms) => { clearTimeout(this.predictTimer); this.predictTimer = window.setTimeout(() => this.guard(() => this.predict.tick(this.look())), ms); },
        });
        this.predict.mode = store.get("predict", "auto") === "off" ? "off" : "auto";
        this.typist = new Typist({
            value: () => this.input.value,
            clear: () => { this.input.value = ""; },
            key: (k, sticky) => this.sendKey(k, sticky),
            paste: (t) => { if (this.host.canType()) {
                if (this.doc)
                    this.goLive();
                this.sendInput(pasteInput(t));
            } },
            preview: (t, why) => this.showPending(t, why),
            sticky: () => this.sticky.mods,
            bracketed: () => !!this.host.screen()?.modes.bracketed_paste,
            // A phone's or tablet's own keyboard: its compositions are the word being typed.
            soft: () => matchMedia("(pointer: coarse)").matches,
            now: () => performance.now(),
            later: (ms) => { clearTimeout(this.typeTimer); this.typeTimer = window.setTimeout(() => this.typist.tick(), ms); },
        });
        this.live = h("button", { class: "term-live", title: tip("term.scroll"), onclick: () => this.goLive() }, "↓ Live");
        this.live.hidden = true;
        this.bar = h("div", { class: "term-sel" });
        this.bar.hidden = true;
        this.badge = h("div", { class: "term-badge" });
        this.badge.hidden = true;
        this.viewEl = h("div", { class: "term-view", title: tip("term.history") });
        this.viewEl.hidden = true;
        this.waitEl = h("div", { class: "term-wait", role: "status", "aria-live": "polite", title: tip("term.waiting") });
        this.waitEl.hidden = true;
        this.lostText = h("span", { class: "t" });
        const keep = (e) => e.preventDefault();
        this.lostEl = h("div", { class: "term-lost", role: "alert" }, this.lostText, h("button", { class: "small", onpointerdown: keep, onclick: () => this.showLost() }, "Show"), h("button", { class: "x", "aria-label": "Dismiss", title: "Dismiss", onpointerdown: keep, onclick: () => { this.host.outbox().dismiss(); this.focus(); } }, "✕"));
        this.lostEl.hidden = true;
        this.el = h("div", { class: "term-box" }, this.wrap, this.input, this.pending, this.live, this.bar, this.badge, this.viewEl, this.waitEl, this.lostEl);
        if (store.get("debug", "") || (() => { try {
            return localStorage.getItem("ptyro.debug");
        }
        catch {
            return null;
        } })())
            window.ptyroTerm = this;
        this.keybar = this.buildKeybar();
        this.selectionBar();
        this.wire();
        this.setKeyboard();
    }
    /// Listeners to take off when this terminal is done with (its session was left for another).
    offs = [];
    clip = { sheet: null, text: "", quietUntil: 0 };
    /// This terminal is no longer shown: release the session and everything it hooked up.
    dispose() {
        this.release();
        clearTimeout(this.typeTimer);
        clearTimeout(this.predictTimer);
        for (const off of this.offs.splice(0))
            off();
        this.clip.sheet?.close();
        this.el.remove();
    }
    // ── what is shown ────────────────────────────────────────────────────────────────────────
    view() {
        const s = this.host.screen();
        if (!s)
            return null;
        if (this.doc) {
            const d = this.doc;
            const rows = s.size.rows;
            const top = Math.max(0, d.rows.length - rows - this.offset);
            const at = this.offset === 0 ? d.history + d.cursor.y - top : -1;
            return { rows: windowOf(d.rows, top, rows), styles: d.styles, cursor: at >= 0 && at < rows ? { ...d.cursor, y: at } : null, top };
        }
        return { rows: s.rows, styles: s.styles, cursor: s.cursor.visible ? s.cursor : null, top: 0 };
    }
    /// A frame arrived for this session.
    onFrame() {
        // Predictions are judged against every frame, shown or not.
        const look = this.look();
        if (look)
            this.guard(() => this.predict.frame(look));
        if (this.doc) {
            this.stale = true;
            this.updateChrome();
            return;
        }
        this.schedule();
    }
    // ── predicted echo (WEB2.4) ──────────────────────────────────────────────────────────────
    /// The live screen as the predictor reads it.
    look() {
        const s = this.host.screen();
        if (!s)
            return null;
        return {
            cols: s.size.cols, rows: s.size.rows, cursor: s.cursor, alt: s.modes.alt_screen,
            cell: (x, y) => { const c = s.rows[y]?.[x]; return !c ? " " : c.spacer ? "" : c.t || " "; },
        };
    }
    /// Predictions can't be shown now: scrolled back or selecting, dictation held, keys waiting.
    blocked() {
        const o = this.host.outbox();
        return !this.host.canType() || !!this.doc || !!this.sel || this.held || !o.online || o.shown;
    }
    /// Run a step of the predictor; a mistake in it must never get in the way of typing.
    guard(step) {
        try {
            if (step())
                this.schedule();
        }
        catch (e) {
            console.warn("predicted echo", e);
            try {
                this.predict.block();
            }
            catch { /* nothing */ }
            this.schedule();
        }
    }
    /// The daemon typed this session's keys up to `upto` (WEB2.3's `Typed`).
    typed(upto) { this.guard(() => this.predict.acked(upto)); }
    setPredict(mode) {
        this.predict.mode = mode;
        store.set("predict", mode);
        this.guard(() => this.predict.block());
    }
    schedule(full = false) {
        if (full)
            this.full = true;
        if (this.raf)
            return;
        this.raf = requestAnimationFrame(() => { this.raf = 0; this.paint(); });
    }
    /// Draw what changed: a row is drawn again when its cells are not the ones drawn last, or its
    /// selection changed; everything, when the size, the colours or the font changed.
    paint() {
        const s = this.host.screen();
        const v = this.view();
        if (!s || !v || !this.canvas.isConnected)
            return;
        const ctx = this.canvas.getContext("2d");
        if (!ctx)
            return;
        const t0 = performance.now();
        const cs = getComputedStyle(document.documentElement);
        const fg = cs.getPropertyValue("--term-fg").trim() || "#e6edf3";
        const bg = cs.getPropertyValue("--term-bg").trim() || "#0d1117";
        const dpr = window.devicePixelRatio || 1;
        // Fit the session's width to the screen; otherwise a size you can read, and a sideways scroll.
        const ratio = charRatio();
        const fp = this.fitPx();
        const px = fitted(this.zoom, fp) ? fp : this.size;
        const cw = px * ratio, ch = Math.round(px * 1.25);
        const g = this.geo;
        const rows = s.size.rows;
        if (this.full || g.cw !== cw || g.ch !== ch || g.cols !== s.size.cols || g.rows !== rows || g.dpr !== dpr || g.bg !== bg || g.fg !== fg) {
            const w = Math.ceil(cw * s.size.cols), hgt = ch * rows;
            this.canvas.style.width = `${w}px`;
            this.canvas.style.height = `${hgt}px`;
            const bw = Math.ceil(w * dpr), bh = Math.ceil(hgt * dpr);
            if (this.canvas.width !== bw)
                this.canvas.width = bw;
            if (this.canvas.height !== bh)
                this.canvas.height = bh;
            Object.assign(g, { cw, ch, px, cols: s.size.cols, rows, dpr, bg, fg });
            this.drawn = [];
            this.drawnSel = [];
            this.full = false;
            this.hint(fp);
        }
        ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        ctx.textBaseline = "top";
        // Predicted echo (WEB2.4): its cells over the screen's, and the cursor after them.
        const ov = this.doc ? null : this.predict.overlay(this.blocked());
        const preds = new Map();
        for (const c of ov?.cells ?? []) {
            const r = preds.get(c.y);
            if (r)
                r.push(c);
            else
                preds.set(c.y, [c]);
        }
        const vc = ov?.cursor && v.cursor ? { ...v.cursor, x: ov.cursor.x, y: ov.cursor.y } : v.cursor;
        const cur = vc && vc.y < rows ? vc.y : -1;
        const curKey = cur >= 0 ? `${cur}:${vc.x}:${this.typing}` : "";
        let drawnRows = 0;
        for (let y = 0; y < rows; y++) {
            const row = v.rows[y] ?? [];
            const sp = this.sel ? span(this.sel, v.top + y, s.size.cols) : null;
            const pr = preds.get(y);
            const sk = (sp ? sp.join(",") : "") + (y === cur ? `|${curKey}` : "") + (pr ? `|p${pr.map((c) => `${c.x}:${c.t}`).join("\u0000")}` : "");
            if (this.drawn[y] === row && this.drawnSel[y] === sk)
                continue;
            this.drawn[y] = row;
            this.drawnSel[y] = sk;
            drawnRows++;
            this.drawRow(ctx, v, y, row, sp, y === cur ? vc : null, pr);
        }
        this.followCursor(v, cw, ch);
        this.placePending();
        this.updateChrome();
        const took = performance.now() - t0;
        this.stats.paints++;
        this.stats.ms += took;
        this.stats.worst = Math.max(this.stats.worst, took);
        if (drawnRows === rows)
            this.stats.full++;
        this.stats.rows += drawnRows;
    }
    drawRow(ctx, v, y, row, sp, cursor, preds) {
        const { cw, ch, px, cols, fg: FG, bg: BG } = this.geo;
        ctx.globalAlpha = 1;
        ctx.fillStyle = BG;
        ctx.fillRect(0, y * ch, Math.ceil(cw * cols) + 1, ch);
        for (let x = 0; x < row.length; x++) {
            const c = row[x];
            if (c.spacer)
                continue;
            const st = v.styles.get(c.s) ?? {};
            const flags = st.flags ?? 0;
            let fg = css(st.fg, FG), bg = css(st.bg, BG);
            if (flags & F.INVERSE)
                [fg, bg] = [bg, fg];
            const width = c.wide ? 2 : 1;
            if (bg !== BG) {
                ctx.fillStyle = bg;
                ctx.fillRect(x * cw, y * ch, cw * width + 0.5, ch);
            }
            if (!c.t || c.t === " " || flags & F.HIDDEN)
                continue;
            ctx.font = `${flags & F.ITALIC ? "italic " : ""}${flags & F.BOLD ? "bold " : ""}${px}px ${FAMILY}`;
            ctx.globalAlpha = flags & F.DIM ? 0.6 : 1;
            ctx.fillStyle = fg;
            ctx.fillText(c.t, x * cw, y * ch + (ch - px) / 2);
            if (flags & F.UNDERLINE)
                ctx.fillRect(x * cw, y * ch + ch - 2, cw * width, 1);
            if (flags & F.STRIKE)
                ctx.fillRect(x * cw, y * ch + ch / 2, cw * width, 1);
            ctx.globalAlpha = 1;
        }
        // Predictions: on the cell's own background, a little faint and underlined, so a guess
        // never looks like the session's own text.
        for (const p of preds ?? []) {
            const st = v.styles.get(row[p.x]?.s ?? -1) ?? {};
            ctx.fillStyle = st.flags && st.flags & F.INVERSE ? css(st.fg, FG) : css(st.bg, BG);
            ctx.fillRect(p.x * cw, y * ch, cw + 0.5, ch);
            if (p.t === " ")
                continue;
            ctx.font = `${px}px ${FAMILY}`;
            ctx.fillStyle = FG;
            ctx.globalAlpha = 0.75;
            ctx.fillText(p.t, p.x * cw, y * ch + (ch - px) / 2);
            ctx.globalAlpha = 0.5;
            ctx.fillRect(p.x * cw, y * ch + ch - 2, cw, 1);
            ctx.globalAlpha = 1;
        }
        if (sp) {
            ctx.globalAlpha = 0.38;
            ctx.fillStyle = css({ t: "indexed", i: 12 }, "#58a6ff");
            ctx.fillRect(sp[0] * cw, y * ch, Math.max(0, Math.min(sp[1], cols) - sp[0]) * cw, ch);
            ctx.globalAlpha = 1;
        }
        if (cursor) {
            ctx.fillStyle = FG;
            const under = cursor.shape === "underline", bar = cursor.shape === "bar";
            const w = bar ? 2 : cw, hh = under ? 2 : ch, yy = y * ch + (under ? ch - 2 : 0);
            // A cursor that is yours is solid; one you aren't typing at is an outline.
            if (this.typing || this.doc) {
                ctx.globalAlpha = 0.6;
                ctx.fillRect(cursor.x * cw, yy, w, hh);
            }
            else {
                ctx.globalAlpha = 0.9;
                ctx.strokeStyle = FG;
                ctx.lineWidth = 1;
                ctx.strokeRect(cursor.x * cw + 0.5, yy + 0.5, w - 1, hh - 1);
            }
            ctx.globalAlpha = 1;
        }
    }
    /// In 1:1 the screen can be wider or taller than the box: keep the cursor in sight.
    followCursor(v, cw, ch) {
        if (!this.follow || this.fit || !v.cursor || this.sel || this.doc || this.looking || this.pinch)
            return;
        const x = v.cursor.x * cw, y = v.cursor.y * ch;
        const w = this.wrap;
        if (x < w.scrollLeft + 10)
            w.scrollLeft = Math.max(0, x - 40);
        else if (x + cw > w.scrollLeft + w.clientWidth - 10)
            w.scrollLeft = x + cw - w.clientWidth + 40;
        if (y < w.scrollTop)
            w.scrollTop = y;
        else if (y + ch > w.scrollTop + w.clientHeight - 8)
            w.scrollTop = y + ch - w.clientHeight + 8;
    }
    updateChrome() {
        this.live.hidden = !this.doc;
        this.live.textContent = this.stale ? "↓ Live · new output" : "↓ Live";
        const parts = [];
        if (this.zoomNote)
            parts.push(this.zoomNote);
        if (this.doc && this.offset > 0)
            parts.push(`${this.offset} rows back`);
        if (this.match)
            parts.push("resizing the session");
        this.badge.hidden = !parts.length;
        this.badge.textContent = parts.join(" · ");
        const which = this.doc ? viewBadge(this.doc.source, this.host.agent()) : null;
        this.viewEl.hidden = !which;
        if (which && this.viewEl.dataset.which !== `${which}|${this.doc.source}`) {
            this.viewEl.dataset.which = `${which}|${this.doc.source}`;
            const stay = (e) => e.preventDefault();
            this.viewEl.replaceChildren(h("span", {}, which), h("button", { class: "small", title: tip("term.history"), onpointerdown: stay, onclick: () => void this.showHistory(otherView(this.doc?.source)) }, switchLabel(this.doc.source)));
        }
        const sel = this.sel && !this.dragging;
        if (sel && this.bar.hidden)
            this.selectionBar();
        this.bar.hidden = !sel;
        this.el.classList.toggle("typing", this.typing);
        this.el.classList.toggle("fit", this.fit);
    }
    // ── scrollback ───────────────────────────────────────────────────────────────────────────
    /// The frozen document (history plus screen), fetched on the first scroll or selection.
    async freeze() {
        if (this.doc)
            return this.doc;
        this.fetching ??= this.host.request({ t: "read_scrollback", addr: this.host.id(), lines: 5000, view: this.want }).then((r) => { this.doc = docOf(r.doc); this.stale = false; return this.doc; }, (e) => { this.host.toast(e.message); return null; }).finally(() => { this.fetching = null; });
        const d = await this.fetching;
        this.schedule(true);
        return d;
    }
    /// Read the history this way (SPEC §5.4a), at its end, just above the screen. What is shown
    /// stays until it arrives, and stays if the daemon says there is none (its words, a toast).
    async showHistory(view) {
        if (this.fetching)
            return;
        this.fetching = this.host.request({ t: "read_scrollback", addr: this.host.id(), lines: 5000, view }).then((r) => { this.want = view; this.doc = docOf(r.doc); this.stale = false; this.sel = null; return this.doc; }, (e) => { this.host.toast(e.message); return null; }).finally(() => { this.fetching = null; });
        const d = await this.fetching;
        const s = this.host.screen();
        if (d && s)
            this.offset = Math.min(d.rows.length - d.history, maxOffset(d.rows.length, s.size.rows));
        this.schedule(true);
        this.updateChrome();
    }
    async scrollBy(rows) {
        if (!rows)
            return;
        const s = this.host.screen();
        if (!s)
            return;
        if (s.modes.alt_screen && !this.doc) {
            // A full-screen program has no scrollback of its own to show: the wheel is its.
            if (s.modes.mouse && this.mouseApp && this.host.canType()) {
                const at = { col: Math.floor(s.size.cols / 2), row: Math.floor(s.size.rows / 2) };
                for (let i = 0; i < Math.abs(rows); i++)
                    this.host.input(mouseInput(rows < 0 ? MOUSE.scrollUp : MOUSE.scrollDown, at.col, at.row));
            }
            else if (this.host.canType()) {
                for (let i = 0; i < Math.abs(rows); i++)
                    this.key({ code: { t: rows < 0 ? "up" : "down" }, mods: 0 }, false);
            }
            return;
        }
        // Up is negative: the window moves back through history. There is nothing below the live screen.
        if (rows > 0 && !this.doc)
            return;
        const d = await this.freeze();
        if (!d)
            return;
        this.offset = Math.min(Math.max(this.offset - rows, 0), maxOffset(d.rows.length, s.size.rows));
        if (this.offset === 0 && !this.sel) {
            this.goLive();
            return;
        }
        this.schedule();
        this.updateChrome();
    }
    goLive() {
        this.doc = null;
        this.want = "auto";
        this.offset = 0;
        this.stale = false;
        this.sel = null;
        this.schedule(true);
        this.updateChrome();
    }
    // ── selection and copy ───────────────────────────────────────────────────────────────────
    dragging = false;
    pos(e) {
        const r = this.canvas.getBoundingClientRect();
        const s = this.host.screen();
        const cell = cellAt(e.clientX - r.left, e.clientY - r.top, this.geo.cw, this.geo.ch, s.size.cols, s.size.rows);
        return { row: (this.view()?.top ?? 0) + cell.row, col: cell.col, cell };
    }
    async startSelect(e, mode = "char") {
        const d = await this.freeze();
        if (!d)
            return;
        const p = this.pos(e);
        const row = d.rows[p.row] ?? [];
        if (mode === "word") {
            const [a, b] = wordAt(row, p.col);
            this.sel = { a: { row: p.row, col: a }, b: { row: p.row, col: b } };
        }
        else if (mode === "line")
            this.sel = { a: { row: p.row, col: 0 }, b: { row: p.row, col: Math.max(lastUsed(row), 0) } };
        else
            this.sel = { a: { row: p.row, col: p.col }, b: { row: p.row, col: p.col } };
        this.dragging = mode === "char";
        this.schedule();
        this.updateChrome();
    }
    extendSelect(e) {
        if (!this.sel)
            return;
        const p = this.pos(e);
        this.sel = { ...this.sel, b: { row: p.row, col: p.col } };
        this.schedule();
    }
    selectedText() {
        const d = this.doc;
        if (!d || !this.sel)
            return "";
        return selText(d.rows, d.wraps, this.sel, d.size.cols);
    }
    async copy() {
        const t = this.selectedText();
        if (!t) {
            this.host.toast("Nothing selected");
            return;
        }
        await this.toClipboard(t, `Copied ${t.length} character${t.length === 1 ? "" : "s"}`);
        this.clearSelect();
    }
    /// A program wrote to the clipboard (OSC 52). A page may only write it from a tap, so when
    /// the browser says no, the text is offered with a button that is one.
    fromProgram(text) {
        // Anything printed to the terminal can ask (a `cat` of a hostile file), and the clipboard is
        // what you paste into a shell next: so it asks you, once, and not again for a while if you
        // say no. Requests that arrive while the question is open only change what it would copy.
        const c = this.clip;
        c.text = text;
        if (c.sheet || Date.now() < c.quietUntil)
            return;
        const shown = text.length > 400 ? `${text.slice(0, 400)}…` : text;
        const s = sheet("A program wants to copy this", [h("p", { class: "intro" }, `${text.length} characters, from the program in this session. It goes to your clipboard only if you copy it.`), h("pre", { class: "block" }, shown)], [
            h("button", { onclick: () => { c.quietUntil = Date.now() + 30_000; s.close(); } }, "Ignore"),
            h("button", { class: "primary", onclick: () => { void this.toClipboard(c.text, "Copied").then(() => s.close()); } }, "Copy"),
        ]);
        c.sheet = s;
        s.onClose(() => { c.sheet = null; });
    }
    /// Put text on the clipboard: the old way first, which works inside the tap that asked, then
    /// the clipboard API (which can wait for a permission nobody sees, so it gets a second or two).
    async toClipboard(text, said) {
        let ok = false;
        try {
            const ta = h("textarea", { class: "term-copy" });
            ta.value = text;
            document.body.append(ta);
            ta.select();
            ok = document.execCommand("copy");
            ta.remove();
        }
        catch { /* not allowed here */ }
        if (!ok) {
            try {
                await Promise.race([navigator.clipboard.writeText(text), new Promise((_, no) => setTimeout(() => no(new Error("no answer")), 1500))]);
                ok = true;
            }
            catch { /* denied */ }
        }
        this.host.toast(ok ? said : "Couldn't copy: select the text and copy it yourself");
        if (this.typing)
            this.input.focus({ preventScroll: true });
        return ok;
    }
    clearSelect() {
        this.sel = null;
        this.dragging = false;
        // Frozen only for the selection: back to live unless scrolled on purpose.
        if (this.offset === 0)
            this.goLive();
        else {
            this.schedule(true);
            this.updateChrome();
        }
    }
    async paste() {
        if (!this.host.canType())
            return;
        try {
            const t = await navigator.clipboard.readText();
            if (t) {
                this.typist.interject();
                this.sendInput(pasteInput(t));
            }
        }
        catch {
            this.host.toast("This browser won't hand over the clipboard: paste with Ctrl+V or Cmd+V while the terminal has focus");
        }
    }
    // ── typing ───────────────────────────────────────────────────────────────────────────────
    /// Every input event goes here: sent first, exactly as it is; only then does the predictor
    /// hear of it (WEB2.4), and nothing it does can change or stop what went.
    sendInput(event) {
        const n = this.host.input(event);
        this.guard(() => this.predict.key(event, n ?? null, this.look(), this.blocked()));
    }
    // ── keys waiting, and keys not sent (WEB2.3) ──────────────────────────────────────────────
    /// Draw what the outbox holds: "3 keys waiting" while keys wait (offline, or unanswered for a
    /// moment), and the last keys that weren't sent, with why, Show and ✕.
    showOutbox() {
        const o = this.host.outbox();
        const n = o.waiting;
        const show = o.shown;
        // Keys waiting (offline, unanswered) or refused: no guess about them stays on the screen.
        if (show || !o.online || o.lost.length !== this.lostSeen)
            this.guard(() => this.predict.block());
        this.lostSeen = o.lost.length;
        this.waitEl.hidden = !show;
        if (show) {
            const text = `${n} ${n === 1 ? "key" : "keys"} waiting${o.online ? "…" : " · offline: sent when it's back, if nothing changed"}`;
            if (this.waitEl.textContent !== text)
                this.waitEl.textContent = text;
        }
        const l = o.lost[o.lost.length - 1];
        this.lostEl.hidden = !l;
        if (l) {
            const title = lostTitle(l);
            if (this.lostText.textContent !== title)
                this.lostText.textContent = title;
        }
    }
    /// The keys that weren't sent, to copy or type again on purpose. Hidden until Reveal: they may
    /// be a password typed at a prompt that doesn't echo, and a page is easily seen over a shoulder.
    showLost() {
        const o = this.host.outbox();
        if (!o.lost.length)
            return;
        const text = o.lost.map((l) => describe(l.events)).join("");
        const pre = h("pre", { class: "lost-keys", "aria-label": "Hidden: Reveal shows them" }, mask(text));
        const reveal = h("button", { class: "small", "aria-pressed": "false", onclick: () => {
                const shown = reveal.getAttribute("aria-pressed") !== "true";
                reveal.setAttribute("aria-pressed", String(shown));
                reveal.textContent = shown ? "Hide" : "Reveal";
                pre.textContent = shown ? text : mask(text);
                pre.setAttribute("aria-label", shown ? "The keys" : "Hidden: Reveal shows them");
            } }, "Reveal");
        const s = sheet("Keys not sent", [
            h("p", {}, ...o.lost.map((l) => h("span", { class: "lost-why" }, lostTitle(l), " "))),
            pre,
            h("p", { class: "compose-hint" }, "Hidden, in case they hold a password: ", reveal, " shows them. ⏎ is Enter, ⌫ Backspace, ⎋ Esc, ^C Ctrl-C. Look at the session before typing them again."),
        ], [
            h("button", { onclick: () => { void this.toClipboard(text, "Copied"); } }, "Copy"),
            this.host.canType() ? h("button", { class: "primary", onclick: () => {
                    const events = o.lost.flatMap((l) => l.events);
                    o.dismiss();
                    s.close();
                    this.typist.interject();
                    for (const e of events)
                        this.sendInput(e);
                    this.focus();
                } }, "Type them now") : null,
            h("button", { onclick: () => { o.dismiss(); s.close(); } }, "Forget them"),
        ]);
    }
    /// One key to the session (the key row's, a scroll's), with the sticky modifiers on the key row
    /// spent on it. Whatever the keyboard has waiting (a composition, dictation) goes first.
    key(k, fromRow = true) {
        if (!this.host.canType())
            return;
        this.typist.interject();
        this.sendKey(k, true);
        if (fromRow)
            navigator.vibrate?.(4);
    }
    /// A key as it is: `sticky` adds the key row's sticky modifiers (and spends a one-shot one).
    sendKey(k, sticky) {
        if (!this.host.canType())
            return;
        if (this.doc)
            this.goLive();
        this.looking = false;
        const mods = k.mods | (sticky ? this.sticky.mods : 0);
        this.sendInput(keyInput({ code: k.code, mods }));
        if (sticky && this.sticky.one) {
            this.sticky.spent();
            this.paintSticky();
        }
    }
    /// The hidden field. Plain keys is a password input: Gboard, SwiftKey, Samsung and iOS then
    /// stop predicting, correcting and composing (and most hide the microphone). The password
    /// managers' attributes keep them from offering to fill or save it.
    makeInput() {
        const a = { class: "term-input", autocapitalize: "off", autocorrect: "off", spellcheck: "false", "aria-label": "Type into the session", enterkeyhint: "enter" };
        const inp = this.plain
            ? h("input", { ...a, type: "password", autocomplete: "off", "data-lpignore": "true", "data-1p-ignore": "true", "data-bwignore": "true", "data-form-type": "other" })
            : h("textarea", { ...a, rows: 1, autocomplete: "off" });
        this.wireInput(inp);
        return inp;
    }
    setPlain(on) {
        this.plain = on;
        store.set("plain", on ? "1" : "0");
        const was = this.typing, old = this.input;
        if (was)
            old.blur();
        this.input = this.makeInput();
        old.replaceWith(this.input);
        this.setKeyboard();
        if (was)
            this.focus();
    }
    /// Show held text near the cursor (below it, or above when the box ends there).
    showPending(text, why) {
        const p = this.pending;
        p.hidden = !text;
        this.held = !!text;
        if (text)
            this.guard(() => this.predict.block());
        if (!text)
            return;
        p.classList.toggle("ime", why === "ime");
        this.pendingText.textContent = text;
        this.placePending();
    }
    placePending() {
        const p = this.pending, v = this.view();
        if (p.hidden)
            return;
        const box = this.el.getBoundingClientRect(), c = this.canvas.getBoundingClientRect();
        const { cw, ch } = this.geo;
        const cur = v?.cursor;
        const pw = p.offsetWidth, ph = p.offsetHeight;
        let left = 8, top = box.height - ph - 8;
        if (cur && cw) {
            left = c.left - box.left + cur.x * cw;
            const below = c.top - box.top + (cur.y + 1) * ch + 2;
            top = below + ph <= box.height - 4 ? below : c.top - box.top + cur.y * ch - ph - 2;
        }
        p.style.left = `${Math.max(4, Math.min(left, box.width - pw - 4))}px`;
        p.style.top = `${Math.max(4, Math.min(top, box.height - ph - 4))}px`;
    }
    focus() {
        if (!this.host.canType())
            return;
        this.input.focus({ preventScroll: true });
    }
    /// A key pressed on the page while the terminal didn't have the focus (WEB2.2, `strayKey`):
    /// the terminal takes the focus and then the key, the way a key typed into it goes (`Typist`),
    /// so the first key isn't lost. A key it doesn't send (a dead key, an input method's) is left
    /// to the browser, which now delivers what it types to the terminal's field.
    takeKey(e) {
        if (!this.host.canType())
            return false;
        this.focus();
        if (document.activeElement !== this.input)
            return false;
        this.onKeydown(e);
        return true;
    }
    setKeyboard() {
        // `none` keeps the keys (a hardware keyboard) without the on-screen one in the way.
        this.input.setAttribute("inputmode", this.keyboard ? "text" : "none");
    }
    /// The field's own events (it is made again when plain keys is switched).
    wireInput(inp) {
        inp.addEventListener("focus", () => {
            this.typing = true;
            const s = this.host.screen();
            if (s?.modes.focus_events)
                this.sendInput({ t: "focus", gained: true });
            document.body.classList.add("typing");
            this.fitViewport();
            this.schedule(true);
            this.host.changed();
        });
        inp.addEventListener("blur", () => {
            // What the keyboard had waiting goes before the session hears the focus is gone.
            if (this.host.canType())
                this.typist.blur();
            this.typing = false;
            const s = this.host.screen();
            if (s?.modes.focus_events)
                this.sendInput({ t: "focus", gained: false });
            document.body.classList.remove("typing");
            document.documentElement.style.removeProperty("--vvh");
            this.schedule(true);
            this.host.changed();
        });
        inp.addEventListener("keydown", (e) => this.onKeydown(e));
        // Soft keyboards, input methods and dictation (keys.ts `Typist`): typed text goes as keys at
        // once, a composition's changes as they happen, dictation held and then pasted. Physical
        // keys were handled in keydown.
        inp.addEventListener("beforeinput", (ev) => {
            const e = ev;
            if (!this.host.canType()) {
                e.preventDefault();
                return;
            }
            const data = e.data ?? (e.dataTransfer?.getData("text/plain") || null);
            if (this.typist.beforeinput(e.inputType, data, e.isComposing, e.cancelable))
                e.preventDefault();
        });
        inp.addEventListener("compositionstart", () => { if (this.host.canType())
            this.typist.compositionstart(); });
        inp.addEventListener("compositionend", () => { if (this.host.canType())
            this.typist.compositionend(); });
        // Every change to the field, whoever made it (a keyboard, dictation, an accessibility tool
        // that sets the text): nothing is left in it unsent.
        inp.addEventListener("input", (ev) => {
            if (!this.host.canType()) {
                if (!ev.isComposing)
                    inp.value = "";
                return;
            }
            this.typist.input(ev.isComposing);
        });
        inp.addEventListener("paste", (ev) => {
            const e = ev;
            e.preventDefault();
            const t = e.clipboardData?.getData("text/plain") ?? "";
            if (t && this.host.canType()) {
                this.typist.interject();
                this.sendInput(pasteInput(t));
            }
        });
        inp.addEventListener("copy", (ev) => {
            const e = ev;
            const t = this.selectedText();
            if (!t)
                return;
            e.preventDefault();
            e.clipboardData?.setData("text/plain", t);
            this.host.toast(`Copied ${t.length} characters`);
        });
    }
    wire() {
        // Listeners on the window and an observer outlive this terminal unless `dispose` takes them off.
        const onVv = () => { if (this.typing) {
            this.fitViewport();
            this.followCursorNow();
        } this.resizeSession(); };
        const onWin = () => { this.schedule(true); this.resizeSession(); };
        window.visualViewport?.addEventListener("resize", onVv);
        window.addEventListener("resize", onWin);
        const ro = new ResizeObserver(onWin);
        ro.observe(this.wrap);
        this.offs.push(() => { window.visualViewport?.removeEventListener("resize", onVv); window.removeEventListener("resize", onWin); ro.disconnect(); });
        // pointer: select, scroll, pan, pinch, click. On the box, not only the canvas, so that a finger
        // on the space around a small screen pans and zooms it too (and never zooms the whole page).
        const c = this.canvas, w = this.wrap;
        w.addEventListener("pointerdown", (e) => this.onDown(e));
        w.addEventListener("pointermove", (e) => this.onMove(e));
        w.addEventListener("pointerup", (e) => this.onUp(e));
        w.addEventListener("pointercancel", (e) => this.onUp(e, true));
        let g0 = 0, gAt = { x: 0, y: 0 };
        w.addEventListener("gesturestart", (e) => { e.preventDefault(); if (this.fingers.size)
            return; g0 = this.geo.px || this.size; this.looking = true; });
        w.addEventListener("gesturechange", (e) => {
            e.preventDefault();
            if (this.fingers.size || !g0)
                return;
            const g = e;
            gAt = { x: g.clientX, y: g.clientY };
            const z = pinchZoom(g0, 1, g.scale, this.fitPx());
            this.zoomTo(z.zoom, z.px, gAt);
        });
        w.addEventListener("gestureend", (e) => { e.preventDefault(); if (this.fingers.size || !g0)
            return; g0 = 0; this.saveZoom(); });
        c.addEventListener("contextmenu", (e) => {
            if (this.appMouse(e)) {
                e.preventDefault();
                return;
            }
            e.preventDefault();
            menu("The terminal", [
                this.sel && { label: "Copy", hint: "The selection", title: tip("term.copy"), run: () => this.copy() },
                this.host.canType() && { label: "Paste", title: tip("term.paste"), run: () => this.paste() },
                { label: "Select all", title: tip("term.select"), run: () => this.selectAll() },
                { label: "Find in the history…", title: tip("term.find"), run: () => { form("Find", [{ key: "q", label: "Text", value: this.query, required: true }], "Find", async (v) => { await this.find(String(v.q), -1); }); } },
                { label: "More…", title: tip("term.options"), run: () => this.options() },
            ]);
        });
        c.addEventListener("pointermove", (e) => { if (e.pointerType === "mouse" && !e.buttons)
            c.style.cursor = (e.ctrlKey || e.metaKey) && this.link(e) ? "pointer" : ""; });
        c.addEventListener("dblclick", (e) => { if (!this.touch && !this.appMouse(e))
            void this.startSelect(e, "word"); });
        c.addEventListener("click", (e) => { if (e.detail === 3 && !this.appMouse(e))
            void this.startSelect(e, "line"); });
        c.addEventListener("wheel", (e) => {
            const s = this.host.screen();
            if (!s)
                return;
            e.preventDefault();
            // Ctrl and the wheel is zoom, as it is everywhere else; so is a trackpad's pinch in Chrome,
            // which comes as Ctrl and a wheel whose delta is -100·ln(scale). A mouse's notch is a step.
            if (e.ctrlKey) {
                const dy = e.deltaMode === 0 ? e.deltaY : Math.sign(e.deltaY) * 10;
                const z = pinchZoom(this.geo.px || this.size, 1, Math.exp(-Math.max(-10, Math.min(10, dy)) / 100), this.fitPx());
                this.looking = true;
                this.zoomTo(z.zoom, z.px, { x: e.clientX, y: e.clientY });
                clearTimeout(this.wheelSave);
                this.wheelSave = window.setTimeout(() => this.saveZoom(), 300);
                return;
            }
            const rows = Math.round((e.deltaMode === 1 ? e.deltaY : e.deltaY / this.geo.ch) || Math.sign(e.deltaY));
            if (this.appMouse(e) || (s.modes.mouse && this.mouseApp && this.host.canType() && !e.shiftKey)) {
                const p = this.pos(e).cell;
                for (let i = 0; i < Math.abs(rows); i++)
                    this.sendInput(mouseInput(rows < 0 ? MOUSE.scrollUp : MOUSE.scrollDown, p.col, p.row));
            }
            else
                void this.scrollBy(rows);
        }, { passive: false });
    }
    followCursorNow() {
        const v = this.view();
        if (v)
            this.followCursor(v, this.geo.cw, this.geo.ch);
    }
    /// The soft keyboard covers the bottom of the layout on a phone: fit the page above it.
    fitViewport() {
        const vv = window.visualViewport;
        if (vv)
            document.documentElement.style.setProperty("--vvh", `${Math.round(vv.height)}px`);
    }
    onKeydown(e) {
        if (!this.host.canType())
            return;
        // Copy and paste, the way each platform does them.
        if (this.sel && ((e.metaKey && e.key === "c") || (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "c"))) {
            e.preventDefault();
            void this.copy();
            return;
        }
        if ((e.metaKey && e.key === "v") || (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === "v"))
            return; // the paste event
        if (e.key === "Escape" && this.sel) {
            e.preventDefault();
            this.clearSelect();
            return;
        }
        if (e.key === "PageUp" && e.shiftKey) {
            e.preventDefault();
            void this.scrollBy(-Math.max(1, (this.host.screen()?.size.rows ?? 24) - 2));
            return;
        }
        if (e.key === "PageDown" && e.shiftKey) {
            e.preventDefault();
            void this.scrollBy(Math.max(1, (this.host.screen()?.size.rows ?? 24) - 2));
            return;
        }
        if (this.typist.keydown(e))
            e.preventDefault();
    }
    // ── the pointer ──────────────────────────────────────────────────────────────────────────
    touch = null;
    /// The program has the mouse: not while selecting (Shift), not when this device can't type.
    appMouse(e) {
        const s = this.host.screen();
        return !!s && s.modes.mouse && this.mouseApp && this.host.canType() && !e.shiftKey && !this.doc;
    }
    onDown(e) {
        // A mouse on the box around the canvas is on its scrollbars.
        if (e.pointerType === "mouse" && e.target !== this.canvas)
            return;
        if (e.pointerType === "touch") {
            // The first finger of a new touch: whatever an earlier one left behind is over.
            if (e.isPrimary) {
                this.fingers.clear();
                if (this.touch?.type === "touch")
                    this.touch = null;
            }
            this.fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
            if (this.fingers.size === 2 && this.touch?.type === "touch" && !this.pinch) {
                try {
                    this.wrap.setPointerCapture(e.pointerId);
                }
                catch { /* gone */ }
                this.startPinch();
                return;
            }
            if (this.fingers.size > 1)
                return;
        }
        if (this.touch)
            return;
        if (e.pointerType === "mouse" && e.button === 0 && (e.ctrlKey || e.metaKey)) {
            const l = this.link(e);
            if (l) {
                e.preventDefault();
                window.open(l.url, "_blank", "noopener,noreferrer");
                return;
            }
        }
        this.fling && cancelAnimationFrame(this.fling);
        const s = this.host.screen();
        if (!s)
            return;
        const p = this.pos(e);
        const btn = e.button === 2 ? "right" : e.button === 1 ? "middle" : "left";
        this.touch = { id: e.pointerId, x: e.clientX, y: e.clientY, t: Date.now(), mode: "pending", timer: 0, carry: 0, vx: 0, vy: 0, lastX: e.clientX, lastY: e.clientY, lastT: Date.now(), type: e.pointerType, cell: p.cell, btn };
        this.wrap.setPointerCapture(e.pointerId);
        const t = this.touch;
        if (e.pointerType === "mouse") {
            if (this.appMouse(e)) {
                t.mode = "app";
                this.sendInput(mouseInput(MOUSE.down(btn), p.cell.col, p.cell.row, modsOf(e)));
                this.focus();
                e.preventDefault();
                return;
            }
            if (e.button === 0) {
                // Press and drag selects; a click without a drag only focuses.
                const hadSel = !!this.sel;
                if (hadSel)
                    this.clearSelect();
                t.mode = "pending";
                t.timer = window.setTimeout(() => { }, 0);
                this.focus();
                e.preventDefault();
            }
            return;
        }
        // A finger: hold to select, drag to scroll or pan, two to zoom, tap to type (or click, for a
        // program that asks).
        t.timer = window.setTimeout(() => {
            if (this.touch !== t || t.mode !== "pending")
                return;
            t.mode = "select";
            navigator.vibrate?.(12);
            // The selection arrives with the scrollback it is in. A finger lifted before then has
            // already let go: the selection stays, with its Copy bar, and isn't a drag in progress.
            void this.startSelect({ clientX: t.x, clientY: t.y }, "word").then(() => {
                if (this.touch === t) {
                    this.dragging = true;
                    return;
                }
                this.dragging = false;
                this.schedule();
                this.updateChrome();
                this.placeBar();
            });
        }, 420);
    }
    onMove(e) {
        if (this.fingers.has(e.pointerId))
            this.fingers.set(e.pointerId, { x: e.clientX, y: e.clientY });
        if (this.pinch) {
            this.movePinch();
            return;
        }
        const t = this.touch;
        if (!t || t.id !== e.pointerId || t.mode === "pinch")
            return;
        const dx = e.clientX - t.x, dy = e.clientY - t.y;
        if (t.mode === "app") {
            const p = this.pos(e).cell;
            if (p.col !== t.cell.col || p.row !== t.cell.row) {
                t.cell = p;
                this.sendInput(mouseInput(MOUSE.drag(t.btn), p.col, p.row, modsOf(e)));
            }
            return;
        }
        if (t.mode === "select") {
            if (this.dragging) {
                this.extendSelect(e);
                this.edgeScroll(e);
            }
            return;
        }
        if (t.type === "mouse") {
            if (t.mode === "pending" && Math.hypot(dx, dy) > 4) {
                t.mode = "select";
                void this.startSelect({ clientX: t.x, clientY: t.y }).then(() => { this.dragging = true; this.extendSelect(e); });
            }
            return;
        }
        if (t.mode === "pending") {
            // The first way the finger moves decides: up and down scrolls, sideways pans.
            if (Math.abs(dy) > 8 && Math.abs(dy) > Math.abs(dx)) {
                clearTimeout(t.timer);
                t.mode = "scroll";
                t.lastY = e.clientY;
                t.lastT = Date.now();
            }
            else if (Math.abs(dx) > 10) {
                clearTimeout(t.timer);
                t.mode = "pan";
                t.lastX = e.clientX;
                t.lastT = Date.now();
            }
            return;
        }
        const now = Date.now();
        if (t.mode === "scroll") {
            const step = e.clientY - t.lastY;
            t.vy = step / Math.max(1, now - t.lastT);
            t.lastY = e.clientY;
            t.lastT = now;
            this.panY(step, t);
        }
        else if (t.mode === "pan") {
            const step = e.clientX - t.lastX;
            t.vx = step / Math.max(1, now - t.lastT);
            t.lastX = e.clientX;
            t.lastT = now;
            this.panX(step);
        }
    }
    /// A finger moved `dx` pixels sideways: the box scrolls under it.
    panX(dx) {
        if (!dx)
            return;
        this.wrap.scrollLeft -= dx;
        this.looking = true;
    }
    /// A finger moved `dy` pixels up or down: the box scrolls first when the screen is taller than
    /// it, then the history (or a full-screen program's own scrolling).
    panY(dy, t) {
        const w = this.wrap;
        const { top, rest } = splitPan(dy, w.scrollTop, w.scrollHeight - w.clientHeight, !!this.doc && this.offset > 0);
        if (top !== w.scrollTop) {
            w.scrollTop = top;
            this.looking = true;
        }
        t.carry += rest / (this.geo.ch || 16);
        const rows = Math.trunc(t.carry);
        if (rows) {
            t.carry -= rows;
            void this.scrollBy(-rows);
        }
    }
    onUp(e, cancelled = false) {
        this.fingers.delete(e.pointerId);
        if (this.pinch && this.fingers.size < 2)
            this.endPinch(cancelled);
        const t = this.touch;
        if (t?.mode === "pinch") {
            // The pinch is over; the fingers still down do nothing until they lift.
            try {
                this.wrap.releasePointerCapture(e.pointerId);
            }
            catch { /* gone */ }
            if (!this.fingers.size)
                this.touch = null;
            return;
        }
        if (!t || t.id !== e.pointerId)
            return;
        clearTimeout(t.timer);
        this.touch = null;
        try {
            this.wrap.releasePointerCapture(e.pointerId);
        }
        catch { /* gone */ }
        if (t.mode === "app") {
            const p = this.pos(e).cell;
            this.sendInput(mouseInput(MOUSE.up(t.btn), p.col, p.row, modsOf(e)));
            return;
        }
        if (t.mode === "select") {
            this.dragging = false;
            if (this.sel) {
                this.schedule();
                this.updateChrome();
                this.placeBar();
            }
            return;
        }
        if (cancelled)
            return;
        if (t.mode === "scroll" || t.mode === "pan") {
            // A flick keeps scrolling (or panning) for a moment: pixels a frame, slowing down.
            let vx = t.mode === "pan" ? t.vx * 16 : 0, vy = t.mode === "scroll" ? t.vy * 16 : 0;
            if (Math.abs(vx) + Math.abs(vy) > 2) {
                const step = () => {
                    if (vy)
                        this.panY(vy, t);
                    if (vx)
                        this.panX(vx);
                    vx *= 0.94;
                    vy *= 0.94;
                    this.fling = Math.abs(vx) + Math.abs(vy) > 0.5 ? requestAnimationFrame(step) : 0;
                };
                this.fling = requestAnimationFrame(step);
            }
            return;
        }
        if (t.mode === "pending" && Date.now() - t.t < 400) {
            // A tap. A program that asked for the mouse gets a click; otherwise the keyboard comes up.
            if (this.sel) {
                this.clearSelect();
                return;
            }
            this.looking = false;
            if (t.type !== "mouse" && this.appMouse(e)) {
                this.sendInput(mouseInput(MOUSE.down("left"), t.cell.col, t.cell.row));
                this.sendInput(mouseInput(MOUSE.up("left"), t.cell.col, t.cell.row));
            }
            this.focus();
        }
    }
    /// Dragging a selection past the top or bottom edge scrolls the history.
    edgeScroll(e) {
        const r = this.wrap.getBoundingClientRect();
        if (e.clientY < r.top + 14)
            void this.scrollBy(-1).then(() => this.extendSelect(e));
        else if (e.clientY > r.bottom - 14)
            void this.scrollBy(1).then(() => this.extendSelect(e));
    }
    placeBar() {
        // The selection's own bar sits at the top of the terminal, out of the way of the fingers.
        this.bar.hidden = !this.sel;
    }
    // ── zoom ─────────────────────────────────────────────────────────────────────────────────
    /// The person moved the view themselves (a pan, a pinch): the cursor isn't followed again
    /// until they type or tap the terminal.
    looking = false;
    /// Touch points down on the box, for the pinch.
    fingers = new Map();
    /// A pinch in progress: where it started, the size then, and the cell (fractional) under the
    /// fingers, which stays under them.
    pinch = null;
    zoomNote = "";
    zoomNoteTimer = 0;
    wheelSave = 0;
    /// Drawn fitted to the width (by choice, or automatically because that is readable).
    get fit() { return fitted(this.zoom, this.fitPx()); }
    /// The text size that fits the session's width in this box.
    fitPx() {
        return fitPx(this.wrap.clientWidth - 8, this.host.screen()?.size.cols ?? 80, charRatio());
    }
    /// Show the text at `zoom` (`px` for a size of its own), keeping what is under `at` (a point on
    /// the page; the middle of the box if none) under it. Not kept for next time: `saveZoom`.
    zoomTo(zoom, px, at, anchor) {
        const g = this.geo;
        const box = this.wrap.getBoundingClientRect();
        const pt = at ?? { x: box.left + box.width / 2, y: box.top + box.height / 2 };
        const r = this.canvas.getBoundingClientRect();
        const a = anchor ?? { col: (pt.x - r.left) / (g.cw || 1), row: (pt.y - r.top) / (g.ch || 1) };
        this.zoom = zoom;
        if (zoom === "size")
            this.size = clampPx(px);
        // Drawn now, so the scroll below is measured against the new size.
        this.full = true;
        this.paint();
        const r2 = this.canvas.getBoundingClientRect();
        this.wrap.scrollLeft += r2.left + a.col * this.geo.cw - pt.x;
        this.wrap.scrollTop += r2.top + a.row * this.geo.ch - pt.y;
        this.noteZoom();
    }
    /// Keep this device's zoom for next time, and resize the session when it follows this screen.
    saveZoom() {
        store.set("zoom", this.zoom);
        store.set("px", String(+this.size.toFixed(2)));
        this.resizeSession();
        this.host.changed();
    }
    setZoom(zoom, px = this.size, at = null) {
        this.zoomTo(zoom, px, at);
        this.saveZoom();
    }
    /// A pixel bigger or smaller than what is shown; smaller than fitting the width is fitted.
    stepZoom(by) {
        const z = pinchZoom(Math.round(this.geo.px || this.size) + by, 1, 1, this.fitPx());
        this.setZoom(z.zoom, z.px);
    }
    /// The size, in the corner for a moment after it changes.
    noteZoom() {
        const px = Math.round(this.geo.px);
        this.zoomNote = `${this.zoom === "auto" ? "Auto · " : ""}${this.fit ? `Fit · ${px}px` : `${px}px`}`;
        clearTimeout(this.zoomNoteTimer);
        this.zoomNoteTimer = window.setTimeout(() => { this.zoomNote = ""; this.updateChrome(); }, 1200);
        this.updateChrome();
    }
    startPinch() {
        const [a, b] = [...this.fingers.values()];
        const t = this.touch;
        if (t) {
            clearTimeout(t.timer);
            t.mode = "pinch";
        }
        // A selection being dragged stays as it is; a flick stops.
        this.dragging = false;
        this.fling && cancelAnimationFrame(this.fling);
        this.fling = 0;
        this.looking = true;
        const r = this.canvas.getBoundingClientRect();
        const m = mid(a, b);
        this.pinch = { d0: dist(a, b), px0: this.geo.px || this.size, col: (m.x - r.left) / (this.geo.cw || 1), row: (m.y - r.top) / (this.geo.ch || 1), t0: Date.now(), at: m, moved: false };
        this.updateChrome();
    }
    movePinch() {
        const p = this.pinch;
        const [a, b] = [...this.fingers.values()];
        if (!p || !b)
            return;
        const d = dist(a, b), m = mid(a, b);
        // Still, until the fingers have clearly spread, closed or moved together: a tap stays a tap.
        if (!p.moved && Math.abs(d / p.d0 - 1) < 0.05 && Math.hypot(m.x - p.at.x, m.y - p.at.y) < 10)
            return;
        p.moved = true;
        p.at = m;
        const z = pinchZoom(p.px0, p.d0, d, this.fitPx());
        // Both fingers moving together pan: the cell that was under them follows them.
        this.zoomTo(z.zoom, z.px, m, p);
    }
    endPinch(cancelled) {
        const p = this.pinch;
        this.pinch = null;
        if (!p)
            return;
        if (p.moved)
            this.saveZoom();
        // Two fingers tapped together: fitted ⇄ full size.
        else if (!cancelled && Date.now() - p.t0 < 350)
            this.setZoom(this.fit ? "size" : "fit", this.size, p.at);
        this.schedule();
    }
    /// Once on a phone, the first time the text size isn't obvious: how to change it.
    hint(fp) {
        // Not while zooming: the person has found it.
        if (this.looking || this.pinch || store.get("zoomHint", "") || !matchMedia("(pointer: coarse)").matches)
            return;
        const s = this.host.screen();
        if (!s)
            return;
        const wide = !this.fit && this.size * charRatio() * s.size.cols > this.wrap.clientWidth;
        const small = this.fit && fp < READABLE_PX;
        if (!wide && !small)
            return;
        store.set("zoomHint", "1");
        this.host.toast(wide ? "Shown at a size you can read: drag sideways for the rest, pinch in to see it all" : "Small text? Pinch out to zoom in");
    }
    // ── a size that follows this screen ──────────────────────────────────────────────────────
    resizeTimer = 0;
    resizeSession() {
        if (!this.match || !this.host.canType())
            return;
        clearTimeout(this.resizeTimer);
        this.resizeTimer = window.setTimeout(() => {
            const s = this.host.screen();
            if (!s)
                return;
            const n = this.cells();
            if (n.cols !== s.size.cols || n.rows !== s.size.rows)
                this.host.send({ t: "resize", session: this.host.id(), size: n });
        }, 120);
    }
    /// The connection came back: take the session's size again.
    reassert() {
        const s = this.host.screen();
        if (!this.match || !s)
            return;
        this.host.send({ t: "subscribe", session: this.host.id(), size: this.cells(), control: true });
    }
    /// How many cells fit above the soft keyboard, at the current text size.
    cells() {
        const m = measure(this.size);
        const vv = window.visualViewport;
        const avail = Math.min(this.wrap.clientHeight, (vv ? vv.height : window.innerHeight) - this.wrap.getBoundingClientRect().top - 2);
        return fitCells(this.wrap.clientWidth - 8, avail, m.cw, m.ch);
    }
    setMatch(on) {
        const s = this.host.screen();
        if (!s || !this.host.canType())
            return;
        if (on && !this.match) {
            this.origSize = { ...s.size };
            this.match = true;
            // Taking control with this screen's size; later changes are `resize` messages.
            this.zoom = "size";
            store.set("zoom", "size");
            this.host.send({ t: "subscribe", session: this.host.id(), size: this.cells(), control: true });
        }
        else if (!on && this.match) {
            this.match = false;
            if (this.origSize)
                this.host.send({ t: "resize", session: this.host.id(), size: this.origSize });
            this.origSize = null;
        }
        this.schedule(true);
        this.updateChrome();
        this.host.changed();
    }
    /// This terminal is going away (another session, another page): hand the size back.
    release() {
        if (this.match)
            this.setMatch(false);
        this.fling && cancelAnimationFrame(this.fling);
        this.input.blur();
    }
    // ── the key row and the menu ─────────────────────────────────────────────────────────────
    paintSticky() {
        for (const [m, b] of this.stickyBtns) {
            b.classList.toggle("on", this.sticky.has(m));
            b.classList.toggle("lock", this.sticky.locked(m));
        }
    }
    buildKeybar() {
        // A key that doesn't take the keyboard's focus from the terminal.
        const stay = (e) => e.preventDefault();
        const btn = (label, run, title = tip("term.keys"), cls = "") => h("button", { class: cls, title, onpointerdown: stay, onmousedown: stay, onclick: run }, label);
        /// A key that repeats while it is held, like the arrows on a keyboard.
        const key = (label, code, mods = 0, repeat = false, cls = "") => {
            const b = btn(label, () => { }, tip("term.keys"), cls);
            let timer = 0, again = 0, fired = false;
            const stop = () => { clearTimeout(timer); clearInterval(again); };
            b.onclick = null;
            b.addEventListener("click", (e) => { if (e.detail === 0 || !fired)
                this.key({ code, mods }); fired = false; });
            if (repeat) {
                b.addEventListener("pointerdown", () => {
                    fired = false;
                    timer = window.setTimeout(() => { fired = true; this.key({ code, mods }); again = window.setInterval(() => this.key({ code, mods }), 70); }, 380);
                });
                for (const ev of ["pointerup", "pointerleave", "pointercancel"])
                    b.addEventListener(ev, stop);
            }
            return b;
        };
        const mod = (label, m) => {
            const b = btn(label, () => { this.sticky.tap(m); this.paintSticky(); this.focus(); }, tip("term.keys"), "mod");
            this.stickyBtns.set(m, b);
            return b;
        };
        const ch = (c, mods = 0) => key(c, { t: "char", c }, mods);
        const ctrl = (c) => key(`^${c.toUpperCase()}`, { t: "char", c }, MOD.CTRL);
        return h("div", { class: "keys term-keys", title: tip("term.keys") }, key("Esc", { t: "esc" }), key("Tab", { t: "tab" }), mod("Ctrl", MOD.CTRL), mod("Alt", MOD.ALT), mod("⇧", MOD.SHIFT), key("←", { t: "left" }, 0, true), key("↓", { t: "down" }, 0, true), key("↑", { t: "up" }, 0, true), key("→", { t: "right" }, 0, true), key("⏎", { t: "enter" }), key("Home", { t: "home" }), key("End", { t: "end" }), key("PgUp", { t: "page_up" }, 0, true), key("PgDn", { t: "page_down" }, 0, true), key("Del", { t: "delete" }, 0, true), ctrl("c"), ctrl("d"), ctrl("z"), ctrl("l"), ctrl("r"), ctrl("a"), ctrl("e"), ctrl("w"), ch("|"), ch("~"), ch("/"), ch("-"), ch("_"), ch("\\"), ch("`"), ch("{"), ch("}"), ch("["), ch("]"), ch("<"), ch(">"), ch("&"), ch("*"), btn("F▾", () => this.fkeys(), tip("term.keys")), btn("Paste", () => void this.paste(), tip("term.paste")), btn("Aa", () => this.options(), tip("term.options")));
    }
    fkeys() {
        menu("Function keys", Array.from({ length: 12 }, (_, i) => ({ label: `F${i + 1}`, run: () => { this.key({ code: { t: "f", n: i + 1 }, mods: 0 }); this.focus(); } })));
    }
    /// What the selection bar offers.
    selectionBar() {
        const stay = (e) => e.preventDefault();
        const url = this.selectedText().trim();
        this.bar.replaceChildren(h("button", { class: "primary", title: tip("term.copy"), onpointerdown: stay, onclick: () => void this.copy() }, "Copy"), ...(/^https?:\/\/\S+$/.test(url) ? [h("button", { title: tip("term.link"), onpointerdown: stay, onclick: () => { window.open(url, "_blank", "noopener,noreferrer"); this.clearSelect(); } }, "Open")] : []), ...(this.query ? [h("button", { title: tip("term.find"), onpointerdown: stay, onclick: () => void this.find(this.query, -1) }, "↑"), h("button", { title: tip("term.find"), onpointerdown: stay, onclick: () => void this.find(this.query, 1) }, "↓")] : []), h("button", { title: tip("term.select"), onpointerdown: stay, onclick: () => void this.selectAll() }, "All"), ...(this.host.canType() ? [h("button", { title: tip("term.paste"), onpointerdown: stay, onclick: () => { this.clearSelect(); void this.paste(); } }, "Paste")] : []), h("button", { onpointerdown: stay, onclick: () => this.clearSelect() }, "✕"));
        return this.bar;
    }
    async selectAll() {
        const d = await this.freeze();
        if (!d)
            return;
        this.sel = { a: { row: 0, col: 0 }, b: { row: d.rows.length - 1, col: Math.max(d.size.cols - 1, 0) } };
        this.schedule(true);
        this.updateChrome();
    }
    /// Find `query` in the history and screen, from the selection (or the bottom) in `dir`.
    async find(query, dir = 1) {
        const d = await this.freeze();
        const s = this.host.screen();
        if (!d || !s || !query)
            return;
        this.query = query;
        const n = d.rows.length;
        const from = this.sel ? ordered(this.sel)[dir === 1 ? 1 : 0] : dir === 1 ? { row: 0, col: -1 } : { row: n - 1, col: Infinity };
        const hit = findIn(d.rows, query, from, dir);
        if (!hit) {
            this.host.toast(`“${query}” isn't there`);
            return;
        }
        this.sel = hit;
        // Put the match in the middle of the window.
        const top = Math.max(0, hit.a.row - Math.floor(s.size.rows / 2));
        this.offset = Math.min(Math.max(d.rows.length - s.size.rows - top, 0), maxOffset(d.rows.length, s.size.rows));
        this.bar.hidden = true;
        this.schedule(true);
        this.updateChrome();
    }
    /// The program rang the bell: a flash, and a buzz where the phone has one.
    bell() {
        this.el.classList.add("bell");
        setTimeout(() => this.el.classList.remove("bell"), 160);
        if (this.typing)
            navigator.vibrate?.(60);
    }
    link(e) {
        const d = this.view();
        if (!d)
            return null;
        const p = this.pos(e);
        const row = d.rows[p.cell.row] ?? [];
        return urlAt(row, p.col);
    }
    options() {
        const on = (b) => (b ? "on" : "off");
        const shown = Math.round(this.geo.px || this.size);
        const can = this.host.canType();
        menu("The terminal", [
            { label: this.fit ? "Show at full size" : "Fit to the width", hint: this.fit ? "Readable text, scroll sideways" : "Shrink the whole screen into view", title: tip("term.zoom"),
                run: () => this.setZoom(this.fit ? "size" : "fit") },
            this.zoom !== "auto" && { label: "Size it automatically", hint: `Fit to the width while the text is ${READABLE_PX}px or more, else full size`, title: tip("term.zoom"), run: () => this.setZoom("auto") },
            { label: "Bigger text", hint: `${shown}px · or pinch out`, title: tip("term.zoom"), run: () => this.stepZoom(1) },
            { label: "Smaller text", hint: `${shown}px · or pinch in`, title: tip("term.zoom"), run: () => this.stepZoom(-1) },
            { label: `Follow the cursor: ${on(this.follow)}`, hint: "When the screen is wider than the box", run: () => { this.follow = !this.follow; store.set("follow", this.follow ? "1" : "0"); } },
            can && { label: `On-screen keyboard: ${on(this.keyboard)}`, hint: "Off keeps a hardware keyboard's keys without covering the screen", run: () => { this.keyboard = !this.keyboard; store.set("keyboard", this.keyboard ? "1" : "0"); this.setKeyboard(); if (this.typing) {
                    this.input.blur();
                    this.focus();
                } } },
            can && { label: `Plain keys (no suggestions): ${on(this.plain)}`, hint: "Letters go exactly as pressed: no predictions or autocorrect. Also turns dictation (the mic) off on most keyboards", title: tip("term.plain"), run: () => this.setPlain(!this.plain) },
            can && { label: `Predict typing: ${this.predict.mode}`, hint: this.predict.mode === "off" ? "Never: each letter shows once the session echoes it" : `On a slow connection, letters show at once, underlined, until the session echoes them${this.predict.srtt !== null ? ` · echo here: ${Math.round(this.predict.srtt)} ms${this.predict.slow ? ", predicting" : ""}` : ""}`, title: tip("term.predict"), run: () => this.setPredict(this.predict.mode === "off" ? "auto" : "off") },
            can && { label: `Mouse to the program: ${on(this.mouseApp)}`, hint: "Clicks and the wheel, when it asks for them", title: tip("term.mouse"), run: () => { this.mouseApp = !this.mouseApp; store.set("mouse", this.mouseApp ? "1" : "0"); } },
            can && { label: this.match ? "Stop resizing the session" : "Resize the session to this screen", hint: "Everyone attached sees the new size; the last to type decides", title: tip("term.resize"), run: () => this.setMatch(!this.match) },
            { label: "Find in the history…", hint: this.query ? `Last: ${this.query}` : "The text of the session and what scrolled off", title: tip("term.find"), run: () => { form("Find", [{ key: "q", label: "Text", value: this.query, required: true }], "Find", async (v) => { await this.find(String(v.q), -1); }); } },
            { label: "Select all and copy", hint: "The history and the screen", title: tip("term.copy"), run: async () => { await this.selectAll(); await this.copy(); } },
            this.host.agent() && { label: this.doc && this.doc.source !== "terminal" ? "Read the terminal's own lines" : "Read the conversation", hint: "Its prompts, replies and tool calls, or what the terminal printed; ↓ Live goes back", title: tip("term.history"), run: () => this.showHistory(otherView(this.doc?.source ?? "terminal")) },
            { label: "Jump to the top of the history", title: tip("term.scroll"), run: async () => { const d = await this.freeze(); const s = this.host.screen(); if (d && s) {
                    this.offset = maxOffset(d.rows.length, s.size.rows);
                    this.schedule();
                    this.updateChrome();
                } } },
        ]);
    }
}
const modsOf = (e) => (e.shiftKey ? MOD.SHIFT : 0) | (e.altKey ? MOD.ALT : 0) | (e.ctrlKey ? MOD.CTRL : 0);
const dist = (a, b) => Math.max(1, Math.hypot(a.x - b.x, a.y - b.y));
const mid = (a, b) => ({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 });
/// The zoom kept on this device; before there was one, a fit flag (which was the default).
function zoomOf(zoom, fit) {
    if (zoom === "auto" || zoom === "fit" || zoom === "size")
        return zoom;
    return fit === "1" ? "fit" : fit === "0" ? "size" : "auto";
}
/// A cell's width over the font size, for the font the terminal draws with.
let ratio = 0;
function charRatio() {
    if (!ratio) {
        const ctx = document.createElement("canvas").getContext("2d");
        ctx.font = `100px ${FAMILY}`;
        ratio = ctx.measureText("M").width / 100 || 0.6;
    }
    return ratio;
}
/// The size of a cell at this font size.
function measure(px) {
    return { cw: charRatio() * px, ch: Math.round(px * 1.25) };
}
