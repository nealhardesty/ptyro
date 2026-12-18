//! UX1 end-to-end tests (ROADMAP UX1): what the out-of-the-box experience needs from a real
//! daemon, with the fake agent standing in for the agents.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use ptyro_client::Client;
use ptyro_core::TermSize;
use ptyro_core::session::{SessionInfo, SpawnSpec};
#[cfg(unix)] // only the Unix tests read a status
use ptyro_core::status::AgentStatus;
use ptyro_protocol::{Reply, Request};
use ptyro_testkit::TempDaemon;

const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
// Generous: auto-registration runs git a few times, which takes seconds on a loaded machine;
// a wait ends as soon as what it waits for is true.
const WAIT: Duration = Duration::from_secs(45);

struct World {
    home: tempfile::TempDir,
    d: TempDaemon,
}

impl World {
    /// A daemon whose `claude` is the fake agent, and whose `$SHELL` is `shell` (a script).
    fn new(shell: &str) -> Self {
        Self::with_config(shell, "")
    }

    /// The same, with `extra` appended to its config (whole sections).
    fn with_config(shell: &str, extra: &str) -> Self {
        let home = tempfile::Builder::new().prefix("ptyro-ux1-").tempdir().unwrap();
        let h = ptyro_core::os::canonicalize(home.path()).unwrap();
        std::fs::write(
            h.join(".gitconfig"),
            "[user]\n\tname = T\n\temail = t@example.com\n[init]\n\tdefaultBranch = main\n",
        )
        .unwrap();
        // (Windows' sessions start PowerShell, whatever `SHELL` says; it waits as this does.)
        let sh = ptyro_testkit::program::program(&h, "fake-shell", shell);
        let config = format!(
            "[attention]\nmin_work = \"1s\"\n[worktrees]\nfetch = false\n[agents.claude]\ncommand = ['{BIN}', \"fake-agent\", \"--as\", \"claude\"]\n{extra}"
        );
        let (hs, ss) = (h.to_string_lossy().into_owned(), sh.to_string_lossy().into_owned());
        let env = [("HOME", hs.as_str()), ("GIT_CONFIG_NOSYSTEM", "1"), ("SHELL", ss.as_str())];
        let d = TempDaemon::start_with(BIN, &env, Some(&config)).unwrap();
        Self { home, d }
    }

    fn home(&self) -> PathBuf {
        ptyro_core::os::canonicalize(self.home.path()).unwrap()
    }
}

/// ptyro under another name, so its process is called that: a hard link (the kernel names a
/// process after the path it was started by), else a copy.
#[cfg(unix)] // the hand-started agents' tests, which are Unix's
fn named(path: &std::path::Path) {
    if std::fs::hard_link(BIN, path).is_err() {
        std::fs::copy(BIN, path).unwrap();
    }
}

