use ptyro_client::ConnectOptions;
use ptyro_core::config::Config;
use ptyro_core::home::{Inputs, Last, LeftOff, Tail, Trail, TrailEntry, build};
use ptyro_core::model::ProjectInfo;
use ptyro_core::paths::Paths;

use super::*;
use crate::Options;
use crate::app::AppMsg;

const DAY: u64 = 86_400_000;

struct T {
    app: App,
    _home: tempfile::TempDir,
}

fn with(opts: Options, config: Config) -> T {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| dir.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let area = Rect::new(0, 0, 120, 30);
    T { app: App::new(opts, connect, paths, config, false, area), _home: home }
}

fn t() -> T {
    with(Options::default(), Config::default())
}

fn screen(app: &App) -> String {
    let (w, h) = (app.area.width, app.area.height);
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    t.draw(|f| crate::ui::draw(app, f)).unwrap();
    let buf = t.backend().buffer();
    buf.content.chunks(buf.area.width as usize).fold(String::new(), |mut s, row| {
        s.extend(row.iter().map(|c| c.symbol()));
        s.push('\n');
        s
    })
}

/// The requests for home's view the TUI made since the last call (not connected: each comes
/// back as an error).
fn asked(app: &mut App) -> usize {
    let mut n = 0;
    while let Ok(m) = app.rx.try_recv() {
        if matches!(m, AppMsg::Reply(Pending::HomeView, _)) {
            n += 1;
        }
    }
    n
}

fn key(app: &mut App, code: KeyCode) {
    app.over_key(KeyEvent::new(code, Mods::NONE));
}

fn ch(app: &mut App, c: char) {
    key(app, KeyCode::Char { c });
}

fn project(id: &str) -> ProjectInfo {
    ProjectInfo {
        id: id.into(),
        machine: None,
        slug: id.into(),
        root: format!("/src/{id}").into(),
        default_branch: None,
        remote_url: None,
        pin: None,
        created_ms: 0,
        last_used_ms: Some(now_ms() - DAY),
        moved_to: None,
    }
}

/// `blog` was left on a question, `dots` on a prompt nobody answered; `infra` is quiet.
fn view(asked_ago: u64) -> HomeView {
    let now = now_ms();
    let tail = |project: &str, last: Last, reply: &str, ago: u64| Tail {
        project: project.into(),
        addr: Some(format!("k:{project}")),
        at_ms: now - ago,
        you: Some("tighten the intro".into()),
        reply: Some(reply.into()),
        last: Some(last),
        asks: ptyro_core::home::question(reply),
        ..Tail::default()
    };
    build(&Inputs {
        now_ms: now,
        projects: vec![project("blog"), project("dots"), project("infra")],
        tails: vec![
            tail("blog", Last::Reply, "Done. Publish as draft, or wait for the images?", asked_ago),
            tail("dots", Last::You, "", 2 * DAY),
        ],
        memory: Memory::On,
        ..Inputs::default()
    })
}

fn show(app: &mut App, v: HomeView) {
    app.home_got(Ok(Reply::Home { home: Box::new(v) }));
}

fn selected(app: &App) -> Option<Sel> {
    app.home_screen().and_then(HomeScreen::current)
}

#[test]
fn home_is_a_panel_of_rows_by_section_with_the_next_thing_on_each() {
    let mut t = t();
    t.app.toggle_home();
    assert_eq!(asked(&mut t.app), 1, "asked for as it opens");
    assert!(screen(&t.app).contains("Home"), "{}", screen(&t.app));
    show(&mut t.app, view(DAY));
    let s = screen(&t.app);
    assert!(s.contains("2 left hanging"), "{s}");
    let at = |what: &str| s.find(what).unwrap_or_else(|| panic!("no {what:?} in\n{s}"));
    assert!(at("LEFT HANGING") < at("blog") && at("blog") < at("dots") && at("dots") < at("QUIET"));
    assert!(s.contains("it asked   Publish as draft, or wait for the images?"), "{s}");
    assert!(s.contains("cut off    you: tighten the intro (no reply)"), "{s}");
    assert!(s.contains("nothing open"), "{s}");
    // The keys it has are said, and `x` only where it applies.
    assert!(s.contains("⏎ go · → unfold") && s.contains("x put away"), "{s}");
    assert_eq!(selected(&t.app), Some(Sel::Row("blog".into())));
    // `H` again closes it.
    t.app.toggle_home();
    assert!(t.app.over.is_none());
}

