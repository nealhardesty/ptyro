// Home's logic (SPEC §26), apart from the page (home.ts) so it runs without one: the view's
// types, and the words `ptyro_core::home` says, said the same way. web/test/home.mjs keeps
// them equal to the Rust ones.

export type Section = "needs" | "hanging" | "working" | "quiet";
export type HomeLayout = "missions" | "projects";
export type BriefMode = "auto" | "on-demand" | "off";
export type ActivityFilter = "all" | "commands" | "files" | "attention";
export type ActivityKind = "command" | "edit" | "read" | "tool";
export type StepStatus = "pending" | "in_progress" | "done" | "skipped" | "failed";
export type BriefSource = "native" | "summarizer" | "raw";
export type OpinionVerdict = "ready" | "caution" | "issues";

export interface ActivityCounts {
  commands: number;
  reads: number;
  edits: number;
  failures: number;
  risky: number;
  subagent_steps?: number;
}
export interface ActivityEntry {
  at_ms: number;
  kind: ActivityKind;
  tool: string;
  title: string;
  detail: string;
  failed?: boolean;
  risky?: boolean;
  duration_ms?: number;
  output_tail?: string;
  subagent?: string;
}
export interface ActivityXRay {
  session: string;
  available: boolean;
  reason?: string;
  counts: ActivityCounts;
  entries: ActivityEntry[];
}
export interface SessionStep { title: string; status: StepStatus }
export interface Child {
  id: string;
  kind?: string | null;
  running: boolean;
  summary?: string | null;
  current_activity?: string | null;
  started_ms?: number | null;
  ended_ms?: number | null;
}
export type MissionFlag =
  | { t: "collision"; other_session: string; files: string[] }
  | { t: "spinning"; detail: string }
  | { t: "risky_cmd"; command: string }
  | { t: "goal_drifted" }
  | { t: "quota_high"; percent: number };
export interface SinceSeen { seen_ms: number; turns: number; files_changed: number; subagents_done: number }
export interface MissionBrief {
  goal: string;
  summary: string;
  steps?: SessionStep[];
  next_steps?: string[];
  needs_from_you?: string;
  flags?: string[];
  at_ms: number;
  source?: BriefSource;
}
export interface SecondOpinion {
  verdict: OpinionVerdict;
  reviewer_agent: string;
  reviewer_model?: string;
  bullets: string[];
  head_sha?: string;
  at_ms: number;
}
export interface StandupBrief {
  profile: string;
  at_ms: number;
  away_ms: number;
  headline: string;
  bullets: string[];
  triage_order: string[];
}
export interface FleetAnswer {
  profile: string;
  question: string;
  answer: string;
  cited_sessions: string[];
  at_ms: number;
}
export interface MissionCard {
  key: string;
  section: Section;
  next: string;
  verb: string;
  text: string;
  at_ms: number;
  project_id?: string;
  project_name: string;
  workspace?: string;
  worktree_id?: string;
  worktree_name?: string;
  branch?: string;
  machine?: string;
  profile: string;
  session_id?: string;
  session_name?: string;
  agent?: string;
  model?: string;
  context_percent?: number;
  turns: number;
  live: boolean;
  held?: boolean;
  private?: boolean;
  diffstat?: string;
  left?: string;
  modified_files?: string[];
  goal: string;
  summary: string;
  steps?: SessionStep[];
  next_steps?: string[];
  brief_at_ms?: number;
  brief_source?: BriefSource;
  brief_refreshing?: boolean;
  subagents?: Child[];
  flags?: MissionFlag[];
  since_seen?: SinceSeen;
  second_opinion?: SecondOpinion;
  dismiss_key: string;
  dismiss_stamp: string;
  item?: string;
}

export interface Thing { next: string; text: string; at_ms: number; session?: string; session_name?: string; worktree?: string; worktree_name?: string; item?: string; left?: string; key: string; stamp: string }
export interface Row { key: string; project?: string; name: string; workspace?: string; machine?: string; section: Section; things: Thing[]; live: number; working: number; last_ms: number; week?: number[] }
export interface MeterPart { text: string; level: "quiet" | "unknown" | "old" | "warn" | "limited" }
export interface Meter { label: string; parts: MeterPart[]; level: string }
export interface Away { since_ms: number; back_ms: number; finished: number; failed: number; asked: number; commits: number }
export interface Entry { kind: string; title: string; detail?: string; at_ms: number; addr: string; session?: string }
export interface LeftOff { you?: string; reply?: string; agent?: string; at_ms: number; addr?: string; session?: string }
export interface Trail { key: string; left_off?: LeftOff; entries: Entry[]; hot: { path: string; count: number }[] }
export interface HomeView {
  at_ms: number;
  rows: Row[];
  missions?: MissionCard[];
  layout?: HomeLayout;
  briefs_mode?: BriefMode;
  standup?: StandupBrief;
  meters: Meter[];
  away?: Away;
  memory: "on" | "off" | "withheld";
  trail?: Trail;
  at_start?: boolean;
}

export const TITLES: Record<Section, string> = { needs: "Needs you", hanging: "Left hanging", working: "Working", quiet: "Quiet" };
export const SECTIONS: Section[] = ["needs", "hanging", "working", "quiet"];
/// The word a row leads with (`Next::verb`, word for word).
export const VERBS: Record<string, string> = {
  answer: "answer", failed: "failed", review: "review", look: "look", asked: "it asked", cut_off: "cut off", planned: "next",
  commit: "commit", push: "push", stale: "idle", working: "working", limit: "limit", open: "your turn", left_off: "left off", nothing: "",
};
export const HANGING = ["asked", "cut_off", "planned", "commit", "push", "stale"];
/// How many rows of a section show before "N more".
export const CAPS: Partial<Record<Section, number>> = { hanging: 8, quiet: 6 };

