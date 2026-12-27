use super::*;
use ptyro_core::screen::ScrollbackSource;

#[test]
fn the_selection_stays_on_its_row() {
    let a = SessionId::new();
    let b = SessionId::new();
    let rows = vec![Row::Group("other sessions".into()), Row::Session(a), Row::Session(b)];
    let sel = Row::Session(b);
    assert_eq!(anchor_index(&rows, Some(&sel), 2), 2);
    // A session appears above it: the selection moves with it, not onto the newcomer.
    let c = SessionId::new();
    let more = vec![rows[0].clone(), Row::Session(c), Row::Session(a), Row::Session(b)];
    assert_eq!(anchor_index(&more, Some(&sel), 2), 3);
    // It's gone: the nearest selectable row where it was, skipping labels.
    let gone = vec![Row::Group("x".into()), Row::Session(a)];
    assert_eq!(anchor_index(&gone, Some(&sel), 2), 1);
    assert_eq!(anchor_index(&gone, None, 0), 1);
    assert_eq!(anchor_index(&[], Some(&sel), 3), 0);
}

fn app() -> App {
    let home = std::env::temp_dir().join("ptyro-tui-prompt-test");
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| home.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let area = Rect::new(0, 0, 100, 30);
    App::new(Options::default(), connect, paths, Config::default(), false, area)
}

fn session(name: &str) -> SessionInfo {
    serde_json::from_value(serde_json::json!({
        "id": SessionId::new(), "handle": name, "name": name, "kind": SessionKind::Shell,
        "argv": [], "cwd": "/", "state": ProcessState::Running,
        "size": {"cols": 80, "rows": 24}, "created_ms": 0,
    }))
    .unwrap()
}

fn rename(app: &mut App, s: &SessionInfo) {
    app.overlay = Some(Overlay::Prompt {
        title: "Rename".into(),
        text: s.name.clone(),
        kind: PromptKind::Rename(s.id),
    });
}

fn typed(app: &mut App, keys: &str) {
    for c in keys.chars() {
        let code = match c {
            '\n' => KeyCode::Enter,
            '\t' => KeyCode::Tab,
            '\x08' => KeyCode::Backspace,
            c => KeyCode::Char { c },
        };
        app.overlay_key(KeyEvent::new(code, Mods::NONE));
    }
}

fn prompt_text(app: &App) -> Option<&str> {
    match &app.overlay {
        Some(Overlay::Prompt { text, .. }) => Some(text),
        _ => None,
    }
}

fn screen(app: &App) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
    t.draw(|f| crate::ui::draw(app, f)).unwrap();
    let buf = t.backend().buffer();
    buf.content.chunks(buf.area.width as usize).fold(String::new(), |mut s, row| {
        s.extend(row.iter().map(|c| c.symbol()));
        s.push('\n');
        s
    })
}

fn screen_at(app: &App, w: u16) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, 30)).unwrap();
    t.draw(|f| crate::ui::draw(app, f)).unwrap();
    let buf = t.backend().buffer();
    buf.content
        .chunks(buf.area.width as usize)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_machine_comes_first_in_the_sidebar_title() {
    let mut app = app();
    app.machine = Some("studio".into());
    let wide = screen_at(&app, 100);
    let first = wide.lines().next().unwrap();
    // Which machine this is, always (MM1.B: others' workspaces are listed too), then where
    // you are.
    assert!(first.contains("● studio · main"), "{first}");
    // Narrow: the machine stays, nothing wraps or breaks.
    let narrow = screen_at(&app, 22);
    assert!(narrow.lines().next().unwrap().contains("studio"), "{narrow}");
    assert_eq!(narrow.lines().count(), 30);
    // Unknown (an older daemon): nothing extra.
    app.machine = None;
    assert!(!screen_at(&app, 100).contains("studio"));
    assert_eq!(crate::window_title("studio"), "ptyro \u{b7} studio");
    assert_eq!(crate::window_title("a\u{1b}b"), "ptyro \u{b7} ab");
}

#[test]
fn the_settings_panel_opens_from_its_key_and_draws() {
    let mut app = app();
    // Its key after the prefix, and the palette's action, open the same panel.
    assert_eq!(app.keymap.key_for("config.panel").as_deref(), Some("C-q C"));
    app.run(&Command { action: "config.panel", arg: None });
    assert!(matches!(app.overlay, Some(Overlay::Settings(_))));
    let shown = screen(&app);
    assert!(
        shown.contains("Settings") && shown.contains("Interface") && shown.contains("Key bindings"),
        "{shown}"
    );
    // Down to the settings, and a key on one of them.
    for k in [KeyCode::Enter, KeyCode::Down] {
        app.overlay_key(KeyEvent::new(k, Mods::NONE));
    }
    let shown = screen(&app);
    assert!(
        shown.contains("prefix") && shown.contains("sidebar_width")
            || shown.contains("sidebar width")
            || shown.contains("sidebar"),
        "{shown}"
    );
    // Esc twice leaves it.
    for _ in 0..2 {
        app.overlay_key(KeyEvent::new(KeyCode::Esc, Mods::NONE));
    }
    assert!(app.overlay.is_none());
}

#[test]
fn every_setting_is_in_the_palette_and_opens_the_panel_on_it() {
    let mut app = app();
    app.run(&Command { action: "palette", arg: None });
    for c in "setting sidebar_width".chars() {
        app.overlay_key(KeyEvent::char(c));
    }
    app.overlay_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
    let Some(Overlay::Settings(p)) = &app.overlay else { panic!("the panel") };
    let _ = p;
    let shown = screen(&app);
    assert!(
        shown.contains("sidebar_width") && shown.contains("How wide the sidebar is"),
        "{shown}"
    );
}

fn agent(name: &str, kind: &str) -> SessionInfo {
    let mut s = session(name);
    s.kind = SessionKind::Agent;
    status(&mut s, AgentStatus::Blocked, Some(kind), Some("it wants you"));
    s
}

#[test]
fn a_question_is_typed_into_and_only_a_permission_prompt_answers_on_a_key() {
    let mut app = app();
    let q = agent("asker", "question");
    let id = q.id;
    app.sessions = vec![q];
    app.overlay = Some(Overlay::Peek { session: id, screen: String::new(), reply: String::new() });
    typed(&mut app, "no, use sqlite");
    let Some(Overlay::Peek { reply, .. }) = &app.overlay else { panic!("still open") };
    assert_eq!(reply, "no, use sqlite", "the first n is part of the reply");
    assert!(app.rx.try_recv().is_err(), "nothing was answered");
    // A permission prompt still answers on a bare key.
    app.sessions = vec![agent("asker", "permission")];
    let id = app.sessions[0].id;
    app.overlay = Some(Overlay::Peek { session: id, screen: String::new(), reply: String::new() });
    app.overlay_key(KeyEvent::char('n'));
    assert!(app.overlay.is_none());
    let Ok(AppMsg::Reply(Pending::Done(what), _)) = app.rx.try_recv() else {
        panic!("an answer was asked for")
    };
    assert_eq!(what, "answered deny");
}

#[test]
fn a_workspace_rename_the_daemon_refuses_does_not_move_the_tui() {
    let mut app = app();
    app.workspace = "main".into();
    // `main` can't be renamed: the prompt itself says so.
    let ws = PromptKind::RenameWorkspace("main".into());
    assert!(app.prompt_check(&ws, "work").unwrap_err().contains("can't be renamed"));
    // A refusal that comes back leaves the name alone; an acceptance moves it.
    app.workspace = "side".into();
    app.on_reply(AppMsg::Reply(
        Pending::WorkspaceRenamed("work".into()),
        Err(ptyro_core::Error::new(ErrorCode::Invalid, "no")),
    ));
    assert_eq!(app.workspace, "side");
    app.on_reply(AppMsg::Reply(Pending::WorkspaceRenamed("work".into()), Ok(Reply::Done)));
    assert_eq!(app.workspace, "work");
    // A new workspace is switched to only once it exists.
    app.on_reply(AppMsg::Reply(
        Pending::WorkspaceMade("fresh".into()),
        Err(ptyro_core::Error::new(ErrorCode::Invalid, "no")),
    ));
    assert_eq!(app.workspace, "work");
    app.on_reply(AppMsg::Reply(Pending::WorkspaceMade("fresh".into()), Ok(Reply::Done)));
    assert_eq!(app.workspace, "fresh");
}

#[test]
fn a_late_reply_does_not_replace_the_box_being_typed_in() {
    let mut app = app();
    let s = session("a");
    let id = s.id;
    app.sessions = vec![s];
    app.overlay = Some(Overlay::Prompt {
        title: "Rename".into(),
        text: "half-typed".into(),
        kind: PromptKind::Rename(id),
    });
    app.on_reply(AppMsg::Reply(Pending::Explain(id), Ok(Reply::Explain { lines: Vec::new() })));
    let Some(Overlay::Prompt { text, .. }) = &app.overlay else { panic!("the box is still there") };
    assert_eq!(text, "half-typed");
    assert!(app.toast.as_ref().is_some_and(|t| t.text.contains("while you were typing")));
    // With nothing being typed, the reply opens its dialog as before.
    app.overlay = None;
    app.on_reply(AppMsg::Reply(Pending::Explain(id), Ok(Reply::Explain { lines: Vec::new() })));
    assert!(matches!(app.overlay, Some(Overlay::Explain { .. })));
}

#[test]
fn a_row_menu_for_a_row_that_went_does_nothing() {
    let mut app = app();
    let s = session("gone");
    let id = s.id;
    // (The row isn't in the tree: it was removed while the menu was open.)
    app.picked(
        Target::Action(Command { action: "session.kill", arg: None }),
        Purpose::RowMenu(Row::Session(id)),
    );
    assert!(app.overlay.is_none(), "no kill dialog for whatever row is nearest");
    assert!(app.toast.as_ref().is_some_and(|t| t.text.contains("gone")));
}

#[test]
fn the_wheel_does_not_reach_panes_hidden_under_a_full_screen_view() {
    let mut app = app();
    let s = session("shell");
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    app.sessions = vec![s];
    app.first_run = Some(crate::onboard::FirstRun::default());
    app.on_mouse(&mouse(crossterm::event::MouseEventKind::ScrollUp, 60, 10));
    let p = &app.panes[&1];
    assert!(p.copy.is_none() && !p.loading, "no copy mode started behind the first run");
}

#[test]
fn a_list_reply_drops_the_sessions_it_no_longer_names_and_keeps_newer_ones() {
    let mut app = app();
    let (a, b) = (session("a"), session("b"));
    let (aid, bid) = (a.id, b.id);
    app.sessions = vec![a.clone(), b];
    app.last_listed = [aid, bid].into_iter().collect();
    app.panes.get_mut(&1).unwrap().session = Some(bid);
    app.marked = vec![bid];
    // A session an event made after the reply was asked for isn't in it yet.
    let c = session("c");
    let cid = c.id;
    app.sessions.push(c);
    app.got_list(vec![a]);
    let names: Vec<&str> = app.sessions.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["a", "c"], "b's removal event was lost; c is newer than the reply");
    let shown = app.panes[&1].session;
    assert!(shown == Some(aid) || shown == Some(cid), "the pane moved on from b: {shown:?}");
    assert!(app.marked.is_empty());
    assert!(!app.last_listed.contains(&cid), "c shows in the next reply");
}

#[test]
fn a_layout_changed_while_disconnected_stays_unsaved() {
    let mut app = app();
    app.view_dirty_since = Some(Instant::now());
    app.client = None;
    app.save_view();
    assert!(app.view_dirty_since.is_some(), "kept to be saved when the daemon is back");
}

#[test]
fn help_can_be_searched_for_words_starting_with_q_and_shows_custom_focus_keys() {
    let mut app = app();
    app.overlay = Some(Overlay::Help { filter: String::new(), scroll: 0 });
    typed(&mut app, "quit");
    let Some(Overlay::Help { filter, .. }) = &app.overlay else { panic!("still open") };
    assert_eq!(filter, "quit");
    // A key of your own bound to `session.focus 2` is its own line, not folded into 1…9.
    let mut config = Config::default();
    config.keys.insert("y".into(), "session.focus 2".into());
    let (map, errors) = Keymap::new(&config);
    assert!(errors.is_empty(), "{errors:?}");
    let b = map.bindings();
    assert!(b.iter().any(|(_, k, c)| k == "y" && c.arg.as_deref() == Some("2")), "{b:?}");
    assert!(b.iter().any(|(_, k, _)| k == "1…9"), "the default digits still fold");
}

#[test]
fn the_key_shown_for_an_action_is_the_plain_one() {
    let (map, _) = Keymap::new(&Config::default());
    assert_eq!(map.key_for("session.next").as_deref(), Some("C-q j"));
    assert_eq!(map.key_for("palette").as_deref(), Some("C-q :"));
    assert_eq!(map.key_in(Table::Nav, "nav.down").as_deref(), Some("j"));
}

#[test]
fn a_new_pane_at_the_limit_leaves_the_one_that_is_there_alone() {
    let mut app = app();
    let (a, b) = (session("a"), session("b"));
    app.sessions = vec![a.clone(), b.clone()];
    app.panes.get_mut(&1).unwrap().session = Some(a.id);
    for _ in 0..crate::layout::MAX_PANES {
        app.show(b.id, Some(Dir::Right));
    }
    let shown_a = app.panes.values().filter(|p| p.session == Some(a.id)).count();
    assert_eq!(shown_a, 1, "a is still shown after the limit was hit");
    assert!(app.layout.panes().len() <= crate::layout::MAX_PANES);
}

fn placed(name: &str, project: Option<&str>, worktree: Option<&str>) -> SessionInfo {
    let mut s = session(name);
    s.project = project.map(Into::into);
    s.worktree = worktree.map(Into::into);
    s
}

fn shows(app: &App, pane: PaneId) -> Option<String> {
    let id = app.panes.get(&pane)?.session?;
    app.session(id).map(|s| s.name.clone())
}

#[test]
fn the_neighbour_is_live_nearby_and_after_first() {
    let (a, b, c) = (session("a"), session("b"), session("c"));
    let all = vec![a.clone(), b.clone(), c.clone()];
    let order: Vec<SessionId> = all.iter().map(|s| s.id).collect();
    // The one after, else the one before.
    assert_eq!(neighbour(&order, &b, &all, &[]), Some(c.id));
    assert_eq!(neighbour(&order, &c, &all, &[]), Some(b.id));
    // Shown in another pane: skipped.
    assert_eq!(neighbour(&order, &b, &all, &[c.id]), Some(a.id));
    assert_eq!(neighbour(&order, &b, &all, &[a.id, c.id]), None);

    // Live beats exited, and a dormant agent is never picked (showing it would wake it).
    let mut exited = session("exited");
    exited.state = ProcessState::Exited { code: Some(0), signal: None };
    let mut dormant = session("dormant");
    dormant.state = ProcessState::Dormant;
    let gone = session("gone");
    let all = vec![gone.clone(), dormant.clone(), exited.clone(), a.clone()];
    let order: Vec<SessionId> = all.iter().map(|s| s.id).collect();
    assert_eq!(neighbour(&order, &gone, &all, &[]), Some(a.id));
    assert_eq!(neighbour(&order, &gone, &all, &[a.id]), Some(exited.id));
    assert_eq!(neighbour(&order, &gone, &all, &[a.id, exited.id]), None);

    // Same worktree beats same project beats elsewhere, however far down.
    let gone = placed("gone", Some("p"), Some("w1"));
    let near = placed("near", None, None);
    let project = placed("project", Some("p"), Some("w2"));
    let worktree = placed("worktree", Some("p"), Some("w1"));
    let all = vec![gone.clone(), near.clone(), project.clone(), worktree.clone()];
    let order: Vec<SessionId> = all.iter().map(|s| s.id).collect();
    assert_eq!(neighbour(&order, &gone, &all, &[]), Some(worktree.id));
    assert_eq!(neighbour(&order, &gone, &all, &[worktree.id]), Some(project.id));
}

#[test]
fn a_removed_session_s_pane_shows_the_next_one() {
    let mut app = app();
    let (a, b, c) = (session("a"), session("b"), session("c"));
    app.sessions = vec![a.clone(), b.clone(), c.clone()];
    app.panes.get_mut(&1).unwrap().session = Some(b.id);
    app.on_event(DomainEvent::SessionRemoved { id: b.id });
    assert_eq!(shows(&app, 1).as_deref(), Some("c"), "the one after it");
    app.on_event(DomainEvent::SessionRemoved { id: c.id });
    assert_eq!(shows(&app, 1).as_deref(), Some("a"), "the last one: the one before");
    app.on_event(DomainEvent::SessionRemoved { id: a.id });
    assert_eq!(shows(&app, 1), None);
    let shown = screen(&app);
    assert!(shown.contains("Nothing running in main yet"), "{shown}");
    assert!(shown.contains("start a task: say what to do"), "{shown}");
}

#[test]
fn in_splits_a_removed_session_s_pane_closes_never_taking_another() {
    let mut app = app();
    let (a, b, c) = (session("a"), session("b"), session("c"));
    app.sessions = vec![a.clone(), b.clone(), c.clone()];
    let right = app.layout.split(1, Dir::Right).unwrap();
    app.panes.insert(right, PaneState::default());
    app.panes.get_mut(&1).unwrap().session = Some(a.id);
    app.panes.get_mut(&right).unwrap().session = Some(b.id);
    app.focused = right;
    // `c` isn't shown, but only a split command fills a split (UX3.1): the split closes.
    app.on_event(DomainEvent::SessionRemoved { id: b.id });
    assert!(!app.layout.contains(right));
    assert_eq!(app.focused, 1);
    assert_eq!(shows(&app, 1).as_deref(), Some("a"));
    // The one pane left moves on as before.
    app.on_event(DomainEvent::SessionRemoved { id: a.id });
    assert_eq!(shows(&app, 1).as_deref(), Some("c"));
}

#[test]
fn text_boxes_take_several_lines_and_pastes_stay_in_them() {
    let mut app = app();
    let task = |app: &App| match &app.overlay {
        Some(Overlay::Task { text, name, .. }) => (text.clone(), name.clone()),
        _ => panic!("the task box closed"),
    };
    app.overlay = Some(Overlay::Task {
        text: String::new(),
        name: None,
        naming: false,
        wizard: Wizard::default(),
    });
    // Shift+Enter, Alt+Enter and Ctrl+J each start a new line; Enter alone would send.
    for (code, mods) in [
        (KeyCode::Enter, Mods(Mods::SHIFT)),
        (KeyCode::Enter, Mods(Mods::ALT)),
        (KeyCode::Char { c: 'j' }, Mods(Mods::CTRL)),
    ] {
        key(&mut app, KeyCode::Char { c: 'a' }, Mods::NONE);
        key(&mut app, code, mods);
    }
    assert_eq!(task(&app).0, "a\na\na\n");
    // A paste keeps its new lines (and doesn't reach the session behind the box).
    app.on_paste("one\r\ntwo".into());
    assert_eq!(task(&app).0, "a\na\na\none\ntwo");
    // The name stays one word.
    key(&mut app, KeyCode::Tab, Mods::NONE);
    key(&mut app, KeyCode::Char { c: 'j' }, Mods(Mods::CTRL));
    app.on_paste("x\ny".into());
    assert_eq!(task(&app).1.as_deref().map(|n| n.ends_with("x-y")), Some(true));

    // Peek's reply, and a broadcast prompt: several lines. A rename: one.
    let id = SessionId::new();
    app.overlay = Some(Overlay::Peek { session: id, screen: String::new(), reply: "hi".into() });
    key(&mut app, KeyCode::Enter, Mods(Mods::SHIFT));
    app.on_paste("there".into());
    assert!(matches!(&app.overlay, Some(Overlay::Peek { reply, .. }) if reply == "hi\nthere"));
    for (kind, want) in [(PromptKind::Broadcast(vec![id]), "a\n"), (PromptKind::Rename(id), "a")] {
        app.overlay = Some(Overlay::Prompt { title: String::new(), text: "a".into(), kind });
        key(&mut app, KeyCode::Char { c: 'j' }, Mods(Mods::CTRL));
        assert!(
            matches!(&app.overlay, Some(Overlay::Prompt { text, .. }) if text == want),
            "{want:?}"
        );
    }
    app.on_paste("b\nc".into());
    // A name can't hold a space: it becomes - (the rename prompt is a name).
    assert!(matches!(&app.overlay, Some(Overlay::Prompt { text, .. }) if text == "ab-c"));
}

#[test]
fn a_name_prompt_swaps_what_it_cant_hold_for_a_dash() {
    let mut app = app();
    let id = SessionId::new();
    app.overlay = Some(Overlay::Prompt {
        title: String::new(),
        text: String::new(),
        kind: PromptKind::Rename(id),
    });
    for c in "My Feat/2".chars() {
        key(&mut app, KeyCode::Char { c }, Mods::NONE);
    }
    assert!(matches!(&app.overlay, Some(Overlay::Prompt { text, .. }) if text == "my-feat-2"));
    app.on_paste(" a b".into());
    assert!(matches!(&app.overlay, Some(Overlay::Prompt { text, .. }) if text == "my-feat-2-a-b"));
    // Free text isn't touched.
    app.overlay = Some(Overlay::Prompt {
        title: String::new(),
        text: String::new(),
        kind: PromptKind::Retitle(id),
    });
    key(&mut app, KeyCode::Char { c: ' ' }, Mods::NONE);
    assert!(matches!(&app.overlay, Some(Overlay::Prompt { text, .. }) if text == " "));
}

/// An update replaced this binary and upgraded the daemon: the TUI restarts into it, but
/// only when nothing of its own is half done (SPEC §24.8).
#[test]
fn a_replaced_binary_restarts_the_tui_once_it_is_idle() {
    let mut app = app();
    let quiet = || Instant::now() - Duration::from_secs(60);
    app.last_input = quiet();
    // The binary on disk doesn't answer the daemon's version: nothing happens.
    app.got_binary(Some("9.9.8".into()), "9.9.9");
    app.tick();
    assert!(app.restart_to.is_none() && app.quit.is_none());
    // It does, but a dialog is open: it waits.
    app.run(&Command { action: "app.quit", arg: None });
    app.got_binary(Some("9.9.9".into()), "9.9.9");
    assert_eq!(app.restart_to.as_deref(), Some("9.9.9"));
    app.tick();
    assert!(app.quit.is_none(), "waits for the dialog");
    app.overlay = None;
    // Someone typed a moment ago: it waits for a quiet moment.
    app.last_input = Instant::now();
    app.tick();
    assert!(app.quit.is_none(), "waits while someone types");
    app.last_input = quiet();
    app.tick();
    let Some(AttachEnd::Restart { from, to, workspace, session }) = &app.quit else {
        panic!("no restart")
    };
    assert_eq!((from.as_str(), to.as_str()), (crate::restart::OURS, "9.9.9"));
    assert_eq!(workspace, &app.workspace);
    assert!(session.is_none(), "not raw: the workspace's view comes back");
    // Started as another version than it is: it says so and never restarts by itself again.
    let mut odd = super::tests::app();
    odd.opts.restarted = Some(("0.0.1".into(), "9.9.9".into()));
    assert!(odd.restarted());
    odd.check_binary();
    assert!(odd.no_restart);
    // The version it already runs is no restart.
    let mut same = super::tests::app();
    same.got_binary(Some(crate::restart::OURS.into()), crate::restart::OURS);
    assert!(same.restart_to.is_none());
}

#[test]
fn quitting_asks_says_what_stops_and_ends_without_reconnecting() {
    let mut app = app();
    let mut agent = session("claude-rook");
    agent.kind = SessionKind::Agent;
    agent.conversation = Some("c1".into());
    app.sessions = vec![agent, session("zsh")];
    app.run(&Command { action: "app.quit", arg: None });
    let Some(Overlay::Confirm { action: Confirmed::Quit, text }) = &app.overlay else {
        panic!("{:?}", app.overlay.is_some())
    };
    assert!(text.contains("1 agent(s) hibernate and resume next time: claude-rook"), "{text}");
    assert!(text.contains("1 session(s) end for good: zsh"), "{text}");
    assert!(text.contains("C-q d detaches instead"), "{text}");
    // Enter is no.
    key(&mut app, KeyCode::Enter, Mods::NONE);
    assert!(app.overlay.is_none() && !app.quitting);

    app.run(&Command { action: "app.quit", arg: None });
    key(&mut app, KeyCode::Char { c: 'y' }, Mods::NONE);
    assert!(app.quitting);
    // The daemon closing the connection ends it: no reconnecting (that would start one).
    app.lost("connection closed");
    assert!(matches!(app.quit, Some(AttachEnd::Stopped)));
    assert!(app.lost_since.is_none(), "not waiting to reconnect");
}

#[test]
fn a_session_stopped_here_moves_its_pane_on_unless_on_stop_is_stay() {
    let mut app = app();
    let (a, b) = (session("a"), session("b"));
    app.sessions = vec![a.clone(), b.clone()];
    app.panes.get_mut(&1).unwrap().session = Some(a.id);
    let exited = |s: &SessionInfo| {
        let mut s = s.clone();
        s.state = ProcessState::Exited { code: Some(0), signal: None };
        DomainEvent::SessionExited { info: s }
    };
    // Exiting on its own (not stopped here): the pane keeps showing it, with ⏎ restart.
    app.on_event(exited(&b));
    assert_eq!(shows(&app, 1).as_deref(), Some("a"));
    app.confirmed(Confirmed::Stop(a.id));
    app.on_event(exited(&a));
    assert_eq!(shows(&app, 1).as_deref(), Some("b"), "an exited one beats nothing");
    assert_eq!(app.panes[&1].last, Some(a.id), "` brings the stopped one back");
    assert!(app.session(a.id).is_some(), "it stays in the sidebar");

    let mut app = self::app();
    app.config.ui.on_stop = ptyro_core::config::OnStop::Stay;
    app.sessions = vec![a.clone(), b.clone()];
    app.panes.get_mut(&1).unwrap().session = Some(a.id);
    app.confirmed(Confirmed::Stop(a.id));
    app.on_event(exited(&a));
    assert_eq!(shows(&app, 1).as_deref(), Some("a"));
}

