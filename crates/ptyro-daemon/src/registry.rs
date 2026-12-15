//! Workspaces, projects and profiles (SPEC §2.1, §10.1, §10.10): addressing, persistence and the
//! requests that manage them. Worktree operations are in `worktrees.rs`.

use ptyro_core::sync::MutexExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ptyro_agents::profile;
use ptyro_core::model::{
    DEFAULT_PROFILE, MAIN_WORKSPACE, ProjectInfo, ROOT_WORKTREE, WorkspaceInfo, WorktreeInfo,
    WorktreeState, new_id, slugify,
};
use ptyro_core::project::ProjectConfig;
use ptyro_core::{Error, ErrorCode, lookup, now_ms};
use ptyro_git::Git;
use ptyro_protocol::{DomainEvent, Reply, Request};
use ptyro_store::TrustRow;

use crate::daemon::Daemon;

pub const SCRIPTS_SCOPE: &str = "scripts";

fn blocking_err(e: tokio::task::JoinError) -> Error {
    Error::internal(e.to_string())
}

pub(crate) fn git_err(e: ptyro_git::GitError) -> Error {
    match e {
        ptyro_git::GitError::Invalid(m) => Error::invalid(m),
        ptyro_git::GitError::Missing => {
            let fix = ptyro_agents::locate::install_fix("git")
                .map(|f| format!(": {f}"))
                .unwrap_or_default();
            Error::new(ErrorCode::Unsupported, format!("git is not installed or not on PATH{fix}"))
        }
        other => Error::new(ErrorCode::Conflict, other.to_string()),
    }
}

impl Daemon {
    // ── lookups ─────────────────────────────────────────────────────────────

    pub fn project_by_id(&self, id: &str) -> Option<ProjectInfo> {
        self.registry.locked().projects.iter().find(|p| p.id == id).cloned()
    }

    pub fn worktree_by_id(&self, id: &str) -> Option<WorktreeInfo> {
        self.registry.locked().worktrees.iter().find(|w| w.id == id).cloned()
    }

    pub fn root_worktree(&self, project: &str) -> Option<WorktreeInfo> {
        let reg = self.registry.locked();
        reg.worktrees.iter().find(|w| w.project == project && w.is_root).cloned()
    }

    /// A project by slug, id (or a ≥4-character id suffix), or a path inside one of its checkouts
    /// (SPEC §2.3).
    pub fn find_project(&self, addr: &str) -> Result<ProjectInfo, Error> {
        let reg = self.registry.locked();
        let addr = addr.trim();
        if ptyro_core::os::looks_like_path(addr) {
            let path = ptyro_core::config::expand_home(addr);
            let path = ptyro_core::os::canonicalize(&path).unwrap_or(path);
            let wt = innermost(reg.worktrees.iter(), &path);
            if let Some(p) = wt.and_then(|w| reg.projects.iter().find(|p| p.id == w.project)) {
                return Ok(p.clone());
            }
            return Err(Error::missing("project", addr));
        }
        let key = lookup::key(addr);
        let key = key.strip_prefix("p:").unwrap_or(&key);
        if let Some(p) = reg.projects.iter().find(|p| lookup::same(&p.slug, key) || p.id == key) {
            return Ok(p.clone());
        }
        let by_id = reg.projects.iter().filter(|p| lookup::id_matches(&p.id, key)).collect();
        lookup::one("project", addr, by_id, |p| p.slug.clone())?.cloned().ok_or_else(|| {
            lookup::not_found("project", addr, reg.projects.iter().map(|p| p.id.as_str()))
        })
    }

    /// A worktree by `project/name` (`myrepo/@root`), unique name, id (or a ≥4-character id
    /// suffix), or path (SPEC §2.3).
    pub fn find_worktree(&self, addr: &str) -> Result<WorktreeInfo, Error> {
        let addr = addr.trim();
        if ptyro_core::os::looks_like_path(addr) {
            let path = ptyro_core::config::expand_home(addr);
            let path = ptyro_core::os::canonicalize(&path).unwrap_or(path);
            let reg = self.registry.locked();
            return innermost(reg.worktrees.iter(), &path)
                .cloned()
                .ok_or_else(|| Error::missing("worktree", addr));
        }
        let key = lookup::key(addr);
        let key = key.strip_prefix("w:").unwrap_or(&key);
        if let Some((project, name)) = key.split_once('/') {
            let p = self.find_project(project)?;
            let reg = self.registry.locked();
            return reg
                .worktrees
                .iter()
                .find(|w| w.project == p.id && lookup::same(&w.name, name))
                .cloned()
                .ok_or_else(|| Error::missing("worktree", addr));
        }
        let reg = self.registry.locked();
        let named: Vec<_> = reg.worktrees.iter().filter(|w| lookup::same(&w.name, key)).collect();
        match named.as_slice() {
            [one] => return Ok((*one).clone()),
            [] => {}
            many => {
                let q: Vec<String> = many.iter().map(|w| w.qualified()).collect();
                return Err(lookup::ambiguous_name("worktree", addr, &q));
            }
        }
        let by_id = reg.worktrees.iter().filter(|w| lookup::id_matches(&w.id, key)).collect();
        lookup::one("worktree", addr, by_id, |w| w.qualified())?.cloned().ok_or_else(|| {
            lookup::not_found("worktree", addr, reg.worktrees.iter().map(|w| w.id.as_str()))
        })
    }

