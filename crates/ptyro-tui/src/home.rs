//! Home (SPEC §26.9, §26.11–§26.15): Mission Control & ranked overview in a panel over the panes
//! (`home`, `H`; and what a bare `ptyro` opens on, unless `[ui] home_at_start = false`).
//!
//! In Hybrid Missions mode (default when active missions exist), every active/blocked/hanging
//! agent session and uncommitted/unpushed worktree gets its own top-level Mission Card grouped by
//! section (`NEEDS YOU`, `LEFT HANGING`, `WORKING`), followed by Quiet projects (`QUIET`, 1 row
//! each). Wide terminals (`>= 108` cols) split left (Mission Cards + Quiet) and right (live
//! Mission Dossier with on-demand Activity X-Ray); narrow terminals show a full-width list and
//! toggle the Dossier inline with `→`/`l`/`Tab` (`←`/`h` folds back). `V` toggles between Hybrid
//! Missions and classic Project-grouped layout (with unfoldable trails).
//!
//! Shown over the panes as the Library is (`Over::Home`, `over.rs`), so `` ` `` back and forth,
//! Esc and the sidebar work as they do for the Library. The selection goes by what a line is,
//! not where: a row or mission that moves takes the cursor with it.

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use ptyro_core::config::HomeLayout;
use ptyro_core::home::{
    self, ActivityFilter, ActivityXRay, BriefSource, FleetAnswer, HomeView, Level, Memory,
    MissionCard, MissionFlag, Next, OpinionVerdict, SecondOpinion, Section, SinceSeen,
    StandupBrief, Thing, flag_label, step_bar,
};
use ptyro_core::input::{KeyCode, KeyEvent, Mods};
use ptyro_core::kb::card::minute;
use ptyro_core::model::ROOT_WORKTREE;
use ptyro_core::session::{ProcessState, model_label};
use ptyro_core::status::StepStatus;
use ptyro_core::{dur, now_ms};
use ptyro_protocol::{HomeDismiss, Reply, Request};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use unicode_width::UnicodeWidthStr;

use crate::app::{App, Focus, Pending, PromptKind};
use crate::keymap::Command;
use crate::over::Over;
use crate::tree::Row;
use crate::ui::fg;

/// How many rows of a section show before `… N more`.
const CAP_HANGING: usize = 8;
const CAP_QUIET: usize = 6;
/// Wide terminal split threshold (SPEC §26.11): left Mission List + right live Mission Dossier.
pub(crate) const WIDE_SPLIT: u16 = 108;
/// Asked again this long after something changed, and this often for the ages.
const SETTLE: Duration = Duration::from_millis(700);
const AGES: Duration = Duration::from_secs(30);

/// What a line is: the selection is one of these, so it follows its line when rows move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sel {
    /// An active Mission Card (its `card.key`: `m:<session_id>` or `w:<worktree_id>`).
    Mission(String),
    /// A project's row (its key).
    Row(String),
    /// Another thing of the unfolded row (the row's key, the thing's).
    Thing(String, String),
    /// Where the unfolded row was left off.
    Left(String),
    /// A line of its trail (the item's address).
    Entry(String),
    /// `… N more` of a section.
    More(Section),
}

/// One logical item in the Home list.
#[derive(Debug, Clone, PartialEq, Eq)]
enum L {
    Head(Section, usize),
    /// A Mission Card (index into `v.missions`), rendered as 2–3 compact lines.
    Mission(usize),
    Row(usize),
    Thing(usize, usize),
    /// Where it was left off: you (false) or the reply (true).
    Left(usize, bool),
    Day(String),
    Entry(usize, usize),
    Hot(usize),
    Note(String),
    More(Section, usize),
    Blank,
}

pub struct HomeScreen {
    pub view: Option<HomeView>,
    pub error: Option<String>,
    pub cur: Option<Sel>,
    /// The unfolded row's key (classic mode or Quiet project trail).
    pub open: Option<String>,
    /// Sections shown whole.
    pub full: Vec<Section>,
    /// Local layout toggle (`V`), overriding `view.layout`.
    pub layout_override: Option<HomeLayout>,
    /// On narrow terminals (`< WIDE_SPLIT`), whether the selected Mission Dossier is unfolded.
    pub narrow_dossier: bool,
    /// Vertical scroll offset inside the Mission Dossier (`J`/`K`).
    pub dossier_scroll: usize,
    /// Cached on-demand Activity X-Ray for the selected mission's session.
    pub activity: Option<ActivityXRay>,
    /// `(session_id, filter)` of the cached or in-flight `HomeActivity` request.
    pub activity_for: Option<(String, ActivityFilter)>,
    /// Active Activity X-Ray filter (`[` / `]`).
    pub activity_filter: ActivityFilter,
    /// Inline Quick-Steer prompt input (`i`), sent directly without leaving Home.
    pub steer: Option<String>,
    /// Wave 2: Return-from-away Executive Standup (`W`).
    pub standup: Option<StandupBrief>,
    pub standup_open: bool,
    pub standup_loading: bool,
    /// Wave 2: Inline "Ask Your Fleet" prompt bar (`f`) and last grounded answer.
    pub ask_input: Option<String>,
    pub ask_answer: Option<FleetAnswer>,
    pub ask_loading: bool,
    /// Wave 2: Session ID whose Cross-Vendor Second Opinion (`v`) is currently running.
    pub opinion_loading: Option<String>,
    /// Wave 2: Locally cached second opinions by session_id until the next `HomeView` arrives.
    pub opinions: std::collections::HashMap<String, SecondOpinion>,
    asked: Instant,
    /// Something changed since the view was asked for.
    stale: bool,
    scroll: Cell<usize>,
    /// Where each selectable line was drawn: (screen row, what it is).
    drawn: RefCell<Vec<(u16, Sel)>>,
}

impl HomeScreen {
    pub fn new() -> Self {
        Self {
            view: None,
            error: None,
            cur: None,
            open: None,
            full: Vec::new(),
            layout_override: None,
            narrow_dossier: false,
            dossier_scroll: 0,
            activity: None,
            activity_for: None,
            activity_filter: ActivityFilter::All,
            steer: None,
            standup: None,
            standup_open: false,
            standup_loading: false,
            ask_input: None,
            ask_answer: None,
            ask_loading: false,
            opinion_loading: None,
            opinions: std::collections::HashMap::new(),
            asked: Instant::now(),
            stale: false,
            scroll: Cell::new(0),
            drawn: RefCell::new(Vec::new()),
        }
    }

    /// Active layout: local `V` override, else the view's configured `[home] layout`.
    pub(crate) fn effective_layout(&self) -> HomeLayout {
        self.layout_override
            .or_else(|| self.view.as_ref().map(|v| v.layout))
            .unwrap_or(HomeLayout::Missions)
    }

    /// True when rendering the Hybrid Missions layout (active Mission Cards + Quiet projects).
    /// Falls back cleanly to classic project rows when `layout == Projects` or when there are no
    /// mission cards (so KB-only hanging rows and quiet lists are never hidden).
    pub(crate) fn missions_mode(&self) -> bool {
        let Some(v) = &self.view else { return false };
        self.effective_layout() == HomeLayout::Missions && !v.missions.is_empty()
    }

    fn lines(&self) -> Vec<L> {
        let Some(v) = &self.view else { return Vec::new() };
        if self.missions_mode() { self.mission_lines(v) } else { self.project_lines(v) }
    }

    fn mission_lines(&self, v: &HomeView) -> Vec<L> {
        let mut out = Vec::new();
        for section in [Section::Needs, Section::Hanging, Section::Working] {
            let cards: Vec<usize> =
                (0..v.missions.len()).filter(|i| v.missions[*i].section == section).collect();
            // Preserve any KB-only hanging project rows that have no session/worktree card.
            let extra_rows: Vec<usize> = if section == Section::Hanging {
                (0..v.rows.len())
                    .filter(|i| {
                        let r = &v.rows[*i];
                        r.section == Section::Hanging
                            && !v
                                .missions
                                .iter()
                                .any(|m| m.project_id.as_deref() == Some(r.key.as_str()))
                    })
                    .collect()
            } else {
                Vec::new()
            };
            let total = cards.len() + extra_rows.len();
            if total == 0 {
                continue;
            }
            if !out.is_empty() {
                out.push(L::Blank);
            }
            out.push(L::Head(section, total));
            let cap = match section {
                _ if self.full.contains(&section) => usize::MAX,
                Section::Hanging => CAP_HANGING,
                _ => usize::MAX,
            };
            let mut shown = 0;
            let mut hidden = 0;
            for i in cards {
                if shown >= cap {
                    hidden += 1;
                    continue;
                }
                out.push(L::Mission(i));
                shown += 1;
            }
            for i in extra_rows {
                let row = &v.rows[i];
                let open = self.open.as_deref() == Some(row.key.as_str());
                if shown >= cap && !open {
                    hidden += 1;
                    continue;
                }
                out.push(L::Row(i));
                shown += 1;
                if open {
                    self.push_trail(&mut out, v, i);
                }
            }
            if hidden > 0 {
                out.push(L::More(section, hidden));
            }
        }
        // Quiet projects: 1 compact row each at the bottom.
        let quiet: Vec<usize> =
            (0..v.rows.len()).filter(|i| v.rows[*i].section == Section::Quiet).collect();
        if !quiet.is_empty() {
            if !out.is_empty() {
                out.push(L::Blank);
            }
            out.push(L::Head(Section::Quiet, quiet.len()));
            let cap = if self.full.contains(&Section::Quiet) { usize::MAX } else { CAP_QUIET };
            let mut hidden = 0;
            for (n, i) in quiet.into_iter().enumerate() {
                let row = &v.rows[i];
                let open = self.open.as_deref() == Some(row.key.as_str());
                if n >= cap && !open {
                    hidden += 1;
                    continue;
                }
                out.push(L::Row(i));
                if open {
                    self.push_trail(&mut out, v, i);
                }
            }
            if hidden > 0 {
                out.push(L::More(Section::Quiet, hidden));
            }
        }
        out
    }

    fn project_lines(&self, v: &HomeView) -> Vec<L> {
        let mut out = Vec::new();
        for section in Section::ALL {
            let rows: Vec<usize> =
                (0..v.rows.len()).filter(|i| v.rows[*i].section == section).collect();
            if rows.is_empty() {
                continue;
            }
            if !out.is_empty() {
                out.push(L::Blank);
            }
            out.push(L::Head(section, rows.len()));
            let cap = match section {
                _ if self.full.contains(&section) => usize::MAX,
                Section::Hanging => CAP_HANGING,
                Section::Quiet => CAP_QUIET,
                _ => usize::MAX,
            };
            let mut hidden = 0;
            for (n, i) in rows.into_iter().enumerate() {
                let row = &v.rows[i];
                let open = self.open.as_deref() == Some(row.key.as_str());
                // (The unfolded row is shown wherever the cap falls.)
                if n >= cap && !open {
                    hidden += 1;
                    continue;
                }
                out.push(L::Row(i));
                if open {
                    self.push_trail(&mut out, v, i);
                }
            }
            if hidden > 0 {
                out.push(L::More(section, hidden));
            }
        }
        out
    }