fn status(s: &mut SessionInfo, st: AgentStatus, kind: Option<&str>, detail: Option<&str>) {
    use ptyro_core::status::{Confidence, SignalSource, StatusRecord};
    let mut r = StatusRecord::new(st, Confidence::High, SignalSource::Hook);
    r.kind = kind.map(Into::into);
    r.detail = detail.map(Into::into);
    r.since_ms = ptyro_core::now_ms() - 125_000;
    s.status = Some(r);
}

/// The sidebar's columns of the screen, one string per line.
fn sidebar(app: &App) -> Vec<String> {
    screen(app).lines().map(|l| l.chars().take(30).collect::<String>()).collect()
}

fn rows_say(app: &App, want: &str) -> bool {
    sidebar(app).iter().any(|l| l.contains(want))
}

#[test]
fn session_rows_say_what_each_one_is_doing() {
    let mut app = app();
    let mut working = session("fixer");
    working.kind = SessionKind::Agent;
    working.agent = Some("claude".into());
    working.foreground = Some("claude".into());
    working.task = Some("fix the flaky test in tests/api.rs".into());
    working.activity = Some("Bash: cargo test".into());
    status(&mut working, AgentStatus::Working, None, None);
    let mut blocked = session("asker");
    blocked.kind = SessionKind::Agent;
    status(&mut blocked, AgentStatus::Blocked, Some("permission"), Some("Bash: npm i"));
    let mut idle = session("done-one");
    idle.kind = SessionKind::Agent;
    idle.task = Some("add --json".into());
    idle.last_reply = Some("All tests pass.".into());
    status(&mut idle, AgentStatus::Idle, None, None);
    let mut shell = session("sh");
    shell.command = Some(ptyro_core::session::ShellCommand {
        text: Some("cargo test".into()),
        started_ms: ptyro_core::now_ms() - 50_000,
        ended_ms: Some(ptyro_core::now_ms() - 9_000),
        exit: Some(101),
    });
    app.sessions = vec![working, blocked, idle, shell];
    let lines = sidebar(&app);
    let has = |w: &str| lines.iter().any(|l| l.contains(w));
    assert!(has("fixer claude 2m"), "line 1: the program, and how long: {lines:#?}");
    assert!(has("now Bash: cargo test"), "{lines:#?}");
    assert!(!has("fix the flaky"), "no title line: the pane's header says it: {lines:#?}");
    assert!(has("wants Bash: npm i"), "{lines:#?}");
    assert!(!has("y/a/n") && !has("⏎ open"), "the key only on the row you're on: {lines:#?}");
    assert!(has("last All tests pass."), "{lines:#?}");
    assert!(has("last cargo test ✗101"), "{lines:#?}");
    assert!(!lines.iter().any(|l| l.contains("2.1.")), "never a version");

    // Compact: one line each.
    app.config.ui.sidebar_detail = ptyro_core::config::SidebarDetail::Compact;
    assert!(!rows_say(&app, "now Bash") && !rows_say(&app, "wants"));
    assert!(rows_say(&app, "fixer"));
}

#[test]
fn an_agent_started_in_a_shell_reads_shell_then_agent_and_says_its_status_is_a_guess() {
    let mut app = app();
    let mut sh = session("sh");
    sh.argv = vec!["/bin/zsh".into(), "-l".into()];
    sh.foreground = Some("claude".into());
    sh.inner_agent = Some("claude".into());
    status(&mut sh, AgentStatus::Idle, None, None);
    sh.status.as_mut().unwrap().confidence = ptyro_core::status::Confidence::Low;
    app.sessions = vec![sh];
    let lines = sidebar(&app);
    assert!(lines.iter().any(|l| l.contains("◌ sh zsh › claude")), "{lines:#?}");
    assert!(lines.iter().any(|l| l.contains("◌ claude by hand, status")), "{lines:#?}");
    assert!(!app.row_actions(&Row::Session(app.sessions[0].id)).contains(&"session.adopt"));
}

#[test]
fn when_rows_dont_fit_only_the_ones_in_focus_or_wanting_you_open_up() {
    let mut app = app();
    let mut many: Vec<SessionInfo> = (0..14)
        .map(|n| {
            let mut s = session(&format!("s{n:02}"));
            s.last_reply = Some(format!("reply number {n}"));
            s
        })
        .collect();
    status(&mut many[7], AgentStatus::Blocked, Some("question"), Some("which db?"));
    app.panes.get_mut(&1).unwrap().session = Some(many[3].id);
    app.sessions = many;
    // 14 rows and 16 detail lines don't fit in 27: the focused and blocked rows open.
    assert!(rows_say(&app, "last reply number 3"), "the focused one");
    assert!(rows_say(&app, "wants which db?"), "the blocked one");
    assert!(!rows_say(&app, "reply number 5"), "the rest stay one line");
    app.config.ui.sidebar_detail = ptyro_core::config::SidebarDetail::Full;
    assert!(rows_say(&app, "last reply number 0"));
}

#[test]
fn what_a_session_last_said_takes_one_line_even_in_focus() {
    let mut app = app();
    let mut s = session("talker");
    s.last_reply = Some(format!("{} END", "word ".repeat(60)));
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    app.sessions = vec![s];
    let lines = sidebar(&app);
    let at = lines.iter().position(|l| l.contains("last word")).expect("the line");
    assert!(lines[at].trim_end().ends_with('…'), "cut, not wrapped: {lines:#?}");
    assert!(!lines.iter().any(|l| l.contains("END")), "{lines:#?}");
    assert!(!lines.get(at + 1).is_some_and(|l| l.contains("word")), "{lines:#?}");
}

#[test]
fn a_blocked_row_takes_one_line_and_offers_its_key_where_you_are() {
    let mut app = app();
    let mut s = session("asker");
    s.kind = SessionKind::Agent;
    status(&mut s, AgentStatus::Blocked, Some("permission"), Some("Bash: npm i"));
    app.sessions = vec![s.clone()];
    let lines = sidebar(&app);
    let at = lines.iter().position(|l| l.contains("wants Bash: npm i")).expect("the line");
    assert!(!lines.get(at + 1).is_some_and(|l| l.contains("y/a/n")), "{lines:#?}");
    // The row you're on: the key that answers it, under it.
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    let lines = sidebar(&app);
    let at = lines.iter().position(|l| l.contains("wants Bash: npm i")).expect("the line");
    assert!(lines[at + 1].contains("C-q p y/a/n"), "{lines:#?}");
    // Room for both: one line.
    app.sidebar_width = 60;
    let shown = screen(&app);
    assert!(shown.contains("wants Bash: npm i · C-q p y/a/n"), "{shown}");
}

#[test]
fn a_click_on_a_detail_line_picks_its_session() {
    let mut app = app();
    let mut a = session("alpha");
    a.last_reply = Some("first reply".into());
    let b = session("beta");
    app.sessions = vec![a.clone(), b.clone()];
    let lines = sidebar(&app);
    let y = lines.iter().position(|l| l.contains("first reply")).unwrap() as u16;
    let beta = lines.iter().position(|l| l.contains("beta")).unwrap() as u16;
    let click = |row: u16| crossterm::event::MouseEvent {
        kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
        column: 3,
        row,
        modifiers: crossterm::event::KeyModifiers::NONE,
    };
    app.on_mouse(&click(beta));
    assert_eq!(app.focused_session(), Some(b.id));
    app.on_mouse(&click(y));
    assert_eq!(app.focused_session(), Some(a.id), "its detail line is part of its row");
}

#[test]
fn everything_at_once_opens_every_row_without_resizing_a_session() {
    let mut app = app();
    let sessions: Vec<SessionInfo> = (0..14)
        .map(|n| {
            let mut s = session(&format!("s{n:02}"));
            s.last_reply = Some(format!("the reply of session number {n}, which is long"));
            s
        })
        .collect();
    app.panes.get_mut(&1).unwrap().session = Some(sessions[0].id);
    app.sessions = sessions.clone();
    let main = app.main_area();
    app.run(&Command { action: "sidebar.zoom", arg: None });
    assert_eq!(app.main_area(), main, "the panes keep their size");
    let shown = screen(&app);
    assert!(shown.contains("the reply of session number 9, which is long"), "{shown}");
    assert!(shown.contains("everything at once"), "{shown}");
    // ⏎ on a row opens it and goes back.
    app.nav_move(4);
    app.run(&Command { action: "nav.open", arg: None });
    assert!(!app.sidebar_zoom);
    assert_eq!(app.focus, Focus::Pane);
    assert_ne!(app.focused_session(), Some(sessions[0].id));
}

fn mouse(
    kind: crossterm::event::MouseEventKind,
    column: u16,
    row: u16,
) -> crossterm::event::MouseEvent {
    crossterm::event::MouseEvent {
        kind,
        column,
        row,
        modifiers: crossterm::event::KeyModifiers::NONE,
    }
}

#[test]
fn the_sidebar_resizes_by_its_edge_and_by_keys_within_bounds() {
    use crossterm::event::{MouseButton, MouseEventKind as K};
    let mut app = app();
    app.sessions = vec![session("a")];
    assert_eq!(app.sidebar_width, 30);
    // Grab the edge (the divider column), drag it right, let go.
    app.on_mouse(&mouse(K::Down(MouseButton::Left), 30, 5));
    app.on_mouse(&mouse(K::Drag(MouseButton::Left), 42, 5));
    app.on_mouse(&mouse(K::Up(MouseButton::Left), 42, 5));
    assert_eq!(app.sidebar_width, 42);
    assert_eq!(app.main_area().x, 43, "the panes start after it");
    // Too far either way: 12 at least, and the panes keep 21 columns (100 wide: 78).
    app.on_mouse(&mouse(K::Down(MouseButton::Left), 42, 5));
    app.on_mouse(&mouse(K::Drag(MouseButton::Left), 2, 5));
    assert_eq!(app.sidebar_width, 12);
    app.on_mouse(&mouse(K::Drag(MouseButton::Left), 99, 5));
    assert_eq!(app.sidebar_width, 78);
    app.on_mouse(&mouse(K::Up(MouseButton::Left), 99, 5));
    // A click elsewhere doesn't grab it.
    app.on_mouse(&mouse(K::Down(MouseButton::Left), 50, 5));
    app.on_mouse(&mouse(K::Drag(MouseButton::Left), 20, 5));
    assert_eq!(app.sidebar_width, 78);
    app.on_mouse(&mouse(K::Up(MouseButton::Left), 20, 5));
    // In the sidebar, < and > move it a column at a time, within the same bounds.
    app.focus = Focus::Sidebar;
    let key = |c| KeyEvent::new(KeyCode::Char { c }, Mods::NONE);
    let narrower = app.keymap.lookup(Table::Nav, key('<')).cloned().unwrap();
    let wider = app.keymap.lookup(Table::Nav, key('>')).cloned().unwrap();
    app.run(&narrower);
    assert_eq!(app.sidebar_width, 77);
    app.run(&wider);
    app.run(&wider);
    assert_eq!(app.sidebar_width, 78);
    assert!(app.view_dirty_since.is_some(), "saved with the workspace's view");
}

fn project(id: &str, slug: &str) -> ProjectInfo {
    serde_json::from_value(serde_json::json!({
        "id": id, "slug": slug, "root": format!("/r/{slug}"), "created_ms": 0,
    }))
    .unwrap()
}

fn root(project: &str) -> WorktreeInfo {
    serde_json::from_value(serde_json::json!({
        "id": format!("{project}-root"), "project": project, "project_slug": project,
        "name": "@root", "path": "/r", "is_root": true, "state": "ready", "created_ms": 0,
    }))
    .unwrap()
}

#[test]
fn open_in_offers_the_installed_editors_then_a_shell_on_bang() {
    let mut app = app();
    app.worktrees.push(root("p1"));
    app.open_editors("p1-root".into());
    let shown = screen(&app);
    assert!(shown.contains("a new shell in it") && shown.contains('!'), "{shown}");
    for n in app.config.editor_names() {
        assert!(shown.contains(&n), "{n} is installed: {shown}");
    }
    let Some(Overlay::Picker { palette, purpose: Purpose::Editor(_) }) = app.overlay.as_mut()
    else {
        panic!("no picker");
    };
    assert_eq!(palette.key(KeyEvent::char('!')), Picked::Pick(Target::NewShell));
}

#[test]
fn tools_run_the_daemons_own_ptyro() {
    // A tool session runs on the daemon's computer: this binary's path means nothing there.
    let mut app = app();
    let here = std::env::current_exe().unwrap().to_string_lossy().into_owned();
    assert_eq!(app.daemon_ptyro(), here);
    app.connect.remote = Some("me@devbox".into());
    let there = std::env::var("PTYRO_REMOTE_BIN").unwrap_or_else(|_| "ptyro".into());
    assert_eq!(app.daemon_ptyro(), there);
    assert!(app.daemon_file_note().contains("me@devbox"));
}

#[test]
fn on_another_computer_open_in_lists_the_daemons_editors() {
    // WIN3: the paths are the daemon's, so are the editors (and it opens them).
    let mut app = app();
    app.connect.remote = Some("me@devbox".into());
    app.worktrees.push(root("p1"));
    app.handle_reply(
        Pending::RemoteEditors("p1-root".into()),
        Ok(Reply::Editors { names: vec!["files".into(), "code".into()], default: "code".into() }),
    );
    let shown = screen(&app);
    assert!(shown.contains("on the computer running the daemon"), "{shown}");
    let Some(Overlay::Picker { palette, purpose: Purpose::Editor(wt) }) = app.overlay.as_ref()
    else {
        panic!("no picker");
    };
    assert_eq!(wt, "p1-root");
    let _ = palette;
    let at = |w: &str| shown.find(&format!(" {w} ")).unwrap_or_else(|| panic!("{w}: {shown}"));
    assert!(at("code") < at("files") && at("files") < at("shell"), "the default first: {shown}");
}

#[test]
fn a_project_registered_on_its_own_says_so_and_offers_an_undo() {
    let mut app = app();
    app.on_event(DomainEvent::ProjectAutoAdded {
        info: project("p1", "myrepo"),
        workspace: "main".into(),
        notes: Vec::new(),
    });
    assert!(app.project("p1").is_some());
    let t = app.toast.as_ref().unwrap();
    assert_eq!(t.text, "registered myrepo in main · C-q u undo");
    assert!(matches!(
        &t.offer,
        Some(Offer { then: Then::Send(req, _), .. })
            if matches!(**req, Request::ProjectRemove { release: true, .. })
    ));
    // `C-q u` takes it (the request goes to the daemon) and clears the message.
    let act = app.keymap.lookup(Table::Prefix, KeyEvent::char('u')).cloned().unwrap();
    app.run(&act);
    assert!(app.toast.is_none());
    app.run(&act);
    assert_eq!(app.toast.as_ref().unwrap().text, "nothing to undo or fix right now");
}

#[test]
fn with_no_project_an_action_carries_on_once_one_is_added() {
    let mut app = app();
    // `N` with no project asks for one; once it's added and its checkout is known, `N`
    // goes on as if it had been there all along.
    app.run(&Command { action: "worktree.new", arg: None });
    assert!(app.overlay.is_none(), "the picker opens once discovery answers");
    app.projects.push(project("p1", "myrepo"));
    app.after_add = Some(("p1".into(), AfterAdd::Run("worktree.new")));
    app.try_after_add();
    assert!(app.after_add.is_some(), "waits for the project's main checkout");
    app.on_event(DomainEvent::WorktreeUpdated { info: root("p1") });
    assert!(app.after_add.is_none());
    match &app.overlay {
        Some(Overlay::Form(f)) => {
            assert_eq!(f.get("where"), "new:p1");
            assert!(f.title.contains("myrepo"), "{}", f.title);
        }
        _ => panic!("the new-worktree form, in the new project"),
    }
    // The wizard's "where" offers adding one when there's none (after "here").
    app.overlay = None;
    app.projects.clear();
    app.worktrees.clear();
    app.open_targets(Wizard::default());
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!() };
    let labels: Vec<&str> =
        (0..palette.filtered.len()).map(|i| palette.item(i).label.as_str()).collect();
    assert_eq!(labels, ["here", "+ add a project…"]);
}

fn key(app: &mut App, code: KeyCode, mods: Mods) {
    app.overlay_key(KeyEvent::new(code, mods));
}

/// A project, its main checkout, and the workspace `main` holding it.
fn with_project(app: &mut App) {
    app.projects.push(project("p1", "myrepo"));
    app.worktrees.push(root("p1"));
    app.workspaces.push(
        serde_json::from_value(serde_json::json!({
            "id": "w", "name": "main", "profile": "default", "projects": ["p1"],
            "notify": "all", "created_ms": 0,
        }))
        .unwrap(),
    );
}

#[test]
fn an_agent_pane_header_names_the_model_once_the_agent_said() {
    let mut app = app();
    let mut agent = session("fixer");
    agent.kind = SessionKind::Agent;
    agent.agent = Some("claude".into());
    app.panes.get_mut(&1).unwrap().session = Some(agent.id);
    app.sessions = vec![agent.clone()];
    let shown = screen(&app);
    assert!(!shown.contains("opus"), "no model yet, none shown: {shown}");
    agent.model = Some("claude-opus-5-5".into());
    app.sessions = vec![agent.clone()];
    let shown = screen(&app);
    assert!(shown.contains("fixer · claude opus 5.5"), "{shown}");
    // A shell has no model to show, whatever it carries.
    agent.kind = SessionKind::Shell;
    app.sessions = vec![agent];
    assert!(!screen(&app).contains("opus 5.5"));
}

#[test]
fn the_task_box_names_the_work_after_what_you_type() {
    let mut app = app();
    with_project(&mut app);
    app.run(&Command { action: "session.new", arg: None });
    let shown = screen(&app);
    assert!(shown.contains("What should it do?"), "{shown}");
    assert!(
        shown.contains("→ claude · new worktree in myrepo · a random name"),
        "an empty ⏎ is the old n ⏎ ⏎: {shown}"
    );
    typed(&mut app, "Fix the flaky test in tests/api.rs");
    let shown = screen(&app);
    assert!(shown.contains("→ fix-flaky-test · claude · new worktree in myrepo"), "{shown}");
    // A worktree by that name exists: the next free one.
    let mut taken = root("p1");
    taken.id = "w2".into();
    taken.name = "fix-flaky-test".into();
    taken.is_root = false;
    app.worktrees.push(taken);
    assert!(screen(&app).contains("→ fix-flaky-test-2 ·"));
    // Tab edits the name: it starts from the suggestion and stops following the prompt.
    key(&mut app, KeyCode::Tab, Mods::NONE);
    typed(&mut app, "\x08\x08");
    typed(&mut app, "-x");
    assert!(screen(&app).contains("→ fix-flaky-test-x ·"), "{}", screen(&app));
    key(&mut app, KeyCode::Tab, Mods::NONE);
    typed(&mut app, " now");
    assert!(screen(&app).contains("→ fix-flaky-test-x ·"), "the edited name stays");
    // A space in the name becomes -; what no character fixes says why, and ⏎ keeps the box.
    key(&mut app, KeyCode::Tab, Mods::NONE);
    typed(&mut app, " y");
    assert!(screen(&app).contains("→ fix-flaky-test-x-y ·"), "{}", screen(&app));
    typed(&mut app, ".");
    assert!(screen(&app).contains("✗ name:"), "{}", screen(&app));
    key(&mut app, KeyCode::Enter, Mods::NONE);
    assert!(matches!(app.overlay, Some(Overlay::Task { .. })));
    // C-o: every option on one form, what was typed carried along (SPEC §11.5a).
    key(&mut app, KeyCode::Char { c: 'o' }, Mods(Mods::CTRL));
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the session form") };
    assert_eq!(f.get("prompt"), "Fix the flaky test in tests/api.rs now");
    assert_eq!(f.get("name"), "fix-flaky-test-x-y.");
    assert_eq!(f.get("agent"), "claude");
    assert_eq!(f.get("where"), "wt:p1-root", "the project in context's main checkout");
    assert_eq!(f.get("delivery"), "draft", "the task is left in the agent's box by default");
    assert_eq!(f.get("private"), "", "Private is on the form, off unless `kb.private`");
    // The bad name is said on ⏎; fixed, ⏎ creates the worktree with every option.
    key(&mut app, KeyCode::Enter, Mods::NONE);
    assert!(matches!(&app.overlay, Some(Overlay::Form(f)) if f.error.is_some()));
    typed(&mut app, "\x08");
    let Some(Overlay::Form(f)) = &mut app.overlay else { panic!() };
    f.choose("where", "new:p1");
    f.choose("setup", "");
    f.choose("private", "yes");
    if let Some(crate::form::Field { kind: crate::form::Kind::Text { value, .. }, .. }) =
        f.fields.iter_mut().find(|x| x.key == "base")
    {
        *value = "origin/dev".into();
    }
    while app.rx.try_recv().is_ok() {}
    key(&mut app, KeyCode::Enter, Mods::NONE);
    let mut spec = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::PreCreate(s, _), _) = m {
            spec = Some(s);
        }
    }
    let spec = spec.expect("the worktree, asked for");
    assert_eq!(spec.name.as_deref(), Some("fix-flaky-test-x-y"));
    assert_eq!(spec.base.as_deref(), Some("origin/dev"));
    assert!(!spec.setup, "setup unticked");
    assert_eq!(spec.agent.as_deref(), Some("claude"));
    assert_eq!(spec.private, Some(true), "the form's Private switch (SPEC §25.7a)");
    assert!(spec.draft, "typed in the agent's box, not sent");
}

#[test]
fn the_form_offers_the_checkout_first_then_worktrees_then_a_new_one() {
    let mut app = app();
    with_project(&mut app);
    app.projects.push(project("p2", "other"));
    let mut other = root("p2");
    other.project_slug = "other".into();
    app.worktrees.push(other);
    let mut side = root("p1");
    side.id = "w-side".into();
    side.name = "side".into();
    side.is_root = false;
    let mut aaa = side.clone();
    aaa.id = "w-aaa".into();
    aaa.name = "aaa".into();
    app.worktrees.push(side);
    app.worktrees.push(aaa);
    let places = |app: &App| -> Vec<String> {
        let Some(Overlay::Form(f)) = &app.overlay else { panic!("the form") };
        let crate::form::Kind::Choice { options, .. } =
            &f.fields.iter().find(|x| x.key == "where").unwrap().kind
        else {
            panic!()
        };
        options.iter().map(|o| o.0.clone()).collect()
    };
    // From a worktree: its project's checkout first (and chosen), the worktree in context
    // next, the project's others, a new one; then the other project; here last.
    app.open_session_form(Wizard {
        project: Some("p1".into()),
        worktree: Some("w-side".into()),
        ..Wizard::default()
    });
    assert_eq!(
        places(&app),
        ["wt:p1-root", "wt:w-side", "wt:w-aaa", "new:p1", "wt:p2-root", "new:p2", ""]
    );
    let Some(Overlay::Form(f)) = &app.overlay else { panic!() };
    assert_eq!(f.get("where"), "wt:p1-root");
    // The other project in context puts it first.
    app.open_session_form(Wizard { project: Some("p2".into()), ..Wizard::default() });
    assert_eq!(places(&app)[..2], ["wt:p2-root", "new:p2"]);
    let Some(Overlay::Form(f)) = &app.overlay else { panic!() };
    assert_eq!(f.get("where"), "wt:p2-root");
    // Nothing in context: here is chosen, as before.
    app.open_session_form(Wizard::default());
    let Some(Overlay::Form(f)) = &app.overlay else { panic!() };
    assert_eq!(f.get("where"), "");
    // The wizard's own step lists the same way: checkout, worktrees, then "+ new".
    app.open_targets(Wizard { project: Some("p1".into()), ..Wizard::default() });
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!() };
    let labels: Vec<&str> =
        (0..palette.filtered.len()).map(|i| palette.item(i).label.as_str()).collect();
    assert_eq!(labels[0], "p1/@root");
    let new = labels.iter().position(|l| l.starts_with("+ new worktree")).unwrap();
    assert!(new >= 3 && new < labels.iter().position(|l| l.starts_with("p2")).unwrap_or(99));
}

#[test]
fn the_task_box_types_a_draft_unless_first_prompt_says_send() {
    let mut app = app();
    with_project(&mut app);
    let started = |app: &mut App| {
        while app.rx.try_recv().is_ok() {}
        let w = Wizard { project: Some("p1".into()), ..Wizard::default() };
        app.start_task("fix it".into(), None, w);
        let mut got = None;
        while let Ok(m) = app.rx.try_recv() {
            if let AppMsg::Reply(Pending::PreCreate(s, _), _) = m {
                got = Some(s);
            }
        }
        got.expect("the worktree, asked for")
    };
    let spec = started(&mut app);
    assert_eq!(spec.prompt.as_deref(), Some("fix it"));
    assert!(spec.draft, "the default is a draft");
    app.config.ui.first_prompt = ptyro_core::config::FirstPrompt::Send;
    assert!(!started(&mut app).draft, "send: as before");
}