    /// A workspace by name, id, or a ≥4-character id suffix (SPEC §2.3).
    pub fn find_workspace(&self, addr: &str) -> Result<WorkspaceInfo, Error> {
        let reg = self.registry.locked();
        let key = lookup::key(addr);
        if let Some(w) = reg.workspaces.iter().find(|w| lookup::same(&w.name, &key)) {
            return Ok(w.clone());
        }
        let by_id = reg.workspaces.iter().filter(|w| lookup::id_matches(&w.id, &key)).collect();
        lookup::one("workspace", addr, by_id, |w| w.name.clone())?.cloned().ok_or_else(|| {
            let names: Vec<String> = reg.workspaces.iter().map(|w| w.name.clone()).collect();
            lookup::not_found_among("workspace", addr, &names)
        })
    }

    /// Whether a workspace has this name (not an id: a new name is checked with this).
    pub(crate) fn workspace_named(&self, name: &str) -> bool {
        self.registry.locked().workspaces.iter().any(|w| lookup::same(&w.name, name))
    }

    // ── persistence + events ────────────────────────────────────────────────

    pub(crate) fn put_worktree(&self, mut w: WorktreeInfo) {
        {
            let mut reg = self.registry.locked();
            // The project's slug now: a copy held across a project rename carries the old one.
            if let Some(p) = reg.projects.iter().find(|p| p.id == w.project) {
                w.project_slug.clone_from(&p.slug);
            }
            match reg.worktrees.iter_mut().find(|o| o.id == w.id) {
                Some(o) => *o = w.clone(),
                None => reg.worktrees.push(w.clone()),
            }
        }
        if let Some(store) = &self.store {
            store.save_worktree(w.clone());
        }
        let _ = self.events.send(DomainEvent::WorktreeUpdated { info: w });
    }

    /// Update the in-memory copy only (live status, lock flag): not stored.
    pub(crate) fn update_worktree(
        &self,
        id: &str,
        f: impl FnOnce(&mut WorktreeInfo),
    ) -> Option<WorktreeInfo> {
        let w = {
            let mut reg = self.registry.locked();
            let w = reg.worktrees.iter_mut().find(|o| o.id == id)?;
            f(w);
            w.clone()
        };
        let _ = self.events.send(DomainEvent::WorktreeUpdated { info: w.clone() });
        Some(w)
    }

    pub(crate) fn drop_worktree(&self, mut w: WorktreeInfo) {
        self.registry.locked().worktrees.retain(|o| o.id != w.id);
        w.state = WorktreeState::Removed;
        w.removed_ms = Some(now_ms());
        w.status = None;
        if let Some(store) = &self.store {
            store.save_worktree(w.clone());
        }
        let _ = self.events.send(DomainEvent::WorktreeRemoved { id: w.id });
    }

    pub(crate) fn touch_worktree(&self, id: &str) {
        let Some(mut w) = self.worktree_by_id(id) else { return };
        w.last_used_ms = Some(now_ms());
        let project = w.project.clone();
        self.put_worktree(w);
        let p = {
            let mut reg = self.registry.locked();
            reg.projects.iter_mut().find(|p| p.id == project).map(|p| {
                p.last_used_ms = Some(now_ms());
                p.clone()
            })
        };
        if let (Some(p), Some(store)) = (p, &self.store) {
            store.save_project(p);
        }
    }

    pub(crate) fn put_project(&self, p: ProjectInfo) {
        {
            let mut reg = self.registry.locked();
            match reg.projects.iter_mut().find(|o| o.id == p.id) {
                Some(o) => *o = p.clone(),
                None => reg.projects.push(p.clone()),
            }
        }
        if let Some(store) = &self.store {
            store.save_project(p.clone());
        }
        let _ = self.events.send(DomainEvent::ProjectUpdated { info: p });
    }

    pub(crate) fn put_workspace(&self, w: WorkspaceInfo) {
        {
            let mut reg = self.registry.locked();
            match reg.workspaces.iter_mut().find(|o| o.id == w.id) {
                Some(o) => *o = w.clone(),
                None => reg.workspaces.push(w.clone()),
            }
        }
        if let Some(store) = &self.store {
            store.save_workspace(w.clone());
        }
        let _ = self.events.send(DomainEvent::WorkspaceUpdated { info: w });
    }

    /// `main` always exists (SPEC §2.1).
    pub fn ensure_main_workspace(&self) {
        let exists = self.registry.locked().workspaces.iter().any(|w| w.name == MAIN_WORKSPACE);
        if !exists {
            self.put_workspace(WorkspaceInfo {
                machine: None,
                id: new_id(),
                name: MAIN_WORKSPACE.into(),
                profile: DEFAULT_PROFILE.into(),
                notify: "all".into(),
                projects: Vec::new(),
                created_ms: now_ms(),
            });
        }
    }

    // ── trust (SPEC §10.5) ─────────────────────────────────────────────────

    pub fn is_trusted(&self, project: &str, fingerprint: &str) -> bool {
        self.is_trusted_as(project, SCRIPTS_SCOPE, fingerprint)
    }

    /// Trust for one scope (`scripts`).
    pub fn is_trusted_as(&self, project: &str, scope: &str, fingerprint: &str) -> bool {
        let reg = self.registry.locked();
        reg.trust
            .iter()
            .any(|t| t.project == project && t.scope == scope && t.fingerprint == fingerprint)
    }

    pub(crate) fn trust(&self, project: &str, fingerprint: &str) {
        self.trust_as(project, SCRIPTS_SCOPE, fingerprint);
    }

    pub(crate) fn trust_as(&self, project: &str, scope: &str, fingerprint: &str) {
        let row = TrustRow {
            project: project.into(),
            scope: scope.into(),
            fingerprint: fingerprint.into(),
            approved_ms: now_ms(),
        };
        {
            let mut reg = self.registry.locked();
            reg.trust.retain(|t| !(t.project == project && t.scope == scope));
            reg.trust.push(row.clone());
        }
        if let Some(store) = &self.store {
            store.save_trust(row);
        }
        tracing::info!(project, scope, "trusted");
    }

