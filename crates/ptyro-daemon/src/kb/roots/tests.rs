use std::process::Command;

use ptyro_core::kb::{ChunkKind, KbChunk, KbItem, KbRootInfo};
use ptyro_protocol::{Reply, Request};
use ptyro_store::kb::ItemFilter;

use super::super::requests::tests::{ask, daemon, search};
use super::*;

fn put(dir: &Path, rel: &str, text: impl AsRef<[u8]>) -> PathBuf {
    let p = dir.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    p
}

/// A file's time moves on even where the clock is coarse.
fn put_later(dir: &Path, rel: &str, text: &str) {
    let p = put(dir, rel, text);
    let later = std::time::SystemTime::now() + Duration::from_secs(2);
    std::fs::File::options().write(true).open(p).unwrap().set_modified(later).unwrap();
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "init.defaultBranch=main", "-c", "commit.gpgsign=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn spec(path: &Path) -> RootSpec {
    RootSpec { path: path.to_string_lossy().into_owned(), ..RootSpec::default() }
}

async fn ingest(d: &Arc<Daemon>, spec: RootSpec) -> (KbRootInfo, KbPlan) {
    let said = match ask(d, Request::KbIngest { spec, machine: None }).await.unwrap() {
        Reply::KbIngested { root, plan } => (root, plan),
        r => panic!("{r:?}"),
    };
    d.kb_idle().await;
    said
}

async fn sync(d: &Arc<Daemon>, roots: &[&str]) -> u32 {
    let roots = roots.iter().map(|r| (*r).to_owned()).collect();
    let n = match ask(d, Request::KbSync { roots, machine: None, confirm_removal: false })
        .await
        .unwrap()
    {
        Reply::KbSynced { roots, .. } => roots,
        r => panic!("{r:?}"),
    };
    d.kb_idle().await;
    n
}

async fn roots(d: &Arc<Daemon>) -> Vec<KbRootInfo> {
    match ask(d, Request::KbRoots { machine: None, profile: None }).await.unwrap() {
        Reply::KbRoots { roots } => roots,
        r => panic!("{r:?}"),
    }
}

/// The files kept, by their paths inside their roots.
async fn files(d: &Arc<Daemon>) -> Vec<String> {
    let f = ItemFilter { kinds: vec![ItemKind::File], ..ItemFilter::default() };
    let mut rels: Vec<String> =
        d.kb_db().unwrap().list(f).await.unwrap().into_iter().filter_map(|i| i.rel).collect();
    rels.sort();
    rels
}

async fn item(d: &Arc<Daemon>, path: &Path) -> Option<(KbItem, Vec<KbChunk>)> {
    let db = d.kb_db().unwrap();
    let item = db.item_by_uri(file_uri(path)).await.unwrap()?;
    let chunks = db.chunks(item.id.clone(), 0, 0).await.unwrap();
    Some((item, chunks))
}

/// What a search finds, as each hit's item's path or title.
async fn found(d: &Arc<Daemon>, query: &str) -> Vec<String> {
    match ask(d, search(query)).await.unwrap() {
        Reply::KbHits { hits, .. } => hits.into_iter().filter_map(|h| h.title).collect(),
        r => panic!("{r:?}"),
    }
}

fn canon(t: &tempfile::TempDir) -> PathBuf {
    ptyro_core::os::canonicalize(t.path()).unwrap()
}

const LIMITER: &str = "/**\n * Limits how many requests one client may make in a minute.\n */\nexport class RateLimiter {}\n";

#[tokio::test]
async fn a_folder_is_read_by_its_tiers_and_kept_current() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\nmax_file = '4KiB'\n");
    let dir = canon(&home).join("handbook");
    put(&dir, "docs/DeployGuide.md", "# Deploying\n\nPush the tag and wait for the pelican.\n");
    put(&dir, "src/RateLimiter.ts", LIMITER);
    put(&dir, "data.json", "{\"walrus\": 1}");
    put(&dir, ".env", "TOKEN=abc123def456ghi\n");
    put(&dir, "certs/server.pem", "-----BEGIN CERTIFICATE-----\n");
    put(&dir, "logo.png", b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    put(&dir, "big.md", "# Big\n\n".to_owned() + &"lots of ostrich text\n".repeat(400));
    put(&dir, "node_modules/x/index.js", "// A comment in a dependency nobody wrote here.\n");
    put(&dir, ".cache/notes.md", "# hidden heron\n");
    let keys: String = (0..30).map(|i| format!("API_TOKEN=abc{i}def456\n")).collect();
    put(&dir, "fixtures.txt", keys);

    let (root, plan) = ingest(&d, spec(&dir)).await;
    assert_eq!((root.root.name.as_str(), root.root.kind), ("handbook", RootKind::Folder));
    assert_eq!((root.root.profile.as_deref(), root.root.project.as_deref()), (None, None));
    assert!(!plan.existing && !plan.git && plan.comments && !plan.code && !plan.commits);
    // (The never list is applied before the count: `.env` and the certificate are not in it.)
    assert_eq!((plan.files, plan.documents, plan.sources), (6, 3, 1), "{plan:?}");
    assert_eq!(plan.line(), "6 files: 3 documents, 1 source file (comments)");

    // The path of every text file under the size limit; never the keys, the binary, the
    // hidden folder, the dependency, the big one or the file of credentials.
    assert_eq!(files(&d).await, ["data.json", "docs/DeployGuide.md", "src/RateLimiter.ts"]);
    let skipped: Vec<(String, String)> =
        d.kb_skipped().into_iter().map(|s| (s.uri, s.why)).collect();
    let why = |name: &str| {
        skipped.iter().find(|(u, _)| u.ends_with(name)).map(|(_, w)| w.as_str()).unwrap_or("")
    };
    assert!(why("big.md").contains("too big"), "{skipped:?}");
    assert!(why("fixtures.txt").contains("credentials"), "{skipped:?}");
    assert_eq!(skipped.len(), 2, "{skipped:?}");

    // A heading, a comment and a file's name are each found.
    assert_eq!(found(&d, "pelican").await, ["docs/DeployGuide.md"]);
    assert_eq!(found(&d, "requests one client").await, ["src/RateLimiter.ts"]);
    assert_eq!(found(&d, "rate limiter").await, ["src/RateLimiter.ts"]);
    assert_eq!(found(&d, "deploy guide").await, ["docs/DeployGuide.md"]);
    assert!(found(&d, "ostrich").await.is_empty() && found(&d, "heron").await.is_empty());
    assert!(found(&d, "dependency nobody").await.is_empty());
    let (it, chunks) = item(&d, &dir.join("src/RateLimiter.ts")).await.unwrap();
    assert_eq!((it.writer, it.root.as_deref()), (Writer::File, Some(root.root.id.as_str())));
    assert_eq!(
        chunks.iter().map(|c| c.kind).collect::<Vec<_>>(),
        [ChunkKind::Path, ChunkKind::Comment]
    );
    assert_eq!(chunks[1].anchor.as_deref(), Some("L1-L3"));
    assert_eq!(chunks[1].heading.as_deref(), Some("export class RateLimiter {}"));
    let listed = &roots(&d).await[0];
    assert_eq!((listed.files, listed.commits, listed.root.state), (3, 0, RootState::Ok));
    assert!(listed.root.synced_ms.is_some() && listed.progress.is_none());

    // Nothing changed: a pass reads nothing. Then a change, a rename and a deletion.
    let before = item(&d, &dir.join("data.json")).await.unwrap().0.ingested_ms;
    assert_eq!(sync(&d, &["handbook"]).await, 1);
    assert_eq!(item(&d, &dir.join("data.json")).await.unwrap().0.ingested_ms, before);
    put_later(
        &dir,
        "docs/DeployGuide.md",
        "# Deploying\n\nPush the tag and wait for the toucan.\n",
    );
    std::fs::rename(dir.join("src/RateLimiter.ts"), dir.join("src/Throttle.ts")).unwrap();
    std::fs::remove_file(dir.join("data.json")).unwrap();
    sync(&d, &[]).await;
    assert_eq!(files(&d).await, ["docs/DeployGuide.md", "src/Throttle.ts"]);
    assert!(found(&d, "pelican").await.is_empty());
    assert_eq!(found(&d, "toucan").await, ["docs/DeployGuide.md"]);
    assert_eq!(found(&d, "requests one client").await, ["src/Throttle.ts"]);

    // The same path again is that root, with the options given: code, and only the sources.
    let mut again = spec(&dir.join("src"));
    again.options.code = Some(true);
    let (same, plan) = ingest(&d, again).await;
    assert!(plan.existing && same.root.id == root.root.id && same.root.options.code.is_none());
    let mut again = spec(&dir);
    again.options =
        RootOptions { code: Some(true), include: vec!["src".into()], ..RootOptions::default() };
    let (same, plan) = ingest(&d, again).await;
    assert!(plan.existing && plan.code, "{plan:?}");
    assert_eq!(same.root.options.include, ["src"]);
    assert_eq!(files(&d).await, ["src/Throttle.ts"]);
    let (_, chunks) = item(&d, &dir.join("src/Throttle.ts")).await.unwrap();
    assert_eq!(
        chunks.iter().map(|c| c.kind).collect::<Vec<_>>(),
        [ChunkKind::Path, ChunkKind::Comment, ChunkKind::Code]
    );
    assert_eq!(found(&d, "export class").await, ["src/Throttle.ts"]);

    // Its folder gone: missing, and what was read of it stays until it is back or removed.
    let aside = canon(&home).join("elsewhere");
    std::fs::rename(&dir, &aside).unwrap();
    sync(&d, &[]).await;
    let r = &roots(&d).await[0];
    assert_eq!((r.root.state, r.files), (RootState::Missing, 1));
    assert!(d.kb_status().await.failing[0].starts_with("handbook: "), "{:?}", d.kb_status().await);
    assert!(d.kb_doctor().await.unwrap().contains("; 1 root (handbook: "));
    std::fs::rename(&aside, &dir).unwrap();
    sync(&d, &[]).await;
    assert_eq!(roots(&d).await[0].root.state, RootState::Ok);

    // Removed: it asks first, then every item of it goes, and the root.
    let e = ask(&d, Request::KbRemove { root: "handbook".into(), confirmed: false, machine: None })
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::NeedsConfirmation);
    assert!(e.message.contains("1 file(s)") && e.message.contains(ptyro_core::removal::KB_ROOT));
    let gone =
        ask(&d, Request::KbRemove { root: "handbook".into(), confirmed: true, machine: None })
            .await;
    assert!(matches!(gone, Ok(Reply::KbRemoved { items: 1, chunks: 3, .. })), "{gone:?}");
    d.kb_idle().await;
    assert!(roots(&d).await.is_empty() && files(&d).await.is_empty());
    let e = ask(&d, Request::KbRemove { root: "handbook".into(), confirmed: true, machine: None })
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::NotFound);
}

