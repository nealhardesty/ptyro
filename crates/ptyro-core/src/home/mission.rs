//! Mission Control & Activity X-Ray types and builders for Home (SPEC §26.11–§26.17).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::model::{ProjectInfo, WorktreeInfo};
use crate::session::{SessionInfo, model_label};
use crate::status::{Child, SessionStep, StepStatus, ToolCallSample};

use super::{HomeView, Memory, Meter, Next, Section, Thing, clean, line, span};

/// Filter for the on-demand Activity X-Ray (`Request::HomeActivity`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityFilter {
    #[default]
    All,
    Commands,
    Files,
    Attention,
}

impl ActivityFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Commands, Self::Files, Self::Attention];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Commands => "commands",
            Self::Files => "files",
            Self::Attention => "attention",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Commands,
            Self::Commands => Self::Files,
            Self::Files => Self::Attention,
            Self::Attention => Self::All,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::All => Self::Attention,
            Self::Commands => Self::All,
            Self::Files => Self::Commands,
            Self::Attention => Self::Files,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "all" => Self::All,
            "commands" | "cmd" | "shell" => Self::Commands,
            "files" | "edits" => Self::Files,
            "attention" | "risky" | "errors" => Self::Attention,
            _ => return None,
        })
    }
}

/// What kind of tool call an Activity X-Ray entry represents.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Command,
    Edit,
    Read,
    Tool,
}

/// Summary counters across the transcript tail read by Activity X-Ray.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityCounts {
    pub commands: u32,
    pub reads: u32,
    pub edits: u32,
    pub failures: u32,
    pub risky: u32,
    #[serde(default)]
    pub subagent_steps: u32,
}

/// One paired tool invocation + result from a session's live transcript tail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub at_ms: u64,
    pub kind: ActivityKind,
    pub tool: String,
    pub title: String,
    pub detail: String,
    #[serde(default)]
    pub failed: bool,
    #[serde(default)]
    pub risky: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output_tail: Option<String>,
    /// When this step ran inside a subagent/teammate, its role or identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subagent: Option<String>,
}

/// On-demand transcript X-Ray for a single session (`Request::HomeActivity`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActivityXRay {
    pub session: String,
    pub available: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(default)]
    pub counts: ActivityCounts,
    #[serde(default)]
    pub entries: Vec<ActivityEntry>,
}

/// Health, collision, or risk indicator attached to a [`MissionCard`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum MissionFlag {
    Collision { other_session: String, files: Vec<String> },
    Spinning { detail: String },
    RiskyCmd { command: String },
    GoalDrifted,
    QuotaHigh { percent: u8 },
}

/// What changed in a session since a human client last focused/viewed it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SinceSeen {
    pub seen_ms: u64,
    pub turns: u32,
    pub files_changed: u32,
    pub subagents_done: u32,
}

/// Where a [`MissionCard`]'s goal, summary, and checklist came from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BriefSource {
    /// Deterministic native checklist / telemetry from agent hooks.
    Native,
    /// Clean-room Living Mission Brief summarizer output.
    Summarizer,
    /// Raw task/prompt/last-reply fallback with no checklist or LLM brief.
    #[default]
    Raw,
}

/// Structured output of the clean-room Living Mission Brief summarizer (SPEC §26.13).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionBrief {
    pub goal: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<SessionStep>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next_steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_from_you: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<String>,
    pub at_ms: u64,
    #[serde(default)]
    pub source: BriefSource,
}

/// Cross-vendor second opinion verdict (Wave 2, SPEC §26.16).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpinionVerdict {
    Ready,
    Caution,
    Issues,
}

/// Cross-vendor second opinion attached to a Mission Card (Wave 2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecondOpinion {
    pub verdict: OpinionVerdict,
    pub reviewer_agent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewer_model: Option<String>,
    #[serde(default)]
    pub bullets: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head_sha: Option<String>,
    pub at_ms: u64,
}

/// Return-from-away executive standup for a profile (Wave 2, SPEC §26.16).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StandupBrief {
    pub profile: String,
    pub at_ms: u64,
    pub away_ms: u64,
    pub headline: String,
    #[serde(default)]
    pub bullets: Vec<String>,
    #[serde(default)]
    pub triage_order: Vec<String>,
}

