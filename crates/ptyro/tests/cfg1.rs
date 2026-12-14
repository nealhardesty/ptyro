//! CFG1 end-to-end tests (ROADMAP CFG1): the settings panel in a real terminal against a live
//! daemon, and `ptyro config get|set|unset|list|add|rm` on the same files.

use std::path::Path;
use std::process::Output;
use std::time::Duration;

use ptyro_testkit::TempDaemon;

/// `work/app` as `--json` spells it (`work\\\\app` on Windows).
const WORK_APP: &str = if cfg!(windows) { "work\\\\app" } else { "work/app" };
const BIN: &str = env!("CARGO_BIN_EXE_ptyro");

const MINE: &str = "# my settings\n[ui]\nmouse = false # I use my terminal's selection\n\n[daemon]\nscrollback_lines = 5000\n";

fn git(dir: &Path, args: &[&str]) {
    let ok = std::process::Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "git {args:?}");
}

fn text(o: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr))
}

/// The panel is `C-q C`: a switch, a choice, a number and a list are changed from it. The file
/// keeps its comments and the rest, and the running daemon uses the new list at once.
#[tokio::test]
async fn the_panel_changes_a_switch_a_choice_a_number_and_a_list_and_the_daemon_uses_them() {
    let home = tempfile::Builder::new().prefix("ptyro-cfg1-").tempdir().unwrap();
    let h = ptyro_core::os::canonicalize(home.path()).unwrap();
    let hs = h.to_string_lossy().into_owned();
    // A repository under a folder discovery doesn't look in yet.
    let work = h.join("work/app");
    std::fs::create_dir_all(&work).unwrap();
    git(&work, &["init", "-q", "-b", "main"]);
    let d = TempDaemon::start_with(BIN, &[("HOME", hs.as_str())], Some(MINE)).unwrap();
    // What the first run and the TUI's project picker find (`Discover`, rescanned).
    async fn discover(d: &TempDaemon) -> String {
        let c = d.client().await.unwrap();
        match c.request(ptyro_protocol::Request::Discover { refresh: true }).await.unwrap() {
            ptyro_protocol::Reply::Paths { paths } => format!("{paths:?}"),
            other => panic!("{other:?}"),
        }
    }
    assert!(!discover(&d).await.contains(WORK_APP), "not found under the default folders");

    let mut s = ptyro_testkit::headless::Script::new(vec![BIN.to_owned()])
        .size(120, 36)
        .timeout(60.0)
        .env("HOME", &hs);
    for (k, v) in d.env() {
        s = s.env(&k, &v);
    }
    let r = ptyro_testkit::headless::run(
        s.send_when("▾ main", "\x11C")
            // The panel; ⏎ moves to the settings. Down to `clock` and ⏎ turns it off.
            .send_when("Settings — your config", "\rjjjjjj\r")
            // A choice: search for `on_stop`, ⏎ opens its list, pick `stay`. (Found by name, not
            // by counting rows: a new option above it would move it.)
            .send_when("ui.clock = off", "/on_stop\r\rj\r")
            // A number: search for it, jump there, and step it.
            .send_when("ui.on_stop = stay", "/sidebar_width\r+")
            // A list: search, jump, ⏎ opens the box on the current value; clear it and retype.
            .send_when("ui.sidebar_width = 31", "/discover.roots\r\r\x15~/work, ~/play\r")
            .until("discover.roots = ~/work, ~/play"),
    )
    .await
    .unwrap();
    assert!(r.screen.contains("discover.roots = ~/work, ~/play"), "{}", r.screen);

    let file = std::fs::read_to_string(d.paths.config.join("config.toml")).unwrap();
    // Changed.
    assert!(file.contains("clock = false"), "{file}");
    assert!(file.contains("on_stop = \"stay\""), "{file}");
    assert!(file.contains("sidebar_width = 31"), "{file}");
    assert!(file.contains("roots = [\"~/work\", \"~/play\"]"), "{file}");
    // Kept: the comments, the order, the values it didn't touch.
    assert!(
        file.starts_with("# my settings\n[ui]\nmouse = false # I use my terminal's selection\n"),
        "{file}"
    );
    assert!(file.contains("[daemon]\nscrollback_lines = 5000\n"), "{file}");
    // The running daemon reloaded the file and uses the new folders.
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !discover(&d).await.contains(WORK_APP) {
        assert!(
            std::time::Instant::now() < deadline,
            "the daemon never used the new discover.roots"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// `config set` and friends: checked, commented files kept, the reason for a refusal, the way
/// the setting applies, and a repository's own file with `--project`.
#[tokio::test]
async fn config_get_set_unset_list_add_and_rm_on_the_command_line() {
    let home = tempfile::Builder::new().prefix("ptyro-cfg1-").tempdir().unwrap();
    let h = ptyro_core::os::canonicalize(home.path()).unwrap();
    let hs = h.to_string_lossy().into_owned();
    let repo = h.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("a"), "a").unwrap();
    git(&repo, &["add", "a"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    let d = TempDaemon::start_with(BIN, &[("HOME", hs.as_str())], Some(MINE)).unwrap();
    let ptyro = |args: &[&str]| d.cmd().args(args).current_dir(&repo).output().unwrap();
    let file = || std::fs::read_to_string(d.paths.config.join("config.toml")).unwrap();

    // set: the file keeps its comments; the note says when it applies.
    let o = ptyro(&["config", "set", "ui.theme", "ptyro-light"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("applies at once"), "{}", text(&o));
    assert!(
        file().contains("theme = \"ptyro-light\"")
            && file().contains("# I use my terminal's selection"),
        "{}",
        file()
    );
    // get: the bare value, for scripts; --explain says why.
    assert_eq!(
        String::from_utf8_lossy(&ptyro(&["config", "get", "ui.theme"]).stdout),
        "ptyro-light\n"
    );
    let o = ptyro(&["config", "get", "ui.theme", "--explain"]);
    assert!(
        text(&o).contains("default: ptyro-dark") && text(&o).contains("your config line"),
        "{}",
        text(&o)
    );
    assert_eq!(String::from_utf8_lossy(&ptyro(&["config", "get", "ui.mouse"]).stdout), "false\n");
    assert_eq!(
        String::from_utf8_lossy(&ptyro(&["config", "get", "ui.clock"]).stdout),
        "true\n",
        "the default, when nothing sets it"
    );
    // A refusal says why and writes nothing.
    let before = file();
    for (args, why) in [
        (vec!["config", "set", "ui.sidebar_width", "3"], "outside 12 to 120"),
        (vec!["config", "set", "ui.on_stop", "never"], "isn't one of next, stay"),
        (vec!["config", "set", "ui.thme", "x"], "Did you mean ui.theme"),
        (vec!["config", "set", "ui.theme", "nonesuch"], "isn't one of ptyro-dark"),
        (vec!["config", "set", "scripts.setup", "x"], "-p ."),
    ] {
        let o = ptyro(&args);
        assert!(!o.status.success() && text(&o).contains(why), "{args:?}: {}", text(&o));
    }
    assert_eq!(file(), before);
    // A restart-only setting says so.
    let o = ptyro(&["config", "set", "notifications.callback.listen", "127.0.0.1:7591"]);
    assert!(
        text(&o).contains("needs a daemon restart") && text(&o).contains("ptyro daemon restart"),
        "{}",
        text(&o)
    );
    // A list and a command from several words.
    assert!(ptyro(&["config", "set", "discover.roots", "~/a", "~/b"]).status.success());
    assert!(file().contains("roots = [\"~/a\", \"~/b\"]"), "{}", file());
    assert!(
        ptyro(&["config", "set", "notifications.desktop_command", "--", "notify", "-t", "{title}"])
            .status
            .success()
    );
    // list --changed and --json.
    let o = ptyro(&["config", "list", "--changed"]);
    let shown = text(&o);
    assert!(
        shown.contains("ui.theme")
            && shown.contains("← your config")
            && !shown.contains("ui.sidebar "),
        "{shown}"
    );
    let o = ptyro(&["config", "list", "daemon", "--json"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(
        v["settings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s["key"] == "daemon.scrollback_lines" && s["origin"] == "user"),
        "{v}"
    );
    // unset puts it back.
    assert!(ptyro(&["config", "unset", "ui.theme"]).status.success());
    assert!(!file().contains("theme"), "{}", file());
    // Every key is listed, the defaults too; one is unbound with `none`, and unset puts it back.
    let o = ptyro(&["config", "list", "keys"]);
    let shown = text(&o);
    assert!(
        shown.contains("keys after the prefix")
            && shown.contains("keys in the sidebar")
            && shown.lines().any(|l| l.starts_with("  d ")
                && l.contains("app.detach")
                && l.contains("(default)")),
        "{shown}"
    );
    assert_eq!(
        String::from_utf8_lossy(&ptyro(&["config", "get", "keys.d"]).stdout),
        "app.detach\n"
    );
    let o = ptyro(&["config", "set", "keys.d", "none"]);
    assert!(o.status.success() && text(&o).contains("unbound"), "{}", text(&o));
    assert!(file().contains("d = \"none\"") && file().contains("# my settings"), "{}", file());
    assert_eq!(String::from_utf8_lossy(&ptyro(&["config", "get", "keys.d"]).stdout), "none\n");
    let o = ptyro(&["config", "list", "keys", "--changed"]);
    let shown = text(&o);
    assert!(
        shown.contains("← unbound (default: app.detach)") && !shown.contains("(default)\n"),
        "{shown}"
    );
    let o = ptyro(&["config", "set", "keys.q", "palette"]);
    assert!(text(&o).contains("q ran prefix.send"), "names what the key ran: {}", text(&o));
    assert!(ptyro(&["config", "unset", "keys.d", "keys.q"]).status.success());
    assert!(!file().contains("[keys]") || !file().contains("none"), "{}", file());
    assert!(ptyro_core::config::Config::parse(&file()).unwrap().keys.is_empty(), "{}", file());
    // An unknown action is refused, with nothing written.
    let before = file();
    let o = ptyro(&["config", "set", "keys.d", "no.such.action"]);
    assert!(!o.status.success() && file() == before, "{}", text(&o));
    // An agent, a binding and a service are added whole, and removed.
    assert!(
        ptyro(&["config", "add", "agents", "aider", "command=aider --model sonnet"])
            .status
            .success()
    );
    assert!(ptyro(&["config", "add", "keys", "x", "value=session.next"]).status.success());
    assert!(
        ptyro(&["config", "add", "notifications.sinks", "type=ntfy", "url=https://ntfy.sh/me"])
            .status
            .success()
    );
    let o = ptyro(&["config", "add", "notifications.sinks", "type=slack"]);
    assert!(text(&o).contains("needs its webhook"), "{}", text(&o));
    let o = ptyro(&["config", "add", "agents", "bad", "dangerous=maybe"]);
    assert!(!o.status.success(), "{}", text(&o));
    let c = ptyro_core::config::Config::parse(&file()).unwrap();
    assert!(
        c.agents.contains_key("aider")
            && c.keys["x"] == "session.next"
            && c.notifications.sinks.len() == 1
    );
    assert!(ptyro(&["config", "rename", "agents", "aider", "pair"]).status.success());
    assert!(ptyro(&["config", "rm", "-y", "agents", "pair"]).status.success());
    assert!(ptyro(&["config", "rm", "-y", "notifications.sinks", "0"]).status.success());
    assert!(ptyro(&["config", "unset", "keys.x"]).status.success());
    let c = ptyro_core::config::Config::parse(&file()).unwrap();
    assert!(
        c.agents.is_empty() && c.keys.is_empty() && c.notifications.sinks.is_empty(),
        "{}",
        file()
    );
    assert!(file().starts_with("# my settings\n"), "comments survived all of it: {}", file());

    // The repository's settings: --project goes to .ptyro.local.toml; --shared to .ptyro.toml.
    assert!(ptyro(&["project", "add", "."]).status.success());
    let o = ptyro(&["config", "set", "scripts.setup", "make deps", "--project", "."]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("trust"), "scripts changing asks for trust again: {}", text(&o));
    let local = std::fs::read_to_string(repo.join(".ptyro.local.toml")).unwrap();
    assert!(local.contains("setup = \"make deps\""), "{local}");
    assert!(
        std::fs::read_to_string(repo.join(".git/info/exclude"))
            .unwrap()
            .contains(".ptyro.local.toml")
    );
    let o = ptyro(&["config", "set", "project.base", "origin/main", "--project", ".", "--shared"]);
    assert!(o.status.success() && text(&o).contains("committed"), "{}", text(&o));
    assert!(
        std::fs::read_to_string(repo.join(".ptyro.toml"))
            .unwrap()
            .contains("base = \"origin/main\"")
    );
    assert_eq!(
        String::from_utf8_lossy(
            &ptyro(&["config", "get", "scripts.setup", "--project", "."]).stdout
        ),
        "make deps\n"
    );
    let o = ptyro(&["config", "list", "scripts", "--project", ".", "--changed"]);
    assert!(text(&o).contains("← .ptyro.local.toml"), "{}", text(&o));
    // Agents can't be set in a repository.
    let o = ptyro(&["config", "add", "agents", "x", "--project", "."]);
    assert!(!o.status.success(), "{}", text(&o));
    // Its profile is its pin, which the daemon keeps: no file is written, and `project pin`
    // and `config` agree.
    assert!(ptyro(&["config", "add", "profiles", "work"]).status.success());
    let local = std::fs::read_to_string(repo.join(".ptyro.local.toml")).unwrap();
    // (The daemon reads the new profile as the file changes.)
    let mut o = ptyro(&["config", "set", "project.profile", "work", "-p", "."]);
    for _ in 0..50 {
        if o.status.success() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
        o = ptyro(&["config", "set", "project.profile", "work", "-p", "."]);
    }
    assert!(o.status.success() && text(&o).contains("run as work"), "{}", text(&o));
    assert_eq!(std::fs::read_to_string(repo.join(".ptyro.local.toml")).unwrap(), local);
    assert!(!std::fs::read_to_string(repo.join(".ptyro.toml")).unwrap().contains("profile"));
    let o = ptyro(&["project", "show", ".", "--json"]);
    assert!(text(&o).contains("\"pin\": \"work\""), "{}", text(&o));
    assert_eq!(
        String::from_utf8_lossy(&ptyro(&["config", "get", "project.profile", "-p", "."]).stdout),
        "work\n"
    );
    let o = ptyro(&["config", "get", "project.profile", "-p", ".", "--explain"]);
    assert!(text(&o).contains("from:    ptyro (project pin)"), "{}", text(&o));
    let o = ptyro(&["config", "set", "project.profile", "nope", "-p", "."]);
    assert!(!o.status.success() && text(&o).contains("nope"), "{}", text(&o));
    let o = ptyro(&["config", "unset", "project.profile", "-p", "."]);
    assert!(o.status.success() && text(&o).contains("unpinned"), "{}", text(&o));
    assert!(ptyro(&["config", "get", "project.profile", "-p", "."]).stdout.is_empty());
    // Without a project there is none to pin.
    let o = ptyro(&["config", "set", "project.profile", "work"]);
    assert!(!o.status.success() && text(&o).contains("-p ."), "{}", text(&o));
    // `-p .` is the repository you're in for every command, not the daemon's directory.
    let o = ptyro(&["wt", "ls", "-p", ".", "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    assert!(text(&o).contains("@root"), "{}", text(&o));
    let o = ptyro(&["ls", "-p", ".", "--json"]);
    assert!(o.status.success(), "{}", text(&o));
    // The schema, for tools.
    let o = ptyro(&["config", "schema"]);
    let v: serde_json::Value = serde_json::from_slice(&o.stdout).unwrap();
    assert!(
        v["settings"].as_array().unwrap().len() > 100
            && v["sections"].as_array().unwrap().len() >= 14
    );
}

/// A key a removed feature had (SPEC §13.8; `PTYRO_TEST_RETIRED` retires a test's own key) keeps
/// an old config loading: the daemon starts, `config check` and the doctor name it with the
/// command that takes it out, and that command does, keeping the rest of the file. A typo in a
/// live key is still an error.
#[test]
fn a_retired_key_loads_is_reported_and_unset_removes_it() {
    const OLD: &str = "# mine\n[ui]\nmouse = false\n\n[retired_for_tests]\nold = 1\n";
    let knob = [("PTYRO_TEST_RETIRED", "1")];
    let d = TempDaemon::start_with(BIN, &knob, Some(OLD)).unwrap();
    let run = |args: &[&str]| d.cmd().env("PTYRO_TEST_RETIRED", "1").args(args).output().unwrap();
    let check = run(&["config", "check"]);
    assert!(check.status.success(), "{}", text(&check));
    assert!(
        text(&check).contains("retired_for_tests is no longer used")
            && text(&check).contains("`ptyro config unset retired_for_tests`"),
        "{}",
        text(&check)
    );
    let json: serde_json::Value =
        serde_json::from_slice(&run(&["config", "check", "--json"]).stdout).unwrap();
    assert_eq!(
        (json["ok"].as_bool(), json["retired"][0]["key"].as_str()),
        (Some(true), Some("retired_for_tests"))
    );
    let doctor: serde_json::Value =
        serde_json::from_slice(&run(&["doctor", "--quick", "--json"]).stdout).unwrap();
    let found = doctor
        .as_array()
        .or_else(|| doctor["checks"].as_array())
        .expect("the doctor's checks")
        .iter()
        .find(|c| c["name"] == "config retired")
        .cloned()
        .expect("the doctor names it");
    assert_eq!(
        (found["level"].as_str(), found["data"]["retired"].as_str()),
        (Some("warn"), Some("retired_for_tests"))
    );

    let unset = run(&["config", "unset", "retired_for_tests"]);
    assert!(unset.status.success(), "{}", text(&unset));
    let after = std::fs::read_to_string(d.paths.config.join("config.toml")).unwrap();
    assert!(
        !after.contains("retired_for_tests")
            && after.contains("mouse = false")
            && after.contains("# mine"),
        "{after}"
    );
    let check = run(&["config", "check"]);
    assert!(!text(&check).contains("retired_for_tests"), "{}", text(&check));

    std::fs::write(d.paths.config.join("config.toml"), "[ui]\nmousse = false\n").unwrap();
    let typo = run(&["config", "check"]);
    assert!(!typo.status.success() && text(&typo).contains("mousse"), "{}", text(&typo));
}

/// The `.bak-` copies beside `config.toml`.
fn backups(dir: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("config.toml.bak-"))
        .collect()
}

/// `ptyro doctor --fix` makes the config changes its findings name, the file copied aside first
/// (once, private, as it was), and says where; the TUI's health list runs the same command with
/// `--backup`. An ordinary `config set` makes no copy.
#[test]
fn doctor_fix_copies_the_config_aside_and_an_ordinary_change_does_not() {
    const OLD: &str = "# mine\n[ui]\nmouse = false\n\n[retired_for_tests]\nold = 1\n";
    let knob = [("PTYRO_TEST_RETIRED", "1")];
    let d = TempDaemon::start_with(BIN, &knob, Some(OLD)).unwrap();
    let run = |args: &[&str]| d.cmd().env("PTYRO_TEST_RETIRED", "1").args(args).output().unwrap();
    let dir = d.paths.config.clone();

    let fix = run(&["doctor", "--quick", "--fix"]);
    let said = text(&fix);
    let copies = backups(&dir);
    assert_eq!(copies.len(), 1, "{said}");
    assert_eq!(std::fs::read_to_string(&copies[0]).unwrap(), OLD);
    assert!(
        said.contains("$ ptyro config unset retired_for_tests")
            && said.contains(&format!("the file as it was is in {}", copies[0].display())),
        "{said}"
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&copies[0]).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    let now = std::fs::read_to_string(dir.join("config.toml")).unwrap();
    assert!(!now.contains("retired_for_tests") && now.contains("# mine"), "{now}");

    // Nothing left to fix: no second copy.
    let again = run(&["doctor", "--quick", "--fix"]);
    assert!(text(&again).contains("nothing for doctor to change"), "{}", text(&again));
    assert_eq!(backups(&dir).len(), 1);

    // An ordinary change, yours: no copy. The same change as a fix (`--backup`): one more.
    let set = run(&["config", "set", "ui.mouse", "on"]);
    assert!(set.status.success() && !text(&set).contains("as it was"), "{}", text(&set));
    assert_eq!(backups(&dir).len(), 1);
    let set = run(&["config", "set", "ui.mouse", "off", "--backup"]);
    assert!(set.status.success() && text(&set).contains("as it was"), "{}", text(&set));
    assert_eq!(backups(&dir).len(), 2);
}

/// What archives and pair mode (removed 2026-11-17) left in ptyro's records is said by the
/// doctor until the repository has resolved it: an archive whose snapshot ref was deleted, and a
/// main checkout back on its branch, leave the record (and the doctor's report) for good; a
/// checkout still showing the worktree names the files ptyro copied in.
#[test]
fn what_archives_and_pair_mode_left_goes_once_the_repository_resolves_it() {
    let home = tempfile::Builder::new().prefix("ptyro-left-").tempdir().unwrap();
    let h = ptyro_core::os::canonicalize(home.path()).unwrap();
    let repo = h.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("a"), "a").unwrap();
    git(&repo, &["add", "a"]);
    git(&repo, &["commit", "-q", "-m", "init"]);
    git(&repo, &["update-ref", "refs/ptyro/archive/kept", "HEAD"]);
    let mut d = TempDaemon::start_with(BIN, &[], None).unwrap();
    let run = |d: &TempDaemon, args: &[&str]| d.cmd().args(args).output().unwrap();
    assert!(run(&d, &["project", "add", repo.to_str().unwrap()]).status.success());
    let ls: serde_json::Value =
        serde_json::from_slice(&run(&d, &["project", "ls", "--json"]).stdout).unwrap();
    let id = ls[0]["id"].as_str().unwrap().to_owned();
    // The main checkout detached (as pair mode left it), with a file ptyro copied in.
    git(&repo, &["checkout", "-q", "--detach"]);
    std::fs::write(repo.join("copied.txt"), "x").unwrap();
    d.stop();
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let db = d.paths.data.join("ptyro.db");
    rt.block_on(async {
        let store = ptyro_store::Store::open(&db).unwrap();
        let entry = |name: &str| {
            serde_json::json!({ "project": id, "project_slug": "repo", "name": name,
                "branch": name, "snapshot": format!("refs/ptyro/archive/{name}") })
        };
        store
            .kv_set("archive:list".into(), serde_json::json!([entry("kept"), entry("gone")]))
            .await
            .unwrap();
        let pair = serde_json::json!({ "worktree": "w", "orig": "main", "orig_is_branch": true,
            "copied": ["copied.txt", "not-there.txt"] });
        store.kv_set("pairs".into(), serde_json::json!({ id.clone(): pair })).await.unwrap();
        store.flush().await.unwrap();
    });
    d.restart().unwrap();
    let said = text(&run(&d, &["doctor", "--quick"]));
    assert!(
        said.contains("1 worktree(s) archived") && said.contains("refs/ptyro/archive/kept"),
        "{said}"
    );
    assert!(!said.contains("refs/ptyro/archive/gone"), "{said}");
    assert!(said.contains("still shows") && said.contains("copied.txt"), "{said}");
    assert!(said.contains("checkout --force main") && said.contains("its branch main"), "{said}");
    assert!(!said.contains("not-there.txt"), "{said}");
    // Back on its branch: the warning goes, and stays gone.
    git(&repo, &["checkout", "-q", "main"]);
    let said = text(&run(&d, &["doctor", "--quick"]));
    assert!(!said.contains("still shows"), "{said}");
    d.stop();
    rt.block_on(async {
        let store = ptyro_store::Store::open(&db).unwrap();
        assert_eq!(store.kv_get("pairs".into()).await.unwrap(), Some(serde_json::json!({})));
        let list = store.kv_get("archive:list".into()).await.unwrap().unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
    });
}

/// A `[keys]` line bound to an action ptyro no longer has blocks no other change, and its error
/// names the line that removes it; `doctor --fix` takes out every such line, a key with a dot or
/// a quote in it too, and a key of the removed chats' tables; one with an action's old name
/// (`worktree.retitle`) still runs it, so it stays.
#[test]
fn a_key_bound_to_a_removed_action_blocks_nothing_and_doctor_removes_it() {
    const OLD: &str = "[keys]\n\"C-.\" = \"app.backup\"\n\"'\" = \"help.tour\"\n\"chatlist:e\" = \"chat.export\"\n\"nav:E\" = \"worktree.retitle\"\n";
    let d = TempDaemon::start_with(BIN, &[], Some(OLD)).unwrap();
    let run = |args: &[&str]| d.cmd().args(args).output().unwrap();
    let file = || std::fs::read_to_string(d.paths.config.join("config.toml")).unwrap();
    let check = run(&["config", "check"]);
    assert!(
        !check.status.success() && text(&check).contains("`ptyro config unset keys.C-.`"),
        "{}",
        text(&check)
    );
    let set = run(&["config", "set", "ui.mouse", "off"]);
    assert!(set.status.success(), "{}", text(&set));
    // A change that makes a problem of its own is still refused.
    let bad = run(&["config", "set", "keys.d", "no.such.action"]);
    assert!(!bad.status.success(), "{}", text(&bad));

    let fix = run(&["doctor", "--quick", "--fix"]);
    let now = file();
    assert!(
        !now.contains("app.backup")
            && !now.contains("help.tour")
            && !now.contains("chatlist")
            && now.contains("worktree.retitle"),
        "{}\n{now}",
        text(&fix)
    );
    assert!(now.contains("mouse = false"), "{now}");
    let check = run(&["config", "check"]);
    assert!(check.status.success(), "{}", text(&check));

    // A removed command says so, whatever follows it, and starts nothing.
    for argv in [&["pad", "add", "-"][..], &["inbox", "--json"], &["cs", "ls"]] {
        let o = run(argv);
        assert!(
            o.status.code() == Some(2) && text(&o).contains("was removed on 2026-11-17"),
            "{argv:?}: {}",
            text(&o)
        );
    }
    let ls = run(&["list", "--json"]);
    assert_eq!(String::from_utf8_lossy(&ls.stdout).trim(), "[]", "{}", text(&ls));
}
