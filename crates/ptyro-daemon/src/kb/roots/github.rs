//! A GitHub account as a source (SPEC §25.6.6, ROADMAP KB6.2): `ptyro ingest gh:OWNER`.
//!
//! **The account is a root** of kind `account` at `<data>/kb/repos/<owner>`. It reads no file
//! itself. Its pass lists the account's repositories with `gh`, as the root's profile (its own
//! `gh` login, `GH_CONFIG_DIR`), every `kb.github_every` or when it is named: archived ones and
//! forks are left out, and so are those `only` and `except` leave out.
//!
//! **Each repository is a root of its own**, a `folder` at `<data>/kb/repos/<owner>/<repo>`,
//! cloned shallow (`--depth 1`) by `gh repo clone` and read as any folder is. It is cloned again
//! only when the head of its default branch moved on GitHub, into a folder beside it that then
//! takes its place, so a clone that fails leaves the last one read. A repository that is one of
//! your projects is read from your checkout, never twice: it is not cloned, and a clone of it
//! goes.
//!
//! **A clone that stalls is stopped.** One that writes nothing (no file, no byte, no progress
//! line) for [`STALL`] is killed with its process group (an ssh key waiting on a passphrase,
//! a network that went away). Three network failures in a row stop the account's pass: the
//! rest wait for the next. Each failure says its kind ([`GhFailure`]) and, for sign-in, the fix.
//!
//! `ptyro project clone` ([`Daemon::project_clone`]) is here too: a whole clone, as a project.

use std::collections::HashSet;
use std::ffi::OsString;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ptyro_core::kb::{
    GhFailure, KbPlan, KbRoot, RootGithub, RootKind, RootOptions, RootSpec, RootState,
};
use ptyro_core::model::{DEFAULT_PROFILE, new_id};
use ptyro_core::sync::MutexExt;
use ptyro_core::{Error, ErrorCode, now_ms};
use ptyro_protocol::Reply;
use ptyro_store::kb::KbDb;
use serde_json::Value;

use super::{Daemon, blocking, store_err};

/// A clone that writes nothing for this long is stopped.
const STALL: Duration = Duration::from_secs(45);
/// Network failures in a row that stop an account's pass.
const NETWORK_STOP: u32 = 3;
/// How long one listing of an account may take.
const LIST_TIMEOUT: Duration = Duration::from_secs(120);
/// The account's repositories, a page at a time (`gh api graphql --paginate`).
const QUERY: &str = "query($owner: String!, $endCursor: String) { repositoryOwner(login: $owner) { repositories(first: 100, after: $endCursor, ownerAffiliations: OWNER, orderBy: {field: NAME, direction: ASC}) { nodes { name isArchived isFork url defaultBranchRef { name target { oid } } } pageInfo { hasNextPage endCursor } } } }";

/// The accounts' part of the roots.
#[derive(Default)]
pub(super) struct Github {
    /// Accounts asked for by name (`kb sync`, `ingest` again): listed now, whenever they
    /// were last.
    forced: std::sync::Mutex<HashSet<String>>,
}

/// One repository of an account, as GitHub lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Listed {
    pub name: String,
    pub url: String,
    pub archived: bool,
    pub fork: bool,
    /// Its default branch and that branch's head; `None`: an empty repository.
    pub head: Option<(String, String)>,
}

/// The repositories `gh api graphql --jq '…nodes[]'` printed, one object a line.
pub(crate) fn parse_listing(out: &str) -> Vec<Listed> {
    out.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .filter_map(|v| {
            let name = v["name"].as_str()?.to_owned();
            let branch = &v["defaultBranchRef"];
            let head = match (branch["name"].as_str(), branch["target"]["oid"].as_str()) {
                (Some(b), Some(oid)) => Some((b.to_owned(), oid.to_owned())),
                _ => None,
            };
            Some(Listed {
                url: v["url"].as_str().map(str::to_owned).unwrap_or_default(),
                archived: v["isArchived"].as_bool().unwrap_or(false),
                fork: v["isFork"].as_bool().unwrap_or(false),
                head,
                name,
            })
        })
        .collect()
}