    /// The scripts as they'd run in `wt`, with trust state.
    pub fn scripts_info(
        &self,
        p: &ProjectInfo,
        wt: &WorktreeInfo,
    ) -> Result<ptyro_core::model::ScriptsInfo, Error> {
        let cfg = ProjectConfig::load(&p.root, &wt.path).map_err(Error::invalid)?;
        let fp = cfg.trust_fingerprint();
        let mut names: Vec<String> = Vec::new();
        if let Some((n, _)) = cfg.scripts.run_script(None) {
            names.push(format!("run:{n}"));
        }
        for n in cfg.scripts.run.keys() {
            if !names.contains(&format!("run:{n}")) {
                names.push(format!("run:{n}"));
            }
        }
        if cfg.scripts.setup.is_some() {
            names.push("setup".into());
        }
        Ok(ptyro_core::model::ScriptsInfo {
            project: p.slug.clone(),
            text: cfg.scripts.describe_from(&cfg.origin),
            trusted: cfg.scripts.is_empty() || self.is_trusted(&p.id, &fp),
            fingerprint: fp,
            names,
        })
    }

    // ── projects (SPEC §10.1) ──────────────────────────────────────────────

    pub async fn project_add(
        self: &Arc<Self>,
        path: PathBuf,
        workspace: Option<String>,
    ) -> Result<Reply, Error> {
        let workspace = match workspace {
            Some(w) => w,
            None => self.last_workspace().await,
        };
        let ws = self.find_workspace(&workspace)?;
        let facts = tokio::task::spawn_blocking(move || -> Result<_, Error> {
            let git = Git::new();
            let root = git.main_root(&path).map_err(git_err)?;
            let root = ptyro_core::os::canonicalize(&root).unwrap_or(root);
            let branch = git.default_branch(&root);
            let base = git.default_base(&root);
            let current = git.current_branch(&root);
            let remote = git.main_remote(&root).map(|r| r.url);
            Ok((root, branch, base, current, remote))
        })
        .await
        .map_err(blocking_err)??;
        let (root, default_branch, base, current, remote_url) = facts;
        // One add at a time: two adds of the same repository (discovery and the CLI) would
        // otherwise both find it new and register it twice.
        let _one = self.project_adding.lock().await;
        let mut notes = Vec::new();
        let existing = self
            .registry
            .locked()
            .projects
            .iter()
            .find(|p| ptyro_core::os::same_path(&p.root, &root))
            .cloned();
        let project = match existing {
            Some(p) => {
                notes.push(format!("{} is already registered", p.slug));
                p
            }
            None => {
                let cfg = ProjectConfig::load(&root, &root).unwrap_or_default();
                let base_slug = slugify(&cfg.project.name.clone().unwrap_or_else(|| {
                    root.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default()
                }));
                // A directory with nothing slug-like in its name (`日本`, `...`).
                let base_slug = if base_slug.is_empty() { "repo".to_owned() } else { base_slug };
                let slug = {
                    let reg = self.registry.locked();
                    let taken = |s: &str| reg.projects.iter().any(|p| p.slug == s);
                    if taken(&base_slug) {
                        (2..)
                            .map(|k| format!("{base_slug}-{k}"))
                            .find(|s| !taken(s))
                            .expect("infinite")
                    } else {
                        base_slug
                    }
                };
                let config = self.config();
                let remotes: Vec<String> = remote_url.iter().cloned().collect();
                let claim = profile::claimants(&config, &remotes, &root);
                let pin = match claim.as_slice() {
                    [one] => {
                        notes.push(format!(
                            "pinned to profile {one} (its match rules fit this repository)"
                        ));
                        Some(one.clone())
                    }
                    [] => None,
                    many => {
                        notes.push(format!(
                            "matches profiles {}; pin one with `ptyro project pin {slug} <profile>`",
                            many.join(", ")
                        ));
                        None
                    }
                };
                let p = ProjectInfo {
                    machine: None,
                    id: new_id(),
                    slug,
                    root: root.clone(),
                    default_branch,
                    remote_url,
                    pin,
                    created_ms: now_ms(),
                    last_used_ms: None,
                    moved_to: None,
                };
                self.put_project(p.clone());
                self.put_worktree(WorktreeInfo {
                    machine: None,
                    id: new_id(),
                    project: p.id.clone(),
                    project_slug: p.slug.clone(),
                    name: ROOT_WORKTREE.into(),
                    path: root,
                    branch: current,
                    base,
                    is_root: true,
                    profile: None,
                    state: WorktreeState::Ready,
                    created_ms: now_ms(),
                    removed_ms: None,
                    last_used_ms: None,
                    status: None,
                    locked: false,
                    title: None,
                });
                if let Some(rw) = self.root_worktree(&p.id) {
                    self.watch_worktree_bg(&rw);
                    let _ = self.status_tx.send(rw.id);
                }
                // Who it is, should it move (SPEC §10.1); and a project gone missing may be it.
                self.record_roots_bg(p.id.clone(), p.root.clone());
                self.see_checkouts();
                self.spot_moves_bg();
                p
            }
        };
        if !ws.projects.contains(&project.id) {
            let mut ws = ws;
            ws.projects.push(project.id.clone());
            self.put_workspace(ws);
        }
        Ok(Reply::Project { info: project, notes })
    }