fn profile_info(name: &str) -> ProfileInfo {
    serde_json::from_value(serde_json::json!({
        "name": name, "label": name, "defined": name != "default", "isolate": true,
        "dirs": {}, "vars": [],
    }))
    .unwrap()
}

#[test]
fn a_new_workspace_picks_its_profile_and_can_make_one_on_the_way() {
    let mut app = app();
    app.profiles = vec![profile_info("default"), profile_info("cl")];
    app.picked(Target::NewWorkspace, Purpose::Workspace);
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the form") };
    // The suggested name is the profile without a workspace, and that profile is chosen.
    assert_eq!(f.or_suggested("name"), "cl");
    assert_eq!(f.get("profile"), "cl");
    assert_eq!(f.get("notify"), "all");
    // Another name, and a profile that doesn't exist yet: made first, then back here.
    typed(&mut app, "acme\t");
    let Some(Overlay::Form(f)) = &mut app.overlay else { panic!() };
    f.choose("profile", crate::form::NEW_PROFILE);
    typed(&mut app, "\n");
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the profile form") };
    assert_eq!(f.title, "New profile");
    assert_eq!(f.get("name"), "acme", "named like the workspace");
    typed(&mut app, "\tAcme Corp\n");
    assert_eq!(
        app.last_cli.as_deref(),
        Some(&["profile", "new", "--label", "Acme Corp", "--", "acme"].map(String::from)[..])
    );
    assert!(app.after_profile.is_some(), "waits for it to show up");
    app.overlay = None;
    app.profiles.push(profile_info("acme"));
    app.profiles_arrived();
    assert_eq!(
        app.last_cli.as_deref(),
        Some(&["profile", "login", "acme", "claude"].map(String::from)[..]),
        "then logged in"
    );
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the workspace form, back") };
    assert_eq!(f.get("name"), "acme");
    assert_eq!(f.get("profile"), "acme", "the new profile, chosen");
    while app.rx.try_recv().is_ok() {}
    typed(&mut app, "\n");
    let mut made = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::WorkspaceMade(n), _) = m {
            made = Some(n);
        }
    }
    assert_eq!(made.as_deref(), Some("acme"));
}

#[test]
fn a_projects_workspaces_are_ticked_and_saved_as_changes() {
    let mut app = app();
    with_project(&mut app);
    let mut side = app.workspaces[0].clone();
    side.name = "side".into();
    side.id = "ws-side".into();
    side.projects.clear();
    app.workspaces.push(side);
    let p = app.projects[0].clone();
    app.open_project_workspaces(&p);
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the form") };
    assert_eq!(f.get("workspaces"), "main", "ticked where it is");
    assert_eq!(f.verb, "save");
    // Tick side too (→ to it, space): one request, to add it there; main is left alone.
    typed(&mut app, " ");
    assert!(
        matches!(&app.overlay, Some(Overlay::Form(f)) if f.get("workspaces").is_empty()),
        "space unticked main"
    );
    typed(&mut app, " ");
    key(&mut app, KeyCode::Right, Mods::NONE);
    typed(&mut app, " ");
    let Some(Overlay::Form(f)) = &app.overlay else { panic!() };
    assert_eq!(f.get("workspaces"), "main,side");
    while app.rx.try_recv().is_ok() {}
    typed(&mut app, "\n");
    let mut asked = 0;
    while let Ok(m) = app.rx.try_recv() {
        if matches!(m, AppMsg::Reply(Pending::Done(_), _)) {
            asked += 1;
        }
    }
    assert!(app.overlay.is_none());
    assert_eq!(asked, 1, "only side changed");
    assert!(
        app.toast.as_ref().is_some_and(|t| t.text.contains("main, side")),
        "{:?}",
        app.toast.as_ref().map(|t| &t.text)
    );
}

#[test]
fn a_row_shown_twice_keeps_the_copy_nearest_where_it_was() {
    let rows = vec![
        Row::Workspace("main".into()),
        Row::Project("p".into()),
        Row::Workspace("side".into()),
        Row::Project("p".into()),
    ];
    let p = Row::Project("p".into());
    assert_eq!(anchor_index(&rows, Some(&p), 3), 3);
    assert_eq!(anchor_index(&rows, Some(&p), 1), 1);
    assert_eq!(anchor_index(&rows, Some(&p), 0), 1);
}

#[test]
fn create_dialogs_offer_a_name_that_enter_takes() {
    let mut app = app();
    with_project(&mut app);
    app.run(&Command { action: "worktree.new", arg: None });
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the form") };
    let offered = f.get("name");
    assert!(!offered.is_empty(), "a free name, already in it");
    assert_eq!(f.get("where"), "new:p1");
    let shown = screen(&app);
    assert!(shown.contains(&offered) && shown.contains("⏎ start"), "{shown}");
    // A workspace: a profile's name, else workspace-2.
    app.overlay = None;
    app.picked(Target::NewWorkspace, Purpose::Workspace);
    assert!(screen(&app).contains("workspace-2"));
}

#[test]
fn a_title_shows_where_people_read_and_rename_can_switch_to_it() {
    let mut app = app();
    let mut s = session("fix-flaky-test");
    s.title = Some("Fix the flaky test in tests/api.rs".into());
    s.window_title = Some("fix-flaky-test".into());
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    app.sessions = vec![s.clone()];
    let shown = screen(&app);
    assert!(!shown.contains("task Fix the flaky"), "no title line in the row: {shown}");
    assert!(shown.contains("· Fix the flaky test in tests/api.rs"), "the header: {shown}");
    // A window title alone isn't a title.
    let mut w = session("plain");
    w.title = Some("vim".into());
    w.window_title = Some("vim".into());
    assert_eq!(crate::ui::session_title(&w), None);
    // `,` renames; C-t there edits the title instead, filled with it.
    app.run(&Command { action: "session.rename", arg: None });
    key(&mut app, KeyCode::Char { c: 't' }, Mods(Mods::CTRL));
    assert_eq!(prompt_text(&app), Some("Fix the flaky test in tests/api.rs"));
    assert!(matches!(&app.overlay, Some(Overlay::Prompt { kind: PromptKind::Retitle(_), .. })));
}

#[test]
fn messages_offer_the_fix_instead_of_a_command_to_type() {
    let mut app = app();
    // An error naming a CLI command offers its TUI action.
    let o = offer_for("not trusted: review with `ptyro project trust myrepo`").unwrap();
    assert!(matches!(o.then, Then::Run(Command { action: "project.trust", .. })), "{o:?}");
    assert!(offer_for("something broke").is_none());
    let act = |app: &mut App| {
        let c = app.keymap.lookup(Table::Prefix, KeyEvent::char('u')).cloned().unwrap();
        app.run(&c);
    };
    // An unbound key: `C-q u` lists the keys.
    app.prefix = true;
    app.on_key(&crossterm::event::KeyEvent::new(
        crossterm::event::KeyCode::Char('y'),
        crossterm::event::KeyModifiers::NONE,
    ));
    assert_eq!(app.toast.as_ref().unwrap().text, "C-q y: not bound · C-q u list the keys");
    act(&mut app);
    assert!(matches!(app.overlay, Some(Overlay::Help { .. })));
    // Broadcast with nothing marked: `C-q u` goes to the sidebar to mark some.
    app.overlay = None;
    app.sessions = vec![session("a")];
    app.run(&Command { action: "broadcast", arg: None });
    act(&mut app);
    assert_eq!(app.focus, Focus::Sidebar);
}

/// BOOT9: an agent that isn't installed (a session refused for it) offers the setup
/// checklist with it ticked, on `toast.act`.
#[test]
fn a_missing_agent_offers_the_setup_checklist() {
    let mut app = app();
    let missing = ptyro_agents::locate::not_installed("codex", "codex");
    let refused = ptyro_core::Error::new(ErrorCode::NotFound, missing.clone());
    app.handle_reply(
        Pending::Spawned { split: None, spec: Box::default(), back: false },
        Err(refused),
    );
    let toast = app.toast.take().unwrap();
    assert_eq!(toast.text, format!("{missing} · C-q u set it up (the checklist)"));
    let Some(Offer { then: Then::Run(cmd), .. }) = toast.offer else { panic!("{}", toast.text) };
    assert_eq!((cmd.action, cmd.arg.as_deref()), ("app.setup", Some("codex")));
}

/// No message the TUI writes tells you to type a command (UX1.17): it offers the fix.
#[test]
fn no_toast_names_a_command_to_type() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("app.rs")];
    files.extend(std::fs::read_dir(src.join("app")).unwrap().map(|f| f.unwrap().path()));
    files.retain(|f| f.extension().is_some_and(|x| x == "rs") && !f.ends_with("tests.rs"));
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (i, l) in lines.iter().enumerate() {
            if !(l.contains("toast(") || l.contains("toast_err(") || l.contains("toast_offer(")) {
                continue;
            }
            // The call and the lines of its arguments.
            let call = lines[i..(i + 6).min(lines.len())].join(" ");
            let call = call.split(';').next().unwrap_or("");
            assert!(
                !call.contains("`ptyro ") && !call.contains(": project."),
                "{}:{}: a message names a command to type: {call}",
                file.display(),
                i + 1
            );
        }
    }
}

/// `C-q C-q` is `C-q Tab`; `C-q q` sends the prefix that was pressed to the program.
#[test]
fn the_prefix_twice_goes_to_the_sidebar_and_q_sends_it() {
    use crossterm::event::{KeyCode as CK, KeyEvent as CE, KeyModifiers as CM};
    let mut app = app();
    app.sessions = vec![session("a")];
    let ctrl = |c| CE::new(CK::Char(c), CM::CONTROL);
    app.on_key(&ctrl('q'));
    app.on_key(&ctrl('q'));
    assert_eq!(app.focus, Focus::Sidebar);
    assert!(!app.prefix, "the second press ran a command, it didn't start another");
    app.on_key(&ctrl('q'));
    app.on_key(&ctrl('q'));
    assert_eq!(app.focus, Focus::Pane, "again: back to the pane");
    app.on_key(&ctrl(' '));
    app.on_key(&CE::new(CK::Char('q'), CM::NONE));
    assert!(!app.prefix);
    assert_eq!(
        app.prefix_key.map(keymap::normalize),
        Some(keymap::normalize(KeyEvent::new(KeyCode::Char { c: ' ' }, Mods(Mods::CTRL))))
    );
    assert!(app.toast.is_none(), "q is bound: {:?}", app.toast.as_ref().map(|t| &t.text));
    assert_eq!(app.focus, Focus::Pane);
}

#[test]
fn a_pause_after_the_prefix_shows_what_each_key_does() {
    let mut app = app();
    app.prefix = true;
    app.prefix_at = Some(Instant::now());
    assert!(!screen(&app).contains("then…"), "not before the delay");
    app.prefix_at = Some(Instant::now() - Duration::from_secs(1));
    let shown = screen(&app);
    assert!(shown.contains("C-q then…"), "{shown}");
    for want in ["n a task", "a who needs you", "L library", ". its actions", "? all keys"] {
        assert!(shown.contains(want), "{want}: {shown}");
    }
    // Rebinding shows: `y` now zooms.
    let mut config = Config::default();
    config.keys.insert("y".into(), "pane.zoom".into());
    config.keys.insert("z".into(), "none".into());
    app.keymap = Keymap::new(&config).0;
    assert!(screen(&app).contains("y zoom"));
    app.config.ui.which_key_delay = 0;
    assert!(!screen(&app).contains("then…"), "0 turns it off");
}

#[test]
fn a_row_s_menu_lists_what_applies_and_runs_it_there() {
    let mut app = app();
    with_project(&mut app);
    let mut live = session("live");
    live.worktree = Some("p1-root".into());
    live.project = Some("p1".into());
    let mut gone = session("gone");
    gone.state = ProcessState::Exited { code: Some(1), signal: None };
    app.sessions = vec![live.clone(), gone.clone()];
    let live_actions = app.row_actions(&Row::Session(live.id));
    assert!(live_actions.contains(&"session.stop") && live_actions.contains(&"session.events"));
    assert!(!live_actions.contains(&"session.restart"));
    let gone_actions = app.row_actions(&Row::Session(gone.id));
    assert!(gone_actions.contains(&"session.restart") && !gone_actions.contains(&"session.kill"));
    assert!(!app.row_actions(&Row::Worktree("p1-root".into())).contains(&"worktree.remove"));
    // Right-click a row: its menu, keys shown; pick one and it runs on that row.
    let lines = sidebar(&app);
    let y = lines.iter().position(|l| l.contains("gone")).unwrap() as u16;
    use crossterm::event::{MouseButton, MouseEventKind as K};
    app.on_mouse(&mouse(K::Down(MouseButton::Right), 3, y));
    let shown = screen(&app);
    assert!(shown.contains("Session gone") && shown.contains("session.restart"), "{shown}");
    assert!(shown.contains("C-q C-r"), "with its key: {shown}");
    app.overlay = None;
    app.focus = Focus::Pane;
    app.panes.get_mut(&1).unwrap().session = Some(live.id);
    app.run(&Command { action: "row.menu", arg: None });
    assert!(screen(&app).contains("Session live"), "in the pane: the focused session's");
}

/// Stop, kill, and stop and remove each ask first while `ui.confirm_kill` is on (the web does
/// the same), and none asks once it is off. An ended session is removed without asking.
#[test]
fn confirm_kill_asks_before_stop_kill_and_stop_and_remove() {
    for action in ["session.stop", "session.kill", "session.remove"] {
        let mut app = app();
        let live = session("live");
        app.sessions = vec![live.clone()];
        app.session_action(action, live.id);
        let Some(Overlay::Confirm { text, .. }) = &app.overlay else {
            panic!("{action} didn't ask: {:?}", app.overlay.is_some())
        };
        assert!(text.contains("live"), "{text}");
        // The web's sentence, word for word.
        let said = match action {
            "session.stop" => ptyro_core::removal::STOP,
            "session.kill" => ptyro_core::removal::KILL,
            _ => ptyro_core::removal::STOP_REMOVE,
        };
        assert!(text.contains(said), "{text}");
        assert!(!app.stopping.contains(&live.id), "{action} waits for the answer");

        app.overlay = None;
        app.config.ui.confirm_kill = false;
        app.session_action(action, live.id);
        assert!(app.overlay.is_none(), "{action} asked with confirm_kill off");
        assert!(app.stopping.contains(&live.id), "{action} ran");
    }
    let mut app = app();
    let mut gone = session("gone");
    gone.state = ProcessState::Exited { code: Some(0), signal: None };
    app.sessions = vec![gone.clone()];
    app.session_action("session.remove", gone.id);
    assert!(app.overlay.is_none(), "an ended session is removed without asking");
    let actions = app.row_actions(&Row::Session(gone.id));
    assert!(actions.contains(&"session.remove") && !actions.contains(&"session.stop"));
    // Kill never forgets: on an ended session it says it isn't running and offers remove.
    app.session_action("session.kill", gone.id);
    let t = app.toast.as_ref().unwrap();
    assert!(t.text.contains("isn't running") && t.offer.is_some(), "{}", t.text);
    // … for that session, wherever the selection goes before it's taken.
    let named = matches!(&t.offer, Some(Offer { then: Then::Run(Command { action: "session.remove", arg: Some(a) }), .. }) if *a == gone.id.full());
    assert!(named, "{:?}", t.offer);
    assert!(app.overlay.is_none());
    // A dormant one can be resumed: removing it asks.
    let mut dormant = session("sleepy");
    dormant.state = ProcessState::Dormant;
    app.sessions.push(dormant.clone());
    app.session_action("session.remove", dormant.id);
    let Some(Overlay::Confirm { text, .. }) = &app.overlay else { panic!("didn't ask") };
    assert!(text.contains(ptyro_core::removal::DORMANT), "{text}");
}

/// A refusal's "Stop and remove" asks first, as the action does (`ui.confirm_kill`).
#[test]
fn a_refusal_s_stop_and_remove_asks_first() {
    let mut app = app();
    let live = session("live");
    app.sessions = vec![live.clone()];
    let req = Request::Remove { addr: live.id.full(), stop: true };
    app.toast_offer(
        "live is still running",
        true,
        Offer { label: "stop and remove".into(), then: Then::Send(Box::new(req), String::new()) },
    );
    app.run(&Command { action: "toast.act", arg: None });
    let Some(Overlay::Confirm { text, .. }) = &app.overlay else { panic!("didn't ask") };
    assert!(text.contains(ptyro_core::removal::STOP_REMOVE), "{text}");
    assert!(!app.stopping.contains(&live.id));
}

/// A refusal's way through (SPEC §6.6) is a button: the same request with it said.
#[test]
fn a_refusal_s_fix_becomes_a_button() {
    use ptyro_core::error::Again;
    let mut app = app();
    let req = Request::Remove { addr: "x".into(), stop: false };
    let e = Error::conflict("x is still running: stop it first")
        .with_fix(Again::Stop, "Stop and remove");
    let retry = req.with_fix(&e.fix.as_ref().unwrap().again).unwrap();
    app.on_reply(AppMsg::Refused(Pending::Done(String::new()), e, Box::new(retry)));
    let t = app.toast.as_ref().unwrap();
    assert!(t.text.contains("stop it first"), "{}", t.text);
    let Some(Offer { label, then: Then::Send(req, _) }) = &t.offer else { panic!("no button") };
    assert_eq!(label, "stop and remove");
    assert!(matches!(**req, Request::Remove { stop: true, .. }));
    // Without one, its words still decide (or nothing is offered).
    let mut app = self::app();
    app.on_reply(AppMsg::Reply(Pending::Done(String::new()), Err(Error::conflict("nope"))));
    assert!(app.toast.as_ref().unwrap().offer.is_none());
}

#[test]
fn the_status_bar_hints_what_to_do_with_what_s_selected() {
    let mut app = app();
    let mut asker = session("asker");
    status(&mut asker, AgentStatus::Blocked, Some("permission"), Some("Bash: rm"));
    let mut gone = session("gone");
    gone.state = ProcessState::Exited { code: Some(0), signal: None };
    app.sessions = vec![asker.clone(), gone.clone()];
    app.panes.get_mut(&1).unwrap().session = Some(asker.id);
    assert_eq!(app.context_hint().as_deref(), Some("C-q p answer it"));
    assert!(screen(&app).contains("C-q p answer it"));
    // In the sidebar, its own keys (no prefix).
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let i = rows.iter().position(|r| *r == Row::Session(gone.id)).unwrap();
    app.set_sel(&rows, i);
    assert_eq!(app.context_hint().as_deref(), Some("R restart · x remove"));
}

#[test]
fn the_palette_finds_worktrees_projects_and_scripts_too() {
    let mut app = app();
    with_project(&mut app);
    app.run(&Command { action: "palette", arg: None });
    typed(&mut app, "worktree p1");
    assert!(screen(&app).contains("worktree p1/@root"), "{}", screen(&app));
    key(&mut app, KeyCode::Char { c: 'u' }, Mods(Mods::CTRL));
    typed(&mut app, "project my");
    assert!(screen(&app).contains("project myrepo"), "{}", screen(&app));
    key(&mut app, KeyCode::Char { c: 'u' }, Mods(Mods::CTRL));
    // Scripts arrive after it opened, and the query applies to them.
    typed(&mut app, "dev");
    let scripts: ScriptsInfo = serde_json::from_value(serde_json::json!({
        "project": "myrepo", "text": "", "trusted": true, "fingerprint": "f",
        "names": ["setup", "run:dev"],
    }))
    .unwrap();
    app.on_reply(AppMsg::Reply(
        Pending::PaletteScripts("p1-root".into()),
        Ok(Reply::Scripts { scripts }),
    ));
    let shown = screen(&app);
    assert!(shown.contains("script dev") && shown.contains("run it in p1/@root"), "{shown}");
    // A project: selected in the sidebar.
    app.overlay = None;
    app.picked(Target::Project("p1".into()), Purpose::Palette);
    assert_eq!(app.focus, Focus::Sidebar);
    assert_eq!(app.selected_row(), Some(Row::Project("p1".into())));
}

fn feature(app: &mut App) -> WorktreeInfo {
    let mut w = root("p1");
    w.id = "p1-feat".into();
    w.name = "feat".into();
    w.is_root = false;
    w.branch = Some("ptyro/feat".into());
    app.worktrees.push(w.clone());
    w
}

/// The palette lists the built-in themes; one pick switches to it and keeps it in the
/// config (`ui.theme`), as the settings panel would.
#[test]
fn a_theme_picked_in_the_palette_is_switched_to_and_kept() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| h.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let area = Rect::new(0, 0, 100, 30);
    let mut app =
        App::new(Options::default(), connect, paths.clone(), Config::default(), false, area);
    app.open_palette();
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!("the palette") };
    let themes: Vec<(&str, &str)> = (0..palette.filtered.len())
        .map(|i| palette.item(i))
        .filter(|it| matches!(it.target, Target::Theme(_)))
        .map(|it| (it.label.as_str(), it.detail.as_str()))
        .collect();
    assert_eq!(
        themes,
        [
            ("theme ptyro-dark", "the theme in use"),
            ("theme ptyro-light", "switch to it (kept as ui.theme)"),
            ("theme high-contrast", "switch to it (kept as ui.theme)"),
        ]
    );
    app.overlay = None;
    app.picked(Target::Theme("ptyro-light".into()), Purpose::Palette);
    assert_eq!(app.theme_name, "ptyro-light", "switched at once");
    let file = std::fs::read_to_string(Config::path(&paths)).unwrap();
    assert!(file.contains("theme = \"ptyro-light\""), "kept: {file}");
    assert!(app.toast.as_ref().unwrap().text.starts_with("theme ptyro-light"));
}

/// The clean-up list's C-k keeps the worktree under the cursor (SPEC §10.8): it is asked of
/// the daemon and leaves the list, which stays open for the rest; the last one closes it.
#[test]
fn clean_up_keeps_a_worktree_with_c_k() {
    let mut app = app();
    with_project(&mut app);
    let a = feature(&mut app);
    let mut b = a.clone();
    (b.id, b.name) = ("p1-old".into(), "old".into());
    app.worktrees.push(b.clone());
    let entry = |w: &WorktreeInfo| ptyro_core::model::GcEntry {
        worktree: w.clone(),
        reasons: vec!["no sessions for 30 days".into()],
        bytes: None,
        bytes_partial: false,
    };
    let entries = vec![entry(&a), entry(&b)];
    app.on_reply(AppMsg::Reply(Pending::Gc, Ok(Reply::Gc { entries, scratch: Vec::new() })));
    let Some(Overlay::Picker { palette, purpose: Purpose::Gc }) = &app.overlay else {
        panic!("the clean-up list")
    };
    assert!(palette.title.contains("C-k keep it"), "{}", palette.title);
    while app.rx.try_recv().is_ok() {}
    key(&mut app, KeyCode::Char { c: 'k' }, Mods(Mods::CTRL));
    // Not connected here, so the request comes back refused: it was asked, for `a`.
    assert!(matches!(app.rx.try_recv(), Ok(AppMsg::Reply(Pending::GcKept, _))));
    let Some(Overlay::Picker { palette, purpose: Purpose::Gc }) = &app.overlay else {
        panic!("the list stays open for the rest")
    };
    let left: Vec<&Target> = (0..palette.filtered.len()).map(|i| &palette.item(i).target).collect();
    assert_eq!(left, [&Target::Worktree(b.id.clone())]);
    key(&mut app, KeyCode::Char { c: 'k' }, Mods(Mods::CTRL));
    assert!(app.overlay.is_none(), "the last one kept closes it");
}

/// Worktrees and projects are renamed from their row menu (SPEC §2.3), with the session
/// rename's live check: a taken or bad name is flagged as it is typed.
#[test]
fn worktrees_and_projects_are_renamed_with_a_live_check() {
    let mut app = app();
    with_project(&mut app);
    app.projects.push(project("p2", "lib"));
    let w = feature(&mut app);
    let mut other = w.clone();
    (other.id, other.name) = ("p1-other".into(), "other".into());
    app.worktrees.push(other);
    assert!(app.row_actions(&Row::Worktree(w.id.clone())).contains(&"worktree.rename"));
    assert!(!app.row_actions(&Row::Worktree("p1-root".into())).contains(&"worktree.remove"));
    assert!(app.row_actions(&Row::Project("p1".into())).contains(&"project.rename"));
    for a in ["worktree.rename", "project.rename"] {
        assert!(keymap::spec(a).is_some(), "{a} is in the palette");
    }

    app.focus = Focus::Sidebar;
    let select = |app: &mut App, row: Row| {
        let rows = app.rows();
        let i = rows.iter().position(|r| *r == row).unwrap();
        app.set_sel(&rows, i);
    };
    select(&mut app, Row::Worktree(w.id.clone()));
    app.run(&Command { action: "worktree.rename", arg: None });
    assert_eq!(prompt_text(&app), Some("feat"));
    assert!(screen(&app).contains("⏎ ok (unchanged)"), "{}", screen(&app));
    let kind = PromptKind::RenameWorktree(w.id.clone());
    assert_eq!(app.prompt_check(&kind, "other"), Err("p1/other exists".into()));
    assert!(app.prompt_check(&kind, "a/b").is_err(), "the daemon's rule");
    assert!(app.prompt_check(&kind, "login-fix").is_ok());
    // Typed: what a name can't hold is replaced, as in every name prompt.
    typed(&mut app, "\x08\x08\x08\x08Login Fix");
    let want = ptyro_core::names::typed("Login Fix");
    assert_eq!(prompt_text(&app), Some(want.as_str()));
    typed(&mut app, "\n");
    assert!(app.overlay.is_none(), "sent");

    // The main checkout is always @root: renaming it asks for its title only.
    select(&mut app, Row::Worktree("p1-root".into()));
    app.run(&Command { action: "worktree.rename", arg: None });
    assert!(matches!(
        &app.overlay,
        Some(Overlay::Prompt { kind: PromptKind::RetitleWorktree(_), .. })
    ));
    app.overlay = None;

    select(&mut app, Row::Project("p1".into()));
    app.run(&Command { action: "project.rename", arg: None });
    assert_eq!(prompt_text(&app), Some("myrepo"));
    let kind = PromptKind::RenameProject("p1".into());
    assert_eq!(app.prompt_check(&kind, "myrepo"), Ok(Some("unchanged".into())));
    assert_eq!(app.prompt_check(&kind, "lib"), Err("a project named lib exists".into()));
    assert!(app.prompt_check(&kind, "web").is_ok());
    // A slug is `[a-z0-9-]`, as the daemon refuses: `_` is marked, Tab offers `-`.
    assert!(app.prompt_check(&kind, "my_web").is_err());
    assert_eq!(kind.fit("My Web_2"), "my-web-2");
    assert_eq!(kind.tidy("my_web").as_deref(), Some("my-web"));
}

