//! End-to-end tests (ROADMAP M1.17): a real daemon in a temporary home, real PTYs, the built-in
//! fake agent. No network, no real agents.

use std::time::{Duration, Instant};

use ptyro_client::Client;
use ptyro_core::cache::ScreenCache;
use ptyro_core::error::Again;
use ptyro_core::input::{InputEvent, KeyCode, KeyEvent, Mods};
use ptyro_core::session::{ProcessState, SessionInfo, SpawnSpec};
use ptyro_core::{ErrorCode, TermSize};
use ptyro_protocol::{ClientMsg, Reply, Request, ScreenFormat, ServerMsg};
use ptyro_testkit::TempDaemon;
use tokio::sync::mpsc::UnboundedReceiver;

const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
const WAIT: Duration = Duration::from_secs(10);

fn fake_agent() -> Vec<String> {
    vec![BIN.into(), "fake-agent".into()]
}

async fn spawn(c: &Client, argv: Vec<String>, size: TermSize) -> SessionInfo {
    let spec =
        SpawnSpec { argv, cwd: std::env::temp_dir(), size: Some(size), ..SpawnSpec::default() };
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

async fn get(c: &Client, addr: &str) -> SessionInfo {
    match c.request(Request::Get { addr: addr.into() }).await.expect("get") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

async fn screen(c: &Client, addr: &str) -> String {
    match c
        .request(Request::ReadScreen { addr: addr.into(), format: ScreenFormat::Plain })
        .await
        .expect("read")
    {
        Reply::Screen { text } => text,
        other => panic!("{other:?}"),
    }
}

/// A subscribed viewer that applies frames to its own cache, like the TUI does.
struct Viewer {
    client: Client,
    pushes: UnboundedReceiver<ServerMsg>,
    cache: ScreenCache,
    keyframes: usize,
}

impl Viewer {
    async fn attach(d: &TempDaemon, info: &SessionInfo, size: TermSize, control: bool) -> Self {
        let mut client = d.client().await.expect("connect");
        let pushes = client.pushes();
        client.send(ClientMsg::Subscribe { session: info.id, size: Some(size), control }).unwrap();
        Self { client, pushes, cache: ScreenCache::new(info.size), keyframes: 0 }
    }

    /// Apply frames (acking each) until `pred` holds for the cache.
    async fn until(&mut self, what: &str, pred: impl Fn(&ScreenCache) -> bool) {
        let deadline = Instant::now() + WAIT;
        while !pred(&self.cache) {
            let left = deadline.saturating_duration_since(Instant::now());
            match tokio::time::timeout(left, self.pushes.recv()).await {
                Ok(Some(ServerMsg::Screen { frame })) => {
                    if frame.keyframe {
                        self.keyframes += 1;
                    }
                    self.cache.apply(frame.keyframe, frame.seq, &frame.delta);
                    self.client
                        .send(ClientMsg::Ack { session: frame.session, seq: frame.seq })
                        .unwrap();
                }
                Ok(Some(_)) => {}
                _ => panic!(
                    "timed out waiting for {what}; viewer screen:\n{}",
                    self.cache.plain_text()
                ),
            }
        }
    }

    fn type_text(&self, session: &SessionInfo, text: &str) {
        for c in text.chars() {
            let code = if c == '\r' { KeyCode::Enter } else { KeyCode::Char { c } };
            let key = KeyEvent::new(code, Mods::NONE);
            self.client
                .send(ClientMsg::Input { session: session.id, event: InputEvent::Key { key } })
                .unwrap();
        }
    }
}

#[tokio::test]
async fn detach_and_reattach_restores_the_exact_screen() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let info = spawn(&c, fake_agent(), TermSize::new(70, 16)).await;

    let mut a = Viewer::attach(&d, &info, TermSize::new(70, 16), true).await;
    a.until("prompt", |s| s.plain_text().contains("\n>\n")).await;
    a.type_text(&info, "hello from a\r");
    // The echo, then the next prompt: the screen is settled before we detach.
    a.until("echo", |s| s.plain_text().contains("you said: hello from a\n>\n")).await;
    let before = a.cache.plain_text();
    drop(a); // detach

    tokio::time::sleep(Duration::from_millis(200)).await;
    let alive = get(&c, &info.name).await;
    assert_eq!(alive.state, ProcessState::Running, "session must survive the client");
    assert_eq!(alive.viewers, 0);

    let mut b = Viewer::attach(&d, &info, TermSize::new(70, 16), false).await;
    b.until("keyframe", |s| s.seq > 0).await;
    assert_eq!(b.keyframes, 1);
    assert_eq!(b.cache.plain_text(), before, "reattached screen differs");
    assert_eq!(screen(&c, &info.name).await, before);
}

#[tokio::test]
async fn query_responder_and_program_status_work_end_to_end() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let info = spawn(&c, fake_agent(), TermSize::new(80, 12)).await;
    let text = d.wait_for_text(&c, &info.name, "\n>\n", WAIT).await.unwrap();
    assert!(text.contains("osc7501=yes"), "fake agent did not see our OSC 7501 reply:\n{text}");
    c.request(Request::SendText {
        addr: info.name.clone(),
        text: "ask Proceed?".into(),
        enter: true,
        wait_ready_ms: None,
        once: None,
    })
    .await
    .unwrap();
    d.wait_for_text(&c, &info.name, "[y/n]", WAIT).await.unwrap();
    let deadline = Instant::now() + WAIT;
    loop {
        let s = get(&c, &info.name).await;
        if let Some(p) = &s.program_status
            && p.state == "blocked"
        {
            assert_eq!(p.kind.as_deref(), Some("question"));
            assert_eq!(p.app.as_deref(), Some("fake-agent"));
            break;
        }
        assert!(Instant::now() < deadline, "no blocked status: {:?}", s.program_status);
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
}

#[tokio::test]
async fn child_environment_follows_the_policy() {
    let d = TempDaemon::start_with_env(
        BIN,
        &[
            ("TMUX", "/tmp/tmux-1/default,1,0"),
            ("CLAUDE_CODE_MESSAGING_TOKEN", "secret"),
            ("PTYRO_KEEP", "kept"),
        ],
    )
    .unwrap();
    let c = d.client().await.unwrap();
    let argv = ["sh", "-c", "echo T=$TERM X=${TMUX:-none} C=${CLAUDE_CODE_MESSAGING_TOKEN:-none} K=$PTYRO_KEEP S=${PTYRO_SESSION_ID:+set} P=$TERM_PROGRAM; sleep 5"]
        .map(String::from)
        .to_vec();
    let info = spawn(&c, argv, TermSize::new(100, 5)).await;
    let text = d.wait_for_text(&c, &info.name, "P=", WAIT).await.unwrap();
    assert!(text.contains("T=xterm-256color X=none C=none K=kept S=set P=ptyro"), "{text}");
}

#[tokio::test]
async fn children_get_default_sigpipe_and_exit_status_is_recorded() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    // With SIGPIPE ignored (Rust's default for itself), `yes` would spin forever.
    let argv = ["sh", "-c", "yes | head -n 1; echo piped; exit 7"].map(String::from).to_vec();
    let info = spawn(&c, argv, TermSize::new(40, 5)).await;
    let deadline = Instant::now() + WAIT;
    loop {
        let s = get(&c, &info.name).await;
        if let ProcessState::Exited { code, .. } = s.state {
            assert_eq!(code, Some(7));
            break;
        }
        assert!(Instant::now() < deadline, "child never exited (SIGPIPE inherited as ignored?)");
        tokio::time::sleep(Duration::from_millis(30)).await;
    }
    assert!(screen(&c, &info.name).await.contains("piped"));
}