/// Grounded answer to a user's fleet question (Wave 2, SPEC §26.16).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetAnswer {
    pub profile: String,
    pub question: String,
    pub answer: String,
    #[serde(default)]
    pub cited_sessions: Vec<String>,
    pub at_ms: u64,
}

/// One active mission (agent session or uncommitted/unpushed worktree) on Home Mission Control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionCard {
    /// `m:<session_id>` or `w:<worktree_id>`.
    pub key: String,
    pub section: Section,
    pub next: Next,
    pub verb: String,
    pub text: String,
    pub at_ms: u64,
    // ── Identity ──
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub project_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workspace: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    pub profile: String,
    // ── Session ──
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_percent: Option<u8>,
    #[serde(default)]
    pub turns: u32,
    #[serde(default)]
    pub live: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub held: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    // ── Git ──
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub diffstat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub modified_files: Vec<String>,
    // ── Context ──
    pub goal: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub steps: Vec<SessionStep>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub next_steps: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brief_at_ms: Option<u64>,
    #[serde(default)]
    pub brief_source: BriefSource,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub brief_refreshing: bool,
    // ── Telemetry ──
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subagents: Vec<Child>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub flags: Vec<MissionFlag>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since_seen: Option<SinceSeen>,
    // ── Wave 2 slot ──
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_opinion: Option<SecondOpinion>,
    // ── Actions / Dismiss ──
    pub dismiss_key: String,
    pub dismiss_stamp: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
}

/// Live per-session telemetry supplied by the daemon to [`super::build`] (never stored in `ptyro.db`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionExtras {
    pub steps: Vec<SessionStep>,
    pub brief: Option<MissionBrief>,
    pub recent_tool_calls: Vec<ToolCallSample>,
    pub since_seen: Option<SinceSeen>,
    pub context_percent: Option<u8>,
    pub second_opinion: Option<SecondOpinion>,
    pub brief_refreshing: bool,
    pub quota_high: Option<u8>,
}

/// Deterministic spin / loop detector from a session's recent tool calls (SPEC §26.12).
///
/// Flags:
/// 1. 3+ consecutive failing calls to the same `(name, summary)` (e.g., running the same failing
///    test command repeatedly).
/// 2. 4+ consecutive edit calls touching the exact same target file with no passing command in
///    between.
pub fn detect_spin(calls: &[ToolCallSample]) -> Option<String> {
    if calls.len() < 3 {
        return None;
    }
    // Check trailing consecutive failures of the same command/tool.
    if let Some(last) = calls.last().filter(|c| c.failed) {
        let mut streak = 0usize;
        for c in calls.iter().rev() {
            if c.failed && c.name == last.name && c.summary == last.summary {
                streak += 1;
            } else {
                break;
            }
        }
        if streak >= 3 {
            let label =
                if last.summary.is_empty() { last.name.clone() } else { clean(&last.summary, 60) };
            return Some(format!("{label} failed {streak}× in a row"));
        }
    }
    // Check 4+ edits to the same file without any passing check/command in between.
    let is_edit = |name: &str| {
        matches!(
            name,
            "Edit"
                | "Write"
                | "MultiEdit"
                | "NotebookEdit"
                | "edit_file"
                | "write_file"
                | "write_to_file"
                | "replace_file_content"
                | "multi_replace_file_content"
                | "apply_patch"
                | "FileChange"
        )
    };
    let is_cmd = |name: &str| {
        matches!(name, "Bash" | "Shell" | "run_command" | "CommandExecution" | "shell" | "exec")
    };
    let mut edit_target: Option<&str> = None;
    let mut edit_count = 0usize;
    for c in calls.iter().rev() {
        if is_cmd(&c.name) && !c.failed {
            break;
        }
        if is_edit(&c.name) && !c.summary.is_empty() {
            match edit_target {
                None => {
                    edit_target = Some(c.summary.as_str());
                    edit_count = 1;
                }
                Some(t) if t == c.summary.as_str() => {
                    edit_count += 1;
                }
                Some(_) => break,
            }
        }
    }
    if edit_count >= 4
        && let Some(target) = edit_target
    {
        return Some(format!("edited {} {edit_count}× without a passing check", clean(target, 48)));
    }
    None
}