#[test]
fn the_cursor_stays_on_its_row_when_the_rows_move() {
    let mut t = t();
    t.app.toggle_home();
    show(&mut t.app, view(DAY));
    ch(&mut t.app, 'j');
    assert_eq!(selected(&t.app), Some(Sel::Row("dots".into())));
    // `blog`'s question is now too old to be hanging: it falls to the quiet ones. The cursor
    // is still on `dots`, which is now the first row.
    show(&mut t.app, view(45 * DAY));
    let s = screen(&t.app);
    assert!(s.find("dots").unwrap() < s.find("blog").unwrap(), "{s}");
    assert_eq!(selected(&t.app), Some(Sel::Row("dots".into())));
    ch(&mut t.app, 'j');
    assert_eq!(selected(&t.app), Some(Sel::Row("blog".into())));
    ch(&mut t.app, 'G');
    assert_eq!(selected(&t.app), Some(Sel::Row("infra".into())));
}

#[test]
fn a_row_unfolds_into_its_trail_and_folds_again() {
    let mut t = t();
    t.app.toggle_home();
    show(&mut t.app, view(DAY));
    asked(&mut t.app);
    key(&mut t.app, KeyCode::Right);
    assert_eq!(asked(&mut t.app), 1, "its trail is asked for");
    assert_eq!(t.app.home_screen().unwrap().open.as_deref(), Some("blog"));
    let mut v = view(DAY);
    v.trail = Some(Trail {
        key: "blog".into(),
        left_off: Some(LeftOff {
            you: Some("tighten the intro".into()),
            reply: Some("Done. Publish as draft, or wait for the images?".into()),
            agent: Some("claude".into()),
            at_ms: now_ms() - DAY,
            addr: Some("k:blog".into()),
            session: None,
        }),
        entries: vec![TrailEntry {
            kind: "session".into(),
            title: "worktrees post".into(),
            detail: "claude · 14 turns · 6 files".into(),
            at_ms: now_ms() - DAY,
            addr: "k:blog".into(),
            session: None,
        }],
        hot: vec![ptyro_core::home::Hot { path: "content/worktrees.md".into(), count: 9 }],
    });
    show(&mut t.app, v);
    let s = screen(&t.app);
    assert!(s.contains("left off   you: tighten the intro"), "{s}");
    assert!(s.contains("claude: Done. Publish as draft"), "{s}");
    assert!(
        s.contains("session  worktrees post") && s.contains("claude · 14 turns · 6 files"),
        "{s}"
    );
    assert!(s.contains("hot files  content/worktrees.md ×9"), "{s}");
    // Down goes through the trail's lines, each once (the two "left off" lines are one stop).
    ch(&mut t.app, 'j');
    assert_eq!(selected(&t.app), Some(Sel::Left("blog".into())));
    ch(&mut t.app, 'j');
    assert_eq!(selected(&t.app), Some(Sel::Entry("k:blog".into())));
    ch(&mut t.app, 'j');
    assert_eq!(selected(&t.app), Some(Sel::Row("dots".into())));
    // ← folds whatever is unfolded, and the cursor is on its row.
    key(&mut t.app, KeyCode::Left);
    assert_eq!(t.app.home_screen().unwrap().open, None);
    assert_eq!(selected(&t.app), Some(Sel::Row("blog".into())));
    assert!(!screen(&t.app).contains("hot files"));
}

#[test]
fn only_what_was_left_hanging_is_put_away() {
    let mut t = t();
    t.app.toggle_home();
    show(&mut t.app, view(DAY));
    asked(&mut t.app);
    ch(&mut t.app, 'x');
    assert_eq!(asked(&mut t.app), 1, "the daemon is asked to put it away");
    ch(&mut t.app, 'G');
    ch(&mut t.app, 'x');
    assert_eq!(asked(&mut t.app), 0, "a quiet row has nothing to put away");
    assert!(t.app.toast.as_ref().is_some_and(|t| t.text.contains("can't be put away")));
    // Esc closes the panel.
    key(&mut t.app, KeyCode::Esc);
    assert!(t.app.over.is_none());
}

