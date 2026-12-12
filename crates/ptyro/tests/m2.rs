//! M2 end-to-end tests: selectors, restart, scrollback, views, history, config reload, and the
//! multi-session TUI itself, driven inside ptyro's own headless emulator.

use std::time::{Duration, Instant};

use ptyro_core::ErrorCode;
use ptyro_core::TermSize;
use ptyro_core::session::{ProcessState, SessionInfo, SpawnSpec};
use ptyro_protocol::{ClientMsg, DomainEvent, Reply, Request, ServerMsg};
use ptyro_testkit::TempDaemon;
use ptyro_testkit::headless::{Report, Script};

const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
const WAIT: Duration = Duration::from_secs(10);

async fn spawn(c: &ptyro_client::Client, name: &str, argv: &[&str]) -> SessionInfo {
    let spec = SpawnSpec {
        argv: argv.iter().map(|s| (*s).to_owned()).collect(),
        cwd: std::env::temp_dir(),
        name: Some(name.into()),
        size: Some(TermSize::new(80, 12)),
        ..SpawnSpec::default()
    };
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

async fn resolve(c: &ptyro_client::Client, sel: &str) -> Vec<String> {
    match c.request(Request::Resolve { addr: sel.into() }).await.expect("resolve") {
        Reply::Sessions { sessions } => sessions.into_iter().map(|s| s.name).collect(),
        other => panic!("{other:?}"),
    }
}

async fn wait_state(
    c: &ptyro_client::Client,
    name: &str,
    pred: impl Fn(&ProcessState) -> bool,
) -> SessionInfo {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Ok(Reply::Session { info }) = c.request(Request::Get { addr: name.into() }).await
            && pred(&info.state)
        {
            return info;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {name}");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

#[tokio::test]
async fn selectors_expand_to_the_right_sessions() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "build-web", &["sh", "-c", "sleep 30"]).await;
    spawn(&c, "build-api", &["sh", "-c", "sleep 30"]).await;
    let done = spawn(&c, "notes", &["true"]).await;
    wait_state(&c, "notes", |s| !s.is_live()).await;
    assert_eq!(resolve(&c, "@all").await, ["build-web", "build-api", "notes"]);
    assert_eq!(resolve(&c, "@live").await, ["build-web", "build-api"]);
    assert_eq!(resolve(&c, "@exited").await, ["notes"]);
    assert_eq!(resolve(&c, "build-*").await, ["build-web", "build-api"]);
    assert_eq!(resolve(&c, "Build-*").await, ["build-web", "build-api"], "globs ignore case");
    assert_eq!(
        resolve(&c, "notes,build-a?i").await,
        ["build-api", "notes"],
        "list order, not argument order"
    );
    assert_eq!(resolve(&c, "@working").await, Vec::<String>::new());
    let err = c.request(Request::Resolve { addr: "@nonsense".into() }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::Invalid);
    // @focused follows what a TUI reports.
    c.send(ClientMsg::Focus { session: done.id, terminal_focused: true }).unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(resolve(&c, "@focused").await, ["notes"]);
    let err = c.request(Request::Get { addr: "build-*".into() }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::Ambiguous, "single-target requests refuse ambiguous selectors");
}

#[cfg(unix)] // the suspend test's, which is Unix's
fn ctrl_z(session: &SessionInfo) -> ClientMsg {
    use ptyro_core::input::{InputEvent, KeyCode, KeyEvent, Mods};
    let key = KeyEvent::new(KeyCode::Char { c: 'z' }, Mods(Mods::CTRL));
    ClientMsg::Input { session: session.id, event: InputEvent::Key { key } }
}

// Unix: SIGTSTP and SIGCONT are Unix job control; Windows has none.
#[cfg(unix)]
#[tokio::test]
async fn ctrl_z_suspending_the_session_itself_is_resumed() {
    let d = TempDaemon::start(BIN).unwrap();
    let mut c = d.client().await.unwrap();
    let mut pushes = c.pushes();
    c.send(ClientMsg::WatchEvents).unwrap();
    // Claude's Ctrl-Z: leave raw mode, SIGTSTP itself (dropped: the session's process group is
    // orphaned), wait for SIGCONT. `sh` leads the session just like Claude would.
    let agent = spawn(
        &c,
        "agent",
        &[
            "sh",
            "-c",
            "stty raw -echo; echo ready; dd bs=1 count=1 >/dev/null 2>&1; stty sane; \
             trap 'echo resumed; sleep 30' CONT; kill -TSTP $$; while :; do sleep 0.1; done",
        ],
    )
    .await;
    // Ctrl-Z as undo: the program stays in raw mode, so it isn't suspending.
    let editor = spawn(
        &c,
        "editor",
        &[
            "sh",
            "-c",
            "stty raw -echo; trap 'echo continued' CONT; echo ready; while :; do sleep 0.1; done",
        ],
    )
    .await;
    d.wait_for_text(&c, "agent", "ready", WAIT).await.unwrap();
    d.wait_for_text(&c, "editor", "ready", WAIT).await.unwrap();
    c.send(ctrl_z(&agent)).unwrap();
    c.send(ctrl_z(&editor)).unwrap();
    d.wait_for_text(&c, "agent", "resumed", WAIT).await.unwrap();
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut resumed = Vec::new();
    while Instant::now() < deadline {
        if let Ok(Some(ServerMsg::Event { event: DomainEvent::SessionResumed { session } })) =
            tokio::time::timeout(Duration::from_millis(100), pushes.recv()).await
        {
            resumed.push(session);
        }
    }
    assert_eq!(resumed, [agent.id], "only the suspended session, once");
    let screen = d.wait_for_text(&c, "editor", "ready", WAIT).await.unwrap();
    assert!(!screen.contains("continued"), "{screen}");
}

#[tokio::test]
async fn restart_runs_the_command_again_in_place() {
    let d = TempDaemon::start(BIN).unwrap();
    let mut c = d.client().await.unwrap();
    let mut pushes = c.pushes();
    c.send(ClientMsg::WatchEvents).unwrap();
    // Alive a moment, so each reply still carries its process's pid.
    let first = spawn(&c, "job", &["sh", "-c", "echo run-$$; sleep 0.5; exit 3"]).await;
    let exited = wait_state(&c, "job", |s| !s.is_live()).await;
    assert_eq!(exited.state, ProcessState::Exited { code: Some(3), signal: None });
    let err = c.request(Request::Restart { addr: "nope".into() }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::NotFound);
    let again = match c.request(Request::Restart { addr: "job".into() }).await.unwrap() {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    };
    assert_eq!(again.id, first.id, "same session");
    assert!(first.pid.is_some() && again.pid.is_some(), "{first:?} {again:?}");
    assert_ne!(again.pid, first.pid, "new process");
    let deadline = Instant::now() + WAIT;
    let mut saw_restarted = false;
    while Instant::now() < deadline && !saw_restarted {
        if let Ok(Some(ServerMsg::Event { event: DomainEvent::SessionRestarted { info } })) =
            tokio::time::timeout(Duration::from_millis(200), pushes.recv()).await
        {
            saw_restarted = info.id == first.id;
        }
    }
    assert!(saw_restarted);
    // Restarting a live session is refused.
    let live = spawn(&c, "live", &["sh", "-c", "sleep 30"]).await;
    let err = c.request(Request::Restart { addr: live.name }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::Conflict);
}

#[tokio::test]
async fn scrollback_documents_carry_history_and_prompt_marks() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let script = r"for i in $(seq 1 300); do echo line $i; done; printf '\033]133;A\007$ \033]133;B\007ls\n'; echo out; sleep 30";
    spawn(&c, "scroll", &["sh", "-c", script]).await;
    d.wait_for_text(&c, "scroll", "out", WAIT).await.unwrap();
    let doc = match c
        .request(Request::ReadScrollback {
            addr: "scroll".into(),
            lines: None,
            view: Default::default(),
        })
        .await
        .unwrap()
    {
        Reply::Scrollback { doc } => doc,
        other => panic!("{other:?}"),
    };
    let rows = ptyro_core::cache::doc_rows(&doc);
    let text = ptyro_core::cache::plain_text(&rows);
    assert!(doc.history >= 290, "history {}", doc.history);
    assert!(text.starts_with("line 1\n"), "{}", &text[..40]);
    assert!(text.contains("line 300\n$ ls\nout"));
    let prompt_rows: Vec<usize> =
        doc.rows.iter().enumerate().filter(|(_, r)| r.prompt).map(|(i, _)| i).collect();
    assert_eq!(prompt_rows.len(), 1);
    assert!(
        ptyro_core::cache::plain_text(&rows[prompt_rows[0]..=prompt_rows[0]]).starts_with("$ ls")
    );
    let tail = match c
        .request(Request::ReadScrollback {
            addr: "scroll".into(),
            lines: Some(5),
            view: Default::default(),
        })
        .await
        .unwrap()
    {
        Reply::Scrollback { doc } => doc,
        other => panic!("{other:?}"),
    };
    assert_eq!(tail.history, 5);
}