    fn push_trail(&self, out: &mut Vec<L>, v: &HomeView, i: usize) {
        let Some(row) = v.rows.get(i) else { return };
        for t in 1..row.things.len() {
            out.push(L::Thing(i, t));
        }
        let Some(trail) = v.trail.as_ref().filter(|t| t.key == row.key) else {
            out.push(L::Note("…".into()));
            return;
        };
        if let Some(l) = &trail.left_off {
            if l.you.is_some() {
                out.push(L::Left(i, false));
            }
            if l.reply.is_some() {
                out.push(L::Left(i, true));
            }
        }
        let mut day = String::new();
        for (e, entry) in trail.entries.iter().enumerate() {
            let d = day_of(entry.at_ms);
            if d != day {
                out.push(L::Day(d.clone()));
                day = d;
            }
            out.push(L::Entry(i, e));
        }
        if !trail.hot.is_empty() {
            out.push(L::Hot(i));
        }
        if trail.left_off.is_none() && trail.entries.is_empty() {
            out.push(L::Note(match (v.memory, row.project.is_some(), &row.machine) {
                (Memory::Off, ..) => {
                    "the knowledge base is off: a trail needs it (Settings → Knowledge → enabled)"
                        .into()
                }
                (Memory::Withheld, ..) => "nothing more to show here".into(),
                (_, false, _) => "sessions of no project have no trail".into(),
                (_, _, Some(m)) => format!("its trail is on {m}: open ptyro there to see it"),
                _ => "nothing kept of it yet: its trail fills in as agents work here".into(),
            }));
        }
    }

    fn sel_of(&self, l: &L) -> Option<Sel> {
        let v = self.view.as_ref()?;
        Some(match l {
            L::Mission(i) => Sel::Mission(v.missions.get(*i)?.key.clone()),
            L::Row(i) => Sel::Row(v.rows.get(*i)?.key.clone()),
            L::Thing(i, t) => {
                let r = v.rows.get(*i)?;
                Sel::Thing(r.key.clone(), r.things.get(*t)?.key.clone())
            }
            L::Left(i, _) => Sel::Left(v.rows.get(*i)?.key.clone()),
            L::Entry(_, e) => Sel::Entry(v.trail.as_ref()?.entries.get(*e)?.addr.clone()),
            L::More(s, _) => Sel::More(*s),
            _ => return None,
        })
    }

    /// Every line that can be selected, in order, each once.
    fn stops(&self) -> Vec<Sel> {
        let mut out: Vec<Sel> = Vec::new();
        for l in self.lines() {
            if let Some(s) = self.sel_of(&l)
                && out.last() != Some(&s)
            {
                out.push(s);
            }
        }
        out
    }

    /// The selection, or the first line when it is gone.
    pub(crate) fn current(&self) -> Option<Sel> {
        let stops = self.stops();
        match &self.cur {
            Some(c) if stops.contains(c) => Some(c.clone()),
            // A thing that went (answered, put away): its row is still the place.
            Some(Sel::Thing(k, _) | Sel::Left(k)) if stops.contains(&Sel::Row(k.clone())) => {
                Some(Sel::Row(k.clone()))
            }
            _ => stops.into_iter().next(),
        }
    }

    fn step(&mut self, by: isize) {
        let stops = self.stops();
        if stops.is_empty() {
            return;
        }
        let at = self.current().and_then(|c| stops.iter().position(|s| *s == c)).unwrap_or(0);
        let to = (at as isize + by).clamp(0, stops.len() as isize - 1) as usize;
        self.cur = Some(stops[to].clone());
    }

    /// The currently selected Mission Card (only when a Mission Card is selected).
    pub(crate) fn selected_mission(&self) -> Option<&MissionCard> {
        let v = self.view.as_ref()?;
        let Sel::Mission(key) = self.current()? else { return None };
        v.missions.iter().find(|m| m.key == key)
    }

    /// The row the selection is in, and the thing it is on (classic rows / Quiet rows).
    fn at(&self) -> Option<(&home::HomeRow, Option<&Thing>)> {
        let v = self.view.as_ref()?;
        match self.current()? {
            Sel::Row(k) => v.row(&k).map(|r| (r, Some(r.next()))),
            Sel::Thing(k, t) => v.row(&k).map(|r| (r, r.things.iter().find(|x| x.key == t))),
            Sel::Left(k) => v.row(&k).map(|r| (r, None)),
            Sel::Entry(_) => self.open.as_deref().and_then(|k| v.row(k)).map(|r| (r, None)),
            Sel::Mission(_) | Sel::More(_) => None,
        }
    }

    /// Session id and display label for inline triage (`i` steer, `S` brief, `y/Y/d` answer).
    fn selected_session_target(&self) -> Option<(String, String, Next)> {
        if let Some(m) = self.selected_mission() {
            let sid = m.session_id.clone()?;
            let label = m
                .session_name
                .clone()
                .or_else(|| m.worktree_name.clone())
                .unwrap_or_else(|| m.project_name.clone());
            return Some((sid, label, m.next));
        }
        if let Some((row, Some(th))) = self.at() {
            let sid = th.session.clone()?;
            let label = th.place().map(str::to_owned).unwrap_or_else(|| row.name.clone());
            return Some((sid, label, th.next));
        }
        None
    }
}

/// A moment's local date: `today`, `yesterday`, else `2026-11-11`.
fn day_of(ms: u64) -> String {
    let date = |ms: u64| minute(crate::clock::local_ms(ms))[..10].to_owned();
    let (d, now) = (date(ms), now_ms());
    if d == date(now) {
        "today".into()
    } else if d == date(now.saturating_sub(86_400_000)) {
        "yesterday".into()
    } else {
        d
    }
}

impl App {
    pub(crate) fn home_screen(&self) -> Option<&HomeScreen> {
        match &self.over {
            Some(Over::Home(h)) => Some(h),
            _ => None,
        }
    }

    pub(crate) fn home_mut(&mut self) -> Option<&mut HomeScreen> {
        match &mut self.over {
            Some(Over::Home(h)) => Some(h),
            _ => None,
        }
    }

    /// `home` (`H`): show it; again, with it shown and focused, closes it.
    pub(crate) fn toggle_home(&mut self) {
        if self.home_screen().is_some() && self.focus == Focus::Pane {
            return self.close_over();
        }
        self.show_home_screen();
    }

    pub(crate) fn show_home_screen(&mut self) {
        if self.home_screen().is_none() {
            self.close_over();
            self.over = Some(Over::Home(Box::new(HomeScreen::new())));
        }
        self.over_takes_keys();
        self.dirty = true;
        self.home_ask(true, None);
    }

    /// Palette action `home.layout`: toggle Missions ↔ Projects layout on Home.
    pub(crate) fn home_toggle_layout(&mut self) {
        if self.home_screen().is_none() {
            self.show_home_screen();
        }
        let next = {
            let Some(h) = self.home_mut() else { return };
            let next = match h.effective_layout() {
                HomeLayout::Missions => HomeLayout::Projects,
                HomeLayout::Projects => HomeLayout::Missions,
            };
            h.layout_override = Some(next);
            h.narrow_dossier = false;
            h.dossier_scroll = 0;
            next
        };
        let label = match next {
            HomeLayout::Missions => "Home: missions layout",
            HomeLayout::Projects => "Home: projects layout",
        };
        self.toast(label);
        self.home_sync_activity();
        self.dirty = true;
    }

    /// Palette action `home.refresh_brief` / `S` on Home: refresh selected mission's brief (or all).
    pub(crate) fn home_refresh_brief(&mut self) {
        let target = self.home_screen().and_then(HomeScreen::selected_session_target);
        match target {
            Some((sid, _, _)) => {
                self.request(
                    Pending::Done("refreshing brief…".into()),
                    Request::HomeRefreshBrief { session: Some(sid) },
                );
                self.toast("refreshing brief…");
            }
            None => {
                self.request(
                    Pending::Done("refreshing briefs…".into()),
                    Request::HomeRefreshBrief { session: None },
                );
                self.toast("refreshing briefs…");
            }
        }
        self.dirty = true;
    }

    /// `home.standup` (`W`): show or refresh the Return-from-Away Executive Standup.
    pub(crate) fn home_toggle_standup(&mut self) {
        if self.home_screen().is_none() {
            self.show_home_screen();
        }
        let (has_standup, is_open) = match self.home_screen() {
            Some(h) => (
                h.standup.is_some() || h.view.as_ref().and_then(|v| v.standup.as_ref()).is_some(),
                h.standup_open,
            ),
            None => (false, false),
        };
        if has_standup && !is_open {
            if let Some(h) = self.home_mut() {
                h.standup_open = true;
            }
            self.dirty = true;
            return;
        }
        if let Some(h) = self.home_mut() {
            h.standup_open = true;
            h.standup_loading = true;
        }
        self.request(
            Pending::HomeStandup,
            Request::HomeStandup { profile: None, force: has_standup },
        );
        self.toast("generating executive standup…");
        self.dirty = true;
    }

    /// `home.ask` (`f`): open Home and focus the inline "Ask Your Fleet" prompt bar.
    pub(crate) fn home_open_ask(&mut self) {
        if self.home_screen().is_none() {
            self.show_home_screen();
        }
        if let Some(h) = self.home_mut() {
            h.steer = None;
            h.ask_input = Some(String::new());
        }
        self.dirty = true;
    }

    /// `home.opinion` (`v`): request a Cross-Vendor Second Opinion on the selected mission.
    pub(crate) fn home_second_opinion(&mut self) {
        if self.home_screen().is_none() {
            self.show_home_screen();
        }
        let target = self.home_screen().and_then(HomeScreen::selected_session_target);
        let Some((sid, label, _)) = target else {
            self.toast("select a live mission session to request a second opinion");
            return;
        };
        if let Some(h) = self.home_mut() {
            h.opinion_loading = Some(sid.clone());
        }
        self.request(
            Pending::SecondOpinion(sid.clone()),
            Request::SecondOpinion { session: sid, agent: None },
        );
        self.toast(format!("requesting second opinion for {label}…"));
        self.dirty = true;
    }

    pub(crate) fn home_standup_got(&mut self, res: Result<Reply, ptyro_core::Error>) {
        if let Some(h) = self.home_mut() {
            h.standup_loading = false;
            match res {
                Ok(Reply::HomeStandup { standup }) => {
                    h.standup = Some(*standup);
                    h.standup_open = true;
                }
                Ok(_) => {}
                Err(e) => {
                    self.toast_err(e.message);
                }
            }
        }
        self.dirty = true;
    }

    pub(crate) fn home_ask_got(&mut self, res: Result<Reply, ptyro_core::Error>) {
        if let Some(h) = self.home_mut() {
            h.ask_loading = false;
            match res {
                Ok(Reply::FleetAnswer { answer }) => {
                    h.ask_answer = Some(*answer);
                }
                Ok(_) => {}
                Err(e) => {
                    self.toast_err(e.message);
                }
            }
        }
        self.dirty = true;
    }