#[tokio::test]
async fn a_client_that_never_acks_does_not_stall_the_session() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let argv = [
        "sh",
        "-c",
        "i=0; while [ $i -lt 20000 ]; do echo line $i; i=$((i+1)); done; echo finished",
    ]
    .map(String::from)
    .to_vec();
    let info = spawn(&c, argv, TermSize::new(40, 10)).await;
    // Subscribe and never read or ack anything.
    let mut lazy = d.client().await.unwrap();
    let _unread = lazy.pushes();
    lazy.send(ClientMsg::Subscribe { session: info.id, size: None, control: false }).unwrap();
    d.wait_for_text(&c, &info.name, "finished", Duration::from_secs(20)).await.unwrap();
}

#[tokio::test]
async fn the_controlling_client_decides_the_size() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let info = spawn(&c, fake_agent(), TermSize::new(80, 20)).await;
    let mut a = Viewer::attach(&d, &info, TermSize::new(90, 21), true).await;
    a.until("a's size", |s| s.size == TermSize::new(90, 21)).await;
    let mut b = Viewer::attach(&d, &info, TermSize::new(120, 30), true).await;
    b.until("b's size", |s| s.size == TermSize::new(120, 30)).await;
    assert_eq!(get(&c, &info.name).await.size, TermSize::new(120, 30));
    // Typing makes a the controller again, and its size wins.
    a.type_text(&info, "size\r");
    a.until("a's size again", |s| {
        s.size == TermSize::new(90, 21) && s.plain_text().contains("size 90x21")
    })
    .await;
}

