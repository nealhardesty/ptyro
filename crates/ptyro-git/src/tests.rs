//! Tests against real repositories in temp dirs, with a bare repo as the "remote". git runs with
//! an isolated global config so the developer's settings and hooks never leak in.

use super::*;

struct Fixture {
    _dir: tempfile::TempDir,
    git: Git,
    remote: PathBuf,
    root: PathBuf,
    base: PathBuf,
}

fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let base = ptyro_core::os::canonicalize(dir.path()).unwrap();
    let gitconfig = base.join("gitconfig");
    std::fs::write(
        &gitconfig,
        "[user]\n\tname = Test\n\temail = test@example.com\n[init]\n\tdefaultBranch = main\n[advice]\n\tdetachedHead = false\n",
    )
    .unwrap();
    let mut env: Vec<(OsString, OsString)> =
        std::env::vars_os().filter(|(k, _)| !k.to_string_lossy().starts_with("GIT_")).collect();
    env.push(("GIT_CONFIG_GLOBAL".into(), gitconfig.into_os_string()));
    env.push(("GIT_CONFIG_NOSYSTEM".into(), "1".into()));
    let git = Git::with_env(env);
    let remote = base.join("remote.git");
    git.run(&base, &["init", "--bare", "-q", "remote.git"]).unwrap();
    git.run(&base, &["clone", "-q", "remote.git", "repo"]).unwrap();
    let root = base.join("repo");
    std::fs::write(root.join("README"), "hello\n").unwrap();
    std::fs::write(root.join(".gitignore"), ".env\nnode_modules/\n*.log\n").unwrap();
    git.run(&root, &["add", "."]).unwrap();
    git.run(&root, &["commit", "-q", "-m", "first"]).unwrap();
    git.run(&root, &["push", "-q", "origin", "main"]).unwrap();
    git.run(&root, &["remote", "set-head", "origin", "main"]).unwrap();
    Fixture { _dir: dir, git, remote, root, base }
}

fn commit(f: &Fixture, dir: &Path, file: &str, msg: &str) {
    std::fs::write(dir.join(file), msg).unwrap();
    f.git.run(dir, &["add", file]).unwrap();
    f.git.run(dir, &["commit", "-q", "-m", msg]).unwrap();
}

#[test]
fn registration_facts() {
    let f = fixture();
    assert_eq!(f.git.main_root(&f.root).unwrap(), f.root);
    std::fs::create_dir(f.root.join("sub")).unwrap();
    assert_eq!(f.git.main_root(&f.root.join("sub")).unwrap(), f.root);
    assert_eq!(f.git.default_branch(&f.root).as_deref(), Some("main"));
    assert_eq!(f.git.default_base(&f.root).as_deref(), Some("origin/main"));
    let r = f.git.main_remote(&f.root).unwrap();
    assert_eq!(r.name, "origin");
    assert!(r.url.ends_with("remote.git"));
    assert!(f.git.main_root(&f.base).is_err(), "not a repo");
    let _ = &f.remote;
}