    pub(crate) fn home_opinion_got(
        &mut self,
        session: String,
        res: Result<Reply, ptyro_core::Error>,
    ) {
        if let Some(h) = self.home_mut() {
            if h.opinion_loading.as_deref() == Some(session.as_str()) {
                h.opinion_loading = None;
            }
            match res {
                Ok(Reply::SecondOpinion { opinion }) => {
                    let v = match opinion.verdict {
                        OpinionVerdict::Ready => "ready",
                        OpinionVerdict::Caution => "caution",
                        OpinionVerdict::Issues => "issues",
                    };
                    let rev = opinion.reviewer_agent.clone();
                    h.opinions.insert(session, *opinion);
                    h.stale = true;
                    self.toast(format!("second opinion ({rev}): {v}"));
                }
                Ok(_) => {}
                Err(e) => {
                    self.toast_err(e.message);
                }
            }
        }
        self.dirty = true;
    }

    /// The view a bare `ptyro` asked for as it started: home opens on it, unless there is
    /// nothing to show (no project, nothing that wants you) or something else took the screen
    /// meanwhile. An older daemon, or none: the panes, as before.
    pub(crate) fn home_started(&mut self, res: Result<Reply, ptyro_core::Error>) {
        let Ok(Reply::Home { home }) = res else { return };
        if (home.rows.is_empty() && home.missions.is_empty())
            || self.overlay.is_some()
            || self.over.is_some()
        {
            return;
        }
        self.over = Some(Over::Home(Box::new(HomeScreen::new())));
        self.over_takes_keys();
        self.home_got(Ok(Reply::Home { home }));
    }

    /// Ask for the view (with the unfolded row's trail). `here`: because of something you did.
    fn home_ask(&mut self, here: bool, dismiss: Option<HomeDismiss>) {
        let Some(h) = self.home_mut() else { return };
        (h.asked, h.stale) = (Instant::now(), false);
        h.activity_for = None;
        let trail = h.open.clone();
        self.request(Pending::HomeView, Request::Home { trail, dismiss, restore: false, here });
    }

    /// Fetch on-demand Activity X-Ray whenever the selected MissionCard's session or filter changes.
    fn home_sync_activity(&mut self) {
        let want = {
            let Some(h) = self.home_screen() else { return };
            if !h.missions_mode() {
                return;
            }
            let Some(card) = h.selected_mission() else { return };
            let Some(sid) = card.session_id.clone() else { return };
            let key = (sid, h.activity_filter);
            if h.activity_for.as_ref() == Some(&key) {
                return;
            }
            key
        };
        if let Some(h) = self.home_mut() {
            if h.activity.as_ref().is_some_and(|a| a.session != want.0) {
                h.activity = None;
            }
            h.activity_for = Some(want.clone());
        }
        self.request(
            Pending::HomeActivity(want.0.clone(), want.1),
            Request::HomeActivity { session: want.0, filter: Some(want.1) },
        );
    }

    pub(crate) fn home_activity_got(
        &mut self,
        session: String,
        filter: ActivityFilter,
        res: Result<Reply, ptyro_core::Error>,
    ) {
        let Some(h) = self.home_mut() else { return };
        if h.activity_for.as_ref() != Some(&(session, filter)) {
            return;
        }
        if let Ok(Reply::HomeActivity { activity }) = res {
            h.activity = Some(*activity);
            self.dirty = true;
        }
    }

    /// Something changed (any event of the daemon's): the view is asked for again shortly.
    pub(crate) fn home_news(&mut self) {
        if let Some(h) = self.home_mut() {
            h.stale = true;
        }
    }

    pub(crate) fn home_tick(&mut self) {
        let Some(h) = self.home_screen() else { return };
        let due = if h.stale { SETTLE } else { AGES };
        if h.asked.elapsed() >= due && self.client().is_some() {
            self.home_ask(false, None);
        }
    }

    pub(crate) fn home_got(&mut self, res: Result<Reply, ptyro_core::Error>) {
        let Some(h) = self.home_mut() else { return };
        let mut sync_activity = false;
        match res {
            Ok(Reply::Home { home }) => {
                // A row that is gone can't stay unfolded.
                if h.open.as_ref().is_some_and(|k| home.row(k).is_none()) {
                    h.open = None;
                }
                if home.standup.is_some() && h.standup.is_none() {
                    h.standup = home.standup.clone();
                    h.standup_open = true;
                }
                (h.view, h.error) = (Some(*home), None);
                if h.selected_mission().is_none() {
                    h.narrow_dossier = false;
                }
                sync_activity = true;
            }
            Ok(_) => {}
            Err(e) if e.code == ptyro_core::ErrorCode::Unsupported => {
                h.error = Some(
                    "this daemon is older than home: `ptyro daemon upgrade` brings it up to date"
                        .into(),
                )
            }
            Err(e) => {
                if h.view.is_none() {
                    h.error = Some(e.message.clone());
                }
                self.toast_err(e.message);
            }
        }
        self.dirty = true;
        if sync_activity {
            self.home_sync_activity();
        }
    }

    pub(crate) fn home_key(&mut self, mut h: Box<HomeScreen>, key: KeyEvent) {
        let ctrl = key.mods.has(Mods::CTRL);
        // Inline "Ask Your Fleet" input intercepts keys while active.
        if let Some(ref mut text) = h.ask_input {
            match key.code {
                KeyCode::Esc => {
                    h.ask_input = None;
                }
                KeyCode::Enter => {
                    let q = h.ask_input.take().unwrap_or_default();
                    let trimmed = q.trim().to_owned();
                    if !trimmed.is_empty() {
                        h.ask_loading = true;
                    }
                    self.over = Some(Over::Home(h));
                    self.dirty = true;
                    if !trimmed.is_empty() {
                        self.request(
                            Pending::FleetAsk,
                            Request::FleetAsk { profile: None, question: trimmed },
                        );
                        self.toast("asking fleet…");
                    }
                    return;
                }
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Char { c: 'u' } if ctrl => {
                    text.clear();
                }
                KeyCode::Char { c } if !ctrl => {
                    text.push(c);
                }
                _ => {}
            }
            self.over = Some(Over::Home(h));
            self.dirty = true;
            return;
        }

        // Inline Quick-Steer input intercepts keys while active.
        if let Some(ref mut text) = h.steer {
            match key.code {
                KeyCode::Esc => {
                    h.steer = None;
                }
                KeyCode::Enter => {
                    let msg = h.steer.take().unwrap_or_default();
                    let target = h.selected_session_target();
                    self.over = Some(Over::Home(h));
                    self.dirty = true;
                    if msg.trim().is_empty() {
                        return;
                    }
                    if let Some((sid, label, _)) = target {
                        let toast_msg = format!("sent to {label}");
                        self.request(
                            Pending::Done(toast_msg.clone()),
                            Request::SendText {
                                addr: sid.clone(),
                                text: msg,
                                enter: true,
                                wait_ready_ms: None,
                                once: None,
                            },
                        );
                        self.request(
                            Pending::Done(String::new()),
                            Request::ClearAttention { addr: sid },
                        );
                        self.toast(toast_msg);
                    }
                    return;
                }
                KeyCode::Backspace => {
                    text.pop();
                }
                KeyCode::Char { c: 'u' } if ctrl => {
                    text.clear();
                }
                KeyCode::Char { c } if !ctrl => {
                    text.push(c);
                }
                _ => {}
            }
            self.over = Some(Over::Home(h));
            self.dirty = true;
            return;
        }

        let ch = match key.code {
            KeyCode::Char { c } if !ctrl => Some(c),
            _ => None,
        };
        let prev_sel = h.current();
        let row_key = h.at().map(|(r, _)| r.key.clone());
        let narrow = self.area.width < WIDE_SPLIT;
        let mut act: Option<char> = None;
        match (key.code, ch) {
            (KeyCode::Esc, _) if h.ask_answer.is_some() => {
                h.ask_answer = None;
            }
            (KeyCode::Esc, _) if h.standup_open => {
                h.standup_open = false;
            }
            (KeyCode::Esc, _) if narrow && h.narrow_dossier => {
                h.narrow_dossier = false;
                h.dossier_scroll = 0;
            }
            (KeyCode::Esc, _) | (_, Some('q')) => return self.dirty = true,
            (KeyCode::Up, _) | (_, Some('k')) => h.step(-1),
            (KeyCode::Down, _) | (_, Some('j')) => h.step(1),
            (KeyCode::PageUp, _) => h.step(-10),
            (KeyCode::PageDown, _) => h.step(10),
            (KeyCode::Home, _) | (_, Some('g')) => h.step(isize::MIN / 2),
            (KeyCode::End, _) | (_, Some('G')) => h.step(isize::MAX / 2),
            (_, Some('J')) => h.dossier_scroll = h.dossier_scroll.saturating_add(3),
            (_, Some('K')) => h.dossier_scroll = h.dossier_scroll.saturating_sub(3),
            (_, Some('[')) => {
                h.activity_filter = h.activity_filter.prev();
                h.activity_for = None;
            }
            (_, Some(']')) => {
                h.activity_filter = h.activity_filter.next();
                h.activity_for = None;
            }
            (_, Some('V')) => {
                let next = match h.effective_layout() {
                    HomeLayout::Missions => HomeLayout::Projects,
                    HomeLayout::Projects => HomeLayout::Missions,
                };
                h.layout_override = Some(next);
                h.narrow_dossier = false;
                h.dossier_scroll = 0;
                h.activity_for = None;
                act = Some('V');
            }
            // Unfold the row the cursor is in; on a narrow Mission Card, toggle its inline Dossier.
            (KeyCode::Right | KeyCode::Tab, _) | (_, Some('l' | ' ')) => match (&prev_sel, row_key)
            {
                (Some(Sel::More(s)), _) => h.full.push(*s),
                (Some(Sel::Mission(_)), _) => {
                    if narrow {
                        h.narrow_dossier = !h.narrow_dossier;
                        h.dossier_scroll = 0;
                    }
                }
                (_, Some(k)) if h.open.as_deref() == Some(k.as_str()) => {
                    (h.open, h.cur) = (None, Some(Sel::Row(k)));
                }
                (_, Some(k)) => {
                    (h.open, h.cur) = (Some(k.clone()), Some(Sel::Row(k)));
                    act = Some('t');
                }
                _ => {}
            },
            (KeyCode::Left, _) | (_, Some('h')) => {
                if h.narrow_dossier {
                    h.narrow_dossier = false;
                    h.dossier_scroll = 0;
                } else if let Some(k) = h.open.take() {
                    h.cur = Some(Sel::Row(k));
                }
            }
            (KeyCode::Enter, _) => act = Some('\n'),
            (
                _,
                Some(
                    c @ ('n' | 'c' | 'p' | 'x' | 'u' | 'a' | 'r' | 'm' | '/' | 'i' | 'y' | 'Y'
                    | 'd' | 'S' | 'f' | 'W' | 'v'),
                ),
            ) => act = Some(c),
            _ => {}
        }

        let cur = h.current();
        if cur != prev_sel {
            h.dossier_scroll = 0;
            if !matches!(cur, Some(Sel::Mission(_))) {
                h.narrow_dossier = false;
            }
        }
        // Snapshot selection details before moving `h` back into `self.over`.
        let mission = h.selected_mission().cloned();
        let at = h.at().map(|(r, t)| (r.clone(), t.cloned()));
        let target = h.selected_session_target();
        let layout_after = h.effective_layout();
        let entry = match &cur {
            Some(Sel::Entry(addr)) => h
                .view
                .as_ref()
                .and_then(|v| v.trail.as_ref())
                .and_then(|t| t.entries.iter().find(|e| e.addr == *addr))
                .cloned(),
            _ => None,
        };
        let left = match &cur {
            Some(Sel::Left(_)) => {
                h.view.as_ref().and_then(|v| v.trail.as_ref()).and_then(|t| t.left_off.clone())
            }
            _ => None,
        };
        if act == Some('m') {
            h.full = Section::ALL.to_vec();
        }
        if act == Some('i') {
            if target.is_some() {
                h.steer = Some(String::new());
                self.over = Some(Over::Home(h));
                self.dirty = true;
                return;
            }
            self.over = Some(Over::Home(h));
            self.dirty = true;
            self.toast("no live session here to steer");
            return;
        }
        self.over = Some(Over::Home(h));
        self.dirty = true;
        self.home_sync_activity();

        let Some(act) = act else { return };
        match (act, cur) {
            ('V', _) => {
                let label = match layout_after {
                    HomeLayout::Missions => "Home: missions layout",
                    HomeLayout::Projects => "Home: projects layout",
                };
                self.toast(label);
            }
            ('S', _) => self.home_refresh_brief(),
            ('f', _) => self.home_open_ask(),
            ('W', _) => self.home_toggle_standup(),
            ('v', _) => self.home_second_opinion(),
            (c @ ('y' | 'Y' | 'd'), _) => match target {
                Some((sid, _, Next::Answer)) => {
                    let decision = match c {
                        'y' => "allow",
                        'Y' => "always",
                        _ => "deny",
                    };
                    let msg = format!("answered {decision}");
                    self.request(
                        Pending::Done(msg.clone()),
                        Request::Answer { addr: sid, decision: decision.into(), expect: None },
                    );
                    self.toast(msg);
                    if let Some(h) = self.home_mut() {
                        h.stale = true;
                    }
                }
                _ => {
                    self.toast(
                        "nothing waiting for approval here (only blocked agents accept y/Y/d)",
                    );
                }
            },
            ('t', _) => self.home_ask(true, None),
            ('r', _) => {
                self.home_ask(true, None);
                self.home_sync_activity();
            }
            ('a', _) => self.open_home(),
            ('u', _) => {
                self.request(
                    Pending::HomeView,
                    Request::Home {
                        trail: self.home_screen().and_then(|h| h.open.clone()),
                        dismiss: None,
                        restore: true,
                        here: true,
                    },
                );
                self.toast("everything put away is back");
            }
            ('\n', Some(Sel::More(s))) => {
                if let Some(h) = self.home_mut() {
                    h.full.push(s);
                }
            }
            ('\n', Some(Sel::Entry(_))) => {
                if let Some(e) = entry {
                    self.home_open_item(e.session.as_deref(), &e.addr);
                }
            }
            ('\n', Some(Sel::Left(_))) => {
                if let Some(l) = left
                    && let Some(addr) = &l.addr
                {
                    self.home_open_item(l.session.as_deref(), addr);
                }
            }
            (_, Some(Sel::Mission(_))) => {
                let Some(card) = mission else { return };
                match act {
                    '\n' => self.home_go_mission(&card),
                    'n' => self.home_task_project(
                        card.project_id.as_deref(),
                        &card.project_name,
                        String::new(),
                    ),
                    'c' => match &card.item {
                        Some(a) => self.home_task_project(
                            card.project_id.as_deref(),
                            &card.project_name,
                            format!(
                                "Pick up where this was left off (read it first: `ptyro kb show {a}`). "
                            ),
                        ),
                        None => self.toast(
                            "nothing kept to continue from here: `n` starts a new task in it",
                        ),
                    },
                    'p' => match card
                        .session_id
                        .as_deref()
                        .and_then(|id| self.home_session_by_id(id))
                    {
                        Some(id) => self.open_peek(id),
                        None => self.toast("no session here to peek at"),
                    },
                    'x' => {
                        if card.next.dismissable() {
                            self.home_ask(
                                true,
                                Some(HomeDismiss {
                                    key: card.dismiss_key,
                                    stamp: card.dismiss_stamp,
                                }),
                            );
                            self.toast("put away until it changes · u brings everything back");
                        } else {
                            self.toast(format!(
                                "\"{}\" can't be put away: only what was left hanging can",
                                card.next.verb()
                            ));
                        }
                    }
                    '/' => self.home_library_project(card.project_id.as_deref()),
                    _ => {}
                }
            }
            (_, _) => {
                let Some((row, thing)) = at else { return };
                match act {
                    '\n' => {
                        if let Some(t) = thing {
                            self.home_go(&row, &t)
                        }
                    }
                    'n' => self.home_task(&row, String::new()),
                    'c' => {
                        let addr = thing.as_ref().and_then(|t| t.item.clone()).or_else(|| {
                            let h = self.home_screen()?;
                            let t = h.view.as_ref()?.trail.as_ref().filter(|t| t.key == row.key)?;
                            t.left_off.as_ref()?.addr.clone()
                        });
                        match addr {
                            Some(a) => self.home_task(
                                &row,
                                format!("Pick up where this was left off (read it first: `ptyro kb show {a}`). "),
                            ),
                            None => self.toast(
                                "nothing kept to continue from here: `n` starts a new task in it",
                            ),
                        }
                    }
                    'p' => match thing.as_ref().and_then(|t| self.home_session(t)) {
                        Some(id) => self.open_peek(id),
                        None => self.toast("no session here to peek at"),
                    },
                    'x' => match thing {
                        Some(t) if t.next.dismissable() => {
                            self.home_ask(true, Some(HomeDismiss { key: t.key, stamp: t.stamp }));
                            self.toast("put away until it changes · u brings everything back");
                        }
                        Some(t) => self.toast(format!(
                            "\"{}\" can't be put away: only what was left hanging can",
                            t.next.verb()
                        )),
                        None => {}
                    },
                    '/' => match &row.project {
                        Some(_) => self.home_library(&row),
                        None => self.run(&Command { action: "kb.open", arg: None }),
                    },
                    _ => {}
                }
            }
        }
    }