#[tokio::test]
async fn what_is_refused_and_one_file_alone() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home);
    std::fs::create_dir_all(d.paths.data.join("worktrees")).unwrap();
    for (path, why) in [
        (dir.join("nope"), "No such file"),
        (PathBuf::from("relative/path"), "not a whole path"),
        (d.kb_own_dir().join("worktrees"), "ptyro's own folder"),
    ] {
        let e = ask(&d, Request::KbIngest { spec: spec(&path), machine: None }).await.unwrap_err();
        assert!(e.message.contains(why), "{}: {}", path.display(), e.message);
    }
    put(&dir, ".ssh/config", "Host x\n");
    let e = ask(&d, Request::KbIngest { spec: spec(&dir.join(".ssh")), machine: None })
        .await
        .unwrap_err();
    assert!(e.message.contains("never read"), "{}", e.message);
    let mut other = spec(&dir);
    other.profile = Some("nobody".into());
    assert_eq!(
        ask(&d, Request::KbIngest { spec: other, machine: None }).await.unwrap_err().code,
        ErrorCode::NotFound
    );

    // A file by itself is a root; under a name, for one profile, about a project.
    let file = put(&dir, "notes/Plan.md", "# Plan\n\nShip the marmot on Friday.\n");
    let mut one = spec(&file);
    (one.name, one.profile, one.project) =
        (Some("plan".into()), Some("work".into()), Some("feeder".into()));
    let (root, plan) = ingest(&d, one.clone()).await;
    assert_eq!((root.root.kind, plan.files, plan.documents), (RootKind::File, 1, 1));
    assert_eq!(root.project_name.as_deref(), Some("feeder"));
    let (it, _) = item(&d, &file).await.unwrap();
    assert_eq!(
        (it.profile.as_deref(), it.project.as_deref(), it.rel.as_deref()),
        (Some("work"), Some("p1"), Some("Plan.md"))
    );
    // The wall: another profile's agent neither finds it nor sees the root.
    for (profile, sees) in [("work", 1), ("home", 0)] {
        let wall = KbScope { profile: Some(profile.into()), ..KbScope::default() };
        assert_eq!(d.kb_roots(Some(&wall), true).await.unwrap().len(), sees, "{profile}");
        let q = ptyro_core::kb::search::KbSearch { query: "marmot".into(), ..Default::default() };
        assert_eq!(d.kb_search(q, Some(&wall)).await.unwrap().hits.len(), sees, "{profile}");
    }
    // A name is one root's; another profile needs the root removed first.
    let other = put(&dir, "notes/Other.md", "# Other\n");
    let mut clash = spec(&other);
    clash.name = Some("plan".into());
    assert_eq!(
        ask(&d, Request::KbIngest { spec: clash, machine: None }).await.unwrap_err().code,
        ErrorCode::Conflict
    );
    one.profile = Some("home".into());
    let e = ask(&d, Request::KbIngest { spec: one, machine: None }).await.unwrap_err();
    assert!(e.message.contains("ptyro kb rm plan"), "{}", e.message);

    // `--once`: read now, and not by the pass that looks at every root; by name it is.
    let mut once = spec(&other);
    once.options.once = true;
    ingest(&d, once).await;
    assert_eq!(sync(&d, &[]).await, 1, "only the plan");
    assert_eq!(sync(&d, &["Other.md"]).await, 1);
    let e = ask(
        &d,
        Request::KbSync { roots: vec!["nope".into()], machine: None, confirm_removal: false },
    )
    .await
    .unwrap_err();
    assert!(e.message.contains("plan"), "{}", e.message);
    // (1.60) Asked of this machine by its word, it is this machine's; a machine that isn't
    // linked is said, with the ones there are.
    let here =
        ask(&d, Request::KbRoots { machine: Some("here".into()), profile: None }).await.unwrap();
    assert!(matches!(here, Reply::KbRoots { roots } if roots.len() == 2), "this machine's own");
    let e = ask(&d, Request::KbRoots { machine: Some("laptop9".into()), profile: None })
        .await
        .unwrap_err();
    assert_eq!(e.code, ErrorCode::NotFound);
    assert!(e.message.contains("no linked machine is called \"laptop9\""), "{}", e.message);
}

