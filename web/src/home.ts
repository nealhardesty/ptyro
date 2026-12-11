// Home (SPEC §26.10–§26.15): Mission Control & classic Projects view. In Missions mode, active
// sessions and uncommitted/unpushed worktrees appear as Mission Cards alongside a live Mission
// Dossier (with inline triage, Quick-Steer, Living Briefs, and Activity X-Ray), while quiet
// projects stay compact rows underneath. Classic Projects mode remains one tap away.

import { conn } from "./conn.js";
import { can } from "./data.js";
import { actions, ago, badge, bar, enc, errText, go, h, poll, ui, views } from "./kit.js";
import type { Child as DomChild } from "./kit.js";
import { historyOf } from "./library.js";
import { machineChip } from "./machines.js";
import { modelLabel } from "./screen.js";
import { newTask } from "./sessions.js";
import {
  ACTIVITY_FILTERS, CAPS, HANGING, SECTIONS, TITLES, VERBS,
  activitySummary, awayLine, flagLabel, headline, sinceSeenText, span, spark, stepBar, stepSymbol,
  verdictLabel,
} from "./homekit.js";
import type {
  ActivityEntry, ActivityFilter, ActivityXRay, Child as Subagent, FleetAnswer, HomeLayout,
  HomeView, MissionCard, MissionFlag, Row, SecondOpinion, Section, StandupBrief, Thing,
} from "./homekit.js";

const ACTIONS = {
  "home": "Home: everything, ranked. What needs you, what was left hanging, what is being worked on and what is quiet, with Mission Control and every profile's usage",
  "home.go": "Go to it: the session (a sleeping one is woken), the worktree with work nobody is running, or what was kept of a session that is gone",
  "home.unfold": "Unfold a project: where it was left off, what happened there lately, and the files that work touched most",
  "home.continue": "Start a task in this project that picks up where it was left off",
  "home.put_away": "Put this away until it changes (only what was left hanging)",
  "home.restore": "Bring back everything that was put away",
  "home.usage": "Every profile's usage of every agent: each window it reports, how full, and when it resets",
  "home.layout": "Switch Home between Mission Control (active sessions as Mission Cards + Dossier) and classic Projects view",
  "home.brief": "Refresh a mission's Living Brief from its live transcript",
  "home.steer": "Send a quick steering message directly to a live session without leaving Home",
  "home.answer": "Answer a blocked mission's permission prompt (Allow, Always, or Deny) directly from Home",
  "home.activity": "Inspect and filter a mission's Activity X-Ray (All, Commands, Files, Attention)",
  "home.standup": "View or refresh the read-only Return-from-Away Executive Standup for this profile",
  "home.ask": "Ask your fleet a read-only question across one profile's active missions and knowledge base",
  "home.opinion": "Request a cross-vendor Second Opinion on a mission's bounded git diff",
} as const;
const tip = actions(ACTIONS);

const XRAY_INITIAL_CAP = 40;
const WIDE_BP = 960;

const state = {
  view: null as HomeView | null,
  error: "",
  open: null as string | null,
  full: new Set<Section>(),
  asking: false,
  again: 0,
  layoutOverride: null as HomeLayout | null,
  selected: null as string | null,
  mobileDetail: false,
  steerOpen: null as string | null,
  steerDrafts: new Map<string, string>(),
  steering: new Set<string>(),
  answering: new Set<string>(),
  refreshingBrief: new Set<string>(),
  activityFilter: "all" as ActivityFilter,
  activityFor: null as string | null,
  activity: null as ActivityXRay | null,
  activityLoading: false,
  activityError: "",
  activityReqId: 0,
  activityShowAll: false,
  standup: null as StandupBrief | null,
  standupLoading: false,
  askDraft: "",
  askLoading: false,
  askAnswer: null as FleetAnswer | null,
  opinionLoading: new Set<string>(),
  opinions: new Map<string, SecondOpinion>(),
  pendingRender: false,
};

function isEditingSteer(): boolean {
  const active = document.activeElement;
  return !!active && (active.classList.contains("steer-input") || active.classList.contains("fleet-ask-input"));
}

function safeRender(force = false): void {
  if (!force && isEditingSteer()) {
    state.pendingRender = true;
    return;
  }
  state.pendingRender = false;
  ui.render();
}

function effectiveLayout(v: HomeView): HomeLayout {
  if (state.layoutOverride) return state.layoutOverride;
  if (v.layout === "projects") return "projects";
  return v.missions && v.missions.length > 0 ? "missions" : "projects";
}

function selectedMission(v: HomeView): MissionCard | null {
  const list = v.missions ?? [];
  if (!list.length) return null;
  if (state.selected) {
    const found = list.find((m) => m.key === state.selected);
    if (found) return found;
  }
  return list[0];
}

/// Fetch Activity X-Ray for `sessionId` with `filter`.
async function loadActivity(sessionId: string, filter: ActivityFilter, force = false): Promise<void> {
  const key = `${sessionId}:${filter}`;
  if (!force && state.activityFor === key && (state.activityLoading || state.activity || state.activityError)) return;
  const reqId = ++state.activityReqId;
  const sameSession = state.activity?.session === sessionId;
  state.activityFor = key;
  state.activityLoading = true;
  state.activityError = "";
  if (!sameSession) {
    state.activity = null;
    state.activityShowAll = false;
  }
  safeRender(force);
  try {
    const r = await conn.request({ t: "home_activity", session: sessionId, filter });
    if (reqId !== state.activityReqId) return;
    state.activity = (r.activity as ActivityXRay) ?? null;
    state.activityError = "";
  } catch (e) {
    if (reqId !== state.activityReqId) return;
    const msg = errText(e);
    state.activity = null;
    state.activityError = /unknown variant|unsupported/i.test(msg)
      ? "Activity X-Ray requires a newer ptyro daemon (More → Updates)."
      : msg;
  }
  if (reqId === state.activityReqId) {
    state.activityLoading = false;
    safeRender(false);
  }
}

function syncActivityForSelection(v: HomeView, refreshLive: boolean): void {
  if (effectiveLayout(v) !== "missions") return;
  const m = selectedMission(v);
  if (!m?.session_id) {
    if (state.activityFor || state.activity || state.activityError) {
      state.activityFor = null;
      state.activity = null;
      state.activityError = "";
      state.activityLoading = false;
    }
    return;
  }
  const key = `${m.session_id}:${state.activityFilter}`;
  if (state.activityFor !== key) {
    void loadActivity(m.session_id, state.activityFilter, false);
  } else if (refreshLive && m.live && !state.activityLoading) {
    void loadActivity(m.session_id, state.activityFilter, true);
  }
}