    fn project_remove(self: &Arc<Self>, addr: &str, release: bool) -> Result<Reply, Error> {
        let p = self.find_project(addr)?;
        let worktrees: Vec<WorktreeInfo> = {
            let reg = self.registry.locked();
            reg.worktrees.iter().filter(|w| w.project == p.id).cloned().collect()
        };
        let in_it: Vec<Arc<crate::session::Session>> = worktrees
            .iter()
            .flat_map(|w| self.sessions_in(&w.id))
            .filter(|s| s.is_live())
            .collect();
        let live: Vec<String> = in_it
            .iter()
            .map(|s| s.meta.lock().unwrap_or_else(std::sync::PoisonError::into_inner).name.clone())
            .collect();
        let mut notes = Vec::new();
        if release {
            // They keep running, outside any project, where names are unique too: one whose name
            // a loose session has takes the next free one (as a restored session does), and the
            // reply says so.
            for s in &in_it {
                let name =
                    s.meta.lock().unwrap_or_else(std::sync::PoisonError::into_inner).name.clone();
                let free = self.free_name(None, &name);
                if free != name {
                    s.rename(free.clone());
                    notes.push(format!(
                        "{name} is {free} now: a session outside any project has its name"
                    ));
                }
                self.place_session(s, None);
            }
        } else if !live.is_empty() {
            return Err(Error::conflict(format!(
                "{} has running sessions ({}): stop them first, or let them go. {}",
                p.slug,
                live.join(", "),
                ptyro_core::removal::PROJECT_RELEASE
            ))
            .with_fix(ptyro_core::error::Again::Release, "Let them go"));
        }
        {
            let mut reg = self.registry.locked();
            reg.projects.retain(|o| o.id != p.id);
            reg.worktrees.retain(|w| w.project != p.id);
            reg.trust.retain(|t| t.project != p.id);
            for w in &mut reg.workspaces {
                w.projects.retain(|id| *id != p.id);
            }
        }
        for w in &worktrees {
            self.unwatch(&w.id);
        }
        if let Some(store) = &self.store {
            store.delete_project(p.id.clone());
        }
        let _ = self.events.send(DomainEvent::ProjectRemoved { id: p.id.clone() });
        self.decline(&p.root);
        self.forget_moves(&p.id);
        let kept: Vec<String> =
            worktrees.iter().filter(|w| !w.is_root).map(|w| w.path.display().to_string()).collect();
        // A project gone missing may have been offered this one's place.
        self.spot_moves_bg();
        notes.insert(0, format!("forgot {}", p.slug));
        if !kept.is_empty() {
            notes.push(format!("its worktrees are still on disk: {}", kept.join(", ")));
        }
        Ok(Reply::Removed { notes })
    }

    /// `project add` of a repository a registered project lost, moved (SPEC §10.1): asked first
    /// (a refusal whose fix, `moved`, moves that project here), moved when said, or registered on
    /// its own when said (`separate`; no project gone missing is offered this place again). `Some`:
    /// what was done instead of registering. `moved` with nothing to move here is refused: it
    /// never registers. `old`: the client knows no `moved` fix (before 1.53), so the refusal
    /// names the commands.
    async fn add_or_move(
        self: &Arc<Self>,
        path: &Path,
        moved: bool,
        separate: bool,
        old: bool,
    ) -> Result<Option<Reply>, Error> {
        let probe = ptyro_core::config::expand_home(&path.to_string_lossy());
        let Ok(Ok(root)) = crate::worktrees::blocking(move || Git::new().main_root(&probe)).await
        else {
            // Not a repository: `project_add` says so.
            return Ok(None);
        };
        let root = ptyro_core::os::canonicalize(&root).unwrap_or(root);
        let registered = {
            let reg = self.registry.locked();
            reg.projects.iter().find(|p| ptyro_core::os::same_path(&p.root, &root)).cloned()
        };
        if let Some(p) = registered {
            if moved {
                return Err(Error::conflict(format!(
                    "{} is project {} already: there's nothing to move there",
                    root.display(),
                    p.slug
                )));
            }
            return Ok(None);
        }
        let found = self.all_moved_here(&root).await;
        let Some(m) = found.first().cloned() else {
            if moved {
                return Err(self.nothing_moved_here(&root));
            }
            return Ok(None);
        };
        if separate {
            // A project of its own: none of the projects gone missing is offered it.
            for p in &found {
                self.decline_move(p, &root);
            }
            return Ok(None);
        }
        if moved {
            return self.project_move(&m.id, root).await.map(Some);
        }
        self.offer_move(&m, &root);
        let mut text = format!(
            "{slug}'s main checkout ({old}) is gone, and {new} is the same repository: it seems {slug} moved there. \
             Move {slug} there to keep its id, trust, pin, workspaces and worktrees, or add {new} as a project of its own",
            slug = m.slug,
            old = m.root.display(),
            new = root.display(),
        );
        if old {
            text.push_str(&format!(
                " (`ptyro project move {slug} {new}`, or `ptyro project add {new} --separate`)",
                slug = m.slug,
                new = root.display()
            ));
            return Err(Error::conflict(text));
        }
        Err(Error::conflict(text)
            .with_fix(ptyro_core::error::Again::Moved, &format!("Move {} here", m.slug)))
    }

    /// `project add --moved` where no project gone missing is the repository: refused, never
    /// registered; it says how to point a project there, and which ones are gone.
    fn nothing_moved_here(&self, root: &Path) -> Error {
        let gone: Vec<String> = {
            let reg = self.registry.locked();
            reg.projects
                .iter()
                .filter(|p| p.machine.is_none() && !p.root.is_dir())
                .map(|p| format!("{} (was at {})", p.slug, p.root.display()))
                .collect()
        };
        let mut text = format!(
            "no project whose main checkout is gone is the repository at {root}, so nothing was moved or added. \
             To point a project there, move it (`ptyro project move PROJECT {root}`, or Move… on the project); \
             to add it as a project, add it without saying it moved",
            root = root.display()
        );
        if !gone.is_empty() {
            text.push_str(&format!(". Gone: {}", gone.join(", ")));
        }
        Error::conflict(text)
    }

