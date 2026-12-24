//! What the end-to-end tests share, moved here only where the files had the very same code. Each
//! file keeps its own constructors, its config and the helpers that differ. (The knowledge
//! base's tests share `kbkit`.)
#![allow(dead_code)]

use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use futures::StreamExt;
use ptyro_client::Client;
use ptyro_core::session::{SessionInfo, SpawnSpec};
use ptyro_protocol::{Reply, Request};
use ptyro_testkit::TempDaemon;
use ptyro_testkit::headless::{Report, Script};
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Message;

pub const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
const WAIT: Duration = Duration::from_secs(30);

/// A daemon in a home of its own. Each file has its constructors.
pub struct World {
    pub home: tempfile::TempDir,
    pub d: TempDaemon,
}

impl World {
    pub fn home(&self) -> PathBuf {
        ptyro_core::os::canonicalize(self.home.path()).unwrap()
    }

    pub fn cli(&self, args: &[&str]) -> Output {
        self.d.cmd().args(args).env("HOME", self.home()).current_dir(self.home()).output().unwrap()
    }
}

/// More ways to drive a [`World`], for the files that use them. A file whose own `ok`, `git` or
/// `tui` differs defines it on `World`, and that one is called instead.
pub trait Drive {
    fn ok(&self, args: &[&str]) -> String;
    fn json(&self, args: &[&str]) -> Value;
    fn git(&self, dir: &Path, args: &[&str]) -> String;
    fn tui(&self, args: &[&str]) -> Script;
    fn wait_screen(&self, s: &str, needle: &str) -> String;
}

impl Drive for World {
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

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .env("HOME", self.home())
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_DIR")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn tui(&self, args: &[&str]) -> Script {
        let mut argv = vec![BIN.to_owned()];
        argv.extend(args.iter().map(|a| (*a).to_owned()));
        let mut s = Script::new(argv)
            .size(110, 24)
            .timeout(8.0)
            .env("HOME", &self.home().to_string_lossy());
        for (k, v) in self.d.env() {
            s = s.env(&k, &v);
        }
        s
    }

    fn wait_screen(&self, s: &str, needle: &str) -> String {
        let deadline = Instant::now() + WAIT;
        loop {
            let t = self.ok(&["read", s]);
            if t.contains(needle) {
                return t;
            }
            assert!(Instant::now() < deadline, "{s} never showed {needle:?}:\n{t}");
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

/// A fake machine (`PTYRO_TEST_SETUP`): a ptyro home, a `$HOME`, and the fake's directory with
/// its `world.json`. Each file has its constructor and its environment.
pub struct Machine {
    pub dir: tempfile::TempDir,
}

impl Machine {
    pub fn fake(&self) -> PathBuf {
        self.dir.path().join("fake")
    }
}

/// `cmd` run with `input` on stdin.
pub fn fed(mut cmd: Command, input: &str) -> Output {
    let mut child =
        cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

/// What a command said, on both outputs.
pub fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// `ptyro serve`, ended with the test.
pub struct Serve {
    pub child: Child,
    pub port: u16,
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

pub fn free_port() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}

pub type Ws = WebSocketStream<TcpStream>;

pub async fn next_json(ws: &mut Ws) -> Option<Value> {
    loop {
        match ws.next().await? {
            Ok(Message::Text(t)) => return serde_json::from_str(t.as_str()).ok(),
            Ok(Message::Binary(b)) => return serde_json::from_slice(&b).ok(),
            Ok(Message::Close(_)) | Err(_) => return None,
            Ok(_) => {}
        }
    }
}

pub fn session<'a>(list: &'a Value, name: &str) -> &'a Value {
    list["sessions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == name)
        .unwrap_or_else(|| panic!("no {name} in {list}"))
}

/// A script standing in for ssh: whatever it's asked, it bridges to the daemon whose variables
/// are in `env` (written once that daemon runs).
pub fn fake_ssh(dir: &Path, name: &str, env: &Path) -> PathBuf {
    ptyro_testkit::program::program(
        dir,
        name,
        &format!("exec env $(cat '{}') PTYRO_NO_AUTOSPAWN=1 '{BIN}' proxy", env.display()),
    )
}

/// The daemon `d`'s variables, for the "ssh" to it (`laptopN.env` is `ssh-to-laptopN`'s).
pub fn write_env(path: &Path, d: &TempDaemon) {
    let line: Vec<String> = d.env().into_iter().map(|(k, v)| format!("{k}={v}")).collect();
    std::fs::write(path, line.join(" ")).unwrap();
}

pub async fn get(c: &Client, name: &str) -> SessionInfo {
    match c.request(Request::Get { addr: name.into() }).await.unwrap() {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

pub async fn spawn(c: &Client, spec: SpawnSpec) -> SessionInfo {
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { info } => info,
        other => panic!("{other:?}"),
    }
}

pub async fn listed(c: &Client) -> Vec<SessionInfo> {
    match c.request(Request::List).await.unwrap() {
        Reply::Sessions { sessions } => sessions,
        other => panic!("{other:?}"),
    }
}

pub async fn run(s: Script) -> Report {
    ptyro_testkit::headless::run(s).await.expect("headless run")
}