/// Ask for the view (with the unfolded row's trail). `here`: because of something you did.
async function load(here: boolean, extra: object = {}): Promise<void> {
  if (state.asking) { state.again = Date.now(); return; }
  state.asking = true;
  try {
    const r = await conn.request({ t: "home", trail: state.open, here, ...extra });
    state.view = r.home as HomeView;
    state.error = "";
    if (state.open && !state.view.rows.some((x) => x.key === state.open)) state.open = null;
    const missions = state.view.missions ?? [];
    if (state.selected && !missions.some((m) => m.key === state.selected)) {
      state.selected = missions[0]?.key ?? null;
      state.mobileDetail = false;
    } else if (!state.selected && missions.length) {
      state.selected = missions[0].key;
    }
    // Clear local brief-refresh flags once the daemon confirms or finishes.
    for (const sid of [...state.refreshingBrief]) {
      const card = missions.find((m) => m.session_id === sid);
      if (!card || !card.brief_refreshing) state.refreshingBrief.delete(sid);
    }
  } catch (e) {
    state.error = /unknown variant|unsupported/i.test(errText(e))
      ? "This computer's ptyro is older than home: update it (More → Updates), then open this again."
      : errText(e);
  }
  state.asking = false;
  safeRender(here);
  if (state.view) syncActivityForSelection(state.view, !here);
  if (state.again) { state.again = 0; void load(false); }
}

let settle = 0;
conn.listeners.add((msg: any) => {
  if (!location.hash.startsWith("#/home")) return;
  if (msg.t === "connected") { void load(true); return; }
  if (msg.t !== "event" || msg.event?.t === "host_load") return;
  // Whatever changed, home shows it: asked again once things settle.
  clearTimeout(settle);
  settle = window.setTimeout(() => void load(false), 700);
});
document.addEventListener("visibilitychange", () => { if (document.visibilityState === "visible" && location.hash.startsWith("#/home")) void load(true); });
let shownAt = "";
window.addEventListener("hashchange", () => { if (location.hash.startsWith("#/home") && shownAt !== location.hash) void load(true); shownAt = location.hash; });

/// A page opened with nowhere to go (no `#…` at all) opens on home, when `[ui] home_at_start`
/// says so. `#/` is always the sessions.
export async function landOnHome(): Promise<void> {
  if (location.hash !== "" && location.hash !== "#") return;
  try {
    const r = await conn.request({ t: "home", here: true });
    if (!(r.home as HomeView).at_start || (location.hash !== "" && location.hash !== "#")) return;
    state.view = r.home;
    go("#/home");
  } catch { /* an older daemon: the sessions, as before */ }
}

const levelClass = (l: string): string => (l === "limited" ? "bad" : l === "warn" ? "warn" : "");
const nextKind = (next: string): string =>
  ["answer", "failed", "look"].includes(next) ? "bad"
    : next === "review" ? "ok"
      : next === "working" ? "info"
        : HANGING.includes(next) || next === "limit" ? "warn"
          : "";
const flagKind = (f: MissionFlag): string => (f.t === "collision" || f.t === "risky_cmd" ? "bad" : "warn");

/// ⏎ on a thing: where it is.
async function goTo(row: Row, t: Thing): Promise<void> {
  if (t.session) {
    go(`#/s/${enc(t.session)}`);
    return;
  }
  if (t.next === "commit" || t.next === "push") { if (t.worktree) go(`#/wt/${enc(t.worktree)}`); return; }
  if (t.item) { go(`#/library/k/${enc(t.item)}`); return; }
  if (row.project) newTask(`p:${row.project}`);
}

async function putAway(key: string, stamp: string): Promise<void> {
  await load(true, { dismiss: { key, stamp } });
  ui.toast("Put away until it changes");
}

async function answerMission(sessionId: string, decision: "allow" | "always" | "deny"): Promise<void> {
  if (state.answering.has(sessionId)) return;
  state.answering.add(sessionId);
  safeRender(true);
  try {
    await conn.request({ t: "answer", addr: sessionId, decision });
    ui.toast(decision === "deny" ? "Denied" : decision === "always" ? "Always allowed" : "Allowed");
  } catch (e) {
    if ((e as { code?: string }).code === "conflict") ui.toast("That prompt changed — refreshing");
    else ui.fail(errText(e));
  } finally {
    state.answering.delete(sessionId);
    void load(true);
  }
}

async function steerMission(m: MissionCard, raw: string): Promise<void> {
  const sid = m.session_id;
  const text = raw.trim();
  if (!sid || !text || state.steering.has(sid)) return;
  state.steering.add(sid);
  safeRender(true);
  try {
    await conn.request({ t: "send_text", addr: sid, text, enter: true, wait_ready_ms: 5000 });
    state.steerDrafts.delete(sid);
    if (state.steerOpen === m.key) state.steerOpen = null;
    ui.toast(`Sent to ${m.session_name ?? m.project_name}`);
    void load(true);
  } catch (e) {
    ui.fail(errText(e));
  } finally {
    state.steering.delete(sid);
    safeRender(true);
  }
}

async function refreshBrief(sessionId: string | null): Promise<void> {
  const key = sessionId ?? "*";
  if (state.refreshingBrief.has(key)) return;
  state.refreshingBrief.add(key);
  safeRender(true);
  try {
    await conn.request({ t: "home_refresh_brief", session: sessionId });
    ui.toast(sessionId ? "Refreshing brief…" : "Refreshing active briefs…");
    void load(true);
  } catch (e) {
    state.refreshingBrief.delete(key);
    ui.fail(errText(e));
    safeRender(true);
  }
}

function selectMission(m: MissionCard, openMobile: boolean): void {
  const changed = state.selected !== m.key;
  state.selected = m.key;
  if (openMobile && window.innerWidth < WIDE_BP) {
    state.mobileDetail = true;
    window.scrollTo({ top: 0 });
  }
  if (changed) state.activityShowAll = false;
  safeRender(true);
  if (m.session_id) void loadActivity(m.session_id, state.activityFilter, false);
  else {
    state.activityFor = null;
    state.activity = null;
    state.activityError = "";
    state.activityLoading = false;
  }
}