/// The requests a start made for home's first view.
fn started(app: &mut App) -> usize {
    let mut n = 0;
    while let Ok(m) = app.rx.try_recv() {
        if matches!(m, AppMsg::Reply(Pending::HomeStart, _)) {
            n += 1;
        }
    }
    n
}

#[test]
fn a_bare_ptyro_opens_on_home_when_there_is_something_to_show() {
    let mut t = with(Options { home: true, ..Options::default() }, Config::default());
    t.app.home_at_start();
    assert_eq!(started(&mut t.app), 1, "the view is asked for first");
    assert!(t.app.over.is_none(), "nothing covers the panes until it is known");
    // Nothing to show (no project yet): the panes stay.
    t.app.home_started(Ok(Reply::Home { home: Box::default() }));
    assert!(t.app.over.is_none());
    // An older daemon doesn't know home: the panes, and nothing is said.
    t.app.home_started(Err(ptyro_core::Error::new(ptyro_core::ErrorCode::Unsupported, "?")));
    assert!(t.app.over.is_none() && t.app.toast.is_none());
    t.app.home_started(Ok(Reply::Home { home: Box::new(view(DAY)) }));
    assert!(t.app.home_screen().is_some());
    assert!(screen(&t.app).contains("2 left hanging"), "{}", screen(&t.app));
    // An attach to a session, or a start that isn't a bare `ptyro`: nothing is asked.
    let mut t = with(Options::default(), Config::default());
    t.app.home_at_start();
    assert_eq!(started(&mut t.app), 0);
    let mut off = Config::default();
    off.ui.home_at_start = false;
    let mut t = with(Options { home: true, ..Options::default() }, off);
    t.app.home_at_start();
    assert_eq!(started(&mut t.app), 0);
}

#[test]
fn an_older_daemon_is_said_with_the_fix() {
    let mut t = t();
    t.app.toggle_home();
    t.app.home_got(Err(ptyro_core::Error::new(
        ptyro_core::ErrorCode::Unsupported,
        "unknown request",
    )));
    assert!(screen(&t.app).contains("ptyro daemon upgrade"), "{}", screen(&t.app));
}