    fn home_session_by_id(&self, id: &str) -> Option<ptyro_core::SessionId> {
        self.sessions.iter().find(|s| s.id.full().eq_ignore_ascii_case(id)).map(|s| s.id)
    }

    /// The session a thing is about, if ptyro still lists it.
    fn home_session(&self, t: &Thing) -> Option<ptyro_core::SessionId> {
        let id = t.session.as_deref()?;
        self.home_session_by_id(id)
    }

    /// ⏎ on a Mission Card: attach/resume its session, open its worktree shell, or read KB item.
    fn home_go_mission(&mut self, card: &MissionCard) {
        if let Some(id) = card.session_id.as_deref().and_then(|sid| self.home_session_by_id(sid)) {
            if self.session(id).is_some_and(|s| s.state == ProcessState::Dormant) {
                self.request(Pending::Done("resumed".into()), Request::Resume { addr: id.full() });
            }
            return self.pick(id);
        }
        match card.next {
            Next::Commit | Next::Push => {
                let rows = self.rows();
                let Some(i) = card
                    .worktree_id
                    .as_ref()
                    .and_then(|w| rows.iter().position(|r| *r == Row::Worktree(w.clone())))
                else {
                    return self.toast_err(format!(
                        "{}'s worktree isn't in the sidebar (its project is folded, or on another machine)",
                        card.project_name
                    ));
                };
                self.close_over();
                self.focus = Focus::Sidebar;
                self.set_sel(&rows, i);
                self.run(&Command { action: "shell.pane", arg: None });
            }
            Next::Nothing => self.home_task_project(
                card.project_id.as_deref(),
                &card.project_name,
                String::new(),
            ),
            _ => match &card.item {
                Some(addr) => self.library_typed(&PromptKind::KbShow, addr),
                None => self.toast("nothing to go to here"),
            },
        }
    }

    /// ⏎ on a thing: go where it is. A session is shown (a sleeping one woken); work with
    /// nothing running opens its worktree's quick terminal; what only the knowledge base
    /// holds is read; a project with nothing open gets the task box.
    fn home_go(&mut self, row: &home::HomeRow, t: &Thing) {
        if let Some(id) = self.home_session(t) {
            if self.session(id).is_some_and(|s| s.state == ProcessState::Dormant) {
                self.request(Pending::Done("resumed".into()), Request::Resume { addr: id.full() });
            }
            return self.pick(id);
        }
        match t.next {
            Next::Commit | Next::Push => {
                let rows = self.rows();
                let Some(i) = t
                    .worktree
                    .as_ref()
                    .and_then(|w| rows.iter().position(|r| *r == Row::Worktree(w.clone())))
                else {
                    return self.toast_err(format!(
                        "{}'s worktree isn't in the sidebar (its project is folded, or on another machine)",
                        row.name
                    ));
                };
                self.close_over();
                self.focus = Focus::Sidebar;
                self.set_sel(&rows, i);
                self.run(&Command { action: "shell.pane", arg: None });
            }
            Next::Nothing => self.home_task(row, String::new()),
            _ => match &t.item {
                Some(addr) => self.library_typed(&PromptKind::KbShow, addr),
                None => self.toast("nothing to go to here"),
            },
        }
    }

    /// A trail's line: its session when ptyro still lists it, else what was kept of it.
    fn home_open_item(&mut self, session: Option<&str>, addr: &str) {
        let found = session
            .and_then(|id| self.sessions.iter().find(|s| s.id.full().eq_ignore_ascii_case(id)))
            .map(|s| (s.id, s.state == ProcessState::Dormant));
        match found {
            Some((id, dormant)) => {
                if dormant {
                    self.request(
                        Pending::Done("resumed".into()),
                        Request::Resume { addr: id.full() },
                    );
                }
                self.pick(id);
            }
            None => self.library_typed(&PromptKind::KbShow, addr),
        }
    }

    fn home_task_project(&mut self, project: Option<&str>, name: &str, text: String) {
        let Some(project) = project else {
            return self.toast(
                "these sessions are in no project: pick a project's row, or `a` to add one",
            );
        };
        let rows = self.rows();
        let Some(i) = rows.iter().position(|r| *r == Row::Project(project.to_owned())) else {
            return self.toast_err(format!(
                "{name} isn't in the sidebar (its workspace is folded): unfold it, then `n`",
            ));
        };
        self.close_over();
        self.focus = Focus::Sidebar;
        self.set_sel(&rows, i);
        self.run(&Command { action: "session.new", arg: None });
        if let Some(crate::app::Overlay::Task { text: typed, .. }) = &mut self.overlay {
            *typed = text;
        }
    }

    /// The task box, in a row's project, with `text` already typed.
    fn home_task(&mut self, row: &home::HomeRow, text: String) {
        self.home_task_project(row.project.as_deref(), &row.name, text);
    }