/// Build a [`MissionCard`] for an active/hanging/needing session.
pub(super) fn session_card(
    s: &SessionInfo,
    thing: &Thing,
    wt: Option<&WorktreeInfo>,
    project: Option<&ProjectInfo>,
    workspace: Option<String>,
    extras: Option<&SessionExtras>,
) -> (MissionCard, Vec<String>) {
    let section = thing.next.section();
    let project_name = project.map_or_else(|| "no project".into(), |p| p.slug.clone());
    let worktree_name = wt.map(|w| w.name.clone());
    let branch = wt.and_then(|w| {
        w.status.as_ref().and_then(|st| st.branch.clone()).or_else(|| w.branch.clone())
    });
    let diffstat = wt.and_then(|w| w.status.as_ref()).and_then(|st| {
        (st.insertions + st.deletions > 0).then(|| format!("+{} -{}", st.insertions, st.deletions))
    });
    let full_files: Vec<String> =
        wt.and_then(|w| w.status.as_ref()).map(|st| st.modified_files.clone()).unwrap_or_default();
    let modified_files: Vec<String> = full_files.iter().take(12).cloned().collect();

    let native_steps: &[SessionStep] =
        extras.map(|e| e.steps.as_slice()).filter(|v| !v.is_empty()).unwrap_or(&s.steps);

    let fallback_goal =
        clean(s.task.as_deref().or(s.title.as_deref()).unwrap_or(&thing.text), super::TEXT);

    let (goal, summary, steps, next_steps, brief_at_ms, brief_source, brief_flags) =
        if let Some(b) = extras.and_then(|e| e.brief.as_ref()) {
            let goal = if b.goal.trim().is_empty() { fallback_goal } else { clean(&b.goal, 120) };
            let summary = if b.summary.trim().is_empty() {
                thing.text.clone()
            } else {
                clean(&b.summary, 280)
            };
            let steps =
                if !native_steps.is_empty() { native_steps.to_vec() } else { b.steps.clone() };
            let source = if !native_steps.is_empty() && b.source == BriefSource::Raw {
                BriefSource::Native
            } else {
                b.source
            };
            (goal, summary, steps, b.next_steps.clone(), Some(b.at_ms), source, b.flags.as_slice())
        } else {
            let source =
                if !native_steps.is_empty() { BriefSource::Native } else { BriefSource::Raw };
            (
                fallback_goal,
                thing.text.clone(),
                native_steps.to_vec(),
                Vec::new(),
                None,
                source,
                &[][..],
            )
        };

    let mut flags = Vec::new();
    if let Some(calls) = extras.map(|e| e.recent_tool_calls.as_slice()) {
        if let Some(detail) = detect_spin(calls) {
            flags.push(MissionFlag::Spinning { detail });
        }
        if let Some(risky) = calls.iter().rev().find(|c| c.risky) {
            flags.push(MissionFlag::RiskyCmd { command: clean(&risky.summary, 80) });
        }
    }
    if brief_flags.iter().any(|f| f == "spinning")
        && !flags.iter().any(|f| matches!(f, MissionFlag::Spinning { .. }))
    {
        flags.push(MissionFlag::Spinning { detail: "possible loop detected".into() });
    }
    if brief_flags.iter().any(|f| f == "goal_drifted") {
        flags.push(MissionFlag::GoalDrifted);
    }
    if let Some(percent) = extras.and_then(|e| e.quota_high) {
        flags.push(MissionFlag::QuotaHigh { percent });
    }

    let card = MissionCard {
        key: format!("m:{}", s.id.full()),
        section,
        next: thing.next,
        verb: thing.next.verb().to_owned(),
        text: thing.text.clone(),
        at_ms: thing.at_ms,
        project_id: s.project.clone(),
        project_name,
        workspace: s.workspace.clone().or(workspace),
        worktree_id: s.worktree.clone(),
        worktree_name,
        branch,
        machine: s.machine.clone(),
        profile: s.profile.clone(),
        session_id: Some(s.id.full()),
        session_name: Some(s.name.clone()),
        agent: s.agent.clone(),
        model: s.model.clone(),
        context_percent: extras.and_then(|e| e.context_percent).or(s.context_percent),
        turns: s.turns,
        live: s.state.is_live(),
        held: s.held,
        private: s.private,
        diffstat,
        left: thing.left.clone(),
        modified_files,
        goal,
        summary,
        steps,
        next_steps,
        brief_at_ms,
        brief_source,
        brief_refreshing: extras.is_some_and(|e| e.brief_refreshing),
        subagents: s.children.clone(),
        flags,
        since_seen: extras.and_then(|e| e.since_seen.clone()),
        second_opinion: extras.and_then(|e| e.second_opinion.clone()),
        dismiss_key: thing.key.clone(),
        dismiss_stamp: thing.stamp.clone(),
        item: thing.item.clone(),
    };
    (card, full_files)
}