    /// `ProjectRename` (SPEC §2.3): a new slug, the project's address. Sessions, workspaces and
    /// trust refer to it by id, so only what carries the slug follows: its worktrees (`newslug/
    /// name`). Worktree directories stay where they are.
    async fn project_rename(&self, addr: &str, name: &str) -> Result<Reply, Error> {
        let id = self.find_project(addr)?.id;
        ptyro_core::names::validate_slug(name).map_err(Error::invalid)?;
        // The check and the change in one step, so two renames can't both take a name.
        let (p, worktrees) = {
            let mut reg = self.registry.locked();
            if reg.projects.iter().any(|o| o.id != id && o.slug == name) {
                return Err(Error::conflict(format!("a project named {name} exists")));
            }
            let p = reg
                .projects
                .iter_mut()
                .find(|o| o.id == id)
                .ok_or_else(|| Error::missing("project", addr))?;
            if p.slug == name {
                return Ok(Reply::Project { info: p.clone(), notes: Vec::new() });
            }
            p.slug = name.into();
            let p = p.clone();
            // Stored worktree rows take the slug from the project's row; the copies here carry it.
            let worktrees: Vec<(String, WorktreeInfo)> = reg
                .worktrees
                .iter_mut()
                .filter(|w| w.project == p.id)
                .map(|w| {
                    let old = w.qualified();
                    w.project_slug.clone_from(&p.slug);
                    (old, w.clone())
                })
                .collect();
            (p, worktrees)
        };
        if let Some(store) = &self.store {
            store.save_project(p.clone());
        }
        let _ = self.events.send(DomainEvent::ProjectUpdated { info: p.clone() });
        for (_, w) in worktrees {
            let _ = self.events.send(DomainEvent::WorktreeUpdated { info: w });
        }
        Ok(Reply::Project { info: p, notes: Vec::new() })
    }

    pub(crate) fn project_pin(&self, addr: &str, pin: Option<String>) -> Result<Reply, Error> {
        let mut p = self.find_project(addr)?;
        p.pin = self.check_profile(pin)?;
        self.put_project(p.clone());
        Ok(Reply::Project { info: p, notes: Vec::new() })
    }

    // ── discovery (SPEC §10.1) ─────────────────────────────────────────────

    async fn discover(self: &Arc<Self>, refresh: bool) -> Result<Reply, Error> {
        const KEY: &str = "discover:cache";
        const FRESH_MS: u64 = 3_600_000;
        if !refresh
            && let Some(store) = &self.store
            && let Ok(Some(v)) = store.kv_get(KEY.into()).await
            && v["at"].as_u64().is_some_and(|at| now_ms().saturating_sub(at) < FRESH_MS)
            && let Ok(paths) = serde_json::from_value::<Vec<PathBuf>>(v["paths"].clone())
        {
            return Ok(Reply::Paths { paths });
        }
        let config = self.config();
        let roots: Vec<PathBuf> =
            config.discover.roots.iter().map(|r| ptyro_core::config::expand_home(r)).collect();
        let depth = config.discover.depth;
        let paths = tokio::task::spawn_blocking(move || scan_repos(&roots, depth))
            .await
            .map_err(blocking_err)?;
        if let Some(store) = &self.store {
            let _ = store
                .kv_set(KEY.into(), serde_json::json!({ "at": now_ms(), "paths": paths }))
                .await;
        }
        Ok(Reply::Paths { paths })
    }

    // ── profiles (SPEC §10.10) ─────────────────────────────────────────────

    fn profile_list(&self) -> Reply {
        let config = self.config();
        let root = self.paths.data.join("profiles");
        let profiles =
            profile::names(&config).iter().map(|n| profile::info(&config, n, &root)).collect();
        Reply::Profiles { profiles }
    }

    fn profile_env(&self, name: &str) -> Result<Reply, Error> {
        let config = self.config();
        let root = self.paths.data.join("profiles");
        // Secrets are never resolved for display.
        let plan = profile::plan(&config, name, &root, &mut |_, _| Ok(String::new()))
            .map_err(Error::invalid)?;
        let mut vars: Vec<(String, String)> = plan.shown;
        for r in &plan.remove {
            vars.push((r.clone(), "<removed>".into()));
        }
        for p in &plan.remove_prefixes {
            vars.push((format!("{p}*"), "<removed>".into()));
        }
        Ok(Reply::Env { vars })
    }

    async fn profile_rename(self: &Arc<Self>, old: &str, new: &str) -> Result<Reply, Error> {
        ptyro_core::names::validate(new).map_err(Error::invalid)?;
        if old == DEFAULT_PROFILE {
            return Err(Error::invalid("the default profile can't be renamed"));
        }
        if let Some(store) = &self.store {
            store
                .rename_profile(old.into(), new.into())
                .await
                .map_err(|e| Error::internal(e.to_string()))?;
        }
        let (workspaces, projects, worktrees) = {
            let mut reg = self.registry.locked();
            for w in &mut reg.workspaces {
                if w.profile == old {
                    w.profile = new.into();
                }
            }
            for p in &mut reg.projects {
                if p.pin.as_deref() == Some(old) {
                    p.pin = Some(new.into());
                }
            }
            for w in &mut reg.worktrees {
                if w.profile.as_deref() == Some(old) {
                    w.profile = Some(new.into());
                }
            }
            (reg.workspaces.clone(), reg.projects.clone(), reg.worktrees.clone())
        };
        for s in self.sessions() {
            let mut m = s.meta.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            if m.place.profile == old {
                m.place.profile = new.into();
            }
        }
        for w in workspaces {
            let _ = self.events.send(DomainEvent::WorkspaceUpdated { info: w });
        }
        for p in projects {
            let _ = self.events.send(DomainEvent::ProjectUpdated { info: p });
        }
        for w in worktrees {
            let _ = self.events.send(DomainEvent::WorktreeUpdated { info: w });
        }
        Ok(Reply::Done)
    }