/// A GitHub login (`acme`, `acme-corp`): letters, digits and single hyphens, at most 39.
pub(crate) fn owner_ok(owner: &str) -> bool {
    !owner.is_empty()
        && owner.len() <= 39
        && !owner.starts_with('-')
        && !owner.ends_with('-')
        && !owner.contains("--")
        && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// A repository's name: letters, digits, `.`, `_` and `-`, never `.` or `..` alone.
fn repo_ok(repo: &str) -> bool {
    !repo.is_empty()
        && repo.len() <= 100
        && repo != "."
        && repo != ".."
        && repo.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// `owner/repo` of a GitHub address, lower case, whatever its form: `acme/app`,
/// `https://github.com/acme/app(.git)`, `git@github.com:acme/app.git`,
/// `ssh://git@github.com/acme/app`. `None`: not a repository on github.com.
pub(crate) fn github_slug(s: &str) -> Option<(String, String)> {
    let s = s.trim().trim_end_matches('/');
    let rest = if let Some(r) = s.strip_prefix("git@github.com:") {
        r
    } else if let Some((scheme, r)) = s.split_once("://") {
        if !matches!(scheme, "https" | "http" | "ssh" | "git") {
            return None;
        }
        let r = r.rsplit_once('@').map_or(r, |(_, host)| host);
        r.strip_prefix("github.com/").or_else(|| r.strip_prefix("www.github.com/"))?
    } else if s.contains(':') || s.starts_with('/') || s.starts_with('.') || s.starts_with('~') {
        return None;
    } else {
        s
    };
    let rest = rest.strip_suffix(".git").unwrap_or(rest);
    let (owner, repo) = rest.split_once('/')?;
    (owner_ok(owner) && repo_ok(repo)).then(|| (owner.to_owned(), repo.to_owned()))
}

/// What kind of failure `gh` or git said it had, from its words.
pub(crate) fn failure_of(said: &str) -> Option<GhFailure> {
    let s = said.to_ascii_lowercase();
    let any = |words: &[&str]| words.iter().any(|w| s.contains(w));
    if any(&[
        "gh auth login",
        "not logged in",
        "authentication",
        "bad credentials",
        "http 401",
        "could not read username",
        "requires authentication",
        "token",
    ]) {
        Some(GhFailure::SignIn)
    } else if any(&[
        "could not resolve to a",
        "not found",
        "http 404",
        "http 403",
        "permission denied",
        "access denied",
        "repository not found",
        "does not exist",
    ]) {
        Some(GhFailure::Access)
    } else if any(&[
        "error connecting",
        "could not resolve host",
        "dial tcp",
        "connection refused",
        "connection reset",
        "network is unreachable",
        "timed out",
        "timeout",
        "tls handshake",
        "no such host",
        "unable to access",
        "temporary failure",
    ]) {
        Some(GhFailure::Network)
    } else {
        None
    }
}

/// A failure in a line: its kind first, then what was said, and the fix where there is one.
fn failure_line(kind: Option<GhFailure>, said: &str, profile: &str) -> String {
    let said = said.lines().map(str::trim).filter(|l| !l.is_empty()).last().unwrap_or("it failed");
    match kind {
        Some(GhFailure::SignIn) => format!(
            "sign-in: {said} (`ptyro profile login {profile} gh` signs this profile's gh in)"
        ),
        Some(GhFailure::Stalled) => format!(
            "stalled: it wrote nothing for {}s and was stopped (`ptyro kb sync` tries again)",
            stall().as_secs()
        ),
        Some(k) => format!("{}: {said}", k.as_str()),
        None => said.to_owned(),
    }
}

fn stall() -> Duration {
    ptyro_core::test_knob("PTYRO_TEST_GH_STALL_MS")
        .and_then(|ms| ms.parse().ok())
        .map(Duration::from_millis)
        .unwrap_or(STALL)
}

/// How `gh` missing is said: with the way to install it.
fn no_gh() -> String {
    let fix = ptyro_agents::locate::install_fix("gh").map(|f| format!("; {f}")).unwrap_or_default();
    format!("the GitHub CLI (`gh`) isn't installed: reading a GitHub account needs it{fix}")
}

/// Everything under `dir`, counted (files and bytes): what a clone wrote so far.
fn written(dir: &Path) -> (u64, u64) {
    let (mut files, mut bytes) = (0, 0);
    let mut todo = vec![dir.to_owned()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                todo.push(e.path());
            } else {
                files += 1;
                bytes += m.len();
            }
        }
    }
    (files, bytes)
}

/// Run a clone (`argv`) that writes into `dest`, in its own process group, and stop it when
/// it writes nothing (no file under `dest`, no byte on its pipes) for [`STALL`].
/// `Err((kind, what was said))`.
pub(crate) fn run_clone(
    argv: &[String],
    env: &[(OsString, OsString)],
    dest: &Path,
) -> Result<(), (Option<GhFailure>, String)> {
    run_clone_with(argv, env, dest, stall())
}

fn run_clone_with(
    argv: &[String],
    env: &[(OsString, OsString)],
    dest: &Path,
    limit: Duration,
) -> Result<(), (Option<GhFailure>, String)> {
    let mut cmd = std::process::Command::new(&argv[0]);
    cmd.args(&argv[1..])
        .env_clear()
        .envs(env.iter().cloned())
        .env("GH_PROMPT_DISABLED", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    ptyro_core::os::detach(&mut cmd);
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err((
                None,
                if argv[0] == "gh" { no_gh() } else { format!("{}: {e}", argv[0]) },
            ));
        }
        Err(e) => return Err((None, format!("{}: {e}", argv[0]))),
    };
    let heard = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let said = Arc::new(std::sync::Mutex::new(Vec::<u8>::new()));
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        let (heard, said) = (Arc::clone(&heard), Arc::clone(&said));
        std::thread::spawn(move || {
            let Some(mut p) = pipe else { return };
            let mut buf = [0u8; 4096];
            while let Ok(n) = p.read(&mut buf) {
                if n == 0 {
                    break;
                }
                heard.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
                let mut s = said.locked();
                s.extend_from_slice(&buf[..n]);
                // (The end of what it says is what counts.)
                if s.len() > 16 * 1024 {
                    let cut = s.len() - 8 * 1024;
                    s.drain(..cut);
                }
            }
        })
    };
    let out = drain(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let err = drain(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let mut last = (u64::MAX, u64::MAX, u64::MAX);
    let mut moved = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(e) => return Err((None, e.to_string())),
        }
        let (files, bytes) = written(dest);
        let now = (files, bytes, heard.load(std::sync::atomic::Ordering::Relaxed));
        if now != last {
            (last, moved) = (now, Instant::now());
        } else if moved.elapsed() >= limit {
            let pid = child.id();
            let _ = ptyro_pty::signal_group(pid, ptyro_pty::Signal::TERM);
            std::thread::sleep(Duration::from_millis(200));
            let _ = ptyro_pty::signal_group(pid, ptyro_pty::Signal::KILL);
            let _ = child.kill();
            let _ = child.wait();
            let _ = (out.join(), err.join());
            return Err((Some(GhFailure::Stalled), String::new()));
        }
        std::thread::sleep(Duration::from_millis(100).min(limit / 4));
    };
    let _ = (out.join(), err.join());
    if status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&said.locked()).into_owned();
    Err((failure_of(&said), said))
}