async fn spawn(c: &Client, spec: SpawnSpec) -> SessionInfo {
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

async fn wait_for(
    c: &Client,
    name: &str,
    what: &str,
    pred: impl Fn(&SessionInfo) -> bool,
) -> SessionInfo {
    let deadline = Instant::now() + WAIT;
    loop {
        let s = match c.request(Request::Get { addr: name.into() }).await.unwrap() {
            Reply::Session { info } => info,
            other => panic!("{other:?}"),
        };
        if pred(&s) {
            return s;
        }
        assert!(Instant::now() < deadline, "{name}: never {what}; last: {s:#?}");
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
}

/// UX1.2: a session says what it was asked, what it answered, and a shell what it ran.
// Unix: the shell is a sh script printing OSC 133 marks (Windows' sessions start PowerShell).
#[cfg(unix)]
#[tokio::test]
async fn sessions_report_their_task_reply_and_shell_command() {
    let shell = r"printf '\033]133;A\007$ \033]133;B\007\033]133;C;cmdline=make test; echo ok\007'
sleep 0.4
printf '\033]133;D;2\007\033]133;A\007$ '
exec sleep 30";
    let w = World::new(shell);
    let c = w.d.client().await.unwrap();

    let sh = SpawnSpec {
        cwd: std::env::temp_dir(),
        name: Some("sh".into()),
        size: Some(TermSize::new(80, 20)),
        ..SpawnSpec::default()
    };
    spawn(&c, sh).await;
    let s = wait_for(&c, "sh", "its command ended", |s| {
        s.command.as_ref().is_some_and(|c| c.ended_ms.is_some())
    })
    .await;
    let cmd = s.command.unwrap();
    assert_eq!(cmd.text.as_deref(), Some("make test; echo ok"));
    assert_eq!(cmd.exit, Some(2));
    assert!(cmd.ended_ms.unwrap() >= cmd.started_ms + 300, "{cmd:?}");

    let agent = SpawnSpec {
        agent: Some("claude".into()),
        cwd: std::env::temp_dir(),
        name: Some("cl".into()),
        size: Some(TermSize::new(100, 20)),
        prompt: Some("work 0.3 first turn".into()),
        ..SpawnSpec::default()
    };
    spawn(&c, agent).await;
    let s = wait_for(&c, "cl", "idle after its turn, with a reply", |s| {
        s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Idle) && s.last_reply.is_some()
    })
    .await;
    assert_eq!(s.task.as_deref(), Some("work 0.3 first turn"));
    // The program is named, never a version (UX1.1).
    assert!(s.foreground.as_deref().is_none_or(|f| !f.starts_with(char::is_numeric)), "{s:?}");
}

/// A several-line draft is one bracketed paste, left in the box; Enter sends it as one prompt.
#[cfg(unix)]
#[tokio::test]
async fn a_several_line_draft_is_one_paste_that_waits_for_enter() {
    let w = World::with_config("exec sleep 30", "[agents.claude.env]\nPTYRO_FAKE_PASTE = \"1\"\n");
    let c = w.d.client().await.unwrap();
    spawn(
        &c,
        SpawnSpec {
            agent: Some("claude".into()),
            cwd: std::env::temp_dir(),
            name: Some("multi".into()),
            size: Some(TermSize::new(100, 20)),
            prompt: Some("fix the login\nand the logout\n".into()),
            draft: true,
            ..SpawnSpec::default()
        },
    )
    .await;
    wait_for(&c, "multi", "typed", |s| !s.prompt_pending && s.status.is_some()).await;
    tokio::time::sleep(Duration::from_millis(1500)).await;
    let s = wait_for(&c, "multi", "waiting", |_| true).await;
    assert!(s.task.is_none() && s.turns == 0, "nothing was sent: {s:#?}");
    c.request(Request::SendText {
        addr: "multi".into(),
        text: String::new(),
        enter: true,
        wait_ready_ms: None,
        once: None,
    })
    .await
    .unwrap();
    let s = wait_for(&c, "multi", "sent", |s| s.task.is_some()).await;
    assert_eq!(s.task.as_deref(), Some("fix the login and the logout"));
}

/// A draft (`ptyro new --draft`, the task box's default) is typed into the agent's input box
/// and left there: no turn starts, nothing is counted, and the session says it is idle and
/// waiting. Pressing Enter in it sends it, as any prompt; a plain prompt is still sent by
/// itself.
#[cfg(unix)]
#[tokio::test]
async fn a_draft_waits_in_the_input_box_unsent_and_a_prompt_is_still_sent() {
    let w = World::new("exec sleep 30");
    let c = w.d.client().await.unwrap();
    let agent = |name: &str, prompt: &str, draft: bool| SpawnSpec {
        agent: Some("claude".into()),
        cwd: std::env::temp_dir(),
        name: Some(name.into()),
        size: Some(TermSize::new(100, 20)),
        prompt: Some(prompt.into()),
        draft,
        ..SpawnSpec::default()
    };
    // Sent: it starts a turn by itself.
    spawn(&c, agent("sent", "work 0.2 sent turn", false)).await;
    let s = wait_for(&c, "sent", "answered", |s| s.last_reply.is_some()).await;
    assert_eq!(s.task.as_deref(), Some("work 0.2 sent turn"));
    assert_eq!(s.turns, 1);

    // Drafted: typed once the agent is ready (nothing pending any more), never sent.
    let info = spawn(&c, agent("drafted", "work 0.2 drafted turn", true)).await;
    assert_eq!(info.title.as_deref(), Some("work 0.2 drafted turn"), "titled after the draft");
    wait_for(&c, "drafted", "typed", |s| !s.prompt_pending && s.status.is_some()).await;
    tokio::time::sleep(Duration::from_millis(2500)).await;
    let s = wait_for(&c, "drafted", "still waiting", |_| true).await;
    assert!(s.task.is_none() && s.last_reply.is_none(), "no turn started: {s:#?}");
    assert_eq!(s.turns, 0);
    assert_eq!(s.last_prompt_ms, None, "nothing was sent");
    assert_ne!(s.status.as_ref().map(|r| r.status), Some(AgentStatus::Working), "{s:#?}");
    // Enter, pressed by the person, sends what was drafted.
    c.request(Request::SendText {
        addr: "drafted".into(),
        text: String::new(),
        enter: true,
        wait_ready_ms: None,
        once: None,
    })
    .await
    .unwrap();
    let s = wait_for(&c, "drafted", "answered", |s| s.last_reply.is_some()).await;
    assert_eq!(s.task.as_deref(), Some("work 0.2 drafted turn"));
    assert_eq!(s.turns, 1);
}

fn git(home: &std::path::Path, dir: &std::path::Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A repository with one commit, under the world's home.
fn repo(w: &World, name: &str) -> PathBuf {
    let dir = w.home().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    git(&w.home(), &dir, &["init", "-q"]);
    std::fs::write(dir.join("README"), "hi\n").unwrap();
    git(&w.home(), &dir, &["add", "."]);
    git(&w.home(), &dir, &["commit", "-qm", "first"]);
    dir
}

async fn projects(c: &Client) -> Vec<ptyro_core::model::ProjectInfo> {
    match c.request(Request::ProjectList).await.unwrap() {
        Reply::Projects { projects } => projects,
        other => panic!("{other:?}"),
    }
}

async fn workspace(c: &Client, name: &str) -> ptyro_core::model::WorkspaceInfo {
    match c.request(Request::WorkspaceList).await.unwrap() {
        Reply::Workspaces { workspaces } => {
            workspaces.into_iter().find(|w| w.name == name).expect("workspace")
        }
        other => panic!("{other:?}"),
    }
}

/// UX1.5: the repository a session runs in is a project, in that session's workspace; undoing
/// it lets the session go and keeps it from coming back; adding by hand lifts that.
#[tokio::test]
async fn the_repository_you_are_in_registers_itself_and_undo_sticks() {
    let w = World::new("exec sleep 60");
    let mut c = w.d.client().await.unwrap();
    let mut events = c.pushes();
    c.send(ptyro_protocol::ClientMsg::WatchEvents).unwrap();
    let dir = repo(&w, "myrepo");
    c.request(Request::WorkspaceNew { name: "side".into(), profile: None, notify: None })
        .await
        .unwrap();
    let spec = |name: &str| SpawnSpec {
        cwd: dir.clone(),
        name: Some(name.into()),
        workspace: Some("side".into()),
        size: Some(TermSize::new(80, 20)),
        ..SpawnSpec::default()
    };
    let s = spawn(&c, spec("one")).await;
    let ps = projects(&c).await;
    let p = ps.iter().find(|p| p.slug == "myrepo").expect("registered at spawn");
    assert_eq!(s.project.as_deref(), Some(p.id.as_str()), "and the session is in it");
    assert!(s.worktree.is_some(), "under its main checkout");
    assert!(workspace(&c, "side").await.projects.contains(&p.id), "in the session's workspace");
    // Clients hear that it happened (the TUI offers an undo).
    let deadline = Instant::now() + WAIT;
    loop {
        let msg = tokio::time::timeout_at(deadline.into(), events.recv()).await.unwrap().unwrap();
        if let ptyro_protocol::ServerMsg::Event {
            event: ptyro_protocol::DomainEvent::ProjectAutoAdded { info, workspace, .. },
        } = msg
        {
            assert_eq!((info.slug.as_str(), workspace.as_str()), ("myrepo", "side"));
            break;
        }
    }

    // Undo: the project goes, its running session lets go of it and keeps running.
    c.request(Request::ProjectRemove { addr: p.id.clone(), release: true }).await.unwrap();
    assert!(projects(&c).await.is_empty());
    let one = wait_for(&c, "one", "out of the project", |s| s.project.is_none()).await;
    assert!(one.state.is_live());
    // …and a new session there doesn't bring it back.
    let two = spawn(&c, spec("two")).await;
    assert!(two.project.is_none() && projects(&c).await.is_empty(), "declined stays declined");
    // Adding it by hand works, goes to the workspace the TUI showed last, and lifts the decline.
    c.request(Request::SaveView {
        name: "_tui".into(),
        view: serde_json::json!({ "workspace": "side" }),
    })
    .await
    .unwrap();
    let added = match c
        .request(Request::ProjectAdd {
            path: dir.clone(),
            workspace: None,
            moved: false,
            separate: false,
        })
        .await
        .unwrap()
    {
        Reply::Project { info, .. } => info,
        other => panic!("{other:?}"),
    };
    assert!(workspace(&c, "side").await.projects.contains(&added.id));
    // The sessions already there move in within a sweep.
    wait_for(&c, "two", "back in the project", |s| s.project.as_deref() == Some(&added.id)).await;
}

/// A session started in a subdirectory of a project starts there, not at the worktree's root;
/// one started on a worktree by address starts at its root.
#[tokio::test]
async fn a_session_starts_in_the_directory_asked_for_inside_a_project() {
    let w = World::new("exec sleep 60");
    let c = w.d.client().await.unwrap();
    let dir = repo(&w, "myrepo");
    let sub = dir.join("deep/sub");
    std::fs::create_dir_all(&sub).unwrap();
    let spec = |name: &str, cwd: &Path, worktree: Option<&str>| SpawnSpec {
        cwd: cwd.to_path_buf(),
        name: Some(name.into()),
        worktree: worktree.map(str::to_owned),
        size: Some(TermSize::new(80, 20)),
        ..SpawnSpec::default()
    };
    let s = spawn(&c, spec("in-sub", &sub, None)).await;
    assert_eq!(s.cwd, sub, "where it was asked to start");
    assert!(s.worktree.is_some(), "still placed in the project's main checkout");
    let at_root = spawn(&c, spec("on-wt", &sub, Some("myrepo/@root"))).await;
    assert_eq!(at_root.cwd, dir, "a worktree by address starts at its root");
}

/// UX1.5: a shell that `cd`s into another repository puts that one in the sidebar too.
// Unix: the session's shell is a sh script written as `$SHELL` (Windows starts PowerShell).
#[cfg(unix)]
#[tokio::test]
async fn a_shell_that_moves_into_a_repository_registers_it() {
    let w = World::new("exec sleep 60");
    let other = repo(&w, "other");
    // OSC 7 says where the shell is now.
    let script =
        format!("sleep 0.5; printf '\\033]7;file://host{}\\007'; exec sleep 60", other.display());
    std::fs::write(w.home().join("fake-shell"), format!("#!/bin/sh\n{script}\n")).unwrap();
    let c = w.d.client().await.unwrap();
    spawn(
        &c,
        SpawnSpec {
            cwd: std::env::temp_dir(),
            name: Some("wanderer".into()),
            size: Some(TermSize::new(80, 20)),
            ..SpawnSpec::default()
        },
    )
    .await;
    let s =
        wait_for(&c, "wanderer", "placed in the repository it moved to", |s| s.project.is_some())
            .await;
    let ps = projects(&c).await;
    assert_eq!(ps.len(), 1);
    assert_eq!(s.project.as_deref(), Some(ps[0].id.as_str()));
    assert_eq!(ps[0].slug, "other");
}

/// UX1.4: Claude typed into a shell session isn't one long "working" command: the session
/// notes it (`zsh › claude`) and reads its status off its screen, at low confidence.
// Unix: the session's shell is a sh script written as `$SHELL` (Windows starts PowerShell).
#[cfg(unix)]
#[tokio::test]
async fn an_agent_started_by_hand_in_a_shell_reports_idle_blocked_and_working() {
    // A real process named `claude` (ptyro by another name), started from the shell after an
    // OSC 133 `C`, which used to mean "working" for good.
    let w = World::new("exec sleep 60");
    let claude = w.home().join("claude");
    named(&claude);
    let script = format!(
        "printf '\\033]133;C;cmdline=claude\\007'; exec {} fake-agent --no-probe --claude-screen",
        claude.display()
    );
    std::fs::write(w.home().join("fake-shell"), format!("#!/bin/sh\n{script}\n")).unwrap();
    let c = w.d.client().await.unwrap();
    let sh = SpawnSpec {
        cwd: std::env::temp_dir(),
        name: Some("sh".into()),
        size: Some(TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    spawn(&c, sh).await;
    let status = |s: &SessionInfo| s.status.as_ref().map(|r| (r.status, r.confidence, r.source));
    use ptyro_core::status::{Confidence, SignalSource};
    let s = wait_for(&c, "sh", "idle, read off Claude's screen", |s| {
        s.inner_agent.is_some()
            && status(s) == Some((AgentStatus::Idle, Confidence::Low, SignalSource::Screen))
    })
    .await;
    assert_eq!(s.inner_agent.as_deref(), Some("claude"));
    assert_eq!(s.foreground.as_deref(), Some("claude"));

    let type_in = |text: &'static str| {
        let c = &c;
        async move {
            c.request(Request::SendText {
                addr: "sh".into(),
                text: text.into(),
                enter: true,
                wait_ready_ms: None,
                once: None,
            })
            .await
            .unwrap();
        }
    };
    type_in("ask npm install").await;
    let s = wait_for(&c, "sh", "blocked on its permission dialog", |s| {
        status(s).is_some_and(|(st, _, _)| st == AgentStatus::Blocked)
    })
    .await;
    assert_eq!(s.status.unwrap().kind.as_deref(), Some("permission"));
    type_in("y").await;
    wait_for(&c, "sh", "idle once answered", |s| {
        status(s).is_some_and(|(st, _, _)| st == AgentStatus::Idle)
    })
    .await;
    type_in("work 2.5").await;
    wait_for(&c, "sh", "working while it says so", |s| {
        status(s).is_some_and(|(st, _, _)| st == AgentStatus::Working)
    })
    .await;
    wait_for(&c, "sh", "idle again after", |s| {
        status(s).is_some_and(|(st, _, _)| st == AgentStatus::Idle)
    })
    .await;
}

/// UX1.24: a name says what it's for and a title says it in words; both survive a restart.
#[tokio::test]
async fn sessions_and_worktrees_are_named_and_titled_after_what_they_are_for() {
    let mut w = World::new("exec sleep 60");
    let dir = repo(&w, "myrepo");
    let c = w.d.client().await.unwrap();
    let agent = |name: Option<&str>, prompt: Option<&str>| SpawnSpec {
        agent: Some("claude".into()),
        cwd: std::env::temp_dir(),
        name: name.map(Into::into),
        prompt: prompt.map(Into::into),
        size: Some(TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    let s = spawn(&c, agent(None, Some("say fix the flaky test"))).await;
    assert_eq!(s.name, "say-fix-flaky", "named after its prompt");
    assert_eq!(s.title.as_deref(), Some("say fix the flaky test"));
    let plain = spawn(&c, agent(None, None)).await;
    assert_eq!(plain.name, "claude-1", "outside a project: the agent and a number");
    // A worktree for a prompt: named and titled after it.
    let spec = ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        prompt: Some("say add a user tier".into()),
        agent: Some("claude".into()),
        fetch: Some(false),
        ..Default::default()
    };
    let wt = match c.request(Request::WorktreeNew { spec }).await.unwrap() {
        Reply::WorktreeCreated { info, .. } => info,
        other => panic!("{other:?}"),
    };
    assert_eq!(wt.name, "say-add-user");
    assert_eq!(wt.title.as_deref(), Some("say add a user tier"));
    // Retitle: the title changes, the name (the address) doesn't.
    let r = c
        .request(Request::Retitle {
            addr: s.name.clone(),
            title: Some("Flaky test, round 2".into()),
            worktree: false,
        })
        .await
        .unwrap();
    let Reply::Session { info } = r else { panic!("{r:?}") };
    assert_eq!(
        (info.name.as_str(), info.title.as_deref()),
        ("say-fix-flaky", Some("Flaky test, round 2"))
    );
    c.request(Request::Retitle {
        addr: "myrepo/say-add-user".into(),
        title: Some("Tiers".into()),
        worktree: true,
    })
    .await
    .unwrap();
    // Both are kept: after a daemon restart the agent comes back dormant with its title, and
    // the worktree keeps its own.
    drop(c);
    w.d.restart().unwrap();
    let c = w.d.client().await.unwrap();
    let back = wait_for(&c, "say-fix-flaky", "back, dormant", |s| {
        s.state == ptyro_core::session::ProcessState::Dormant
    })
    .await;
    assert_eq!(back.title.as_deref(), Some("Flaky test, round 2"));
    let Reply::Worktrees { worktrees } =
        c.request(Request::WorktreeList { project: None }).await.unwrap()
    else {
        panic!()
    };
    let t = worktrees.iter().find(|x| x.name == "say-add-user").unwrap();
    assert_eq!(t.title.as_deref(), Some("Tiers"));
}

/// UX1.9, end to end from keys: `C-q n`, say what to do, ⏎: the default agent gets the prompt,
/// in a new worktree named after it, and the pane follows it.
#[tokio::test]
async fn the_task_box_starts_an_agent_on_what_you_typed() {
    // (`first_prompt = "send"`: the default leaves the task in the agent's box, a draft.)
    let w = World::with_config("exec sleep 60", "[ui]\nfirst_prompt = \"send\"\n");
    let dir = repo(&w, "proj");
    let c = w.d.client().await.unwrap();
    // A shell in the repository (which registers it) to attach to.
    spawn(
        &c,
        SpawnSpec {
            cwd: dir.clone(),
            name: Some("sh0".into()),
            size: Some(TermSize::new(80, 20)),
            ..SpawnSpec::default()
        },
    )
    .await;
    let mut script =
        ptyro_testkit::headless::Script::new(vec![BIN.to_owned(), "attach".into(), "sh0".into()])
            .size(110, 24)
            .timeout(11.0)
            .env("HOME", &w.home().to_string_lossy());
    for (k, v) in w.d.env() {
        script = script.env(&k, &v);
    }
    // Keys go in once the screen shows what they wait for: ⏎ only once the box previews the
    // name, agent and place it will use.
    let r = ptyro_testkit::headless::run(
        script
            .timeout(30.0)
            .send_when("▾ main", "\\x11n")
            .send_when("What should it do?", "work 0.3")
            .send_when("→ work-0-3 · claude · new worktree in proj", "\\r")
            .until("> work 0.3"),
    )
    .await
    .expect("headless run");
    let s = wait_for(&c, "work-0-3", "the agent, given the prompt", |s| {
        s.task.as_deref() == Some("work 0.3")
    })
    .await;
    assert_eq!(s.title.as_deref(), Some("work 0.3"));
    let Reply::Worktrees { worktrees } =
        c.request(Request::WorktreeList { project: None }).await.unwrap()
    else {
        panic!()
    };
    let wt = worktrees.iter().find(|x| x.name == "work-0-3").expect("its worktree");
    assert_eq!(s.worktree.as_deref(), Some(wt.id.as_str()));
    assert_eq!(wt.title.as_deref(), Some("work 0.3"));
    assert!(r.screen.contains("> work 0.3"), "the pane follows the agent: {}", r.screen);
}

/// UX1.26: the task box takes several lines (Ctrl+J here; Shift+Enter and Alt+Enter too), and
/// the agent gets them as one prompt.
#[tokio::test]
async fn the_task_box_takes_several_lines_as_one_prompt() {
    // The fake agent takes pastes the way Claude and Codex do (bracketed, one prompt).
    let w = World::with_config(
        "exec sleep 60",
        "[ui]\nfirst_prompt = \"send\"\n[agents.claude.env]\nPTYRO_FAKE_PASTE = \"1\"\n",
    );
    let dir = repo(&w, "proj");
    let c = w.d.client().await.unwrap();
    spawn(
        &c,
        SpawnSpec {
            cwd: dir.clone(),
            name: Some("sh0".into()),
            size: Some(TermSize::new(80, 20)),
            ..SpawnSpec::default()
        },
    )
    .await;
    let mut script =
        ptyro_testkit::headless::Script::new(vec![BIN.to_owned(), "attach".into(), "sh0".into()])
            .size(110, 24)
            .timeout(30.0)
            .env("HOME", &w.home().to_string_lossy());
    for (k, v) in w.d.env() {
        script = script.env(&k, &v);
    }
    let r = ptyro_testkit::headless::run(
        script
            .send_when("▾ main", "\\x11n")
            .send_when("What should it do?", "fix the login")
            // Ctrl+J.
            .send_when("fix the login", "\\x0a")
            .send_when("new line", "and the logout")
            .send_when("and the logout", "\\r")
            .until("prompt over 2 lines"),
    )
    .await
    .expect("headless run");
    assert!(
        r.screen.contains("prompt over 2 lines: fix the login ⏎ and the logout"),
        "{}",
        r.screen
    );
    let s = wait_for(&c, "fix-login-logout", "the agent", |s| s.task.is_some()).await;
    assert_eq!(s.task.as_deref(), Some("fix the login and the logout"));
}

async fn gc_entries(c: &Client) -> Vec<ptyro_core::model::GcEntry> {
    match c.request(Request::Gc).await.unwrap() {
        Reply::Gc { entries, .. } => entries,
        other => panic!("{other:?}"),
    }
}

/// `gc` says what a stale worktree takes on disk, build output included.
#[tokio::test]
async fn gc_measures_stale_worktrees() {
    let w = World::new("exec sleep 60");
    let dir = repo(&w, "myrepo");
    // A remote, so the worktree's base (`origin/<branch>`) exists and merged can be seen.
    let origin = w.home().join("origin.git");
    git(&w.home(), &w.home(), &["init", "-q", "--bare", &origin.to_string_lossy()]);
    git(&w.home(), &dir, &["remote", "add", "origin", &origin.to_string_lossy()]);
    git(&w.home(), &dir, &["push", "-q", "origin", "HEAD:main"]);
    let c = w.d.client().await.unwrap();
    // A worktree with no commits of its own isn't "merged", however far the base moves.
    let fresh = ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        name: Some("fresh".into()),
        fetch: Some(false),
        ..Default::default()
    };
    c.request(Request::WorktreeNew { spec: fresh }).await.unwrap();
    let spec = ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        name: Some("shipped".into()),
        fetch: Some(false),
        ..Default::default()
    };
    let Reply::WorktreeCreated { info, .. } =
        c.request(Request::WorktreeNew { spec }).await.unwrap()
    else {
        panic!()
    };
    std::fs::write(info.path.join("feature.txt"), "done\n").unwrap();
    git(&w.home(), &info.path, &["add", "feature.txt"]);
    git(&w.home(), &info.path, &["commit", "-qm", "the feature"]);
    // Build output: ignored, regenerable, and the bulk of what a worktree takes.
    std::fs::create_dir_all(info.path.join("target")).unwrap();
    std::fs::write(info.path.join("target/big.bin"), vec![7u8; 4 << 20]).unwrap();
    git(&w.home(), &dir, &["merge", "-q", "--ff-only", "shipped"]);
    git(&w.home(), &dir, &["push", "-q", "origin", "HEAD:main"]);
    let entries = gc_entries(&c).await;
    let e = entries.iter().find(|e| e.worktree.name == "shipped").expect("stale: merged");
    assert!(e.reasons.iter().any(|r| r.contains("merged")), "{:?}", e.reasons);
    assert!(e.bytes.unwrap_or(0) >= 4 << 20, "its build output counts: {:?}", e.bytes);
    assert!(e.size_label().unwrap().ends_with("MiB"), "{:?}", e.size_label());
    assert!(entries.iter().all(|e| e.worktree.name != "fresh"), "{entries:?}");
}

/// A pull request's "Squash and merge" is never an ancestor of the base, but `gc` sees its changes
/// are in it; removing it loses nothing, though its commits are on no remote. "Keep it"
/// (`gc --keep-wt`) takes a worktree out of clean-up, across a restart, until its branch moves
/// on (SPEC §10.8).
#[tokio::test]
async fn gc_sees_squash_merges_and_leaves_kept_worktrees_be() {
    let mut w = World::new("exec sleep 60");
    let dir = repo(&w, "myrepo");
    let origin = w.home().join("origin.git");
    git(&w.home(), &w.home(), &["init", "-q", "--bare", &origin.to_string_lossy()]);
    git(&w.home(), &dir, &["remote", "add", "origin", &origin.to_string_lossy()]);
    git(&w.home(), &dir, &["push", "-q", "origin", "HEAD:main"]);
    let c = w.d.client().await.unwrap();
    let mut made = Vec::new();
    for name in ["squashed", "kept"] {
        let spec = ptyro_core::model::WorktreeSpec {
            project: dir.to_string_lossy().into_owned(),
            name: Some(name.into()),
            fetch: Some(false),
            ..Default::default()
        };
        let Reply::WorktreeCreated { info, .. } =
            c.request(Request::WorktreeNew { spec }).await.unwrap()
        else {
            panic!()
        };
        for f in ["a", "b"] {
            std::fs::write(info.path.join(format!("{name}-{f}.txt")), f).unwrap();
            git(&w.home(), &info.path, &["add", "."]);
            git(&w.home(), &info.path, &["commit", "-qm", f]);
        }
        let branch = info.branch.clone().unwrap();
        git(&w.home(), &dir, &["merge", "-q", "--squash", &branch]);
        git(&w.home(), &dir, &["commit", "-qm", &format!("{name} (squashed)")]);
        made.push(info);
    }
    git(&w.home(), &dir, &["push", "-q", "origin", "HEAD:main"]);
    let reasons = |entries: &[ptyro_core::model::GcEntry], name: &str| {
        entries.iter().find(|e| e.worktree.name == name).map(|e| e.reasons.join("; "))
    };
    let entries = gc_entries(&c).await;
    for name in ["squashed", "kept"] {
        let why = reasons(&entries, name).unwrap_or_else(|| panic!("{name}: {entries:?}"));
        assert!(why.contains("squash-merged into origin/main"), "{name}: {why}");
    }
    // Kept: said until when, and out of the list, after a restart too.
    let out = w.d.cmd().args(["gc", "--keep-wt", "myrepo/kept"]).output().unwrap();
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && said.contains("kept myrepo/kept"), "{said}");
    assert!(said.contains("another 14 days"), "{said}");
    assert_eq!(reasons(&gc_entries(&c).await, "kept"), None);
    drop(c);
    w.d.restart().unwrap();
    let c = w.d.client().await.unwrap();
    let entries = gc_entries(&c).await;
    assert_eq!(reasons(&entries, "kept"), None, "{entries:?}");
    assert!(reasons(&entries, "squashed").is_some(), "only what was kept: {entries:?}");
    // Its branch moves on and is squashed again: offered again.
    let kept = &made[1];
    std::fs::write(kept.path.join("kept-c.txt"), "c").unwrap();
    git(&w.home(), &kept.path, &["add", "."]);
    git(&w.home(), &kept.path, &["commit", "-qm", "c"]);
    git(&w.home(), &dir, &["merge", "-q", "--squash", kept.branch.as_deref().unwrap()]);
    git(&w.home(), &dir, &["commit", "-qm", "kept again (squashed)"]);
    git(&w.home(), &dir, &["push", "-q", "origin", "HEAD:main"]);
    let why = reasons(&gc_entries(&c).await, "kept").expect("its branch moved on");
    assert!(why.contains("squash-merged"), "{why}");
    // The main checkout is never cleaned up, so never kept.
    let e = c.request(Request::GcKeep { worktree: "myrepo/@root".into() }).await.unwrap_err();
    assert!(e.message.contains("never cleaned up"), "{}", e.message);
    // Squashed, never pushed: removing it loses nothing, so it isn't refused.
    let req = Request::WorktreeRemove { addr: made[0].id.clone(), opts: Default::default() };
    match c.request(req).await {
        Ok(Reply::Removed { .. }) => {}
        other => panic!("removing a squash-merged worktree: {other:?}"),
    }
}

fn git_out(w: &World, dir: &std::path::Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("HOME", w.home())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// UX1.10: a new worktree can check out an existing branch; the main checkout's uncommitted
/// work stays where it is (taking it along was removed, 2026-11-17).
#[tokio::test]
async fn a_worktree_starts_from_a_branch_and_leaves_the_main_checkout_alone() {
    let w = World::new("exec sleep 60");
    let dir = repo(&w, "myrepo");
    git(&w.home(), &dir, &["branch", "spike"]);
    std::fs::write(dir.join("README"), "edited in main\n").unwrap();
    std::fs::write(dir.join("todo.txt"), "new\n").unwrap();
    let c = w.d.client().await.unwrap();
    let new = |spec: ptyro_core::model::WorktreeSpec| {
        let c = &c;
        async move {
            match c.request(Request::WorktreeNew { spec }).await.unwrap() {
                Reply::WorktreeCreated { info, notes, .. } => (info, notes),
                other => panic!("{other:?}"),
            }
        }
    };
    let (wt, _) = new(ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        name: Some("moved".into()),
        fetch: Some(false),
        ..Default::default()
    })
    .await;
    assert!(!wt.path.join("todo.txt").exists(), "the main checkout's work isn't taken");
    let left = git_out(&w, &dir, &["status", "--porcelain"]);
    assert!(left.contains("README") && left.contains("todo.txt"), "{left}");
    // Branches a worktree could check out: `spike` (main and `moved` have worktrees).
    let Reply::Branches { names } =
        c.request(Request::Branches { project: "myrepo".into() }).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(names, vec!["spike".to_owned()]);
}

/// UX1.19: on a fresh machine (no config, nothing running) `ptyro` opens the first run; once
/// it's done, never again.
#[tokio::test]
async fn a_fresh_ptyro_opens_the_first_run_once() {
    let d = TempDaemon::start(BIN).unwrap();
    let home = tempfile::tempdir().unwrap();
    let script = |d: &TempDaemon| {
        // The first run's setup checklist looks at a fake machine (BOOT1's), never this one.
        let mut s = ptyro_testkit::headless::Script::new(vec![BIN.to_owned()])
            .size(110, 30)
            .timeout(30.0)
            .env("HOME", &home.path().to_string_lossy())
            .env("PTYRO_TEST_SETUP", &home.path().join("fake-machine").to_string_lossy());
        for (k, v) in d.env() {
            s = s.env(&k, &v);
        }
        s
    };
    // Esc only once the first run is on screen (it never is: the run times out); it writes a
    // config, so the next start skips it.
    let r = ptyro_testkit::headless::run(
        script(&d)
            .send_when("Welcome to ptyro", "\x1b")
            .send_when("▾ main", "\\x11d")
            .until("[detached]"),
    )
    .await
    .unwrap();
    assert!(r.screen.contains("[detached]"), "{}", r.screen);
    assert!(d.paths.config.join("config.toml").exists(), "a config now, so it won't come back");
    // The second start: the TUI as soon as it's drawn, with no first run over it.
    let r = ptyro_testkit::headless::run(script(&d).until("▾ main")).await.unwrap();
    assert!(r.screen.contains("▾ main"), "{}", r.screen);
    assert!(!r.screen.contains("Welcome to ptyro"), "{}", r.screen);
}

async fn quick(
    c: &Client,
    worktree: Option<&str>,
    cwd: &Path,
    create: bool,
) -> Result<SessionInfo, ptyro_core::Error> {
    let req = Request::QuickShell {
        worktree: worktree.map(Into::into),
        cwd: cwd.to_owned(),
        create,
        env: Default::default(),
        size: Some(TermSize::new(80, 12)),
        workspace: None,
    };
    match c.request(req).await? {
        Reply::Session { info } => Ok(info),
        other => panic!("{other:?}"),
    }
}

#[cfg(unix)] // only the quick terminal's test, which is Unix's
async fn listed(c: &Client) -> Vec<SessionInfo> {
    match c.request(Request::List).await.unwrap() {
        Reply::Sessions { sessions } => sessions,
        other => panic!("{other:?}"),
    }
}

/// UX1.25: one quick terminal per worktree (only a worktree, UX3.4), reused; quiet but for a blocked
/// agent in it; at its prompt it goes with its worktree, running something it holds it up; and
/// `exit` forgets it.
// Unix: it needs a job-control shell's foreground process group (`/bin/sh -i`).
#[cfg(unix)]
#[tokio::test]
async fn a_quick_terminal_is_one_per_worktree_quiet_and_goes_with_it() {
    // An interactive shell with job control: a command runs as the foreground process group.
    let w = World::new("exec /bin/sh -i");
    let dir = repo(&w, "myrepo");
    let c = w.d.client().await.unwrap();
    let spec = ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        name: Some("feat".into()),
        fetch: Some(false),
        ..Default::default()
    };
    let wt = match c.request(Request::WorktreeNew { spec }).await.unwrap() {
        Reply::WorktreeCreated { info, .. } => info,
        other => panic!("{other:?}"),
    };
    let none = quick(&c, Some("myrepo/feat"), Path::new(""), false).await.unwrap_err();
    assert_eq!(none.code, ptyro_core::ErrorCode::NotFound, "finding never starts one");
    let shell = quick(&c, Some("myrepo/feat"), Path::new(""), true).await.unwrap();
    assert!(shell.quick);
    assert_eq!(
        (shell.name.as_str(), shell.worktree.as_deref()),
        ("feat.shell", Some(wt.id.as_str()))
    );
    // From anywhere in the worktree, by address or by directory: the same one.
    std::fs::create_dir_all(wt.path.join("src")).unwrap();
    assert_eq!(quick(&c, None, &wt.path.join("src"), true).await.unwrap().id, shell.id);
    assert_eq!(quick(&c, Some("myrepo/feat"), Path::new(""), true).await.unwrap().id, shell.id);
    // `ptyro shell`: the same one, as JSON or its screen (what an agent reads).
    let out =
        w.d.cmd().args(["shell", "--json"]).current_dir(wt.path.join("src")).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let info: SessionInfo = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(info.id, shell.id);
    let out = w.d.cmd().args(["shell", "feat", "--read"]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let out = w.d.cmd().args(["shell", "--read"]).current_dir(w.home()).output().unwrap();
    assert!(!out.status.success(), "--read never starts one");
    assert!(String::from_utf8_lossy(&out.stderr).contains("no quick terminal"));
    // Outside any worktree there is none (UX3.4): it belongs to a worktree.
    let notes = w.home().join("notes");
    std::fs::create_dir_all(&notes).unwrap();
    let refused = quick(&c, None, &notes, true).await.unwrap_err();
    assert!(refused.message.contains("belongs to a worktree"), "{}", refused.message);
    // The main checkout's is its own, named after the project.
    let loose = quick(&c, Some("myrepo/@root"), Path::new(""), true).await.unwrap();
    assert_ne!(loose.id, shell.id);
    assert_eq!(loose.name, "myrepo.shell");

    // Quiet: an error says nothing; an agent in it that waits for you does (a program's own
    // OSC 7501 report, under its own id so the shell's prompt doesn't speak over it).
    let report = |state: &str| Request::SendText {
        addr: shell.id.full(),
        text: format!("printf '\\033]7501;state={state}:id=tool\\007'"),
        enter: true,
        wait_ready_ms: None,
        once: None,
    };
    c.request(report("error")).await.unwrap();
    let s = wait_for(&c, &shell.name, "errored", |s| {
        s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Errored)
    })
    .await;
    assert!(s.attention.is_none(), "{:?}", s.attention);
    c.request(report("blocked")).await.unwrap();
    wait_for(&c, &shell.name, "blocked raises attention", |s| s.attention.is_some()).await;

    // Running something, it holds up removing the worktree; at its prompt it goes with it.
    let send = |text: &str| Request::SendText {
        addr: shell.id.full(),
        text: text.into(),
        enter: true,
        wait_ready_ms: None,
        once: None,
    };
    c.request(send("sleep 30")).await.unwrap();
    wait_for(&c, &shell.name, "sleep in the foreground", |s| {
        s.foreground.as_deref() == Some("sleep")
    })
    .await;
    let remove =
        || Request::WorktreeRemove { addr: "myrepo/feat".into(), opts: Default::default() };
    let refused = c.request(remove()).await.unwrap_err();
    assert!(refused.message.contains("feat.shell"), "{}", refused.message);
    c.request(Request::SendBytes { addr: shell.id.full(), bytes: b"\x03".to_vec() }).await.unwrap();
    wait_for(&c, &shell.name, "back at its prompt", |s| {
        s.foreground.as_deref().is_some_and(|f| f != "sleep")
    })
    .await;
    c.request(remove()).await.unwrap();
    let deadline = Instant::now() + WAIT;
    while listed(&c).await.iter().any(|s| s.id == shell.id) {
        assert!(Instant::now() < deadline, "the quick terminal went with its worktree");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    // `exit` forgets it, quietly; the next one is a fresh shell.
    c.request(Request::SendText {
        addr: loose.id.full(),
        text: "exit".into(),
        enter: true,
        wait_ready_ms: None,
        once: None,
    })
    .await
    .unwrap();
    let deadline = Instant::now() + WAIT;
    while listed(&c).await.iter().any(|s| s.id == loose.id) {
        assert!(Instant::now() < deadline, "exit forgets it");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let fresh = quick(&c, Some("myrepo/@root"), Path::new(""), true).await.unwrap();
    assert_ne!(fresh.id, loose.id);
    assert_eq!(fresh.name, "myrepo.shell", "its name is free again");
}

/// `C-q C-d` asks, and `y` stops every session and the daemon, then ends the TUI.
#[tokio::test]
async fn quitting_from_the_tui_stops_the_daemon() {
    let d = TempDaemon::start(BIN).unwrap();
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(&d.paths.config).unwrap();
    std::fs::write(d.paths.config.join("config.toml"), "").unwrap();
    let mut s = ptyro_testkit::headless::Script::new(vec![BIN.to_owned()])
        .size(110, 30)
        .timeout(20.0)
        .env("HOME", &home.path().to_string_lossy());
    for (k, v) in d.env() {
        s = s.env(&k, &v);
    }
    // `y` only once the dialog says what stops: the shell this TUI opened ends for good.
    let r = ptyro_testkit::headless::run(
        s.send_when("▾ main", "\\x11\\x04").send_when("1 session(s) end for good", "y"),
    )
    .await
    .unwrap();
    assert_eq!(r.exit, Some(0), "{}", r.screen);
    assert!(r.screen.contains("[ptyro stopped"), "{}", r.screen);
    assert!(d.client().await.is_err(), "the daemon is gone");
}

/// UX1's "Done when" (less its pull request, removed 2026-11-17): on a fresh machine with only
/// `claude` installed and no config, `cd myrepo && ptyro` registers the repo; `Ctrl-Q n`, a
/// task, `⏎` puts Claude to work in a new worktree named after it; its row shows the task and,
/// while it's blocked, what it wants and the keys that answer it; once it's done the worktree is
/// cleaned up from the palette. By keys alone. (`claude` here is the pretend agent.)
#[tokio::test]
async fn ux1_done_when_from_a_fresh_machine_to_a_cleaned_up_task() {
    let tmp = tempfile::Builder::new().prefix("ptyro-ux1-done-").tempdir().unwrap();
    let h = ptyro_core::os::canonicalize(tmp.path()).unwrap();
    std::fs::write(
        h.join(".gitconfig"),
        "[user]\n\tname = Owner\n\temail = owner@example.com\n[init]\n\tdefaultBranch = main\n",
    )
    .unwrap();
    // Only `claude` installed (the pretend one).
    let bin = h.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    ptyro_testkit::program::program(
        &bin,
        "claude",
        &format!(
            "PTYRO_FAKE_TASK=1 PTYRO_FAKE_PASTE=1 exec \"{BIN}\" fake-agent --as claude \"$@\""
        ),
    );
    // myrepo, cloned from a "remote".
    let git = |dir: &Path, args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("HOME", &h)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    };
    git(&h, &["init", "-q", "--bare", "myrepo.git"]);
    git(&h, &["clone", "-q", "myrepo.git", "myrepo"]);
    let repo = h.join("myrepo");
    std::fs::write(repo.join("greeting.txt"), "Helo, world!\n").unwrap();
    git(&repo, &["add", "-A"]);
    git(&repo, &["commit", "-qm", "A greeting"]);
    git(&repo, &["push", "-q", "origin", "main"]);
    let path = ptyro_testkit::program::path_with(&bin);
    let hs = h.to_string_lossy().into_owned();
    let env = [
        ("HOME", hs.as_str()),
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("SHELL", "/bin/sh"),
        ("PATH", path.as_str()),
    ];
    // No config at all.
    let d = TempDaemon::start_with(BIN, &env, None).unwrap();
    assert!(!d.paths.config.join("config.toml").exists());
    // The first run's setup checklist looks at a fake machine (BOOT1's), never this one.
    let fake = tempfile::tempdir().unwrap();
    let mut script = ptyro_testkit::headless::Script::new(vec![BIN.to_owned()])
        .cwd(&repo)
        .size(120, 32)
        .timeout(120.0)
        .env("PTYRO_TEST_SETUP", &fake.path().to_string_lossy());
    for (k, v) in env.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).chain(d.env()) {
        script = script.env(&k, &v);
    }
    // The task is a draft in the agent's box (`ui.first_prompt`'s default): once it is typed,
    // the person presses Enter in it (here, through the daemon: the fake box doesn't echo).
    let presser = {
        let c = d.client().await.unwrap();
        tokio::spawn(async move {
            let deadline = Instant::now() + Duration::from_secs(100);
            while Instant::now() < deadline {
                tokio::time::sleep(Duration::from_millis(200)).await;
                let Ok(Reply::Sessions { sessions }) = c.request(Request::List).await else {
                    continue;
                };
                let Some(s) = sessions.iter().find(|s| s.agent.is_some()) else { continue };
                if s.prompt_pending || s.status.is_none() {
                    continue;
                }
                assert_eq!(s.task, None, "a draft is not sent");
                let req = Request::SendText {
                    addr: s.id.to_string(),
                    text: String::new(),
                    enter: true,
                    wait_ready_ms: None,
                    once: None,
                };
                c.request(req).await.unwrap();
                return;
            }
            panic!("the draft was never typed");
        })
    };
    let r = ptyro_testkit::headless::run(
        script
            // 1. The first run (no config): s (not now) installs nothing and keeps what it
            // found, myrepo included.
            .send_when("Welcome to ptyro", "s")
            .send_when("▾ main", "\\x11n")
            // 2. A task, ⏎.
            .send_when("What should it do?", "fix the typo in greeting.txt")
            .send_when("fix-typo-greeting", "\\r")
            // 3. Blocked: its row says what it wants, and the keys; answered from peek.
            .send_when("p y/a/n", "\\x11p")
            .send_when("y allow", "y")
            // 4. Done: the palette removes its worktree; its fix was never committed, so it
            // asks again before throwing that away.
            .send_when("Fixed the typo", "\\x11:")
            .send_when("Command palette", "worktree.remove")
            .send_when("worktree.remove", "\\r")
            .send_when("[y/N]", "y")
            .send_when("y: remove it anyway", "y")
            .send_when("removed myrepo/", "\\x11d")
            .until("[detached]"),
    )
    .await
    .expect("headless run");
    assert!(r.screen.contains("[detached]"), "{}", r.screen);
    presser.await.unwrap();
    let c = d.client().await.unwrap();
    let Reply::Projects { projects } = c.request(Request::ProjectList).await.unwrap() else {
        panic!()
    };
    assert_eq!(projects.iter().map(|p| p.slug.as_str()).collect::<Vec<_>>(), ["myrepo"]);
    let Reply::Worktrees { worktrees } =
        c.request(Request::WorktreeList { project: None }).await.unwrap()
    else {
        panic!()
    };
    assert!(worktrees.iter().all(|w| w.name != "fix-typo-greeting"), "cleaned up: {worktrees:?}");
}

