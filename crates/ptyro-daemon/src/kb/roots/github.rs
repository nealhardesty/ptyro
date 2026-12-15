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
/// A clone that failed (not for want of access or a sign-in) is tried again between listings
/// after this long, twice as long after each failure in a row, at most [`RETRY_MOST`].
const RETRY_FIRST: Duration = Duration::from_secs(5 * 60);
const RETRY_MOST: Duration = Duration::from_secs(6 * 3600);
/// How long a clone that ended is waited for to close its pipes: a process it left behind may
/// hold them (git's credential cache), and is never waited for.
const PIPES: Duration = Duration::from_secs(2);
/// What the listing says (`gh api --jq`) of an account GitHub has none of.
const NO_ACCOUNT: &str = "ptyro: no such account";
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
        // (An SSH key GitHub refused: `Permission denied (publickey)`.)
        "publickey",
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
    let ssh = said.contains("publickey");
    let said = said.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or("it failed");
    match kind {
        Some(GhFailure::SignIn) if ssh => format!(
            "sign-in: {said} (GitHub refused the SSH key git used as profile {profile}: add that key to GitHub, or have gh clone over HTTPS with `gh config set git_protocol https`)"
        ),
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

/// `env` with git told to run no code of the repository it clones (SPEC §20's rule for
/// background git): no hooks, no fsmonitor. Added to the profile's own `GIT_CONFIG_*` pairs
/// (its identity), and for this one command only: nothing is written to the clone's config.
pub(crate) fn no_repo_code(env: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let count = env
        .iter()
        .find(|(k, _)| k == "GIT_CONFIG_COUNT")
        .and_then(|(_, v)| v.to_str()?.trim().parse::<usize>().ok())
        .unwrap_or(0);
    let mut env: Vec<_> = env.iter().filter(|(k, _)| k != "GIT_CONFIG_COUNT").cloned().collect();
    let pairs = [("core.hooksPath", ptyro_core::os::DEV_NULL), ("core.fsmonitor", "false")];
    for (i, (k, v)) in pairs.iter().enumerate() {
        env.push((format!("GIT_CONFIG_KEY_{}", count + i).into(), (*k).into()));
        env.push((format!("GIT_CONFIG_VALUE_{}", count + i).into(), (*v).into()));
    }
    env.push(("GIT_CONFIG_COUNT".into(), (count + pairs.len()).to_string().into()));
    env
}

/// The commit a clone in `dir` checked out (`None`: git couldn't say).
fn head_of(dir: &Path, env: &[(OsString, OsString)]) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["rev-parse", "HEAD"])
        .env_clear()
        .envs(no_repo_code(env))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    let head = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    (out.status.success() && !head.is_empty()).then_some(head)
}

/// Folders a pass that was stopped left in an account's folder: a clone half made
/// (`.<repo>.part-<id>`), or one that was being put away (`.<repo>.old-<id>`).
fn tidy(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') && (name.contains(".part-") || name.contains(".old-")) {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// Whether a repository whose clone is missing is cloned now, between listings (`now`, in ms):
/// not when it failed for want of access or a sign-in (the next listing tries again), and
/// only after a wait that doubles with each failure in a row otherwise.
fn retry_now(g: &RootGithub, now: u64) -> bool {
    if matches!(g.failure, Some(GhFailure::Access | GhFailure::SignIn)) {
        return false;
    }
    if g.tries == 0 {
        return true;
    }
    let wait = RETRY_FIRST.saturating_mul(1 << (g.tries - 1).min(16)).min(RETRY_MOST);
    g.failed_ms.is_none_or(|at| now.saturating_sub(at) >= wait.as_millis() as u64)
}

/// How an account's pass that listed nothing ends: as it is, but a listing that failed says so
/// until one doesn't (`Error`, its words); anything else is `Ok`.
fn ended_unlisted(now: &KbRoot) -> (RootState, Option<String>) {
    match now.state {
        RootState::Error => (RootState::Error, now.error.clone()),
        _ => (RootState::Ok, now.error.clone()),
    }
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
    let pipes = [
        drain(child.stdout.take().map(|p| Box::new(p) as Box<dyn Read + Send>)),
        drain(child.stderr.take().map(|p| Box::new(p) as Box<dyn Read + Send>)),
    ];
    let (mut heard_last, mut written_last) = (u64::MAX, (u64::MAX, u64::MAX));
    let mut moved = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(e) => return Err((None, e.to_string())),
        }
        let heard_now = heard.load(std::sync::atomic::Ordering::Relaxed);
        if heard_now != heard_last {
            (heard_last, moved) = (heard_now, Instant::now());
        } else {
            // Quiet on its pipes: what it wrote says whether it is at work (the tree is walked
            // only then: a big clone that keeps talking is never walked).
            let now = written(dest);
            if now != written_last {
                (written_last, moved) = (now, Instant::now());
            } else if moved.elapsed() >= limit {
                let pid = child.id();
                let _ = ptyro_pty::signal_group(pid, ptyro_pty::Signal::TERM);
                std::thread::sleep(Duration::from_millis(200));
                let _ = ptyro_pty::signal_group(pid, ptyro_pty::Signal::KILL);
                let _ = child.kill();
                let _ = child.wait();
                join_by(&pipes, PIPES);
                return Err((Some(GhFailure::Stalled), String::new()));
            }
        }
        std::thread::sleep(Duration::from_millis(100).min(limit / 4));
    };
    join_by(&pipes, PIPES);
    if status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&said.locked()).into_owned();
    Err((failure_of(&said), said))
}