function setLayout(layout: HomeLayout): void {
  state.layoutOverride = layout;
  state.mobileDetail = false;
  safeRender(true);
  if (state.view && layout === "missions") syncActivityForSelection(state.view, false);
}

// ── classic project rows & trails ───────────────────────────────────────────────────────────

function thingLine(row: Row, t: Thing, first: boolean): HTMLElement {
  const where = [t.session_name ?? t.worktree_name, t.left, first && row.things.length > 1 ? `+${row.things.length - 1} more` : "", t.at_ms ? ago(t.at_ms) : ""].filter(Boolean).join(" · ");
  const kind = nextKind(t.next);
  return h("div", { class: `home-thing tap ${t.next}`, title: tip("home.go"), onclick: (e: Event) => { e.stopPropagation(); void goTo(row, t); } },
    VERBS[t.next] ? badge(VERBS[t.next], kind) : null,
    h("span", { class: "said" }, t.text),
    h("span", { class: "where" }, where));
}

function trailOf(row: Row, v: HomeView): HTMLElement {
  const trail = v.trail?.key === row.key ? v.trail : null;
  const kids: DomChild[] = row.things.slice(1).map((t) => thingLine(row, t, false));
  if (!trail) kids.push(h("p", { class: "sub" }, "…"));
  const l = trail?.left_off;
  if (l) {
    const open = (): void => { if (l.session) go(`#/s/${enc(l.session)}`); else if (l.addr) go(`#/library/k/${enc(l.addr)}`); };
    kids.push(h("div", { class: "home-left tap", title: tip("home.go"), onclick: (e: Event) => { e.stopPropagation(); open(); } },
      h("div", { class: "sub" }, `left off · ${ago(l.at_ms)} ago`),
      l.you ? h("div", {}, h("b", {}, "you: "), l.you) : null,
      l.reply ? h("div", {}, h("b", {}, `${l.agent ?? "agent"}: `), l.reply) : null));
  }
  let day = "";
  for (const e of trail?.entries ?? []) {
    const d = new Date(e.at_ms).toLocaleDateString(undefined, { weekday: "short", month: "short", day: "numeric" });
    if (d !== day) { kids.push(h("h4", { class: "day" }, d)); day = d; }
    kids.push(h("a", { class: "home-entry", href: e.session ? `#/s/${enc(e.session)}` : `#/library/k/${enc(e.addr)}`, onclick: (ev: Event) => ev.stopPropagation() },
      badge(e.kind), h("span", { class: "said" }, e.title), h("span", { class: "where" }, e.detail ?? "")));
  }
  if (trail?.hot.length) kids.push(h("p", { class: "sub home-hot" }, "hot files: ", trail.hot.map((x) => `${x.path} ×${x.count}`).join(" · ")));
  if (trail && !l && !trail.entries.length) {
    kids.push(h("p", { class: "sub" }, v.memory === "off" ? "The knowledge base is off: a trail needs it (Settings → Knowledge)."
      : !row.project ? "Sessions of no project have no trail."
        : row.machine ? `Its trail is on ${row.machine}: open ptyro there to see it.`
          : "Nothing kept of it yet: its trail fills in as agents work here."));
  }
  const next = row.things[0];
  const from = next.item ?? l?.addr;
  const stop = (f: () => unknown) => (e: Event): void => { e.stopPropagation(); void f(); };
  kids.push(bar(
    row.project && can("control") ? h("button", { class: "primary", onclick: stop(() => newTask(`p:${row.project}`)) }, "New task") : null,
    row.project && from && can("control") ? h("button", { title: tip("home.continue"), onclick: stop(() => newTask(`p:${row.project}`, `Pick up where this was left off (read it first: \`ptyro kb show ${from}\`). `)) }, "Continue") : null,
    row.project && !row.machine ? h("button", { onclick: stop(() => historyOf(null, row.name)) }, "Its history") : null,
    row.project ? h("a", { class: "button", href: `#/proj/${enc(row.project)}`, onclick: (e: Event) => e.stopPropagation() }, "The project") : null,
    HANGING.includes(next.next) && can("control") ? h("button", { title: tip("home.put_away"), onclick: stop(() => putAway(next.key, next.stamp)) }, "Put away") : null));
  return h("div", { class: "home-trail" }, ...kids);
}

function rowOf(row: Row, v: HomeView): HTMLElement {
  const open = state.open === row.key;
  const toggle = (e: Event): void => {
    e.stopPropagation();
    state.open = open ? null : row.key;
    safeRender(true);
    if (!open) void load(true);
  };
  const week = spark(row.week);
  return h("div", { class: `home-row ${row.section} ${open ? "open" : ""}` },
    h("div", { class: "home-head tap", onclick: () => void goTo(row, row.things[0]), title: tip("home.go") },
      h("div", { class: "name" }, machineChip(row.machine ? `${row.machine}:` : null), row.machine ? " " : null, row.name,
        week ? h("span", { class: "spark", title: "Prompts a day, the last seven days" }, ` ${week}`) : null,
        row.working ? h("small", {}, ` ${row.working} working`) : null),
      thingLine(row, row.things[0], true),
      h("button", { class: "icon unfold", title: tip("home.unfold"), "aria-label": open ? "Fold" : "Unfold", "aria-expanded": String(open), onclick: toggle }, open ? "▾" : "▸")),
    open ? trailOf(row, v) : null);
}

// ── Mission Control cards & Dossier (HOME2.6) ───────────────────────────────────────────────

function agentLabel(m: MissionCard): string {
  if (!m.agent) return "";
  const ml = m.model ? modelLabel(m.model) : "";
  return ml ? `${m.agent} ${ml}` : m.agent;
}

function openLinkFor(m: MissionCard, primary: boolean): HTMLElement | null {
  const cls = primary ? "button small primary" : "button small";
  const stop = (e: Event): void => e.stopPropagation();
  if (m.session_id) return h("a", { class: cls, href: `#/s/${enc(m.session_id)}`, title: tip("home.go"), onclick: stop }, "Open terminal");
  if ((m.next === "commit" || m.next === "push") && m.worktree_id) return h("a", { class: cls, href: `#/wt/${enc(m.worktree_id)}`, title: tip("home.go"), onclick: stop }, "Open worktree");
  if (m.item) return h("a", { class: cls, href: `#/library/k/${enc(m.item)}`, title: tip("home.go"), onclick: stop }, "Open in library");
  if (m.project_id) return h("a", { class: cls, href: `#/proj/${enc(m.project_id)}`, title: tip("home.go"), onclick: stop }, "Open project");
  return null;
}