/// `2 need you · 1 left hanging · 3 working`, or `all quiet` (`HomeView::headline`).
export function headline(v: HomeView): string {
  let [needs, hanging, working] = [0, 0, 0];
  for (const r of v.rows) {
    working += r.working;
    for (const t of r.things) {
      if (["answer", "failed", "review", "look"].includes(t.next)) needs++;
      else if (HANGING.includes(t.next)) hanging++;
    }
  }
  const parts = [needs ? `${needs} need${needs === 1 ? "s" : ""} you` : "", hanging ? `${hanging} left hanging` : "", working ? `${working} working` : ""].filter(Boolean);
  return parts.length ? parts.join(" · ") : "all quiet";
}

/// `45m`, `2h10m`, `3d` (`home::span`).
export function span(ms: number): string {
  const m = Math.floor(Math.max(0, ms) / 60_000);
  if (m < 60) return `${m}m`;
  if (m < 1440) return m % 60 ? `${Math.floor(m / 60)}h${String(m % 60).padStart(2, "0")}m` : `${m / 60}h`;
  return `${Math.floor(m / 1440)}d`;
}

/// `away 2h10m: 3 finished, 1 failed` (`Away::line`).
export function awayLine(a: Away): string {
  const say = (n: number, one: string, many: string): string => (n ? `${n} ${n === 1 ? one : many}` : "");
  const what = [say(a.finished, "finished", "finished"), say(a.failed, "failed", "failed"), say(a.asked, "asks you", "ask you"), say(a.commits, "commit", "commits")].filter(Boolean);
  return `away ${span(a.back_ms - a.since_ms)}: ${what.length ? what.join(", ") : "nothing happened"}`;
}

/// A week of prompts as marks, a day each (`home::spark`).
export function spark(week?: number[]): string {
  const max = Math.max(0, ...(week ?? []));
  if (!max) return "";
  return week!.map((n) => (n ? "▁▂▃▄▅▆▇█"[Math.min(8, Math.max(1, Math.ceil((n * 8) / max))) - 1] : "·")).join("");
}

/// Activity X-Ray filter tabs in order (`ActivityFilter::ALL`).
export const ACTIVITY_FILTERS: { id: ActivityFilter; label: string }[] = [
  { id: "all", label: "All" },
  { id: "commands", label: "Commands" },
  { id: "files", label: "Files" },
  { id: "attention", label: "Attention" },
];

/// Status glyph for a checklist step (`StepStatus::symbol`).
export function stepSymbol(status: StepStatus): string {
  switch (status) {
    case "done": return "✓";
    case "in_progress": return "▸";
    case "skipped": return "−";
    case "failed": return "✗";
    default: return "○";
  }
}

/// Compact progress bar for a session's steps: `[███░░] 3/5` (`home::step_bar`).
export function stepBar(steps?: SessionStep[], width = 5): string {
  if (!steps?.length) return "";
  const total = steps.length;
  const done = steps.filter((s) => s.status === "done").length;
  const filled = width <= 0 ? 0 : Math.min(width, Math.floor((done * width + Math.floor(total / 2)) / total));
  const empty = Math.max(0, width - filled);
  return `[${"█".repeat(filled)}${"░".repeat(empty)}] ${done}/${total}`;
}

/// Short human-readable badge for a `MissionFlag` (`home::flag_label`).
export function flagLabel(flag: MissionFlag): string {
  switch (flag.t) {
    case "collision": {
      const n = flag.files.length;
      return `⚡ collision w/ ${flag.other_session} (${n} file${n === 1 ? "" : "s"})`;
    }
    case "spinning": return `↻ spinning: ${flag.detail}`;
    case "risky_cmd": return `⚠ risky: ${flag.command}`;
    case "goal_drifted": return "⚠ goal drifted";
    case "quota_high": return `⚠ quota ${flag.percent}%`;
  }
}

/// Delta text since a human last viewed the session (`dossier_text` SINCE YOU LOOKED).
export function sinceSeenText(ss?: SinceSeen | null): string {
  if (!ss || (!ss.turns && !ss.files_changed && !ss.subagents_done)) return "";
  const parts: string[] = [];
  if (ss.turns > 0) parts.push(`+${ss.turns} turn${ss.turns === 1 ? "" : "s"}`);
  if (ss.files_changed > 0) parts.push(`${ss.files_changed} file${ss.files_changed === 1 ? "" : "s"} changed`);
  if (ss.subagents_done > 0) parts.push(`${ss.subagents_done} subagent${ss.subagents_done === 1 ? "" : "s"} finished`);
  return parts.join(" · ");
}

/// Compact summary of Activity X-Ray counters (`dossier_text` ACTIVITY X-RAY).
export function activitySummary(counts?: ActivityCounts | null): string {
  if (!counts) return "";
  const parts = [
    `cmds:${counts.commands}`,
    `edits:${counts.edits}`,
    `reads:${counts.reads}`,
    `fail:${counts.failures}`,
    `risky:${counts.risky}`,
  ];
  if (counts.subagent_steps && counts.subagent_steps > 0) parts.push(`sub:${counts.subagent_steps}`);
  return parts.join(" ");
}

/// Human-readable label for a Cross-Vendor Second Opinion verdict (Wave 2, SPEC §26.16).
export function verdictLabel(v: OpinionVerdict): string {
  if (v === "ready") return "✓ ready";
  if (v === "caution") return "⚠ caution";
  return "✗ issues";
}