/// A project's row menu offers moving it, taking it out of this workspace and forgetting it
/// (`project.move`, `project.leave`, `project.remove`, once palette-only). One whose main
/// checkout is gone is marked in the sidebar, its hint says so, and its menu leads with
/// finding it, then forgetting it (SPEC §10.1).
#[test]
fn a_project_moves_and_a_missing_one_says_so() {
    let mut app = app();
    with_project(&mut app);
    let menu = app.row_actions(&Row::Project("p1".into()));
    for a in ["project.move", "project.leave", "project.remove"] {
        assert!(menu.contains(&a), "{a} in {menu:?}");
        assert!(keymap::spec(a).is_some(), "{a} is in the palette");
    }
    assert!(!app.project_missing("p1"));
    assert!(!screen(&app).contains("missing"));

    // Its main checkout is gone.
    app.worktrees[0].state = ptyro_core::model::WorktreeState::Missing;
    assert!(app.project_missing("p1"));
    let menu = app.row_actions(&Row::Project("p1".into()));
    assert_eq!(&menu[..2], ["project.move", "project.remove"], "{menu:?}");
    assert!(!menu.contains(&"worktree.new"), "nothing starts where there's nothing");
    let shown = screen(&app);
    assert!(shown.contains("myrepo missing"), "{shown}");
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let i = rows.iter().position(|r| *r == Row::Project("p1".into())).unwrap();
    app.set_sel(&rows, i);
    let hint = app.context_hint().unwrap();
    assert!(
        hint.contains("its directory is gone") && hint.contains("move it, or forget it"),
        "{hint}"
    );

    // ptyro found where it went: said once, the move one key away, and on its row.
    let mut found = project("p1", "myrepo");
    found.moved_to = Some("/Volumes/X/dev/myrepo".into());
    app.on_event(DomainEvent::ProjectUpdated { info: found.clone() });
    let t = app.toast.as_ref().expect("said");
    assert!(
        t.text.starts_with("myrepo seems to have moved to /Volumes/X/dev/myrepo"),
        "{}",
        t.text
    );
    assert!(matches!(
        &t.offer,
        Some(Offer { then: Then::Send(req, _), .. })
            if matches!(&**req, Request::ProjectMove { addr, path } if addr == "p1" && path == std::path::Path::new("/Volumes/X/dev/myrepo"))
    ));
    app.toast = None;
    app.on_event(DomainEvent::ProjectUpdated { info: found });
    assert!(app.toast.is_none(), "said once");
    assert!(screen(&app).contains("myrepo missing →?"));
    assert!(app.context_hint().unwrap().starts_with("moved to /Volumes/X/dev/myrepo? "));

    // `project.move`: the form, the place found filled in; ⏎ sends the move.
    app.run(&Command { action: "project.move", arg: None });
    let Some(Overlay::Form(f)) = &app.overlay else { panic!("the move form") };
    assert_eq!(f.make, crate::form::Make::ProjectMove("p1".into()));
    assert_eq!(f.get("path"), "/Volumes/X/dev/myrepo");
    while app.rx.try_recv().is_ok() {}
    typed(&mut app, "\n");
    assert!(app.overlay.is_none(), "sent");
    assert!(matches!(app.rx.try_recv(), Ok(AppMsg::Reply(Pending::Moved(s), _)) if s == "myrepo"));

    // The doctor's finding opens the same form.
    let check = crate::health::Check {
        section: "projects".into(),
        name: "myrepo".into(),
        level: "warn".into(),
        text: "myrepo's directory (/r/myrepo) is gone: if you moved it, `ptyro project move myrepo NEWPATH`".into(),
    };
    let f = crate::health::finding(&check).unwrap();
    assert_eq!(f.fix, Some(crate::health::Fix::Move("myrepo".into())), "never NEWPATH run as is");
}

/// Renaming something mirrored from another machine (MM1.B) types and checks the name it
/// has there: `laptop2:app` is offered as `app`, never as `laptop2_app`.
#[test]
fn a_mirrored_thing_is_renamed_by_its_own_name() {
    let mut app = app();
    let mirrored = |id: &str, slug: &str| ProjectInfo {
        machine: Some("laptop2".into()),
        ..project(id, &format!("laptop2:{slug}"))
    };
    app.projects = vec![project("p1", "lib"), mirrored("m1", "app"), mirrored("m2", "tool")];
    let kind = PromptKind::RenameProject("m1".into());
    assert_eq!(app.prompt_check(&kind, "app"), Ok(Some("unchanged".into())));
    assert!(app.prompt_check(&kind, "lib").is_ok(), "this machine's lib is another one");
    assert_eq!(app.prompt_check(&kind, "tool"), Err("a project named tool exists".into()));
    app.workspaces.push(
        serde_json::from_value(serde_json::json!({
            "id": "w", "name": "laptop2:work", "profile": "default", "projects": [],
            "notify": "all", "created_ms": 0, "machine": "laptop2",
        }))
        .unwrap(),
    );
    app.workspace = "laptop2:work".into();
    app.run(&Command { action: "workspace.rename", arg: None });
    assert_eq!(prompt_text(&app), Some("work"));
    let ws = PromptKind::RenameWorkspace("laptop2:work".into());
    assert_eq!(app.prompt_check(&ws, "work"), Ok(Some("unchanged".into())));
    let mut s = session("laptop2:fixer");
    s.machine = Some("laptop2".into());
    app.sessions = vec![s.clone()];
    app.overlay = None;
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    app.run(&Command { action: "session.rename", arg: None });
    assert_eq!(prompt_text(&app), Some("fixer"));
    assert_eq!(app.prompt_check(&PromptKind::Rename(s.id), "fixer"), Ok(Some("unchanged".into())));
}

#[test]
fn cleaning_up_a_worktree() {
    let mut app = app();
    with_project(&mut app);
    let w = feature(&mut app);
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let i = rows.iter().position(|r| *r == Row::Worktree(w.id.clone())).unwrap();
    app.set_sel(&rows, i);
    assert!(app.context_hint().unwrap().contains("start a task here"));
    // `x` removes it (asking first); `F`, `D` and `Q` do nothing any more.
    let x = app.keymap.lookup(Table::Nav, KeyEvent::char('x')).cloned().unwrap();
    app.run(&x);
    assert!(
        matches!(
            &app.overlay,
            Some(Overlay::Confirm { action: Confirmed::RemoveWorktree { .. }, .. })
        ),
        "remove, asked first"
    );
    for k in ['F', 'D'] {
        assert!(app.keymap.lookup(Table::Nav, KeyEvent::char(k)).is_none(), "{k} is unbound");
    }
    for k in ['D', 'Q'] {
        assert!(app.keymap.lookup(Table::Prefix, KeyEvent::char(k)).is_none(), "{k} is unbound");
    }
    // A removal that would lose work says what, and offers removing anyway or keeping it.
    app.overlay = None;
    app.on_reply(AppMsg::Reply(
        Pending::Removed(w.id.clone()),
        Err(Error::new(ErrorCode::DirtyWorktree, "refusing to remove p1/feat")
            .with_fix(ptyro_core::error::Again::Force, "Remove anyway")),
    ));
    let shown = screen(&app);
    assert!(shown.contains("y: remove it anyway") && shown.contains("n: keep it"), "{shown}");
    assert!(!shown.contains("archive"), "{shown}");
    key(&mut app, KeyCode::Char { c: 'n' }, Mods::NONE);
    assert!(app.overlay.is_none(), "kept: nothing went out");
    // The row menu has them all, the companion shell too.
    let actions = app.row_actions(&Row::Worktree(w.id.clone()));
    assert!(!actions.iter().any(|a| a.contains("archive")), "{actions:?}");
    for a in ["worktree.remove", "shell.drawer", "shell.new"] {
        assert!(actions.contains(&a) && keymap::spec(a).is_some(), "{a}");
    }
}

#[test]
fn prs_and_issues_are_recognised_in_text() {
    assert_eq!(work_source("https://github.com/acme/app/pull/123"), Some((Some(123), None)));
    assert_eq!(work_source("https://github.com/acme/app/pull/123/files"), Some((Some(123), None)));
    assert_eq!(
        work_source("https://github.com/acme/app/issues/45"),
        Some((None, Some("https://github.com/acme/app/issues/45".into())))
    );
    assert_eq!(work_source("pr 7"), Some((Some(7), None)));
    assert_eq!(work_source("PR #7"), Some((Some(7), None)));
    assert_eq!(work_source("issue 9"), Some((None, Some("9".into()))));
    assert_eq!(work_source("fix the pr template"), None);
    assert_eq!(work_source("pr seven"), None);
}

#[test]
fn work_can_come_from_a_pr_or_a_branch() {
    let mut app = app();
    with_project(&mut app);
    // The task box takes a pasted PR.
    app.run(&Command { action: "session.new", arg: None });
    typed(&mut app, "https://github.com/acme/app/pull/12");
    assert!(screen(&app).contains("→ pr-12 · claude · PR #12's branch, in a new worktree"));
    // The wizard's "where": a PR or issue, or a branch; never the main checkout's
    // uncommitted changes, even when it has some (taking them was removed, 2026-11-17).
    app.overlay = None;
    let st = ptyro_core::model::RepoStatus { modified: 2, ..Default::default() };
    app.worktrees[0].status = Some(st);
    app.open_targets(Wizard { project: Some("p1".into()), ..Wizard::default() });
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!() };
    let labels: Vec<&str> =
        (0..palette.filtered.len()).map(|i| palette.item(i).label.as_str()).collect();
    for want in ["+ from a PR or an issue…", "+ on an existing branch…"] {
        assert!(labels.contains(&want), "{want}: {labels:?}");
    }
    assert!(!labels.iter().any(|l| l.contains("uncommitted")), "{labels:?}");
}

#[test]
fn the_first_run_ticks_what_to_use_and_writes_the_config() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| h.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let mut app = App::new(
        Options::default(),
        connect,
        paths,
        Config::default(),
        false,
        Rect::new(0, 0, 100, 30),
    );
    use crate::onboard::{Choice, ChoiceKind, FirstRun};
    app.first_run = Some(FirstRun {
        setup: crate::setup_list::Setup::looking(None),
        only_setup: false,
        choices: vec![
            Choice {
                section: "accounts",
                label: "profile work".into(),
                detail: "claude ~/.claude-work".into(),
                on: true,
                kind: ChoiceKind::Profile("[profiles.work]\nclaude = \"~/.claude-work\"\n".into()),
            },
            Choice {
                section: "notifications",
                label: "desktop notifications".into(),
                detail: String::new(),
                on: false,
                kind: ChoiceKind::Desktop,
            },
        ],
        sel: 0,
    });
    app.first_run_repos(vec!["/src/alpha".into()]);
    let shown = screen(&app);
    assert!(shown.contains("Welcome to ptyro"), "{shown}");
    assert!(shown.contains("agents and tools: looking at what's installed…"), "{shown}");
    assert!(shown.contains("[x] profile work") && shown.contains("[ ] alpha"), "{shown}");
    // j j: past the repository to notifications; Space ticks it; ⏎ writes the config.
    let k = |app: &mut App, code| app.first_run_key(KeyEvent::new(code, Mods::NONE));
    k(&mut app, KeyCode::Char { c: 'j' });
    k(&mut app, KeyCode::Char { c: 'j' });
    k(&mut app, KeyCode::Char { c: ' ' });
    k(&mut app, KeyCode::Enter);
    assert!(app.first_run.is_none());
    let text = std::fs::read_to_string(Config::path(&app.paths)).unwrap();
    assert!(text.contains("[profiles.work]") && text.contains("\"desktop\""), "{text}");
    assert!(app.toast.as_ref().unwrap().text.contains("1 profile(s), 0 project(s)"));
    // Still looking, so nothing installed: it says how to come back to the checklist.
    assert!(app.toast.as_ref().unwrap().text.contains("C-q U opens the setup checklist"));
}

/// BOOT2: the setup checklist is the first part of the first run: Agents, Tools and Already
/// here, each with its line; a prerequisite ticks itself with the reason; ⏎ installs what's
/// ticked in a split (`ptyro install … --confirmed`) and keeps the other choices.
#[test]
fn the_first_run_starts_with_the_setup_checklist_and_enter_installs_in_a_split() {
    let home = tempfile::tempdir().unwrap();
    let h = home.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| h.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let mut app = App::new(
        Options::default(),
        connect,
        paths,
        Config::default(),
        false,
        Rect::new(0, 0, 160, 40),
    );
    use crate::onboard::FirstRun;
    app.first_run = Some(FirstRun {
        setup: crate::setup_list::tests::one(&[("claude", "2.1.319")]),
        ..FirstRun::default()
    });
    let shown = screen_at(&app, 140);
    for want in [
        " Agents",
        "[x] Codex",
        "OpenAI's coding agent",
        "[x] Antigravity",
        "then log in",
        "[ ] OpenCode",
        " Tools",
        "[x] git",
        "asks for admin",
        " Already here",
        "✓ Claude Code",
        "your default agent",
        "⏎ install 4 and use these",
        "s not now",
    ] {
        assert!(shown.contains(want), "{want:?}:\n{shown}");
    }
    let k = |app: &mut App, code| app.first_run_key(KeyEvent::new(code, Mods::NONE));
    // Down to OpenCode (after Codex and Antigravity), Space ticks it.
    k(&mut app, KeyCode::Char { c: 'j' });
    k(&mut app, KeyCode::Char { c: 'j' });
    k(&mut app, KeyCode::Char { c: ' ' });
    let shown = screen_at(&app, 140);
    assert!(shown.contains("[x] OpenCode"), "{shown}");
    assert!(shown.contains("⏎ install 5 and use these"), "{shown}");
    k(&mut app, KeyCode::Enter);
    assert!(app.first_run.is_none());
    let words = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        app.last_cli,
        Some(words(&["install", "codex", "agy", "opencode", "git", "gh", "--confirmed"])),
        "what's ticked, as the CLI plans it"
    );
    assert!(Config::path(&app.paths).exists(), "the first run's config is written too");
}

/// BOOT5: the daemon's agents out of date (`Request::Updates`) are the badge's findings and
/// the start-up note, with the key that updates them; the fix runs `ptyro update` in a split
/// where the daemon is, one at a time like the checklist's installs; a daemon on another
/// computer is named.
#[tokio::test]
async fn the_daemons_agents_out_of_date_are_noted_and_fixed_in_a_split() {
    use ptyro_agents::updates;
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| home.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let area = Rect::new(0, 0, 100, 30);
    let mut app =
        App::new(Options::default(), connect, paths.clone(), Config::default(), false, area);
    let codex = updates::Outdated {
        id: "codex".into(),
        name: "Codex".into(),
        program: "codex".into(),
        version: "0.162.1".into(),
        latest: "0.170.0".into(),
        command: Some("curl -fsSL https://chatgpt.com/codex/install.sh | sh".into()),
        via: None,
        admin: false,
        doc: String::new(),
        path: None,
        managed: None,
        move_to: None,
    };
    // The badge's own ask: findings, no note.
    app.got_updates(vec![codex.clone()], Vec::new(), false);
    assert!(app.toast.is_none());
    // The start-up note's: the line, with the key.
    app.got_updates(vec![codex.clone()], vec![codex.clone()], true);
    let t = app.toast.take().expect("the note");
    assert_eq!(t.text, "Codex 0.170.0 is out (you have 0.162.1) · C-q u updates it");
    // The doctor's run (this computer) keeps the daemon's finding, never its own `updates`.
    let local = crate::health::Check {
        section: "updates".into(),
        name: "claude".into(),
        level: "warn".into(),
        text: "Claude Code 2.1.400 is out (you have 2.1.300): `ptyro update claude` updates it"
            .into(),
    };
    let typo = crate::health::Check {
        section: "updates".into(),
        name: "ignore".into(),
        level: "warn".into(),
        text: "updates.ignore holds \"codx\", which isn't an agent ptyro updates".into(),
    };
    app.got_health(vec![local, typo]);
    assert!(
        app.health.findings.iter().any(|f| f.what == "updates ignore"),
        "the local doctor's other updates warnings stay"
    );
    app.got_updates(Vec::new(), Vec::new(), false);
    assert!(
        app.health.findings.iter().any(|f| f.what == "updates ignore"),
        "and stay when the daemon's answer comes"
    );
    app.got_updates(vec![codex.clone()], Vec::new(), false);
    let ups: Vec<&crate::health::Finding> =
        app.health.findings.iter().filter(|f| crate::health::agent_update(f)).collect();
    assert_eq!(ups.len(), 1, "only the daemon's");
    assert_eq!(ups[0].fix, Some(crate::health::Fix::Update(vec!["codex".into()])));
    assert!(ups[0].text.starts_with("Codex 0.170.0 is out"), "{}", ups[0].text);
    let i = app.health.findings.iter().position(|f| f.what == "updates codex").unwrap();
    app.fix(i);
    let words = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(app.last_cli, Some(words(&["update", "codex"])));
    assert!(app.setup_run.is_some(), "tracked like the checklist's installs");
    // One at a time: a second update shows the running one, in an update's words.
    app.last_cli = None;
    app.update_agents(Vec::new());
    assert!(app.last_cli.is_none());
    let said = &app.toast.as_ref().unwrap().text;
    assert!(said.contains("an update is still running in ptyro-update"), "{said}");
    // A daemon on another computer: its agents, named so.
    app.setup_run = None;
    app.connect.remote = Some("ssh://me@box".into());
    app.got_updates(vec![codex.clone()], vec![codex], true);
    let t = app.toast.take().unwrap();
    assert!(t.text.starts_with("on box: Codex 0.170.0 is out"), "{}", t.text);
    assert!(app.health.updates[0].text.starts_with("on box: "));
}

/// BOOT7: an agent installed another way and out of date: the badge offers its update and,
/// beside it, the move (which opens the setup checklist with it ticked); kept, only the update.
#[tokio::test]
async fn an_agent_installed_another_way_is_offered_the_move_beside_its_update() {
    use ptyro_agents::updates;
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().to_path_buf();
    let paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| home.clone())).unwrap();
    let connect = ConnectOptions::new(paths.clone(), ptyro_protocol::ClientKind::Tui);
    let area = Rect::new(0, 0, 100, 30);
    let mut app =
        App::new(Options::default(), connect, paths.clone(), Config::default(), false, area);
    let mut codex = updates::Outdated {
        id: "codex".into(),
        name: "Codex".into(),
        program: "codex".into(),
        version: "0.162.1".into(),
        latest: "0.170.0".into(),
        command: Some("npm install -g @openai/codex@latest".into()),
        via: Some(ptyro_agents::catalog::Via::Npm),
        admin: false,
        doc: String::new(),
        path: None,
        managed: None,
        move_to: Some(ptyro_agents::catalog::Via::Vendor),
    };
    app.got_updates(vec![codex.clone()], Vec::new(), false);
    let mv = app.health.findings.iter().find(|f| f.what == "updates codex move").unwrap();
    assert!(mv.text.contains("Codex is installed with npm: moving it to the vendor's installer"));
    assert_eq!(mv.fix, Some(crate::health::Fix::Setup { names: vec!["codex".into()] }));
    // Asked again: replaced, never piled up.
    app.got_updates(vec![codex.clone()], Vec::new(), false);
    assert_eq!(app.health.findings.iter().filter(|f| f.what.ends_with(" move")).count(), 1);
    // Kept (the daemon clears `move_to`): the update alone.
    codex.move_to = None;
    app.got_updates(vec![codex], Vec::new(), false);
    assert!(!app.health.findings.iter().any(|f| f.what.ends_with(" move")));
    assert!(app.health.findings.iter().any(|f| f.what == "updates codex"));
}

/// BOOT6: ptyro itself is one more row: the badge's finding updates it with `ptyro update
/// ptyro` in a split where the daemon is, and the note names it among the agents.
#[tokio::test]
async fn ptyro_itself_is_noted_and_fixed_like_an_agent() {
    use ptyro_agents::updates;
    let mut app = app();
    let me = updates::Outdated {
        id: "ptyro".into(),
        name: "ptyro".into(),
        program: "ptyro".into(),
        version: "0.0.63".into(),
        latest: "0.0.64".into(),
        command: None,
        via: None,
        admin: false,
        doc: String::new(),
        path: Some("/home/me/.local/bin/ptyro".into()),
        managed: None,
        move_to: None,
    };
    let codex = updates::Outdated {
        id: "codex".into(),
        name: "Codex".into(),
        program: "codex".into(),
        latest: "0.170.0".into(),
        version: "0.162.1".into(),
        path: None,
        ..me.clone()
    };
    app.got_updates(vec![me.clone(), codex.clone()], vec![me.clone(), codex], true);
    let t = app.toast.take().expect("the note");
    assert_eq!(
        t.text,
        "2 newer versions are out: ptyro 0.0.64, Codex 0.170.0 · C-q u updates them"
    );
    let f = app.health.findings.iter().find(|f| f.what == "updates ptyro").expect("found");
    assert!(f.text.contains("replaces /home/me/.local/bin/ptyro"), "{}", f.text);
    assert!(f.text.contains("upgrades the daemon live"), "{}", f.text);
    assert_eq!(f.fix, Some(crate::health::Fix::Update(vec!["ptyro".into()])));
    let i = app.health.findings.iter().position(|f| f.what == "updates ptyro").unwrap();
    app.fix(i);
    let words = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    assert_eq!(app.last_cli, Some(words(&["update", "ptyro"])));
}

/// BOOT2: while the checklist's install runs, `U` (or a health fix, or `first.run`) never
/// opens another: it says so.
#[tokio::test]
async fn a_running_setup_is_never_joined_by_a_second() {
    let mut app = app();
    app.setup_run =
        Some(crate::setup_list::SetupRun { split: "ptyro-install".into(), seen: false });
    app.open_setup(None);
    assert!(app.first_run.is_none(), "no second checklist");
    assert!(app.last_cli.is_none(), "no second install");
    assert!(app.toast.as_ref().unwrap().text.contains("setup is still running in ptyro-install"));
    app.open_first_run();
    assert!(app.first_run.is_none());
    // Still starting (not in the list yet): it waits.
    app.setup_tick();
    assert!(app.setup_run.is_some());
    // Seen, then gone: done.
    app.setup_run.as_mut().unwrap().seen = true;
    app.setup_tick();
    assert!(app.setup_run.is_none(), "done: the checklist can open again");
}

/// BOOT2: the checklist's split frees it as soon as it can't start, is closed, or ends;
/// then the health badge looks again, after a run already in flight rather than not at all.
#[tokio::test]
async fn a_setup_split_that_fails_closes_or_dies_frees_the_checklist_and_the_badge_looks_again() {
    let mut app = app();
    let run = || Some(crate::setup_list::SetupRun { split: "ptyro-install".into(), seen: false });
    let spawned = || Pending::Spawned {
        split: None,
        spec: Box::new(SpawnSpec { name: Some("ptyro-install".into()), ..SpawnSpec::default() }),
        back: false,
    };
    // A doctor run is in flight, from before the install.
    app.health.running = true;
    // 1. The spawn failed: freed at once, no half-minute wait.
    app.setup_run = run();
    app.on_reply(AppMsg::Reply(
        spawned(),
        Err(ptyro_core::Error::new(ErrorCode::Internal, "no pty")),
    ));
    assert!(app.setup_run.is_none(), "a failed spawn frees it");
    // 1b. Asked to agree first: kept while the question is up (a `y` still starts it); a
    // `n` means it never starts, which frees it.
    app.setup_run = run();
    app.on_reply(AppMsg::Reply(
        spawned(),
        Err(ptyro_core::Error::new(ErrorCode::NeedsConfirmation, "another profile?")),
    ));
    assert!(app.setup_run.is_some(), "kept while the question is up");
    assert!(matches!(app.overlay, Some(Overlay::Confirm { action: Confirmed::Spawn(..), .. })));
    app.overlay_key(KeyEvent::new(KeyCode::Char { c: 'n' }, Mods::NONE));
    assert!(app.setup_run.is_none(), "declined: freed");
    // 2. Started, then closed by the person before the list ever showed it running.
    app.setup_run = run();
    let s = session("ptyro-install");
    app.on_reply(AppMsg::Reply(spawned(), Ok(Reply::Session { info: s.clone() })));
    assert!(app.setup_run.as_ref().unwrap().seen, "started");
    app.setup_tick();
    assert!(app.setup_run.is_some(), "still running");
    app.on_event(DomainEvent::SessionRemoved { id: s.id });
    app.setup_tick();
    assert!(app.setup_run.is_none(), "closed: freed");
    assert!(app.health.again, "the badge looks again once the run in flight is in");
    // 3. Started, then its program died.
    app.setup_run = run();
    let mut s = session("ptyro-install");
    app.on_reply(AppMsg::Reply(spawned(), Ok(Reply::Session { info: s.clone() })));
    s.state = ProcessState::Exited { code: Some(1), signal: None };
    app.upsert(s);
    app.setup_tick();
    assert!(app.setup_run.is_none(), "ended: freed");
    // The badge: the run in flight answers with what it saw before the install (claude
    // missing); it is looked at again, and that answer clears it.
    let stale = crate::health::Check {
        section: "agents".into(),
        name: "claude".into(),
        level: "problem".into(),
        text: "claude not found".into(),
    };
    app.got_health(vec![stale]);
    assert_eq!(app.health.findings.len(), 1);
    assert!(app.health.running && !app.health.again, "looking again now");
    app.got_health(Vec::new());
    assert!(app.health.findings.is_empty(), "the badge shows the install's result");
}