    // ── workspaces ─────────────────────────────────────────────────────────

    fn workspace_new(
        &self,
        name: &str,
        profile: Option<String>,
        notify: Option<String>,
    ) -> Result<Reply, Error> {
        ptyro_core::names::validate(name).map_err(Error::invalid)?;
        if self.workspace_named(name) {
            return Err(Error::conflict(format!("workspace {name} exists")));
        }
        let w = WorkspaceInfo {
            machine: None,
            id: new_id(),
            name: name.into(),
            profile: self.check_profile(profile)?.unwrap_or_else(|| DEFAULT_PROFILE.into()),
            notify: check_notify(notify)?.unwrap_or_else(|| "all".into()),
            projects: Vec::new(),
            created_ms: now_ms(),
        };
        self.put_workspace(w.clone());
        Ok(Reply::Workspace { info: w })
    }

    /// A profile the user named (SPEC §2.3): lowercase, and one that exists.
    pub(crate) fn check_profile(&self, p: Option<String>) -> Result<Option<String>, Error> {
        let config = self.config();
        match p.map(|n| lookup::key(&n)) {
            Some(n) if !profile::exists(&config, &n) => {
                Err(lookup::not_found_among("profile", &n, &profile::names(&config)))
            }
            other => Ok(other),
        }
    }

    /// What is kept under a workspace's name follows it when it is renamed (H2.7): its saved view
    /// (from before one view for all) and the TUI's note of the last workspace.
    async fn follow_rename(&self, old: &str, new: &str) {
        let Some(store) = &self.store else { return };
        let (from, to) = (format!("view:{old}"), format!("view:{new}"));
        if let Ok(Some(v)) = store.kv_get(from.clone()).await {
            if matches!(store.kv_get(to.clone()).await, Ok(None)) {
                let _ = store.kv_set(to, v).await;
            }
            let _ = store.kv_set(from, serde_json::Value::Null).await;
        }
        if let Ok(Some(mut last)) = store.kv_get("view:_tui".into()).await
            && last["workspace"] == old
        {
            last["workspace"] = new.into();
            let _ = store.kv_set("view:_tui".into(), last).await;
        }
    }