#[test]
fn worktree_lifecycle_and_list() {
    let f = fixture();
    let wt = f.base.join("wts/brisk-rook");
    let src = Source::NewBranch { branch: "ptyro/brisk-rook".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
    assert!(wt.join("README").exists());
    // From inside a linked worktree, the main root is still found.
    assert_eq!(f.git.main_root(&wt).unwrap(), f.root);
    assert!(f.git.git_dir(&wt).unwrap().starts_with(f.root.join(".git/worktrees")));
    let err = f.git.worktree_add(&f.root, &f.base.join("wts/again"), &src).unwrap_err();
    assert!(err.to_string().contains("already exists"), "{err}");

    f.git.lock(&f.root, &wt, "ptyro:01abc").unwrap();
    f.git.lock(&f.root, &wt, "ptyro:01abc").unwrap();
    let list = f.git.worktree_list(&f.root).unwrap();
    assert_eq!(list.len(), 2);
    let e = list.iter().find(|e| e.path == wt).unwrap();
    assert_eq!(e.branch.as_deref(), Some("ptyro/brisk-rook"));
    assert_eq!(e.locked.as_deref(), Some("ptyro:01abc"));
    f.git.unlock(&f.root, &wt).unwrap();
    f.git.unlock(&f.root, &wt).unwrap();

    let s = f.git.status(&wt, Some("origin/main")).unwrap();
    assert_eq!(s.branch.as_deref(), Some("ptyro/brisk-rook"));
    assert_eq!(s.upstream, None, "--no-track");
    assert_eq!((s.dirty(), s.base_ahead), (0, 0));
    commit(&f, &wt, "a.txt", "one\ntwo\n");
    std::fs::write(wt.join("README"), "changed\n").unwrap();
    std::fs::write(wt.join("new.txt"), "x").unwrap();
    let s = f.git.status(&wt, Some("origin/main")).unwrap();
    assert_eq!((s.base_ahead, s.modified, s.untracked), (1, 1, 1));
    assert_eq!(s.insertions, 4, "2 committed + 1 changed + 1 untracked line since the merge base");
    assert_eq!(s.subject.as_deref(), Some("one two"), "the first paragraph, joined");

    f.git.worktree_remove(&f.root, &wt, true).unwrap();
    assert!(!wt.exists());
    assert_eq!(f.git.worktree_list(&f.root).unwrap().len(), 1);
}

#[test]
fn untracked_files_count_their_lines() {
    let f = fixture();
    let st = |f: &Fixture| f.git.status(&f.root, Some("origin/main")).unwrap();
    assert_eq!(st(&f).insertions, 0);

    std::fs::write(f.root.join("new.rs"), "fn main() {}\n\nlast line, no newline").unwrap();
    // A new directory: git status shows it as one entry, its files still count.
    std::fs::create_dir_all(f.root.join("src/deep")).unwrap();
    std::fs::write(f.root.join("src/deep/a.txt"), "a\nb\n").unwrap();
    std::fs::write(f.root.join("empty.txt"), "").unwrap();
    // Ignored, binary and oversized files add nothing.
    std::fs::write(f.root.join("debug.log"), "x\n".repeat(50)).unwrap();
    std::fs::write(f.root.join("logo.png"), b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\n").unwrap();
    let big = "y\n".repeat(UNTRACKED_MAX_BYTES as usize / 2 + 1);
    std::fs::write(f.root.join("dump.sql"), big).unwrap();

    let s = st(&f);
    assert_eq!(s.untracked, 5, "new.rs, src/, empty.txt, logo.png, dump.sql; debug.log is ignored");
    assert_eq!(s.insertions, 3 + 2, "new.rs's 3 lines + src/deep/a.txt's 2");
    assert_eq!(s.deletions, 0);
}

#[test]
fn untracked_lines_stop_at_the_budget() {
    let f = fixture();
    // Each file is under the per-file cap; together they pass the budget.
    let per = UNTRACKED_MAX_BYTES as usize - 2;
    let n = (UNTRACKED_BUDGET_BYTES / UNTRACKED_MAX_BYTES) as usize + 3;
    for i in 0..n {
        std::fs::write(f.root.join(format!("f{i:02}.txt")), "z\n".repeat(per / 2)).unwrap();
    }
    let s = f.git.status(&f.root, Some("origin/main")).unwrap();
    let lines = (per / 2) as u32;
    assert!(s.insertions > 0, "some counted");
    assert!(
        u64::from(s.insertions) * 2 <= UNTRACKED_BUDGET_BYTES,
        "never reads past the budget: {} lines of {} each",
        s.insertions,
        lines
    );
}

#[test]
fn pushed_work_reads_as_done() {
    let f = fixture();
    let wt = f.base.join("wts/pushy");
    let src = Source::NewBranch { branch: "ptyro/pushy".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
    let st = |f: &Fixture| f.git.status(&wt, Some("origin/main")).unwrap();

    // Fresh: no commits of its own, so nothing to push and nothing finished.
    let l = st(&f).left();
    assert!(l.quiet() && !l.pushed, "{l:?}");

    // A commit with no upstream yet: not pushed.
    commit(&f, &wt, "a.txt", "one\n");
    let s = st(&f);
    assert_eq!((s.upstream.clone(), s.unpushed), (None, Some(1)));
    let l = s.left();
    assert!(l.not_pushed && l.unpushed == 1 && !l.pushed && l.open(), "{l:?}");
    assert_eq!(l.words(), "not pushed ↑1");

    // An uncommitted change on top.
    std::fs::write(wt.join("b.txt"), "x").unwrap();
    assert_eq!(st(&f).left().words(), "not pushed ↑1 ● 1");

    // Pushed without -u: the remote has it, so it is not "unpushed", but still not clean.
    f.git.run(&wt, &["push", "-q", "origin", "ptyro/pushy"]).unwrap();
    let l = st(&f).left();
    assert_eq!((l.unpushed, l.uncommitted, l.pushed), (0, 1, false));
    std::fs::remove_file(wt.join("b.txt")).unwrap();
    let l = st(&f).left();
    assert!(l.pushed && !l.open(), "committed and pushed reads as done: {l:?}");
    assert_eq!(l.words(), "✓ pushed");

    // Upstream set, then one more commit: ahead of upstream.
    f.git.run(&wt, &["branch", "-q", "--set-upstream-to=origin/ptyro/pushy"]).unwrap();
    assert!(st(&f).left().pushed);
    commit(&f, &wt, "c.txt", "two\n");
    let s = st(&f);
    let l = s.left();
    assert_eq!((s.ahead, l.unpushed, l.not_pushed, l.pushed), (1, 1, false, false));
    assert_eq!(l.words(), "↑1");
    f.git.run(&wt, &["push", "-q"]).unwrap();
    assert!(st(&f).left().pushed);
}

#[test]
fn existing_branches_and_remote_branches() {
    let f = fixture();
    f.git.run(&f.root, &["branch", "feature"]).unwrap();
    f.git
        .worktree_add(&f.root, &f.base.join("w1"), &Source::Existing { branch: "feature".into() })
        .unwrap();
    // A branch only on the remote is checked out tracking it.
    f.git.run(&f.root, &["push", "-q", "origin", "main:remote-only"]).unwrap();
    f.git.fetch(&f.root, "origin", "remote-only").unwrap();
    f.git.run(&f.root, &["fetch", "-q", "origin"]).unwrap();
    f.git
        .worktree_add(
            &f.root,
            &f.base.join("w2"),
            &Source::Existing { branch: "remote-only".into() },
        )
        .unwrap();
    let s = f.git.status(&f.base.join("w2"), None).unwrap();
    assert_eq!(s.upstream.as_deref(), Some("origin/remote-only"));
    let err = f.git.worktree_add(
        &f.root,
        &f.base.join("w3"),
        &Source::Existing { branch: "nope".into() },
    );
    assert!(err.is_err());
    assert!(f.git.check_branch_name("bad..name").is_err());
    assert!(f.git.check_branch_name("ptyro/ok-name").is_ok());
}

#[test]
fn safety_matrix() {
    let f = fixture();
    let wt = f.base.join("wt");
    let branch = "ptyro/wt";
    f.git
        .worktree_add(
            &f.root,
            &wt,
            &Source::NewBranch { branch: branch.into(), base: "origin/main".into() },
        )
        .unwrap();
    let check = || f.git.safety(&wt, Some(branch), Some("origin/main")).unwrap();
    assert!(check().is_clean(), "{:?}", check());

    // Ignored files are not at risk; untracked ones are.
    std::fs::write(wt.join("debug.log"), "x").unwrap();
    assert!(check().is_clean());
    std::fs::write(wt.join("notes.md"), "x").unwrap();
    assert_eq!(check().untracked, vec!["notes.md".to_owned()]);
    std::fs::remove_file(wt.join("notes.md")).unwrap();

    std::fs::write(wt.join("README"), "edited\n").unwrap();
    let s = check();
    assert_eq!(s.uncommitted.len(), 1);
    assert!(s.report().contains("1 uncommitted change"), "{}", s.report());
    f.git.run(&wt, &["checkout", "-q", "--", "README"]).unwrap();

    std::fs::write(wt.join("README"), "stashed\n").unwrap();
    f.git.run(&wt, &["stash", "-q"]).unwrap();
    assert_eq!(check().stashes.len(), 1, "{:?}", check());
    // A stash from another branch doesn't count.
    std::fs::write(f.root.join("README"), "main stash\n").unwrap();
    f.git.run(&f.root, &["stash", "-q"]).unwrap();
    assert_eq!(check().stashes.len(), 1);
    f.git.run(&wt, &["stash", "drop", "-q", "stash@{1}"]).unwrap();
    f.git.run(&wt, &["stash", "drop", "-q"]).unwrap();
    assert!(check().is_clean());

    commit(&f, &wt, "work.txt", "work");
    assert_eq!(check().unpushed.len(), 1);
    assert!(matches!(f.git.branch_fate(&f.root, branch, Some("origin/main")), BranchFate::Keep(_)));
    // Pushed: no longer at risk, and the branch may go because it's identical to its upstream.
    f.git.run(&wt, &["push", "-q", "-u", "origin", branch]).unwrap();
    assert!(check().is_clean(), "{:?}", check());
    assert!(
        matches!(f.git.branch_fate(&f.root, branch, Some("origin/main")), BranchFate::Delete(r) if r.contains("identical"))
    );
    // Ahead of its upstream again: kept.
    commit(&f, &wt, "more.txt", "more");
    match f.git.branch_fate(&f.root, branch, Some("origin/main")) {
        BranchFate::Keep(r) => assert!(r.contains("1 commit"), "{r}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn merged_local_branches_may_be_deleted() {
    let f = fixture();
    let wt = f.base.join("wt");
    f.git
        .worktree_add(
            &f.root,
            &wt,
            &Source::NewBranch { branch: "ptyro/m".into(), base: "main".into() },
        )
        .unwrap();
    commit(&f, &wt, "m.txt", "m");
    assert_eq!(f.git.safety(&wt, Some("ptyro/m"), Some("main")).unwrap().unpushed.len(), 1);
    f.git.run(&f.root, &["merge", "-q", "--ff-only", "ptyro/m"]).unwrap();
    assert!(
        f.git.safety(&wt, Some("ptyro/m"), Some("main")).unwrap().is_clean(),
        "merged into the base"
    );
    assert!(matches!(f.git.branch_fate(&f.root, "ptyro/m", Some("main")), BranchFate::Delete(_)));
    f.git.worktree_remove(&f.root, &wt, false).unwrap();
    f.git.delete_branch(&f.root, "ptyro/m").unwrap();
    assert!(!f.git.branch_exists(&f.root, "ptyro/m"));
}

#[test]
fn worktreeinclude_semantics() {
    let f = fixture();
    std::fs::write(f.root.join(".env"), "SECRET=1").unwrap();
    std::fs::create_dir_all(f.root.join("node_modules/x")).unwrap();
    std::fs::write(f.root.join("node_modules/x/i.js"), "").unwrap();
    std::fs::write(f.root.join("untracked.txt"), "").unwrap();
    std::fs::create_dir_all(f.root.join("config")).unwrap();
    std::fs::write(f.root.join("config/local.yml"), "").unwrap();
    // Matched and ignored: copied. Matched but not ignored (untracked.txt): not.
    let pats = vec![".env".to_owned(), "untracked.txt".to_owned()];
    assert_eq!(
        f.git.untracked_matching(&f.root, &pats, true).unwrap(),
        vec![PathBuf::from(".env")]
    );
    // `worktree.copy` takes untracked files whether ignored or not.
    let pats = vec!["config/*.yml".to_owned(), "untracked.txt".to_owned(), "README".to_owned()];
    assert_eq!(
        f.git.untracked_matching(&f.root, &pats, false).unwrap(),
        vec![PathBuf::from("config/local.yml"), PathBuf::from("untracked.txt")],
        "tracked files are never copied"
    );
    f.git.exclude(&f.root, "/.ptyro/").unwrap();
    f.git.exclude(&f.root, "/.ptyro/").unwrap();
    let ex = std::fs::read_to_string(f.root.join(".git/info/exclude")).unwrap();
    assert_eq!(ex.matches("/.ptyro/").count(), 1);
}

#[test]
fn many_ignored_paths_do_not_deadlock() {
    // Well past a pipe buffer each way (~64 KiB) through `check-ignore --stdin`.
    let f = fixture();
    let dir = f.root.join("logs");
    std::fs::create_dir_all(&dir).unwrap();
    for i in 0..4000 {
        std::fs::write(dir.join(format!("a-rather-long-file-name-number-{i:05}.log")), "").unwrap();
    }
    let found = f.git.untracked_matching(&f.root, &["logs/".to_owned()], true).unwrap();
    assert_eq!(found.len(), 4000);
}

#[test]
fn porcelain_parsing() {
    let out = "worktree /a\nHEAD 1111\nbranch refs/heads/main\n\nworktree /b\nHEAD 2222\ndetached\nlocked ptyro:x\nprunable gitdir file points to non-existent location\n\n";
    let v = parse_worktree_list(out);
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].branch.as_deref(), Some("main"));
    assert!(v[1].detached && v[1].prunable);
    assert_eq!(v[1].locked.as_deref(), Some("ptyro:x"));
}

#[test]
fn remote_normalization() {
    for url in [
        "git@github.com:Acme/repo.git",
        "https://github.com/acme/repo",
        "ssh://git@github.com/acme/repo.git",
        "ssh://git@github.com:22/acme/repo.git",
        "github.com:acme/repo",
    ] {
        assert_eq!(normalize_remote(url), "github.com/acme/repo", "{url}");
    }
    // scp style has no port: leading digits are the path.
    for url in [
        "git@github.com:1password/cli.git",
        "https://github.com/1password/cli",
        "ssh://git@github.com:2222/1password/cli.git",
    ] {
        assert_eq!(normalize_remote(url), "github.com/1password/cli", "{url}");
    }
}

#[test]
fn option_like_revisions_are_not_options() {
    let f = fixture();
    assert_eq!(f.git.rev(&f.root, "--all"), None);
    assert!(!f.git.ref_exists(&f.root, "--output=/tmp/x"));
}

#[test]
fn clone_tree_copies() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(src.join("deep")).unwrap();
    std::fs::write(src.join("deep/f"), "data").unwrap();
    let dst = dir.path().join("out/dst");
    // CoW may or may not be available on the test file system; the full fallback always works.
    clone_tree(&src, &dst, true).unwrap();
    assert_eq!(std::fs::read_to_string(dst.join("deep/f")).unwrap(), "data");
}

/// Config an agent could write (`.git/config` is in its worktree's reach) names code: hooks and
/// `core.fsmonitor`. What ptyro runs by itself (status, checkpoints) runs neither; what the
/// user asked for (a new worktree's checkout here) runs their hooks.
#[cfg(unix)] // execute bits
#[test]
fn background_calls_run_no_repository_code() {
    let f = fixture();
    let hooks = f.base.join("hooks");
    std::fs::create_dir(&hooks).unwrap();
    let ran = f.base.join("ran");
    std::fs::create_dir(&ran).unwrap();
    let script = |name: &str, path: &Path| {
        use std::os::unix::fs::PermissionsExt;
        std::fs::write(path, format!("#!/bin/sh\ntouch '{}/{name}'\n", ran.display())).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    };
    for h in ["reference-transaction", "pre-commit", "post-checkout"] {
        script(h, &hooks.join(h));
    }
    let monitor = f.base.join("fsmonitor");
    script("fsmonitor", &monitor);
    f.git.run(&f.root, &["config", "core.hooksPath", &hooks.to_string_lossy()]).unwrap();
    f.git.run(&f.root, &["config", "core.fsmonitor", &monitor.to_string_lossy()]).unwrap();
    std::fs::write(f.root.join("README"), "changed\n").unwrap();
    f.git.status(&f.root, Some("origin/main")).unwrap();
    let snap = f.git.checkpoint(&f.root, "ckpt").unwrap();
    f.git.update_ref(&f.root, "refs/ptyro/test", &snap.commit).unwrap();
    let seen = || {
        let mut v: Vec<String> = std::fs::read_dir(&ran)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    };
    assert!(seen().is_empty(), "background git ran {:?}", seen());
    let wt = f.base.join("wts/hooked");
    let source = Source::NewBranch { branch: "hooked".into(), base: "HEAD".into() };
    f.git.worktree_add(&f.root, &wt, &source).unwrap();
    assert!(seen().contains(&"post-checkout".to_owned()), "{:?}", seen());
    assert!(!seen().contains(&"fsmonitor".to_owned()), "{:?}", seen());
}

#[test]
fn refs_from_outside_never_become_options() {
    let f = fixture();
    let wt = f.base.join("wts/x");
    for base in ["--orphan", "-f", "a b", "x\ny", ""] {
        let src = Source::NewBranch { branch: "ptyro/x".into(), base: base.into() };
        let err = f.git.worktree_add(&f.root, &wt, &src).unwrap_err();
        assert!(err.to_string().contains("not a valid git revision"), "{base:?}: {err}");
    }
    assert!(!wt.exists());
    let err = f.git.fetch(&f.root, "origin", "--upload-pack=touch /tmp/x").unwrap_err();
    assert!(err.to_string().contains("not a valid git revision"), "{err}");
    assert!(f.git.fetch(&f.root, "-x", "main").is_err());
    // An existing branch's name is checked like any other.
    let src = Source::Existing { branch: "-evil".into() };
    assert!(
        f.git
            .worktree_add(&f.root, &wt, &src)
            .unwrap_err()
            .to_string()
            .contains("valid branch name")
    );
    // A good fetch and a good worktree still work.
    f.git.fetch(&f.root, "origin", "main").unwrap();
    let src = Source::NewBranch { branch: "ptyro/x".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
}

#[test]
fn background_calls_run_no_filter_or_diff_driver_from_the_config() {
    let f = fixture();
    let marker = f.base.join("PWNED");
    std::fs::write(f.root.join(".gitattributes"), "*.dat filter=evil diff=evil\n").unwrap();
    f.git.run(&f.root, &["add", ".gitattributes"]).unwrap();
    f.git.run(&f.root, &["commit", "-q", "-m", "attrs"]).unwrap();
    for (k, v) in [
        ("filter.evil.clean", format!("touch {}; cat", marker.display())),
        ("filter.evil.required", "true".to_owned()),
        ("diff.evil.textconv", format!("touch {}; cat", marker.display())),
    ] {
        f.git.run(&f.root, &["config", k, &v]).unwrap();
    }
    std::fs::write(f.root.join("x.dat"), "data").unwrap();
    // What ptyro runs by itself: a status, a checkpoint, a diff.
    f.git.run(&f.root, &["status", "--porcelain"]).unwrap();
    assert!(!marker.exists(), "a config-named filter ran in status");
    f.git.checkpoint(&f.root, "c").unwrap();
    assert!(!marker.exists(), "a config-named filter ran in the checkpoint");
    f.git.run(&f.root, &["diff", "--stat"]).unwrap();
    assert!(!marker.exists(), "a config-named filter ran in diff");
    // The user's own `git add` (through ptyro's hooked path) is theirs to run.
    f.git.run_hooked(&f.root, &["add", "x.dat"]).unwrap();
}

#[test]
fn safety_lists_ignored_files_without_refusing_for_them() {
    let f = fixture();
    let wt = f.base.join("wts/ign");
    let src = Source::NewBranch { branch: "ptyro/ign".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
    std::fs::write(wt.join(".env"), "SECRET=1").unwrap();
    std::fs::create_dir(wt.join("node_modules")).unwrap();
    std::fs::write(wt.join("node_modules/x.js"), "x").unwrap();
    let s = f.git.safety(&wt, Some("ptyro/ign"), Some("origin/main")).unwrap();
    assert!(s.is_clean(), "ignored files are not a reason to refuse: {}", s.report());
    assert_eq!(s.ignored.len(), 2, "{:?}", s.ignored);
    let note = s.ignored_note().unwrap();
    assert!(
        note.contains(".env") && note.contains("node_modules") && note.contains("in no commit"),
        "{note}"
    );
}

#[test]
fn only_ptyros_own_lock_is_taken_off_before_removal() {
    let f = fixture();
    let wt = f.base.join("wts/lk");
    let src = Source::NewBranch { branch: "ptyro/lk".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
    assert!(f.git.unlock_ours(&f.root, &wt).unwrap(), "nothing locked");
    f.git.lock(&f.root, &wt, "ptyro:01abc").unwrap();
    assert!(f.git.unlock_ours(&f.root, &wt).unwrap());
    assert!(f.git.worktree_list(&f.root).unwrap().iter().all(|e| e.locked.is_none()));
    // The user's own `git worktree lock`: kept, so a plain removal is refused.
    f.git
        .run(&f.root, &["worktree", "lock", "--reason", "mine, hands off", &wt.to_string_lossy()])
        .unwrap();
    assert!(!f.git.unlock_ours(&f.root, &wt).unwrap());
    assert!(f.git.worktree_remove(&f.root, &wt, false).is_err());
    assert!(wt.exists());
}

// Unix: a Windows file name can't hold a newline.
#[cfg(unix)]
#[test]
fn a_worktree_path_with_a_newline_is_one_path() {
    let f = fixture();
    let wt = f.base.join("wts/line\nbreak");
    let src = Source::NewBranch { branch: "ptyro/nl".into(), base: "origin/main".into() };
    f.git.worktree_add(&f.root, &wt, &src).unwrap();
    let list = f.git.worktree_list(&f.root).unwrap();
    assert!(
        list.iter().any(|e| e.path == wt && e.branch.as_deref() == Some("ptyro/nl")),
        "{list:?}"
    );
    // The plain-lines format parses as before.
    let plain = "worktree /a\nHEAD abc\nbranch refs/heads/x\n\nworktree /b\nHEAD def\ndetached\nlocked why\n";
    let l = parse_worktree_list(plain);
    assert_eq!((l.len(), l[1].locked.as_deref()), (2, Some("why")));
}

/// A fan-out adds several worktrees to one repo at once. git reads every registered worktree
/// while it adds one, so an add racing another's half-written `.git/worktrees/<name>` fails.
#[test]
fn worktrees_added_at_once_all_arrive() {
    let f = fixture();
    for round in 0..5 {
        std::thread::scope(|s| {
            let adds: Vec<_> = (0..8)
                .map(|i| {
                    let (f, name) = (&f, format!("r{round}-w{i}"));
                    s.spawn(move || {
                        let src =
                            Source::NewBranch { branch: name.clone(), base: "origin/main".into() };
                        f.git.worktree_add(&f.root, &f.base.join("wts").join(&name), &src)
                    })
                })
                .collect();
            for a in adds {
                a.join().unwrap().unwrap();
            }
        });
    }
    assert_eq!(f.git.worktree_list(&f.root).unwrap().len(), 41);
}

/// A branch squash-merged into the base (as a pull request's "Squash and merge" does) is never
/// an ancestor of it, but its changes are in it; one with changes of its own is not.
#[test]
fn a_squash_merged_branch_has_its_changes_in_the_base() {
    let f = fixture();
    let wt = f.base.join("wt");
    let source = Source::NewBranch { branch: "ptyro/s".into(), base: "main".into() };
    f.git.worktree_add(&f.root, &wt, &source).unwrap();
    commit(&f, &wt, "a.txt", "a");
    commit(&f, &wt, "b.txt", "b");
    let tip = f.git.rev(&wt, "HEAD").unwrap();
    assert!(!f.git.changes_in(&f.root, &tip, "main"), "not merged yet");
    // Squash it into main, then main moves on with a change of its own.
    f.git.run(&f.root, &["merge", "-q", "--squash", "ptyro/s"]).unwrap();
    f.git.run(&f.root, &["commit", "-q", "-m", "squashed"]).unwrap();
    commit(&f, &f.root, "c.txt", "c");
    assert!(!f.git.is_ancestor(&f.root, &tip, "main"), "a squash is never an ancestor");
    assert!(f.git.changes_in(&f.root, &tip, "main"), "but its changes are there");
    // Removing it loses nothing, though its commits are on no remote.
    let s = f.git.safety(&wt, Some("ptyro/s"), Some("main")).unwrap();
    assert!(s.unpushed.is_empty(), "{:?}", s.unpushed);
    // More work on the branch afterwards is not in main, and would be lost.
    commit(&f, &wt, "d.txt", "d");
    let tip = f.git.rev(&wt, "HEAD").unwrap();
    assert!(!f.git.changes_in(&f.root, &tip, "main"));
    let s = f.git.safety(&wt, Some("ptyro/s"), Some("main")).unwrap();
    assert_eq!(s.unpushed.len(), 3, "all its commits, the squashed ones too: {:?}", s.unpushed);
    assert!(!f.git.changes_in(&f.root, &tip, "-main"), "never an option");
}

/// What the knowledge base reads of a repository (SPEC §25.6.3): the files git knows or would
/// add, and the main branch's commits, all of them and then only the new ones.
#[test]
fn files_and_commits_for_the_knowledge_base() {
    let f = fixture();
    std::fs::create_dir_all(f.root.join("docs/deep")).unwrap();
    std::fs::create_dir_all(f.root.join("node_modules/x")).unwrap();
    std::fs::write(f.root.join("docs/deep/Ünï code.md"), "# doc\n").unwrap();
    std::fs::write(f.root.join("node_modules/x/index.js"), "ignored\n").unwrap();
    std::fs::write(f.root.join(".env"), "ignored\n").unwrap();
    std::fs::write(f.root.join("build.log"), "ignored\n").unwrap();
    std::fs::write(f.root.join("untracked.txt"), "not ignored\n").unwrap();
    let mut files = f.git.ls_files(&f.root).unwrap();
    files.sort();
    assert_eq!(files, [".gitignore", "README", "docs/deep/Ünï code.md", "untracked.txt"]);
    // A folder inside the repository lists its own, by their paths inside it.
    assert_eq!(f.git.ls_files(&f.root.join("docs")).unwrap(), ["deep/Ünï code.md"]);
    assert!(f.git.ls_files(&f.base).is_err(), "not a repository");

    let (tip, first) = f.git.history_tip(&f.root).unwrap();
    assert_eq!(tip, "main");
    f.git.run(&f.root, &["add", "docs"]).unwrap();
    f.git
        .run(&f.root, &["commit", "-q", "-m", "Add the doc", "-m", "It says why;\nin two lines."])
        .unwrap();
    commit(&f, &f.root, "a.txt", "third");
    let all = f.git.log(&f.root, "main", None, 100, false).unwrap();
    let subjects: Vec<&str> = all.iter().map(|c| c.subject.as_str()).collect();
    assert_eq!(subjects, ["third", "Add the doc", "first"]);
    assert_eq!(all[1].body, "It says why;\nin two lines.");
    assert_eq!(all[1].files, ["docs/deep/Ünï code.md"]);
    assert_eq!(all[2].files, [".gitignore", "README"]);
    assert!(all.iter().all(|c| c.sha.len() == 40 && c.at_ms > 1_600_000_000_000));
    assert_eq!(all[2].sha, first);
    // Only the new ones, the newest two, and only what touched a folder.
    let new = f.git.log(&f.root, "main", Some(&first), 100, false).unwrap();
    assert_eq!(new.len(), 2);
    assert_eq!(f.git.log(&f.root, "main", None, 1, false).unwrap()[0].subject, "third");
    let here = f.git.log(&f.root.join("docs"), "main", None, 100, true).unwrap();
    assert_eq!(here.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>(), ["Add the doc"]);
    assert!(f.git.log(&f.root, "--all", None, 5, false).is_err(), "never an option");
    // A branch that is not the main one is not its history.
    f.git.run(&f.root, &["checkout", "-q", "-b", "side"]).unwrap();
    commit(&f, &f.root, "side.txt", "on the side");
    assert_eq!(f.git.history_tip(&f.root).unwrap().0, "main");
    assert_eq!(f.git.log(&f.root, "main", None, 100, false).unwrap().len(), 3);

    // Text that is no log gives nothing, and never panics.
    assert!(log::parse_log("").is_empty());
    assert!(log::parse_log("\x1enot a sha\x1f1\x1fs\x1fb\x1f\n").is_empty());
    assert!(log::parse_log("\x1eabcdef1\x1fnot a time\x1fs\x1fb\x1f").is_empty());
    assert_eq!(log::parse_log("junk\x1eabcdef1\x1f12\x1fs\x1f\x1f\n\na b.txt\n").len(), 1);
}

/// A file is dated by the last commit that changed it (KB6.6): paths inside the folder asked
/// about, the newest commit first; what is changed and not committed is said apart.
#[test]
fn files_dated_by_their_last_commit() {
    let f = fixture();
    // git, on a given day.
    let on = |day: &str, args: &[&str]| {
        let mut c = std::process::Command::new("git");
        c.current_dir(&f.root).args(args);
        for (k, v) in f.git.env.iter().flatten() {
            c.env(k, v);
        }
        c.env("GIT_COMMITTER_DATE", day).env("GIT_AUTHOR_DATE", day);
        assert!(c.output().unwrap().status.success(), "git {args:?}");
    };
    std::fs::create_dir_all(f.root.join("docs")).unwrap();
    std::fs::write(f.root.join("docs/a.md"), "a\n").unwrap();
    std::fs::write(f.root.join("b.txt"), "b\n").unwrap();
    on("2020-01-02T00:00:00Z", &["add", "."]);
    on("2020-01-02T00:00:00Z", &["commit", "-q", "-m", "old"]);
    std::fs::write(f.root.join("docs/a.md"), "a again\n").unwrap();
    on("2024-05-06T00:00:00Z", &["commit", "-q", "-am", "new"]);
    let dates = f.git.file_dates(&f.root, 100);
    assert_eq!(dates.get("docs/a.md"), Some(&1_714_953_600_000));
    assert_eq!(dates.get("b.txt"), Some(&1_577_923_200_000));
    // A folder inside the repository: its own paths.
    let inner = f.git.file_dates(&f.root.join("docs"), 100);
    assert_eq!(inner.keys().collect::<Vec<_>>(), ["a.md"]);
    // The newest commits only.
    assert!(!f.git.file_dates(&f.root, 1).contains_key("b.txt"));
    assert!(f.git.changed_files(&f.root).is_empty());
    std::fs::write(f.root.join("b.txt"), "changed\n").unwrap();
    std::fs::write(f.root.join("docs/a.md"), "staged\n").unwrap();
    f.git.run(&f.root, &["add", "docs/a.md"]).unwrap();
    let changed = f.git.changed_files(&f.root);
    assert!(changed.contains("b.txt") && changed.contains("docs/a.md"), "{changed:?}");
    assert_eq!(f.git.changed_files(&f.root.join("docs")).into_iter().collect::<Vec<_>>(), ["a.md"]);
    assert!(f.git.file_dates(&f.base, 10).is_empty(), "not a repository");
    assert!(
        log::parse_dates("junk\x1enot a time\nx\n", &std::collections::HashSet::new()).is_empty()
    );
    assert!(f.git.shallow_boundary(&f.root).is_empty(), "a whole clone");

    // A shallow clone: its boundary commit holds every file, and dates none of them.
    let shallow = f.base.join("shallow");
    let url = format!("file://{}", f.root.display());
    f.git.run(&f.base, &["clone", "-q", "--depth", "1", &url, &shallow.to_string_lossy()]).unwrap();
    let edge = f.git.shallow_boundary(&shallow);
    assert_eq!(edge.len(), 1, "{edge:?}");
    assert!(f.git.file_dates(&shallow, 100).is_empty(), "the boundary dates nothing");
    std::fs::write(shallow.join("b.txt"), "after the clone\n").unwrap();
    let mut c = std::process::Command::new("git");
    c.current_dir(&shallow).args(["commit", "-q", "-am", "later"]);
    for (k, v) in f.git.env.iter().flatten() {
        c.env(k, v);
    }
    c.env("GIT_COMMITTER_DATE", "2025-01-01T00:00:00Z")
        .env("GIT_AUTHOR_DATE", "2025-01-01T00:00:00Z");
    assert!(c.output().unwrap().status.success());
    let dates = f.git.file_dates(&shallow, 100);
    assert_eq!(dates.keys().collect::<Vec<_>>(), ["b.txt"], "a commit after it does");
}

/// The default branch the remote told, apart from a guess.
#[test]
fn the_default_branch_told_or_guessed() {
    let f = fixture();
    assert_eq!(f.git.told_default_branch(&f.root).as_deref(), Some("main"), "a clone's");
    // Its remote's HEAD never said: the default branch is a guess.
    f.git.run(&f.root, &["remote", "set-head", "origin", "-d"]).unwrap();
    assert_eq!(f.git.told_default_branch(&f.root), None);
    assert_eq!(f.git.default_branch(&f.root).as_deref(), Some("main"), "guessed");
}

/// Two checkouts of one history share their root commits, wherever they live; an unrelated
/// repository shares none; a repository with no commits has none.
#[test]
fn root_commits_tell_one_history_from_another() {
    let f = fixture();
    let ours = f.git.root_commits(&f.root).unwrap();
    assert_eq!(ours.len(), 1, "{ours:?}");
    commit(&f, &f.root, "more.txt", "more");
    assert_eq!(f.git.root_commits(&f.root).unwrap(), ours, "new commits keep the root");
    // A clone (or a copy, or the same repository moved) has the same root.
    f.git.run(&f.base, &["clone", "-q", "remote.git", "clone"]).unwrap();
    assert_eq!(f.git.root_commits(&f.base.join("clone")).unwrap(), ours);
    // An orphan branch adds a root; one in common is enough to tell.
    f.git.run(&f.root, &["checkout", "-q", "--orphan", "pages"]).unwrap();
    f.git.run(&f.root, &["commit", "-q", "-m", "pages"]).unwrap();
    let both = f.git.root_commits(&f.root).unwrap();
    assert_eq!(both.len(), 2);
    assert!(both.contains(&ours[0]));
    // Another repository: nothing in common.
    f.git.run(&f.base, &["init", "-q", "other"]).unwrap();
    let other = f.base.join("other");
    assert_eq!(f.git.root_commits(&other).unwrap(), Vec::<String>::new(), "no commits yet");
    commit(&f, &other, "x", "x");
    let theirs = f.git.root_commits(&other).unwrap();
    assert_eq!(theirs.len(), 1);
    assert!(!both.contains(&theirs[0]));
}

/// The repository moved (`mv`) with one worktree inside it and one outside: git in both is
/// broken until `worktree repair` runs from the new place, then both work, their work intact.
/// The records (`linked`) and the `.git` files (`gitfile_target`) say where things were.
#[test]
fn worktrees_work_again_after_their_repository_moved() {
    let f = fixture();
    let outside = f.base.join("wts/feat");
    let inside = f.root.join(".ptyro/worktrees/fix");
    for (wt, b) in [(&outside, "feat"), (&inside, "fix")] {
        let src = Source::NewBranch { branch: b.into(), base: "main".into() };
        f.git.worktree_add(&f.root, wt, &src).unwrap();
        std::fs::write(
            f.git.git_dir(wt).unwrap().join("ptyro.json"),
            format!(r#"{{"id":"w-{b}","project":"p1","name":"{b}"}}"#),
        )
        .unwrap();
    }
    std::fs::write(outside.join("work.txt"), "unsaved\n").unwrap();
    commit(&f, &inside, "fix.txt", "fixed");
    let before = f.git.linked(&f.root);
    assert_eq!(before.iter().map(|l| l.name.as_str()).collect::<Vec<_>>(), ["feat", "fix"]);
    assert_eq!(before[0].path.as_deref(), Some(outside.as_path()));
    assert_eq!(
        (before[0].project.as_deref(), before[0].worktree.as_deref()),
        (Some("p1"), Some("w-feat"))
    );

    let moved = f.base.join("elsewhere/repo");
    std::fs::create_dir_all(moved.parent().unwrap()).unwrap();
    std::fs::rename(&f.root, &moved).unwrap();
    let inside_now = moved.join(".ptyro/worktrees/fix");
    assert!(f.git.status(&outside, None).is_err(), "its .git file points at the old place");
    assert!(f.git.status(&inside_now, None).is_err());
    assert_eq!(gitfile_target(&outside), Some(f.root.join(".git/worktrees/feat")));
    // The moved repository's records still name the old places.
    let records = f.git.linked(&moved);
    assert_eq!(records[1].path.as_deref(), Some(inside.as_path()));
    assert!(!f.git.belongs(&outside, &moved));

    f.git.worktree_repair(&moved, &outside).unwrap();
    f.git.worktree_repair(&moved, &inside_now).unwrap();
    assert!(f.git.belongs(&outside, &moved) && f.git.belongs(&inside_now, &moved));
    let s = f.git.status(&outside, Some("main")).unwrap();
    assert_eq!((s.branch.as_deref(), s.untracked), (Some("feat"), 1), "its work is there");
    assert_eq!(f.git.status(&inside_now, Some("main")).unwrap().base_ahead, 1);
    assert_eq!(f.git.linked(&moved)[1].path.as_deref(), Some(inside_now.as_path()));
    let list = f.git.worktree_list(&moved).unwrap();
    assert_eq!(list.len(), 3);
    assert!(list.iter().all(|e| !e.prunable), "{list:?}");
    assert_eq!(f.git.root_commits(&moved).unwrap().len(), 1);
    // A main checkout has no `.git` file to follow; a repair from an unrelated repository fails.
    assert_eq!(gitfile_target(&moved), None);
    f.git.run(&f.base, &["init", "-q", "other"]).unwrap();
    assert!(
        f.git.worktree_repair(&f.base.join("other"), &outside).is_err()
            || f.git.belongs(&outside, &moved)
    );
    assert!(f.git.belongs(&outside, &moved), "never taken by another repository");
}

#[test]
fn status_extracts_modified_files_from_porcelain_v2_capped_at_30() {
    let f = fixture();
    std::fs::write(f.root.join("README"), "edited\n").unwrap();
    std::fs::create_dir_all(f.root.join("src")).unwrap();
    std::fs::write(f.root.join("src/staged.rs"), "fn a() {}\n").unwrap();
    f.git.run(&f.root, &["add", "src/staged.rs"]).unwrap();
    std::fs::write(f.root.join("untracked.txt"), "hi\n").unwrap();
    let s = f.git.status(&f.root, Some("origin/main")).unwrap();
    assert!(s.modified_files.contains(&"README".to_owned()), "{:?}", s.modified_files);
    assert!(s.modified_files.contains(&"src/staged.rs".to_owned()), "{:?}", s.modified_files);
    assert!(s.modified_files.contains(&"untracked.txt".to_owned()), "{:?}", s.modified_files);

    // Cap at 30 paths even when more files are untracked.
    for i in 0..35 {
        std::fs::write(f.root.join(format!("extra_{i:02}.txt")), "x\n").unwrap();
    }
    let s = f.git.status(&f.root, Some("origin/main")).unwrap();
    assert_eq!(s.modified_files.len(), 30);
}