#[tokio::test]
async fn views_and_history_survive_a_daemon_restart() {
    let mut d = TempDaemon::start(BIN).unwrap();
    {
        let c = d.client().await.unwrap();
        spawn(&c, "before", &["sh", "-c", "sleep 30"]).await;
        let view = serde_json::json!({"v": 1, "anything": [1, 2, 3]});
        c.request(Request::SaveView { name: "main".into(), view: view.clone() }).await.unwrap();
        match c.request(Request::LoadView { name: "main".into() }).await.unwrap() {
            Reply::View { view: Some(v) } => assert_eq!(v, view),
            other => panic!("{other:?}"),
        }
    }
    d.restart().unwrap();
    let c = d.client().await.unwrap();
    match c.request(Request::LoadView { name: "main".into() }).await.unwrap() {
        Reply::View { view: Some(v) } => assert_eq!(v["anything"], serde_json::json!([1, 2, 3])),
        other => panic!("{other:?}"),
    }
    match c.request(Request::LoadView { name: "other".into() }).await.unwrap() {
        Reply::View { view: None } => {}
        other => panic!("{other:?}"),
    }
    let entries = match c.request(Request::History { limit: None }).await.unwrap() {
        Reply::History { entries } => entries,
        other => panic!("{other:?}"),
    };
    let old = entries.iter().find(|e| e.name == "before").expect("history keeps earlier sessions");
    assert!(!old.current);
    assert!(old.ended_ms.is_some());
    assert!(!old.state.is_live());
}