    pub(crate) async fn handle_registry(
        self: &Arc<Self>,
        req: Request,
        caller: crate::guard::Caller,
    ) -> Result<Reply, Error> {
        match req {
            Request::ProjectAdd { path, workspace, moved, separate } => {
                // A client before 1.53 knows no `moved` fix: the refusal names the commands.
                let old = caller.older_than(53);
                if let Some(moved) = self.add_or_move(&path, moved, separate, old).await? {
                    return Ok(moved);
                }
                let reply = self.project_add(path, workspace).await?;
                // Added by hand: it may register on its own again.
                if let Reply::Project { info, .. } = &reply {
                    self.undecline(&info.root);
                }
                Ok(reply)
            }
            Request::ProjectClone { repo, into, workspace, pin, no_pin, plan } => {
                self.project_clone(repo, into, workspace, pin, no_pin, plan).await
            }
            Request::ProjectMove { addr, path } => self.project_move(&addr, path).await,
            Request::ProjectList => {
                Ok(Reply::Projects { projects: self.registry.locked().projects.clone() })
            }
            Request::ProjectGet { addr } => {
                Ok(Reply::Project { info: self.find_project(&addr)?, notes: Vec::new() })
            }
            Request::ProjectRemove { addr, release } => self.project_remove(&addr, release),
            Request::ProjectRename { addr, name } => self.project_rename(&addr, &name).await,
            Request::ProjectPin { addr, profile } => self.project_pin(&addr, profile),
            Request::ProjectScripts { addr, worktree } => {
                let p = self.find_project(&addr)?;
                let wt = match worktree {
                    Some(w) => self.find_worktree(&w)?,
                    None => self
                        .root_worktree(&p.id)
                        .ok_or_else(|| Error::missing("worktree", "@root"))?,
                };
                Ok(Reply::Scripts { scripts: self.scripts_info(&p, &wt)? })
            }
            Request::ProjectTrust { addr, fingerprint } => {
                let p = self.find_project(&addr)?;
                self.trust(&p.id, &fingerprint);
                Ok(Reply::Done)
            }
            Request::ProjectUntrust { addr } => {
                let p = self.find_project(&addr)?;
                self.registry.locked().trust.retain(|t| t.project != p.id);
                if let Some(store) = &self.store {
                    store.delete_trust(p.id.clone(), SCRIPTS_SCOPE.into());
                }
                Ok(Reply::Done)
            }
            Request::Discover { refresh } => self.discover(refresh).await,
            Request::WorkspaceList => {
                Ok(Reply::Workspaces { workspaces: self.registry.locked().workspaces.clone() })
            }
            Request::WorkspaceNew { name, profile, notify } => {
                self.workspace_new(&name, profile, notify)
            }
            Request::WorkspaceSet { name, profile, notify } => {
                let mut w = self.find_workspace(&name)?;
                if let Some(p) = self.check_profile(profile)? {
                    w.profile = p;
                }
                if let Some(n) = check_notify(notify)? {
                    w.notify = n;
                }
                self.put_workspace(w.clone());
                Ok(Reply::Workspace { info: w })
            }
            Request::WorkspaceRename { name, new_name } => {
                ptyro_core::names::validate(&new_name).map_err(Error::invalid)?;
                let mut w = self.find_workspace(&name)?;
                let name = w.name.clone();
                if name == MAIN_WORKSPACE {
                    return Err(Error::invalid("the main workspace can't be renamed"));
                }
                if self.workspace_named(&new_name) {
                    return Err(Error::conflict(format!("workspace {new_name} exists")));
                }
                w.name = new_name.clone();
                self.put_workspace(w.clone());
                for s in self.sessions() {
                    let moved = {
                        let mut m =
                            s.meta.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        let moved = m.place.workspace.as_deref() == Some(name.as_str());
                        if moved {
                            m.place.workspace = Some(new_name.clone());
                        }
                        moved
                    };
                    // Saved (a dormant session keeps it across restarts) and announced.
                    if moved {
                        s.save(None);
                        let _ =
                            self.events.send(DomainEvent::SessionUpdated { info: self.info(&s) });
                    }
                }
                self.follow_rename(&name, &new_name).await;
                Ok(Reply::Workspace { info: w })
            }
            Request::WorkspaceRemove { name } => {
                let w = self.find_workspace(&name)?;
                let name = w.name.clone();
                if name == MAIN_WORKSPACE {
                    return Err(Error::invalid("the main workspace always exists"));
                }
                self.registry.locked().workspaces.retain(|o| o.id != w.id);
                if let Some(store) = &self.store {
                    store.delete_workspace(w.id.clone());
                }
                // Its projects that no other workspace has go to main too (H2.7): a project in no
                // workspace shows nowhere.
                let homeless: Vec<String> = {
                    let reg = self.registry.locked();
                    w.projects
                        .iter()
                        .filter(|p| !reg.workspaces.iter().any(|o| o.projects.contains(p)))
                        .cloned()
                        .collect()
                };
                if !homeless.is_empty()
                    && let Ok(mut main) = self.find_workspace(MAIN_WORKSPACE)
                {
                    main.projects.extend(homeless);
                    self.put_workspace(main);
                }
                // Its sessions keep running; they now live in main.
                let mut moved_ids = Vec::new();
                for s in self.sessions() {
                    let moved = {
                        let mut m =
                            s.meta.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        let moved = m.place.workspace.as_deref() == Some(name.as_str());
                        if moved {
                            m.place.workspace = Some(MAIN_WORKSPACE.into());
                        }
                        moved
                    };
                    if moved {
                        moved_ids.push(s.id);
                        s.save(None);
                        let _ =
                            self.events.send(DomainEvent::SessionUpdated { info: self.info(&s) });
                    }
                }
                // Its SHELLS keep their numbers in main where they're free (SPEC §23.3).
                self.reslot(&moved_ids);
                let _ = self.events.send(DomainEvent::WorkspaceRemoved { id: w.id });
                Ok(Reply::Done)
            }
            Request::WorkspaceMember { name, project, remove } => {
                let mut w = self.find_workspace(&name)?;
                let p = self.find_project(&project)?;
                if remove {
                    w.projects.retain(|id| *id != p.id);
                } else if !w.projects.contains(&p.id) {
                    w.projects.push(p.id);
                }
                self.put_workspace(w.clone());
                Ok(Reply::Workspace { info: w })
            }
            Request::ProfileList => Ok(self.profile_list()),
            Request::ProfileEnv { name } => {
                let name = self.check_profile(Some(name))?.unwrap_or_default();
                self.profile_env(&name)
            }
            Request::ProfileRename { old, new } => {
                self.profile_rename(&lookup::key(&old), &new).await
            }
            Request::ProfileResolve { spec } => {
                let explicit = spec.profile.clone().or_else(|| {
                    spec.agent
                        .as_deref()
                        .and_then(|a| ptyro_agents::split_agent(a).1.map(str::to_owned))
                });
                let target = self.target(spec.worktree.as_deref(), &spec.cwd)?;
                let ws = self
                    .home_workspace(spec.workspace.as_deref(), target.as_ref().map(|(_, p)| p))?;
                let r = self.resolve_profile(
                    explicit.as_deref(),
                    target.as_ref(),
                    &ws,
                    spec.override_pin,
                    spec.confirmed,
                )?;
                Ok(Reply::Resolved { profile: r.profile, reason: r.reason, question: r.question })
            }
            other => self.handle_worktrees(other).await,
        }
    }
}

fn check_notify(n: Option<String>) -> Result<Option<String>, Error> {
    match n.as_deref() {
        None | Some("all" | "badge" | "mute") => Ok(n),
        Some(other) => {
            Err(Error::invalid(format!("notify must be all, badge or mute (not {other:?})")))
        }
    }
}

/// Git repositories under `roots`, at most `depth` levels down; never descends into a repo,
/// hidden directories, or dependency trees.
pub fn scan_repos(roots: &[PathBuf], depth: u8) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u8, out: &mut Vec<PathBuf>) {
        if dir.join(".git").exists() {
            out.push(dir.to_path_buf());
            return;
        }
        if depth == 0 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut dirs: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter(|e| {
                let n = e.file_name();
                let n = n.to_string_lossy();
                !n.starts_with('.')
                    && !matches!(n.as_ref(), "node_modules" | "target" | "vendor" | "venv")
            })
            .map(|e| e.path())
            .collect();
        dirs.sort();
        for d in dirs {
            walk(&d, depth - 1, out);
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, depth, &mut out);
    }
    out.dedup();
    out
}