#[tokio::test]
async fn a_repository_by_gits_own_list_with_its_commits() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("repo");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    put(&dir, ".gitignore", "target/\n*.log\n");
    put(&dir, "README.md", "# Feeder\n\nIt feeds the capybara.\n");
    put(
        &dir,
        "src/retry.rs",
        "/// Waits longer after every failed try, up to a minute.\nfn backoff() {}\n",
    );
    put(
        &dir,
        "src/again.rs",
        "/// Waits longer after every failed try, up to a minute.\nfn backoff_again() {}\n",
    );
    put(&dir, "target/debug/build.rs", "/// Generated by the build, ignored by git.\nfn x() {}\n");
    put(&dir, "run.log", "ignored\n");
    git(&dir, &["add", "."]);
    git(
        &dir,
        &[
            "commit",
            "-q",
            "-m",
            "Feed the capybara",
            "-m",
            "It was hungry: see the narwhal ticket.",
        ],
    );
    put(&dir, "untracked.md", "# Draft\n\nNot added yet, not ignored: the quokka.\n");

    let (root, plan) = ingest(&d, spec(&dir)).await;
    assert!(plan.git && plan.commits, "{plan:?}");
    assert_eq!(
        files(&d).await,
        [".gitignore", "README.md", "src/again.rs", "src/retry.rs", "untracked.md"]
    );
    assert_eq!(found(&d, "quokka").await, ["untracked.md"]);
    assert!(found(&d, "generated by the build").await.is_empty());
    // A comment two files repeat is stored once.
    assert_eq!(found(&d, "waits longer after every failed").await, ["src/again.rs"]);
    // The commit: its message, the files it changed, its time.
    assert_eq!(found(&d, "narwhal").await, ["Feed the capybara"]);
    let db = d.kb_db().unwrap();
    let commits = db
        .list(ItemFilter { kinds: vec![ItemKind::Commit], ..ItemFilter::default() })
        .await
        .unwrap();
    assert_eq!(commits.len(), 1);
    let c = &commits[0];
    assert!(c.uri.starts_with(&format!("commit://{}/", root.root.id)) && c.uri.len() > 60);
    assert_eq!(c.files, [".gitignore", "README.md", "src/again.rs", "src/retry.rs"]);
    assert!(c.started_ms.is_some_and(|t| t > 1_600_000_000_000));
    let chunks = db.chunks(c.id.clone(), 0, 0).await.unwrap();
    assert_eq!(
        chunks.iter().map(|c| c.kind).collect::<Vec<_>>(),
        [ChunkKind::Message, ChunkKind::Path]
    );
    let listed = &roots(&d).await[0];
    assert_eq!((listed.files, listed.commits), (5, 1));
    let head = listed.root.head.clone().unwrap();
    assert!(c.uri.ends_with(&head));

    // Only the new commits afterwards; a side branch's are not the history.
    git(&dir, &["add", "untracked.md"]);
    git(&dir, &["commit", "-q", "-m", "Add the quokka draft for the wombat"]);
    git(&dir, &["checkout", "-q", "-b", "side"]);
    put(&dir, "side.md", "# Side\n");
    git(&dir, &["add", "side.md"]);
    git(&dir, &["commit", "-q", "-m", "A side branch's okapi"]);
    // (Read as checked out: commits still come from the default branch.)
    super::super::search::tests::set_config(
        &d,
        "[kb]\nprojects = false\ndefault_branch_only = false\n",
    );
    sync(&d, &["repo"]).await;
    let listed = &roots(&d).await[0];
    assert_eq!((listed.files, listed.commits), (6, 2));
    assert_ne!(listed.root.head.as_deref(), Some(head.as_str()));
    assert!(found(&d, "okapi").await.is_empty());
    assert_eq!(found(&d, "wombat").await, ["Add the quokka draft for the wombat"]);

    // Commits switched off: they go, and come back when it is on again.
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\ncommits = false\n");
    sync(&d, &[]).await;
    let listed = &roots(&d).await[0];
    assert_eq!((listed.commits, listed.root.head.as_deref()), (0, None));
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\n");
    sync(&d, &[]).await;
    assert_eq!(roots(&d).await[0].commits, 2);
}

#[tokio::test]
async fn projects_are_roots_by_themselves() {
    let home = tempfile::tempdir().unwrap();
    let t = tempfile::tempdir().unwrap();
    // (The project `feeder` is at the daemon's own folder here: its data directory is in it.)
    let d = daemon(&t, "");
    let project = canon(&t);
    put(&project, "README.md", "# Feeder\n\nIt feeds the axolotl.\n");
    put(
        &project,
        "src/lib.rs",
        "/// Counts what the feeder has left in its hopper.\nfn left() {}\n",
    );
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    let all = roots(&d).await;
    assert_eq!(all.len(), 1);
    let r = &all[0];
    assert_eq!((r.root.name.as_str(), r.root.kind), ("feeder", RootKind::Project));
    assert_eq!((r.root.project.as_deref(), r.root.profile.as_deref()), (Some("p1"), None));
    // Nothing of ptyro's own data directory (`kb.db` is in it).
    assert_eq!(files(&d).await, ["README.md", "src/lib.rs"]);
    assert_eq!(found(&d, "axolotl").await, ["README.md"]);
    let (it, _) = item(&d, &project.join("README.md")).await.unwrap();
    assert_eq!(it.project.as_deref(), Some("p1"));
    // Again: nothing new. Not removed by hand, and a path inside it is that root.
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.len(), 1);
    let e = ask(&d, Request::KbRemove { root: "feeder".into(), confirmed: true, machine: None })
        .await
        .unwrap_err();
    assert!(e.message.contains("kb.projects"), "{}", e.message);
    let (same, plan) = ingest(&d, spec(&project.join("src"))).await;
    assert!(plan.existing && same.root.id == r.root.id);

    // The project's own file: its switches narrow, and `code` may be switched on.
    put_later(
        &project,
        ".ptyro.toml",
        "[knowledge]\ncomments = false\ncode = true\nexclude = ['README.md']\n",
    );
    sync(&d, &[]).await;
    assert_eq!(files(&d).await, [".ptyro.toml", "src/lib.rs"]);
    let (_, chunks) = item(&d, &project.join("src/lib.rs")).await.unwrap();
    assert_eq!(
        chunks.iter().map(|c| c.kind).collect::<Vec<_>>(),
        [ChunkKind::Path, ChunkKind::Code]
    );

    // Pinned to a profile: read again as that profile's.
    d.registry.locked().projects[0].pin = Some("work".into());
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    let all = roots(&d).await;
    assert_eq!((all.len(), all[0].root.profile.as_deref()), (1, Some("work")));
    assert_ne!(all[0].root.id, r.root.id);
    let (it, _) = item(&d, &project.join("src/lib.rs")).await.unwrap();
    assert_eq!(it.profile.as_deref(), Some("work"));

    // A folder ingested by hand stays whatever the projects do.
    let dir = canon(&home).join("docs");
    put(&dir, "a.md", "# A\n\nthe ibis\n");
    ingest(&d, spec(&dir)).await;
    // Kept out by its own file: the root goes, with what was read.
    put_later(&project, ".ptyro.toml", "[knowledge]\nenabled = false\n");
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.iter().map(|r| r.root.name.as_str()).collect::<Vec<_>>(), ["docs"]);
    assert_eq!(files(&d).await, ["a.md"]);
    // Back, then `kb.projects` off: gone again.
    std::fs::remove_file(project.join(".ptyro.toml")).unwrap();
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.len(), 2);
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\n");
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.len(), 1);
    // The project removed from ptyro: its root goes too.
    super::super::search::tests::set_config(&d, "");
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.len(), 2);
    d.registry.locked().projects.clear();
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(roots(&d).await.len(), 1);
}