/// BOOT2: `app.setup` (`U`) is the checklist alone; `s` (not now) installs nothing and says
/// how to come back.
#[test]
fn the_setup_checklist_alone_closes_with_not_now() {
    let mut app = app();
    assert_eq!(app.keymap.key_for("app.setup").as_deref(), Some("C-q U"));
    use crate::onboard::FirstRun;
    app.first_run = Some(FirstRun {
        setup: crate::setup_list::tests::one(&[]),
        only_setup: true,
        ..FirstRun::default()
    });
    let shown = screen(&app);
    assert!(shown.contains("Set up this computer"), "{shown}");
    assert!(shown.contains("⏎ install 5 · Space toggle"), "{shown}");
    assert!(!shown.contains("repositories"), "{shown}");
    app.first_run_key(KeyEvent::new(KeyCode::Char { c: 's' }, Mods::NONE));
    assert!(app.first_run.is_none());
    assert!(app.last_cli.is_none(), "nothing installed");
    assert!(app.toast.as_ref().unwrap().text.contains("C-q U opens the setup checklist"));
    assert!(!Config::path(&app.paths).exists(), "the checklist alone writes no config");
}

/// Setup running elsewhere (the machine's lock, held here as the web's run would): the
/// checklist says so before anything is ticked, ⏎ counts nothing, and ⏎ starts no split.
#[test]
fn the_setup_checklist_says_when_setup_runs_elsewhere() {
    let mut app = app();
    // Its own state folder: the lock it holds would make every other test's checklist (all
    // in `app()`'s one folder, as are other test runs on this computer) see a setup running.
    let home = tempfile::tempdir().unwrap();
    let h = home.path().to_path_buf();
    app.paths = Paths::resolve(|k| (k == "PTYRO_HOME").then(|| h.clone())).unwrap();
    use crate::onboard::FirstRun;
    let held = ptyro_agents::setup::lock::Lock::take(&app.paths.state, "the web app").unwrap();
    let mut setup = crate::setup_list::tests::one(&[]);
    assert!(setup.check_busy(&app.paths.state));
    app.first_run = Some(FirstRun { setup, only_setup: true, ..FirstRun::default() });
    let shown = screen(&app);
    assert!(
        shown.contains("setup is already running on this computer (from the web app"),
        "{shown}"
    );
    assert!(shown.contains("⏎ done · Space toggle"), "{shown}");
    app.first_run_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
    assert!(app.last_cli.is_none(), "no split");
    assert!(
        app.toast.as_ref().unwrap().text.contains("setup is already running (from the web app")
    );
    // Let go: the checklist installs again. Another test thread's fork can hold a copy of the
    // lock's descriptor until its exec, so wait for the lock to be free, not just dropped.
    drop(held);
    let free_by = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while ptyro_agents::setup::lock::Lock::held_by(&app.paths.state).is_some() {
        assert!(std::time::Instant::now() < free_by, "the lock never came free");
        std::thread::yield_now();
    }
    app.first_run = Some(FirstRun {
        setup: crate::setup_list::tests::one(&[]),
        only_setup: true,
        ..FirstRun::default()
    });
    app.first_run_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
    assert!(app.last_cli.is_some(), "a split once it's free");
}

#[test]
fn home_lists_what_to_do_next() {
    let mut app = app();
    with_project(&mut app);
    let mut asker = session("asker");
    asker.attention = Some(
        serde_json::from_value(serde_json::json!({
            "kind": "blocked", "since_ms": 1, "text": "wants permission: Bash: rm",
        }))
        .unwrap(),
    );
    app.sessions = vec![asker];
    app.show_home(vec!["/r/myrepo".into(), "/src/other".into()]);
    let Some(Overlay::Picker { palette, purpose: Purpose::Home }) = &app.overlay else {
        panic!("home")
    };
    let labels: Vec<String> =
        (0..palette.filtered.len()).map(|i| palette.item(i).label.clone()).collect();
    assert_eq!(labels, ["⚑ asker", "▸ myrepo", "+ other", "a shell, here"], "known repos once");
}

#[test]
fn the_health_badge_lists_what_the_doctor_found_with_fixes() {
    let mut app = app();
    let check = |section: &str, name: &str, level: &str, text: &str| crate::health::Check {
        section: section.into(),
        name: name.into(),
        level: level.into(),
        text: text.into(),
    };
    app.got_health(vec![
        check("terminal", "TERM", "ok", "xterm-256color"),
        check(
            "daemon",
            "running",
            "warn",
            "not this ptyro: `ptyro daemon upgrade` (sessions keep running)",
        ),
        check(
            "profile work",
            "claude",
            "warn",
            "not logged in (`ptyro profile login <profile> claude`)",
        ),
    ]);
    let shell = usize::from(crate::health::shell_integration_off(&app.config));
    let n = 2 + shell;
    assert_eq!(app.health.findings.len(), n);
    assert!(screen(&app).contains(&format!("⚕ {n}")), "the badge");
    assert!(app.toast.as_ref().unwrap().text.contains("C-q M shows them"));
    let m = app.keymap.lookup(Table::Prefix, KeyEvent::char('M')).cloned().unwrap();
    app.run(&m);
    let shown = screen(&app);
    assert!(shown.contains("Health: ⏎ fixes one"), "{shown}");
    assert!(shown.contains("! daemon running"), "{shown}");
    // The same findings again: not announced twice.
    app.overlay = None;
    app.toast = None;
    app.got_health(vec![
        check("daemon", "running", "warn", "not this ptyro: `ptyro daemon upgrade`"),
        check(
            "profile work",
            "claude",
            "warn",
            "not logged in (`ptyro profile login <profile> claude`)",
        ),
    ]);
    assert!(app.toast.is_none());
    // Shell integration switched off: the fix opens its setting, nothing is written.
    app.config.shell.integration = false;
    app.config.shell.command = vec!["/bin/zsh".into()];
    app.got_health(vec![check("terminal", "TERM", "ok", "xterm-256color")]);
    let f = app.health.findings.iter().find(|f| f.what == "shell integration");
    if let Some(f) = f {
        assert_eq!(f.fix, Some(crate::health::Fix::Setting("shell.integration")));
    }
}

#[test]
fn the_cli_s_long_tail_runs_with_what_is_selected_picked_or_typed() {
    let mut app = app();
    app.profiles = vec![
        serde_json::from_value(serde_json::json!({
            "name": "work", "label": "wrk", "defined": true, "isolate": false,
            "dirs": {}, "vars": [],
        }))
        .unwrap(),
    ];
    // Two picks: the profile, then the agent.
    app.run(&Command { action: "profile.login", arg: None });
    typed(&mut app, "work\n");
    typed(&mut app, "claude\n");
    assert_eq!(
        app.last_cli.as_deref(),
        Some(&["profile", "login", "work", "claude"].map(String::from)[..])
    );
    // The selected session, and a word typed.
    let s = session("worker");
    app.panes.get_mut(&1).unwrap().session = Some(s.id);
    app.sessions = vec![s];
    app.run(&Command { action: "checkpoint.diff", arg: None });
    typed(&mut app, "3\n");
    assert_eq!(app.last_cli.clone().unwrap(), ["checkpoint", "diff", "worker", "3"]);
    app.run(&Command { action: "session.events", arg: None });
    assert_eq!(app.last_cli.clone().unwrap(), ["events", "--session", "worker"]);
    // Nothing selected that it needs: it says what to pick.
    app.last_cli = None;
    app.run(&Command { action: "project.show", arg: None });
    assert!(app.last_cli.is_none());
    assert!(app.toast.as_ref().unwrap().text.contains("pick a project first"));
}

#[test]
fn a_bad_name_is_flagged_as_it_is_typed_and_enter_keeps_it() {
    let mut app = app();
    let s = session("brisk-rook");
    app.sessions = vec![s.clone(), session("quiet-jay")];
    rename(&mut app, &s);
    assert!(screen(&app).contains("⏎ ok (unchanged)"));

    // What it can't hold becomes -, and the dialog says so.
    typed(&mut app, "/X");
    assert_eq!(prompt_text(&app), Some("brisk-rook-x"));
    assert!(screen(&app).contains("becomes - (a-z 0-9 . _ -)"), "{}", screen(&app));
    // What no one character fixes is flagged, and ⏎ doesn't throw the typing away.
    typed(&mut app, ".");
    let shown = screen(&app);
    assert!(shown.contains("✗ must not end with . or .lock"), "{shown}");
    typed(&mut app, "\n");
    assert_eq!(prompt_text(&app), Some("brisk-rook-x."));
    typed(&mut app, "\x08");
    assert_eq!(prompt_text(&app), Some("brisk-rook-x"));
    assert!(app.prompt_check(&PromptKind::Rename(s.id), "brisk-rook-x").is_ok());
    assert!(
        app.prompt_check(&PromptKind::Rename(s.id), "brisk/rook").is_err(),
        "the daemon's rule"
    );

    // Another session's name is taken; its own isn't.
    assert_eq!(
        app.prompt_check(&PromptKind::Rename(s.id), "quiet-jay"),
        Err("a session named quiet-jay exists".into())
    );
    assert!(app.prompt_check(&PromptKind::Rename(s.id), "brisk-rook").is_ok());

    // Names are unique per project: another project's session may share it.
    let mut elsewhere = session("calm-crow");
    elsewhere.project = Some("p9".into());
    app.sessions.push(elsewhere);
    assert!(app.prompt_check(&PromptKind::Rename(s.id), "calm-crow").is_ok());
}

#[test]
fn free_text_prompts_take_anything() {
    let app = app();
    // Free text isn't a name: anything goes.
    assert!(app.prompt_check(&PromptKind::Broadcast(Vec::new()), "Fix /it/ now!").is_ok());
}

// ── the quick terminal (UX1.25) ──────────────────────────────────────

/// A project with two agents in its main checkout, the first shown.
fn with_agents(app: &mut App) -> (SessionId, SessionId) {
    with_project(app);
    let (a, b) = (
        placed("claude", Some("p1"), Some("p1-root")),
        placed("codex", Some("p1"), Some("p1-root")),
    );
    app.sessions.extend([a.clone(), b.clone()]);
    app.show(a.id, None);
    (a.id, b.id)
}

fn quick(name: &str, worktree: Option<&str>) -> SessionInfo {
    let mut s = placed(name, worktree.map(|_| "p1"), worktree);
    s.quick = true;
    s.argv = vec!["/bin/zsh".into(), "-l".into()];
    s
}

/// `[ui] shell_style = "auto"`: `!` is a drawer while its project is open (the default is
/// a panel since UX3.1).
fn auto_shell(app: &mut App) {
    app.config.ui.shell_style = ptyro_core::config::ShellStyle::Auto;
}

/// The first `shell.here` asks the daemon; here it answers with `shell`.
fn answered(app: &mut App, shell: &SessionInfo) {
    app.run(&Command { action: "shell.here", arg: None });
    assert!(app.drawer.is_none(), "nothing to show until the daemon answers");
    app.on_reply(AppMsg::Reply(
        Pending::Quick(app.config.ui.shell_style),
        Ok(Reply::Session { info: shell.clone() }),
    ));
}

fn here(app: &mut App) {
    app.run(&Command { action: "shell.here", arg: None });
}

#[test]
fn one_key_shows_focuses_and_hides_one_quick_terminal() {
    let mut app = app();
    auto_shell(&mut app);
    let (agent, _) = with_agents(&mut app);
    let host = app.focused;
    let shell = quick("myrepo.shell", Some("p1-root"));
    answered(&mut app, &shell);
    // Shown below the agent, and focused.
    let d = app.drawer.expect("a drawer");
    assert_eq!((d.host, app.focused), (host, d.pane));
    assert_eq!(shows(&app, d.pane).as_deref(), Some("myrepo.shell"));
    let rects: HashMap<PaneId, Rect> = app.pane_rects().into_iter().collect();
    assert!(rects[&d.pane].y > rects[&host].y && rects[&d.pane].height < rects[&host].height);
    assert!(screen(&app).contains("hide"), "the drawer says how to hide it");
    // Focused: hidden, and focus is back on the agent. The shell itself stays.
    here(&mut app);
    assert!(app.drawer.is_none());
    assert_eq!((app.focused, app.focused_session()), (host, Some(agent)));
    assert_eq!(app.layout.panes().len(), 1);
    // Again: the same shell, no new one asked for (it's known and live).
    here(&mut app);
    let d = app.drawer.expect("shown again");
    assert_eq!(app.panes[&d.pane].session, Some(shell.id));
    // Shown but not focused: focused, not hidden.
    app.focused = host;
    here(&mut app);
    assert_eq!(app.focused, d.pane);
    assert!(app.drawer.is_some());
}

#[test]
fn sessions_of_a_worktree_share_its_quick_terminal_and_c_q_c_t_toggles_it() {
    let mut app = app();
    let (_, codex) = with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    // From the other agent of the same worktree, by the keys: the same shell.
    app.show(codex, None);
    let press = |app: &mut App, c: char| {
        app.on_key(&crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char(c),
            crossterm::event::KeyModifiers::CONTROL,
        ))
    };
    press(&mut app, 'q');
    press(&mut app, 't');
    let d = app.drawer.expect("C-q C-t opens it");
    assert_eq!(app.panes[&d.pane].session, Some(shell.id));
    press(&mut app, 'q');
    press(&mut app, 't');
    assert!(app.drawer.is_none(), "and closes it");
    // Not one of the sessions j/k and numbers go through, and never filled into a pane.
    assert!(!app.ordered().contains(&shell.id));
    assert!(!app.numbered().contains(&shell.id));
}

#[test]
fn with_no_worktree_the_quick_terminal_asks_for_a_project_first() {
    let mut app = app();
    // An empty pane: no session, no project, so no worktree to belong to (UX3.4).
    while app.rx.try_recv().is_ok() {}
    act(&mut app, "shell.drawer");
    assert!(app.drawer.is_none());
    let mut asked = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::Discovered(then), _) = m {
            asked = Some(then);
        }
    }
    assert!(
        matches!(asked, Some(Some(AfterAdd::Run("shell.drawer")))),
        "the project picker, then the drawer: {asked:?}"
    );
}

/// Project p1 with one agent shown, and project p2's quick terminal (not yet on screen).
fn two_projects(app: &mut App) -> (SessionId, SessionInfo) {
    let (agent, _) = with_agents(app);
    app.projects.push(project("p2", "other"));
    app.worktrees.push(root("p2"));
    let shell = quick("other.shell", Some("p2-root"));
    let mut shell = shell;
    shell.project = Some("p2".into());
    app.sessions.push(shell.clone());
    (agent, shell)
}

fn act(app: &mut App, action: &'static str) {
    app.run(&Command { action, arg: None });
}

#[test]
fn a_copy_says_where_it_went() {
    use crate::outer::Clipboard as C;
    let mut app = app();
    app.yank("hello".into());
    assert!(toast_text(&app).contains("your terminal's paste if it takes clipboard writes"));
    app.clipboard = C::Yes;
    app.yank("hello".into());
    assert!(toast_text(&app).starts_with("copied 5 characters to your clipboard"));
    app.clipboard = C::No("tmux drops it".into());
    app.yank("hello".into());
    let t = toast_text(&app);
    assert!(t.contains("ptyro's buffer only") && t.contains("tmux drops it"), "{t}");
    assert_eq!(app.buffer.as_deref(), Some("hello"));
}

#[test]
fn paste_says_when_a_program_s_copy_is_on_the_clipboard() {
    use crate::outer::Clipboard as C;
    let mut app = app();
    let s = session("claude");
    app.sessions = vec![s.clone()];
    app.subscribed.insert(s.id);
    // Nothing copied anywhere: the old offer.
    act(&mut app, "paste.buffer");
    assert!(toast_text(&app).contains("nothing yanked yet"));
    // A program copied: that's on the clipboard, not in ptyro's buffer.
    app.on_event(DomainEvent::Clipboard { session: s.id, text: "x".into() });
    act(&mut app, "paste.buffer");
    let t = toast_text(&app);
    assert!(
        t.contains("claude's copy went to your clipboard") && t.contains("Ctrl-Shift-V"),
        "{t}"
    );
    // Yours after it: `]` pastes yours, no word.
    app.yank("mine".into());
    app.toast = None;
    act(&mut app, "paste.buffer");
    assert!(app.toast.is_none());
    // A program's newer than yours: `]` still pastes yours, and says the clipboard has newer.
    std::thread::sleep(Duration::from_millis(2));
    app.on_event(DomainEvent::Clipboard { session: s.id, text: "y".into() });
    act(&mut app, "paste.buffer");
    assert!(toast_text(&app).contains("claude copied something newer"));
    // Where the clipboard is known to drop copies, the program's copy is said lost when it
    // comes, and `]` doesn't point at the clipboard.
    let mut app2 = app;
    app2.clipboard = C::No("tmux drops it".into());
    app2.buffer = None;
    app2.on_event(DomainEvent::Clipboard { session: s.id, text: "z".into() });
    assert!(toast_text(&app2).contains("can't reach your clipboard: tmux drops it"));
    act(&mut app2, "paste.buffer");
    assert!(toast_text(&app2).contains("nothing yanked yet"));
}

#[test]
fn a_shell_of_a_project_nobody_has_open_is_a_panel_of_its_own() {
    let mut app = app();
    let (agent, shell) = two_projects(&mut app);
    let pane = app.focused;
    // Project p2 has no pane: `!` replaces the focused pane, no split, no drawer.
    app.context_hint = Some("p2".into());
    act(&mut app, "shell.here");
    assert!(app.drawer.is_none());
    assert_eq!(app.layout.panes().len(), 1);
    assert_eq!((app.focused, app.focused_session()), (pane, Some(shell.id)));
    assert!(screen(&app).contains("back"), "its header says how to go back: {}", screen(&app));
    // Again: back to what it replaced.
    act(&mut app, "shell.here");
    assert_eq!(app.focused_session(), Some(agent));
    // And once more it's a panel again, not a split.
    act(&mut app, "shell.here");
    assert_eq!(app.focused_session(), Some(shell.id));
    assert_eq!(app.layout.panes().len(), 1);
}

#[test]
fn a_shell_of_an_open_project_is_a_drawer_and_an_empty_pane_is_filled() {
    let mut app = app();
    auto_shell(&mut app);
    let (agent, _) = with_agents(&mut app);
    let host = app.focused;
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    act(&mut app, "shell.here");
    assert_eq!(app.drawer.map(|d| d.host), Some(host), "p1 is open: a drawer");
    assert_eq!(app.panes[&host].session, Some(agent));
    // Hide it, then empty the pane: nothing of p1 is open, so the shell fills the pane.
    act(&mut app, "shell.here");
    assert!(app.drawer.is_none());
    app.panes.get_mut(&host).unwrap().session = None;
    act(&mut app, "shell.here");
    assert!(app.drawer.is_none());
    assert_eq!(app.focused_session(), Some(shell.id));
    act(&mut app, "shell.here");
    assert_eq!(app.focused_session(), None, "back to the empty pane it filled");
}

#[test]
fn a_drawer_goes_under_a_pane_of_the_project_even_when_another_is_focused() {
    let mut app = app();
    let (_, shell) = two_projects(&mut app);
    let (left, other_shell_host) =
        (app.focused, app.layout.split(app.focused, Dir::Right).unwrap());
    app.panes.insert(other_shell_host, PaneState::default());
    let b = placed("zephyr", Some("p2"), Some("p2-root"));
    app.sessions.push(b.clone());
    app.panes.get_mut(&other_shell_host).unwrap().session = Some(b.id);
    app.focused = left; // an agent of p1 is focused; p2's is beside it
    app.context_hint = Some("p2".into()); // and p2 is the one asked about
    act(&mut app, "shell.drawer");
    let d = app.drawer.expect("a drawer");
    assert_eq!(d.host, other_shell_host, "under p2's pane, not the focused p1 one");
    assert_eq!(app.panes[&d.pane].session, Some(shell.id));
    // Again from inside: hides.
    act(&mut app, "shell.drawer");
    assert!(app.drawer.is_none());
}

#[test]
fn the_drawer_key_says_why_when_no_pane_of_the_project_is_open() {
    let mut app = app();
    let (_, shell) = two_projects(&mut app);
    app.context_hint = Some("p2".into());
    act(&mut app, "shell.drawer");
    assert!(app.drawer.is_none());
    assert_eq!(app.focused_session(), Some(shell.id));
    assert!(app.toast.as_ref().is_some_and(|t| t.text.contains("panel of its own")));
}

#[test]
fn the_pane_key_is_a_panel_even_where_a_drawer_would_do_and_moves_a_drawer() {
    let mut app = app();
    let (agent, _) = with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    act(&mut app, "shell.pane");
    assert!(app.drawer.is_none());
    assert_eq!(app.focused_session(), Some(shell.id));
    act(&mut app, "shell.pane");
    assert_eq!(app.focused_session(), Some(agent));
    // A shown drawer becomes a panel.
    act(&mut app, "shell.drawer");
    assert!(app.drawer.is_some());
    act(&mut app, "shell.pane");
    assert!(app.drawer.is_none());
    assert_eq!(app.focused_session(), Some(shell.id));
}

#[test]
fn shell_style_sets_what_bang_does_and_the_keys_are_bound() {
    let mut app = app();
    with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    app.config = Config::parse("[ui]\nshell_style = \"pane\"\n").unwrap();
    act(&mut app, "shell.here");
    assert!(app.drawer.is_none(), "pane: always a panel, though p1 is open");
    assert_eq!(app.focused_session(), Some(shell.id));
    act(&mut app, "shell.here");
    app.config = Config::parse("[ui]\nshell_style = \"drawer\"\n").unwrap();
    act(&mut app, "shell.here");
    assert!(app.drawer.is_some());
    for (key, action) in [("C-t", "shell.drawer"), ("T", "shell.pane"), ("!", "shell.new")] {
        assert!(
            app.keymap.key_for(action).is_some_and(|k| k.ends_with(key)),
            "{action} is on {key}"
        );
    }
    for a in ["shell.new", "shell.here", "shell.drawer", "shell.pane"] {
        assert!(crate::keymap::ACTIONS.iter().any(|x| x.id == a), "{a} is registered");
    }
    assert!(app.row_actions(&Row::Quick(shell.id)).contains(&"shell.pane"));
}

#[test]
fn the_quick_terminal_s_line_toggles_it_and_says_what_runs() {
    let mut app = app();
    auto_shell(&mut app);
    with_agents(&mut app);
    let mut shell = quick("myrepo.shell", Some("p1-root"));
    shell.command = Some(ptyro_core::session::ShellCommand {
        text: Some("cargo test".into()),
        started_ms: 0,
        ended_ms: None,
        exit: None,
    });
    app.sessions.push(shell.clone());
    let rows = app.rows();
    let i = rows.iter().position(|r| *r == Row::Quick(shell.id)).expect("its line");
    assert!(matches!(rows[i - 1], Row::Worktree(_)), "first under its worktree");
    assert!(screen(&app).contains("›_ quick shell cargo te"), "{}", screen(&app));
    app.focus = Focus::Sidebar;
    app.set_sel(&rows, i);
    assert_eq!(app.context_hint().as_deref(), Some("⏎ show it"));
    app.run(&Command { action: "nav.open", arg: None });
    assert_eq!(app.drawer_session(), Some(shell.id));
    app.focus = Focus::Sidebar;
    app.set_sel(&app.rows(), i);
    assert_eq!(app.context_hint().as_deref(), Some("⏎ hide it"));
    assert!(app.row_actions(&Row::Quick(shell.id)).contains(&"shell.drawer"));
    // A finished command: how it went.
    let s = app.sessions.iter_mut().find(|s| s.id == shell.id).unwrap();
    s.command.as_mut().unwrap().ended_ms = Some(1);
    s.command.as_mut().unwrap().exit = Some(1);
    assert!(screen(&app).contains("›_ quick shell ✗ cargo"));
}