/// List `owner`'s repositories with `gh` in `env`: `Err((kind, what was said))`.
fn list(
    env: &[(OsString, OsString)],
    owner: &str,
) -> Result<Vec<Listed>, (Option<GhFailure>, String)> {
    let mut cmd = std::process::Command::new("gh");
    cmd.args(["api", "graphql", "--paginate"])
        .arg("--jq")
        .arg(".data.repositoryOwner.repositories.nodes[]")
        .arg("-F")
        .arg(format!("owner={owner}"))
        .arg("-f")
        .arg(format!("query={QUERY}"))
        .env_clear()
        .envs(env.iter().cloned())
        .env("GH_PROMPT_DISABLED", "1")
        .env("NO_COLOR", "1")
        .stdin(Stdio::null());
    let out = match crate::github::output_bounded(cmd, LIST_TIMEOUT) {
        Ok(o) => o,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err((None, no_gh())),
        Err(e) if e.kind() == std::io::ErrorKind::TimedOut => {
            return Err((
                Some(GhFailure::Network),
                format!("gh didn't answer within {}s", LIST_TIMEOUT.as_secs()),
            ));
        }
        Err(e) => return Err((None, format!("gh: {e}"))),
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr).into_owned();
        let said = if said.trim().is_empty() { stdout.into_owned() } else { said };
        return Err((failure_of(&said), said));
    }
    Ok(parse_listing(&stdout))
}

impl Daemon {
    /// Where the accounts' clones are: `<data>/kb/repos`.
    pub(crate) fn kb_repos_dir(&self) -> PathBuf {
        let dir = self.paths.data.join("kb").join("repos");
        ptyro_core::os::canonicalize(&dir).unwrap_or(dir)
    }

    /// Whether `root` is a clone of an account's repository (in ptyro's own folder, and read).
    pub(super) fn kb_is_clone(&self, root: &KbRoot) -> bool {
        root.options.github.as_ref().is_some_and(|g| g.repo.is_some())
            && ptyro_core::os::path_starts_with(Path::new(&root.path), &self.kb_repos_dir())
    }

    /// `kb sync NAME` named this account: it is listed now.
    pub(super) fn kb_account_force(&self, id: &str) {
        self.kb.roots.github.forced.locked().insert(id.to_owned());
    }

    /// A repository's clone is wanted (it has none): its account is listed and clones it.
    pub(super) async fn kb_clone_wanted(self: &Arc<Self>, db: &KbDb, root: &KbRoot) {
        let Some(owner) = root.options.github.as_ref().map(|g| g.owner.clone()) else { return };
        let Ok(roots) = db.roots().await else { return };
        let account = roots.into_iter().find(|r| {
            r.kind == RootKind::Account
                && r.options.github.as_ref().is_some_and(|g| g.owner.eq_ignore_ascii_case(&owner))
        });
        // (Not while it is being listed: that one clones it already.)
        if let Some(a) = account
            && !self.kb.roots.passes.locked().get(&a.id).is_some_and(|p| p.running)
        {
            self.kb_account_force(&a.id);
            self.kb_roots_kick(vec![a.id]);
        }
    }

    /// The environment `gh` and git run in as `profile`: its accounts and identity.
    async fn kb_gh_env(
        self: &Arc<Self>,
        profile: &str,
    ) -> Result<Vec<(OsString, OsString)>, Error> {
        let plan = self.profile_plan(profile).await?;
        Ok(plan.apply(self.base_env().iter().cloned()))
    }

    /// The local projects by the GitHub repository they are a checkout of (`owner/repo`, lower
    /// case), each with its slug.
    fn kb_projects_on_github(&self) -> Vec<((String, String), String)> {
        let reg = self.registry.locked();
        reg.projects
            .iter()
            .filter(|p| p.machine.is_none())
            .filter_map(|p| {
                let (o, r) = github_slug(p.remote_url.as_deref()?)?;
                Some(((o.to_ascii_lowercase(), r.to_ascii_lowercase()), p.slug.clone()))
            })
            .collect()
    }