#[tokio::test]
async fn kill_rename_remove_and_addressing() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let info = spawn(&c, fake_agent(), TermSize::new(60, 10)).await;
    assert_eq!(get(&c, "@last").await.id, info.id);
    assert_eq!(get(&c, &info.handle).await.id, info.id);
    assert_eq!(get(&c, &format!("s:{}", info.handle)).await.id, info.id);
    c.request(Request::Rename { addr: info.name.clone(), name: "renamed".into() }).await.unwrap();
    let err = c.request(Request::Remove { addr: "renamed".into(), stop: false }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::Conflict, "live sessions can't be removed");
    // The way through, for every client to offer (SPEC §6.6): the same request with `stop`.
    let fix = err.fix.expect("a way through");
    assert_eq!((fix.again, fix.label.as_str()), (Again::Stop, "Stop and remove"));
    // A restart has no such way: stopping first is another request.
    let err = c.request(Request::Restart { addr: "renamed".into() }).await.unwrap_err();
    assert_eq!((err.code, err.fix), (ErrorCode::Conflict, None), "{}", err.message);
    let killed =
        match c.request(Request::Kill { addr: "renamed".into(), signal: None }).await.unwrap() {
            Reply::Session { info } => info,
            other => panic!("{other:?}"),
        };
    assert!(!killed.state.is_live());
    c.request(Request::Remove { addr: "renamed".into(), stop: false }).await.unwrap();
    let err = c.request(Request::Get { addr: "renamed".into() }).await.unwrap_err();
    assert_eq!(err.code, ErrorCode::NotFound);
    let err = c
        .request(Request::Rename { addr: "nope".into(), name: "Bad Name".into() })
        .await
        .unwrap_err();
    assert_eq!(err.code, ErrorCode::NotFound);
}

#[tokio::test]
async fn an_incompatible_protocol_major_is_rejected() {
    use futures::{SinkExt, StreamExt};
    use ptyro_protocol::{ClientInfo, ClientKind, Encoding, Version, decode, encode, framing};
    let d = TempDaemon::start(BIN).unwrap();
    // The daemon's own socket, spoken to directly.
    let mut opts = ptyro_client::ConnectOptions::new(d.paths.clone(), ClientKind::Test);
    opts.autospawn = false;
    let stream = ptyro_client::connect_raw(&opts).await.unwrap();
    let mut framed = tokio_util::codec::Framed::new(stream, framing());
    let hello = ClientMsg::Hello {
        proto: Version { major: 99, minor: 0 },
        client: ClientInfo {
            kind: ClientKind::Test,
            version: "x".into(),
            pid: 1,
            outer: None,
            token: None,
            via: None,
        },
        features: vec![],
    };
    framed.send(encode(&hello, Encoding::Json).unwrap()).await.unwrap();
    let reply = framed.next().await.unwrap().unwrap();
    let (msg, enc) = decode::<ServerMsg>(&reply).unwrap();
    assert_eq!(enc, Encoding::Json, "the daemon answers in the client's encoding");
    assert!(matches!(msg, ServerMsg::Reject { .. }), "{msg:?}");
}