async fn next_reload(
    pushes: &mut tokio::sync::mpsc::UnboundedReceiver<ServerMsg>,
) -> Option<String> {
    let deadline = Instant::now() + WAIT;
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match tokio::time::timeout(left, pushes.recv()).await {
            Ok(Some(ServerMsg::Event { event: DomainEvent::ConfigReloaded { error } })) => {
                return error;
            }
            Ok(Some(_)) => {}
            _ => panic!("no ConfigReloaded event"),
        }
    }
}

#[tokio::test]
async fn the_daemon_reloads_config_and_reports_errors() {
    let d = TempDaemon::start(BIN).unwrap();
    let mut c = d.client().await.unwrap();
    let mut pushes = c.pushes();
    c.send(ClientMsg::WatchEvents).unwrap();
    d.write_config("[daemon]\nscrollback_lines = 50\n").unwrap();
    assert_eq!(next_reload(&mut pushes).await, None);
    // New sessions use the new scrollback size.
    spawn(&c, "short", &["sh", "-c", "seq 1 200; sleep 30"]).await;
    d.wait_for_text(&c, "short", "200", WAIT).await.unwrap();
    match c
        .request(Request::ReadScrollback {
            addr: "short".into(),
            lines: None,
            view: Default::default(),
        })
        .await
        .unwrap()
    {
        Reply::Scrollback { doc } => assert!(doc.history <= 50, "history {}", doc.history),
        other => panic!("{other:?}"),
    }
    d.write_config("[ui]\nsidebar_widht = 3\n").unwrap();
    let error = next_reload(&mut pushes).await.expect("an error");
    assert!(error.contains("sidebar_widht"), "{error}");
}

