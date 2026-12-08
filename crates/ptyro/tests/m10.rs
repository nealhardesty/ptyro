//! M10 end-to-end: a session started structured (an agent driven over its protocol, removed
//! 2026-11-17) before the removal resumes in its agent's own terminal UI. The agent is the fake.

use std::path::PathBuf;
use std::process::Output;
use std::time::{Duration, Instant};

use ptyro_testkit::TempDaemon;
use serde_json::Value;

const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
const WAIT: Duration = Duration::from_secs(30);

struct World {
    home: tempfile::TempDir,
    d: TempDaemon,
}

impl World {
    fn new() -> Self {
        let home = tempfile::Builder::new().prefix("ptyro-m10-").tempdir().unwrap();
        let h = ptyro_core::os::canonicalize(home.path()).unwrap();
        std::fs::write(
            h.join(".gitconfig"),
            "[user]\n\tname = Owner\n\temail = owner@example.com\n[init]\n\tdefaultBranch = main\n",
        )
        .unwrap();
        let hs = h.to_string_lossy().into_owned();
        let env = [("HOME", hs.as_str()), ("GIT_CONFIG_NOSYSTEM", "1"), ("SHELL", "/bin/sh")];
        let config = format!(
            "[attention]\nmin_work = \"1s\"\n[worktrees]\nfetch = false\n[agents.claude]\ncommand = ['{BIN}', \"fake-agent\", \"--as\", \"claude\"]\n"
        );
        let d = TempDaemon::start_with(BIN, &env, Some(&config)).unwrap();
        Self { home, d }
    }

    fn home(&self) -> PathBuf {
        ptyro_core::os::canonicalize(self.home.path()).unwrap()
    }

    fn cli(&self, args: &[&str]) -> Output {
        self.d.cmd().args(args).env("HOME", self.home()).current_dir(self.home()).output().unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let out = self.cli(args);
        assert!(
            out.status.success(),
            "ptyro {args:?}: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn json(&self, args: &[&str]) -> Value {
        let out = self.ok(args);
        serde_json::from_str(&out).unwrap_or_else(|e| panic!("ptyro {args:?}: {e}\n{out}"))
    }

    fn info(&self, s: &str) -> Value {
        self.json(&["status", s, "--json"])["session"].clone()
    }

    fn until(&self, what: &str, f: impl Fn() -> bool) {
        let deadline = Instant::now() + WAIT;
        while !f() {
            assert!(Instant::now() < deadline, "never: {what}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// A session someone started structured before that was removed (2026-11-17) and left dormant:
/// it resumes in its agent's own terminal UI, in the same conversation.
#[test]
fn a_dormant_structured_session_from_before_resumes_in_its_own_ui() {
    let mut w = World::new();
    w.ok(&["new", "-d", "-n", "h1", "--agent", "claude"]);
    w.ok(&["send", "h1", "work 0.1 remember-me", "--wait-ready", "--wait", "--timeout", "60s"]);
    let conv = w.info("h1")["conversation"].as_str().unwrap().to_owned();
    w.ok(&["hibernate", "h1"]);
    w.until("dormant", || w.info("h1")["state"]["t"] == "dormant");
    w.d.stop();
    // As an older ptyro left it: launched over the agent's protocol.
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        let store = ptyro_store::Store::open(&w.d.paths.data.join("ptyro.db")).unwrap();
        let mut r =
            store.dormant().await.unwrap().into_iter().find(|r| r.name == "h1").expect("h1");
        r.launch.get_or_insert_with(|| serde_json::json!({}))["structured"] = "stream-json".into();
        store.save_session(r);
        store.flush().await.unwrap();
    });
    w.d.restart().unwrap();
    w.ok(&["resume", "h1"]);
    let deadline = Instant::now() + WAIT;
    let screen = loop {
        let t = w.ok(&["read", "h1"]);
        if t.contains("resumed=true") {
            break t;
        }
        assert!(Instant::now() < deadline, "never resumed in its own UI:\n{t}");
        std::thread::sleep(Duration::from_millis(100));
    };
    assert!(screen.contains(&format!("session={conv}")), "{screen}");
    let i = w.info("h1");
    assert!(i["structured"].is_null(), "{i:#}");
    assert_eq!(i["conversation"], conv.as_str());
}