/// A request an older ptyro had (change sets' `cs`, removed 2026-11-17) gets an answer that says
/// so; one that never existed is still "couldn't read". Neither leaves its caller waiting.
#[tokio::test]
async fn a_removed_request_is_answered_with_what_went() {
    use futures::{SinkExt, StreamExt};
    use ptyro_protocol::{
        ClientInfo, ClientKind, Encoding, Outcome, PROTO, decode, encode, framing,
    };
    let d = TempDaemon::start(BIN).unwrap();
    let mut opts = ptyro_client::ConnectOptions::new(d.paths.clone(), ClientKind::Test);
    opts.autospawn = false;
    let stream = ptyro_client::connect_raw(&opts).await.unwrap();
    let mut framed = tokio_util::codec::Framed::new(stream, framing());
    let hello = ClientMsg::Hello {
        proto: PROTO,
        client: ClientInfo {
            kind: ClientKind::Test,
            version: "x".into(),
            pid: 1,
            outer: None,
            token: None,
            via: None,
        },
        features: vec![],
    };
    framed.send(encode(&hello, Encoding::Json).unwrap()).await.unwrap();
    let mut answer = async |id: u32, req: serde_json::Value| {
        let msg = serde_json::json!({ "t": "request", "id": id, "req": req });
        framed.send(encode(&msg, Encoding::Json).unwrap()).await.unwrap();
        loop {
            let bytes = tokio::time::timeout(WAIT, framed.next()).await.unwrap().unwrap().unwrap();
            if let Ok((ServerMsg::Response { id: got, outcome: Outcome::Err { error } }, _)) =
                decode::<ServerMsg>(&bytes)
                && got == id
            {
                return error.message;
            }
        }
    };
    let gone = answer(7, serde_json::json!({ "t": "cs", "op": { "op": "list" } })).await;
    assert!(gone.contains("no longer has change sets"), "{gone}");
    // Orchestration (the same day): runs, gates, fan-out, mail, leases and leads.
    for (i, (req, what)) in [
        (serde_json::json!({ "t": "run_list", "active": false }), "runs"),
        (serde_json::json!({ "t": "gate_resolve", "id": "g-1", "choice": "yes" }), "gates"),
        (serde_json::json!({ "t": "fanout", "spec": { "agents": ["claude"] } }), "fan-out"),
        (serde_json::json!({ "t": "msg_post", "to": "@user", "body": "hi" }), "agent mail"),
        (serde_json::json!({ "t": "lease_list" }), "file leases"),
        (serde_json::json!({ "t": "lead", "lead": "x", "op": { "op": "policy" } }), "lead agents"),
        // Pull requests, review, the inspector, landing and verified-done (the same day).
        (serde_json::json!({ "t": "pr_create", "addr": "w", "draft": true }), "pull requests"),
        (serde_json::json!({ "t": "review_queue" }), "the review queue"),
        (serde_json::json!({ "t": "worktree_diff", "addr": "w" }), "the diff inspector"),
        (serde_json::json!({ "t": "worktree_finish", "addr": "w" }), "finishing worktrees"),
        (serde_json::json!({ "t": "set_verify", "addr": "a", "check": "true" }), "verified-done"),
        // The scratchpad and the inbox (the same day).
        (serde_json::json!({ "t": "scratch_get" }), "the scratchpad"),
        (serde_json::json!({ "t": "scratch_add", "text": "x" }), "the scratchpad"),
        (serde_json::json!({ "t": "inbox", "unread_only": false }), "the inbox"),
        (serde_json::json!({ "t": "inbox_mark", "all": true }), "the inbox"),
        // The worktree and project extras (the same day).
        (serde_json::json!({ "t": "worktree_archive", "addr": "w" }), "archived worktrees"),
        (serde_json::json!({ "t": "worktree_archives" }), "archived worktrees"),
        (serde_json::json!({ "t": "worktree_pair", "addr": "w" }), "pair mode"),
        (serde_json::json!({ "t": "worktree_lock", "addr": "w", "lock": true }), "locking"),
        (serde_json::json!({ "t": "worktree_rename_branch", "addr": "w" }), "renaming"),
        (serde_json::json!({ "t": "project_suggest", "addr": "p" }), "setup suggestions"),
        (serde_json::json!({ "t": "project_line_endings", "addr": "p" }), "rewriting"),
        // The chat trims (the same day): branches, forks, presets, compare and import.
        (serde_json::json!({ "t": "chat_branch", "chat": "c", "to": "n" }), "chat branches"),
        (serde_json::json!({ "t": "chat_fork", "chat": "c", "side": true }), "forks and side"),
        (serde_json::json!({ "t": "chat_presets" }), "chat tool presets"),
        (serde_json::json!({ "t": "chat_compare", "chat": "c" }), "comparing agents' answers"),
        (serde_json::json!({ "t": "chat_pick", "chat": "c" }), "comparing agents' answers"),
        (serde_json::json!({ "t": "chat_import", "dry_run": true }), "importing the agents'"),
        // Chats themselves (2026-12-08).
        (serde_json::json!({ "t": "chat_new", "title": "x" }), "chats"),
        (serde_json::json!({ "t": "chat_search", "query": "x" }), "chats"),
    ]
    .into_iter()
    .enumerate()
    {
        let gone = answer(20 + i as u32, req).await;
        assert!(gone.contains(&format!("no longer has {what}")), "{gone}");
    }
    let typo = answer(8, serde_json::json!({ "t": "no_such_request" })).await;
    assert!(typo.contains("couldn't read this request"), "{typo}");
}