#[test]
fn cli_selectors_restart_scrollback_config_and_shell_init() {
    let d = TempDaemon::start(BIN).unwrap();
    let run = |args: &[&str]| d.cmd().args(args).output().unwrap();
    let ok = |args: &[&str]| {
        let o = run(args);
        assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    ok(&["new", "-d", "-n", "w1", "--", "sh", "-c", "seq 1 50; echo done; exit 4"]);
    ok(&["new", "-d", "-n", "w2", "--", "true"]);
    ok(&["new", "-d", "-n", "keep", "--", "sh", "-c", "sleep 30"]);
    std::thread::sleep(Duration::from_millis(500));
    let tail = ok(&["read", "w1", "--scrollback", "3"]);
    assert!(tail.contains("done"), "{tail}");
    ok(&["restart", "w1"]);
    std::thread::sleep(Duration::from_millis(300));
    // Over a selector each is tried: the ended ones go, the running one is refused and said,
    // and the exit code is that refusal's.
    let out = run(&["rm", "@all"]);
    assert_eq!(out.status.code(), Some(5), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stderr).contains("keep is still running"));
    let ls = ok(&["ls"]);
    assert!(ls.contains("keep") && !ls.contains("w2") && !ls.contains("w1"), "{ls}");
    assert_eq!(run(&["kill", "@nothing-matches-this"]).status.code(), Some(2));
    ok(&["rm", "--stop", "@live"]);
    assert!(!ok(&["ls"]).contains("keep"), "rm --stop forgot it");
    let all = ok(&["ls", "--all"]);
    assert!(all.contains("keep") && all.contains("w2"), "history lists removed sessions:\n{all}");

    assert!(ok(&["config", "path"]).trim().ends_with("config.toml"));
    assert!(ok(&["config", "check"]).contains("all defaults"));
    d.write_config("[ui]\nprefix = \"C-a\"\n[keys]\n\"y\" = \"pane.zoom\"\n[agents.claude]\nadapter = \"claude\"\n[recorder]\nenabled = true\n").unwrap();
    let check = ok(&["config", "check"]);
    assert!(!check.contains("[recorder] is accepted but not used"), "{check}");
    assert!(ok(&["config", "show"]).contains("prefix = \"C-a\""));
    d.write_config("[keys]\n\"y\" = \"no.such.action\"\n").unwrap();
    let bad = run(&["config", "check"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("no.such.action"));
    // A theme of your own (removed 2026-11-17): its table loads, and the theme it names is
    // refused with the fix, which `ptyro doctor` offers too.
    d.write_config("[ui]\ntheme = \"mine\"\n\n[themes.mine]\naccent = \"#ff0000\"\n").unwrap();
    let bad = run(&["config", "check"]);
    assert_eq!(bad.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("`ptyro config set ui.theme ptyro-dark`"),
        "{}",
        String::from_utf8_lossy(&bad.stderr)
    );
    let doc = String::from_utf8_lossy(&run(&["doctor", "--quick", "--json"]).stdout).into_owned();
    assert!(
        doc.contains("ui.theme is \\\"mine\\\"") && doc.contains("themes is no longer used"),
        "{doc}"
    );
    // `daemon start --serve` (removed 2026-11-17) says what to use instead.
    let old = run(&["daemon", "start", "--serve"]);
    assert_eq!(old.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&old.stderr).contains("`ptyro web on`"));

    for shell in ["bash", "zsh", "fish"] {
        let snippet = ok(&["shell-init", shell]);
        assert!(
            snippet.contains("133;A")
                && snippet.contains("]7;file://")
                && snippet.contains("PTYRO"),
            "{shell}"
        );
    }
}