#[tokio::test]
async fn a_pass_that_was_interrupted_is_carried_on_and_a_turn_has_a_project_looked_at() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("half");
    for n in 0..40 {
        put(&dir, &format!("doc{n}.md"), format!("# Doc {n}\n\nthe gecko number {n}\n"));
    }
    // As a restart leaves it: the root is there and `syncing`, some of its files are read.
    let db = d.kb_db().unwrap();
    let root = KbRoot {
        id: new_id(),
        name: "half".into(),
        kind: RootKind::Folder,
        path: dir.to_string_lossy().into_owned(),
        project: Some("p1".into()),
        profile: None,
        options: RootOptions::default(),
        head: None,
        state: RootState::Syncing,
        error: None,
        added_ms: Some(1),
        synced_ms: Some(1),
    };
    db.put_root(root.clone()).await.unwrap();
    d.kb_roots_resume().await;
    d.kb_idle().await;
    assert_eq!(files(&d).await.len(), 40);
    assert_eq!(roots(&d).await[0].root.state, RootState::Ok);
    // Nothing is read twice: a second look writes nothing.
    let before = item(&d, &dir.join("doc7.md")).await.unwrap().0.ingested_ms;
    d.kb_roots_resume().await;
    d.kb_idle().await;
    assert_eq!(item(&d, &dir.join("doc7.md")).await.unwrap().0.ingested_ms, before);

    // A turn's end in the project: looked at once, and not again within five minutes.
    put(&dir, "new.md", "# New\n\nthe agent just wrote the tapir\n");
    d.kb_root_turn(Some("p1"));
    d.kb_roots_turned().await;
    d.kb_idle().await;
    assert_eq!(found(&d, "tapir").await, ["new.md"]);
    put(&dir, "newer.md", "# Newer\n\nthe agent then wrote the vole\n");
    d.kb_root_turn(Some("p1"));
    d.kb_root_turn(Some("another"));
    assert_eq!(*d.kb.roots.turns.locked(), ["another"]);

    // Off: nothing is read, and no pass is asked for.
    super::super::search::tests::set_config(&d, "[kb]\nenabled = false\n");
    assert!(d.kb_roots_sync(&[]).await.is_err());
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
}

#[test]
fn a_listing_takes_what_the_rules_take_up_to_the_cap() {
    let t = tempfile::tempdir().unwrap();
    let dir = ptyro_core::os::canonicalize(t.path()).unwrap();
    for rel in ["a.md", "b.md", "docs/c.md", "docs/d.txt", "src/e.rs", "own/f.md", ".git/config"] {
        put(&dir, rel, "x");
    }
    #[cfg(unix)]
    std::os::unix::fs::symlink("/etc/hosts", dir.join("link.md")).unwrap();
    let root = KbRoot {
        id: "r".into(),
        name: "r".into(),
        kind: RootKind::Folder,
        path: dir.to_string_lossy().into_owned(),
        project: None,
        profile: None,
        options: RootOptions::default(),
        head: None,
        state: RootState::Ok,
        error: None,
        added_ms: None,
        synced_ms: None,
    };
    let opts = |include: &[&str], exclude: &[&str]| Opts {
        tiers: Tiers { comments: true, code: false },
        commits: false,
        include: if include.is_empty() {
            Vec::new()
        } else {
            vec![Never::only(&include.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())]
        },
        exclude: Never::only(&exclude.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()),
        off: false,
    };
    let never = Never::default();
    let rels = |o: &Opts, cap: usize| {
        let l = list(&root, o, &never, &[dir.join("own")], cap, Dating::No).unwrap();
        (l.files.iter().map(|f| f.rel.clone()).collect::<Vec<_>>(), l.total)
    };
    assert_eq!(
        rels(&opts(&[], &[]), 100),
        (
            vec![
                "a.md".into(),
                "b.md".into(),
                "docs/c.md".into(),
                "docs/d.txt".into(),
                "src/e.rs".into()
            ],
            5
        )
    );
    assert_eq!(rels(&opts(&["*.md"], &["docs"]), 100).0, ["a.md", "b.md"]);
    assert_eq!(rels(&opts(&["docs/**"], &[]), 100).0, ["docs/c.md", "docs/d.txt"]);
    // Past the cap: the first ones, and how many there are.
    let (first, total) = rels(&opts(&["*.md"], &[]), 2);
    assert_eq!(first, ["a.md", "b.md"]);
    assert!(total >= 3);
    assert!(
        list(
            &KbRoot { path: "/nonexistent/ptyro".into(), ..root.clone() },
            &opts(&[], &[]),
            &never,
            &[],
            9,
            Dating::No,
        )
        .is_err()
    );
}

/// E3: roots inside one another. The innermost root owns a file, so a project pinned to a
/// profile is behind that profile's wall although a folder around it is read for everyone;
/// and a project that keeps itself out is in no root.
#[tokio::test]
async fn the_innermost_root_owns_a_file_and_a_project_kept_out_is_in_no_root() {
    use super::super::search::tests::set_config;
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let work = canon(&home).join("work");
    let acme = work.join("acme");
    put(&work, "notes.md", "# Notes\n\nthe marmot's own\n");
    put(&acme, "README.md", "# Acme\n\nthe pangolin contract\n");
    put(&acme, "src/lib.rs", "/// Bills the pangolin by the hour.\nfn bill() {}\n");
    let registry = ptyro_store::Registry {
        projects: vec![ptyro_core::model::ProjectInfo {
            id: "p1".into(),
            machine: None,
            slug: "acme".into(),
            root: acme.clone(),
            default_branch: None,
            remote_url: None,
            pin: Some("acme".into()),
            created_ms: 0,
            last_used_ms: None,
            moved_to: None,
        }],
        ..ptyro_store::Registry::default()
    };
    let d = crate::daemon::test_daemon(t.path(), registry);
    const PROFILE: &str = "[profiles.acme]\nlabel = \"acme\"\n";
    set_config(&d, &format!("[kb]\nprojects = false\n{PROFILE}"));
    let whose = async |path: &Path| {
        let (it, _) = item(&d, path).await?;
        let root = d.kb_db().unwrap().root(it.root.clone()?).await.unwrap()?;
        Some((root.name, it.profile, it.id))
    };

    // The folder around it, read for every profile, before the project is a root. (With
    // two profiles and no rule that takes it, it would be held: you place it, KB6.5.)
    ingest(&d, spec(&work)).await;
    place(&d, "work", "all").await;
    assert_eq!(files(&d).await, ["acme/README.md", "acme/src/lib.rs", "notes.md"]);
    let (name, profile, _) = whose(&acme.join("README.md")).await.unwrap();
    assert_eq!((name.as_str(), profile), ("work", None));

    // The project is a root of its own: its files are its, behind its profile's wall.
    set_config(&d, PROFILE);
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    let (name, profile, id) = whose(&acme.join("README.md")).await.unwrap();
    assert_eq!((name.as_str(), profile.as_deref()), ("acme", Some("acme")));
    let (name, profile, _) = whose(&work.join("notes.md")).await.unwrap();
    assert_eq!((name.as_str(), profile), ("work", None));
    let counts: Vec<(String, u64)> =
        roots(&d).await.into_iter().map(|r| (r.root.name, r.files)).collect();
    assert_eq!(counts, [("acme".to_owned(), 2), ("work".to_owned(), 1)]);
    // And they stay its: another pass over both changes nothing and reads nothing again.
    sync(&d, &[]).await;
    sync(&d, &[]).await;
    assert_eq!(whose(&acme.join("README.md")).await.unwrap().2, id);
    let (name, profile, _) = whose(&acme.join("src/lib.rs")).await.unwrap();
    assert_eq!((name.as_str(), profile.as_deref()), ("acme", Some("acme")));

    // It keeps itself out: its root goes, and the folder around it does not read it either.
    put_later(&acme, ".ptyro.toml", "[knowledge]\nenabled = false\n");
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    sync(&d, &[]).await;
    assert_eq!(files(&d).await, ["notes.md"]);
    assert!(found(&d, "pangolin").await.is_empty());

    // No longer kept out, then no longer a project: the folder around it reads it again.
    std::fs::remove_file(acme.join(".ptyro.toml")).unwrap();
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    assert_eq!(whose(&acme.join("README.md")).await.unwrap().0, "acme");
    d.registry.locked().projects.clear();
    d.kb_roots_reconcile().await;
    d.kb_idle().await;
    let (name, profile, _) = whose(&acme.join("README.md")).await.unwrap();
    assert_eq!((name.as_str(), profile), ("work", None));
    assert_eq!(files(&d).await, ["acme/README.md", "acme/src/lib.rs", "notes.md"]);
}