#[test]
fn only_one_daemon_per_home_and_stale_sockets_are_recovered() {
    let mut d = TempDaemon::start(BIN).unwrap();
    let second = d.cmd().args(["daemon", "start", "--foreground"]).output().unwrap();
    assert_eq!(second.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&second.stderr).contains("already running"));

    d.crash();
    #[cfg(unix)]
    assert!(d.paths.socket.exists(), "a crash leaves the socket behind");
    // A new client auto-spawns a daemon, which clears the stale socket (autospawn allowed here:
    // the testkit's commands forbid it otherwise).
    let out = d
        .cmd()
        .env_remove("PTYRO_NO_AUTOSPAWN")
        .args(["new", "-d", "--", "sh", "-c", "sleep 30"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let ls = d.cmd().arg("ls").output().unwrap();
    assert!(String::from_utf8_lossy(&ls.stdout).contains("running"));
    let stop = d.cmd().args(["daemon", "stop", "--force"]).output().unwrap();
    assert!(stop.status.success());
}

/// `daemon start` typed at a prompt returns once the daemon is up, and a `PTYRO_HOME` set inside
/// a session never reaches the session's own daemon: an agent sandboxing itself that way once ran
/// `daemon stop --force` and stopped the daemon it was running in (2026-11-09).
#[test]
fn daemon_start_detaches_and_a_home_ignores_the_outer_socket() {
    let outer = TempDaemon::start(BIN).unwrap();
    let home = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        std::process::Command::new(BIN)
            .args(args)
            .env("PTYRO_HOME", home.path())
            // What a session's environment carries: the outer daemon's socket.
            .env("PTYRO_SOCKET", &outer.paths.socket)
            .env("PTYRO_BIN", BIN)
            // Asked for by name, it starts even so.
            .env("PTYRO_NO_AUTOSPAWN", "1")
            .env("PTYRO_TEST_LATEST", home.path().join("no-registry"))
            .env("PTYRO_REMOTE", if cfg!(windows) { "local" } else { "" })
            .env_remove("PTYRO_SESSION_ID")
            .output()
            .unwrap()
    };
    struct Stop<F: Fn(&[&str]) -> std::process::Output>(F);
    impl<F: Fn(&[&str]) -> std::process::Output> Drop for Stop<F> {
        fn drop(&mut self) {
            let _ = (self.0)(&["daemon", "stop", "--force"]);
        }
    }
    let guard = Stop(run);
    let run = |args: &[&str]| (guard.0)(args);
    assert_eq!(run(&["daemon", "status"]).status.code(), Some(8), "the outer daemon isn't ours");
    let start = run(&["daemon", "start"]);
    let said = String::from_utf8_lossy(&start.stderr);
    assert_eq!(start.status.code(), Some(0), "{said}");
    assert!(said.contains("daemon started (pid "), "{said}");
    let again = run(&["daemon", "start"]);
    assert_eq!(again.status.code(), Some(5));
    assert!(String::from_utf8_lossy(&again.stderr).contains("already running"));
    assert!(run(&["daemon", "stop", "--force"]).status.success());
    let st = outer.cmd().args(["daemon", "status"]).output().unwrap();
    assert!(st.status.success(), "the outer daemon still runs");
}