fn mission_view() -> HomeView {
    use ptyro_core::home::{MissionBrief, SessionExtras};
    use ptyro_core::model::{RepoStatus, WorkspaceInfo, WorktreeInfo, WorktreeState};
    use ptyro_core::session::SessionInfo;
    use ptyro_core::status::{
        AgentStatus, Attention, AttentionKind, Child, Confidence, SessionStep, SignalSource,
        StatusRecord, StepStatus,
    };

    let now = now_ms();
    let sid1 = ptyro_core::SessionId::new();
    let sid2 = ptyro_core::SessionId::new();
    let make_session =
        |sid: ptyro_core::SessionId, name: &str, agent: &str, wt: &str| -> SessionInfo {
            serde_json::from_value(serde_json::json!({
                "id": sid.full(),
                "handle": "",
                "name": name,
                "kind": "agent",
                "argv": [],
                "cwd": "/",
                "state": {"t": "running"},
                "size": ptyro_core::TermSize::new(80, 24),
                "created_ms": now - 300_000,
                "profile": "work",
                "project": "api",
                "worktree": wt,
                "agent": agent,
            }))
            .expect("session")
        };

    let mut s1 = make_session(sid1, "auth-oauth", "claude", "wt-oauth");
    s1.model = Some("claude-opus-4-6".into());
    let mut rec1 = StatusRecord::new(AgentStatus::Blocked, Confidence::High, SignalSource::Hook);
    rec1.kind = Some("permission".into());
    rec1.detail = Some("Run cargo test --workspace?".into());
    rec1.since_ms = now - 120_000;
    s1.status = Some(rec1);
    s1.attention = Some(Attention {
        kind: AttentionKind::Blocked,
        since_ms: now - 120_000,
        text: "Run cargo test --workspace?".into(),
    });
    s1.children = vec![Child {
        id: "sub-1".into(),
        kind: Some("research".into()),
        running: true,
        summary: Some("Checking OAuth RFC".into()),
        current_activity: Some("grep pkce".into()),
        started_ms: Some(now - 60_000),
        ended_ms: None,
    }];

    let mut s2 = make_session(sid2, "ui-polish", "codex", "wt-ui");
    let mut rec2 = StatusRecord::new(AgentStatus::Working, Confidence::High, SignalSource::Hook);
    rec2.since_ms = now - 30_000;
    s2.status = Some(rec2);
    s2.activity = Some("Running vitest".into());

    let wt1 = WorktreeInfo {
        id: "wt-oauth".into(),
        machine: None,
        project: "api".into(),
        project_slug: "api".into(),
        name: "oauth-fix".into(),
        title: None,
        path: "/src/api-oauth".into(),
        branch: Some("feat/oauth".into()),
        base: None,
        is_root: false,
        profile: Some("work".into()),
        state: WorktreeState::Ready,
        status: Some(RepoStatus {
            branch: Some("feat/oauth".into()),
            staged: 2,
            insertions: 48,
            deletions: 12,
            modified_files: vec!["src/auth.rs".into(), "src/token.rs".into()],
            ..Default::default()
        }),
        created_ms: now - 300_000,
        removed_ms: None,
        last_used_ms: Some(now),
        locked: false,
    };
    let wt2 = WorktreeInfo {
        id: "wt-ui".into(),
        machine: None,
        project: "api".into(),
        project_slug: "api".into(),
        name: "ui-polish".into(),
        title: None,
        path: "/src/api-ui".into(),
        branch: Some("feat/ui".into()),
        base: None,
        is_root: false,
        profile: Some("work".into()),
        state: WorktreeState::Ready,
        status: Some(RepoStatus {
            branch: Some("feat/ui".into()),
            staged: 1,
            insertions: 10,
            deletions: 2,
            modified_files: vec!["src/auth.rs".into()],
            ..Default::default()
        }),
        created_ms: now - 300_000,
        removed_ms: None,
        last_used_ms: Some(now),
        locked: false,
    };
    let ws = WorkspaceInfo {
        id: "ws-work".into(),
        machine: None,
        name: "work".into(),
        profile: "work".into(),
        projects: vec!["api".into(), "infra".into()],
        notify: Default::default(),
        created_ms: now - 300_000,
    };

    let mut extras = std::collections::BTreeMap::new();
    extras.insert(
        sid1.full(),
        SessionExtras {
            steps: vec![
                SessionStep { title: "Add PKCE verifier".into(), status: StepStatus::Done },
                SessionStep { title: "Run workspace tests".into(), status: StepStatus::InProgress },
            ],
            brief: Some(MissionBrief {
                goal: "Ship OAuth PKCE flow".into(),
                summary: "Waiting on test run approval".into(),
                steps: vec![],
                next_steps: vec!["Verify redirect callback".into()],
                needs_from_you: Some("Approve cargo test".into()),
                flags: vec![],
                at_ms: now - 30_000,
                source: BriefSource::Summarizer,
            }),
            context_percent: Some(42),
            since_seen: Some(SinceSeen {
                seen_ms: now - 180_000,
                turns: 2,
                files_changed: 2,
                subagents_done: 1,
            }),
            ..SessionExtras::default()
        },
    );

    build(&Inputs {
        now_ms: now,
        sessions: vec![
            ptyro_core::home::Seen { info: s1, asks: None },
            ptyro_core::home::Seen { info: s2, asks: None },
        ],
        projects: vec![project("api"), project("infra")],
        worktrees: vec![wt1, wt2],
        workspaces: vec![ws],
        extras,
        layout: HomeLayout::Missions,
        memory: Memory::On,
        ..Inputs::default()
    })
}