/// C3, E2: what you forgot under a root stays forgotten when the root is removed and its
/// folder ingested again (a file by its path, a commit by its repository's).
#[tokio::test]
async fn what_was_forgotten_under_a_root_stays_forgotten_when_it_is_read_again() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("repo");
    std::fs::create_dir_all(&dir).unwrap();
    git(&dir, &["init", "-q"]);
    put(&dir, "README.md", "# Feeder\n\nIt feeds the capybara.\n");
    put(&dir, "PLAN.md", "# Plan\n\nThe tapir comes next.\n");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "Feed the capybara and the narwhal"]);
    put(&dir, "MORE.md", "# More\n\nThe dugong.\n");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "Add the dugong"]);
    ingest(&d, spec(&dir)).await;
    assert_eq!(found(&d, "narwhal").await, ["Feed the capybara and the narwhal"]);

    let db = d.kb_db().unwrap();
    let (readme, _) = item(&d, &dir.join("README.md")).await.unwrap();
    let commits = db
        .list(ItemFilter { kinds: vec![ItemKind::Commit], ..ItemFilter::default() })
        .await
        .unwrap();
    let narwhal =
        commits.iter().find(|c| c.title.as_deref().is_some_and(|t| t.contains("narwhal")));
    db.forget(readme.id).await.unwrap();
    db.forget(narwhal.unwrap().id.clone()).await.unwrap();

    for _ in 0..2 {
        ask(&d, Request::KbRemove { root: "repo".into(), confirmed: true, machine: None })
            .await
            .unwrap();
        d.kb_idle().await;
        assert!(roots(&d).await.is_empty());
        ingest(&d, spec(&dir)).await;
        assert_eq!(files(&d).await, ["MORE.md", "PLAN.md"]);
        assert!(found(&d, "capybara").await.is_empty());
        assert!(found(&d, "narwhal").await.is_empty());
        assert_eq!(found(&d, "dugong").await.len(), 2, "the file and the other commit are back");
        assert_eq!(db.status().await.unwrap().forgotten, 2);
    }
}

/// Review B4: a failing root's line carries the command that mends it, and the root is one
/// word of that command whatever it is called (the clients run it as it stands).
#[test]
fn a_failing_roots_line_names_it_in_one_word() {
    let root = |name: &str, state, error: Option<&str>| KbRoot {
        id: "01ROOT".into(),
        name: name.into(),
        kind: RootKind::Folder,
        path: "/src/x".into(),
        project: None,
        profile: None,
        options: RootOptions::default(),
        head: None,
        state,
        error: error.map(str::to_owned),
        added_ms: None,
        synced_ms: None,
    };
    let lines = failing(&[
        root("docs", RootState::Ok, None),
        root("docs", RootState::Missing, None),
        root("x -y", RootState::Missing, None),
        root("my docs", RootState::Error, Some("no")),
        root("--yes", RootState::Error, None),
        root("own", RootState::Error, Some("locked (`ptyro doctor` says more)")),
    ]);
    assert_eq!(
        lines,
        [
            "docs: /src/x is gone (`ptyro kb rm docs` drops what was kept of it)",
            "x -y: /src/x is gone (`ptyro kb rm 'x -y'` drops what was kept of it)",
            "my docs: no (`ptyro kb sync 'my docs'` reads it again)",
            "--yes: it could not be read (`ptyro kb sync 01ROOT` reads it again)",
            "own: locked (`ptyro doctor` says more)",
        ]
    );
}

// ── KB6: dated by the last commit, the default branch, placed or held, a removal that waits ──

/// git with its dates set: what a commit made then.
fn git_at(dir: &Path, when: &str, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
        .args(["-c", "init.defaultBranch=main", "-c", "commit.gpgsign=false"])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_DATE", when)
        .env("GIT_COMMITTER_DATE", when)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

/// A repository on `main` with one commit of `files`, made at `when`.
fn repo(dir: &Path, when: &str, files: &[(&str, &str)]) {
    std::fs::create_dir_all(dir).unwrap();
    git(dir, &["init", "-q"]);
    for (rel, text) in files {
        put(dir, rel, text);
    }
    git_at(dir, when, &["add", "."]);
    git_at(dir, when, &["commit", "-q", "-m", "first"]);
}

async fn place(d: &Arc<Daemon>, root: &str, profile: &str) -> KbRootInfo {
    let req = Request::KbPlace { root: root.into(), profile: profile.into(), machine: None };
    let placed = match ask(d, req).await.unwrap() {
        Reply::KbPlaced { root } => root,
        r => panic!("{r:?}"),
    };
    d.kb_idle().await;
    placed
}

/// What a search as `profile`'s agents see it finds (the wall of §25.9).
async fn found_as(d: &Arc<Daemon>, profile: &str, query: &str) -> Vec<String> {
    let mut req = search(query);
    if let Request::KbSearch { profile: p, .. } = &mut req {
        *p = Some(profile.to_owned());
    }
    match ask(d, req).await.unwrap() {
        Reply::KbHits { hits, .. } => hits.into_iter().filter_map(|h| h.title).collect(),
        r => panic!("{r:?}"),
    }
}

async fn root_named(d: &Arc<Daemon>, name: &str) -> KbRootInfo {
    roots(d).await.into_iter().find(|r| r.root.name == name).unwrap()
}

const DAY: u64 = 86_400_000;

/// KB6.6: a file is dated by the last commit that changed it, so `since:` finds what changed
/// this week and not what was checked out this week; a change not committed takes its time.
#[tokio::test]
async fn files_are_dated_by_their_last_commit() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\ncommits = false\n");
    let dir = canon(&home).join("repo");
    repo(
        &dir,
        "2020-01-02T00:00:00Z",
        &[("old.md", "# Old\n\nthe dodo's map\n"), ("new.md", "# New\n\nthe quokka's map\n")],
    );
    put(&dir, "new.md", "# New\n\nthe quokka's map, again\n");
    let week_ago = format!("{} +0000", (now_ms() - 2 * DAY) / 1000);
    git_at(&dir, &week_ago, &["commit", "-q", "-am", "again"]);
    ingest(&d, spec(&dir)).await;
    let at = async |rel: &str| item(&d, &dir.join(rel)).await.unwrap().0.ended_ms.unwrap();
    assert_eq!(at("old.md").await, 1_577_923_200_000);
    let new = at("new.md").await;
    assert!(new.abs_diff(now_ms() - 2 * DAY) < 5_000, "{new}");
    // `since:7d` finds the one that changed this week, though both were read now.
    assert_eq!(found(&d, "map since:7d").await, ["new.md"]);
    assert_eq!(found(&d, "map before:30d").await, ["old.md"]);
    // A change that isn't committed: its own time. Committed later: its commit's.
    put_later(&dir, "old.md", "# Old\n\nthe dodo's map, redrawn\n");
    sync(&d, &[]).await;
    assert!(at("old.md").await > now_ms() - DAY);
    git_at(&dir, "2021-03-04T00:00:00Z", &["commit", "-q", "-am", "redrawn"]);
    sync(&d, &[]).await;
    assert_eq!(at("old.md").await, 1_614_816_000_000);
    // Its pieces are dated anew with it: a search by time goes by theirs.
    assert_eq!(found(&d, "redrawn before:30d").await, ["old.md"]);
    assert!(found(&d, "redrawn since:7d").await.is_empty());
}