/// The same three words as the TUI and the web (SPEC §7.3): `kill` is SIGKILL now and keeps the
/// session listed; `rm` refuses a running one and offers `--stop`; `rm --stop` stops and forgets.
#[test]
fn kill_is_immediate_and_keeps_the_session_and_rm_stop_forgets_one() {
    let d = TempDaemon::start(BIN).unwrap();
    let run = |args: &[&str]| d.cmd().args(args).output().unwrap();
    let ok = |args: &[&str]| {
        let o = run(args);
        assert!(o.status.success(), "{args:?}: {}", String::from_utf8_lossy(&o.stderr));
        String::from_utf8_lossy(&o.stdout).into_owned()
    };
    let state = |name: &str| -> Option<String> {
        let ls: serde_json::Value = serde_json::from_str(&ok(&["ls", "--json"])).unwrap();
        let s = ls.as_array()?.iter().find(|s| s["name"] == name)?;
        Some(s["state"]["t"].as_str().unwrap_or_default().to_owned())
    };
    let until_ended = |name: &str| {
        let t = Instant::now();
        while state(name).as_deref() == Some("running") && t.elapsed() < WAIT {
            std::thread::sleep(Duration::from_millis(50));
        }
        t.elapsed()
    };
    // Ignores HUP and TERM: the graceful sequence would take 5 s to reach KILL.
    ok(&[
        "new",
        "-d",
        "-n",
        "stubborn",
        "--",
        "sh",
        "-c",
        "trap '' HUP TERM; while :; do sleep 1; done",
    ]);
    ok(&["new", "-d", "-n", "plain", "--", "sh", "-c", "sleep 30"]);
    std::thread::sleep(Duration::from_millis(300));

    let t = Instant::now();
    let out = run(&["kill", "stubborn"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(String::from_utf8_lossy(&out.stderr).contains("killed stubborn"));
    let took = t.elapsed() + until_ended("stubborn");
    assert!(took < Duration::from_secs(2), "kill waited {took:?}: it should be SIGKILL at once");
    assert_eq!(state("stubborn").as_deref(), Some("exited"), "kill keeps it listed");
    // The old `--keep` still parses; killing an ended one says so and signals nothing.
    let out = run(&["kill", "stubborn", "--keep"]);
    assert!(out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("stubborn isn't running"));

    // rm refuses a running session, says why, and offers the CLI's way through.
    let out = run(&["rm", "plain"]);
    assert_eq!(out.status.code(), Some(5), "a conflict");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("plain is still running: stop it first"), "{err}");
    assert!(err.contains("(again with `--stop`: stop and remove)"), "{err}");
    assert!(!err.contains("kill"), "the daemon's words are stop and remove: {err}");
    assert_eq!(state("plain").as_deref(), Some("running"));
    // rm --stop: stopped, then forgotten, in one go.
    let out = run(&["rm", "--stop", "plain"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(state("plain"), None, "rm --stop forgets it");
    // And rm on an ended one just forgets it.
    ok(&["rm", "stubborn"]);
    assert_eq!(state("stubborn"), None);
}

// ── the TUI, inside the headless emulator ──────────────────────────────────

fn tui(d: &TempDaemon, args: &[&str]) -> Script {
    let mut argv = vec![BIN.to_owned()];
    argv.extend(args.iter().map(|a| (*a).to_owned()));
    let mut s = Script::new(argv).size(100, 20).timeout(6.0);
    for (k, v) in d.env() {
        s = s.env(&k, &v);
    }
    s
}

async fn run(s: Script) -> Report {
    ptyro_testkit::headless::run(s).await.expect("headless run")
}

/// The session `c` has that isn't one of `known`: what a split started.
async fn newcomer(c: &ptyro_client::Client, known: &[&str]) -> String {
    let deadline = Instant::now() + WAIT;
    loop {
        if let Reply::Sessions { sessions } = c.request(Request::List).await.expect("list")
            && let Some(s) = sessions.iter().find(|s| !known.contains(&s.name.as_str()))
        {
            return s.name.clone();
        }
        assert!(Instant::now() < deadline, "the split started nothing");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// UX3.1, UX3.8: a split asks what goes in the new pane, and ⏎ starts a clone of the pane's
/// session beside it (a command's clone is a shell in its directory); the layout comes back on
/// reattach.
#[tokio::test]
async fn tui_splits_and_restores_the_layout_on_reattach() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "agent", &[BIN, "fake-agent"]).await;
    let r = run(tui(&d, &["attach", "agent"])
        .send(1.5, "\\x11v")
        // The split's list: ⏎ takes its first choice, the clone.
        .send(2.0, "\\r")
        .snapshot(3.2)
        .send(3.6, "\\x11d")
        .timeout(5.0))
    .await;
    let clone = newcomer(&c, &["agent"]).await;
    let header = format!("{clone} · ");
    let split = r.at(3.2);
    assert!(
        split.contains("osc7501=yes") && split.contains(&header),
        "both panes visible:\n{split}"
    );
    // Ctrl-Space (NUL), the second default prefix, works like Ctrl-Q.
    let detach = "\\x00d";
    let r2 = run(tui(&d, &[]).snapshot(1.8).send(2.2, detach).timeout(4.0)).await;
    let restored = r2.at(1.8);
    assert!(
        restored.contains("osc7501=yes") && restored.contains(&header),
        "layout restored:\n{restored}"
    );
    assert_eq!(r2.exit, Some(0), "Ctrl-Space d detaches:\n{}", r2.screen);
}

// Unix: SIGTSTP and SIGCONT are Unix job control; Windows has none.
#[cfg(unix)]
#[tokio::test]
async fn tui_says_when_it_resumed_a_suspended_session() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(
        &c,
        "agent",
        &[
            "sh",
            "-c",
            "stty raw -echo; echo ready; dd bs=1 count=1 >/dev/null 2>&1; stty sane; \
             trap 'echo back; sleep 30' CONT; kill -TSTP $$; while :; do sleep 0.1; done",
        ],
    )
    .await;
    d.wait_for_text(&c, "agent", "ready", WAIT).await.unwrap();
    let r = run(tui(&d, &["attach", "agent"])
        .send(1.5, "\\x1a")
        .snapshot(2.5)
        .send(3.0, "\\x11d")
        .timeout(4.5))
    .await;
    let s = r.at(2.5);
    assert!(s.contains("resumed agent") && s.contains("back"), "{s}");
}

#[tokio::test]
async fn tui_closes_the_pane_of_a_removed_session() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "alpha", &["sh", "-c", "echo I-am-alpha; exec cat"]).await;
    let ui = tokio::spawn(run(tui(&d, &["attach", "alpha"])
        .send(1.4, "\\x11v")
        .send(1.8, "\\r")
        .snapshot(2.8)
        .snapshot(5.5)
        .send(6.0, "\\x11d")
        .timeout(7.0)));
    // The split's clone goes: its pane closes, and never shows another session (UX3.1).
    let clone = newcomer(&c, &["alpha"]).await;
    tokio::time::sleep(ptyro_testkit::headless::scaled(Duration::from_millis(1800))).await;
    c.request(Request::Kill { addr: clone.clone(), signal: Some(9) }).await.expect("kill");
    // A shell that dies is removed by the daemon itself (`[ui] shell_exit = "close"`).
    let deadline = Instant::now() + WAIT;
    while resolve(&c, "@all").await.contains(&clone) {
        assert!(Instant::now() < deadline, "{clone} was not removed");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    let r = ui.await.unwrap();
    let header = format!("{clone} · ");
    let split = r.at(2.8);
    assert!(split.contains("I-am-alpha") && split.contains(&header), "split:\n{split}");
    let after = r.at(5.5);
    assert!(
        after.contains("I-am-alpha") && !after.contains(&header) && !after.contains("(empty pane)"),
        "the removed session's pane closed:\n{after}"
    );
}

#[tokio::test]
async fn tui_copy_mode_searches_scrollback_and_yanks() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "build", &["sh", "-c", "for i in $(seq 1 200); do echo row $i; done; echo 'ERROR: disk full'; seq 1 30; exec cat"]).await;
    let r = run(tui(&d, &["attach", "build"])
        .send(1.4, "\\x11[")
        .send(1.9, "/error\\r")
        .snapshot(2.4)
        .send(2.6, "V")
        .send(2.8, "y")
        .snapshot(3.2)
        .send(3.4, "\\x11]")
        .snapshot(3.9)
        .send(4.2, "\\x11d"))
    .await;
    let found = r.at(2.4);
    assert!(found.contains("COPY") && found.contains("1/1"), "search found the match:\n{found}");
    assert!(found.contains("ERROR: disk full"));
    assert!(r.at(3.2).contains("copied 16 characters"), "{}", r.at(3.2));
    // The original line has scrolled off; C-q ] pasted the yank at `cat`'s cursor.
    assert!(!r.at(3.2).lines().take(18).any(|l| l.contains("ERROR")) || r.at(3.2).contains("30"));
    let last = r.at(3.9).lines().rev().find(|l| l.contains('│')).unwrap_or_default().to_owned();
    assert!(last.contains("ERROR: disk full"), "pasted:\n{}", r.at(3.9));
}