function answerBar(sessionId: string): HTMLElement {
  const busy = state.answering.has(sessionId);
  const act = (d: "allow" | "always" | "deny") => (e: Event): void => {
    e.stopPropagation();
    void answerMission(sessionId, d);
  };
  return h("div", { class: "actions mc-answer", title: tip("home.answer"), onclick: (e: Event) => e.stopPropagation() },
    h("button", { class: "allow small", disabled: busy, onclick: act("allow") }, "Allow"),
    h("button", { class: "small", disabled: busy, onclick: act("always") }, "Always"),
    h("button", { class: "deny small", disabled: busy, onclick: act("deny") }, "Deny"));
}

function steerForm(m: MissionCard, compact: boolean): HTMLElement | null {
  const sid = m.session_id;
  if (!sid || !m.live || !can("control")) return null;
  const busy = state.steering.has(sid);
  const input = h("input", {
    class: "steer-input",
    type: "text",
    value: state.steerDrafts.get(sid) ?? "",
    placeholder: compact ? "Quick steer…" : `Steer ${m.session_name ?? "this session"}…`,
    "aria-label": "Quick-steer message",
    autocapitalize: "sentences",
    disabled: busy,
    onclick: (e: Event) => e.stopPropagation(),
    oninput: () => { state.steerDrafts.set(sid, input.value); },
    onblur: () => {
      if (state.pendingRender) {
        state.pendingRender = false;
        ui.render();
      }
    },
  }) as HTMLInputElement;
  const sendBtn = h("button", { type: "submit", class: "small primary", disabled: busy }, busy ? "Sending…" : "Send");
  const form = h("form", {
    class: `steer-form${compact ? " compact" : ""}`,
    title: tip("home.steer"),
    onclick: (e: Event) => e.stopPropagation(),
    onsubmit: (e: Event) => {
      e.preventDefault();
      e.stopPropagation();
      void steerMission(m, input.value);
    },
  }, input, sendBtn);
  return form;
}

function subagentSummaryPill(subs?: Subagent[]): HTMLElement | null {
  if (!subs?.length) return null;
  const running = subs.filter((c) => c.running);
  if (running.length) {
    const active = running.find((c) => c.current_activity);
    const label = `● ${running.length} subagent${running.length === 1 ? "" : "s"}`;
    const act = active?.current_activity ? ` · ${active.current_activity}` : "";
    return h("span", { class: "sub-pill running" }, label, act ? h("span", { class: "sub-act" }, act) : null);
  }
  return h("span", { class: "sub-pill done" }, `✓ ${subs.length} subagent${subs.length === 1 ? "" : "s"} done`);
}

function missionCardEl(m: MissionCard, v: HomeView, isSelected: boolean): HTMLElement {
  const stop = (fn: () => unknown) => (e: Event): void => { e.stopPropagation(); void fn(); };
  const verb = m.verb || VERBS[m.next] || m.next;
  const wtLabel = m.worktree_name && m.worktree_name !== "@root" ? m.worktree_name : "";
  const brLabel = m.branch && m.branch !== wtLabel ? m.branch : "";
  const ag = agentLabel(m);
  const ctxCls = m.context_percent != null ? (m.context_percent >= 90 ? "bad" : m.context_percent >= 75 ? "warn" : "") : "";
  const barText = stepBar(m.steps, 5);
  const curStep = m.steps?.find((s) => s.status === "in_progress");
  const ssText = sinceSeenText(m.since_seen);
  const canBrief = !!m.session_id && !m.private && v.briefs_mode !== "off" && can("control");
  const isBriefBusy = !!(m.brief_refreshing || (m.session_id && state.refreshingBrief.has(m.session_id)));
  const steerExpanded = state.steerOpen === m.key;

  const metaParts: DomChild[] = [];
  if (ag) metaParts.push(h("span", { class: "mc-chip" }, ag));
  if (m.context_percent != null) metaParts.push(h("span", { class: `mc-chip ${ctxCls}` }, `${m.context_percent}% ctx`));
  if (m.diffstat) metaParts.push(h("span", { class: "mc-chip mono" }, m.diffstat));
  if (m.left) metaParts.push(h("span", { class: "mc-chip mono" }, m.left));
  if (m.session_name && m.session_name !== wtLabel) metaParts.push(h("span", { class: "mc-chip muted" }, m.session_name));
  if (m.private) metaParts.push(h("span", { class: "mc-chip muted" }, "◌ private"));

  const subRow: DomChild[] = [];
  if (barText) {
    subRow.push(h("span", { class: "mc-steps mono" }, barText, curStep ? h("span", { class: "mc-cur" }, ` · ▸ ${curStep.title}`) : null));
  }
  const subPill = subagentSummaryPill(m.subagents);
  if (subPill) subRow.push(subPill);
  if (ssText) subRow.push(h("span", { class: "mc-delta" }, `Δ ${ssText}`));
  for (const fl of m.flags ?? []) {
    subRow.push(h("span", { class: `flag-pill ${flagKind(fl)}` }, flagLabel(fl)));
  }

  return h("article", {
    class: `mission-card ${m.section}${isSelected ? " selected" : ""}${m.next === "answer" ? " blocked" : ""}`,
    tabindex: "0",
    "aria-selected": String(isSelected),
    onclick: () => selectMission(m, true),
    onkeydown: (e: KeyboardEvent) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); selectMission(m, true); } },
  },
  h("div", { class: "mc-head" },
    badge(verb, nextKind(m.next)),
    h("span", { class: "mc-proj" }, machineChip(m.machine ? `${m.machine}:` : null), m.machine ? " " : null, m.project_name),
    m.workspace ? h("span", { class: "mc-pill ws" }, m.workspace) : null,
    wtLabel ? h("span", { class: "mc-pill wt" }, wtLabel) : null,
    brLabel ? h("span", { class: "mc-pill br mono" }, brLabel) : null,
    m.at_ms > 0 ? h("time", { class: "mc-age" }, ago(m.at_ms)) : null),
  metaParts.length ? h("div", { class: "mc-meta" }, ...metaParts) : null,
  m.goal ? h("div", { class: "mc-goal" }, m.goal) : null,
  m.summary && m.summary !== m.goal ? h("div", { class: "mc-summary" }, m.summary) : null,
  subRow.length ? h("div", { class: "mc-signals" }, ...subRow) : null,
  m.next === "answer" && m.session_id && can("approve") ? answerBar(m.session_id) : null,
  h("div", { class: "mc-actions" },
    h("button", { class: "small mc-dossier-btn", onclick: stop(() => selectMission(m, true)) }, "Dossier"),
    openLinkFor(m, false),
    m.live && m.session_id && can("control") ? h("button", {
      class: `small${steerExpanded ? " on" : ""}`,
      title: tip("home.steer"),
      onclick: stop(() => {
        state.steerOpen = steerExpanded ? null : m.key;
        safeRender(true);
      }),
    }, "Steer") : null,
    canBrief ? h("button", {
      class: "small",
      title: tip("home.brief"),
      disabled: isBriefBusy,
      onclick: stop(() => refreshBrief(m.session_id!)),
    }, isBriefBusy ? "Refreshing…" : "↻ Brief") : null,
    HANGING.includes(m.next) && can("control") ? h("button", {
      class: "small",
      title: tip("home.put_away"),
      onclick: stop(() => putAway(m.dismiss_key, m.dismiss_stamp)),
    }, "Put away") : null),
  steerExpanded ? steerForm(m, true) : null);
}