/// KB6.4: a checkout on another branch keeps what was read on its default one, and says so;
/// back on it, it is read again. One never read on its default branch has its paths only.
#[tokio::test]
async fn a_checkout_is_read_on_its_default_branch_only() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\ncommits = false\n");
    let dir = canon(&home).join("repo");
    repo(&dir, "2024-01-01T00:00:00Z", &[("README.md", "# Repo\n\nthe capybara's den\n")]);
    ingest(&d, spec(&dir)).await;
    // (Every profile's: the tests' two profiles would hold it, and say so first.)
    place(&d, "repo", PLACE_ALL).await;
    assert_eq!(found(&d, "capybara").await, ["README.md"]);

    git(&dir, &["checkout", "-q", "-b", "feat/x"]);
    put_later(&dir, "README.md", "# Repo\n\nthe ocelot's den\n");
    put(&dir, "lynx.md", "# Lynx\n\nhalf done\n");
    git(&dir, &["add", "."]);
    git(&dir, &["commit", "-q", "-m", "wip"]);
    sync(&d, &[]).await;
    assert_eq!(found(&d, "capybara").await, ["README.md"], "kept as of main");
    assert!(found(&d, "ocelot").await.is_empty());
    assert_eq!(files(&d).await, ["README.md"]);
    let r = root_named(&d, "repo").await;
    let note = r.root.error.clone().unwrap_or_default();
    assert!(note.starts_with("on feat/x: kept as of main, "), "{note}");
    assert_eq!(r.root.options.facts.off_branch, Some(("feat/x".into(), "main".into())));

    // Back on main: read again, and nothing said.
    git(&dir, &["checkout", "-q", "main"]);
    put_later(&dir, "README.md", "# Repo\n\nthe capybara's den, swept\n");
    sync(&d, &[]).await;
    assert_eq!(found(&d, "swept").await, ["README.md"]);
    let r = root_named(&d, "repo").await;
    assert_eq!((r.root.error.as_deref(), r.root.options.facts.off_branch.clone()), (None, None));

    // Switched off, a branch is read as it is.
    git(&dir, &["commit", "-qam", "swept"]);
    git(&dir, &["checkout", "-q", "feat/x"]);
    super::super::search::tests::set_config(
        &d,
        "[kb]\nprojects = false\ncommits = false\ndefault_branch_only = false\n",
    );
    sync(&d, &[]).await;
    assert_eq!(found(&d, "lynx").await, ["lynx.md"]);
    git(&dir, &["checkout", "-q", "main"]);

    // Never read on its default branch: the names of its files, not their text.
    let other = canon(&home).join("other");
    repo(&other, "2024-01-01T00:00:00Z", &[("Guide.md", "# Guide\n\nthe tapir's path\n")]);
    git(&other, &["checkout", "-q", "-b", "side"]);
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\ncommits = false\n");
    ingest(&d, spec(&other)).await;
    place(&d, "other", PLACE_ALL).await;
    assert!(found(&d, "tapir").await.is_empty());
    assert_eq!(found(&d, "guide").await, ["Guide.md"]);
    let note = root_named(&d, "other").await.root.error.unwrap_or_default();
    assert_eq!(note, "on side: only its files' names are read until it is on main");
    git(&other, &["checkout", "-q", "main"]);
    sync(&d, &["other"]).await;
    assert_eq!(found(&d, "tapir").await, ["Guide.md"]);
}

/// KB6.5: with more than one profile, a root of nobody's pin takes the profile whose rules
/// match it; one that none or several match is held: in no agent's search, seen unwalled,
/// marked. Your choice outlives a pass, and `auto` gives it back to the rules.
#[tokio::test]
async fn a_root_is_placed_by_the_rules_or_held() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let base = canon(&home);
    let config = format!(
        "[kb]\nprojects = false\ncommits = false\n\
         [profiles.work]\nmatch = {{ paths = [\"{0}/work/**\"] }}\n\
         [profiles.club]\nmatch = {{ paths = [\"{0}/shared/**\"] }}\n\
         [profiles.home]\nmatch = {{ paths = [\"{0}/shared/**\"] }}\n",
        base.display()
    );
    let d = daemon(&t, &config);
    put(&base.join("work/acme"), "README.md", "# Acme\n\nthe wombat invoice\n");
    put(&base.join("loose"), "README.md", "# Loose\n\nthe numbat diary\n");
    put(&base.join("shared/club"), "README.md", "# Club\n\nthe bilby rota\n");
    for dir in ["work/acme", "loose", "shared/club"] {
        ingest(&d, spec(&base.join(dir))).await;
    }
    // One rule: that profile's. None: held. Two: held, naming both.
    let acme = root_named(&d, "acme").await;
    assert_eq!((acme.seen_by.as_deref(), acme.held()), (Some("work"), None));
    let loose = root_named(&d, "loose").await;
    assert_eq!(loose.seen_by, None);
    assert_eq!(loose.held(), Some("no profile's rules (`match`) take it"));
    assert!(loose.root.error.as_deref().unwrap().starts_with("held: no profile's rules"));
    let club = root_named(&d, "club").await;
    assert!(club.held().unwrap().contains("club, home"), "{:?}", club.held());

    // An agent of `work` finds its own and nothing held; you find all three.
    assert_eq!(found_as(&d, "work", "wombat").await, ["README.md"]);
    assert!(found_as(&d, "work", "numbat").await.is_empty());
    assert!(found_as(&d, "home", "bilby").await.is_empty());
    assert_eq!(found(&d, "numbat").await, ["README.md"]);
    let (it, _) = item(&d, &base.join("loose/README.md")).await.unwrap();
    assert_eq!(it.profile.as_deref(), Some(HELD));
    // A held root is not in a profile's list of roots either.
    let work = KbScope { profile: Some("work".into()), ..KbScope::default() };
    let names: Vec<String> =
        d.kb_roots(Some(&work), true).await.unwrap().into_iter().map(|r| r.root.name).collect();
    assert_eq!(names, ["acme"]);

    // Placed by you: at once, nothing read again, and it outlives a pass.
    let before = it.id.clone();
    let placed = place(&d, "loose", "home").await;
    assert_eq!((placed.seen_by.as_deref(), placed.held()), (Some("home"), None));
    assert_eq!(found_as(&d, "home", "numbat").await, ["README.md"]);
    sync(&d, &[]).await;
    let (it, _) = item(&d, &base.join("loose/README.md")).await.unwrap();
    assert_eq!((it.profile.as_deref(), it.id), (Some("home"), before));
    assert_eq!(root_named(&d, "loose").await.root.error, None);
    // Every profile's.
    place(&d, "club", "all").await;
    assert_eq!(found_as(&d, "work", "bilby").await, ["README.md"]);
    assert_eq!(root_named(&d, "club").await.seen_by.as_deref(), Some(PLACE_ALL));
    // Back to the rules: held again.
    place(&d, "club", "auto").await;
    assert!(found_as(&d, "work", "bilby").await.is_empty());
    // A profile that isn't one is refused with the ones there are.
    let req = Request::KbPlace { root: "club".into(), profile: "nope".into(), machine: None };
    let e = ask(&d, req).await.unwrap_err();
    assert!(e.message.contains("work") && e.message.contains("`all`"), "{}", e.message);
    // A root that isn't one is said.
    let e = d.kb_place_root("missing", "all").await.unwrap_err();
    assert!(e.message.contains("missing"), "{}", e.message);

    // With one profile there is nobody to keep it from.
    let t2 = tempfile::tempdir().unwrap();
    let d2 = daemon(&t2, "");
    *d2.config.write().unwrap() =
        ptyro_core::config::Config::parse("[kb]\nprojects = false\n").unwrap();
    ingest(&d2, spec(&base.join("loose"))).await;
    let r = root_named(&d2, "loose").await;
    assert_eq!((r.seen_by.as_deref(), r.held()), (Some(PLACE_ALL), None));
}