#[tokio::test]
async fn tui_palette_finder_sidebar_and_restart() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "alpha", &["sh", "-c", "echo I-am-alpha; exec cat"]).await;
    // Exits the first time; after a restart (same session id) it stays up.
    let beta = r#"m=/tmp/ptyro-test-$PTYRO_SESSION_ID; echo I-am-beta; if [ -e $m ]; then rm $m; exec cat; fi; touch $m; exit 5"#;
    spawn(&c, "beta", &["sh", "-c", beta]).await;
    let r = run(tui(&d, &["attach", "alpha"])
        .send(1.4, "\\x11/")
        .send(1.8, "bet")
        .send(2.1, "\\r")
        .snapshot(2.6)
        .send(2.9, "\\r")
        .snapshot(3.6)
        .send(3.9, "\\x11\\t")
        .send(4.2, "k")
        .send(4.4, "\\r")
        .snapshot(4.9)
        .send(5.2, "\\x11:")
        .send(5.5, "pane.split_down")
        .send(5.8, "\\r")
        .snapshot(6.9)
        .send(7.1, "\\x11d")
        .timeout(8.5))
    .await;
    let exited = r.at(2.6);
    assert!(
        exited.contains("I-am-beta") && exited.contains("exited 5") && exited.contains("restart"),
        "{exited}"
    );
    assert!(
        r.at(3.6).contains("I-am-beta") && !r.at(3.6).contains("exited 5"),
        "Enter restarted beta:\n{}",
        r.at(3.6)
    );
    assert!(r.at(4.9).contains("I-am-alpha"), "sidebar Enter showed alpha:\n{}", r.at(4.9));
    let split = r.at(6.9);
    assert!(
        split.contains("──") && split.contains("I-am-alpha") && split.matches(" · ").count() >= 2,
        "palette ran a split (stacked, a clone below):\n{split}"
    );
}