function formatDuration(ms?: number): string {
  if (ms == null || ms <= 0) return "";
  if (ms < 1000) return `${ms}ms`;
  if (ms < 60_000) return `${(ms / 1000).toFixed(1)}s`;
  return span(ms);
}

function xrayEntryEl(e: ActivityEntry): HTMLElement {
  const mark = e.failed ? "✗" : e.risky ? "⚠" : "·";
  const cls = e.failed ? "bad" : e.risky ? "warn" : "ok";
  const dur = formatDuration(e.duration_ms);
  const tail = e.output_tail?.trim();
  const tailFirst = tail ? tail.split(/\r?\n/)[0].slice(0, 120) : "";
  return h("div", { class: `xray-entry ${cls}` },
    h("div", { class: "xray-row" },
      h("span", { class: `xray-mark ${cls}` }, mark),
      h("span", { class: "xray-tool mono" }, e.tool),
      e.subagent ? h("span", { class: "sub-pill mono" }, `sub:${e.subagent}`) : null,
      h("span", { class: "xray-title mono" }, e.title),
      dur ? h("span", { class: "xray-dur muted mono" }, dur) : null),
    e.detail && e.detail !== e.title ? h("div", { class: "xray-detail sub" }, e.detail) : null,
    tail && e.failed ? h("details", { class: "xray-tail" },
      h("summary", { class: "mono" }, tailFirst || "Output tail"),
      h("pre", { class: "block" }, tail)) : null);
}

function xraySection(m: MissionCard): HTMLElement | null {
  const sid = m.session_id;
  if (!sid) return null;
  const xray = state.activity?.session === sid ? state.activity : null;
  const attnCount = xray ? xray.counts.failures + xray.counts.risky : 0;
  const summaryText = xray ? activitySummary(xray.counts) : "";

  const filters = h("div", { class: "xray-filters", title: tip("home.activity") },
    ...ACTIVITY_FILTERS.map((f) => {
      const active = state.activityFilter === f.id;
      const countText = f.id === "attention" && attnCount > 0 ? ` (${attnCount})` : "";
      return h("button", {
        class: `small${active ? " on" : ""}`,
        "aria-pressed": String(active),
        onclick: () => {
          state.activityFilter = f.id;
          state.activityShowAll = false;
          void loadActivity(sid, f.id, true);
        },
      }, `${f.label}${countText}`);
    }));

  let body: DomChild;
  if (state.activityLoading && !xray) {
    body = h("p", { class: "sub" }, "Reading live transcript…");
  } else if (state.activityError) {
    body = h("p", { class: "sub" }, state.activityError);
  } else if (xray && !xray.available) {
    body = h("p", { class: "sub" }, xray.reason || "Transcript unavailable.");
  } else if (xray && !xray.entries.length) {
    body = h("p", { class: "sub" }, "No matching activity.");
  } else if (xray) {
    const shown = state.activityShowAll ? xray.entries : xray.entries.slice(0, XRAY_INITIAL_CAP);
    body = h("div", { class: "xray-list" },
      ...shown.map(xrayEntryEl),
      shown.length < xray.entries.length ? h("button", {
        class: "small more",
        onclick: () => { state.activityShowAll = true; safeRender(true); },
      }, `Show all ${xray.entries.length} entries`) : null);
  } else {
    body = h("p", { class: "sub" }, "Waiting for Activity X-Ray…");
  }

  return h("section", { class: "dossier-sec xray-sec" },
    h("div", { class: "dossier-sec-head" },
      h("h4", {}, "Activity X-Ray"),
      summaryText ? h("span", { class: "xray-counts mono sub" }, summaryText) : null,
      h("button", {
        class: "icon small",
        title: tip("home.activity"),
        "aria-label": "Refresh Activity X-Ray",
        disabled: state.activityLoading,
        onclick: () => void loadActivity(sid, state.activityFilter, true),
      }, "↻")),
    filters,
    body);
}