    /// **`KbIngest` of `gh:OWNER`**: the account's root, made or found, and its pass asked for.
    pub(super) async fn kb_ingest_account(
        self: &Arc<Self>,
        spec: RootSpec,
        owner: &str,
    ) -> Result<Reply, Error> {
        let db = self.kb_db()?;
        let owner = owner.trim().trim_start_matches('@');
        if !owner_ok(owner) {
            return Err(Error::invalid(format!(
                "{owner:?} isn't a GitHub account's name: `ptyro ingest gh:acme` reads acme's repositories"
            )));
        }
        let profile = self.check_profile(spec.profile.clone().filter(|p| !p.trim().is_empty()))?;
        let mut asked = spec.options.github.clone().unwrap_or_default();
        let clean = |l: Vec<String>| -> Vec<String> {
            l.iter()
                .flat_map(|s| s.split(','))
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        };
        (asked.only, asked.except) = (clean(asked.only), clean(asked.except));
        if let Some(bad) = asked.only.iter().chain(&asked.except).find(|r| !repo_ok(r)) {
            return Err(Error::invalid(format!("{bad:?} isn't a repository's name")));
        }
        let dir = self.kb_repos_dir();
        std::fs::create_dir_all(&dir)
            .map_err(|e| Error::internal(format!("{}: {e}", dir.display())))?;
        let dir = ptyro_core::os::canonicalize(&dir).unwrap_or(dir);
        let path = dir.join(owner.to_ascii_lowercase());
        let text = path.to_string_lossy().into_owned();
        let roots = db.roots().await.map_err(store_err)?;
        let found = roots.iter().find(|r| {
            r.kind == RootKind::Account
                && r.options.github.as_ref().is_some_and(|g| g.owner.eq_ignore_ascii_case(owner))
        });
        let (root, existing) = match found {
            Some(r) => {
                if self.kb.roots.removing.locked().contains(&r.id) {
                    return Err(Error::new(
                        ErrorCode::Busy,
                        format!("{} is being removed: try again in a moment", r.name),
                    ));
                }
                if profile.is_some() && profile != r.profile {
                    return Err(Error::invalid(format!(
                        "{} is read for {}: `ptyro kb rm {}`, then ingest it for another profile",
                        r.name,
                        r.profile
                            .as_deref()
                            .map_or("every profile".to_owned(), |p| format!("profile {p}")),
                        ptyro_core::kb::root_word(&r.name, &r.id)
                    )));
                }
                let mut root = r.clone();
                let had = root.options.github.clone().unwrap_or_default();
                if asked.only != had.only || asked.except != had.except {
                    let g = RootGithub {
                        only: asked.only.clone(),
                        except: asked.except.clone(),
                        ..had
                    };
                    root.options.github = Some(g);
                    db.put_root(root.clone()).await.map_err(store_err)?;
                }
                (root, true)
            }
            None => {
                let base = format!("github.com/{owner}");
                let (mut name, mut k) = (base.clone(), 1);
                while roots.iter().any(|r| r.name == name) {
                    k += 1;
                    name = format!("{base}-{k}");
                }
                let github = RootGithub {
                    owner: owner.to_owned(),
                    only: asked.only.clone(),
                    except: asked.except.clone(),
                    ..RootGithub::default()
                };
                let root = KbRoot {
                    id: new_id(),
                    name,
                    kind: RootKind::Account,
                    path: text,
                    project: None,
                    profile: profile.clone(),
                    options: RootOptions { github: Some(github), ..spec.options.clone() },
                    head: None,
                    state: RootState::Syncing,
                    error: None,
                    added_ms: Some(now_ms()),
                    synced_ms: None,
                };
                db.put_root(root.clone()).await.map_err(store_err)?;
                (root, false)
            }
        };
        self.kb_account_force(&root.id);
        self.kb_roots_kick(vec![root.id.clone()]);
        let plan = KbPlan {
            existing,
            git: true,
            account: Some(root.profile.clone().unwrap_or_else(|| DEFAULT_PROFILE.to_owned())),
            ..KbPlan::default()
        };
        let counts = db.root_counts().await.map_err(store_err)?;
        Ok(Reply::KbIngested { root: self.kb_root_info(root, &counts), plan })
    }

    /// The repositories' roots of the account `owner`.
    fn kb_account_repos(roots: &[KbRoot], owner: &str) -> Vec<KbRoot> {
        roots
            .iter()
            .filter(|r| r.kind != RootKind::Account)
            .filter(|r| {
                r.options
                    .github
                    .as_ref()
                    .is_some_and(|g| g.repo.is_some() && g.owner.eq_ignore_ascii_case(owner))
            })
            .cloned()
            .collect()
    }