/// Wait for the pipes' readers to end, at most `wait`: one a process left behind still holds
/// open is let go (it ends with that process).
fn join_by(readers: &[std::thread::JoinHandle<()>], wait: Duration) {
    let until = Instant::now() + wait;
    while readers.iter().any(|t| !t.is_finished()) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// List `owner`'s repositories with `gh` in `env`: `Err((kind, what was said))`.
fn list(
    env: &[(OsString, OsString)],
    owner: &str,
) -> Result<Vec<Listed>, (Option<GhFailure>, String)> {
    let mut cmd = std::process::Command::new("gh");
    // (`-f`: the name as it is. `-F` would read `@file` and turn `1234` into a number.)
    cmd.args(["api", "graphql", "--paginate"])
        .arg("--jq")
        .arg(format!(
            "if .data.repositoryOwner == null then error(\"{NO_ACCOUNT}\") else .data.repositoryOwner.repositories.nodes[] end"
        ))
        .arg("-f")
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
        if said.contains(NO_ACCOUNT)
            || said.to_ascii_lowercase().contains("could not resolve to a repositoryowner")
        {
            return Err((
                Some(GhFailure::Access),
                format!("no account {owner} on GitHub (renamed or deleted?)"),
            ));
        }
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

    /// A repository's clone is wanted (it has none): its account is listed and clones it. Not
    /// for one whose clone failed: its account's own passes try it again, less often each time
    /// ([`retry_now`]), and a listing for each would ask GitHub again and again.
    pub(super) async fn kb_clone_wanted(self: &Arc<Self>, db: &KbDb, root: &KbRoot) {
        let Some(rg) = root.options.github.as_ref() else { return };
        if rg.failure.is_some() || rg.tries > 0 {
            return;
        }
        let owner = rg.owner.clone();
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

    /// The local projects the knowledge base reads, by the GitHub repository they are a
    /// checkout of (`owner/repo`, lower case), each with its slug. (One it doesn't read, with
    /// `kb.projects` off or kept out by its own file, is cloned as any other repository.)
    fn kb_projects_on_github(&self) -> Vec<((String, String), String)> {
        if !self.config().kb.projects {
            return Vec::new();
        }
        let projects: Vec<_> = {
            let reg = self.registry.locked();
            reg.projects.iter().filter(|p| p.machine.is_none()).cloned().collect()
        };
        projects
            .iter()
            .filter(|p| !self.kb_project_off(Some(&p.id), None))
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
                // What is named changes; what isn't stays (a repository `kb rm` left out
                // stays out), unless every one is asked for again (`--all`).
                let mut g = had.clone();
                if asked.all {
                    (g.only, g.except) = (Vec::new(), Vec::new());
                }
                if !asked.only.is_empty() {
                    g.only = asked.only.clone();
                }
                if !asked.except.is_empty() {
                    g.except = asked.except.clone();
                }
                if g != had {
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
                    // (What a request chooses: never a placement or a pass's facts.)
                    options: RootOptions {
                        github: Some(github),
                        ..spec.options.chosen(&RootOptions::default())
                    },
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
        if self.kb_account_going(root) {
            return Ok(());
        }
        let profile = root.profile.clone().unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
        let forced = self.kb.roots.github.forced.locked().remove(&root.id);
        let every = self.config().kb.github_every();
        let due = forced
            || g.listed_ms.is_none_or(|at| now_ms().saturating_sub(at) >= every.as_millis() as u64);
        // (Passes run one at a time: what is half made there is an earlier one's.)
        let dir = PathBuf::from(&root.path);
        if ptyro_core::os::path_starts_with(&dir, &self.kb_repos_dir()) {
            tokio::task::spawn_blocking(move || tidy(&dir)).await.map_err(blocking)?;
        }
        let roots = db.roots().await.map_err(store_err)?;
        let repos = Self::kb_account_repos(&roots, &g.owner);
        let env = self.kb_gh_env(&profile).await?;
        if !due {
            // Not listed now: a clone that went (deleted by hand) is made again, and one that
            // failed is tried again when it is time ([`retry_now`]).
            let mut in_a_row = 0;
            for r in repos.iter().filter(|r| !Path::new(&r.path).exists()) {
                let rg = r.options.github.clone().unwrap_or_default();
                if !retry_now(&rg, now_ms()) {
                    continue;
                }
                let one = Listed {
                    name: rg.repo.clone().unwrap_or_default(),
                    url: rg.url.clone().unwrap_or_default(),
                    archived: false,
                    fork: false,
                    // (The head it was listed with is the one it is cloned for.)
                    head: rg.branch.clone().map(|b| (b, rg.cloned.clone().unwrap_or_default())),
                };
                match self.kb_repo_clone(db, root, &g, &one, Some(r), &env, &profile).await? {
                    Some(GhFailure::Network) => {
                        in_a_row += 1;
                        if in_a_row >= NETWORK_STOP {
                            break;
                        }
                    }
                    _ => in_a_row = 0,
                }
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
                self.kb_root_drop(r.clone());
            }
        }
        let of = wanted.len() as u64;
        self.kb_root_progress(root, 0, of);
        let mut in_a_row = 0;
        let mut stopped = None;
        for (i, l) in wanted.iter().enumerate() {
            if self.kb_account_going(root) {
                return Ok(());
            }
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

    /// The account's pass ended: `ok`, with what there is to say (`None`: it listed nothing, and
    /// says what it said before: a listing that failed, until one doesn't).
    async fn kb_account_done(
        &self,
        db: &KbDb,
        root: &KbRoot,
        note: Option<Option<String>>,
    ) -> Result<(), Error> {
        let Some(now) = db.root(root.id.clone()).await.map_err(store_err)? else { return Ok(()) };
        let (state, error) = match note {
            Some(n) => (RootState::Ok, n),
            None => ended_unlisted(&now),
        };
        let root = KbRoot { state, error, synced_ms: Some(now_ms()), ..now };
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
        // (Not for an account or a repository that is being removed: what it made would stay.)
        if self.kb_account_going(account)
            || had.is_some_and(|r| self.kb.roots.removing.locked().contains(&r.id))
        {
            return Ok(None);
        }
        let dir = PathBuf::from(&account.path);
        let path =
            had.map_or_else(|| dir.join(l.name.to_ascii_lowercase()), |r| PathBuf::from(&r.path));
        let head = l.head.as_ref().map(|(_, h)| h.clone()).filter(|h| !h.is_empty());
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
                    // What the account was asked to read: its globs, comments, code, commits.
                    // (Never its placement or what its passes found: each repository has its
                    // own.)
                    options: RootOptions {
                        include: account.options.include.clone(),
                        exclude: account.options.exclude.clone(),
                        comments: account.options.comments,
                        code: account.options.code,
                        commits: account.options.commits,
                        ..RootOptions::default()
                    },
                    head: None,
                    state: RootState::Syncing,
                    error: None,
                    added_ms: Some(now_ms()),
                    synced_ms: None,
                }
            }
        };
        // (What the listing doesn't say, the root keeps.)
        let stored = root.options.github.clone().unwrap_or_default();
        let mut rg = RootGithub {
            owner: g.owner.clone(),
            repo: Some(l.name.clone()),
            url: (!l.url.is_empty()).then(|| l.url.clone()).or(stored.url.clone()),
            branch: l.head.as_ref().map(|(b, _)| b.clone()).or(stored.branch.clone()),
            ..stored
        };
        root.options.github = Some(rg.clone());
        root.state = RootState::Syncing;
        if self.kb_account_going(account) {
            return Ok(None);
        }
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
        if let Some(b) = &rg.branch {
            argv.extend(["--branch".to_owned(), b.clone()]);
        }
        // No code of the repository runs (no hook, no fsmonitor), nor git-lfs's download: what
        // is read is text.
        let mut envc = no_repo_code(env);
        envc.push(("GIT_LFS_SKIP_SMUDGE".into(), "1".into()));
        let partc = part.clone();
        let cloned = tokio::task::spawn_blocking(move || {
            let done = run_clone(&argv, &envc, &partc);
            // (The head it checked out: GitHub's may have moved since it was listed.)
            done.map(|()| head_of(&partc, &envc))
        })
        .await
        .map_err(blocking)?;
        let cloned = match cloned {
            // Removed while it cloned: it goes.
            Ok(_)
                if self.kb_account_going(account)
                    || self.kb.roots.removing.locked().contains(&root.id) =>
            {
                let _ = std::fs::remove_dir_all(&part);
                return Ok(None);
            }
            other => other,
        };
        match cloned {
            Ok(checked_out) => {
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
                rg.cloned = checked_out.or(head);
                (rg.failure, rg.failed_ms, rg.tries) = (None, None, 0);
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
                (rg.failure, rg.failed_ms) = (kind, Some(now_ms()));
                rg.tries = rg.tries.saturating_add(1);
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

    /// Whether `account` is being removed: its pass stops, and clones nothing more.
    fn kb_account_going(&self, account: &KbRoot) -> bool {
        self.kb.roots.removing.locked().contains(&account.id)
    }

    /// **A root that goes, GitHub's part** (called by its removal, which runs alone, after any
    /// pass, while the root is still there): an account takes its repositories with it, those
    /// its last pass made too, and its folder; a repository's clone goes. (After the pass:
    /// nothing clones it again meanwhile, and nothing is left behind.)
    pub(super) async fn kb_github_dropped(self: &Arc<Self>, db: &KbDb, root: &KbRoot) {
        let dir = PathBuf::from(&root.path);
        if !ptyro_core::os::path_starts_with(&dir, &self.kb_repos_dir()) {
            return;
        }
        match root.kind {
            RootKind::Account => {
                if let Some(g) = &root.options.github
                    && let Ok(roots) = db.roots().await
                {
                    for r in Self::kb_account_repos(&roots, &g.owner) {
                        self.kb_root_drop(r);
                    }
                }
            }
            _ if self.kb_is_clone(root) => {}
            _ => return,
        }
        let _ = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(dir)).await;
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
            // (Its folder goes, and what a pass that is cloning now makes, once that pass ended:
            // [`Self::kb_github_dropped`].)
            None => {
                for r in Self::kb_account_repos(&roots, &g.owner) {
                    self.kb_root_drop(r);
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
        no_pin: bool,
        plan: bool,
    ) -> Result<Reply, Error> {
        let repo = repo.trim().to_owned();
        // (Never an option to git: `--upload-pack=…` runs a command.)
        if repo.starts_with('-') {
            return Err(Error::invalid(format!(
                "{repo:?} isn't a repository: `owner/repo` (on GitHub) or its URL"
            )));
        }
        let slug = github_slug(&repo);
        let pin = match pin.filter(|p| !p.trim().is_empty()) {
            Some(_) if no_pin => {
                return Err(Error::invalid(
                    "a pin and no pin both: say one (or none, for the profile the knowledge base reads it for)",
                ));
            }
            Some(p) => self.check_profile(Some(p))?,
            None if no_pin => None,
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
        let profile = pin.clone().unwrap_or_else(|| DEFAULT_PROFILE.to_owned());
        let env = self.kb_gh_env(&profile).await?;
        // The folder is claimed first, whole (two clones into one folder: the second is
        // refused, and never takes the first's away when it fails).
        let made_into = !into.exists();
        std::fs::create_dir_all(&into)
            .map_err(|e| Error::internal(format!("{}: {e}", into.display())))?;
        match std::fs::create_dir(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                return Err(Error::new(
                    ErrorCode::Conflict,
                    format!(
                        "{} is there already: `ptyro project add {}` registers it",
                        path.display(),
                        path.display()
                    ),
                ));
            }
            Err(e) => return Err(Error::internal(format!("{}: {e}", path.display()))),
        }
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
                "--".into(),
                repo.clone(),
                path.to_string_lossy().into_owned(),
            ],
        };
        // (Your own clone, whole, LFS and all; but its hooks don't run while ptyro clones it.)
        let (envc, dest) = (no_repo_code(&env), path.clone());
        let done = tokio::task::spawn_blocking(move || run_clone(&argv, &envc, &dest))
            .await
            .map_err(blocking)?;
        if let Err((kind, said)) = done {
            // Only what this clone made: its folder, and the one it went in if it made that.
            let _ = std::fs::remove_dir_all(&path);
            if made_into {
                let _ = std::fs::remove_dir(&into);
            }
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
                    self.kb_root_drop(root);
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
        // An SSH key GitHub refused is a sign-in, and says what to do.
        let said = "git@github.com: Permission denied (publickey).\nfatal: Could not read from remote repository.";
        assert_eq!(f(said), Some(GhFailure::SignIn));
        let line = failure_line(Some(GhFailure::SignIn), said, "work");
        assert!(line.starts_with("sign-in:") && line.contains("SSH key"), "{line}");
    }

    #[test]
    fn git_runs_no_repository_code_and_keeps_the_profiles_own_config() {
        let profile: Vec<(OsString, OsString)> = vec![
            ("GIT_CONFIG_COUNT".into(), "1".into()),
            ("GIT_CONFIG_KEY_0".into(), "user.email".into()),
            ("GIT_CONFIG_VALUE_0".into(), "me@example.com".into()),
            ("PATH".into(), std::env::var_os("PATH").unwrap_or_default()),
            ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
        ];
        let env = no_repo_code(&profile);
        let get = |k: &str| env.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
        assert_eq!(get("GIT_CONFIG_COUNT"), Some("3".into()));
        assert_eq!(env.iter().filter(|(k, _)| k == "GIT_CONFIG_COUNT").count(), 1);
        // As git itself reads them.
        let argv: Vec<String> = [
            "sh",
            "-c",
            "test \"$(git config core.hooksPath)\" = /dev/null && test \"$(git config core.fsmonitor)\" = false && test \"$(git config user.email)\" = me@example.com",
        ]
        .map(str::to_owned)
        .to_vec();
        let dir = tempfile::tempdir().unwrap();
        assert!(run_clone(&argv, &env, &dir.path().join("x")).is_ok());
        assert!(run_clone(&argv, &profile, &dir.path().join("x")).is_err(), "the test tests");
    }

    #[test]
    fn a_clone_that_ended_is_not_waited_for_on_what_it_left_behind() {
        let dir = tempfile::tempdir().unwrap();
        let env: Vec<(OsString, OsString)> =
            vec![("PATH".into(), std::env::var_os("PATH").unwrap_or_default())];
        // (A process it started keeps its pipes open, as git's credential cache does.)
        let argv: Vec<String> = ["sh", "-c", "sleep 8 & echo done"].map(str::to_owned).to_vec();
        let start = Instant::now();
        assert!(run_clone(&argv, &env, &dir.path().join("x")).is_ok());
        assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
    }

    #[test]
    fn what_a_stopped_pass_left_is_tidied() {
        let dir = tempfile::tempdir().unwrap();
        for d in [".app.part-01abc", ".app.old-01abc", "app", ".git-like"] {
            std::fs::create_dir_all(dir.path().join(d).join("x")).unwrap();
        }
        tidy(dir.path());
        let mut left: Vec<String> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, [".git-like", "app"]);
    }

    #[test]
    fn a_failed_clone_is_tried_again_later_and_later() {
        let min = 60_000;
        let at = 1_000_000_000;
        let failed = |kind, tries| RootGithub {
            failure: Some(kind),
            failed_ms: Some(at),
            tries,
            ..RootGithub::default()
        };
        // Gone by hand, never failed: now.
        assert!(retry_now(&RootGithub::default(), at));
        // No access or no sign-in: never between listings.
        assert!(!retry_now(&failed(GhFailure::Access, 1), at + 100 * 60 * min));
        assert!(!retry_now(&failed(GhFailure::SignIn, 1), at + 100 * 60 * min));
        // The network: after 5 minutes, then 10, 20…, at most 6 hours.
        let n1 = failed(GhFailure::Network, 1);
        assert!(!retry_now(&n1, at + 4 * min) && retry_now(&n1, at + 5 * min));
        let n3 = failed(GhFailure::Stalled, 3);
        assert!(!retry_now(&n3, at + 19 * min) && retry_now(&n3, at + 20 * min));
        let n30 = failed(GhFailure::Network, 30);
        assert!(!retry_now(&n30, at + 359 * min) && retry_now(&n30, at + 360 * min));
        // A failure of no known kind waits too.
        let other = RootGithub { failed_ms: Some(at), tries: 1, ..RootGithub::default() };
        assert!(!retry_now(&other, at + min));
    }

    #[test]
    fn a_listing_that_failed_says_so_until_one_does_not() {
        let root = |state, error: Option<&str>| KbRoot {
            id: "a".into(),
            name: "github.com/acme".into(),
            kind: RootKind::Account,
            path: "/x".into(),
            project: None,
            profile: None,
            options: RootOptions::default(),
            head: None,
            state,
            error: error.map(str::to_owned),
            added_ms: None,
            synced_ms: None,
        };
        let failed = root(RootState::Error, Some("network: error connecting"));
        assert_eq!(
            ended_unlisted(&failed),
            (RootState::Error, Some("network: error connecting".into()))
        );
        let noted = root(RootState::Syncing, Some("not read: 1 archived"));
        assert_eq!(ended_unlisted(&noted), (RootState::Ok, Some("not read: 1 archived".into())));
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