function dossierOf(m: MissionCard, v: HomeView): HTMLElement {
  const title = m.session_name ?? m.worktree_name ?? m.project_name;
  const verb = m.verb || VERBS[m.next] || m.next;
  const ag = agentLabel(m);
  const canBrief = !!m.session_id && !m.private && v.briefs_mode !== "off" && can("control");
  const isBriefBusy = !!(m.brief_refreshing || (m.session_id && state.refreshingBrief.has(m.session_id)));
  const ssText = sinceSeenText(m.since_seen);

  const metaItems: DomChild[] = [
    m.project_id
      ? h("a", { class: "dm-chip link", href: `#/proj/${enc(m.project_id)}` }, m.project_name)
      : h("span", { class: "dm-chip" }, m.project_name),
  ];
  if (m.machine) metaItems.push(h("span", { class: "dm-chip" }, machineChip(`${m.machine}:`)));
  if (m.workspace) metaItems.push(h("span", { class: "dm-chip" }, `ws: ${m.workspace}`));
  if (m.worktree_name) {
    metaItems.push(m.worktree_id
      ? h("a", { class: "dm-chip link", href: `#/wt/${enc(m.worktree_id)}` }, `wt: ${m.worktree_name}`)
      : h("span", { class: "dm-chip" }, `wt: ${m.worktree_name}`));
  }
  if (m.branch) metaItems.push(h("span", { class: "dm-chip mono" }, m.branch));
  if (m.profile) metaItems.push(h("span", { class: "dm-chip" }, `profile: ${m.profile}`));
  if (ag) metaItems.push(h("span", { class: "dm-chip" }, ag));
  if (m.context_percent != null) metaItems.push(h("span", { class: `dm-chip${m.context_percent >= 90 ? " bad" : m.context_percent >= 75 ? " warn" : ""}` }, `ctx ${m.context_percent}%`));
  if (m.turns > 0) metaItems.push(h("span", { class: "dm-chip" }, `${m.turns} turn${m.turns === 1 ? "" : "s"}`));
  if (m.diffstat) metaItems.push(h("span", { class: "dm-chip mono" }, m.diffstat));
  if (m.left) metaItems.push(h("span", { class: "dm-chip mono" }, m.left));
  if (m.at_ms > 0) metaItems.push(h("span", { class: "dm-chip muted" }, `${ago(m.at_ms)} ago`));

  const briefNote = isBriefBusy
    ? "refreshing…"
    : m.brief_at_ms
      ? `updated ${ago(m.brief_at_ms)} ago${m.brief_source && m.brief_source !== "raw" ? ` · ${m.brief_source}` : ""}`
      : m.brief_source === "native" ? "native telemetry" : "";

  const kids: DomChild[] = [
    h("div", { class: "dossier-back" },
      h("button", { class: "small", onclick: () => { state.mobileDetail = false; safeRender(true); } }, "‹ All missions"),
      h("span", { class: "dossier-back-title" }, title)),
    h("div", { class: "dossier-head" },
      h("div", { class: "dossier-title-row" },
        h("h2", {}, title),
        badge(verb, nextKind(m.next)),
        m.held ? badge("held", "warn") : null,
        m.private ? badge("private") : null),
      h("div", { class: "dossier-meta" }, ...metaItems)),
  ];

  // Blocked permission triage callout
  if (m.next === "answer" && m.session_id) {
    kids.push(h("div", { class: "dossier-callout bad" },
      h("div", { class: "callout-text" }, m.text),
      can("approve") ? answerBar(m.session_id) : null));
  }

  // Action bar
  kids.push(bar(
    openLinkFor(m, true),
    canBrief ? h("button", {
      class: "small",
      title: tip("home.brief"),
      disabled: isBriefBusy,
      onclick: () => void refreshBrief(m.session_id!),
    }, isBriefBusy ? "Refreshing brief…" : "↻ Refresh brief") : null,
    m.session_id && !m.private && can("control") ? h("button", {
      class: "small",
      title: tip("home.opinion"),
      disabled: state.opinionLoading.has(m.session_id),
      onclick: () => void requestOpinion(m.session_id!),
    }, state.opinionLoading.has(m.session_id) ? "Reviewing…" : "⚖ 2nd opinion") : null,
    HANGING.includes(m.next) && can("control") ? h("button", {
      class: "small",
      title: tip("home.put_away"),
      onclick: () => void putAway(m.dismiss_key, m.dismiss_stamp),
    }, "Put away") : null,
    m.project_id && can("control") ? h("button", {
      class: "small",
      onclick: () => newTask(`p:${m.project_id}`),
    }, "New task") : null));

  // Inline Quick-Steer always available in Dossier for live sessions
  const steer = steerForm(m, false);
  if (steer) kids.push(steer);

  // Flags callouts
  if (m.flags?.length) {
    kids.push(h("div", { class: "dossier-flags" }, ...m.flags.map((fl) =>
      h("div", { class: `dossier-flag ${flagKind(fl)}` },
        h("div", {}, flagLabel(fl)),
        fl.t === "collision" && fl.files.length ? h("div", { class: "sub mono" }, fl.files.join(", ")) : null))));
  }

  // Goal
  if (m.goal) {
    kids.push(h("section", { class: "dossier-sec" },
      h("h4", {}, "Goal"),
      h("p", { class: "dossier-text" }, m.goal)));
  }

  // Where it stands
  kids.push(h("section", { class: "dossier-sec" },
    h("div", { class: "dossier-sec-head" },
      h("h4", {}, "Where it stands"),
      briefNote ? h("span", { class: `sub${isBriefBusy ? " accent" : ""}` }, briefNote) : null),
    h("p", { class: "dossier-text" }, m.summary || m.text)));

  // Since you looked
  if (ssText && m.since_seen) {
    kids.push(h("section", { class: "dossier-sec" },
      h("div", { class: "dossier-sec-head" },
        h("h4", {}, "Since you looked"),
        m.since_seen.seen_ms ? h("span", { class: "sub" }, `${ago(m.since_seen.seen_ms)} ago`) : null),
      h("p", { class: "dossier-text" }, ssText)));
  }

  // Steps checklist
  if (m.steps?.length) {
    kids.push(h("section", { class: "dossier-sec" },
      h("div", { class: "dossier-sec-head" },
        h("h4", {}, "Steps"),
        h("span", { class: "mono sub" }, stepBar(m.steps, 8))),
      h("ul", { class: "dossier-steps" }, ...m.steps.map((st) =>
        h("li", { class: `step-${st.status}` },
          h("span", { class: "step-mark mono" }, stepSymbol(st.status)),
          h("span", {}, st.title))))));
  }

  // Next steps
  if (m.next_steps?.length) {
    kids.push(h("section", { class: "dossier-sec" },
      h("h4", {}, "Next steps"),
      h("ul", { class: "dossier-bullets" }, ...m.next_steps.map((ns) => h("li", {}, ns)))));
  }

  // Subagents
  if (m.subagents?.length) {
    kids.push(h("section", { class: "dossier-sec" },
      h("h4", {}, `Subagents (${m.subagents.length})`),
      h("div", { class: "dossier-subs" }, ...m.subagents.map((c) => {
        const dur = c.started_ms
          ? formatDuration((c.running ? Date.now() : (c.ended_ms ?? Date.now())) - c.started_ms)
          : "";
        return h("div", { class: `dossier-sub ${c.running ? "running" : "done"}` },
          h("div", { class: "dossier-sub-head" },
            h("span", { class: `sub-mark ${c.running ? "running" : "done"}` }, c.running ? "●" : "✓"),
            h("b", {}, c.id),
            c.kind ? h("span", { class: "mc-pill" }, c.kind) : null,
            c.running && c.current_activity ? h("span", { class: "sub-pill running mono" }, c.current_activity) : null,
            dur ? h("span", { class: "sub mono" }, dur) : null),
          c.summary ? h("div", { class: "sub" }, c.summary) : null);
      }))));
  }

  // Modified files
  if (m.modified_files?.length) {
    kids.push(h("section", { class: "dossier-sec" },
      h("h4", {}, `Modified files (${m.modified_files.length})`),
      h("ul", { class: "dossier-files mono" }, ...m.modified_files.map((f) => h("li", {}, f)))));
  }

  // Wave 2 Second Opinion display if present (from daemon view or just requested)
  const op = m.second_opinion ?? (m.session_id ? state.opinions.get(m.session_id) : undefined);
  if (op) {
    const vText = verdictLabel(op.verdict);
    const vKind = op.verdict === "ready" ? "ok" : op.verdict === "caution" ? "warn" : "bad";
    kids.push(h("section", { class: "dossier-sec" },
      h("div", { class: "dossier-sec-head" },
        h("h4", {}, `Second opinion (${op.reviewer_agent}${op.reviewer_model ? ` ${modelLabel(op.reviewer_model)}` : ""})`),
        badge(vText, vKind)),
      op.bullets.length ? h("ul", { class: "dossier-bullets" }, ...op.bullets.map((b) => h("li", {}, b))) : null));
  }

  // Activity X-Ray
  const xray = xraySection(m);
  if (xray) kids.push(xray);

  return h("aside", { class: "mission-dossier" }, ...kids);
}