#[test]
fn cli_autospawns_and_maps_errors_to_exit_codes() {
    let home = tempfile::tempdir().unwrap();
    let run = |args: &[&str]| {
        std::process::Command::new(BIN)
            .args(args)
            .env("PTYRO_HOME", home.path())
            .env("PTYRO_BIN", BIN)
            // This test is about autospawn: never forbidden by the runner's environment.
            .env_remove("PTYRO_NO_AUTOSPAWN")
            // The daemon it starts never looks up agents' versions on the network (BOOT5).
            .env("PTYRO_TEST_LATEST", home.path().join("no-registry"))
            // Windows: only `local` starts a native daemon (with no remote, a Windows client
            // looks for ptyro in WSL first).
            .env("PTYRO_REMOTE", if cfg!(windows) { "local" } else { "" })
            .env_remove("PTYRO_SOCKET")
            .env_remove("PTYRO_SESSION_ID")
            .output()
            .unwrap()
    };
    // The daemon this test starts goes with it, also when an assertion fails on the way.
    struct Stop<F: Fn(&[&str]) -> std::process::Output>(F);
    impl<F: Fn(&[&str]) -> std::process::Output> Drop for Stop<F> {
        fn drop(&mut self) {
            let _ = (self.0)(&["daemon", "stop", "--force"]);
        }
    }
    let guard = Stop(run);
    let run = |args: &[&str]| (guard.0)(args);
    let ls = run(&["ls"]);
    assert_eq!(ls.status.code(), Some(0), "ls without a daemon is fine");
    assert_eq!(run(&["daemon", "status"]).status.code(), Some(8), "and doesn't start one");

    let new = run(&["new", "-d", "-n", "worker", "--", "sh", "-c", "echo ready; sleep 30"]);
    assert!(new.status.success(), "{}", String::from_utf8_lossy(&new.stderr));
    assert_eq!(run(&["read", "nosuch"]).status.code(), Some(3));
    assert_eq!(
        run(&["new", "-d", "-n", "worker", "--", "true"]).status.code(),
        Some(5),
        "duplicate name"
    );
    assert_eq!(run(&["new", "-d", "-C", "/nonexistent", "--", "true"]).status.code(), Some(2));

    std::thread::sleep(Duration::from_millis(300));
    let read = run(&["read", "worker"]);
    assert!(String::from_utf8_lossy(&read.stdout).contains("ready"));
    let json = run(&["--json-wire", "ls", "--json"]);
    let v: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(v[0]["name"], "worker");

    assert_eq!(run(&["daemon", "stop"]).status.code(), Some(5), "refuses with live sessions");
    assert_eq!(run(&["daemon", "stop", "--force"]).status.code(), Some(0));
    assert_eq!(run(&["daemon", "status"]).status.code(), Some(8));
}

// Unix: SIGTERM and a process's signal test (tests/win5.rs stops a native daemon).
#[cfg(unix)]
#[test]
fn sigterm_stops_the_daemon_and_its_sessions() {
    let mut d = TempDaemon::start(BIN).unwrap();
    let out = d
        .cmd()
        .args(["new", "-d", "--json", "--", "sh", "-c", "trap '' HUP; sleep 60"])
        .output()
        .unwrap();
    let info: SessionInfo = serde_json::from_slice(&out.stdout).unwrap();
    let pid = info.pid.unwrap();
    d.stop();
    assert!(!d.is_running());
    let gone = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(30));
        rustix::process::test_kill_process(rustix::process::Pid::from_raw(pid as i32).unwrap())
            .is_err()
    });
    assert!(gone, "session process {pid} survived daemon shutdown");
    assert!(!d.paths.socket.exists());
}

#[tokio::test]
async fn shell_integration_side_channels_reach_session_info() {
    let d = TempDaemon::start(BIN).unwrap();
    let c = d.client().await.unwrap();
    let argv = [
        "sh",
        "-c",
        r"printf '\033]7;file://host/tmp/x%%20y\007\033]9;4;1;40\007\033]133;D;3\007ok\n'; sleep 5",
    ]
    .map(String::from)
    .to_vec();
    let info = spawn(&c, argv, TermSize::new(40, 5)).await;
    d.wait_for_text(&c, &info.name, "ok", WAIT).await.unwrap();
    // (The shell's own directory is read on a timer and can briefly stand in for the OSC 7 one.)
    let mut s = get(&c, &info.name).await;
    for _ in 0..100 {
        if s.live_cwd.as_deref() == Some(std::path::Path::new("/tmp/x y")) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
        s = get(&c, &info.name).await;
    }
    assert_eq!(s.live_cwd.as_deref(), Some(std::path::Path::new("/tmp/x y")));
    assert_eq!(s.progress.map(|p| (p.state, p.percent)), Some((1, Some(40))));
    assert_eq!(s.last_command_exit, Some(3));
}