#[tokio::test]
async fn tui_view_only_and_custom_prefix() {
    let d = TempDaemon::start(BIN).unwrap();
    d.write_config("[ui]\nprefix = \"C-a\"\n").unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "agent", &[BIN, "fake-agent"]).await;
    let r = run(tui(&d, &["attach", "--view-only", "agent"])
        .send(1.5, "hello\\r")
        .snapshot(2.2)
        .send(2.4, "\\x01?")
        .snapshot(3.0)
        .send(3.2, "\\e\\x01d")
        .timeout(5.0))
    .await;
    assert!(r.at(2.2).contains("VIEW ONLY"));
    assert!(!r.at(2.2).contains("you said"), "view-only input must not reach the session");
    assert!(r.at(3.0).contains("C-a d"), "help shows the configured prefix:\n{}", r.at(3.0));
    let screen = match c
        .request(Request::ReadScreen { addr: "agent".into(), format: Default::default() })
        .await
        .unwrap()
    {
        Reply::Screen { text } => text,
        other => panic!("{other:?}"),
    };
    assert!(!screen.contains("you said"));
}

/// `[ui] shell_exit`: a shell that exits disappears by default; `keep` leaves it as exited.
/// Agents are never removed (their exit is news).
#[tokio::test]
async fn a_shell_that_exits_is_removed_unless_shell_exit_is_keep() {
    let d = TempDaemon::start_with_env(BIN, &[("SHELL", "/bin/sh")]).unwrap();
    let c = d.client().await.unwrap();
    let shell = || SpawnSpec { cwd: std::env::temp_dir(), ..SpawnSpec::default() };
    let mut started = Vec::new();
    for _ in 0..2 {
        match c.request(Request::Spawn { spec: shell() }).await.expect("spawn") {
            Reply::Session { info } => {
                assert_eq!(info.kind, ptyro_core::session::SessionKind::Shell);
                started.push(info.name);
            }
            other => panic!("{other:?}"),
        }
    }
    let kill = |name: String| {
        let c = &c;
        async move {
            c.request(Request::Kill { addr: name, signal: Some(9) }).await.expect("kill");
        }
    };
    kill(started[0].clone()).await;
    let deadline = Instant::now() + WAIT;
    while resolve(&c, "@all").await.contains(&started[0]) {
        assert!(Instant::now() < deadline, "{} was not removed", started[0]);
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    d.write_config("[ui]\nshell_exit = \"keep\"\n").unwrap();
    tokio::time::sleep(Duration::from_millis(800)).await;
    kill(started[1].clone()).await;
    wait_state(&c, &started[1], |s| !s.is_live()).await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(resolve(&c, "@exited").await.contains(&started[1]), "kept as exited");
}

/// A command line as typed (the TUI's and the web's "run a command", WIN4) runs through the
/// daemon's own shell, not one the client names: pipes and `$((…))` work, it is a command
/// session, and its exit code is the line's.
#[tokio::test]
async fn a_command_line_runs_through_the_daemons_shell() {
    let d = TempDaemon::start_with_env(BIN, &[("SHELL", "/bin/sh")]).unwrap();
    let c = d.client().await.unwrap();
    // The daemon's shell: sh on Unix, PowerShell on Windows (which ignores `SHELL`).
    let line = if cfg!(windows) {
        "if ((Write-Output 'a b c' | Measure-Object -Word).Words -eq 3) { exit (6 * 7) }"
    } else {
        "printf 'a b c' | wc -w >/dev/null && exit $((6 * 7))"
    };
    let spec = SpawnSpec {
        command: Some(format!("  {line} ")),
        cwd: std::env::temp_dir(),
        name: Some("typed".into()),
        ..SpawnSpec::default()
    };
    let info = match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    };
    assert_eq!(info.kind, ptyro_core::session::SessionKind::Command);
    if cfg!(windows) {
        assert_eq!(info.argv, ptyro_core::shell::command_shell(line));
    } else {
        assert_eq!(info.argv, ["/bin/sh", "-c", line]);
    }
    let ended = wait_state(&c, "typed", |s| !s.is_live()).await;
    assert_eq!(ended.state, ProcessState::Exited { code: Some(42), signal: None });
    // Nothing but spaces is no command: a shell.
    let blank = SpawnSpec {
        command: Some("   ".into()),
        cwd: std::env::temp_dir(),
        ..SpawnSpec::default()
    };
    match c.request(Request::Spawn { spec: blank }).await.expect("spawn") {
        Reply::Session { info } => {
            assert_eq!(info.kind, ptyro_core::session::SessionKind::Shell);
        }
        other => panic!("{other:?}"),
    }
}