#[test]
fn showing_another_session_tucks_the_drawer_and_the_popup_away_and_the_open_line_is_tinted() {
    let mut app = app();
    auto_shell(&mut app);
    let (_agent, other) = with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    app.run(&Command { action: "shell.here", arg: None });
    app.on_reply(AppMsg::Reply(
        Pending::Quick(app.config.ui.shell_style),
        Ok(Reply::Session { info: shell.clone() }),
    ));
    assert_eq!(app.drawer_session(), Some(shell.id));
    // Open: its sidebar line is tinted; closed, it isn't.
    let tint = |app: &App| {
        let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
        t.draw(|f| crate::ui::draw(app, f)).unwrap();
        let buf = t.backend().buffer().clone();
        let row = (0..buf.area.height)
            .find(|y| {
                (0..buf.area.width)
                    .map(|x| buf[(x, *y)].symbol())
                    .collect::<String>()
                    .contains("quick shell")
            })
            .expect("its line");
        buf[(2, row)].bg
    };
    assert_eq!(tint(&app), app.depth.fit(app.theme.bar_bg));
    // Another session picked in the sidebar: the drawer goes, the shell keeps running.
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let i = rows.iter().position(|r| *r == Row::Session(other)).expect("the other agent");
    app.set_sel(&rows, i);
    app.run(&Command { action: "nav.open", arg: None });
    assert!(app.drawer.is_none(), "the drawer tucked away");
    assert_eq!(app.focused_session(), Some(other));
    assert_ne!(tint(&app), app.depth.fit(app.theme.bar_bg));
    assert!(app.sessions.iter().any(|s| s.id == shell.id));
}

#[test]
fn a_session_the_daemon_answers_with_later_tucks_the_drawer_away_too() {
    let mut app = app();
    auto_shell(&mut app);
    with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    app.run(&Command { action: "shell.here", arg: None });
    app.on_reply(AppMsg::Reply(
        Pending::Quick(app.config.ui.shell_style),
        Ok(Reply::Session { info: shell.clone() }),
    ));
    assert!(app.drawer.is_some());
    // `C-q C-c`: the new shell shows when the daemon answers, after the command returned.
    app.run(&Command { action: "shells.new", arg: None });
    assert!(app.drawer.is_some(), "nothing new on screen yet");
    let two = loose("zsh", 2);
    app.sessions.push(two.clone());
    app.on_reply(AppMsg::Reply(
        Pending::Spawned { split: None, spec: Box::default(), back: false },
        Ok(Reply::Session { info: two.clone() }),
    ));
    assert_eq!(app.focused_session(), Some(two.id));
    assert!(app.drawer.is_none(), "the drawer tucked away");
    assert!(app.sessions.iter().any(|s| s.id == shell.id), "its shell keeps running");
}

#[test]
fn moving_focus_between_shown_panes_keeps_the_drawer() {
    let mut app = app();
    auto_shell(&mut app);
    let (_agent, _other) = with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    app.sessions.push(shell.clone());
    app.run(&Command { action: "shell.here", arg: None });
    app.on_reply(AppMsg::Reply(
        Pending::Quick(app.config.ui.shell_style),
        Ok(Reply::Session { info: shell.clone() }),
    ));
    let host = app.drawer.expect("open").host;
    assert_ne!(app.focused, host);
    // Back to the agent above: the drawer stays.
    app.run(&Command { action: "pane.up", arg: None });
    assert_eq!(app.focused, host);
    assert!(app.drawer.is_some(), "the drawer stays while its host is used");
    app.run(&Command { action: "pane.down", arg: None });
    assert!(app.drawer.is_some());
}

/// The doctor's stale worktrees are the gc reminder: said once in so many words with the key
/// that cleans up, ⏎ in the health list opens the clean-up list, and a worktree going asks
/// the doctor again so the badge doesn't count what was just cleaned up.
#[test]
fn stale_worktrees_are_announced_once_and_rechecked_when_one_goes() {
    let mut app = app();
    let stale = || {
        vec![crate::health::Check {
            section: "worktrees".into(),
            name: "stale".into(),
            level: "warn".into(),
            text:
                "2 stale worktrees, taking 4.0 GiB (2 merged): `ptyro gc` removes the ones you say"
                    .into(),
        }]
    };
    app.got_health(stale());
    let toast = app.toast.as_ref().map(|t| t.text.clone()).unwrap_or_default();
    assert!(toast.starts_with("2 stale worktrees, taking 4.0 GiB (2 merged): "), "{toast}");
    assert!(toast.ends_with("G cleans up"), "{toast}");
    assert_eq!(app.health.findings[0].fix, Some(crate::health::Fix::Action("worktree.gc")));
    app.toast = None;
    app.got_health(stale());
    assert!(app.toast.is_none(), "not again while it stays");
    app.health.last = Some(std::time::Instant::now());
    app.on_event(DomainEvent::WorktreeRemoved { id: "p1-gone".into() });
    assert!(app.health.last.is_none(), "asked again soon");
    // The which-key menu shows both, with their keys (UX1.14).
    app.prefix = true;
    app.prefix_at = Some(Instant::now() - Duration::from_secs(5));
    let shown = screen(&app);
    assert!(shown.contains("G clean up") && shown.contains("f sidebar filter"), "{shown}");
}

#[test]
fn the_sidebar_filter_cycles_by_key_and_click_and_is_saved_with_the_view() {
    use ptyro_core::status::{Confidence, SignalSource, StatusRecord};
    let mut app = app();
    let (a, b) = with_agents(&mut app);
    app.sessions.iter_mut().find(|s| s.id == a).unwrap().status =
        Some(StatusRecord::new(AgentStatus::Working, Confidence::High, SignalSource::Hook));
    let listed = |app: &App| app.rows().iter().filter_map(Row::session).collect::<Vec<_>>();
    assert_eq!(app.show, Show::All);
    assert_eq!(listed(&app), [a, b]);
    let strip = screen(&app);
    assert!(
        strip.contains("all 2") && strip.contains("running 2") && strip.contains("active 1"),
        "{strip}"
    );
    // The key: all → running → active → all.
    app.run(&Command { action: "sidebar.filter", arg: None });
    assert_eq!((app.show, listed(&app)), (Show::Running, vec![a, b]));
    app.run(&Command { action: "sidebar.filter", arg: None });
    assert_eq!((app.show, listed(&app)), (Show::Active, vec![a]));
    // A click on a chip, on the line under the title.
    let side = app.sidebar_area().unwrap();
    let chips = crate::ui::filter_chips(&app, side.width);
    let (_, _, from, _) = chips.iter().find(|c| c.0 == Show::Running).unwrap();
    app.on_mouse(&mouse(
        crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
        side.x + from + 1,
        side.y + 1,
    ));
    assert_eq!(app.show, Show::Running);
    // Saved with the view and put back.
    app.run(&Command { action: "sidebar.show_active", arg: None });
    let [Request::SaveView { view, .. }, _] = app.view_requests().unwrap() else { panic!() };
    app.show = Show::All;
    app.apply_view(Some(view));
    assert_eq!(app.show, Show::Active);
    // Nothing active: it says so, and how to get the rest back.
    app.sessions.iter_mut().for_each(|s| s.status = None);
    let empty = screen(&app);
    assert!(empty.contains("nothing active right now"), "{empty}");
    app.run(&Command { action: "sidebar.show_all", arg: None });
    assert_eq!(listed(&app), [a, b]);
}

#[test]
fn exit_closes_the_drawer_and_the_next_press_asks_for_a_fresh_one() {
    let mut app = app();
    auto_shell(&mut app);
    let (agent, _) = with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    answered(&mut app, &shell);
    app.on_server(ServerMsg::Event { event: DomainEvent::SessionRemoved { id: shell.id } });
    assert!(app.drawer.is_none());
    assert_eq!(app.layout.panes().len(), 1);
    assert_eq!(app.focused_session(), Some(agent), "the agent's pane didn't move on");
    assert_eq!(app.quick_of(Some("p1-root"), std::path::Path::new("")), None);
}

#[test]
fn a_zoomed_pane_keeps_its_drawer_and_closing_the_host_takes_it_along() {
    let mut app = app();
    auto_shell(&mut app);
    with_agents(&mut app);
    let host = app.focused;
    let right = app.layout.split(host, Dir::Right).unwrap();
    app.panes.insert(right, PaneState::default());
    let shell = quick("myrepo.shell", Some("p1-root"));
    answered(&mut app, &shell);
    let d = app.drawer.unwrap();
    app.zoom = true;
    let shown: Vec<PaneId> = app.pane_rects().into_iter().map(|(p, _)| p).collect();
    assert_eq!(shown, vec![host, d.pane], "zoomed with its drawer");
    app.zoom = false;
    // Five panes are fine with a drawer: four of your own plus it.
    assert!(app.layout.panes().len() <= crate::layout::MAX_WITH_DRAWER);
    app.focused = host;
    app.run(&Command { action: "pane.close", arg: None });
    assert!(app.drawer.is_none());
    assert_eq!(app.layout.panes(), vec![right], "the drawer went with its host");
}

#[test]
fn the_drawer_and_its_height_come_back_with_the_view() {
    let mut app = app();
    auto_shell(&mut app);
    with_agents(&mut app);
    let shell = quick("myrepo.shell", Some("p1-root"));
    answered(&mut app, &shell);
    let d = app.drawer.unwrap();
    app.run(&Command { action: "pane.taller", arg: None });
    let share = app.layout.below_share(d.pane).unwrap();
    assert!(share > crate::quick::DRAWER_SHARE);
    let saved = serde_json::json!({
        "v": 1, "layout": app.layout, "focus": d.pane, "zoom": false, "sidebar": true,
        "sidebar_width": 30, "drawer": app.drawer, "drawer_share": share,
        "panes": app.panes.iter().map(|(k, p)| (k.to_string(), p.session.map(|s| s.full()))).collect::<HashMap<_, _>>(),
    });
    app.apply_view(Some(saved.clone()));
    assert_eq!(app.drawer, Some(d));
    assert_eq!(app.drawer_session(), Some(shell.id));
    // Hidden, it remembers how tall it was.
    here(&mut app);
    assert!((app.drawer_share - share).abs() < 1e-6);
    // After a daemon restart the shell is gone: the drawer closes instead of showing another.
    app.sessions.retain(|s| s.id != shell.id);
    app.apply_view(Some(saved));
    assert!(app.drawer.is_none());
    assert_eq!(app.layout.panes().len(), 1);
}

#[test]
fn the_load_average_is_on_the_status_bar_while_the_daemon_sends_it() {
    let mut app = app();
    app.config.ui.status_bar = true;
    let load = ptyro_protocol::HostLoad { avg: [52, 148, 1240], cpus: 8 };
    app.on_event(DomainEvent::HostLoad { load: Some(load) });
    assert!(screen(&app).contains("0.52 1.48 12.40"), "{}", screen(&app));
    app.config.ui.load = false;
    assert!(!screen(&app).contains("0.52"), "off here hides it at once");
    app.config.ui.load = true;
    app.on_event(DomainEvent::HostLoad { load: None });
    assert!(!screen(&app).contains("0.52"), "off in the daemon: gone");
}

// ── full-sized panels, splits on request, quick-new, reveal (UX3) ────────

/// Two agents of p1 side by side, the right one focused.
fn split_two(app: &mut App) -> (SessionId, SessionId, PaneId) {
    let (a, b) = with_agents(app);
    app.on_reply(AppMsg::Reply(
        Pending::Spawned { split: Some(Dir::Right), spec: Box::default(), back: false },
        Ok(Reply::Session { info: app.session(b).unwrap().clone() }),
    ));
    let right = app.focused;
    assert_eq!(app.layout.panes().len(), 2);
    (a, b, right)
}

fn spawned(app: &mut App, info: &SessionInfo, back: bool) {
    app.sessions.push(info.clone());
    app.on_reply(AppMsg::Reply(
        Pending::Spawned { split: None, spec: Box::default(), back },
        Ok(Reply::Session { info: info.clone() }),
    ));
}

/// A session you pick while split takes the focused pane: the split stays (owner,
/// 2026-11-18). Something new still opens full sized, the split kept for ` (below).
#[test]
fn a_session_picked_in_a_split_takes_the_focused_pane() {
    let mut app = app();
    let (a, b, right) = split_two(&mut app);
    let c = placed("zephyr", Some("p1"), Some("p1-root"));
    app.sessions.push(c.clone());
    app.pick(c.id);
    assert_eq!(app.layout.panes().len(), 2, "still a split");
    assert_eq!((app.focused, app.focused_session()), (right, Some(c.id)));
    let shown: HashSet<SessionId> = app.panes.values().filter_map(|p| p.session).collect();
    assert_eq!(shown, HashSet::from([a, c.id]), "{b} made way, its neighbour stays");
    assert!(app.kept.is_none(), "nothing replaced the split");
    // ` goes back in that pane to what it showed.
    act(&mut app, "session.last");
    assert_eq!((app.layout.panes().len(), app.focused_session()), (2, Some(b)));
    // One already on screen is focused where it is.
    app.pick(a);
    assert_eq!((app.layout.panes().len(), app.focused_session()), (2, Some(a)));
}

/// `v` / `s` ask what goes in the new pane: ⏎ the clone, `+ new shell` there, or a session
/// not on screen, so an agent and a shell sit side by side.
#[test]
fn a_split_offers_a_clone_a_shell_or_a_session() {
    let mut app = app();
    let (a, b) = with_agents(&mut app);
    let s = app.sessions.iter_mut().find(|s| s.id == a).unwrap();
    (s.kind, s.agent) = (SessionKind::Agent, Some("claude".into()));
    let wt = s.worktree.clone();
    app.show(a, None);
    act(&mut app, "pane.split_right");
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!("no picker") };
    let targets: Vec<Target> =
        (0..palette.filtered.len()).map(|i| palette.item(i).target.clone()).collect();
    assert_eq!(targets[0], Target::Clone, "⏎ is the clone: {targets:?}");
    assert!(targets.contains(&Target::NewShell), "{targets:?}");
    assert!(targets.contains(&Target::Session(b)), "{targets:?}");
    assert!(!targets.contains(&Target::Session(a)), "not what is on screen");
    // A new shell: in the agent's worktree, in the new pane.
    app.overlay = None;
    while app.rx.try_recv().is_ok() {}
    app.picked(Target::NewShell, Purpose::Split(Dir::Right));
    let mut sent = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::Spawned { split, spec, .. }, _) = m {
            sent = Some((split, spec));
        }
    }
    let (split, spec) = sent.expect("a shell was started");
    assert_eq!(split, Some(Dir::Right));
    assert!(spec.agent.is_none() && spec.argv.is_empty(), "a shell: {spec:?}");
    assert_eq!(spec.worktree, wt);
    // A session: beside it, both on screen.
    app.picked(Target::Session(b), Purpose::Split(Dir::Down));
    let shown: HashSet<SessionId> = app.panes.values().filter_map(|p| p.session).collect();
    assert_eq!(shown, HashSet::from([a, b]));
    assert_eq!(app.focused_session(), Some(b));
}

#[test]
fn a_new_session_opens_full_sized_and_back_brings_the_split_whole() {
    let mut app = app();
    let (a, b, _) = split_two(&mut app);
    let fresh = placed("zephyr", Some("p1"), Some("p1-root"));
    spawned(&mut app, &fresh, false);
    assert_eq!(app.layout.panes().len(), 1, "full sized, not in a split");
    assert_eq!(app.focused_session(), Some(fresh.id));
    assert!(app.kept.is_some(), "the split is kept");
    // ` swaps: the split is back as it was, and ` again shows the panel.
    act(&mut app, "session.last");
    assert_eq!(app.layout.panes().len(), 2);
    let shown: HashSet<SessionId> = app.panes.values().filter_map(|p| p.session).collect();
    assert_eq!(shown, HashSet::from([a, b]));
    act(&mut app, "session.last");
    assert_eq!(app.focused_session(), Some(fresh.id));
    // Picking a session of the kept split brings the split back, focused on it.
    app.show(a, None);
    assert_eq!(app.layout.panes().len(), 2);
    assert_eq!(app.focused_session(), Some(a));
    // Picking one already on screen focuses it where it is: nothing moves.
    app.show(b, None);
    assert_eq!(app.layout.panes().len(), 2);
    assert_eq!(app.focused_session(), Some(b));
}

#[test]
fn in_one_pane_a_new_session_takes_it_and_back_is_the_previous() {
    let mut app = app();
    let (a, _) = with_agents(&mut app);
    let fresh = placed("zephyr", Some("p1"), Some("p1-root"));
    spawned(&mut app, &fresh, false);
    assert_eq!(app.layout.panes().len(), 1);
    assert!(app.kept.is_none());
    act(&mut app, "session.last");
    assert_eq!(app.focused_session(), Some(a));
}

#[test]
fn the_kept_split_comes_back_with_the_view_and_forgets_gone_sessions() {
    let mut app = app();
    let (a, b, _) = split_two(&mut app);
    let fresh = placed("zephyr", Some("p1"), Some("p1-root"));
    spawned(&mut app, &fresh, false);
    let saved = serde_json::to_value(SavedView {
        v: 1,
        layout: app.layout.clone(),
        panes: app.panes.iter().map(|(k, p)| (*k, p.session.map(|s| s.full()))).collect(),
        focus: app.focused,
        zoom: false,
        sidebar: true,
        sidebar_width: 30,
        show: Default::default(),
        scope: None,
        drawer: None,
        drawer_share: crate::quick::DRAWER_SHARE,
        kept: app.kept.as_deref().cloned(),
    })
    .unwrap();
    app.apply_view(Some(saved));
    assert!(app.kept.as_ref().is_some_and(|k| k.shows(a).is_some() && k.shows(b).is_some()));
    // `b` goes: the kept split loses its pane; back shows `a` alone.
    app.on_event(DomainEvent::SessionRemoved { id: b });
    act(&mut app, "session.last");
    assert_eq!(app.layout.panes().len(), 1);
    assert_eq!(app.focused_session(), Some(a));
}

#[test]
fn a_split_starts_a_clone_of_what_it_splits() {
    let mut app = app();
    let (a, _) = with_agents(&mut app);
    let s = app.sessions.iter_mut().find(|s| s.id == a).unwrap();
    (s.kind, s.agent, s.profile) = (SessionKind::Agent, Some("claude".into()), "work".into());
    let s = s.clone();
    let mut sent = None;
    while app.rx.try_recv().is_ok() {}
    act(&mut app, "pane.split_right");
    // It asks what goes there; ⏎ takes the first choice, the clone.
    assert!(matches!(app.overlay, Some(Overlay::Picker { purpose: Purpose::Split(_), .. })));
    key(&mut app, KeyCode::Enter, Mods::NONE);
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::Spawned { split, spec, .. }, _) = m {
            sent = Some((split, spec));
        }
    }
    let (split, spec) = sent.expect("a spawn went out");
    assert_eq!(split, Some(Dir::Right));
    assert_eq!(spec.agent, s.agent, "the same agent");
    assert_eq!(spec.profile.as_deref(), Some(s.profile.as_str()));
    assert_eq!(spec.worktree, s.worktree, "in the same worktree");
    assert!(spec.prompt.is_none(), "a fresh conversation");
    assert!(app.overlay.is_none(), "no picker");
}

#[test]
fn an_editor_opens_full_sized_and_gives_the_screen_back_when_it_exits() {
    let mut app = app();
    let (_, b, _) = split_two(&mut app);
    let mut editor = placed("vim", Some("p1"), Some("p1-root"));
    editor.kind = SessionKind::Command;
    spawned(&mut app, &editor, true);
    assert_eq!(app.layout.panes().len(), 1);
    editor.state = ProcessState::Exited { code: Some(0), signal: None };
    app.on_event(DomainEvent::SessionExited { info: editor });
    assert_eq!(app.focused_session(), Some(b), "back to the session that had focus");
}

#[test]
fn a_new_session_in_a_folded_worktree_unfolds_it_and_is_selected() {
    let mut app = app();
    with_project(&mut app);
    app.collapsed.insert("p1".into());
    app.collapsed.insert("p1-root".into());
    let fresh = placed("claude", Some("p1"), Some("p1-root"));
    spawned(&mut app, &fresh, false);
    assert!(app.rows().contains(&Row::Session(fresh.id)), "its row shows");
    assert_eq!(app.selected_row(), Some(Row::Session(fresh.id)));
}

#[test]
fn a_row_the_tree_cannot_place_yet_is_selected_once_its_project_arrives() {
    let mut app = app();
    with_project(&mut app);
    let fresh = placed("claude", Some("p2"), Some("p2-root"));
    spawned(&mut app, &fresh, false);
    // p2 isn't known yet: it waits under "other sessions", selected.
    assert_eq!(app.selected_row(), Some(Row::Session(fresh.id)));
    app.on_server(ServerMsg::Event {
        event: DomainEvent::ProjectUpdated { info: project("p2", "two") },
    });
    app.on_server(ServerMsg::Event { event: DomainEvent::WorktreeUpdated { info: root("p2") } });
    let mut ws = app.workspaces[0].clone();
    ws.projects.push("p2".into());
    app.on_server(ServerMsg::Event { event: DomainEvent::WorkspaceUpdated { info: ws } });
    // Under its project now, and still the selected row.
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Session(fresh.id)).unwrap();
    assert!(rows[..at].contains(&Row::Worktree("p2-root".into())));
    assert_eq!(app.selected_row(), Some(Row::Session(fresh.id)));
}

#[test]
fn a_new_workspace_is_known_as_soon_as_it_is_made() {
    let mut app = app();
    with_project(&mut app);
    let info: WorkspaceInfo = serde_json::from_value(serde_json::json!({
        "id": "w2", "name": "fresh", "profile": "default", "notify": "all",
        "projects": [], "created_ms": 0,
    }))
    .unwrap();
    app.on_reply(AppMsg::Reply(
        Pending::WorkspaceMade("fresh".into()),
        Ok(Reply::Workspace { info }),
    ));
    assert!(app.workspaces.iter().any(|w| w.name == "fresh"));
    assert_eq!(app.workspace, "fresh");
}

#[test]
fn bang_starts_another_shell_in_this_worktree_and_c_n_starts_again() {
    let mut app = app();
    with_agents(&mut app);
    let spawns = |app: &mut App| {
        let mut v = Vec::new();
        while let Ok(m) = app.rx.try_recv() {
            if let AppMsg::Reply(Pending::Spawned { split, spec, .. }, _) = m {
                v.push((split, spec));
            }
        }
        v
    };
    spawns(&mut app);
    act(&mut app, "shell.new");
    act(&mut app, "shell.new");
    let v = spawns(&mut app);
    assert_eq!(v.len(), 2, "each press starts one");
    for (split, spec) in v {
        assert_eq!(split, None, "full sized");
        assert_eq!(spec.worktree.as_deref(), Some("p1-root"));
        assert!(spec.agent.is_none() && spec.argv.is_empty() && !spec.quick, "a plain shell");
    }
    act(&mut app, "session.again");
    let v = spawns(&mut app);
    assert!(v[0].1.again && v[0].1.worktree.as_deref() == Some("p1-root"));
    // Its label says what it starts.
    assert_eq!(app.again_label(), "claude");
    let codex = ptyro_core::session::LastLaunch {
        agent: Some("codex".into()),
        profile: Some("work".into()),
        ..Default::default()
    };
    app.again = Some((Some("p1-root".into()), codex.clone()));
    assert_eq!(app.again_label(), "codex@work");
    // Another worktree's answer isn't this one's.
    app.again = Some((Some("p2-root".into()), codex));
    assert_eq!(app.again_label(), "claude");
    for a in ["shell.new", "session.again"] {
        assert!(app.keymap.key_for(a).is_some(), "{a} has a key");
    }
    // C-n is quick new, after the prefix and in the sidebar.
    for t in [Table::Prefix, Table::Nav] {
        assert_eq!(
            app.keymap.lookup(t, ptyro_core::config::parse_key("C-n").unwrap()).map(|c| c.action),
            Some("session.again")
        );
    }
}

// ── many machines (MM1.B) ─────────────────────────────────────────────

fn machine(name: &str, state: ptyro_core::model::MachineState) -> ptyro_core::model::MachineInfo {
    ptyro_core::model::MachineInfo {
        name: name.into(),
        transport: ptyro_core::model::MachineTransport::Ssh { target: name.into() },
        state,
        since_ms: Some(0),
        version: Some("0.0.13".into()),
        calls_itself: Some(name.into()),
        workspaces: vec!["work".into()],
        hidden: vec![],
        error: Some(format!("{name} went away")),
        fix: Some("it reconnects by itself when it is back".into()),
        added_ms: 0,
    }
}

/// Our project p1 in `main`, and laptop2's workspace `work` with one session.
fn with_laptop2(app: &mut App, state: ptyro_core::model::MachineState) -> SessionInfo {
    with_project(app);
    let mut w: WorkspaceInfo = serde_json::from_value(serde_json::json!({
        "id": "rw", "name": "laptop2:work", "profile": "laptop2:default", "notify": "all",
        "projects": [], "created_ms": 0,
    }))
    .unwrap();
    w.machine = Some("laptop2".into());
    app.workspaces.push(w);
    app.machines.push(machine("laptop2", state));
    let mut s = session("laptop2:fix-flaky-test");
    s.machine = Some("laptop2".into());
    s.workspace = Some("laptop2:work".into());
    app.sessions.push(s.clone());
    s
}