/// The owner of a remote, which "Place them" groups held roots by.
#[test]
fn a_remotes_owner() {
    for (url, owner) in [
        ("git@github.com:acme/app.git", Some("github.com/acme")),
        ("https://github.com/acme/app", Some("github.com/acme")),
        ("https://user@GitHub.com/acme/app.git", Some("github.com/acme")),
        ("ssh://git@gitlab.example.com:2222/team/app", Some("gitlab.example.com/team")),
        ("/srv/git/app.git", None),
        ("../app", None),
        ("https://github.com/acme", None),
    ] {
        assert_eq!(remote_owner(url).as_deref(), owner, "{url}");
    }
}

/// KB6.7: a pass that would remove more than 50 items of a root, and more than a quarter
/// of it, keeps them until you confirm; a smaller removal doesn't wait.
#[tokio::test]
async fn a_large_removal_waits_for_you() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("notes");
    for i in 0..80 {
        put(&dir, &format!("n{i:02}.md"), format!("# Note {i}\n\nthe kakapo count {i}\n"));
    }
    ingest(&d, spec(&dir)).await;
    place(&d, "notes", PLACE_ALL).await;
    assert_eq!(files(&d).await.len(), 80);
    // A few go: at once.
    for i in 0..10 {
        std::fs::remove_file(dir.join(format!("n{i:02}.md"))).unwrap();
    }
    sync(&d, &[]).await;
    assert_eq!(files(&d).await.len(), 70);
    assert_eq!(root_named(&d, "notes").await.waiting(), 0);
    // Most go: kept, and said.
    for i in 10..75 {
        std::fs::remove_file(dir.join(format!("n{i:02}.md"))).unwrap();
    }
    sync(&d, &[]).await;
    assert_eq!(files(&d).await.len(), 70);
    let r = root_named(&d, "notes").await;
    assert_eq!(r.waiting(), 65);
    assert_eq!(
        r.root.error.as_deref(),
        Some("waiting to remove 65 files that went from the disk, until you confirm it")
    );
    // Another pass waits still; a new file is read meanwhile.
    put(&dir, "fresh.md", "# Fresh\n\nthe takahe\n");
    sync(&d, &[]).await;
    assert_eq!(files(&d).await.len(), 71);
    assert_eq!(found(&d, "takahe").await, ["fresh.md"]);
    // Confirmed: gone, and nothing waits.
    let req = Request::KbSync { roots: vec!["notes".into()], machine: None, confirm_removal: true };
    ask(&d, req).await.unwrap();
    d.kb_idle().await;
    assert_eq!(files(&d).await.len(), 6);
    let r = root_named(&d, "notes").await;
    assert_eq!((r.waiting(), r.root.error.as_deref()), (0, None));
    assert!(!r.root.options.facts.confirmed, "spent");
    // Nothing waits: a confirmation says so.
    let req = Request::KbSync { roots: vec!["notes".into()], machine: None, confirm_removal: true };
    let e = ask(&d, req).await.unwrap_err();
    assert!(e.message.contains("nothing of notes waits"), "{}", e.message);
    // A folder that is gone is still missing, its items kept.
    std::fs::remove_dir_all(&dir).unwrap();
    sync(&d, &[]).await;
    let r = root_named(&d, "notes").await;
    assert_eq!((r.root.state, r.files), (RootState::Missing, 6));
}

// ── KB6, as reviewed ──────────────────────────────────────────────────────────────────────

/// A root placed while a pass reads it: what the pass wrote under the stamp it began with
/// changes hands when it ends, so no item of it stays with the profile it no longer has.
#[tokio::test]
async fn a_root_placed_under_its_pass_takes_all_it_wrote() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("notes");
    put(&dir, "a.md", "# A\n\nthe pangolin\n");
    ingest(&d, spec(&dir)).await;
    let db = d.kb_db().unwrap();
    let began = place(&d, "notes", PLACE_ALL).await.root;
    // You place it for `home` while the pass that began as every profile's goes on: its
    // facts say `home`, what the pass writes says every profile.
    db.update_root(began.id.clone(), |r| {
        r.options.place = Some("home".into());
        r.options.facts.placed = Some("home".into());
    })
    .await
    .unwrap();
    let listing = Listing {
        files: Vec::new(),
        total: 1,
        git: false,
        off_branch: None,
        guessed: false,
        dates: None,
    };
    let opts = d.kb_root_opts(&began);
    let after = After {
        off_branch: None,
        on_default: false,
        read_ms: None,
        waiting: 0,
        confirmed: false,
        stamp: stamp_of(&began),
    };
    assert_eq!(after.stamp, None);
    d.kb_root_done(&db, &began, &listing, &opts, None, after).await.unwrap();
    let (it, _) = item(&d, &dir.join("a.md")).await.unwrap();
    assert_eq!(it.profile.as_deref(), Some("home"));
    assert!(found_as(&d, "work", "pangolin").await.is_empty());
    assert_eq!(found_as(&d, "home", "pangolin").await, ["a.md"]);
}

/// Placed for more profiles than its text was redacted for, a root is read again; placed
/// for fewer, or from what was nobody's, it is not.
#[test]
fn what_is_read_again_when_a_root_changes_hands() {
    assert!(rereads("work", EVERY));
    assert!(rereads("work", "home"));
    assert!(rereads("work", HELD));
    assert!(!rereads(EVERY, "work"));
    assert!(!rereads(HELD, "work"));
    assert!(!rereads("work", "work"));
}

/// A root an older ptyro read whole, on its default branch or not, counts as read there:
/// off it now, what it holds is kept, never cut down to its paths.
#[tokio::test]
async fn a_root_read_before_branches_were_kept_keeps_its_text() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\ncommits = false\n");
    let dir = canon(&home).join("repo");
    repo(&dir, "2024-01-01T00:00:00Z", &[("README.md", "# Repo\n\nthe serval's den\n")]);
    ingest(&d, spec(&dir)).await;
    let r = place(&d, "repo", PLACE_ALL).await.root;
    // As an older ptyro left it: read, with no date in its cursors, and no word of the
    // branch it was read on.
    let db = d.kb_db().unwrap();
    db.update_root(r.id.clone(), |r| r.options.facts.branch_read_ms = None).await.unwrap();
    let uri = file_uri(&dir.join("README.md"));
    db.set_cursor(uri, Some(serde_json::json!({ "mtime": 1, "size": 1, "read": "110" })))
        .await
        .unwrap();
    git(&dir, &["checkout", "-q", "-b", "feat/y"]);
    sync(&d, &[]).await;
    assert_eq!(found(&d, "serval").await, ["README.md"], "its text stays");
    let r = root_named(&d, "repo").await;
    assert!(r.root.options.facts.branch_read_ms.is_some());
    assert!(r.root.error.unwrap_or_default().starts_with("on feat/y: kept as of main"));
}