/// The TUI's "run a command" sends the line, and the daemon picks the shell (WIN4): a client
/// whose own `$SHELL` doesn't exist on the daemon's computer (a Windows client of WSL) still
/// gets the line run.
#[tokio::test]
async fn tui_runs_a_typed_command_through_the_daemons_shell() {
    let d = TempDaemon::start_with_env(BIN, &[("SHELL", "/bin/sh")]).unwrap();
    let c = d.client().await.unwrap();
    spawn(&c, "home", &["sh", "-c", "exec cat"]).await;
    let line = if cfg!(windows) {
        "Write-Output ('tui-' + 6 * 7); Start-Sleep 30"
    } else {
        "echo tui-$((6 * 7)); exec cat"
    };
    let r = run(tui(&d, &["attach", "home"])
        .env("SHELL", "/nonexistent/the-clients-shell")
        .send(1.4, "\\x11:")
        .send(1.8, "session.command")
        .send(2.1, "\\r")
        .send(2.5, line)
        .send(2.9, "\\r")
        .snapshot(4.0)
        .send(4.3, "\\x11d")
        .timeout(5.5))
    .await;
    let ran = newcomer(&c, &["home"]).await;
    let info = match c.request(Request::List).await.expect("list") {
        Reply::Sessions { sessions } => sessions.into_iter().find(|s| s.name == ran).unwrap(),
        other => panic!("{other:?}"),
    };
    if cfg!(windows) {
        assert_eq!(info.argv, ptyro_core::shell::command_shell(line), "{}", r.at(4.0));
    } else {
        assert_eq!(info.argv, ["/bin/sh", "-c", line], "{}", r.at(4.0));
    }
    assert_eq!(info.kind, ptyro_core::session::SessionKind::Command);
    assert!(r.at(4.0).contains("tui-42"), "{}", r.at(4.0));
}