#[test]
fn missions_layout_splits_master_detail_on_wide_screen_and_renders_subagent_xray() {
    let mut t = t();
    t.app.area = Rect::new(0, 0, 140, 36);
    t.app.toggle_home();
    let v = mission_view();
    let sid = v.missions[0].session_id.clone().unwrap();
    show(&mut t.app, v);

    // Feed an Activity X-Ray containing a subagent entry.
    t.app.home_activity_got(
        sid.clone(),
        ActivityFilter::All,
        Ok(Reply::HomeActivity {
            activity: Box::new(ActivityXRay {
                session: sid.clone(),
                available: true,
                reason: None,
                counts: ptyro_core::home::ActivityCounts {
                    commands: 2,
                    reads: 1,
                    edits: 1,
                    failures: 1,
                    risky: 0,
                    subagent_steps: 1,
                },
                entries: vec![ptyro_core::home::ActivityEntry {
                    at_ms: now_ms() - 5_000,
                    kind: ptyro_core::home::ActivityKind::Command,
                    tool: "Bash".into(),
                    title: "cargo test -p api".into(),
                    detail: "cargo test -p api".into(),
                    failed: true,
                    risky: false,
                    duration_ms: Some(1200),
                    output_tail: Some("error: redirect mismatch".into()),
                    subagent: Some("research".into()),
                }],
            }),
        }),
    );

    let s = screen(&t.app);
    // Left pane: Mission Cards with project, workspace, worktree, summary, flags, quiet project.
    assert!(s.contains("api"), "{s}");
    assert!(s.contains("work"), "{s}");
    assert!(s.contains("Ship OAuth PKCE flow"), "{s}");
    assert!(s.contains("infra"), "{s}");
    // Right pane: Master-Detail Mission Dossier + Subagents + Activity X-Ray with [sub:research].
    assert!(s.contains("GOAL"), "{s}");
    assert!(s.contains("Add PKCE verifier"), "{s}");
    assert!(s.contains("SUBAGENTS"), "{s}");
    assert!(s.contains("grep pkce"), "{s}");

    // `J` scrolls the Dossier down to reveal ACTIVITY X-RAY and `[sub:research]`.
    for _ in 0..8 {
        ch(&mut t.app, 'J');
    }
    assert!(t.app.home_screen().unwrap().dossier_scroll > 0);
    let scrolled = screen(&t.app);
    assert!(scrolled.contains("ACTIVITY X-RAY"), "{scrolled}");
    assert!(scrolled.contains("[sub:research]"), "{scrolled}");
    assert!(scrolled.contains("cargo test -p api"), "{scrolled}");

    // `[` / `]` cycles X-Ray filter; `K` scrolls Dossier back up.
    ch(&mut t.app, ']');
    assert_eq!(t.app.home_screen().unwrap().activity_filter, ActivityFilter::Commands);
    ch(&mut t.app, '[');
    assert_eq!(t.app.home_screen().unwrap().activity_filter, ActivityFilter::All);
    for _ in 0..8 {
        ch(&mut t.app, 'K');
    }
    assert_eq!(t.app.home_screen().unwrap().dossier_scroll, 0);
}

#[test]
fn narrow_missions_toggle_dossier_layout_steer_approve_and_brief_refresh() {
    let mut t = t();
    t.app.area = Rect::new(0, 0, 90, 28);
    t.app.toggle_home();
    show(&mut t.app, mission_view());

    // Narrow screen starts on list, not split dossier; `→` unfolds narrow dossier, `←` folds.
    assert!(!t.app.home_screen().unwrap().narrow_dossier);
    key(&mut t.app, KeyCode::Right);
    assert!(t.app.home_screen().unwrap().narrow_dossier);
    assert!(screen(&t.app).contains("Ship OAuth PKCE flow"));
    key(&mut t.app, KeyCode::Left);
    assert!(!t.app.home_screen().unwrap().narrow_dossier);

    // `i` opens inline quick-steer box, typing + Enter sends and closes; Esc cancels.
    ch(&mut t.app, 'i');
    assert_eq!(t.app.home_screen().unwrap().steer.as_deref(), Some(""));
    ch(&mut t.app, 'h');
    ch(&mut t.app, 'i');
    assert_eq!(t.app.home_screen().unwrap().steer.as_deref(), Some("hi"));
    key(&mut t.app, KeyCode::Esc);
    assert!(t.app.home_screen().unwrap().steer.is_none());

    ch(&mut t.app, 'i');
    ch(&mut t.app, 'g');
    ch(&mut t.app, 'o');
    key(&mut t.app, KeyCode::Enter);
    assert!(t.app.home_screen().unwrap().steer.is_none());
    assert!(t.app.toast.as_ref().is_some_and(|m| m.text.contains("sent to")));

    // `y` answers a blocked mission inline; `S` refreshes brief.
    ch(&mut t.app, 'y');
    assert!(t.app.toast.as_ref().is_some_and(|m| m.text.contains("answered allow")));
    ch(&mut t.app, 'S');
    assert!(t.app.toast.as_ref().is_some_and(|m| m.text.contains("refreshing brief")));

    // `V` toggles between Missions and Projects layout.
    ch(&mut t.app, 'V');
    assert_eq!(t.app.home_screen().unwrap().effective_layout(), HomeLayout::Projects);
    ch(&mut t.app, 'V');
    assert_eq!(t.app.home_screen().unwrap().effective_layout(), HomeLayout::Missions);
}