    fn home_library_project(&mut self, project: Option<&str>) {
        let rows = self.rows();
        match project.and_then(|p| rows.iter().position(|r| *r == Row::Project(p.to_owned()))) {
            Some(i) => {
                self.close_over();
                self.focus = Focus::Sidebar;
                self.set_sel(&rows, i);
                self.run(&Command { action: "kb.history", arg: None });
            }
            None => self.run(&Command { action: "kb.open", arg: None }),
        }
    }

    /// `/`: the Library, with only what was kept of this row's project.
    fn home_library(&mut self, row: &home::HomeRow) {
        self.home_library_project(row.project.as_deref());
    }

    pub(crate) fn home_mouse(&mut self, y: u16, up: Option<bool>) {
        self.dirty = true;
        {
            let Some(h) = self.home_mut() else { return };
            match up {
                Some(up) => {
                    h.step(if up { -1 } else { 1 });
                    h.dossier_scroll = 0;
                }
                None => {
                    let hit =
                        h.drawn.borrow().iter().find(|(at, _)| *at == y).map(|(_, s)| s.clone());
                    let Some(hit) = hit else { return };
                    // A click selects; a click on the selection goes there.
                    if h.current().as_ref() == Some(&hit) {
                        self.over_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
                        return;
                    } else {
                        h.cur = Some(hit);
                        h.dossier_scroll = 0;
                    }
                }
            }
        }
        self.home_sync_activity();
    }
}

fn pad(s: &str, w: usize) -> String {
    let have = s.width();
    if have >= w { s.to_owned() } else { format!("{s}{}", " ".repeat(w - have)) }
}

/// `s` cut to `w` columns, `…` when cut.
fn fit(s: &str, w: usize) -> String {
    if w == 0 {
        return String::new();
    }
    if s.width() <= w {
        return s.to_owned();
    }
    let mut out = String::new();
    for c in s.chars() {
        if out.width() + unicode_width::UnicodeWidthChar::width(c).unwrap_or(0) + 1 > w {
            break;
        }
        out.push(c);
    }
    out.push('…');
    out
}