// ── Footer (usage meters, KB notice, restore) ───────────────────────────────────────────────

function homeFooter(v: HomeView): DomChild[] {
  const out: DomChild[] = [];
  if (v.meters.length) {
    out.push(h("section", { class: "block-sec home-usage", title: tip("home.usage") }, h("h3", {}, "Usage"),
      h("div", { class: "home-meters" }, ...v.meters.map((m) => h("span", { class: `home-meter ${levelClass(m.level)}` }, h("b", {}, m.label), " ",
        ...m.parts.flatMap((p, i) => [i ? " · " : "", h("span", { class: levelClass(p.level) }, p.text)]))))));
  }
  if (v.memory === "off") {
    out.push(h("p", { class: "sub" }, "The knowledge base is off: only what is live is shown. ", h("a", { href: "#/settings/knowledge" }, "Switch it on"), " for what was left hanging in sessions that are gone, and for each project's trail."));
  }
  if (can("control")) {
    const hasBriefTargets = (v.missions ?? []).some((m) => m.session_id && !m.private);
    const refreshingAll = state.refreshingBrief.has("*");
    out.push(bar(
      h("button", { title: tip("home.restore"), onclick: () => void load(true, { restore: true }).then(() => ui.toast("Everything put away is back")) }, "Bring back what was put away"),
      hasBriefTargets && v.briefs_mode !== "off" ? h("button", {
        title: tip("home.brief"),
        disabled: refreshingAll,
        onclick: () => void refreshBrief(null),
      }, refreshingAll ? "Refreshing briefs…" : "↻ Refresh all briefs") : null));
  }
  return out;
}

// ── Top-level Home view ─────────────────────────────────────────────────────────────────────

function missionsBody(v: HomeView): HTMLElement {
  const missions = v.missions ?? [];
  const activeSel = selectedMission(v);
  const listKids: DomChild[] = [];

  for (const s of SECTIONS) {
    if (s === "quiet") continue;
    const cards = missions.filter((m) => m.section === s);
    if (!cards.length) continue;
    listKids.push(h("section", { class: `block-sec home-sec ${s}` },
      h("h3", {}, TITLES[s], h("small", {}, ` ${cards.length}`)),
      h("div", { class: "mission-cards" }, ...cards.map((m) => missionCardEl(m, v, activeSel?.key === m.key)))));
  }

  if (!missions.length) {
    listKids.push(h("div", { class: "empty" },
      h("p", {}, "No active missions right now."),
      can("control") ? h("button", { class: "primary", onclick: () => newTask() }, "Start a task") : null));
  }

  // Quiet projects stay compact 1-line rows below active Mission Cards.
  const quiet = v.rows.filter((r) => r.section === "quiet");
  if (quiet.length) {
    const cap = state.full.has("quiet") ? Infinity : CAPS.quiet ?? Infinity;
    const shown = quiet.filter((r, i) => i < cap || r.key === state.open);
    listKids.push(h("section", { class: "block-sec home-sec quiet" },
      h("h3", {}, TITLES.quiet, h("small", {}, ` ${quiet.length}`)),
      h("div", { class: "rows" }, ...shown.map((r) => rowOf(r, v)),
        shown.length < quiet.length ? h("button", { class: "more", onclick: () => { state.full.add("quiet"); safeRender(true); } }, `${quiet.length - shown.length} more`) : null)));
  }

  const dossierCol = activeSel
    ? h("div", { class: "home-dossier-col" }, dossierOf(activeSel, v))
    : h("div", { class: "home-dossier-col empty-dossier" }, h("p", { class: "empty" }, "Select a mission to inspect its Dossier and Activity X-Ray."));

  return h("div", { class: `home-grid${state.mobileDetail && activeSel ? " detail-open" : ""}` },
    h("div", { class: "home-list" }, ...listKids),
    dossierCol);
}

function projectsBody(v: HomeView): DomChild[] {
  const kids: DomChild[] = [];
  for (const s of SECTIONS) {
    const rows = v.rows.filter((r) => r.section === s);
    if (!rows.length) continue;
    const cap = state.full.has(s) ? Infinity : CAPS[s] ?? Infinity;
    const shown = rows.filter((r, i) => i < cap || r.key === state.open);
    kids.push(h("section", { class: `block-sec home-sec ${s}` }, h("h3", {}, TITLES[s], h("small", {}, ` ${rows.length}`)),
      h("div", { class: "rows" }, ...shown.map((r) => rowOf(r, v)),
        shown.length < rows.length ? h("button", { class: "more", onclick: () => { state.full.add(s); safeRender(true); } }, `${rows.length - shown.length} more`) : null)));
  }
  if (!v.rows.length) kids.push(h("div", { class: "empty" }, h("p", {}, "No projects yet."), h("a", { class: "button", href: "#/p" }, "Add a project")));
  return kids;
}