/// Read on another branch because you said so, a checkout was not read on its default one:
/// once you no longer say so, it is its paths only until it is.
#[tokio::test]
async fn a_branch_read_as_it_is_was_not_read_on_the_default() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let off = "[kb]\nprojects = false\ncommits = false\ndefault_branch_only = false\n";
    let d = daemon(&t, off);
    let dir = canon(&home).join("repo");
    repo(&dir, "2024-01-01T00:00:00Z", &[("README.md", "# Repo\n\nthe margay\n")]);
    git(&dir, &["checkout", "-q", "-b", "side"]);
    ingest(&d, spec(&dir)).await;
    place(&d, "repo", PLACE_ALL).await;
    assert_eq!(found(&d, "margay").await, ["README.md"]);
    assert_eq!(root_named(&d, "repo").await.root.options.facts.branch_read_ms, None);
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\ncommits = false\n");
    sync(&d, &[]).await;
    assert!(found(&d, "margay").await.is_empty(), "never read on main");
}

/// Only files gone from the disk wait to be removed: what your rules now leave out goes.
/// A confirmation covers about what was waiting, not many more.
#[tokio::test]
async fn only_what_is_gone_from_the_disk_waits() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = canon(&home).join("notes");
    for i in 0..80 {
        put(&dir, &format!("n{i:02}.md"), format!("# Note {i}\n\nthe kiwi count {i}\n"));
    }
    ingest(&d, spec(&dir)).await;
    place(&d, "notes", PLACE_ALL).await;
    // Left out by a rule: gone at once, nothing waits.
    super::super::search::tests::set_config(
        &d,
        "[kb]\nprojects = false\nexclude = [\"n0*.md\", \"n1*.md\", \"n2*.md\", \"n3*.md\", \"n4*.md\", \"n5*.md\", \"n6*.md\"]\n",
    );
    sync(&d, &[]).await;
    assert_eq!(files(&d).await.len(), 10);
    assert_eq!(root_named(&d, "notes").await.waiting(), 0);

    // A confirmation of a few doesn't cover many more.
    super::super::search::tests::set_config(&d, "[kb]\nprojects = false\n");
    sync(&d, &[]).await;
    assert_eq!(files(&d).await.len(), 80);
    for i in 0..65 {
        std::fs::remove_file(dir.join(format!("n{i:02}.md"))).unwrap();
    }
    let id = root_named(&d, "notes").await.root.id;
    d.kb_db()
        .unwrap()
        .update_root(id, |r| {
            r.options.facts.confirmed = true;
            r.options.facts.confirmed_of = 10;
        })
        .await
        .unwrap();
    sync(&d, &[]).await;
    let r = root_named(&d, "notes").await;
    assert_eq!((files(&d).await.len(), r.waiting()), (80, 65));
    assert!(!r.root.options.facts.confirmed, "spent, and asked again");
    let req = Request::KbSync { roots: vec!["notes".into()], machine: None, confirm_removal: true };
    ask(&d, req).await.unwrap();
    d.kb_idle().await;
    assert_eq!(files(&d).await.len(), 15);
}

/// A root read once is placed again when the profiles' rules change, and placing it reads
/// nothing again; a model never sees a held root, you see them under a profile's lens.
#[tokio::test]
async fn a_root_read_once_is_placed_without_being_read() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let base = canon(&home);
    let d = daemon(&t, "[kb]\nprojects = false\n");
    let dir = base.join("once");
    put(&dir, "a.md", "# A\n\nthe fossa\n");
    let mut once = spec(&dir);
    once.options.once = true;
    ingest(&d, once).await;
    let r = root_named(&d, "once").await;
    assert_eq!(r.seen_by, None, "held: no rules");
    // Under the lens of a profile, you see it to place it; that profile's agents don't, nor
    // does a model that sees every profile.
    let work = KbScope { profile: Some("work".into()), ..KbScope::default() };
    let names = |v: Vec<KbRootInfo>| v.into_iter().map(|r| r.root.name).collect::<Vec<_>>();
    assert_eq!(names(d.kb_roots(Some(&work), false).await.unwrap()), ["once"]);
    assert!(d.kb_roots(Some(&work), true).await.unwrap().is_empty());
    let all = KbScope::of("all", "work", None);
    assert!(d.kb_roots(Some(&all), true).await.unwrap().is_empty());
    let (it, _) = item(&d, &dir.join("a.md")).await.unwrap();
    assert!(!all.sees(&it), "a model under `kb.scope = all` sees nothing held");
    // Nor does one on another machine, whose search comes here as `*` (§25.11).
    assert!(found_as(&d, ptyro_core::kb::EVERY_AGENT, "fossa").await.is_empty());

    // Placed by you, from nobody's (redacted for every profile): nothing is read again.
    put_later(&dir, "a.md", "# A\n\nthe fossa, changed\n");
    place(&d, "once", "home").await;
    assert!(found(&d, "changed").await.is_empty(), "not read again");
    let r = root_named(&d, "once").await;
    assert_eq!((r.seen_by.as_deref(), r.root.error), (Some("home"), None));
    assert_eq!(found_as(&d, "home", "fossa").await, ["a.md"]);
    assert_eq!(found_as(&d, ptyro_core::kb::EVERY_AGENT, "fossa").await, ["a.md"], "placed: seen");

    // The rules change: another root read once is placed by them at the next look at every
    // root, and not read again.
    let later = base.join("later");
    put(&later, "b.md", "# B\n\nthe genet\n");
    let mut once = spec(&later);
    once.options.once = true;
    ingest(&d, once).await;
    put_later(&later, "b.md", "# B\n\nthe genet, moved\n");
    super::super::search::tests::set_config(
        &d,
        &format!(
            "[kb]\nprojects = false\n[profiles.work]\nmatch = {{ paths = [\"{}/**\"] }}\n",
            later.display()
        ),
    );
    sync(&d, &[]).await;
    assert_eq!(root_named(&d, "later").await.seen_by.as_deref(), Some("work"));
    assert_eq!(found_as(&d, "work", "genet").await, ["b.md"]);
    assert!(found(&d, "moved").await.is_empty(), "not read again");
}

/// A remote that never said its default branch: the branch the root waits for is a guess,
/// and the note says how to have it said.
#[tokio::test]
async fn a_guessed_default_branch_is_said() {
    let t = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let d = daemon(&t, "[kb]\nprojects = false\ncommits = false\n");
    let base = canon(&home);
    let dir = base.join("repo");
    repo(&dir, "2024-01-01T00:00:00Z", &[("README.md", "# Repo\n\nthe caracal\n")]);
    git(&base, &["init", "-q", "--bare", "remote.git"]);
    git(&dir, &["remote", "add", "origin", &base.join("remote.git").to_string_lossy()]);
    git(&dir, &["push", "-q", "origin", "main"]);
    git(&dir, &["checkout", "-q", "-b", "side"]);
    ingest(&d, spec(&dir)).await;
    place(&d, "repo", PLACE_ALL).await;
    let note = root_named(&d, "repo").await.root.error.unwrap_or_default();
    assert!(note.contains("main is a guess"), "{note}");
    assert!(note.contains("git remote set-head origin -a"), "{note}");
}
