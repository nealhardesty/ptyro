//! KB6.2 and KB6.3 (SPEC §25.6.6, §10.1a): a GitHub account as a source, and a repository
//! cloned as a project, over a real daemon and a fake `gh` (`ptyro fake-gh`).
//!
//! - `ptyro ingest gh:OWNER` lists the account, skips archived repositories, forks, empty ones
//!   and one that is a project of yours, clones the rest shallow and reads them; a repository is
//!   cloned again only when its default branch's head moved; `--only` and `--except` pick.
//! - Each failure says its kind (network, sign-in, access, stalled); a clone that writes nothing
//!   is stopped; three network failures in a row stop the pass.
//! - `ptyro project clone` clones a repository as a project, pinned, and the knowledge base drops
//!   its shallow copy for your checkout.
//! - An account removed while it clones leaves nothing behind; an ingest again that names no
//!   repository keeps what it was given (`--all` starts again); two clones into one folder: the
//!   second is refused, and never takes the first's away.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

mod kbkit;
use kbkit::*;

fn git(dir: &Path, args: &[&str]) -> String {
    let out = std::process::Command::new("git")
        .current_dir(dir)
        .args(["-c", "init.defaultBranch=main", "-c", "commit.gpgsign=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "T")
        .env("GIT_AUTHOR_EMAIL", "t@example.com")
        .env("GIT_COMMITTER_NAME", "T")
        .env("GIT_COMMITTER_EMAIL", "t@example.com")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A world with a fake `gh` on the daemon's PATH, its state in `gh`.
struct Gh {
    w: World,
    gh: PathBuf,
    _bin: tempfile::TempDir,
}

impl Gh {
    fn new(more: &[(&str, &str)]) -> Self {
        let bin = tempfile::Builder::new().prefix("ptyro-kb6-").tempdir().unwrap();
        let root = ptyro_core::os::canonicalize(bin.path()).unwrap();
        ptyro_testkit::program::program(
            &root.join("bin"),
            "gh",
            &format!("exec \"{BIN}\" fake-gh \"$@\""),
        );
        let gh = root.join("state");
        std::fs::create_dir_all(gh.join("accounts")).unwrap();
        let path = ptyro_testkit::program::path_with(&root.join("bin"));
        let gs = gh.to_string_lossy().into_owned();
        let mut env = vec![("PATH", path.as_str()), ("PTYRO_FAKE_GH", gs.as_str())];
        env.extend_from_slice(more);
        let config = format!(
            "{}[profiles.work]\nclaude = \"~/.claude-work\"\n[worktrees]\nfetch = false\n",
            agents("")
        );
        let w = World::with_env(&config, "/bin/sh", &env);
        Self { w, gh, _bin: bin }
    }

    /// A repository `owner/name` on the fake GitHub, its README saying `word`: its head.
    fn remote(&self, owner: &str, name: &str, word: &str) -> String {
        let work = self.gh.join("work").join(owner).join(name);
        std::fs::create_dir_all(&work).unwrap();
        git(&work, &["init", "-q"]);
        std::fs::write(work.join("README.md"), format!("# {name}\n\nIt keeps the {word}.\n"))
            .unwrap();
        git(&work, &["add", "."]);
        git(&work, &["commit", "-q", "-m", "First"]);
        let bare = self.gh.join("remotes").join(owner).join(format!("{name}.git"));
        std::fs::create_dir_all(bare.parent().unwrap()).unwrap();
        git(&self.gh, &["clone", "-q", "--bare", &work.to_string_lossy(), &bare.to_string_lossy()]);
        git(&work, &["rev-parse", "HEAD"])
    }

    /// A new commit on `owner/name`'s default branch, its README saying `word`: the new head.
    fn push(&self, owner: &str, name: &str, word: &str) -> String {
        let work = self.gh.join("work").join(owner).join(name);
        std::fs::write(work.join("README.md"), format!("# {name}\n\nIt keeps the {word}.\n"))
            .unwrap();
        git(&work, &["commit", "-q", "-am", "Again"]);
        let bare = self.gh.join("remotes").join(owner).join(format!("{name}.git"));
        git(&work, &["push", "-q", &bare.to_string_lossy(), "main"]);
        git(&work, &["rev-parse", "HEAD"])
    }

    /// What `gh api graphql` lists for `owner`.
    fn account(&self, owner: &str, nodes: &[Value]) {
        let text = serde_json::to_string(nodes).unwrap();
        std::fs::write(self.gh.join("accounts").join(format!("{owner}.json")), text).unwrap();
    }

    fn put(&self, file: &str, text: &str) {
        std::fs::write(self.gh.join(file), text).unwrap();
    }

    /// The `gh repo clone` calls made so far, of `owner/name`.
    fn clones(&self, full: &str) -> usize {
        let log = std::fs::read_to_string(self.gh.join("calls.log")).unwrap_or_default();
        log.lines().filter(|l| l.starts_with(&format!("repo clone {full} "))).count()
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.gh.join("calls.log")).unwrap_or_default()
    }

    fn roots(&self) -> Vec<Value> {
        self.w.json(&["kb", "ls", "--json"]).as_array().unwrap().clone()
    }

    fn root(&self, name: &str) -> Option<Value> {
        self.roots().into_iter().find(|r| r["name"] == name)
    }

    /// Wait until every root of the account (`github.com/owner` and its repositories) has had
    /// its pass, and `done` holds of the roots.
    async fn settled(&self, what: &str, done: impl Fn(&[Value]) -> bool) -> Vec<Value> {
        let deadline = Instant::now() + WAIT * 3;
        loop {
            let roots = self.roots();
            let busy = roots.iter().any(|r| r["state"] == "syncing" || !r["progress"].is_null());
            if !busy && done(&roots) {
                return roots;
            }
            assert!(
                Instant::now() < deadline,
                "{what}: {roots:#?}\n{}\n{}",
                self.calls(),
                self.w.log("knowledge base")
            );
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    /// The titles `ptyro recall` finds for `query`.
    fn found(&self, query: &str) -> Vec<String> {
        let hits = self.w.json(&["recall", "--json", "--here", query]);
        hits.as_array()
            .unwrap()
            .iter()
            .map(|h| h["title"].as_str().unwrap_or_default().to_owned())
            .collect()
    }

    fn repos_dir(&self) -> PathBuf {
        self.w.d.home.path().join("data/kb/repos")
    }

    /// A command, started and not waited for.
    fn start(&self, args: &[&str]) -> std::process::Child {
        let home = self.w.home();
        let mut cmd = self.w.d.cmd();
        cmd.args(args).env("HOME", &home).current_dir(&home);
        cmd.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap()
    }

    /// Wait until the fake GitHub is cloning `name` (made `slow-NAME`).
    async fn cloning(&self, name: &str) {
        let deadline = Instant::now() + WAIT;
        while !self.gh.join(format!("started-{name}")).exists() {
            assert!(Instant::now() < deadline, "{name} is never cloned: {}", self.calls());
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

/// What a command that was started said, once it ended (stopped after a while if it doesn't).
fn ended(mut c: std::process::Child) -> (bool, String) {
    let deadline = Instant::now() + WAIT * 3;
    while c.try_wait().unwrap().is_none() {
        if Instant::now() > deadline {
            let _ = c.kill();
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let o = c.wait_with_output().unwrap();
    let said =
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    (o.status.success(), said)
}

/// A root's `options.github` field, as `kb ls --json` shows it.
fn github(root: &Value, field: &str) -> Value {
    root["options"]["github"][field].clone()
}

/// A repository as GitHub lists it.
fn node(owner: &str, name: &str, head: Option<&str>) -> Value {
    json!({
        "name": name,
        "isArchived": false,
        "isFork": false,
        "url": format!("https://github.com/{owner}/{name}"),
        "defaultBranchRef": head.map(|h| json!({"name": "main", "target": {"oid": h}})),
    })
}

fn with(mut v: Value, key: &str) -> Value {
    v[key] = json!(true);
    v
}

fn names(roots: &[Value]) -> Vec<String> {
    let mut v: Vec<String> = roots.iter().map(|r| r["name"].as_str().unwrap().to_owned()).collect();
    v.sort();
    v
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_is_listed_cloned_read_and_cloned_again_only_when_its_head_moved() {
    let g = Gh::new(&[]);
    let home = g.w.home();
    let app = g.remote("acme", "app", "zqwombat");
    let mine = g.remote("acme", "mine", "zqotter");
    g.account(
        "acme",
        &[
            node("acme", "app", Some(&app)),
            with(node("acme", "old", Some("1111")), "isArchived"),
            with(node("acme", "theirs", Some("2222")), "isFork"),
            node("acme", "empty", None),
            node("acme", "mine", Some(&mine)),
        ],
    );
    // `mine` is a project of yours already: read from your checkout, never cloned.
    let checkout = home.join("src/mine");
    std::fs::create_dir_all(checkout.parent().unwrap()).unwrap();
    let from = g.gh.join("remotes/acme/mine.git");
    git(&home, &["clone", "-q", &from.to_string_lossy(), &checkout.to_string_lossy()]);
    git(&checkout, &["remote", "set-url", "origin", "git@github.com:acme/mine.git"]);
    let o = g.w.cli(&["project", "add", &checkout.to_string_lossy()]);
    assert!(o.status.success(), "{o:?}");

    let said = g.w.out(&["ingest", "gh:acme", "--profile", "work"]);
    assert!(said.contains("github.com/acme"), "{said}");
    let roots = g
        .settled("the account is read", |r| {
            r.iter().any(|x| x["name"] == "acme/app" && x["files"].as_u64() > Some(0))
        })
        .await;
    assert_eq!(names(&roots), ["acme/app", "github.com/acme", "mine"], "{roots:#?}");
    let account = g.root("github.com/acme").unwrap();
    assert_eq!(account["kind"], "account");
    assert_eq!(account["profile"], "work");
    let note = account["error"].as_str().unwrap_or_default();
    assert!(note.contains("1 archived") && note.contains("1 fork"), "{account:#}");
    assert!(note.contains("read from your checkout: mine"), "{account:#}");
    let repo = g.root("acme/app").unwrap();
    assert_eq!(repo["profile"], "work", "a repository is its account's profile's");
    assert!(g.repos_dir().join("acme/app/README.md").is_file());
    assert_eq!(g.found("zqwombat"), ["README.md"]);
    // Cloned once, shallow; nothing else was.
    assert_eq!(g.clones("acme/app"), 1, "{}", g.calls());
    assert!(g.calls().contains("--depth 1"), "{}", g.calls());
    // The account's name is given as it is (`-F` would make `@x` a file and `123` a number).
    assert!(g.calls().contains(" -f owner=acme "), "{}", g.calls());
    assert_eq!(github(&repo, "cloned"), json!(app), "{repo:#}");
    for other in ["acme/old", "acme/theirs", "acme/empty", "acme/mine"] {
        assert_eq!(g.clones(other), 0, "{other}: {}", g.calls());
    }

    // Listed again with the head where it was: not cloned again.
    let o = g.w.cli(&["kb", "sync", "github.com/acme"]);
    assert!(o.status.success(), "{o:?}");
    let lists = || g.calls().lines().filter(|l| l.starts_with("api graphql")).count();
    g.settled("listed again", |_| lists() == 2).await;
    assert_eq!(g.clones("acme/app"), 1, "{}", g.calls());

    // Its head moved: cloned again, and what it says now is found.
    let moved = g.push("acme", "app", "zqbadger");
    g.account("acme", &[node("acme", "app", Some(&moved)), node("acme", "mine", Some(&mine))]);
    assert!(g.w.cli(&["kb", "sync", "github.com/acme"]).status.success());
    g.settled("cloned again", |_| g.clones("acme/app") == 2).await;
    let deadline = Instant::now() + WAIT;
    while g.found("zqbadger").is_empty() {
        assert!(Instant::now() < deadline, "the new head is never read");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    assert!(g.found("zqwombat").is_empty(), "what the old head said is gone");

    // Removing the account drops its repositories and their clones.
    let o = g.w.cli(&["kb", "rm", "github.com/acme", "--yes"]);
    assert!(o.status.success(), "{o:?}");
    g.settled("removed", |r| {
        !r.iter().any(|x| x["name"] == "acme/app" || x["name"] == "github.com/acme")
    })
    .await;
    assert!(!g.repos_dir().join("acme").exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn only_and_except_pick_and_a_repository_left_out_goes() {
    let g = Gh::new(&[]);
    let a = g.remote("beta", "a", "zqalpha");
    let b = g.remote("beta", "b", "zqbravo");
    let c = g.remote("beta", "c", "zqcharlie");
    g.account(
        "beta",
        &[node("beta", "a", Some(&a)), node("beta", "b", Some(&b)), node("beta", "c", Some(&c))],
    );
    let o = g.w.cli(&["ingest", "gh:beta", "--only", "a,c"]);
    assert!(o.status.success(), "{o:?}");
    let roots = g
        .settled("only a and c", |r| {
            r.iter().filter(|x| x["files"].as_u64() > Some(0)).count() == 2
        })
        .await;
    assert_eq!(names(&roots), ["beta/a", "beta/c", "github.com/beta"]);
    assert_eq!(g.clones("beta/b"), 0);

    // The same account again, from every repository but `a`: `c` stays, `b` comes, `a` goes
    // with its clone.
    let o = g.w.cli(&["ingest", "gh:beta", "--all", "--except", "a"]);
    assert!(o.status.success(), "{o:?}");
    let roots = g
        .settled("all but a", |r| {
            names(r) == ["beta/b", "beta/c", "github.com/beta"]
                && r.iter().all(|x| x["kind"] == "account" || x["files"].as_u64() > Some(0))
        })
        .await;
    assert!(!g.repos_dir().join("beta/a").exists(), "{roots:#?}");
    assert!(g.found("zqalpha").is_empty());
    assert_eq!(g.clones("beta/c"), 1, "c was not cloned twice: {}", g.calls());

    // `kb rm` of one repository leaves it out from then on.
    let o = g.w.cli(&["kb", "rm", "beta/b", "--yes"]);
    assert!(o.status.success(), "{o:?}");
    g.settled("b left out", |r| !r.iter().any(|x| x["name"] == "beta/b")).await;
    assert!(g.w.cli(&["kb", "sync", "github.com/beta"]).status.success());
    tokio::time::sleep(Duration::from_millis(500)).await;
    let roots = g.settled("listed again", |_| true).await;
    assert_eq!(names(&roots), ["beta/c", "github.com/beta"]);

    // Ingested again naming no repository: what it was given stays (`b` stays out).
    let o = g.w.cli(&["ingest", "gh:beta"]);
    assert!(o.status.success(), "{o:?}");
    let roots = g.settled("ingested again", |_| true).await;
    assert_eq!(names(&roots), ["beta/c", "github.com/beta"], "{}", g.calls());
    let account = g.root("github.com/beta").unwrap();
    assert_eq!(github(&account, "except"), json!(["a", "b"]), "{account:#}");
    assert_eq!(g.clones("beta/b"), 1, "{}", g.calls());

    // Its listing lags behind GitHub: the head it cloned is the one kept, not the one listed.
    g.account(
        "beta",
        &[
            node("beta", "a", Some(&a)),
            node("beta", "b", Some(&b)),
            node("beta", "c", Some("0000")),
        ],
    );
    assert!(g.w.cli(&["kb", "sync", "github.com/beta"]).status.success());
    g.settled("c cloned again", |_| g.clones("beta/c") == 2).await;
    assert_eq!(github(&g.root("beta/c").unwrap(), "cloned"), json!(c));

    // `--all` starts again from every repository.
    let o = g.w.cli(&["ingest", "gh:beta", "--all"]);
    assert!(o.status.success(), "{o:?}");
    let roots = g
        .settled("every one", |r| r.iter().filter(|x| x["files"].as_u64() > Some(0)).count() == 3)
        .await;
    assert_eq!(names(&roots), ["beta/a", "beta/b", "beta/c", "github.com/beta"]);

    // Options that only an account takes, or that it doesn't.
    let o = g.w.cli(&["ingest", "docs", "--only", "a"]);
    assert!(!o.status.success());
    let o = g.w.cli(&["ingest", "gh:beta", "--name", "x"]);
    assert!(!o.status.success());
    assert!(!g.w.cli(&["ingest", "docs", "--all"]).status.success());
}

#[tokio::test(flavor = "multi_thread")]
async fn each_failure_says_its_kind_and_three_network_failures_stop_the_pass() {
    let g = Gh::new(&[("PTYRO_TEST_GH_STALL_MS", "1500")]);
    let heads: Vec<String> =
        ["n1", "n2", "n3", "n4"].iter().map(|n| g.remote("gamma", n, "zqnet")).collect();
    let mut nodes: Vec<Value> = ["n1", "n2", "n3", "n4"]
        .iter()
        .zip(&heads)
        .map(|(n, h)| node("gamma", n, Some(h)))
        .collect();
    // `gone` has no remote: GitHub says it can't be resolved (access).
    nodes.insert(0, node("gamma", "gone", Some("3333")));
    g.account("gamma", &nodes);
    for n in ["n1", "n2", "n3", "n4"] {
        g.put(&format!("fail-{n}"), "error connecting to api.github.com\n");
    }
    // Repositories that failed: said, and the command fails.
    let o = g.w.cli(&["ingest", "gh:gamma"]);
    let said =
        format!("{}{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr));
    assert!(!o.status.success() && said.contains("network:"), "{said}");
    let roots = g
        .settled("the pass stops", |r| {
            r.iter().find(|x| x["name"] == "github.com/gamma").is_some_and(|a| {
                a["error"].as_str().is_some_and(|e| e.contains("network failures in a row"))
            })
        })
        .await;
    let err = |name: &str| -> String {
        roots
            .iter()
            .find(|r| r["name"] == name)
            .map_or(String::new(), |r| r["error"].as_str().unwrap_or_default().to_owned())
    };
    assert!(err("gamma/gone").starts_with("access:"), "{roots:#?}");
    for n in ["gamma/n1", "gamma/n2", "gamma/n3"] {
        assert!(err(n).starts_with("network:"), "{n}: {roots:#?}");
    }
    assert_eq!(g.clones("gamma/n4"), 0, "the pass stopped before n4: {}", g.calls());

    // A clone that writes nothing is stopped, and says so.
    let s = g.remote("delta", "slow", "zqsloth");
    g.account("delta", &[node("delta", "slow", Some(&s))]);
    g.put("stall-slow", "");
    let started = Instant::now();
    let o = g.w.cli(&["ingest", "gh:delta"]);
    assert!(!o.status.success(), "{o:?}");
    let roots = g
        .settled("stalled", |r| {
            r.iter().any(|x| {
                x["name"] == "delta/slow"
                    && x["error"].as_str().is_some_and(|e| e.starts_with("stalled:"))
            })
        })
        .await;
    assert!(started.elapsed() < WAIT, "{roots:#?}");
    assert!(!g.repos_dir().join("delta/slow").exists());

    // An account GitHub has none of (renamed, deleted, mistyped) says so.
    std::fs::remove_file(g.gh.join("stall-slow")).unwrap();
    let said = g.w.out(&["ingest", "gh:nobody"]);
    assert!(said.contains("no account nobody on GitHub (renamed or deleted?)"), "{said}");

    // Not signed in: the account says the fix.
    g.put("list-fails", "To get started with GitHub CLI, please run:  gh auth login\n");
    g.account("eps", &[]);
    let o = g.w.cli(&["ingest", "gh:eps"]);
    assert!(String::from_utf8_lossy(&o.stderr).contains("profile login default gh"), "{o:?}");
    g.settled("sign-in", |r| {
        r.iter().any(|x| {
            x["name"] == "github.com/eps"
                && x["state"] == "error"
                && x["error"].as_str().is_some_and(|e| {
                    e.starts_with("sign-in:") && e.contains("ptyro profile login default gh")
                })
        })
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_repository_cloned_as_a_project_is_read_from_the_checkout_and_its_copy_goes() {
    let g = Gh::new(&[]);
    let home = g.w.home();
    let app = g.remote("acme", "app", "zqheron");
    g.account("acme", &[node("acme", "app", Some(&app))]);
    assert!(g.w.cli(&["ingest", "gh:acme", "--profile", "work"]).status.success());
    g.settled("read", |r| {
        r.iter().any(|x| x["name"] == "acme/app" && x["files"].as_u64() > Some(0))
    })
    .await;
    assert!(g.repos_dir().join("acme/app").is_dir());

    // Where it would go, and as whom: the account's profile.
    let into = home.join("code");
    let plan = g.w.out(&["project", "clone", "acme/app", "--into", "~/code", "--dry-run"]);
    assert!(plan.contains(&into.join("app").to_string_lossy().into_owned()), "{plan}");
    assert!(plan.contains("work"), "{plan}");

    let said = g.w.out(&["project", "clone", "acme/app", "--into", "~/code"]);
    assert!(said.contains("cloned acme/app"), "{said}");
    let checkout = into.join("app");
    assert!(checkout.join(".git").exists(), "{said}");
    let projects = g.w.json(&["project", "ls", "--json"]);
    let p = projects.as_array().unwrap().iter().find(|p| p["slug"] == "app").cloned();
    assert_eq!(p.as_ref().and_then(|p| p["pin"].as_str()), Some("work"), "{projects:#}");
    // A full clone, not a shallow one.
    assert_eq!(git(&checkout, &["rev-parse", "--is-shallow-repository"]), "false");

    // The knowledge base reads the checkout, and the shallow copy went.
    let roots = g.settled("the copy goes", |r| !r.iter().any(|x| x["name"] == "acme/app")).await;
    assert!(roots.iter().any(|r| r["name"] == "app" && r["kind"] == "project"), "{roots:#?}");
    assert!(!g.repos_dir().join("acme/app").exists());
    // Listed again, it is not cloned back: it is your project now.
    assert!(g.w.cli(&["kb", "sync", "github.com/acme"]).status.success());
    tokio::time::sleep(Duration::from_millis(500)).await;
    g.settled("listed again", |_| true).await;
    assert!(g.root("acme/app").is_none());
    assert_eq!(g.clones("acme/app"), 2, "the KB's clone and yours: {}", g.calls());

    // Cloning where something is already refuses, saying how to add it instead.
    let o = g.w.cli(&["project", "clone", "acme/app", "--into", "~/code"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("project add"), "{o:?}");
    // Not a repository at all.
    let o = g.w.cli(&["project", "clone", "nonsense"]);
    assert!(!o.status.success());
    // Never an option to git.
    let o = g.w.cli(&["project", "clone", "--", "--upload-pack=touch x:y/z"]);
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("isn't a repository"), "{o:?}");

    // Two clones into one folder at once: the second is refused, the first's stays whole.
    let lib = g.remote("acme", "lib", "zqlynx");
    g.put("slow-lib", "1500");
    let first = g.start(&["project", "clone", "acme/lib", "--into", "~/race"]);
    g.cloning("lib").await;
    let second = g.start(&["project", "clone", "acme/lib", "--into", "~/race"]);
    let (ok2, said2) = ended(second);
    let (ok1, said1) = ended(first);
    assert!(ok1 && !ok2, "first: {said1}\nsecond: {said2}");
    assert!(said2.contains("is there already"), "{said2}");
    assert_eq!(git(&home.join("race/lib"), &["rev-parse", "HEAD"]), lib);
    std::fs::remove_file(g.gh.join("slow-lib")).unwrap();

    // Pinned to no profile, whatever account the knowledge base reads it for.
    let plan =
        g.w.out(&["project", "clone", "acme/lib", "--into", "~/solo", "--no-pin", "--dry-run"]);
    assert!(plan.contains("not pinned"), "{plan}");
    assert!(
        !g.w.cli(&["project", "clone", "acme/lib", "--pin", "work", "--no-pin"]).status.success()
    );
    let said = g.w.out(&["project", "clone", "acme/lib", "--into", "~/solo", "--no-pin"]);
    assert!(said.contains("cloned acme/lib"), "{said}");
    let projects = g.w.json(&["project", "ls", "--json"]);
    let solo = home.join("solo/lib");
    let p = projects.as_array().unwrap().iter().find(|p| p["root"] == json!(solo)).cloned();
    assert!(p.as_ref().is_some_and(|p| p["pin"].is_null()), "{projects:#}");

    // A project the knowledge base doesn't read is no reason not to clone it.
    assert!(g.w.cli(&["config", "set", "kb.projects", "false"]).status.success());
    // (Once the daemon has it: the projects' own roots go.)
    g.settled("projects not read", |r| !r.iter().any(|x| x["kind"] == "project")).await;
    assert!(g.w.cli(&["kb", "sync", "github.com/acme"]).status.success());
    g.settled("cloned for the knowledge base again", |r| {
        r.iter().any(|x| x["name"] == "acme/app" && x["files"].as_u64() > Some(0))
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_account_removed_while_it_clones_leaves_nothing_behind() {
    let g = Gh::new(&[]);
    let s1 = g.remote("zeta", "s1", "zqsnail");
    let s2 = g.remote("zeta", "s2", "zqslug");
    g.account("zeta", &[node("zeta", "s1", Some(&s1)), node("zeta", "s2", Some(&s2))]);
    g.put("slow-s1", "2000");
    let ingest = g.start(&["ingest", "gh:zeta"]);
    g.cloning("s1").await;
    let o = g.w.cli(&["kb", "rm", "github.com/zeta", "--yes"]);
    assert!(o.status.success(), "{o:?}");
    let _ = ended(ingest);
    let zeta = |r: &Value| r["name"].as_str().is_some_and(|n| n.contains("zeta"));
    let deadline = Instant::now() + WAIT;
    loop {
        let roots = g.roots();
        if !roots.iter().any(zeta) && !g.repos_dir().join("zeta").exists() {
            break;
        }
        assert!(Instant::now() < deadline, "{roots:#?}\n{}", g.calls());
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    // Nothing comes back: the pass stopped, and `s2` was never cloned.
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert!(!g.roots().iter().any(zeta), "{:#?}", g.roots());
    assert!(!g.repos_dir().join("zeta").exists());
    assert_eq!(g.clones("zeta/s2"), 0, "{}", g.calls());
}