/// Word-wrap `s` into lines of at most `max_w` display columns.
fn wrap_text(s: &str, max_w: usize) -> Vec<String> {
    if max_w == 0 {
        return Vec::new();
    }
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    for para in trimmed.lines() {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            let ww = word.width();
            if cur.is_empty() {
                if ww <= max_w {
                    cur.push_str(word);
                } else {
                    lines.push(fit(word, max_w));
                }
            } else if cur.width() + 1 + ww <= max_w {
                cur.push(' ');
                cur.push_str(word);
            } else {
                lines.push(std::mem::take(&mut cur));
                if ww <= max_w {
                    cur.push_str(word);
                } else {
                    lines.push(fit(word, max_w));
                }
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
    }
    lines
}

fn since_seen_text(ss: &SinceSeen) -> Option<String> {
    if ss.turns == 0 && ss.files_changed == 0 && ss.subagents_done == 0 {
        return None;
    }
    let mut parts = Vec::new();
    if ss.turns > 0 {
        parts.push(format!("+{} turn{}", ss.turns, if ss.turns == 1 { "" } else { "s" }));
    }
    if ss.files_changed > 0 {
        parts.push(format!(
            "{} file{}",
            ss.files_changed,
            if ss.files_changed == 1 { "" } else { "s" }
        ));
    }
    if ss.subagents_done > 0 {
        parts.push(format!(
            "{} subagent{} done",
            ss.subagents_done,
            if ss.subagents_done == 1 { "" } else { "s" }
        ));
    }
    Some(parts.join(" · "))
}

fn short_flag(f: &MissionFlag) -> String {
    match f {
        MissionFlag::Collision { .. } => "⚠ collision".into(),
        MissionFlag::Spinning { .. } => "⚠ spin".into(),
        MissionFlag::RiskyCmd { .. } => "⚠ risky".into(),
        MissionFlag::GoalDrifted => "⚠ drift".into(),
        MissionFlag::QuotaHigh { percent } => format!("⚠ quota {percent}%"),
    }
}

fn subagent_pill(card: &MissionCard) -> Option<String> {
    let running: Vec<_> = card.subagents.iter().filter(|c| c.running).collect();
    if running.len() == 1 {
        let c = running[0];
        if let Some(act) = c.current_activity.as_deref().filter(|s| !s.is_empty()) {
            return Some(format!("● sub: {}", fit(act, 24)));
        }
        return Some("● 1 subagent".into());
    }
    if running.len() > 1 {
        return Some(format!("● {} subagents", running.len()));
    }
    if !card.subagents.is_empty() {
        return Some(format!("✓ {} sub", card.subagents.len()));
    }
    None
}

fn card_place(card: &MissionCard) -> String {
    let mut out = match &card.machine {
        Some(m) => format!("{m}:{}", card.project_name),
        None => card.project_name.clone(),
    };
    if let Some(ws) = &card.workspace {
        out.push_str(&format!(" · {ws}"));
    }
    if let Some(wt) = card.worktree_name.as_deref().filter(|w| *w != ROOT_WORKTREE) {
        out.push_str(&format!("/{wt}"));
    } else if let Some(br) = &card.branch {
        out.push_str(&format!(" ({br})"));
    }
    out
}

fn card_meta(card: &MissionCard, now: u64) -> String {
    let mut parts = Vec::new();
    if let Some(agent) = &card.agent {
        let mut a = agent.clone();
        if let Some(model) = &card.model {
            let ml = model_label(model);
            if !ml.is_empty() {
                a.push(' ');
                a.push_str(&ml);
            }
        }
        if let Some(ctx) = card.context_percent {
            a.push_str(&format!(" {ctx}%"));
        }
        parts.push(a);
    }
    if let Some(ds) = &card.diffstat {
        parts.push(ds.clone());
    }
    if card.at_ms > 0 {
        parts.push(dur(now.saturating_sub(card.at_ms)));
    }
    parts.join(" · ")
}

fn verb_style_of(app: &App, n: Next) -> Style {
    let t = &app.theme;
    match n {
        Next::Answer | Next::Look => fg(app, t.blocked).add_modifier(Modifier::BOLD),
        Next::Failed => fg(app, t.error).add_modifier(Modifier::BOLD),
        Next::Review => fg(app, t.done).add_modifier(Modifier::BOLD),
        Next::Working => fg(app, t.working),
        Next::Limit => fg(app, t.exited),
        n if n.section() == Section::Hanging => fg(app, t.idle),
        _ => fg(app, t.dim),
    }
}

pub(crate) fn draw(app: &App, f: &mut Frame<'_>, area: Rect, h: &HomeScreen) {
    h.drawn.borrow_mut().clear();
    if area.height < 5 || area.width < 30 {
        return;
    }
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let w = area.width as usize;
    let now = h.view.as_ref().map_or_else(now_ms, |v| v.at_ms.max(now_ms()));

    // The head: what stands where, what happened while you were away, and layout badge.
    let mut head = vec![Span::styled(" Home ", fg(app, t.accent).add_modifier(Modifier::BOLD))];
    if let Some(v) = &h.view {
        let c = v.counts();
        let mut part = |text: String, style: Style| {
            head.push(Span::styled(if head.len() > 1 { " · " } else { " " }, dim));
            head.push(Span::styled(text, style));
        };
        if c.needs > 0 {
            part(
                format!("{} need{} you", c.needs, if c.needs == 1 { "s" } else { "" }),
                fg(app, t.blocked).add_modifier(Modifier::BOLD),
            );
        }
        if c.hanging > 0 {
            part(format!("{} left hanging", c.hanging), fg(app, t.idle));
        }
        if c.working > 0 {
            part(format!("{} working", c.working), fg(app, t.working));
        }
        if c.needs + c.hanging + c.working == 0 {
            part("all quiet".into(), dim);
        }
        if let Some(a) = &v.away {
            part(a.line(), fg(app, t.accent));
        }
        if !v.missions.is_empty() {
            let mode = match h.effective_layout() {
                HomeLayout::Missions => "missions",
                HomeLayout::Projects => "projects",
            };
            part(format!("[{mode}]"), dim);
        }
    }
    f.render_widget(Paragraph::new(Line::from(head)), Rect { height: 1, ..area });

    // The foot: inline ask/steer bar (if active), else usage meters + context-sensitive key hints.
    let mut foot: Vec<Line<'static>> = Vec::new();
    if let Some(text) = &h.ask_input {
        let prompt = " ask fleet: ";
        let room = w.saturating_sub(prompt.width() + 2);
        foot.push(Line::from(vec![
            Span::styled(prompt, fg(app, t.accent).add_modifier(Modifier::BOLD)),
            Span::raw(fit(text, room)),
            Span::styled("▏", fg(app, t.accent)),
        ]));
        foot.push(Line::styled(
            format!(
                " {}",
                fit(
                    "⏎ ask (read-only, single profile) · Ctrl-U clear · Esc cancel",
                    w.saturating_sub(2)
                )
            ),
            dim,
        ));
    } else if let Some(text) = &h.steer {
        let target = h
            .selected_session_target()
            .map(|(_, label, _)| label)
            .unwrap_or_else(|| "session".into());
        let prompt = format!(" steer {target}: ");
        let room = w.saturating_sub(prompt.width() + 2);
        foot.push(Line::from(vec![
            Span::styled(prompt, fg(app, t.accent).add_modifier(Modifier::BOLD)),
            Span::raw(fit(text, room)),
            Span::styled("▏", fg(app, t.accent)),
        ]));
        foot.push(Line::styled(
            format!(" {}", fit("⏎ send · Ctrl-U clear · Esc cancel", w.saturating_sub(2))),
            dim,
        ));
    } else {
        if let Some(v) = &h.view {
            let mut line: Vec<Span<'static>> = vec![Span::raw(" ")];
            let mut used = 1;
            for m in &v.meters {
                let text = m.text();
                if used > 1 && used + text.width() + 3 > w {
                    foot.push(Line::from(std::mem::replace(&mut line, vec![Span::raw(" ")])));
                    used = 1;
                }
                if used > 1 {
                    line.push(Span::raw("   "));
                    used += 3;
                }
                used += text.width();
                line.push(Span::styled(format!("{} ", m.label), dim));
                for (i, p) in m.parts.iter().enumerate() {
                    if i > 0 {
                        line.push(Span::styled(" · ", dim));
                    }
                    let style = match p.level {
                        Level::Limited => fg(app, t.error).add_modifier(Modifier::BOLD),
                        Level::Warn => fg(app, t.working),
                        Level::Old | Level::Unknown | Level::Quiet => dim,
                    };
                    line.push(Span::styled(p.text.clone(), style));
                }
            }
            if used > 1 {
                foot.push(Line::from(line));
            }
        }
        let has_missions = h.view.as_ref().is_some_and(|v| !v.missions.is_empty());
        let keys_str = if h.missions_mode()
            && let Some(card) = h.selected_mission()
        {
            let mut keys = vec!["⏎ go"];
            if card.next == Next::Answer && card.session_id.is_some() {
                keys.push("y/Y/d answer");
            }
            if card.session_id.is_some() {
                keys.extend(["i steer", "p peek", "S brief", "v 2nd opinion", "[ ] xray"]);
            }
            if area.width < WIDE_SPLIT {
                keys.push(if h.narrow_dossier { "← list" } else { "→ dossier" });
            } else {
                keys.push("J/K scroll");
            }
            if card.next.dismissable() {
                keys.push("x put away");
            }
            keys.extend(["f ask", "W standup", "V layout", "n new", "r refresh", "Esc close"]);
            keys.join(" · ")
        } else {
            let on_thing = h.at().and_then(|(_, t)| t.cloned());
            let mut keys = vec!["⏎ go", "→ unfold", "n new task", "c continue"];
            if on_thing.as_ref().is_some_and(|t| t.session.is_some()) {
                keys.push("p peek");
            }
            if on_thing.as_ref().is_some_and(|t| t.next.dismissable()) {
                keys.push("x put away");
            }
            keys.push("/ its history");
            keys.extend(["f ask", "W standup"]);
            if has_missions {
                keys.push("V layout");
            }
            keys.extend(["a add a repository", "r refresh", "Esc close"]);
            keys.join(" · ")
        };
        foot.push(Line::styled(
            format!(" {}", fit(&keys_str, w.saturating_sub(2))),
            fg(app, t.accent),
        ));
    }

    let foot_h = (foot.len() as u16).min(area.height.saturating_sub(3));
    let foot_at = area.y + area.height - foot_h;
    f.render_widget(
        Paragraph::new(foot.into_iter().take(foot_h as usize).collect::<Vec<_>>()),
        Rect { y: foot_at, height: foot_h, ..area },
    );

    let mut body = Rect { y: area.y + 2, height: foot_at.saturating_sub(area.y + 3), ..area };
    if body.height == 0 {
        return;
    }

    // Wave 2: Optional compact Overwatch banner at top of body (Fleet Answer or Executive Standup).
    let mut banner: Vec<Line<'static>> = Vec::new();
    if h.ask_loading {
        banner.push(Line::from(vec![
            Span::styled(" FLEET ANSWER ", fg(app, t.accent).add_modifier(Modifier::BOLD)),
            Span::styled("asking read-only overwatch…", dim),
        ]));
    } else if let Some(ans) = &h.ask_answer {
        let mut head_spans = vec![
            Span::styled(
                format!(" FLEET ANSWER ({}) ", ans.profile),
                fg(app, t.accent).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("Q: {}", fit(&ans.question, w.saturating_sub(36))), dim),
            Span::styled("  [Esc dismiss]", dim),
        ];
        banner.push(Line::from(std::mem::take(&mut head_spans)));
        for l in wrap_text(&ans.answer, w.saturating_sub(4)).into_iter().take(4) {
            banner.push(Line::raw(format!("  {l}")));
        }
        if !ans.cited_sessions.is_empty() {
            banner.push(Line::styled(
                format!("  cited: {}", ans.cited_sessions.join(", ")),
                fg(app, t.accent),
            ));
        }
    } else if h.standup_open {
        let st = h.standup.as_ref().or_else(|| h.view.as_ref().and_then(|v| v.standup.as_ref()));
        if h.standup_loading {
            banner.push(Line::from(vec![
                Span::styled(" STANDUP ", fg(app, t.accent).add_modifier(Modifier::BOLD)),
                Span::styled("generating executive standup…", dim),
            ]));
        } else if let Some(st) = st {
            banner.push(Line::from(vec![
                Span::styled(
                    format!(" STANDUP ({}) ", st.profile),
                    fg(app, t.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(fit(&st.headline, w.saturating_sub(34)), bold),
                Span::styled("  [W refresh · Esc hide]", dim),
            ]));
            for b in st.bullets.iter().take(4) {
                banner.push(Line::raw(format!("  • {}", fit(b, w.saturating_sub(5)))));
            }
            if !st.triage_order.is_empty() {
                banner.push(Line::styled(
                    format!(
                        "  triage: {}",
                        fit(&st.triage_order.join(" → "), w.saturating_sub(12))
                    ),
                    fg(app, t.accent),
                ));
            }
        }
    }
    if !banner.is_empty() && body.height > (banner.len() as u16 + 3) {
        let bh = banner.len() as u16;
        f.render_widget(Paragraph::new(banner), Rect { height: bh, ..body });
        body.y += bh + 1;
        body.height = body.height.saturating_sub(bh + 1);
    }
    let Some(v) = &h.view else {
        let text = h.error.clone().unwrap_or_else(|| "looking…".into());
        f.render_widget(Paragraph::new(Line::styled(format!("  {text}"), dim)), body);
        return;
    };
    if v.rows.is_empty() && v.missions.is_empty() {
        let lines = vec![
            Line::styled("  No projects yet.", bold),
            Line::styled(
                "  a  add a repository (or run `ptyro` inside one: it is added by itself)",
                dim,
            ),
        ];
        f.render_widget(Paragraph::new(lines), body);
        return;
    }

    if !h.missions_mode() {
        draw_list(app, f, body, h, v, now);
        return;
    }

    let selected = h.selected_mission();
    if body.width >= WIDE_SPLIT
        && let Some(card) = selected
    {
        let left_w =
            ((body.width as usize * 46) / 100).max(40).min(body.width as usize - 42) as u16;
        let left_rect = Rect { width: left_w, ..body };
        let sep_rect = Rect { x: body.x + left_w, width: 1, ..body };
        let right_rect =
            Rect { x: body.x + left_w + 1, width: body.width.saturating_sub(left_w + 1), ..body };
        draw_list(app, f, left_rect, h, v, now);
        let sep_lines: Vec<Line<'static>> =
            (0..sep_rect.height).map(|_| Line::styled("│", fg(app, t.border))).collect();
        f.render_widget(Paragraph::new(sep_lines), sep_rect);
        draw_dossier(app, f, right_rect, h, card, now, false);
    } else if body.width < WIDE_SPLIT
        && h.narrow_dossier
        && let Some(card) = selected
    {
        draw_dossier(app, f, body, h, card, now, true);
    } else {
        draw_list(app, f, body, h, v, now);
    }
}

/// Render the scrollable list (Mission Cards + Quiet rows in Missions mode, or Project rows in
/// classic mode) into `body`.
fn draw_list(app: &App, f: &mut Frame<'_>, body: Rect, h: &HomeScreen, v: &HomeView, now: u64) {
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let w = body.width as usize;
    let lines = h.lines();
    let cur = h.current();
    let name_w = v.rows.iter().map(|r| r.name.width()).max().unwrap_or(0).min(w / 4).max(4);
    let weeks = v.rows.iter().any(|r| !r.week.is_empty());
    let sel_style = |on: bool| {
        if on { Style::new().bg(app.depth.fit(t.selection_bg)) } else { Style::new() }
    };

    // A thing's line: the verb, what was said, and at the right where and since when.
    let thing_spans = |lead: Vec<Span<'static>>, th: &Thing, more: usize, on: bool| {
        let st = sel_style(on);
        let mut tail: Vec<String> = Vec::new();
        tail.extend(th.place().map(str::to_owned));
        tail.extend(th.left.clone());
        if more > 0 {
            tail.push(format!("+{more}"));
        }
        if th.at_ms > 0 {
            tail.push(dur(now.saturating_sub(th.at_ms)));
        }
        let tail = tail.join(" · ");
        let lead_w: usize = lead.iter().map(|s| s.content.width()).sum();
        let verb = pad(th.next.verb(), 9);
        let room = w.saturating_sub(lead_w + verb.width() + 2 + tail.width() + 3);
        let text = match (th.next, th.text.is_empty()) {
            (Next::Nothing, _) => "nothing open".to_owned(),
            (_, true) => String::new(),
            _ => th.text.clone(),
        };
        let text = fit(&text, room);
        let gap = w.saturating_sub(lead_w + verb.width() + 2 + text.width() + tail.width() + 1);
        let quiet = th.next.section() == Section::Quiet;
        let mut spans = lead;
        spans.push(Span::styled(verb, verb_style_of(app, th.next).patch(st)));
        spans.push(Span::styled("  ", st));
        spans.push(Span::styled(text, if quiet { dim.patch(st) } else { st }));
        spans.push(Span::styled(" ".repeat(gap), st));
        spans.push(Span::styled(tail, dim.patch(st)));
        spans.push(Span::styled(" ", st));
        Line::from(spans)
    };

    let mut drawn: Vec<(Line<'static>, Option<Sel>)> = Vec::new();
    for l in &lines {
        let sel = h.sel_of(l);
        let on = sel.is_some() && sel == cur;
        let st = sel_style(on);
        match l {
            L::Mission(i) => {
                let Some(card) = v.missions.get(*i) else { continue };
                for line in mission_card_lines(app, card, w, now, on, st) {
                    drawn.push((line, sel.clone()));
                }
            }
            L::Blank => drawn.push((Line::raw(""), None)),
            L::Head(s, n) => {
                let style = match s {
                    Section::Needs => fg(app, t.blocked).add_modifier(Modifier::BOLD),
                    Section::Hanging => fg(app, t.idle).add_modifier(Modifier::BOLD),
                    Section::Working => fg(app, t.working).add_modifier(Modifier::BOLD),
                    Section::Quiet => dim.add_modifier(Modifier::BOLD),
                };
                drawn.push((
                    Line::from(vec![
                        Span::styled(format!(" {}", s.title()), style),
                        Span::styled(format!("  {n}"), dim),
                    ]),
                    None,
                ));
            }
            L::Row(i) => {
                let Some(r) = v.rows.get(*i) else { continue };
                let open = h.open.as_deref() == Some(r.key.as_str());
                let mark = match (on, open) {
                    (_, true) => " ▾ ",
                    (true, false) => " ▸ ",
                    _ => "   ",
                };
                let name = match &r.machine {
                    Some(m) => format!("{m}:{}", r.name),
                    None => r.name.clone(),
                };
                let mut lead = vec![
                    Span::styled(mark, fg(app, t.accent).patch(st)),
                    Span::styled(
                        pad(&fit(&name, name_w), name_w),
                        if r.section == Section::Quiet { dim.patch(st) } else { bold.patch(st) },
                    ),
                    Span::styled("  ", st),
                ];
                if weeks && !h.missions_mode() {
                    lead.push(Span::styled(pad(&home::spark(&r.week), 7), dim.patch(st)));
                    lead.push(Span::styled("  ", st));
                }
                drawn
                    .push((thing_spans(lead, r.next(), r.things.len().saturating_sub(1), on), sel));
            }
            L::Thing(i, n) => {
                let Some(th) = v.rows.get(*i).and_then(|r| r.things.get(*n)) else { continue };
                let lead = vec![Span::styled(
                    " ".repeat(name_w + 5 + if weeks && !h.missions_mode() { 9 } else { 0 }),
                    st,
                )];
                drawn.push((thing_spans(lead, th, 0, on), sel));
            }
            L::Left(_, reply) => {
                let l = v.trail.as_ref().and_then(|t| t.left_off.as_ref());
                let (who, said) = match (reply, l) {
                    (false, Some(l)) => ("you".to_owned(), l.you.clone().unwrap_or_default()),
                    (true, Some(l)) => (
                        l.agent.clone().unwrap_or_else(|| "agent".into()),
                        l.reply.clone().unwrap_or_default(),
                    ),
                    _ => (String::new(), String::new()),
                };
                let label =
                    if *reply && l.is_some_and(|l| l.you.is_some()) { "" } else { "left off" };
                let lead = format!("      {}  {who}: ", pad(label, 9));
                let room = w.saturating_sub(lead.width() + 1);
                drawn.push((
                    Line::from(vec![
                        Span::styled(lead, dim.patch(st)),
                        Span::styled(pad(&fit(&said, room), room + 1), st),
                    ]),
                    sel,
                ));
            }
            L::Day(d) => drawn.push((
                Line::styled(format!("      {d}"), dim.add_modifier(Modifier::ITALIC)),
                None,
            )),
            L::Entry(_, e) => {
                let Some(e) = v.trail.as_ref().and_then(|t| t.entries.get(*e)) else { continue };
                let lead = format!("        {}  ", pad(&e.kind, 7));
                let detail =
                    if e.detail.is_empty() { String::new() } else { format!("  {}", e.detail) };
                let room = w.saturating_sub(lead.width() + detail.width() + 1);
                let title = fit(&e.title, room);
                let gap = w.saturating_sub(lead.width() + title.width() + detail.width());
                drawn.push((
                    Line::from(vec![
                        Span::styled(lead, dim.patch(st)),
                        Span::styled(title, st),
                        Span::styled(format!("{detail}{}", " ".repeat(gap)), dim.patch(st)),
                    ]),
                    sel,
                ));
            }
            L::Hot(_) => {
                let hot: Vec<String> = v
                    .trail
                    .iter()
                    .flat_map(|t| &t.hot)
                    .map(|x| format!("{} ×{}", x.path, x.count))
                    .collect();
                drawn.push((
                    Line::styled(
                        fit(&format!("      hot files  {}", hot.join(" · ")), w.saturating_sub(1)),
                        dim,
                    ),
                    None,
                ));
            }
            L::Note(n) => drawn
                .push((Line::styled(fit(&format!("      {n}"), w.saturating_sub(1)), dim), None)),
            L::More(_, n) => drawn.push((
                Line::styled(pad(&format!("   … {n} more (⏎ shows them)"), w), dim.patch(st)),
                sel,
            )),
        }
    }

    // Keep the entire selected item (all 2–3 lines of a Mission Card) in view.
    let rows = body.height as usize;
    let sel_start = drawn.iter().position(|(_, s)| s.is_some() && *s == cur).unwrap_or(0);
    let sel_end = drawn.iter().rposition(|(_, s)| s.is_some() && *s == cur).unwrap_or(sel_start);
    let mut skip = h.scroll.get().min(drawn.len().saturating_sub(rows));
    if sel_start < skip + 1 {
        skip = sel_start.saturating_sub(1);
    } else if sel_end + 2 > skip + rows {
        skip = (sel_end + 2).saturating_sub(rows);
    }
    h.scroll.set(skip);
    let mut hits = h.drawn.borrow_mut();
    let shown: Vec<Line<'static>> = drawn
        .into_iter()
        .enumerate()
        .skip(skip)
        .take(rows)
        .map(|(i, (line, sel))| {
            if let Some(s) = sel {
                hits.push((body.y + (i - skip) as u16, s));
            }
            line
        })
        .collect();
    f.render_widget(Paragraph::new(shown), body);
}

/// Render 2–3 compact lines for a Mission Card in the left list.
fn mission_card_lines(
    app: &App,
    card: &MissionCard,
    w: usize,
    now: u64,
    on: bool,
    st: Style,
) -> Vec<Line<'static>> {
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let mut out = Vec::with_capacity(3);

    // Line 1: mark + verb + project/ws/wt(branch) ... agent/model/ctx% · diffstat · age
    let mark = if on { " ▸ " } else { "   " };
    let verb = card.verb.clone();
    let place = card_place(card);
    let meta = card_meta(card, now);
    let lead_w = mark.width() + verb.width() + 1;
    let meta_budget = if meta.is_empty() { 0 } else { meta.width().min(w / 2) };
    let meta_s = if meta_budget > 0 { fit(&meta, meta_budget) } else { String::new() };
    let place_room =
        w.saturating_sub(lead_w + meta_s.width() + if meta_s.is_empty() { 1 } else { 3 });
    let place_s = fit(&place, place_room);
    let gap1 = w.saturating_sub(lead_w + place_s.width() + meta_s.width() + 1);
    let mut l1 = vec![
        Span::styled(mark, fg(app, t.accent).patch(st)),
        Span::styled(verb, verb_style_of(app, card.next).patch(st)),
        Span::styled(" ", st),
        Span::styled(place_s, bold.patch(st)),
        Span::styled(" ".repeat(gap1), st),
    ];
    if !meta_s.is_empty() {
        l1.push(Span::styled(meta_s, dim.patch(st)));
    }
    l1.push(Span::styled(" ", st));
    out.push(Line::from(l1));

    // Line 2: goal / summary (or question when blocked) + step_bar + subagent pill + flags
    let indent = "   ";
    let main_text = if matches!(card.next, Next::Answer | Next::Failed) && !card.text.is_empty() {
        card.text.as_str()
    } else if !card.goal.is_empty() {
        card.goal.as_str()
    } else {
        card.summary.as_str()
    };
    let mut badge_spans: Vec<(String, Style)> = Vec::new();
    if !card.steps.is_empty() {
        badge_spans.push((step_bar(&card.steps, 6), fg(app, t.accent)));
    }
    if let Some(pill) = subagent_pill(card) {
        let style = if card.subagents.iter().any(|c| c.running) {
            fg(app, t.working)
        } else {
            fg(app, t.done)
        };
        badge_spans.push((pill, style));
    }
    for fl in &card.flags {
        let style = match fl {
            MissionFlag::Collision { .. } | MissionFlag::RiskyCmd { .. } => {
                fg(app, t.error).add_modifier(Modifier::BOLD)
            }
            MissionFlag::Spinning { .. }
            | MissionFlag::GoalDrifted
            | MissionFlag::QuotaHigh { .. } => fg(app, t.working).add_modifier(Modifier::BOLD),
        };
        badge_spans.push((short_flag(fl), style));
    }

    let badges_w: usize = if badge_spans.is_empty() {
        0
    } else {
        badge_spans.iter().map(|(s, _)| s.width()).sum::<usize>()
            + 2 * badge_spans.len().saturating_sub(1)
            + 2
    };
    let max_badges = w.saturating_sub(indent.width() + 14);
    let show_badges = !badge_spans.is_empty() && badges_w <= max_badges;
    let text_room = if show_badges {
        w.saturating_sub(indent.width() + badges_w + 1)
    } else {
        w.saturating_sub(indent.width() + 1)
    };
    let fitted_main = fit(main_text, text_room);
    let mut used2 = indent.width() + fitted_main.width();
    let mut l2 = vec![Span::styled(indent, st), Span::styled(fitted_main, st)];
    if show_badges {
        let gap2 = w.saturating_sub(used2 + badges_w + 1);
        l2.push(Span::styled(" ".repeat(gap2 + 2), st));
        used2 += gap2 + 2;
        for (idx, (txt, style)) in badge_spans.iter().enumerate() {
            if idx > 0 {
                l2.push(Span::styled("  ", st));
                used2 += 2;
            }
            used2 += txt.width();
            l2.push(Span::styled(txt.clone(), style.patch(st)));
        }
    }
    let pad2 = w.saturating_sub(used2);
    if pad2 > 0 {
        l2.push(Span::styled(" ".repeat(pad2), st));
    }
    out.push(Line::from(l2));

    // Line 3 (optional): since_seen delta, brief_refreshing, or overflow badges if Line 2 was tight.
    let mut line3_parts: Vec<(String, Style)> = Vec::new();
    if !show_badges && !badge_spans.is_empty() {
        line3_parts.extend(badge_spans);
    }
    if let Some(ss) = card.since_seen.as_ref().and_then(since_seen_text) {
        line3_parts.push((format!("{ss} since you looked"), dim));
    }
    if card.brief_refreshing {
        line3_parts.push(("brief refreshing…".into(), fg(app, t.accent)));
    }
    if !line3_parts.is_empty() {
        let mut l3 = vec![Span::styled(indent, st)];
        let mut used3 = indent.width();
        for (idx, (txt, style)) in line3_parts.into_iter().enumerate() {
            let sep = if idx > 0 { " · " } else { "" };
            let avail = w.saturating_sub(used3 + sep.width() + 1);
            if avail == 0 {
                break;
            }
            if !sep.is_empty() {
                l3.push(Span::styled(sep, dim.patch(st)));
                used3 += sep.width();
            }
            let piece = fit(&txt, avail);
            used3 += piece.width();
            l3.push(Span::styled(piece, style.patch(st)));
        }
        let pad3 = w.saturating_sub(used3);
        if pad3 > 0 {
            l3.push(Span::styled(" ".repeat(pad3), st));
        }
        out.push(Line::from(l3));
    }

    out
}

/// Render the live Mission Dossier for `card` into `rect` (right split on wide terminals, or
/// full-width on narrow terminals when unfolded).
fn draw_dossier(
    app: &App,
    f: &mut Frame<'_>,
    rect: Rect,
    h: &HomeScreen,
    card: &MissionCard,
    now: u64,
    narrow: bool,
) {
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let accent = fg(app, t.accent).add_modifier(Modifier::BOLD);
    let w = rect.width as usize;
    let inner_w = w.saturating_sub(2);
    if inner_w == 0 || rect.height == 0 {
        return;
    }

    let mut lines: Vec<Line<'static>> = Vec::new();

    // ── Identity header ──
    let name = card
        .session_name
        .as_deref()
        .or(card.worktree_name.as_deref())
        .unwrap_or(&card.project_name);
    let mut title_spans = vec![
        Span::raw(" "),
        Span::styled(format!("[{}]", card.verb), verb_style_of(app, card.next)),
        Span::raw(" "),
        Span::styled(fit(name, inner_w.saturating_sub(card.verb.width() + 8)), bold),
    ];
    if card.private {
        title_spans.push(Span::styled(" [private]", dim));
    }
    if card.held {
        title_spans.push(Span::styled(" [held]", fg(app, t.idle)));
    }
    if narrow {
        title_spans.push(Span::styled("  ←/h back", dim));
    }
    lines.push(Line::from(title_spans));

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
    if let Some(m) = &card.machine {
        loc.push(format!("machine: {m}"));
    }
    loc.push(format!("profile: {}", card.profile));
    for wrapped in wrap_text(&loc.join(" · "), inner_w) {
        lines.push(Line::styled(format!(" {wrapped}"), dim));
    }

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
        run.push(format!("ctx {ctx}%"));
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
        lines.push(Line::styled(format!(" {}", fit(&run.join(" · "), inner_w)), dim));
    }

    // ── Flags ──
    for fl in &card.flags {
        let style = match fl {
            MissionFlag::Collision { .. } | MissionFlag::RiskyCmd { .. } => {
                fg(app, t.error).add_modifier(Modifier::BOLD)
            }
            MissionFlag::Spinning { .. }
            | MissionFlag::GoalDrifted
            | MissionFlag::QuotaHigh { .. } => fg(app, t.working).add_modifier(Modifier::BOLD),
        };
        lines.push(Line::styled(format!(" {}", fit(&flag_label(fl), inner_w)), style));
        if let MissionFlag::Collision { files, .. } = fl
            && !files.is_empty()
        {
            let sample: Vec<&str> = files.iter().take(3).map(String::as_str).collect();
            lines.push(Line::styled(
                format!("   {}", fit(&sample.join(", "), inner_w.saturating_sub(2))),
                dim,
            ));
        }
    }

    // ── GOAL ──
    lines.push(Line::raw(""));
    lines.push(Line::styled(" GOAL", accent));
    let goal_lines = wrap_text(&card.goal, inner_w.saturating_sub(1));
    if goal_lines.is_empty() {
        lines.push(Line::styled("  (no goal recorded yet)", dim));
    } else {
        for gl in goal_lines {
            lines.push(Line::raw(format!("  {gl}")));
        }
    }

    // ── WHERE IT STANDS ──
    lines.push(Line::raw(""));
    let freshness = if card.brief_refreshing {
        "  (refreshing…)".to_owned()
    } else if let Some(at) = card.brief_at_ms {
        let src = match card.brief_source {
            BriefSource::Summarizer => "brief ",
            BriefSource::Native => "live ",
            BriefSource::Raw => "",
        };
        format!("  ({src}updated {} ago)", dur(now.saturating_sub(at)))
    } else {
        String::new()
    };
    lines.push(Line::from(vec![
        Span::styled(" WHERE IT STANDS", accent),
        Span::styled(freshness, dim),
    ]));
    for sl in wrap_text(&card.summary, inner_w.saturating_sub(1)) {
        lines.push(Line::raw(format!("  {sl}")));
    }
    if matches!(card.next, Next::Answer | Next::Failed)
        && !card.text.is_empty()
        && card.text != card.summary
    {
        let st = verb_style_of(app, card.next);
        for ql in wrap_text(&card.text, inner_w.saturating_sub(1)) {
            lines.push(Line::styled(format!("  {ql}"), st));
        }
    }

    // ── SINCE YOU LOOKED ──
    if let Some(ss_text) = card.since_seen.as_ref().and_then(since_seen_text) {
        lines.push(Line::raw(""));
        lines.push(Line::styled(" SINCE YOU LOOKED", accent));
        lines.push(Line::styled(
            format!("  {}", fit(&ss_text, inner_w.saturating_sub(1))),
            fg(app, t.idle),
        ));
    }

    // ── STEPS ──
    if !card.steps.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled(" STEPS  ", accent),
            Span::styled(step_bar(&card.steps, 8), fg(app, t.accent)),
        ]));
        for st in &card.steps {
            let (sym_style, txt_style) = match st.status {
                StepStatus::Done => (fg(app, t.done), dim),
                StepStatus::InProgress => (fg(app, t.working).add_modifier(Modifier::BOLD), bold),
                StepStatus::Failed => {
                    (fg(app, t.error).add_modifier(Modifier::BOLD), fg(app, t.error))
                }
                StepStatus::Pending | StepStatus::Skipped => (dim, dim),
            };
            lines.push(Line::from(vec![
                Span::raw("  "),
                Span::styled(st.status.symbol(), sym_style),
                Span::raw(" "),
                Span::styled(fit(&st.title, inner_w.saturating_sub(4)), txt_style),
            ]));
        }
    }

    // ── NEXT STEPS ──
    if !card.next_steps.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(" NEXT STEPS", accent));
        for ns in &card.next_steps {
            let wrapped = wrap_text(ns, inner_w.saturating_sub(3));
            for (i, line) in wrapped.into_iter().enumerate() {
                let prefix = if i == 0 { "  • " } else { "    " };
                lines.push(Line::raw(format!("{prefix}{line}")));
            }
        }
    }

    // ── SUBAGENTS ──
    if !card.subagents.is_empty() {
        lines.push(Line::raw(""));
        lines.push(Line::styled(format!(" SUBAGENTS ({})", card.subagents.len()), accent));
        for c in &card.subagents {
            let (mark, mstyle) =
                if c.running { ("●", fg(app, t.working)) } else { ("✓", fg(app, t.done)) };
            let mut spans = vec![
                Span::raw("  "),
                Span::styled(mark, mstyle),
                Span::raw(" "),
                Span::styled(c.id.clone(), bold),
            ];
            let mut used = 4 + c.id.width();
            if let Some(kind) = &c.kind {
                let s = format!(" ({kind})");
                used += s.width();
                spans.push(Span::styled(s, dim));
            }
            if c.running
                && let Some(act) = c.current_activity.as_deref().filter(|s| !s.is_empty())
            {
                let room = inner_w.saturating_sub(used + 3);
                if room > 4 {
                    let s = format!(" [{}]", fit(act, room));
                    used += s.width();
                    spans.push(Span::styled(s, fg(app, t.accent)));
                }
            }
            if let Some(started) = c.started_ms {
                let elapsed = if c.running {
                    now.saturating_sub(started)
                } else {
                    c.ended_ms.unwrap_or(now).saturating_sub(started)
                };
                let s = format!(" {}", dur(elapsed));
                used += s.width();
                spans.push(Span::styled(s, dim));
            }
            if let Some(sum) = c.summary.as_deref().filter(|s| !s.is_empty()) {
                let room = inner_w.saturating_sub(used + 3);
                if room > 4 {
                    spans.push(Span::styled(format!(" — {}", fit(sum, room)), dim));
                }
            }
            lines.push(Line::from(spans));
        }
    }

    // ── MODIFIED FILES ──
    if !card.modified_files.is_empty() {
        lines.push(Line::raw(""));
        lines
            .push(Line::styled(format!(" MODIFIED FILES ({})", card.modified_files.len()), accent));
        for file in &card.modified_files {
            lines.push(Line::styled(format!("  {}", fit(file, inner_w.saturating_sub(1))), dim));
        }
    }

    // ── SECOND OPINION (Wave 2) ──
    let opinion = card
        .second_opinion
        .as_ref()
        .or_else(|| card.session_id.as_deref().and_then(|sid| h.opinions.get(sid)));
    let op_loading = card.session_id.as_deref().is_some()
        && h.opinion_loading.as_deref() == card.session_id.as_deref();
    if op_loading {
        lines.push(Line::raw(""));
        lines.push(Line::styled(" SECOND OPINION  (requesting cross-vendor review…)", accent));
    } else if let Some(op) = opinion {
        lines.push(Line::raw(""));
        let (v_lbl, v_style) = match op.verdict {
            OpinionVerdict::Ready => ("✓ ready", fg(app, t.done).add_modifier(Modifier::BOLD)),
            OpinionVerdict::Caution => {
                ("⚠ caution", fg(app, t.working).add_modifier(Modifier::BOLD))
            }
            OpinionVerdict::Issues => ("✗ issues", fg(app, t.error).add_modifier(Modifier::BOLD)),
        };
        let model = op
            .reviewer_model
            .as_deref()
            .map(|m| format!(" {}", model_label(m)))
            .unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled(" SECOND OPINION  ", accent),
            Span::styled(v_lbl, v_style),
            Span::styled(format!("  ({}{model})", op.reviewer_agent), dim),
        ]));
        for b in &op.bullets {
            for (i, line) in wrap_text(b, inner_w.saturating_sub(3)).into_iter().enumerate() {
                let prefix = if i == 0 { "  • " } else { "    " };
                lines.push(Line::raw(format!("{prefix}{line}")));
            }
        }
    }

    // ── ACTIVITY X-RAY ──
    lines.push(Line::raw(""));
    let mut xray_head = vec![Span::styled(" ACTIVITY X-RAY  ", accent)];
    for (idx, flt) in ActivityFilter::ALL.iter().enumerate() {
        if idx > 0 {
            xray_head.push(Span::raw(" "));
        }
        let name = match flt {
            ActivityFilter::All => "All",
            ActivityFilter::Commands => "Commands",
            ActivityFilter::Files => "Files",
            ActivityFilter::Attention => "Attention",
        };
        if *flt == h.activity_filter {
            xray_head.push(Span::styled(
                format!("[{name}]"),
                fg(app, t.accent).add_modifier(Modifier::BOLD),
            ));
        } else {
            xray_head.push(Span::styled(name, dim));
        }
    }
    lines.push(Line::from(xray_head));

    if card.session_id.is_none() {
        lines.push(Line::styled("  (worktree card — no live session transcript)", dim));
    } else if let Some(xray) =
        h.activity.as_ref().filter(|a| Some(a.session.as_str()) == card.session_id.as_deref())
    {
        let mut counts = format!(
            "cmds:{} edits:{} reads:{} fail:{} risky:{}",
            xray.counts.commands,
            xray.counts.edits,
            xray.counts.reads,
            xray.counts.failures,
            xray.counts.risky
        );
        if xray.counts.subagent_steps > 0 {
            counts.push_str(&format!(" sub:{}", xray.counts.subagent_steps));
        }
        lines.push(Line::styled(format!("  {}", fit(&counts, inner_w.saturating_sub(1))), dim));
        if !xray.available {
            let reason = xray.reason.as_deref().unwrap_or("transcript unavailable");
            lines.push(Line::styled(format!("  ({reason})"), dim));
        } else if xray.entries.is_empty() {
            lines.push(Line::styled("  (no matching activity)", dim));
        } else {
            for e in &xray.entries {
                let (mark, mstyle) = if e.failed {
                    ("✗", fg(app, t.error).add_modifier(Modifier::BOLD))
                } else if e.risky {
                    ("⚠", fg(app, t.working).add_modifier(Modifier::BOLD))
                } else {
                    ("·", dim)
                };
                let tool = pad(&fit(&e.tool, 10), 10);
                let mut spans = vec![
                    Span::raw("  "),
                    Span::styled(mark, mstyle),
                    Span::raw(" "),
                    Span::styled(tool, dim),
                    Span::raw(" "),
                ];
                let mut used = 15;
                if let Some(sub) = e.subagent.as_deref().filter(|s| !s.is_empty()) {
                    let badge = format!("[sub:{sub}] ");
                    used += badge.width();
                    spans.push(Span::styled(badge, fg(app, t.accent)));
                }
                let room = inner_w.saturating_sub(used);
                let title_style = if e.failed {
                    fg(app, t.error)
                } else if e.risky {
                    fg(app, t.working)
                } else {
                    Style::new()
                };
                spans.push(Span::styled(fit(&e.title, room), title_style));
                lines.push(Line::from(spans));
                if e.failed
                    && let Some(tail) = &e.output_tail
                {
                    let cleaned = home::clean(tail, inner_w.saturating_sub(6));
                    if !cleaned.is_empty() {
                        lines.push(Line::styled(format!("      {cleaned}"), fg(app, t.error)));
                    }
                }
            }
        }
    } else {
        lines.push(Line::styled("  loading activity…", dim));
    }

    let max_skip = lines.len().saturating_sub(rect.height as usize);
    let skip = h.dossier_scroll.min(max_skip);
    let shown: Vec<Line<'static>> =
        lines.into_iter().skip(skip).take(rect.height as usize).collect();
    f.render_widget(Paragraph::new(shown), rect);
}

#[cfg(test)]
mod tests;