    /// **An account's pass**: list its repositories (when it is time, or it was named), clone
    /// each that is new or moved, and drop those no longer taken. What goes wrong is said on
    /// the account (a listing) or on the repository (a clone).
    pub(super) async fn kb_account_pass(
        self: &Arc<Self>,
        db: &KbDb,
        root: &KbRoot,
    ) -> Result<(), Error> {
        let Some(g) = root.options.github.clone() else {
            return Err(Error::internal(format!("{} names no GitHub account", root.name)));
        };
        let profile = root.profile.clone().unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
        let forced = self.kb.roots.github.forced.locked().remove(&root.id);
        let every = self.config().kb.github_every();
        let due = forced
            || g.listed_ms.is_none_or(|at| now_ms().saturating_sub(at) >= every.as_millis() as u64);
        let roots = db.roots().await.map_err(store_err)?;
        let repos = Self::kb_account_repos(&roots, &g.owner);
        let env = self.kb_gh_env(&profile).await?;
        if !due {
            // Not listed now: only a clone that went (deleted by hand) is made again.
            for r in repos.iter().filter(|r| !Path::new(&r.path).exists()) {
                let rg = r.options.github.clone().unwrap_or_default();
                let head = rg.cloned.clone().zip(rg.branch.clone()).map(|(h, b)| (b, h));
                let one = Listed {
                    name: rg.repo.clone().unwrap_or_default(),
                    url: rg.url.clone().unwrap_or_default(),
                    archived: false,
                    fork: false,
                    head,
                };
                let _ = self.kb_repo_clone(db, root, &g, &one, Some(r), &env, &profile).await;
            }
            return self.kb_account_done(db, root, None).await;
        }
        db.set_root_state(root.id.clone(), RootState::Syncing, None, None)
            .await
            .map_err(store_err)?;
        let (owner, envl) = (g.owner.clone(), env.clone());
        let listed =
            tokio::task::spawn_blocking(move || list(&envl, &owner)).await.map_err(blocking)?;
        let listed = match listed {
            Ok(l) => l,
            Err((kind, said)) => {
                let why = failure_line(kind, &said, &profile);
                db.set_root_state(root.id.clone(), RootState::Error, Some(why), None)
                    .await
                    .map_err(store_err)?;
                return Ok(());
            }
        };
        let projects = self.kb_projects_on_github();
        let mine = |name: &str| {
            let key = (g.owner.to_ascii_lowercase(), name.to_ascii_lowercase());
            projects.iter().find(|(k, _)| *k == key).map(|(_, slug)| slug.clone())
        };
        let mut skipped = (0u32, 0u32, 0u32);
        let mut theirs = Vec::new();
        let mut wanted: Vec<Listed> = Vec::new();
        for l in listed {
            if l.archived {
                skipped.0 += 1;
            } else if l.fork {
                skipped.1 += 1;
            } else if !g.takes(&l.name) {
                skipped.2 += 1;
            } else if let Some(slug) = mine(&l.name) {
                theirs.push(format!("{}={slug}", l.name));
            } else if l.head.is_some() && repo_ok(&l.name) {
                wanted.push(l);
            }
        }
        // Those no longer taken (gone from GitHub, archived, left out, a project of yours now).
        for r in &repos {
            let name = r.options.github.as_ref().and_then(|g| g.repo.clone()).unwrap_or_default();
            if !wanted.iter().any(|l| l.name.eq_ignore_ascii_case(&name)) {
                self.kb_repo_forget(r.clone());
            }
        }
        let of = wanted.len() as u64;
        self.kb_root_progress(root, 0, of);
        let mut in_a_row = 0;
        let mut stopped = None;
        for (i, l) in wanted.iter().enumerate() {
            let had = repos.iter().find(|r| {
                r.options
                    .github
                    .as_ref()
                    .and_then(|g| g.repo.as_deref())
                    .is_some_and(|n| n.eq_ignore_ascii_case(&l.name))
            });
            match self.kb_repo_clone(db, root, &g, l, had, &env, &profile).await? {
                Some(GhFailure::Network) => {
                    in_a_row += 1;
                    if in_a_row >= NETWORK_STOP {
                        stopped = Some(format!(
                            "stopped after {NETWORK_STOP} network failures in a row: {} of {of} repositories wait for the next pass (`ptyro kb sync {}`)",
                            wanted.len() - i - 1,
                            ptyro_core::kb::root_word(&root.name, &root.id)
                        ));
                        break;
                    }
                }
                _ => in_a_row = 0,
            }
            self.kb_root_progress(root, i as u64 + 1, of);
        }
        let mut notes = Vec::new();
        if let Some(s) = stopped {
            notes.push(s);
        }
        let n = |k: u32, what: &str| (k > 0).then(|| format!("{k} {what}"));
        let left: Vec<String> =
            [n(skipped.0, "archived"), n(skipped.1, "forks"), n(skipped.2, "left out")]
                .into_iter()
                .flatten()
                .collect();
        if !left.is_empty() {
            notes.push(format!("not read: {}", left.join(", ")));
        }
        if !theirs.is_empty() {
            let named: Vec<String> = theirs
                .iter()
                .map(|t| {
                    t.split_once('=').map_or(t.clone(), |(r, p)| format!("{r} (as project {p})"))
                })
                .collect();
            notes.push(format!("read from your checkout: {}", named.join(", ")));
        }
        let now = db.root(root.id.clone()).await.map_err(store_err)?;
        let Some(mut now) = now else { return Ok(()) };
        if let Some(ng) = now.options.github.as_mut() {
            ng.listed_ms = Some(now_ms());
            ng.projects = theirs;
        }
        db.put_root(now.clone()).await.map_err(store_err)?;
        self.kb_root_progress(root, of, of);
        let note = (!notes.is_empty()).then(|| notes.join("; "));
        self.kb_account_done(db, &now, Some(note)).await
    }

    /// The account's pass ended: `ok`, with what there is to say (`None`: what it said before).
    async fn kb_account_done(
        &self,
        db: &KbDb,
        root: &KbRoot,
        note: Option<Option<String>>,
    ) -> Result<(), Error> {
        let Some(now) = db.root(root.id.clone()).await.map_err(store_err)? else { return Ok(()) };
        let error = match note {
            Some(n) => n,
            None if now.state == RootState::Error => None,
            None => now.error.clone(),
        };
        let root = KbRoot { state: RootState::Ok, error, synced_ms: Some(now_ms()), ..now };
        db.put_root(root).await.map_err(store_err)
    }