#[test]
fn every_workspace_is_in_the_sidebar_and_the_selected_one_is_where_you_are() {
    let mut app = app();
    let remote = with_laptop2(&mut app, ptyro_core::model::MachineState::Online);
    let rows = app.rows();
    assert!(rows.contains(&Row::Workspace("main".into())));
    let at = rows.iter().position(|r| *r == Row::Workspace("laptop2:work".into())).unwrap();
    // A session outside every project is in the workspace's SHELLS (SPEC §23.3).
    assert_eq!(rows[at + 1], Row::Shells("laptop2:work".into()));
    assert_eq!(rows[at + 2], Row::Session(remote.id), "its session under its header");
    let shown = screen(&app);
    assert!(shown.contains("laptop2 / work"), "{shown}");
    assert!(!shown.contains("laptop2:fix-flaky-test"), "no machine twice in its rows: {shown}");
    // Selecting there makes it the workspace you're in: `n` goes there.
    app.focus = Focus::Sidebar;
    app.set_sel(&rows, at + 1);
    assert_eq!(app.workspace, "laptop2:work");
    // The title, under the tab strip (two machines, SPEC §11.2k).
    assert!(screen(&app).lines().nth(1).unwrap().contains("laptop2 / work"));
    // Showing a session of ours brings you back.
    let ours = placed("mine", Some("p1"), Some("p1-root"));
    app.sessions.push(ours.clone());
    app.focus = Focus::Pane;
    app.show(ours.id, None);
    assert_eq!(app.workspace, "main");
    // `w`, then a workspace: its header, unfolded and selected; the panes stay.
    app.collapsed.insert(crate::tree::fold_key("laptop2:work"));
    app.picked(Target::Workspace("laptop2:work".into()), Purpose::Workspace);
    assert_eq!(app.focus, Focus::Sidebar);
    assert_eq!(app.selected_row(), Some(Row::Workspace("laptop2:work".into())));
    assert!(app.rows().contains(&Row::Session(remote.id)));
    assert_eq!(app.focused_session(), Some(ours.id));
}

/// TABS (SPEC §11.2k): the strip over the sidebar, picked by a click, by keys and the
/// palette; the tree follows it; saved with the view; going to something outside it
/// switches tab; a new workspace defaults to it; a tab that goes falls back to `all`.
#[test]
fn the_tab_strip_picks_a_machine_and_profile_and_going_elsewhere_follows() {
    use crossterm::event::{MouseButton, MouseEventKind as K};
    let mut app = app();
    app.machine = Some("laptop1".into());
    // One machine, one profile: no strip, nothing moves down.
    with_project(&mut app);
    let ours = placed("mine", Some("p1"), Some("p1-root"));
    app.sessions.push(ours.clone());
    assert!(crate::ui::tab_strip(&app, 30).is_none());
    assert_eq!(crate::ui::sidebar_head(&app), 2);
    act(&mut app, "sidebar.tab_all");
    assert!(app.toast.as_ref().is_some_and(|t| t.text.starts_with("no tabs")));
    app.workspaces.clear();
    app.projects.clear();
    app.worktrees.clear();
    let mut blocked = with_laptop2(&mut app, ptyro_core::model::MachineState::Offline);
    // Another machine's profile arrives with its name on (SPEC §16.4b).
    blocked.profile = "laptop2:default".into();
    blocked.kind = SessionKind::Agent;
    blocked.status = Some(ptyro_core::status::StatusRecord::new(
        AgentStatus::Blocked,
        ptyro_core::status::Confidence::High,
        ptyro_core::status::SignalSource::Hook,
    ));
    app.sessions.retain(|s| s.id != blocked.id);
    app.sessions.push(blocked.clone());
    let here = Scope::new(None, "default");
    let there = Scope::new(Some("laptop2".into()), "default");
    // The strip, first line: all, this machine, laptop2 with what waits there and its link.
    app.sidebar_width = 50;
    let shown = screen(&app);
    let first = shown.lines().next().unwrap();
    assert!(
        first.contains(" all ⚠1 ")
            && first.contains(" laptop1 ")
            && first.contains(" laptop2 ⚠1 offline "),
        "{first}"
    );
    // The keys are said where the sidebar's are.
    app.focus = Focus::Sidebar;
    assert!(screen(&app).contains("{} tab"), "{}", screen(&app));
    // A click on laptop2's tab: only its workspace is listed.
    let side = app.sidebar_area().unwrap();
    let strip = crate::ui::tab_strip(&app, side.width).unwrap();
    let chip = strip.chips.iter().find(|c| c.scope.as_ref() == Some(&there)).unwrap();
    app.on_mouse(&mouse(K::Down(MouseButton::Left), side.x + chip.from + 1, side.y));
    assert_eq!(app.scope.as_ref(), Some(&there));
    let rows = app.rows();
    assert!(!rows.contains(&Row::Workspace("main".into())), "{rows:?}");
    assert!(rows.contains(&Row::Session(blocked.id)));
    assert_eq!(app.ordered(), [blocked.id], "numbers and j/k follow the tab");
    // The filter chips moved a line down with the strip: a click there still filters.
    let chips = crate::ui::filter_chips(&app, side.width);
    let (_, _, from, _) = chips.iter().find(|c| c.0 == Show::Running).unwrap();
    app.on_mouse(&mouse(K::Down(MouseButton::Left), side.x + from + 1, side.y + 2));
    assert_eq!(app.show, Show::Running);
    app.show = Show::All;
    // Keys: round, `all` among them.
    act(&mut app, "sidebar.tab_next");
    assert_eq!(app.scope, None);
    act(&mut app, "sidebar.tab_next");
    assert_eq!(app.scope.as_ref(), Some(&here));
    act(&mut app, "sidebar.tab_prev");
    assert_eq!(app.scope, None);
    act(&mut app, "sidebar.tab_prev");
    assert_eq!(app.scope.as_ref(), Some(&there));
    // The palette has each tab.
    act(&mut app, "palette");
    let Some(Overlay::Picker { palette, .. }) = &app.overlay else { panic!("no palette") };
    let tabs: Vec<String> = (0..palette.filtered.len())
        .map(|i| palette.item(i))
        .filter(|it| matches!(it.target, Target::Tab(_)))
        .map(|it| it.label.clone())
        .collect();
    assert_eq!(tabs, ["tab all", "tab laptop1", "tab laptop2"]);
    app.overlay = None;
    app.picked(Target::Tab(Some(here.clone())), Purpose::Palette);
    assert_eq!(app.scope.as_ref(), Some(&here));
    // Saved with the view; one that is gone by the next load is `all`.
    let saved = serde_json::to_value(app.view_requests().unwrap()[0].clone()).unwrap();
    let view = saved["view"].clone();
    assert_eq!(view["scope"], serde_json::json!({"profile": "default"}));
    app.scope = None;
    app.apply_view(Some(view.clone()));
    assert_eq!(app.scope.as_ref(), Some(&here));
    let mut gone = view.clone();
    gone["scope"] = serde_json::json!({"profile": "nobody"});
    app.apply_view(Some(gone));
    assert_eq!(app.scope_shown(), None);
    // Going to a session outside the tab: its tab.
    app.scope = Some(here.clone());
    app.pick(blocked.id);
    assert_eq!(app.scope.as_ref(), Some(&there));
    assert_eq!(app.selected_row(), Some(Row::Session(blocked.id)));
    // `w` to a workspace outside it: the workspace's tab.
    app.picked(Target::Workspace("main".into()), Purpose::Workspace);
    assert_eq!(app.scope.as_ref(), Some(&here));
    assert_eq!(app.selected_row(), Some(Row::Workspace("main".into())));
    // A new session that lands outside the tab (the wizard picked another profile): its
    // tab, as the daemon's answer shows it.
    app.scope = Some(there.clone());
    let fresh = placed("fresh", Some("p1"), Some("p1-root"));
    let spawned = Pending::Spawned { split: None, spec: Box::default(), back: false };
    app.on_reply(AppMsg::Reply(spawned, Ok(Reply::Session { info: fresh.clone() })));
    assert_eq!(app.scope.as_ref(), Some(&here));
    assert_eq!(app.selected_row(), Some(Row::Session(fresh.id)));
    // A new workspace under laptop2's tab: laptop2 is the machine picked.
    app.scope = Some(there.clone());
    app.picked(Target::NewWorkspace, Purpose::Workspace);
    let Some(Overlay::Picker { palette, purpose: Purpose::NewWorkspaceOn }) = &app.overlay else {
        panic!("no machine picker")
    };
    assert_eq!(palette.selected_target(), Some(&Target::Machine("laptop2".into())));
    app.overlay = None;
    // laptop2's last workspace and session go: its tab does, and `all` is shown.
    app.workspaces.retain(|w| w.machine.is_none());
    app.sessions.retain(|s| s.machine.is_none());
    assert_eq!(app.scope_shown(), None);
}

/// Two tabs, laptop1 and laptop2 (each machine's `default`), with laptop2's session.
fn two_machines(app: &mut App) -> (Scope, Scope, SessionInfo) {
    app.machine = Some("laptop1".into());
    let mut far = with_laptop2(app, ptyro_core::model::MachineState::Online);
    app.sessions.retain(|s| s.id != far.id);
    far.profile = "laptop2:default".into();
    app.sessions.push(far.clone());
    (Scope::new(None, "default"), Scope::new(Some("laptop2".into()), "default"), far)
}

/// After a restart the linked machine's mirror is empty until its link is back: the tab
/// saved on it shows `all` meanwhile, stays picked and saved, and comes back with it.
#[test]
fn a_saved_linked_machine_tab_waits_for_its_mirror_instead_of_being_lost() {
    let mut app = app();
    let (_, there, far) = two_machines(&mut app);
    app.set_scope(Some(there.clone()));
    let view =
        serde_json::to_value(app.view_requests().unwrap()[0].clone()).unwrap()["view"].clone();
    let (theirs, rest): (Vec<WorkspaceInfo>, Vec<WorkspaceInfo>) =
        app.workspaces.drain(..).partition(|w| w.machine.is_some());
    app.workspaces = rest;
    app.sessions.retain(|s| s.machine.is_none());
    app.scope = None;
    app.apply_view(Some(view));
    assert_eq!(app.scope.as_ref(), Some(&there), "still the one picked");
    assert_eq!(app.scope_shown(), None, "all, meanwhile");
    assert!(app.rows().contains(&Row::Workspace("main".into())));
    let _ = screen(&app);
    let saved = serde_json::to_value(app.view_requests().unwrap()[0].clone()).unwrap();
    assert_eq!(saved["view"]["scope"], serde_json::to_value(&there).unwrap(), "saved as is");
    // The mirror arrives: the tab is back.
    app.workspaces.extend(theirs);
    app.sessions.push(far.clone());
    assert_eq!(app.scope_shown(), Some(&there));
    let rows = app.rows();
    assert!(rows.contains(&Row::Session(far.id)), "{rows:?}");
    assert!(!rows.contains(&Row::Workspace("main".into())), "{rows:?}");
}

/// A tab change with the sidebar focused moves the workspace you're in to one it shows.
#[test]
fn a_tab_change_in_the_sidebar_moves_the_workspace_you_are_in_to_one_it_shows() {
    let mut app = app();
    let ws = |name: &str, profile: &str, projects: &[&str]| -> WorkspaceInfo {
        serde_json::from_value(serde_json::json!({
            "id": name, "name": name, "profile": profile, "projects": projects,
            "notify": "all", "created_ms": 0,
        }))
        .unwrap()
    };
    app.projects.push(project("p1", "myrepo"));
    app.worktrees.push(root("p1"));
    app.workspaces = vec![ws("job", "work", &["p1"]), ws("home", "me", &[])];
    let mut build = placed("build", Some("p1"), Some("p1-root"));
    build.profile = "work".into();
    app.sessions.push(build);
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Workspace("job".into())).unwrap();
    app.set_sel(&rows, at);
    assert_eq!(app.workspace, "job");
    act(&mut app, "sidebar.tab_next");
    assert_eq!(app.scope_shown(), Some(&Scope::new(None, "me")));
    assert_eq!(app.workspace, "home", "a workspace `[me]` lists");
    assert_eq!(app.selected_row(), Some(Row::Workspace("home".into())));
}

/// Revealing a session the filter hides anyway doesn't switch tab (SPEC §11.2k).
#[test]
fn a_reveal_switches_no_tab_for_a_session_the_filter_hides() {
    let mut app = app();
    let (here, there, far) = two_machines(&mut app);
    app.sessions.iter_mut().find(|s| s.id == far.id).unwrap().state =
        ProcessState::Exited { code: Some(0), signal: None };
    app.scope = Some(here.clone());
    app.show = Show::Running;
    app.reveal(far.id);
    assert_eq!(app.scope_shown(), Some(&here), "hidden there too: the tab stays");
    app.show = Show::All;
    app.reveal(far.id);
    assert_eq!(app.scope_shown(), Some(&there));
}

/// A trackpad's flick over the strip moves one tab, not one per event.
#[test]
fn the_wheel_over_the_strip_moves_one_tab_per_turn() {
    use crossterm::event::MouseEventKind as K;
    let mut app = app();
    let (here, there, _) = two_machines(&mut app);
    let side = app.sidebar_area().unwrap();
    let wheel = |app: &mut App| app.on_mouse(&mouse(K::ScrollDown, side.x + 1, side.y));
    for _ in 0..5 {
        wheel(&mut app);
    }
    assert_eq!(app.scope_shown(), Some(&here), "one tab on from `all`");
    // A moment later the next turn moves on.
    app.tab_wheel_at = Instant::now().checked_sub(TAB_WHEEL_GAP * 2);
    wheel(&mut app);
    assert_eq!(app.scope_shown(), Some(&there));
}

/// A reveal waiting for its row doesn't take back a tab you picked meanwhile.
#[test]
fn a_pending_reveal_leaves_a_tab_picked_meanwhile_alone() {
    let mut app = app();
    let (here, there, far) = two_machines(&mut app);
    // laptop2's workspace isn't mirrored yet: its session is listed under ours under `all`,
    // so laptop2's tab can't place it.
    app.workspaces.retain(|w| w.machine.is_none());
    app.scope = Some(here.clone());
    app.reveal(far.id);
    assert_eq!(app.scope_shown(), Some(&there));
    assert!(app.revealing.is_some_and(|r| r.2), "waits, and may still switch");
    app.set_scope(Some(here.clone()));
    app.retry_reveal();
    assert_eq!(app.scope_shown(), Some(&here), "the tab picked stays");
    assert!(app.revealing.is_some_and(|r| !r.2), "it still selects its row once it can");
    // Without the pick, a retry would have switched.
    app.revealing.as_mut().unwrap().2 = true;
    app.retry_reveal();
    assert_eq!(app.scope_shown(), Some(&there));
}

/// The palette's worktree jump shows a session the tab lists, so it switches no tab; a
/// linked machine's tab carries its usage, as this machine's do.
#[test]
fn a_worktree_jump_keeps_the_tab_and_every_tab_carries_its_usage() {
    let mut app = app();
    with_project(&mut app);
    let mut build = placed("build", Some("p1"), Some("p1-root"));
    build.profile = "work".into();
    let mut side = placed("side", Some("p1"), Some("p1-root"));
    side.profile = "me".into();
    app.sessions.extend([build, side.clone()]);
    let me = Scope::new(None, "me");
    app.scope = Some(me.clone());
    app.picked(Target::Worktree("p1-root".into()), Purpose::Palette);
    assert_eq!(app.scope_shown(), Some(&me));
    assert_eq!(app.focused_session(), Some(side.id));
    // Usage: laptop2's comes named as its tab names its profile.
    let mut app = app_with_laptop2_usage();
    app.sidebar_width = 60;
    let first = screen(&app).lines().next().unwrap().to_owned();
    assert!(first.contains(" laptop2 42% "), "{first}");
}

fn app_with_laptop2_usage() -> App {
    let mut app = app();
    two_machines(&mut app);
    let usage = ptyro_core::status::Usage {
        profile: "laptop2:default".into(),
        machine: Some("laptop2".into()),
        agent: "claude".into(),
        windows: vec![ptyro_core::status::UsageWindow {
            name: "5h".into(),
            used_percent: 42,
            resets_at_ms: None,
        }],
        ..Default::default()
    };
    app.usage.insert((usage.profile.clone(), usage.agent.clone()), usage);
    app
}

#[test]
fn a_strip_wider_than_the_sidebar_keeps_the_selected_tab_in_sight() {
    let mut app = app();
    app.machine = Some("laptop1".into());
    for p in ["alpha", "bravo", "charlie", "delta", "echo"] {
        app.workspaces.push(
            serde_json::from_value(serde_json::json!({
                "id": p, "name": p, "profile": p, "projects": [], "notify": "all",
                "created_ms": 0,
            }))
            .unwrap(),
        );
    }
    let strip = crate::ui::tab_strip(&app, 20).unwrap();
    assert_eq!(strip.chips[0].scope, None);
    assert!(strip.left.is_none() && strip.right == Some(19), "more to the right");
    app.scope = Some(Scope::new(None, "echo"));
    let strip = crate::ui::tab_strip(&app, 20).unwrap();
    let last = strip.chips.last().unwrap();
    assert_eq!(last.scope, app.scope, "the selected one shows");
    assert!(last.to <= 20 && strip.left == Some(0) && strip.right.is_none());
    // `‹` moves back one.
    app.tab_click(0, 20);
    assert_eq!(app.scope, Some(Scope::new(None, "delta")));
}

#[test]
fn an_offline_machine_says_so_where_its_things_are_and_offers_the_fix() {
    let mut app = app();
    let remote = with_laptop2(&mut app, ptyro_core::model::MachineState::Offline);
    let shown = screen(&app);
    assert!(shown.contains("laptop2 / work offline"), "{shown}");
    assert!(!shown.contains("[laptop2:"), "a machine's own default profile has no badge: {shown}");
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Workspace("laptop2:work".into())).unwrap();
    app.focus = Focus::Sidebar;
    app.set_sel(&rows, at);
    assert_eq!(app.context_hint().as_deref(), Some("it reconnects by itself when it is back"));
    let menu = app.row_actions(&Row::Workspace("laptop2:work".into()));
    for a in ["machine.retry", "machine.hide", "machine.remove", "session.new"] {
        assert!(menu.contains(&a), "{a}: {menu:?}");
        assert!(crate::keymap::spec(a).is_some(), "{a} is an action");
    }
    // Its session's pane says it too.
    app.focus = Focus::Pane;
    app.show(remote.id, None);
    let shown = screen(&app);
    assert!(shown.contains("laptop2 offline since"), "{shown}");
    // News of it coming back is said once.
    app.machine_news(machine("laptop2", ptyro_core::model::MachineState::Online));
    assert!(app.toast.as_ref().is_some_and(|t| t.text.contains("laptop2 is back")));
}

#[test]
fn a_new_workspace_asks_which_machine_and_is_made_there() {
    let mut app = app();
    with_laptop2(&mut app, ptyro_core::model::MachineState::Online);
    app.picked(Target::NewWorkspace, Purpose::Workspace);
    let Some(Overlay::Picker { palette, purpose: Purpose::NewWorkspaceOn }) = &app.overlay else {
        panic!("asks where")
    };
    assert_eq!(palette.item(1).label, "laptop2");
    app.picked(Target::Machine("laptop2".into()), Purpose::NewWorkspaceOn);
    let Some(Overlay::Form(form)) = &app.overlay else { panic!("the form") };
    assert!(form.title.contains("on laptop2"), "{}", form.title);
    // Taken there already: said on ⏎, and the form stays.
    let typed = |app: &mut App, s: &str| {
        for c in s.chars() {
            app.overlay_key(KeyEvent::new(KeyCode::Char { c }, Mods::NONE));
        }
    };
    typed(&mut app, "work");
    app.overlay_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
    let Some(Overlay::Form(form)) = &app.overlay else { panic!("still the form") };
    assert!(form.error.as_deref().unwrap_or("").contains("exists"), "{:?}", form.error);
    while app.rx.try_recv().is_ok() {}
    app.overlay_key(KeyEvent::new(KeyCode::Char { c: 'u' }, Mods(Mods::CTRL)));
    typed(&mut app, "spikes");
    app.overlay_key(KeyEvent::new(KeyCode::Enter, Mods::NONE));
    let mut asked = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::WorkspaceMade(n), _) = m {
            asked = Some(n);
        }
    }
    assert_eq!(
        asked.as_deref(),
        Some("laptop2:spikes"),
        "the name carries the machine: made there"
    );
}

fn toast_text(app: &App) -> String {
    app.toast.as_ref().map(|t| t.text.clone()).unwrap_or_default()
}

/// A key typed at the terminal, through everything that routes it.
fn press(app: &mut App, c: char, mods: crossterm::event::KeyModifiers) {
    app.on_key(&crossterm::event::KeyEvent::new(crossterm::event::KeyCode::Char(c), mods));
}

#[test]
fn z_folds_the_whole_sidebar_and_again_puts_back_what_was_open() {
    use crossterm::event::KeyModifiers as M;
    let mut app = app();
    with_project(&mut app);
    app.projects.push(project("p2", "other"));
    app.worktrees.push(root("p2"));
    app.workspaces.push(
        serde_json::from_value(serde_json::json!({
            "id": "w2", "name": "side", "profile": "default", "projects": ["p2"],
            "notify": "all", "created_ms": 0,
        }))
        .unwrap(),
    );
    let a = placed("claude", Some("p1"), Some("p1-root"));
    let b = placed("codex", Some("p2"), Some("p2-root"));
    app.sessions = vec![a.clone(), b.clone()];
    // One thing folded by hand first: it is what comes back.
    app.collapsed.insert("p2-root".into());
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Session(a.id)).unwrap();
    app.set_sel(&rows, at);

    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(
        app.rows(),
        [Row::Workspace("main".into()), Row::Workspace("side".into())],
        "one line a workspace"
    );
    assert_eq!(app.selected_row(), Some(Row::Workspace("main".into())), "where it folded");
    // Every level is folded, so a workspace opened by hand shows its projects folded.
    app.collapsed.remove(&crate::tree::fold_key("main"));
    assert_eq!(
        app.rows(),
        [
            Row::Workspace("main".into()),
            Row::Project("p1".into()),
            Row::Shells("main".into()),
            Row::Workspace("side".into()),
        ]
    );
    app.collapsed.insert(crate::tree::fold_key("main"));

    press(&mut app, 'Z', M::SHIFT);
    let rows = app.rows();
    assert!(rows.contains(&Row::Session(a.id)), "open again: {rows:?}");
    assert!(rows.contains(&Row::Worktree("p2-root".into())));
    assert!(!rows.contains(&Row::Session(b.id)), "folded by hand before, still folded");
    assert_eq!(app.collapsed, HashSet::from(["p2-root".to_owned()]));
    assert_eq!(app.selected_row(), Some(Row::Workspace("main".into())));

    // After the prefix too, from a pane, and both help screens list it.
    app.focus = Focus::Pane;
    app.run(&Command { action: "sidebar.fold_all", arg: None });
    assert_eq!(app.rows().len(), 2);
    assert_eq!(app.keymap.key_in(Table::Prefix, "sidebar.fold_all").as_deref(), Some("C-z"));
    app.prefix = true;
    app.prefix_at = Some(Instant::now() - Duration::from_secs(5));
    let shown = screen(&app);
    assert!(shown.contains("C-z fold all"), "the which-key menu: {shown}");
    app.prefix = false;
    app.prefix_at = None;
    let help: String = crate::ui::help_lines(&app, "fold_all")
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect::<String>() + "\n")
        .collect();
    // Each line starts with its key, in 14 columns.
    let keys: Vec<String> = help
        .lines()
        .filter(|l| l.contains("sidebar.fold_all"))
        .map(|l| l.chars().take(14).collect::<String>().trim().to_owned())
        .collect();
    assert!(keys.iter().any(|k| k == "Z"), "{help}");
    assert!(keys.iter().any(|k| k.ends_with(" C-z")), "{help}");
}

#[test]
fn what_arrives_while_the_sidebar_is_folded_opens_with_the_rest() {
    use crossterm::event::KeyModifiers as M;
    let mut app = app();
    app.focus = Focus::Sidebar;
    press(&mut app, 'Z', M::SHIFT);
    let toast = app.toast.as_ref().map(|t| t.text.clone()).unwrap_or_default();
    assert_eq!(toast, "nothing in the sidebar to fold");
    with_project(&mut app);
    let a = placed("claude", Some("p1"), Some("p1-root"));
    app.sessions = vec![a.clone()];
    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(app.rows(), [Row::Workspace("main".into())]);
    // A worktree under the folded workspace: still all folded, so `Z` opens it all, that
    // too.
    let mut wt = root("p1");
    wt.id = "p1-two".into();
    wt.is_root = false;
    app.worktrees.push(wt);
    press(&mut app, 'Z', M::SHIFT);
    let rows = app.rows();
    assert!(rows.contains(&Row::Session(a.id)), "{rows:?}");
    assert!(rows.contains(&Row::Worktree("p1-two".into())), "{rows:?}");
    assert!(app.collapsed.is_empty(), "{:?}", app.collapsed);
    // A new session while it is folded: its workspace opens to show it, selected.
    press(&mut app, 'Z', M::SHIFT);
    let fresh = placed("codex", Some("p1"), Some("p1-root"));
    spawned(&mut app, &fresh, false);
    assert!(app.rows().contains(&Row::Session(fresh.id)), "{:?}", app.rows());
    assert_eq!(app.selected_row(), Some(Row::Session(fresh.id)));
    // Folded by hand, with nothing saved: `Z` opens what shows, and the folds under it stay.
    app.folded_before = None;
    app.collapsed = HashSet::from([crate::tree::fold_key("main"), "p1-two".to_owned()]);
    app.focus = Focus::Sidebar;
    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(app.collapsed, HashSet::from(["p1-two".to_owned()]));
    let toast = app.toast.as_ref().map(|t| t.text.clone()).unwrap_or_default();
    assert_eq!(toast, "sidebar unfolded");
}