/// Build a [`MissionCard`] for an uncommitted/unpushed worktree with no live session.
pub(super) fn worktree_card(
    w: &WorktreeInfo,
    thing: &Thing,
    project: Option<&ProjectInfo>,
    workspace: Option<String>,
) -> (MissionCard, Vec<String>) {
    let project_name = project.map_or_else(|| w.project_slug.clone(), |p| p.slug.clone());
    let branch = w.status.as_ref().and_then(|st| st.branch.clone()).or_else(|| w.branch.clone());
    let diffstat = w.status.as_ref().and_then(|st| {
        (st.insertions + st.deletions > 0).then(|| format!("+{} -{}", st.insertions, st.deletions))
    });
    let full_files: Vec<String> =
        w.status.as_ref().map(|st| st.modified_files.clone()).unwrap_or_default();
    let modified_files: Vec<String> = full_files.iter().take(12).cloned().collect();
    let goal = w
        .title
        .as_deref()
        .or_else(|| w.status.as_ref().and_then(|st| st.subject.as_deref()))
        .map(|t| clean(t, super::TEXT))
        .unwrap_or_else(|| thing.text.clone());

    let card = MissionCard {
        key: format!("w:{}", w.id),
        section: thing.next.section(),
        next: thing.next,
        verb: thing.next.verb().to_owned(),
        text: thing.text.clone(),
        at_ms: thing.at_ms,
        project_id: Some(w.project.clone()),
        project_name,
        workspace,
        worktree_id: Some(w.id.clone()),
        worktree_name: Some(w.name.clone()),
        branch,
        machine: w.machine.clone(),
        profile: w.profile.clone().unwrap_or_else(|| crate::model::DEFAULT_PROFILE.into()),
        session_id: None,
        session_name: None,
        agent: None,
        model: None,
        context_percent: None,
        turns: 0,
        live: false,
        held: false,
        private: false,
        diffstat,
        left: thing.left.clone(),
        modified_files,
        goal,
        summary: thing.text.clone(),
        steps: Vec::new(),
        next_steps: Vec::new(),
        brief_at_ms: None,
        brief_source: BriefSource::Raw,
        brief_refreshing: false,
        subagents: Vec::new(),
        flags: Vec::new(),
        since_seen: None,
        second_opinion: None,
        dismiss_key: thing.key.clone(),
        dismiss_stamp: thing.stamp.clone(),
        item: thing.item.clone(),
    };
    (card, full_files)
}

/// Cross-worktree File-Collision Radar (SPEC §26.12): for every pair of mission cards in
/// different worktrees of the same project, intersect their modified files and attach
/// `MissionFlag::Collision`.
pub(super) fn apply_collisions(
    missions: &mut [MissionCard],
    full_files_by_key: &BTreeMap<String, Vec<String>>,
) {
    let n = missions.len();
    let mut additions: Vec<Vec<MissionFlag>> = vec![Vec::new(); n];
    for i in 0..n {
        let Some(proj_i) = missions[i].project_id.as_deref() else { continue };
        let Some(wt_i) = missions[i].worktree_id.as_deref() else { continue };
        let Some(files_i) = full_files_by_key.get(&missions[i].key) else { continue };
        if files_i.is_empty() {
            continue;
        }
        let set_i: BTreeSet<&str> = files_i.iter().map(String::as_str).collect();
        for j in (i + 1)..n {
            if missions[j].project_id.as_deref() != Some(proj_i)
                || missions[j].machine != missions[i].machine
            {
                continue;
            }
            let Some(wt_j) = missions[j].worktree_id.as_deref() else { continue };
            if wt_i == wt_j {
                continue;
            }
            let Some(files_j) = full_files_by_key.get(&missions[j].key) else { continue };
            let overlap: Vec<String> =
                files_j.iter().filter(|f| set_i.contains(f.as_str())).cloned().collect();
            if overlap.is_empty() {
                continue;
            }
            let name_j = missions[j]
                .session_name
                .clone()
                .or_else(|| missions[j].worktree_name.clone())
                .unwrap_or_else(|| missions[j].key.clone());
            let name_i = missions[i]
                .session_name
                .clone()
                .or_else(|| missions[i].worktree_name.clone())
                .unwrap_or_else(|| missions[i].key.clone());
            additions[i]
                .push(MissionFlag::Collision { other_session: name_j, files: overlap.clone() });
            additions[j].push(MissionFlag::Collision { other_session: name_i, files: overlap });
        }
    }
    for (card, extra) in missions.iter_mut().zip(additions) {
        card.flags.extend(extra);
    }
}