#[test]
fn wave2_overwatch_standup_ask_and_second_opinion_in_tui_home() {
    let mut t = t();
    t.app.area = Rect::new(0, 0, 140, 42);
    t.app.toggle_home();
    let v = mission_view();
    let sid = v.missions[0].session_id.clone().unwrap();
    show(&mut t.app, v);

    // `W` requests & renders Executive Standup banner; `Esc` hides it without closing Home.
    ch(&mut t.app, 'W');
    assert!(t.app.home_screen().unwrap().standup_loading);
    t.app.home_standup_got(Ok(Reply::HomeStandup {
        standup: Box::new(StandupBrief {
            profile: "work".into(),
            at_ms: now_ms(),
            away_ms: 1_800_000,
            headline: "1 blocked on cargo test, 1 working".into(),
            bullets: vec!["auth-oauth needs test approval".into()],
            triage_order: vec!["auth-oauth".into(), "ui-polish".into()],
        }),
    }));
    let s = screen(&t.app);
    assert!(s.contains("STANDUP (work)"), "{s}");
    assert!(s.contains("1 blocked on cargo test"), "{s}");
    assert!(s.contains("auth-oauth → ui-polish"), "{s}");
    key(&mut t.app, KeyCode::Esc);
    assert!(t.app.home_screen().is_some(), "Esc hides standup first, stays on Home");
    assert!(!t.app.home_screen().unwrap().standup_open);

    // `f` opens inline "Ask Your Fleet" prompt bar; Enter submits and answer renders.
    ch(&mut t.app, 'f');
    assert_eq!(t.app.home_screen().unwrap().ask_input.as_deref(), Some(""));
    assert!(screen(&t.app).contains("ask fleet:"));
    for c in "what is blocked?".chars() {
        ch(&mut t.app, c);
    }
    key(&mut t.app, KeyCode::Enter);
    assert!(t.app.home_screen().unwrap().ask_loading);
    t.app.home_ask_got(Ok(Reply::FleetAnswer {
        answer: Box::new(FleetAnswer {
            profile: "work".into(),
            question: "what is blocked?".into(),
            answer: "auth-oauth is waiting on cargo test permission.".into(),
            cited_sessions: vec!["auth-oauth".into()],
            at_ms: now_ms(),
        }),
    }));
    let s = screen(&t.app);
    assert!(s.contains("FLEET ANSWER (work)"), "{s}");
    assert!(s.contains("waiting on cargo test permission"), "{s}");
    assert!(s.contains("cited: auth-oauth"), "{s}");
    key(&mut t.app, KeyCode::Esc);
    assert!(t.app.home_screen().unwrap().ask_answer.is_none());

    // `v` requests a Cross-Vendor Second Opinion and renders verdict + bullets in the Dossier.
    ch(&mut t.app, 'v');
    assert_eq!(t.app.home_screen().unwrap().opinion_loading.as_deref(), Some(sid.as_str()));
    t.app.home_opinion_got(
        sid,
        Ok(Reply::SecondOpinion {
            opinion: Box::new(SecondOpinion {
                verdict: OpinionVerdict::Caution,
                reviewer_agent: "codex".into(),
                reviewer_model: Some("gpt-5.4-mini".into()),
                bullets: vec!["Check nonce entropy on OAuth state".into()],
                head_sha: Some("abc123".into()),
                at_ms: now_ms(),
            }),
        }),
    );
    for _ in 0..8 {
        ch(&mut t.app, 'J');
    }
    let s = screen(&t.app);
    assert!(s.contains("SECOND OPINION"), "{s}");
    assert!(s.contains("caution"), "{s}");
    assert!(s.contains("Check nonce entropy"), "{s}");
}