async function loadStandup(force: boolean): Promise<void> {
  if (state.standupLoading) return;
  state.standupLoading = true;
  safeRender(true);
  try {
    const r = await conn.request({ t: "home_standup", force });
    state.standup = r.standup as StandupBrief;
    ui.toast(`Standup updated (${state.standup.profile})`);
  } catch (e) {
    ui.toast(errText(e));
  }
  state.standupLoading = false;
  safeRender(true);
}

async function submitFleetAsk(question: string): Promise<void> {
  const q = question.trim();
  if (!q || state.askLoading) return;
  state.askLoading = true;
  safeRender(true);
  try {
    const r = await conn.request({ t: "fleet_ask", question: q });
    state.askAnswer = r.answer as FleetAnswer;
    state.askDraft = "";
  } catch (e) {
    ui.toast(errText(e));
  }
  state.askLoading = false;
  safeRender(true);
}

async function requestOpinion(sessionId: string): Promise<void> {
  if (state.opinionLoading.has(sessionId)) return;
  state.opinionLoading.add(sessionId);
  safeRender(true);
  try {
    const r = await conn.request({ t: "second_opinion", session: sessionId });
    const op = r.opinion as SecondOpinion;
    state.opinions.set(sessionId, op);
    ui.toast(`2nd opinion (${op.reviewer_agent}): ${verdictLabel(op.verdict)}`);
    void load(false);
  } catch (e) {
    ui.toast(errText(e));
  }
  state.opinionLoading.delete(sessionId);
  safeRender(true);
}

function fleetAskBar(): HTMLElement {
  const input = h("input", {
    type: "text",
    class: "fleet-ask-input",
    placeholder: "Ask your fleet… (read-only, single profile)",
    value: state.askDraft,
    disabled: state.askLoading,
    oninput: (e: Event) => { state.askDraft = (e.target as HTMLInputElement).value; },
    onblur: () => { if (state.pendingRender) safeRender(true); },
  }) as HTMLInputElement;
  const form = h("form", {
    class: "fleet-ask-form",
    title: tip("home.ask"),
    onsubmit: (e: Event) => { e.preventDefault(); void submitFleetAsk(input.value); },
  },
    input,
    h("button", { type: "submit", class: "small primary", disabled: state.askLoading }, state.askLoading ? "Asking…" : "Ask"));

  const ans = state.askAnswer;
  const answerEl = ans
    ? h("div", { class: "fleet-ask-answer" },
      h("div", { class: "dossier-sec-head" },
        h("h4", {}, `Fleet answer (${ans.profile})`),
        h("button", { class: "small", onclick: () => { state.askAnswer = null; safeRender(true); } }, "Dismiss")),
      h("p", { class: "sub" }, `Q: ${ans.question}`),
      h("p", { class: "dossier-text" }, ans.answer),
      ans.cited_sessions.length ? h("p", { class: "sub" }, "Cited: ", ans.cited_sessions.join(", ")) : null)
    : null;

  return h("div", { class: "fleet-ask-wrap" }, form, answerEl);
}

function homeView(): HTMLElement {
  if (!state.view && !state.asking && !state.error) void load(true);
  poll("home", () => void load(false), 30_000);
  const v = state.view;
  const refresh = h("button", { class: "icon", title: "Look again", "aria-label": "Refresh", onclick: () => void load(true) }, "↻");
  if (!v) {
    return h("div", {}, ui.header("Home", false, refresh), h("main", { class: "stack home", title: tip("home") }, h("p", { class: "empty" }, state.error || "Looking…")));
  }

  const layout = effectiveLayout(v);
  const supportsMissions = v.layout !== undefined || (v.missions?.length ?? 0) > 0;
  const switcher = supportsMissions
    ? h("div", { class: "seg home-layout-seg", role: "group", "aria-label": "Home layout", title: tip("home.layout") },
      h("button", { class: layout === "missions" ? "on" : "", "aria-pressed": String(layout === "missions"), onclick: () => setLayout("missions") }, "Missions"),
      h("button", { class: layout === "projects" ? "on" : "", "aria-pressed": String(layout === "projects"), onclick: () => setLayout("projects") }, "Projects"))
    : null;

  const standupBtn = h("button", {
    class: "small",
    title: tip("home.standup"),
    disabled: state.standupLoading,
    onclick: () => void loadStandup(!!(state.standup ?? v.standup)),
  }, state.standupLoading ? "Standup…" : (state.standup ?? v.standup) ? "↻ Standup" : "Standup");

  const kids: DomChild[] = [
    h("div", { class: "home-top" },
      h("p", { class: "home-headline" }, h("b", {}, headline(v)), v.away ? h("span", { class: "away" }, ` · ${awayLine(v.away)}`) : null),
      h("div", { class: "home-top-actions" }, standupBtn, switcher)),
  ];
  if (state.error) kids.push(h("p", { class: "sub" }, state.error));

  // Wave 2: Read-only "Ask Your Fleet" bar (single profile, dictation-friendly on phones)
  kids.push(fleetAskBar());

  // Wave 2 Executive Standup banner if present
  const standup = state.standup ?? v.standup ?? null;
  if (standup) {
    kids.push(h("section", { class: "home-standup", title: tip("home.standup") },
      h("div", { class: "dossier-sec-head" },
        h("h4", {}, `Standup (${standup.profile})`),
        h("span", { class: "sub" }, standup.away_ms ? `away ${span(standup.away_ms)}` : "")),
      h("p", { class: "dossier-text" }, standup.headline),
      standup.bullets.length ? h("ul", { class: "dossier-bullets" }, ...standup.bullets.map((b) => h("li", {}, b))) : null,
      standup.triage_order.length ? h("p", { class: "sub" }, "Triage order: ", standup.triage_order.join(" → ")) : null));
  }

  if (layout === "missions") {
    kids.push(missionsBody(v));
  } else {
    kids.push(...projectsBody(v));
  }

  kids.push(...homeFooter(v));

  return h("div", {}, ui.header("Home", false, refresh), h("main", { class: `stack home home-${layout}`, title: tip("home") }, ...kids));
}

views.set("home", () => homeView());