/// Render a compact progress bar for a session's steps: `[███░░] 3/5`.
pub fn step_bar(steps: &[SessionStep], width: usize) -> String {
    if steps.is_empty() {
        return String::new();
    }
    let total = steps.len();
    let done = steps.iter().filter(|s| s.status == StepStatus::Done).count();
    let filled = if width == 0 { 0 } else { (done * width + total / 2) / total }.min(width);
    let empty = width.saturating_sub(filled);
    format!("[{}{}] {done}/{total}", "█".repeat(filled), "░".repeat(empty))
}

/// Format a [`MissionFlag`] as a short human-readable badge.
pub fn flag_label(flag: &MissionFlag) -> String {
    match flag {
        MissionFlag::Collision { other_session, files } => {
            let n = files.len();
            format!("⚡ collision w/ {other_session} ({n} file{})", if n == 1 { "" } else { "s" })
        }
        MissionFlag::Spinning { detail } => format!("↻ spinning: {detail}"),
        MissionFlag::RiskyCmd { command } => format!("⚠ risky: {command}"),
        MissionFlag::GoalDrifted => "⚠ goal drifted".into(),
        MissionFlag::QuotaHigh { percent } => format!("⚠ quota {percent}%"),
    }
}

/// Hybrid Mission Control plain-text rendering for `ptyro home` (SPEC §26.15).
pub fn mission_text(v: &HomeView) -> String {
    let now = v.at_ms;
    let mut out = format!("{}\n", v.headline());
    if let Some(a) = &v.away {
        out.push_str(&format!("{}\n", a.line()));
    }
    if let Some(st) = &v.standup {
        out.push_str(&format!("\nSTANDUP ({})\n  {}\n", st.profile, st.headline));
        for b in &st.bullets {
            out.push_str(&format!("  • {b}\n"));
        }
    }

    let mut section = None;
    for m in &v.missions {
        if section != Some(m.section) {
            section = Some(m.section);
            out.push_str(&format!("\n{}\n", m.section.title()));
        }
        let mut place = m.project_name.clone();
        if let Some(ws) = &m.workspace {
            place.push_str(&format!(" · {ws}"));
        }
        if let Some(wt) = m.worktree_name.as_deref().filter(|w| *w != crate::model::ROOT_WORKTREE) {
            place.push_str(&format!(" / {wt}"));
        } else if let Some(br) = &m.branch {
            place.push_str(&format!(" ({br})"));
        }
        if let Some(sn) = &m.session_name {
            place.push_str(&format!("  [{sn}]"));
        }
        let mut meta = Vec::new();
        if let Some(agent) = &m.agent {
            let mut a = agent.clone();
            if let Some(model) = &m.model {
                let ml = model_label(model);
                if !ml.is_empty() {
                    a.push(' ');
                    a.push_str(&ml);
                }
            }
            if let Some(ctx) = m.context_percent {
                a.push_str(&format!(" · {ctx}%"));
            }
            meta.push(a);
        }
        if let Some(ds) = &m.diffstat {
            meta.push(ds.clone());
        }
        if let Some(left) = &m.left {
            meta.push(left.clone());
        }
        if m.at_ms > 0 {
            meta.push(crate::dur(now.saturating_sub(m.at_ms)));
        }
        let meta_s =
            if meta.is_empty() { String::new() } else { format!("  · {}", meta.join(" · ")) };
        out.push_str(&format!("  {:<9}  {place}{meta_s}\n", m.verb));
        if !m.goal.is_empty() {
            out.push_str(&format!("             Goal: {}\n", m.goal));
        }
        if !m.summary.is_empty() && m.summary != m.goal {
            out.push_str(&format!("             {}\n", m.summary));
        }
        let mut sub_parts = Vec::new();
        if !m.steps.is_empty() {
            let mut s = step_bar(&m.steps, 5);
            if let Some(cur) = m.steps.iter().find(|st| st.status == StepStatus::InProgress) {
                s.push_str(&format!(" · ▸ {}", clean(&cur.title, 48)));
            }
            sub_parts.push(s);
        }
        let running_subs = m.subagents.iter().filter(|c| c.running).count();
        if running_subs > 0 {
            sub_parts.push(format!(
                "↳ {running_subs} subagent{}",
                if running_subs == 1 { "" } else { "s" }
            ));
        }
        for fl in &m.flags {
            sub_parts.push(flag_label(fl));
        }
        if !sub_parts.is_empty() {
            out.push_str(&format!("             {}\n", sub_parts.join(" · ")));
        }
    }

    let quiet: Vec<_> = v.rows.iter().filter(|r| r.section == Section::Quiet).collect();
    if !quiet.is_empty() {
        out.push_str(&format!("\n{}\n", Section::Quiet.title()));
        let name_w = quiet.iter().map(|r| r.name.chars().count()).max().unwrap_or(0);
        for r in quiet {
            out.push_str(&format!("  {}\n", line(r, name_w, now)));
        }
    }

    if v.missions.is_empty() && v.rows.is_empty() {
        out.push_str(
            "\nNo projects yet: run `ptyro` in a repository, or `ptyro project add <path>`.\n",
        );
    }

    if !v.meters.is_empty() {
        let meters: Vec<String> = v.meters.iter().map(Meter::text).collect();
        out.push_str(&format!("\n{}\n", meters.join("   ")));
    }

    match v.memory {
        Memory::On => {}
        Memory::Off => out.push_str(
            "\nThe knowledge base is off: only what is live is shown (Settings → Knowledge → enabled).\n",
        ),
        Memory::Withheld => {
            out.push_str("\nAsked from an agent's session: only what is live is shown.\n")
        }
    }
    out
}