    /// Clone one repository of an account when it is new, its head moved or its clone went;
    /// make its root when it has none, and ask for a pass over it. The failure's kind, if it
    /// failed (said on the repository's root).
    #[allow(clippy::too_many_arguments)]
    async fn kb_repo_clone(
        self: &Arc<Self>,
        db: &KbDb,
        account: &KbRoot,
        g: &RootGithub,
        l: &Listed,
        had: Option<&KbRoot>,
        env: &[(OsString, OsString)],
        profile: &str,
    ) -> Result<Option<GhFailure>, Error> {
        let dir = PathBuf::from(&account.path);
        let path =
            had.map_or_else(|| dir.join(l.name.to_ascii_lowercase()), |r| PathBuf::from(&r.path));
        let head = l.head.as_ref().map(|(_, h)| h.clone());
        let fresh = had.is_some_and(|r| {
            r.options.github.as_ref().and_then(|g| g.cloned.clone()) == head && path.exists()
        });
        if fresh {
            return Ok(None);
        }
        let mut root = match had {
            Some(r) => r.clone(),
            None => {
                let roots = db.roots().await.map_err(store_err)?;
                let base = format!("{}/{}", g.owner, l.name);
                let (mut name, mut k) = (base.clone(), 1);
                while roots.iter().any(|r| r.name == name) {
                    k += 1;
                    name = format!("{base}-{k}");
                }
                KbRoot {
                    id: new_id(),
                    name,
                    kind: RootKind::Folder,
                    path: path.to_string_lossy().into_owned(),
                    project: None,
                    profile: account.profile.clone(),
                    // (What the account was asked to read: comments, code, commits, globs.)
                    options: RootOptions { github: None, once: false, ..account.options.clone() },
                    head: None,
                    state: RootState::Syncing,
                    error: None,
                    added_ms: Some(now_ms()),
                    synced_ms: None,
                }
            }
        };
        let mut rg = RootGithub {
            owner: g.owner.clone(),
            repo: Some(l.name.clone()),
            url: (!l.url.is_empty()).then(|| l.url.clone()),
            branch: l.head.as_ref().map(|(b, _)| b.clone()),
            ..root.options.github.clone().unwrap_or_default()
        };
        root.options.github = Some(rg.clone());
        root.state = RootState::Syncing;
        db.put_root(root.clone()).await.map_err(store_err)?;
        // Into a folder beside it, which then takes its place: a clone that fails leaves the
        // one read last.
        std::fs::create_dir_all(&dir)
            .map_err(|e| Error::internal(format!("{}: {e}", dir.display())))?;
        let part = dir.join(format!(".{}.part-{}", l.name.to_ascii_lowercase(), new_id()));
        let full = format!("{}/{}", g.owner, l.name);
        let mut argv: Vec<String> = vec!["gh".into(), "repo".into(), "clone".into(), full.clone()];
        argv.push(part.to_string_lossy().into_owned());
        argv.extend(["--", "--depth", "1", "--single-branch", "--progress"].map(str::to_owned));
        if let Some((b, _)) = &l.head {
            argv.extend(["--branch".to_owned(), b.clone()]);
        }
        let (envc, partc) = (env.to_vec(), part.clone());
        let cloned = tokio::task::spawn_blocking(move || run_clone(&argv, &envc, &partc))
            .await
            .map_err(blocking)?;
        match cloned {
            Ok(()) => {
                let old = dir.join(format!(".{}.old-{}", l.name.to_ascii_lowercase(), new_id()));
                let swapped = tokio::task::spawn_blocking({
                    let (path, part, old) = (path.clone(), part.clone(), old.clone());
                    move || -> std::io::Result<()> {
                        if path.exists() {
                            std::fs::rename(&path, &old)?;
                        }
                        std::fs::rename(&part, &path)?;
                        let _ = std::fs::remove_dir_all(&old);
                        Ok(())
                    }
                })
                .await
                .map_err(blocking)?;
                if let Err(e) = swapped {
                    let _ = std::fs::remove_dir_all(&part);
                    let why = format!("{}: {e}", path.display());
                    db.set_root_state(root.id.clone(), RootState::Error, Some(why), None)
                        .await
                        .map_err(store_err)?;
                    return Ok(None);
                }
                rg.cloned = head;
                rg.failure = None;
                if let Some(mut now) = db.root(root.id.clone()).await.map_err(store_err)? {
                    now.options.github = Some(rg);
                    now.error = None;
                    db.put_root(now).await.map_err(store_err)?;
                }
                self.kb_roots_kick(vec![root.id.clone()]);
                Ok(None)
            }
            Err((kind, said)) => {
                let _ = std::fs::remove_dir_all(&part);
                rg.failure = kind;
                let why = failure_line(kind, &said, profile);
                if let Some(mut now) = db.root(root.id.clone()).await.map_err(store_err)? {
                    now.options.github = Some(rg);
                    // (A repository read before keeps what was read: its last clone is there.)
                    now.state = if path.exists() && now.synced_ms.is_some() {
                        RootState::Ok
                    } else {
                        RootState::Error
                    };
                    now.error = Some(why);
                    db.put_root(now).await.map_err(store_err)?;
                }
                Ok(kind)
            }
        }
    }

    /// A repository's root goes, with what was read of it and its clone.
    pub(super) fn kb_repo_forget(self: &Arc<Self>, root: KbRoot) {
        let clone = self.kb_is_clone(&root).then(|| PathBuf::from(&root.path));
        self.kb_root_drop(root);
        if let Some(dir) = clone {
            tokio::task::spawn_blocking(move || {
                let _ = std::fs::remove_dir_all(dir);
            });
        }
    }

    /// `kb rm` of an account: its repositories go with it. Of one repository: the account
    /// leaves it out from now on (`except`), or it would be cloned again at the next listing.
    pub(super) async fn kb_remove_github(
        self: &Arc<Self>,
        db: &KbDb,
        root: &KbRoot,
    ) -> Result<(), Error> {
        let Some(g) = root.options.github.clone() else { return Ok(()) };
        let roots = db.roots().await.map_err(store_err)?;
        match &g.repo {
            None => {
                for r in Self::kb_account_repos(&roots, &g.owner) {
                    self.kb_repo_forget(r);
                }
                let dir = PathBuf::from(&root.path);
                if ptyro_core::os::path_starts_with(&dir, &self.kb_repos_dir()) {
                    tokio::task::spawn_blocking(move || {
                        let _ = std::fs::remove_dir_all(dir);
                    });
                }
            }
            Some(repo) => {
                let account = roots.into_iter().find(|r| {
                    r.kind == RootKind::Account
                        && r.options
                            .github
                            .as_ref()
                            .is_some_and(|a| a.owner.eq_ignore_ascii_case(&g.owner))
                });
                if let Some(mut a) = account
                    && let Some(ag) = a.options.github.as_mut()
                    && !ag.except.iter().any(|e| e.eq_ignore_ascii_case(repo))
                {
                    ag.except.push(repo.clone());
                    db.put_root(a).await.map_err(store_err)?;
                }
            }
        }
        Ok(())
    }