#[test]
fn after_z_a_workspace_opens_by_hand_and_a_fold_of_your_own_is_what_z_keeps() {
    use crossterm::event::KeyModifiers as M;
    let mut app = app();
    with_project(&mut app);
    let a = placed("claude", Some("p1"), Some("p1-root"));
    app.sessions = vec![a.clone()];
    app.focus = Focus::Sidebar;
    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(app.selected_row(), Some(Row::Workspace("main".into())));
    // ⏎ on its header opens it, its levels still folded; h folds it again, l opens it.
    app.run(&Command { action: "nav.open", arg: None });
    let open =
        [Row::Workspace("main".into()), Row::Project("p1".into()), Row::Shells("main".into())];
    assert_eq!(app.rows(), open);
    app.run(&Command { action: "nav.collapse", arg: None });
    assert_eq!(app.rows(), [Row::Workspace("main".into())]);
    app.run(&Command { action: "nav.expand", arg: None });
    assert_eq!(app.rows(), open);
    assert!(app.folded_before.is_none(), "a change of your own: nothing stale kept");
    // Going to the session, then a fold of your own: `Z`, `Z` gives back that fold, not
    // the layout from before the first `Z`.
    app.collapsed.clear();
    press(&mut app, 'Z', M::SHIFT);
    app.show(a.id, None);
    app.focus = Focus::Sidebar;
    let rows = app.rows();
    let wt = rows.iter().position(|r| *r == Row::Worktree("p1-root".into())).unwrap();
    app.set_sel(&rows, wt);
    app.run(&Command { action: "nav.collapse", arg: None });
    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(app.rows(), [Row::Workspace("main".into())]);
    press(&mut app, 'Z', M::SHIFT);
    let rows = app.rows();
    assert!(rows.contains(&Row::Worktree("p1-root".into())), "{rows:?}");
    assert!(!rows.contains(&Row::Session(a.id)), "the hand fold stays: {rows:?}");
    // A click on a folded workspace's header opens it, as it does a project's.
    use crossterm::event::{MouseButton, MouseEventKind as K};
    press(&mut app, 'Z', M::SHIFT);
    let side = app.sidebar_area().unwrap();
    app.on_mouse(&mouse(K::Down(MouseButton::Left), side.x + 2, side.y + 2));
    assert!(app.rows().contains(&Row::Project("p1".into())), "{:?}", app.rows());
}

#[test]
fn going_to_a_session_while_folded_still_lets_z_put_back_what_was_open() {
    use crossterm::event::KeyModifiers as M;
    let mut app = app();
    with_project(&mut app);
    app.projects.push(project("p2", "other"));
    app.worktrees.push(root("p2"));
    app.workspaces.push(
        serde_json::from_value(serde_json::json!({
            "id": "w2", "name": "side", "profile": "default", "projects": ["p2"],
            "notify": "all", "created_ms": 0,
        }))
        .unwrap(),
    );
    let a = placed("claude", Some("p1"), Some("p1-root"));
    let b = placed("codex", Some("p2"), Some("p2-root"));
    app.sessions = vec![a.clone(), b.clone()];
    app.focus = Focus::Sidebar;
    press(&mut app, 'Z', M::SHIFT);
    // Going to a session (`C-q n`, the palette, `a`) opens its workspace to show it.
    app.show(a.id, None);
    assert!(app.rows().contains(&Row::Session(a.id)));
    app.focus = Focus::Sidebar;
    press(&mut app, 'Z', M::SHIFT);
    assert_eq!(app.rows().len(), 2, "folded again: {:?}", app.rows());
    press(&mut app, 'Z', M::SHIFT);
    let rows = app.rows();
    assert!(rows.contains(&Row::Session(a.id)) && rows.contains(&Row::Session(b.id)), "{rows:?}");
    assert!(app.collapsed.is_empty() && app.folded_before.is_none());
}

/// What the TUI asked the daemon since the last call (not connected: each comes back).
fn asked(app: &mut App) -> Vec<Pending> {
    let mut out = Vec::new();
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(p, _) = m {
            out.push(p);
        }
    }
    out
}

// ── SHELLS (SPEC §23.6, ROADMAP SH.2) ──────────────────────────────────────

fn loose(name: &str, slot: u32) -> SessionInfo {
    let mut s = session(name);
    s.loose = true;
    s.slot = Some(slot);
    s.workspace = Some("main".into());
    s.argv = vec!["/bin/zsh".into()];
    s
}

/// The spawn the TUI asked for, if any (no daemon here: it comes back unanswered).
fn spawn_asked(app: &mut App) -> Option<SpawnSpec> {
    let mut found = None;
    while let Ok(m) = app.rx.try_recv() {
        if let AppMsg::Reply(Pending::Spawned { spec, .. }, _) = m {
            found = Some(*spec);
        }
    }
    found
}

#[test]
fn shells_are_a_section_by_number_and_keep_out_of_the_sidebar_s_numbers() {
    let mut app = app();
    let (agent, _) = with_agents(&mut app);
    let (two, one) = (loose("htop", 2), loose("dl", 1));
    app.sessions.extend([two.clone(), one.clone()]);
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Shells("main".into())).expect("SHELLS");
    assert_eq!(rows[at + 1], Row::Session(one.id), "by number, not by age");
    assert_eq!(rows[at + 2], Row::Session(two.id));
    // `C-q 1…9` count the other sessions; a shell's number is its own.
    let numbered = app.numbered();
    assert_eq!(numbered.first(), Some(&agent));
    assert!(!numbered.contains(&one.id) && !numbered.contains(&two.id));
    let shown = screen(&app);
    assert!(shown.contains("SHELLS"), "{shown}");
    assert!(shown.contains(" 1 "), "{shown}");
    // `when-used` hides an empty section; `always` shows ＋ new shell in one.
    app.sessions.retain(|s| !s.loose);
    assert!(app.rows().contains(&Row::ShellNew("main".into())));
    app.config.shell.section = ptyro_core::config::ShellsSection::WhenUsed;
    assert!(!app.rows().iter().any(|r| matches!(r, Row::Shells(_) | Row::ShellNew(_))));
}

#[test]
fn alt_n_shows_a_shell_and_an_empty_number_starts_one_there() {
    let mut app = app();
    with_agents(&mut app);
    let two = loose("htop", 2);
    app.sessions.push(two.clone());
    while app.rx.try_recv().is_ok() {}
    app.run(&Command { action: "shells.go", arg: Some("2".into()) });
    assert_eq!(app.focused_session(), Some(two.id));
    app.run(&Command { action: "shells.go", arg: Some("5".into()) });
    let spec = spawn_asked(&mut app).expect("a new shell was asked for");
    assert!(spec.loose && spec.slot == Some(5), "{spec:?}");
    assert_eq!(spec.workspace.as_deref(), Some("main"));
    // It starts in the pane's directory (the shown shell's).
    assert_eq!(spec.cwd, two.cwd);
    // The keys: Alt-1…9 by default, and off with `[shell] alt_digits = false`.
    let alt3 = KeyEvent::new(KeyCode::Char { c: '3' }, Mods(Mods::ALT));
    let c = app.keymap.lookup(Table::Global, alt3).expect("M-3");
    assert_eq!((c.action, c.number()), ("shells.go", Some(3)));
    // Global means anywhere: the Library, which has the keyboard, doesn't swallow them, and
    // waits aside for `session.last`.
    app.run(&Command { action: "kb.open", arg: None });
    assert!(app.over.is_some() && app.focus == Focus::Pane);
    press(&mut app, '2', crossterm::event::KeyModifiers::ALT);
    assert!(app.over.is_none(), "the Library stepped aside");
    assert_eq!(app.focused_session(), Some(two.id));
    assert!(app.over_aside.is_some(), "`session.last` brings it back");
    let mut config = Config::default();
    config.shell.alt_digits = false;
    let (off, _) = crate::keymap::Keymap::new(&config);
    assert!(off.lookup(Table::Global, alt3).is_none());
}

/// Shell 3 as a window of two panes (SPEC §23.17): `a` left, `b` right (30/70), `b` focused.
fn window_of_two(app: &mut App) -> (SessionInfo, SessionInfo) {
    use ptyro_core::window::{PaneTree, SplitDir, WindowLayout};
    let layout = WindowLayout {
        root: PaneTree::Split {
            dir: SplitDir::Right,
            share: 300,
            a: Box::new(PaneTree::Pane { pane: 1 }),
            b: Box::new(PaneTree::Pane { pane: 2 }),
        },
        focus: 2,
        zoom: false,
    };
    let (mut a, mut b) = (loose("left", 3), loose("right", 3));
    (a.pane, b.pane) = (Some(1), Some(2));
    (a.layout, b.layout) = (Some(layout.clone()), Some(layout));
    app.sessions.extend([a.clone(), b.clone()]);
    (a, b)
}

#[test]
fn a_split_of_a_shell_in_shells_asks_the_daemon_for_a_pane_of_its_window() {
    let mut app = app();
    with_agents(&mut app);
    let one = loose("dl", 1);
    app.sessions.push(one.clone());
    app.show(one.id, None);
    while app.rx.try_recv().is_ok() {}
    app.run(&Command { action: "pane.split_right", arg: None });
    key(&mut app, KeyCode::Enter, Mods::NONE);
    // `ShellSplit`: the daemon starts the copy where the shell is, and places it in the
    // window; no spawn in a directory that a worktree could claim (the old bug).
    let spec = spawn_asked(&mut app).expect("a pane was asked for");
    assert_eq!(spec, SpawnSpec::default(), "not a plain spawn: {spec:?}");
    assert_eq!(app.layout.panes().len(), 1, "the window's screen comes from the daemon");
}

#[test]
fn showing_a_window_shows_its_whole_layout_and_back_is_the_session_before() {
    let mut app = app();
    let (agent, _) = with_agents(&mut app);
    let (a, b) = window_of_two(&mut app);
    app.show(agent, None);
    app.run(&Command { action: "shells.go", arg: Some("3".into()) });
    assert_eq!(app.focused_session(), Some(b.id), "the pane that had focus there");
    assert_eq!(app.layout.panes().len(), 2);
    let shown: Vec<_> = app.panes.values().filter_map(|p| p.session).collect();
    assert!(shown.contains(&a.id) && shown.contains(&b.id));
    let rects = app.pane_rects();
    let left = rects.iter().find(|(p, _)| app.panes[p].session == Some(a.id)).unwrap().1;
    let right = rects.iter().find(|(p, _)| app.panes[p].session == Some(b.id)).unwrap().1;
    assert!(left.width < right.width, "30/70: {left:?} {right:?}");
    // The agent's screen is kept: ` brings it back.
    app.run(&Command { action: "session.last", arg: None });
    assert_eq!(app.focused_session(), Some(agent));
    // A click on the window's first pane shows the window, that pane focused.
    app.show(a.id, None);
    assert_eq!((app.focused_session(), app.layout.panes().len()), (Some(a.id), 2));
    // The sidebar hangs pane 2 under the window's row.
    let rows = app.rows();
    let at = rows.iter().position(|r| *r == Row::Session(a.id)).unwrap();
    assert_eq!(rows[at + 1], Row::Session(b.id));
    let text = screen(&app);
    assert!(text.contains("└.2") && text.contains("⊞2"), "{text}");
}

#[test]
fn a_window_s_arrangement_goes_to_the_daemon_and_comes_back_from_it() {
    let mut app = app();
    with_agents(&mut app);
    let (a, b) = window_of_two(&mut app);
    app.show(b.id, None);
    app.sync_window();
    let agreed = app.window_seen.clone().and_then(|(_, l)| l).expect("seen");
    // Focus moves here: sent (and taken as agreed until the daemon says otherwise).
    app.focused = app.panes.iter().find(|(_, p)| p.session == Some(a.id)).map(|(k, _)| *k).unwrap();
    while app.rx.try_recv().is_ok() {}
    app.sync_window();
    let sent = app.window_seen.clone().and_then(|(_, l)| l).expect("sent");
    assert_eq!(sent.focus, 1);
    assert_ne!(sent, agreed);
    assert!(!asked(&mut app).is_empty(), "a request went out");
    // The daemon echoes it: nothing more to send.
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(sent.clone());
    }
    app.sync_window();
    assert!(asked(&mut app).is_empty());
    // Two changes here before the first comes back: its echo doesn't undo the second.
    let mut l = sent.clone();
    l.zoom = true;
    app.zoom = true;
    app.sync_window();
    app.zoom = false;
    app.sync_window();
    assert!(!app.zoom);
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(l.clone());
    }
    app.sync_window();
    assert!(!app.zoom, "the echo of the first change is old news");
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(sent.clone());
    }
    app.sync_window();
    assert!(app.window_sent.is_empty(), "caught up");
    // Another client zooms the window: shown here.
    let mut zoomed = sent.clone();
    zoomed.zoom = true;
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(zoomed.clone());
    }
    app.sync_window();
    assert!(app.zoom, "another client's change is shown");
}

/// A scrollback document of these lines (the last `screen` of them the screen), from `source`.
fn scroll_doc(lines: &[&str], screen: u32, source: ScrollbackSource) -> ScrollbackDoc {
    use ptyro_core::screen::{CursorState, RowUpdate, Run};
    ScrollbackDoc {
        source,
        size: ptyro_core::TermSize::new(40, screen as u16),
        history: lines.len() as u32 - screen,
        rows: lines
            .iter()
            .map(|l| RowUpdate {
                y: 0,
                runs: vec![Run { style: 0, text: (*l).into(), wide: false, clusters: None }],
                wrapped: false,
                prompt: l.starts_with('❯'),
            })
            .collect(),
        styles: vec![],
        cursor: CursorState { x: 0, y: screen as u16 - 1, ..CursorState::default() },
    }
}

/// Copy mode on a session of this kind, entered over its terminal's lines.
fn copying(kind: SessionKind) -> (App, SessionId) {
    let mut app = app();
    let mut s = session("claude");
    s.kind = kind;
    app.sessions.push(s.clone());
    app.show(s.id, None);
    app.focus = Focus::Pane;
    let doc = scroll_doc(&["$ old", "s1", "s2"], 2, ScrollbackSource::Terminal);
    app.start_copy(app.focused, &doc, CopyStart::Keys { page_up: false });
    assert!(app.in_copy());
    (app, s.id)
}

fn tab() -> KeyEvent {
    KeyEvent::new(KeyCode::Tab, Mods::NONE)
}

#[test]
fn tab_in_copy_mode_switches_between_the_terminal_and_the_conversation() {
    let (mut app, id) = copying(SessionKind::Agent);
    let pane = app.focused;
    // Where you are, in the pane's header.
    assert!(screen(&app).contains("terminal · Tab: conversation"), "{}", screen(&app));
    // Tab asks for the other view.
    let Some((pending, Request::ReadScrollback { addr, lines: None, view })) =
        app.copy_key_ask(tab())
    else {
        panic!("a ReadScrollback")
    };
    assert_eq!((addr, view), (id.full(), ScrollbackView::Conversation));
    assert!(
        matches!(pending, Pending::Scrollback { pane: p, session, .. } if p == pane && session == id)
    );
    // A second Tab while it's on its way asks nothing more.
    assert!(app.copy_key_ask(tab()).is_none());
    // It arrives: copy mode over the conversation, at its bottom.
    let conv = scroll_doc(
        &["❯ fix the bug", "● Read(src/a.rs)", "  ⎿ 12 lines", "── live screen ──", "s1", "s2"],
        2,
        ScrollbackSource::Conversation,
    );
    app.handle_reply(pending, Ok(Reply::Scrollback { doc: conv }));
    let c = app.panes[&pane].copy.as_ref().expect("still copying");
    assert_eq!(c.source, ScrollbackSource::Conversation);
    assert_eq!(c.cursor.row, 5, "at the bottom, as entering is");
    assert!(!app.panes[&pane].loading);
    assert!(screen(&app).contains("conversation · Tab: terminal"), "{}", screen(&app));
    // `gg` at the top asks for more of the same view, not `Auto`.
    for c in "gggg".chars() {
        if let Some((p, req)) = app.copy_key_ask(KeyEvent::char(c)) {
            assert!(matches!(p, Pending::DeepScrollback(..)));
            let Request::ReadScrollback { view, lines, .. } = req else { panic!() };
            assert_eq!((view, lines), (ScrollbackView::Conversation, Some(1_000_000)));
            break;
        }
        assert!(c == 'g', "no request yet");
    }
    // And Tab from the conversation goes back to the terminal.
    let Some((_, Request::ReadScrollback { view, .. })) = app.copy_key_ask(tab()) else { panic!() };
    assert_eq!(view, ScrollbackView::Terminal);
}

#[test]
fn a_refused_switch_keeps_copy_mode_and_says_why() {
    let (mut app, _) = copying(SessionKind::Agent);
    let pane = app.focused;
    let (pending, _) = app.copy_key_ask(tab()).expect("asked");
    let why = "this session has no conversation to show: it isn't an agent's";
    app.handle_reply(pending, Err(ptyro_core::Error::new(ErrorCode::NotFound, why)));
    let p = &app.panes[&pane];
    let c = p.copy.as_ref().expect("copy mode stays");
    assert_eq!(c.source, ScrollbackSource::Terminal);
    assert!(!p.loading, "Tab works again");
    let t = app.toast.as_ref().expect("a toast");
    assert!(t.error && t.text == why, "{}", t.text);
    assert!(app.copy_key_ask(tab()).is_some());
}

#[test]
fn a_shell_s_copy_mode_has_no_view_badge() {
    let (app, _) = copying(SessionKind::Shell);
    let shown = screen(&app);
    assert!(shown.contains("COPY") && !shown.contains("Tab: conversation"), "{shown}");
}

#[test]
fn news_about_a_window_keeps_the_quick_terminal_s_drawer_and_the_kept_screen() {
    let mut app = app();
    let (agent, _) = with_agents(&mut app);
    app.show(agent, None);
    let (a, _) = window_of_two(&mut app);
    app.show(a.id, None);
    let kept = app.kept.clone();
    assert!(kept.is_some(), "the agent's screen is kept");
    // The quick terminal's drawer under pane 1.
    let host = app.focused;
    let quick = quick("dl.shell", None);
    app.sessions.push(quick.clone());
    let d = app.layout.split_at(host, Dir::Down, 0.7, crate::layout::MAX_WITH_DRAWER).unwrap();
    app.panes.insert(d, PaneState { session: Some(quick.id), ..PaneState::default() });
    app.drawer = Some(crate::quick::Drawer { host, pane: d });
    app.sync_window();
    // News: another client resized the window.
    let mut theirs = a.layout.clone().unwrap();
    if let ptyro_core::window::PaneTree::Split { share, .. } = &mut theirs.root {
        *share = 650;
    }
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(theirs.clone());
    }
    app.sync_window();
    let d = app.drawer.expect("the drawer stays open");
    assert_eq!(app.panes[&d.pane].session, Some(quick.id));
    assert_eq!(app.panes[&d.host].session, Some(a.id), "under the same pane");
    assert_eq!(app.kept, kept, "the kept screen is still the agent's");
}

#[test]
fn another_client_s_focus_is_followed_not_fought() {
    let mut app = app();
    with_agents(&mut app);
    let (a, b) = window_of_two(&mut app);
    app.show(a.id, None);
    app.sync_window();
    // The daemon's layout says pane 2 has focus (another TUI, or a split from the CLI):
    // this one follows, and so has nothing to send back.
    let mut theirs = a.layout.clone().unwrap();
    // Something else changed too, so it is news: the shares.
    if let ptyro_core::window::PaneTree::Split { share, .. } = &mut theirs.root {
        *share = 600;
    }
    theirs.focus = 2;
    for s in app.sessions.iter_mut().filter(|s| s.slot == Some(3)) {
        s.layout = Some(theirs.clone());
    }
    while app.rx.try_recv().is_ok() {}
    app.sync_window();
    assert_eq!(app.focused_session(), Some(b.id));
    app.sync_window();
    assert!(asked(&mut app).is_empty(), "no layout sent back");
}

#[test]
fn bang_with_no_worktree_around_starts_a_shell_in_shells() {
    let mut app = app();
    let (agent, _) = with_agents(&mut app);
    // In a worktree's agent, `!` is a shell in that worktree.
    app.show(agent, None);
    while app.rx.try_recv().is_ok() {}
    app.run(&Command { action: "shell.new", arg: None });
    let spec = spawn_asked(&mut app).expect("spawn");
    assert!(!spec.loose && spec.worktree.as_deref() == Some("p1-root"), "{spec:?}");
    // In a shell of SHELLS (no worktree around): another one there, not the first project's.
    let one = loose("dl", 1);
    app.sessions.push(one.clone());
    app.show(one.id, None);
    app.run(&Command { action: "shell.new", arg: None });
    let spec = spawn_asked(&mut app).expect("spawn");
    assert!(spec.loose && spec.worktree.is_none(), "{spec:?}");
}

#[test]
fn a_shell_s_pane_header_is_the_strip_of_its_workspace_s_shells() {
    let mut app = app();
    with_project(&mut app);
    let (one, two) = (loose("dl", 1), loose("htop", 2));
    app.sessions.extend([one.clone(), two.clone()]);
    app.show(two.id, None);
    let shown = screen(&app);
    let header = shown.lines().find(|l| l.contains("SHELLS ")).unwrap_or_default();
    assert!(header.contains("[2 "), "the shown one in brackets: {shown}");
    assert!(header.contains("1 "), "{header}");
}

#[test]
fn a_click_on_the_strip_shows_that_shell_and_plus_starts_one() {
    use crossterm::event::{MouseButton, MouseEventKind as K};
    let mut app = app();
    with_project(&mut app);
    let (one, two) = (loose("dl", 1), loose("htop", 2));
    app.sessions.extend([one.clone(), two.clone()]);
    app.show(two.id, None);
    let shown = screen(&app);
    let (y, line) =
        shown.lines().enumerate().find(|(_, l)| l.contains("SHELLS ")).expect("the strip");
    // The column of `1 ` in the strip (after `SHELLS `), counted in cells.
    let at = |needle: &str| {
        let byte = line.find(needle).unwrap();
        line[..byte].chars().count() as u16
    };
    let x1 = at("SHELLS ") + "SHELLS ".len() as u16;
    app.on_mouse(&mouse(K::Down(MouseButton::Left), x1, y as u16));
    assert_eq!(app.focused_session(), Some(one.id), "shell 1 is shown");
    // Its `＋` asks for a new shell in the same workspace.
    let shown = screen(&app);
    let line = shown.lines().nth(y).unwrap();
    let plus = line[..line.find('＋').unwrap()].chars().count() as u16;
    while app.rx.try_recv().is_ok() {}
    app.on_mouse(&mouse(K::Down(MouseButton::Left), plus, y as u16));
    let spec = spawn_asked(&mut app).expect("a new shell");
    assert!(spec.loose && spec.workspace.as_deref() == Some("main"), "{spec:?}");
}

#[test]
fn a_key_with_alt_proves_alt_reaches_and_the_finding_goes() {
    let mut app = app();
    app.health.findings.push(crate::health::Finding {
        problem: false,
        what: crate::shells::ALT_FINDING.into(),
        text: "Option-digit types ¡™£ here".into(),
        fix: None,
    });
    assert!(!app.alt_seen);
    // Alt-b (Option-Left in Terminal.app, with or without Option as Meta) proves nothing.
    app.learn_alt(KeyEvent::new(KeyCode::Char { c: 'b' }, Mods(Mods::ALT)));
    assert!(!app.alt_seen && app.health.findings.len() == 1);
    app.learn_alt(KeyEvent::new(KeyCode::Char { c: '3' }, Mods(Mods::ALT)));
    assert!(app.alt_seen && app.alt_digits_reach());
    assert!(app.health.findings.is_empty(), "it works after all: no finding");
}

#[test]
fn forgetting_a_project_with_running_sessions_offers_to_let_them_go() {
    let mut app = app();
    app.projects = vec![project("p1", "app")];
    app.context_hint = Some("p1".into());
    app.run(&Command { action: "project.remove", arg: None });
    let Some(Overlay::Confirm { text, .. }) = &app.overlay else { panic!("asks first") };
    assert!(text.contains(ptyro_core::removal::PROJECT), "says what goes: {text}");
    app.overlay_key(KeyEvent::char('y'));
    let Ok(AppMsg::Reply(Pending::Forget(id), _)) = app.rx.try_recv() else {
        panic!("the project was asked to go")
    };
    // The daemon refuses: sessions run in it. Its way through is the same button as every
    // refusal's (SPEC §6.6), the web's and the CLI's offer too.
    let e = ptyro_core::Error::conflict("app has running sessions (a).")
        .with_fix(ptyro_core::error::Again::Release, "Let them go");
    let req = Request::ProjectRemove { addr: id.clone(), release: false };
    let retry = req.with_fix(&ptyro_core::error::Again::Release).expect("it can say that");
    app.on_reply(AppMsg::Refused(Pending::Forget(id), e, Box::new(retry)));
    let t = app.toast.as_ref().unwrap();
    let Some(Offer { label, then: Then::Send(req, _) }) = &t.offer else { panic!("no button") };
    assert_eq!(label, "let them go");
    assert!(matches!(&**req, Request::ProjectRemove { addr, release: true } if addr == "p1"));
}

#[test]
fn removing_a_workspace_says_what_the_daemon_does() {
    let mut app = app();
    app.workspace = "side".into();
    app.run(&Command { action: "workspace.remove", arg: None });
    let Some(Overlay::Confirm { text, .. }) = &app.overlay else { panic!("asks first") };
    assert!(text.contains(ptyro_core::removal::WORKSPACE), "{text}");
}