/// Full Mission Dossier plain-text rendering for `ptyro home <session>` (SPEC §26.15).
pub fn dossier_text(card: &MissionCard, activity: Option<&ActivityXRay>) -> String {
    let now = crate::now_ms();
    let mut out = String::new();
    let name = card
        .session_name
        .as_deref()
        .or(card.worktree_name.as_deref())
        .unwrap_or(&card.project_name);
    out.push_str(&format!("MISSION: {name}  [{}]\n", card.verb));
    let mut loc = vec![format!("project: {}", card.project_name)];
    if let Some(ws) = &card.workspace {
        loc.push(format!("workspace: {ws}"));
    }
    if let Some(wt) = &card.worktree_name {
        loc.push(format!("worktree: {wt}"));
    }
    if let Some(br) = &card.branch {
        loc.push(format!("branch: {br}"));
    }
    loc.push(format!("profile: {}", card.profile));
    if let Some(m) = &card.machine {
        loc.push(format!("machine: {m}"));
    }
    out.push_str(&format!("  {}\n", loc.join(" · ")));

    let mut run = Vec::new();
    if let Some(agent) = &card.agent {
        let mut a = agent.clone();
        if let Some(model) = &card.model {
            let ml = model_label(model);
            if !ml.is_empty() {
                a.push(' ');
                a.push_str(&ml);
            }
        }
        run.push(a);
    }
    if let Some(ctx) = card.context_percent {
        run.push(format!("context {ctx}%"));
    }
    if card.turns > 0 {
        run.push(format!("{} turn{}", card.turns, if card.turns == 1 { "" } else { "s" }));
    }
    if let Some(ds) = &card.diffstat {
        run.push(ds.clone());
    }
    if let Some(left) = &card.left {
        run.push(left.clone());
    }
    if !run.is_empty() {
        out.push_str(&format!("  {}\n", run.join(" · ")));
    }
    for f in &card.flags {
        out.push_str(&format!("  FLAG: {}\n", flag_label(f)));
    }

    out.push_str(&format!("\nGOAL\n  {}\n", card.goal));
    let brief_note = if card.brief_refreshing {
        " (refreshing…)".to_owned()
    } else if let Some(at) = card.brief_at_ms {
        format!(" (updated {} ago)", span(now.saturating_sub(at)))
    } else {
        String::new()
    };
    out.push_str(&format!("\nWHERE IT STANDS{brief_note}\n  {}\n", card.summary));

    if let Some(ss) = &card.since_seen
        && (ss.turns > 0 || ss.files_changed > 0 || ss.subagents_done > 0)
    {
        let mut parts = Vec::new();
        if ss.turns > 0 {
            parts.push(format!("+{} turn{}", ss.turns, if ss.turns == 1 { "" } else { "s" }));
        }
        if ss.files_changed > 0 {
            parts.push(format!(
                "{} file{} changed",
                ss.files_changed,
                if ss.files_changed == 1 { "" } else { "s" }
            ));
        }
        if ss.subagents_done > 0 {
            parts.push(format!(
                "{} subagent{} finished",
                ss.subagents_done,
                if ss.subagents_done == 1 { "" } else { "s" }
            ));
        }
        out.push_str(&format!("\nSINCE YOU LOOKED\n  {}\n", parts.join(" · ")));
    }

    if !card.steps.is_empty() {
        out.push_str(&format!("\nSTEPS  {}\n", step_bar(&card.steps, 8)));
        for st in &card.steps {
            out.push_str(&format!("  {} {}\n", st.status.symbol(), st.title));
        }
    }

    if !card.next_steps.is_empty() {
        out.push_str("\nNEXT STEPS\n");
        for ns in &card.next_steps {
            out.push_str(&format!("  • {ns}\n"));
        }
    }

    if !card.subagents.is_empty() {
        out.push_str("\nSUBAGENTS\n");
        for c in &card.subagents {
            let mark = if c.running { "●" } else { "✓" };
            let kind = c.kind.as_deref().map(|k| format!(" ({k})")).unwrap_or_default();
            let now_act = c
                .current_activity
                .as_deref()
                .filter(|_| c.running)
                .map(|a| format!(" [{a}]"))
                .unwrap_or_default();
            let sum = c.summary.as_deref().map(|s| format!(" — {s}")).unwrap_or_default();
            out.push_str(&format!("  {mark} {}{kind}{now_act}{sum}\n", c.id));
        }
    }

    if !card.modified_files.is_empty() {
        out.push_str(&format!("\nMODIFIED FILES ({})\n", card.modified_files.len()));
        for f in &card.modified_files {
            out.push_str(&format!("  {f}\n"));
        }
    }

    if let Some(op) = &card.second_opinion {
        let v = match op.verdict {
            OpinionVerdict::Ready => "✓ ready",
            OpinionVerdict::Caution => "⚠ caution",
            OpinionVerdict::Issues => "✗ issues",
        };
        out.push_str(&format!("\nSECOND OPINION ({} — {v})\n", op.reviewer_agent));
        for b in &op.bullets {
            out.push_str(&format!("  • {b}\n"));
        }
    }

    if let Some(xray) = activity {
        let sub_tag = if xray.counts.subagent_steps > 0 {
            format!(" sub:{}", xray.counts.subagent_steps)
        } else {
            String::new()
        };
        out.push_str(&format!(
            "\nACTIVITY X-RAY  (cmds:{} edits:{} reads:{} fail:{} risky:{}{sub_tag})\n",
            xray.counts.commands,
            xray.counts.edits,
            xray.counts.reads,
            xray.counts.failures,
            xray.counts.risky
        ));
        if !xray.available {
            let reason = xray.reason.as_deref().unwrap_or("transcript unavailable");
            out.push_str(&format!("  ({reason})\n"));
        } else if xray.entries.is_empty() {
            out.push_str("  (no matching activity)\n");
        } else {
            for e in &xray.entries {
                let mark = if e.failed {
                    "✗"
                } else if e.risky {
                    "⚠"
                } else {
                    "·"
                };
                let sub = e.subagent.as_deref().map(|s| format!("[sub:{s}] ")).unwrap_or_default();
                out.push_str(&format!("  {mark} {:<10} {sub}{}\n", e.tool, e.title));
                if let Some(tail) = &e.output_tail
                    && e.failed
                {
                    let first = clean(tail, 100);
                    if !first.is_empty() {
                        out.push_str(&format!("               {first}\n"));
                    }
                }
            }
        }
    }
    out
}