async fn next_agent(c: &Client, wt: &str) -> String {
    let req = Request::LastLaunch { workspace: String::new(), worktree: Some(wt.into()) };
    match c.request(req).await.unwrap() {
        Reply::LastLaunch { launch: Some(l) } => l.label(),
        other => panic!("{other:?}"),
    }
}

/// UX3.7 quick new: `again` always starts an agent, the one its worktree last started (claude
/// before any), never a shell; each worktree remembers its own; a project's `default_agent` is
/// the first one there; a tool or a quick terminal doesn't count; `ptyro new --again` does the
/// same.
#[tokio::test]
async fn again_starts_the_agent_the_worktree_last_started() {
    let w = World::with_config(
        "exec /bin/sh -i",
        &format!("[agents.codex]\ncommand = ['{BIN}', \"fake-agent\", \"--as\", \"codex\"]\n"),
    );
    let dir = repo(&w, "myrepo");
    let c = w.d.client().await.unwrap();
    let again = || SpawnSpec { again: true, cwd: dir.clone(), ..SpawnSpec::default() };
    // Nothing yet: the default agent.
    let first = spawn(&c, again()).await;
    assert_eq!(first.agent.as_deref(), Some("claude"));
    let root = first.worktree.clone().expect("in its main checkout");
    // A shell doesn't count: still an agent.
    spawn(&c, SpawnSpec { cwd: dir.clone(), ..SpawnSpec::default() }).await;
    assert_eq!(next_agent(&c, &root).await, "claude");
    // Another agent started here is what comes next.
    spawn(&c, SpawnSpec { agent: Some("codex".into()), cwd: dir.clone(), ..SpawnSpec::default() })
        .await;
    assert_eq!(next_agent(&c, &root).await, "codex");
    assert_eq!(spawn(&c, again()).await.agent.as_deref(), Some("codex"));
    // A tool and a quick terminal leave it as it was.
    spawn(
        &c,
        SpawnSpec {
            argv: vec!["true".into()],
            tool: true,
            cwd: dir.clone(),
            ..SpawnSpec::default()
        },
    )
    .await;
    quick(&c, Some("myrepo/@root"), Path::new(""), true).await.unwrap();
    assert_eq!(next_agent(&c, &root).await, "codex");
    // Another worktree has its own: the default agent, until its project names one.
    let spec = ptyro_core::model::WorktreeSpec {
        project: dir.to_string_lossy().into_owned(),
        name: Some("feat".into()),
        fetch: Some(false),
        ..Default::default()
    };
    let feat = match c.request(Request::WorktreeNew { spec }).await.unwrap() {
        Reply::WorktreeCreated { info, .. } => info,
        other => panic!("{other:?}"),
    };
    assert_eq!(next_agent(&c, &feat.id).await, "claude");
    std::fs::write(feat.path.join(".ptyro.toml"), "[project]\ndefault_agent = \"codex\"\n")
        .unwrap();
    assert_eq!(next_agent(&c, &feat.id).await, "codex");
    // The CLI, in the main checkout.
    let out =
        w.d.cmd().args(["new", "--again", "-d", "--json"]).current_dir(&dir).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let info: SessionInfo = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(info.agent.as_deref(), Some("codex"));
}

/// `[agents] default` (the Default agent setting) is what quick new starts where nothing has run.
#[tokio::test]
async fn again_starts_the_configured_default_agent_first() {
    let w = World::with_config(
        "exec /bin/sh -i",
        &format!(
            "[agents]\ndefault = \"codex\"\n[agents.codex]\ncommand = ['{BIN}', \"fake-agent\", \"--as\", \"codex\"]\n"
        ),
    );
    let dir = repo(&w, "myrepo");
    let c = w.d.client().await.unwrap();
    let s = spawn(&c, SpawnSpec { again: true, cwd: dir.clone(), ..SpawnSpec::default() }).await;
    assert_eq!(s.agent.as_deref(), Some("codex"));
}