    // ── `ptyro project clone` ────────────────────────────────────────────────────────────────

    /// The folder new clones go into: `projects.clone_into`, else the folder that holds most of
    /// your projects, else your home folder.
    pub(crate) fn clone_folder(&self) -> PathBuf {
        let set = self.config().projects.clone_into;
        if !set.trim().is_empty() {
            return ptyro_core::config::expand_home(set.trim());
        }
        let parents: Vec<PathBuf> = {
            let reg = self.registry.locked();
            reg.projects
                .iter()
                .filter(|p| p.machine.is_none())
                .filter_map(|p| p.root.parent().map(Path::to_owned))
                .collect()
        };
        let mut best: Option<(usize, &PathBuf)> = None;
        for p in &parents {
            let n = parents.iter().filter(|q| *q == p).count();
            if best.is_none_or(|(m, _)| n > m) {
                best = Some((n, p));
            }
        }
        best.map(|(_, p)| p.clone()).unwrap_or_else(|| ptyro_core::config::expand_home("~"))
    }

    /// The profile of the account the knowledge base reads `owner` for, if it does.
    async fn kb_account_profile(&self, owner: &str) -> Option<String> {
        let db = self.kb_db().ok()?;
        db.roots().await.ok()?.into_iter().find_map(|r| {
            (r.kind == RootKind::Account
                && r.options.github.as_ref().is_some_and(|g| g.owner.eq_ignore_ascii_case(owner)))
            .then_some(r.profile)
            .flatten()
        })
    }