/// `path` resolved, remembered for half a minute: this runs under the registry lock for every
/// worktree on every sweep, and a checkout on a slow or stale mount must cost its syscall once,
/// not on every call.
fn canonical(path: &Path) -> std::path::PathBuf {
    use std::collections::HashMap;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static CACHE: Mutex<Option<HashMap<std::path::PathBuf, (std::path::PathBuf, Instant)>>> =
        Mutex::new(None);
    let now = Instant::now();
    {
        let mut guard = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let map = guard.get_or_insert_with(HashMap::new);
        if let Some((c, at)) = map.get(path)
            && now.duration_since(*at) < Duration::from_secs(30)
        {
            return c.clone();
        }
    }
    let c = ptyro_core::os::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let mut guard = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let map = guard.get_or_insert_with(HashMap::new);
    if map.len() > 1024 {
        map.clear();
    }
    map.insert(path.to_path_buf(), (c.clone(), now));
    c
}

/// The worktree whose checkout holds `path` (already resolved), innermost first. Both sides are
/// compared resolved: on macOS a checkout under /var or /tmp really lives in /private.
pub(crate) fn innermost<'a>(
    worktrees: impl Iterator<Item = &'a WorktreeInfo>,
    path: &Path,
) -> Option<&'a WorktreeInfo> {
    worktrees
        .map(|w| (w, canonical(&w.path)))
        .filter(|(_, root)| ptyro_core::os::path_starts_with(path, root))
        .max_by_key(|(_, root)| root.as_os_str().len())
        .map(|(w, _)| w)
}

#[cfg(test)]
mod tests {
    use ptyro_core::ErrorCode;
    use ptyro_core::model::{ProjectInfo, WorkspaceInfo, WorktreeInfo, WorktreeState};
    use ptyro_store::Registry;

    fn project(id: &str, slug: &str) -> ProjectInfo {
        ProjectInfo {
            id: id.into(),
            machine: None,
            slug: slug.into(),
            root: format!("/nowhere/{slug}").into(),
            default_branch: None,
            remote_url: None,
            pin: None,
            created_ms: 0,
            last_used_ms: None,
            moved_to: None,
        }
    }

    fn worktree(id: &str, p: &ProjectInfo, name: &str) -> WorktreeInfo {
        WorktreeInfo {
            id: id.into(),
            machine: None,
            project: p.id.clone(),
            project_slug: p.slug.clone(),
            name: name.into(),
            path: format!("/nowhere/{}-{name}", p.slug).into(),
            branch: None,
            base: None,
            is_root: false,
            profile: None,
            state: WorktreeState::Ready,
            created_ms: 0,
            removed_ms: None,
            last_used_ms: None,
            status: None,
            locked: false,
            title: None,
        }
    }

    fn workspace(id: &str, name: &str) -> WorkspaceInfo {
        WorkspaceInfo {
            id: id.into(),
            machine: None,
            name: name.into(),
            profile: "default".into(),
            notify: "all".into(),
            projects: Vec::new(),
            created_ms: 0,
        }
    }

    /// One policy for projects, worktrees and workspaces (SPEC §2.3): names first, whatever
    /// their case; ids by their last 4 or more characters; several are listed, never picked.
    #[tokio::test]
    async fn projects_worktrees_and_workspaces_resolve_one_way() {
        let app = project("01aaaaaaaaaaaaaaaaaaaa1234", "app");
        let lib = project("01bbbbbbbbbbbbbbbbbbbb1234", "lib");
        let reg = Registry {
            workspaces: vec![
                workspace("01cccccccccccccccccccc5678", "main"),
                workspace("01dddddddddddddddddddd9876", "work"),
            ],
            worktrees: vec![
                worktree("01eeeeeeeeeeeeeeeeeeee4321", &app, "feat"),
                worktree("01ffffffffffffffffffff8765", &lib, "feat"),
            ],
            projects: vec![app, lib],
            trust: Vec::new(),
        };
        let dir = tempfile::tempdir().unwrap();
        let d = crate::daemon::test_daemon(dir.path(), reg);

        // Projects: slug in any case, `p:` and an id suffix of 4 or more.
        assert_eq!(d.find_project("APP").unwrap().slug, "app");
        assert_eq!(d.find_project("p:B1234").unwrap().slug, "lib");
        let e = d.find_project("1234").unwrap_err();
        assert_eq!(e.code, ErrorCode::Ambiguous, "{e:?}");
        assert_eq!(e.message, r#"2 projects match "1234": say which, app or lib"#);
        let e = d.find_project("234").unwrap_err();
        assert_eq!(e.code, ErrorCode::NotFound, "{e:?}");
        assert!(e.message.contains("no project matches") && e.message.contains("at least 4"));
        assert!(d.find_project("aaaa").is_err(), "the middle of an id is no address");

        // Worktrees: a name two projects share lists both; `project/name` in any case.
        let e = d.find_worktree("feat").unwrap_err();
        assert_eq!(e.code, ErrorCode::Ambiguous, "{e:?}");
        assert_eq!(e.message, r#"2 worktrees are named "feat": say which, app/feat or lib/feat"#);
        assert_eq!(d.find_worktree("LIB/Feat").unwrap().project_slug, "lib");
        assert_eq!(d.find_worktree("w:4321").unwrap().project_slug, "app");
        let e = d.find_worktree("nope").unwrap_err();
        assert_eq!(e.code, ErrorCode::NotFound);
        assert_eq!(e.message, r#"no worktree matches "nope""#);

        // Workspaces: by name in any case or by id; not found lists the ones there are.
        assert_eq!(d.find_workspace("Work").unwrap().name, "work");
        assert_eq!(d.find_workspace("9876").unwrap().name, "work");
        let e = d.find_workspace("home").unwrap_err();
        assert_eq!(e.code, ErrorCode::NotFound);
        assert_eq!(e.message, r#"no workspace matches "home"; the workspaces are main and work"#);
    }
}