    /// **`ProjectClone`** (`ptyro project clone`, §10.1a).
    pub(crate) async fn project_clone(
        self: &Arc<Self>,
        repo: String,
        into: Option<String>,
        workspace: Option<String>,
        pin: Option<String>,
        plan: bool,
    ) -> Result<Reply, Error> {
        let repo = repo.trim().to_owned();
        let slug = github_slug(&repo);
        let pin = match pin.filter(|p| !p.trim().is_empty()) {
            Some(p) => self.check_profile(Some(p))?,
            None => match &slug {
                Some((owner, _)) => self.kb_account_profile(owner).await,
                None => None,
            },
        };
        let into = match into.as_deref().map(str::trim).filter(|i| !i.is_empty()) {
            Some(i) => {
                let p = ptyro_core::config::expand_home(i);
                if !p.is_absolute() {
                    return Err(Error::invalid(format!("{i} is not a whole path (`/…` or `~/…`)")));
                }
                p
            }
            None => self.clone_folder(),
        };
        let name = match &slug {
            Some((_, r)) => Some(r.clone()),
            None if repo.is_empty() => None,
            None => {
                let tail = repo.trim_end_matches('/').rsplit(['/', ':']).next().unwrap_or_default();
                let tail = tail.strip_suffix(".git").unwrap_or(tail);
                if !repo_ok(tail) || !repo.contains(['/', ':']) {
                    return Err(Error::invalid(format!(
                        "{repo:?} isn't a repository: `owner/repo` (on GitHub) or its URL"
                    )));
                }
                Some(tail.to_owned())
            }
        };
        let path = name.as_ref().map(|n| into.join(n));
        if plan {
            return Ok(Reply::ClonePlan {
                into: into.to_string_lossy().into_owned(),
                path: path.map(|p| p.to_string_lossy().into_owned()),
                pin,
            });
        }
        let Some(path) = path else {
            return Err(Error::invalid("say which repository to clone: `owner/repo` or its URL"));
        };
        if path.exists() {
            return Err(Error::new(
                ErrorCode::Conflict,
                format!(
                    "{} is there already: `ptyro project add {}` registers it",
                    path.display(),
                    path.display()
                ),
            ));
        }
        std::fs::create_dir_all(&into)
            .map_err(|e| Error::internal(format!("{}: {e}", into.display())))?;
        let profile = pin.clone().unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
        let env = self.kb_gh_env(&profile).await?;
        let argv: Vec<String> = match &slug {
            Some((o, r)) => vec![
                "gh".into(),
                "repo".into(),
                "clone".into(),
                format!("{o}/{r}"),
                path.to_string_lossy().into_owned(),
                "--".into(),
                "--progress".into(),
            ],
            None => vec![
                "git".into(),
                "clone".into(),
                "--progress".into(),
                repo.clone(),
                path.to_string_lossy().into_owned(),
            ],
        };
        let (envc, dest) = (env, path.clone());
        let done = tokio::task::spawn_blocking(move || run_clone(&argv, &envc, &dest))
            .await
            .map_err(blocking)?;
        if let Err((kind, said)) = done {
            let _ = std::fs::remove_dir_all(&path);
            let code = match kind {
                Some(GhFailure::Access) => ErrorCode::NotFound,
                Some(GhFailure::Network | GhFailure::Stalled) => ErrorCode::Timeout,
                _ => ErrorCode::Unsupported,
            };
            return Err(Error::new(
                code,
                format!("cloning {repo}: {}", failure_line(kind, &said, &profile)),
            ));
        }
        let reply = self.project_add(path.clone(), workspace).await?;
        let Reply::Project { info, mut notes } = reply else { return Ok(reply) };
        self.undecline(&info.root);
        notes.insert(0, format!("cloned {repo} into {}", path.display()));
        if let Some(p) = &pin
            && info.pin.as_ref() != Some(p)
        {
            self.project_pin(&info.id, Some(p.clone()))?;
            notes.push(format!("pinned to {p}"));
        }
        // The knowledge base reads your checkout from now on: its shallow copy goes.
        if let Some((owner, r)) = &slug
            && let Ok(db) = self.kb_db()
            && let Ok(roots) = db.roots().await
        {
            for root in Self::kb_account_repos(&roots, owner) {
                let is = root
                    .options
                    .github
                    .as_ref()
                    .and_then(|g| g.repo.as_deref())
                    .is_some_and(|n| n.eq_ignore_ascii_case(r));
                if is {
                    self.kb_repo_forget(root);
                    notes.push(format!(
                        "the knowledge base reads {owner}/{r} from {} now",
                        path.display()
                    ));
                }
            }
        }
        let info = self.find_project(&info.id)?;
        Ok(Reply::Project { info, notes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_of_every_form() {
        let want = Some(("acme".to_owned(), "app".to_owned()));
        for s in [
            "acme/app",
            "https://github.com/acme/app",
            "https://github.com/acme/app.git",
            "https://github.com/acme/app/",
            "git@github.com:acme/app.git",
            "ssh://git@github.com/acme/app",
        ] {
            assert_eq!(github_slug(s), want, "{s}");
        }
        for s in [
            "https://gitlab.com/acme/app",
            "/tmp/acme/app",
            "acme",
            "file:///x/y",
            "~/a/b",
            "a/b/c",
        ] {
            assert_eq!(github_slug(s), None, "{s}");
        }
    }

    #[test]
    fn owners_and_repos() {
        assert!(owner_ok("acme-corp") && owner_ok("a1"));
        for bad in ["", "-a", "a-", "a--b", "a_b", "a.b", &"x".repeat(40)] {
            assert!(!owner_ok(bad), "{bad}");
        }
        assert!(repo_ok("my.app_2-x"));
        assert!(!repo_ok("..") && !repo_ok("a/b") && !repo_ok(""));
    }

    #[test]
    fn failures_by_their_words() {
        let f = failure_of;
        assert_eq!(
            f("To get started with GitHub CLI, please run:  gh auth login"),
            Some(GhFailure::SignIn)
        );
        assert_eq!(f("HTTP 401: Bad credentials"), Some(GhFailure::SignIn));
        assert_eq!(
            f("GraphQL: Could not resolve to a Repository with the name 'acme/x'."),
            Some(GhFailure::Access)
        );
        assert_eq!(
            f("fatal: repository 'https://github.com/a/b/' not found"),
            Some(GhFailure::Access)
        );
        assert_eq!(f("error connecting to api.github.com"), Some(GhFailure::Network));
        assert_eq!(
            f(
                "fatal: unable to access 'https://github.com/a/b/': Could not resolve host: github.com"
            ),
            Some(GhFailure::Network)
        );
        assert_eq!(f("something else"), None);
    }

    #[test]
    fn a_listing_line_by_line() {
        let out = r#"{"name":"app","isArchived":false,"isFork":false,"url":"https://github.com/acme/app","defaultBranchRef":{"name":"main","target":{"oid":"abc"}}}
{"name":"old","isArchived":true,"isFork":false,"url":"u","defaultBranchRef":{"name":"main","target":{"oid":"d"}}}
{"name":"empty","isArchived":false,"isFork":false,"url":"u","defaultBranchRef":null}
not json"#;
        let l = parse_listing(out);
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].head, Some(("main".into(), "abc".into())));
        assert!(l[1].archived);
        assert_eq!(l[2].head, None);
    }

    #[test]
    fn only_and_except() {
        let g = RootGithub {
            owner: "a".into(),
            only: vec!["App".into(), "lib".into()],
            except: vec!["lib".into()],
            ..RootGithub::default()
        };
        assert!(g.takes("app"));
        assert!(!g.takes("lib") && !g.takes("other"));
        let all = RootGithub { owner: "a".into(), ..RootGithub::default() };
        assert!(all.takes("anything"));
    }

    #[test]
    fn a_clone_that_writes_nothing_is_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("dest");
        let env: Vec<(OsString, OsString)> =
            vec![("PATH".into(), std::env::var_os("PATH").unwrap_or_default())];
        let start = Instant::now();
        let argv: Vec<String> = ["sh", "-c", "sleep 30"].map(str::to_owned).to_vec();
        let got = run_clone_with(&argv, &env, &dest, Duration::from_millis(400));
        assert_eq!(got.map_err(|(k, _)| k), Err(Some(GhFailure::Stalled)));
        assert!(start.elapsed() < Duration::from_secs(10), "it was stopped");
        // One that keeps writing is not.
        let argv: Vec<String> = ["sh", "-c", "for i in 1 2 3 4 5 6; do echo $i; sleep 0.2; done"]
            .map(str::to_owned)
            .to_vec();
        assert!(run_clone_with(&argv, &env, &dest, Duration::from_millis(600)).is_ok());
    }
}
