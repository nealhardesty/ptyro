//! What passes between the app and the daemon: connecting, requests, and what each message, event
//! and reply does.

use super::*;

impl App {
    // ── connection ──────────────────────────────────────────────────────────

    pub async fn connect(&mut self) -> Result<(), String> {
        let mut client = Client::connect(&self.connect).await.map_err(|e| e.to_string())?;
        self.pushes = Some(client.pushes());
        let client = Arc::new(client);
        client.send(ClientMsg::WatchEvents).map_err(|e| e.message)?;
        let sessions = match client.request(Request::List).await.map_err(|e| e.message)? {
            Reply::Sessions { sessions } => sessions,
            _ => Vec::new(),
        };
        self.last_listed = sessions.iter().map(|s| s.id).collect();
        self.sessions = sessions;
        self.load_registry(&client).await;
        self.client = Some(Arc::clone(&client));
        self.lost_since = None;
        self.subscribed.clear();
        self.sizes.clear();
        self.caches.clear();
        // A new daemon (or connection) knows nothing of our focus or control.
        self.reported_focus = None;
        self.controller.clear();
        // A daemon of another version: an update may have replaced this TUI's binary too.
        self.check_binary();
        Ok(())
    }

    /// Workspaces, projects, worktrees and profiles (events keep them current).
    async fn load_registry(&mut self, client: &Client) {
        if let Ok(Reply::Workspaces { workspaces }) = client.request(Request::WorkspaceList).await {
            self.workspaces = workspaces;
        }
        if let Ok(Reply::Projects { projects }) = client.request(Request::ProjectList).await {
            self.projects = projects;
        }
        if let Ok(Reply::Worktrees { worktrees }) =
            client.request(Request::WorktreeList { project: None }).await
        {
            self.worktrees = worktrees;
        }
        if let Ok(Reply::Profiles { profiles }) = client.request(Request::ProfileList).await {
            self.profiles = profiles;
        }
        if let Ok(Reply::Machines { machines }) = client.request(Request::MachineList).await {
            self.machines = machines;
        }
        if let Ok(Reply::Status { status }) = client.request(Request::Status).await {
            self.machine = status.machine;
            self.host_load = status.load;
        }
        if let Ok(Reply::Usage { usage }) = client.request(Request::Usage).await {
            self.usage =
                usage.into_iter().map(|u| ((u.profile.clone(), u.agent.clone()), u)).collect();
        }
    }

    /// Restore the saved view (unless raw or view-only), then make sure `opts.focus` is shown.
    pub async fn restore_view(&mut self) {
        // A layout changed while the daemon was away is newer than the one it kept: send it
        // first, and stay on the workspace it belongs to, instead of loading the old one over it.
        let unsaved = self.view_dirty_since.is_some() && !self.opts.raw && !self.opts.view_only;
        if unsaved
            && let Some(client) = &self.client
            && let Some(reqs) = self.view_requests()
        {
            for r in reqs {
                let _ = client.request(r).await;
            }
            self.view_dirty_since = None;
        }
        if self.opts.workspace.is_none()
            && !unsaved
            && !self.opts.raw
            && let Some(client) = &self.client
            && let Ok(Reply::View { view: Some(v) }) =
                client.request(Request::LoadView { name: LAST_WORKSPACE.into() }).await
            && let Some(ws) = v["workspace"].as_str()
            && self.workspaces.iter().any(|w| w.name == ws)
        {
            self.workspace = ws.to_owned();
        }
        if let Some(id) = self.opts.focus
            && let Some(ws) = self.session(id).map(|s| self.home_of(s))
        {
            self.workspace = ws;
        }
        self.load_view().await;
        self.refresh_again();
    }

    /// The workspace a session shows up under in the sidebar (MM1.B: the first that has its
    /// project, else its home, else its machine's `main`).
    pub fn home_of(&self, s: &SessionInfo) -> String {
        self.tree().home(s)
    }

    /// Load the current workspace's saved view.
    async fn load_view(&mut self) {
        self.layout = Layout::default();
        self.panes = HashMap::from([(1, PaneState::default())]);
        self.focused = 1;
        self.zoom = false;
        self.drawer = None;
        self.kept = None;
        let saved = match &self.client {
            Some(client) if !self.opts.raw => {
                let load = |name: String| async move {
                    match client.request(Request::LoadView { name }).await {
                        Ok(Reply::View { view: Some(v) }) => {
                            serde_json::from_value::<SavedView>(v).ok()
                        }
                        _ => None,
                    }
                };
                match load(ALL_VIEW.into()).await {
                    Some(v) => Some(v),
                    // From before one layout for all: the last workspace's, once.
                    None => load(self.workspace.clone()).await,
                }
            }
            _ => None,
        };
        if let Some(saved) = saved {
            let mut ordered_all = self.ordered();
            ordered_all.extend(self.sessions.iter().filter(|s| s.quick).map(|s| s.id));
            self.layout = saved.layout.sanitize();
            self.panes = self
                .layout
                .panes()
                .into_iter()
                .map(|p| {
                    let session = saved
                        .panes
                        .get(&p)
                        .cloned()
                        .flatten()
                        .and_then(|s| s.parse::<SessionId>().ok())
                        .filter(|id| ordered_all.contains(id));
                    (p, PaneState { session, ..PaneState::default() })
                })
                .collect();
            self.focused =
                if self.layout.contains(saved.focus) { saved.focus } else { self.layout.first() };
            self.zoom = saved.zoom;
            self.sidebar = saved.sidebar;
            self.sidebar_width = saved.sidebar_width.clamp(12, SIDEBAR_MAX);
            self.show = saved.show;
            self.scope = saved.scope;
            self.restore_drawer(saved.drawer, saved.drawer_share);
            self.restore_kept(saved.kept, &ordered_all);
        }
        let ordered = self.ordered();
        // `ptyro shell` asks for a quick terminal: it opens in the drawer (UX1.25).
        let focus = self.opts.focus.take();
        // Opened on a session (`ptyro attach NAME`) or a workspace outside the saved tab: the tab
        // that has it.
        if let Some(id) = focus {
            self.follow_tab_to_session(id);
        } else if let Some(w) = self.opts.workspace.clone().filter(|_| !self.opened_on_workspace) {
            self.opened_on_workspace = true;
            self.rows_with(&Row::Workspace(w));
        }
        let quick = focus.filter(|id| self.session(*id).is_some_and(|s| s.quick));
        let want = focus.filter(|_| quick.is_none()).or_else(|| {
            let shown = self.panes.get(&self.focused).and_then(|p| p.session);
            shown.or_else(|| {
                ordered
                    .iter()
                    .rev()
                    .copied()
                    .find(|id| self.session(*id).is_some_and(|s| s.state.is_live()))
            })
        });
        if let Some(id) = want {
            if let Some((pane, _)) = self.panes.iter().find(|(_, p)| p.session == Some(id)) {
                self.focused = *pane;
            } else if let Some(p) = self.panes.get_mut(&self.focused) {
                p.session = Some(id);
            }
        }
        self.settle_empty_panes(&ordered);
        self.sync();
        if let Some(id) = quick {
            self.toggle_quick(Some(id), None, None);
        }
    }

    pub(crate) fn client(&self) -> Option<&Arc<Client>> {
        self.client.as_ref()
    }

    pub(crate) fn send(&self, msg: ClientMsg) {
        if let Some(c) = self.client() {
            let _ = c.send(msg);
        }
    }

    pub(crate) fn request(&self, pending: Pending, req: Request) {
        let Some(client) = self.client().cloned() else {
            // Not connected (the daemon is restarting): say so for what the person asked for,
            // instead of silently doing nothing. Background refreshes just try again.
            if !matches!(
                pending,
                Pending::Saved
                    | Pending::List
                    | Pending::Registry
                    | Pending::Resolved
                    | Pending::Updates { .. }
            ) {
                let why = "not connected: waiting for the daemon to come back";
                let _ = self.tx.send(AppMsg::Reply(
                    pending,
                    Err(ptyro_core::Error::new(ErrorCode::DaemonUnavailable, why)),
                ));
            }
            return;
        };
        let tx = self.tx.clone();
        // Kept for a refusal's way through (SPEC §6.6): the same request, said again.
        let again = req.fixable().then(|| req.clone());
        tokio::spawn(async move {
            let res = client.request(req).await;
            let retry = match (&res, again) {
                (Err(e), Some(r)) => e.fix.as_ref().and_then(|f| r.with_fix(&f.again)),
                _ => None,
            };
            let _ = tx.send(match (res, retry) {
                (Err(e), Some(r)) => AppMsg::Refused(pending, e, Box::new(r)),
                (res, _) => AppMsg::Reply(pending, res),
            });
        });
    }

    pub fn lost(&mut self, reason: &str) {
        if self.quitting {
            self.client = None;
            self.pushes = None;
            self.quit = Some(AttachEnd::Stopped);
            return;
        }
        if self.client.is_some() {
            self.toast_err(format!("lost the daemon ({reason}); reconnecting…"));
        }
        self.client = None;
        self.pushes = None;
        self.lost_since.get_or_insert_with(Instant::now);
        self.dirty = true;
    }

    // ── server messages ─────────────────────────────────────────────────────

    /// What the daemon says: a pane that now shows another session (another device's window,
    /// a session gone and its pane refilled) tucks the drawer away, as a command does.
    pub fn on_server(&mut self, msg: ServerMsg) {
        let before = self.quick_stance();
        self.server_msg(msg);
        self.tuck_away(before);
    }

    fn server_msg(&mut self, msg: ServerMsg) {
        self.dirty = true;
        match msg {
            ServerMsg::Screen { frame } => {
                if let Some(cache) = self.caches.get_mut(&frame.session) {
                    cache.apply(frame.keyframe, frame.seq, &frame.delta);
                }
                self.send(ClientMsg::Ack { session: frame.session, seq: frame.seq });
            }
            ServerMsg::Event { event } => {
                self.on_event(event);
                self.retry_reveal();
            }
            ServerMsg::Goodbye { reason } => self.lost(&reason),
            _ => {}
        }
    }

    /// A `List` reply (every 2 s, and after events were lost): it is the truth about what
    /// exists, so a session it no longer names (whose removal event never came) is gone from
    /// panes and every per-session map. One made by an event after the reply was asked for
    /// isn't in it yet and stays.
    pub(super) fn got_list(&mut self, listed: Vec<SessionInfo>) {
        let named: HashSet<SessionId> = listed.iter().map(|s| s.id).collect();
        let gone: Vec<SessionId> = self
            .sessions
            .iter()
            .map(|s| s.id)
            .filter(|id| self.last_listed.contains(id) && !named.contains(id))
            .collect();
        if !gone.is_empty() && !self.opts.raw {
            let order = self.ordered();
            for id in &gone {
                if self.drawer_session() == Some(*id) {
                    self.hide_drawer();
                }
                self.forget_kept(*id);
                self.move_on(*id, &order, true);
            }
        }
        let newer: Vec<SessionInfo> = self
            .sessions
            .iter()
            .filter(|s| !self.last_listed.contains(&s.id) && !named.contains(&s.id))
            .cloned()
            .collect();
        self.sessions = listed;
        self.sessions.extend(newer);
        for id in gone {
            self.forget_session(id);
        }
        self.last_listed = named;
    }

    /// Drop what is kept per session once it is gone (these maps would only grow).
    fn forget_session(&mut self, id: SessionId) {
        self.stopping.remove(&id);
        self.marked.retain(|m| *m != id);
        self.controller.remove(&id);
        self.caches.remove(&id);
        self.sizes.remove(&id);
        self.subscribed.remove(&id);
        for p in self.panes.values_mut() {
            if p.last == Some(id) {
                p.last = None;
            }
        }
    }

    pub(crate) fn upsert(&mut self, info: SessionInfo) {
        match self.sessions.iter_mut().find(|s| s.id == info.id) {
            Some(s) => *s = info,
            None => self.sessions.push(info),
        }
    }

    pub(super) fn on_event(&mut self, event: DomainEvent) {
        // Home shows all of it: whatever changed, it asks again shortly.
        self.home_news();
        match event {
            // We fell behind: what we know may be stale.
            DomainEvent::EventsLost { .. } => {
                self.request(Pending::List, Request::List);
            }
            DomainEvent::SessionCreated { info } => {
                // The agent a new worktree was waiting for (after its setup script).
                let follow = self.follow.as_ref().is_some_and(|(w, _)| {
                    info.worktree.as_deref() == Some(w.as_str()) && info.kind == SessionKind::Agent
                });
                let id = info.id;
                self.upsert(info);
                if follow && let Some((_, pane)) = self.follow.take() {
                    if self.layout.contains(pane) {
                        self.focused = pane;
                    }
                    self.show(id, None);
                }
            }
            DomainEvent::SessionUpdated { info } => self.upsert(info),
            DomainEvent::SessionExited { info } => {
                if self.opts.raw && self.focused_session() == Some(info.id) {
                    self.quit = Some(AttachEnd::Exited(info.state.clone()));
                }
                let id = info.id;
                self.upsert(info);
                // An editor that's done gives its screen back to what it replaced (UX3.1).
                if self.tool_back.remove(&id) && self.focused_session() == Some(id) {
                    self.go_back();
                }
                // You stopped it here: its panes move on, and it stays in the sidebar.
                if self.stopping.remove(&id)
                    && !self.opts.raw
                    && self.config.ui.on_stop == ptyro_core::config::OnStop::Next
                {
                    let order = self.ordered();
                    self.move_on(id, &order, false);
                }
            }
            DomainEvent::SessionRestarted { info } => {
                let id = info.id;
                self.upsert(info);
                // Fresh process, fresh screen: resubscribe.
                if self.subscribed.remove(&id) {
                    self.send(ClientMsg::Unsubscribe { session: id });
                    self.sizes.remove(&id);
                }
                self.sync();
            }
            DomainEvent::SessionRemoved { id } => {
                self.stopping.remove(&id);
                if self.opts.raw {
                    self.sessions.retain(|s| s.id != id);
                    if self.focused_session() == Some(id) {
                        self.quit = Some(AttachEnd::Gone);
                    }
                    self.sync();
                    return;
                }
                // `exit` in the quick terminal: its drawer closes (UX1.25).
                if self.drawer_session() == Some(id) {
                    self.hide_drawer();
                }
                // The order as it was, so "the next one" means the one after it in the sidebar.
                let order = self.ordered();
                self.forget_kept(id);
                self.tool_back.remove(&id);
                self.move_on(id, &order, true);
                self.sessions.retain(|s| s.id != id);
                self.forget_session(id);
                self.view_changed();
            }
            DomainEvent::ControllerChanged { session, controller } => {
                let me = self.client().map(|c| c.id);
                self.controller.insert(session, controller.is_none_or(|c| Some(c) == me));
            }
            DomainEvent::Bell { session } => {
                if self.subscribed.contains(&session) {
                    crate::bell();
                }
            }
            // A program's copy goes to your terminal's clipboard, not ptyro's paste buffer (that
            // holds only what you yanked, so a session can't plant text for another).
            DomainEvent::Clipboard { session, text } => {
                if self.subscribed.contains(&session) && self.config.clipboard.allow_write {
                    crate::osc52(&text);
                    let name = self.session(session).map_or("a session", |s| s.name.as_str());
                    let name = name.to_owned();
                    if let crate::outer::Clipboard::No(why) = &self.clipboard {
                        let why = why.clone();
                        self.toast(format!(
                            "{name} copied text, but it can't reach your clipboard: {why}"
                        ));
                    }
                    self.program_copy = Some((name, Instant::now()));
                }
            }
            DomainEvent::SessionResumed { session } => {
                if self.subscribed.contains(&session) {
                    let name = self.session(session).map_or("the session", |s| s.name.as_str());
                    self.toast(format!(
                        "resumed {name}: Ctrl-Z suspended it, and there's no shell here to fg it"
                    ));
                }
            }
            DomainEvent::Notification { .. } | DomainEvent::Alert { .. } => {}
            DomainEvent::Notify { session, title, body, bell, .. } => {
                // Our outer terminal shows it (SPEC §9.5); not for what we're looking at.
                if !(self.terminal_focused && self.focused_session() == Some(session)) {
                    crate::notify_outer(&title, &body);
                    if bell {
                        crate::bell();
                    }
                }
            }
            DomainEvent::UsageUpdated { usage } => {
                self.usage.insert((usage.profile.clone(), usage.agent.clone()), usage);
            }
            DomainEvent::HostLoad { load } => self.host_load = load,
            // The web's setup runs (the TUI runs its own, `ptyro setup` in a split).
            DomainEvent::KbUpdated { .. } => self.library_news(),
            // A pass over a root: the Sources tab shows how far it is.
            DomainEvent::KbProgress { root, done, of, .. } => {
                self.sources_progress(&root, done, of)
            }
            DomainEvent::SetupProgress { .. } => {}
            DomainEvent::ProjectUpdated { info } => {
                // Found where its repository is now (SPEC §10.1): said once, the move one key away.
                let was = self.project(&info.id).and_then(|p| p.moved_to.clone());
                if let Some(to) = info.moved_to.clone().filter(|to| was.as_ref() != Some(to)) {
                    self.toast_offer(
                        format!("{} seems to have moved to {}", info.slug, to.display()),
                        false,
                        move_offer(&info.id, &info.slug, &to),
                    );
                }
                if let Some(Overlay::Settings(p)) = self.overlay.as_mut() {
                    p.set_pin(&info.id, info.pin.clone());
                }
                upsert_by(&mut self.projects, info, |p| p.id.clone())
            }
            DomainEvent::ProjectRemoved { id } => self.projects.retain(|p| p.id != id),
            DomainEvent::ProjectAutoAdded { info, workspace, notes } => {
                upsert_by(&mut self.projects, info.clone(), |p| p.id.clone());
                let undo = Request::ProjectRemove { addr: info.id.clone(), release: true };
                let done = format!("forgot {}; it won't be registered on its own again", info.slug);
                self.toast_offer(
                    format!("registered {} in {workspace}", info.slug),
                    false,
                    Offer { label: "undo".into(), then: Then::Send(Box::new(undo), done) },
                );
                // A pin its rules suggest still asks, as adding it by hand does (SPEC §10.10).
                if self.overlay.is_none()
                    && notes.iter().any(|n| n.starts_with("pinned to profile"))
                    && let Some(pin) = &info.pin
                {
                    self.overlay = Some(Overlay::Confirm {
                        text: format!(
                            "{} matches profile {pin}'s rules and is now pinned to it. Keep the pin? [Y/n]",
                            info.slug
                        ),
                        action: Confirmed::KeepPin(info.id.clone()),
                    });
                }
            }
            DomainEvent::WorkspaceUpdated { info } => {
                upsert_by(&mut self.workspaces, info, |w| w.id.clone())
            }
            DomainEvent::MachineUpdated { info } => {
                self.machine_news(info);
            }
            DomainEvent::MachineRemoved { name } => self.machines.retain(|m| m.name != name),
            DomainEvent::WorkspaceRemoved { id } => {
                let name = self.workspaces.iter().find(|w| w.id == id).map(|w| w.name.clone());
                self.workspaces.retain(|w| w.id != id);
                if name.as_deref() == Some(self.workspace.as_str()) {
                    self.switch_workspace(MAIN_WORKSPACE.into());
                }
            }
            DomainEvent::WorktreeUpdated { info } => {
                // Locked now: kept, so no longer stale.
                if info.locked && self.worktree(&info.id).is_some_and(|w| !w.locked) {
                    self.stale_changed();
                }
                upsert_by(&mut self.worktrees, info, |w| w.id.clone());
                self.try_after_add();
            }
            DomainEvent::WorktreeRemoved { id } => {
                self.worktrees.retain(|w| w.id != id);
                self.stale_changed();
            }
            DomainEvent::WorktreeProgress { worktree, step } => {
                self.toast(format!("{worktree}: {step}"))
            }
            DomainEvent::ConfigReloaded { error } => match error {
                Some(e) => self.toast_err(format!("config not applied: {e}")),
                None => {
                    // The panel made this change (or is showing the file): it says its own.
                    let in_panel = matches!(self.overlay, Some(Overlay::Settings(_)));
                    self.reload_config_with(!in_panel);
                    if let Some(Overlay::Settings(p)) = &mut self.overlay {
                        p.refresh();
                    }
                    self.request(Pending::Registry, Request::ProfileList);
                    // The knowledge base's switches may have moved.
                    self.library_news();
                }
            },
        }
    }

    /// Set `key` in the config file, as the settings panel would, and read the file again.
    pub(crate) fn set_config(&mut self, key: &str, value: &str, done: &str) {
        let layer =
            ptyro_core::settings::Layer::User(ptyro_core::config::Config::path(&self.paths));
        let op = ptyro_core::settings::Op::Set { key: key.into(), value: value.into() };
        let lk = ptyro_core::settings::Lookups::default();
        match ptyro_core::settings::apply(&layer, &op, &lk, &|_| Ok(())) {
            Ok(_) => {
                self.toast(done);
                self.reload_config_with(false);
            }
            Err(e) => self.toast_err(format!("{key}: {e}")),
        }
    }

    /// Switch meaning search on in the config file, as the settings panel would; the daemon
    /// sees the change and downloads its model.
    pub(crate) fn meaning_on(&mut self) {
        self.set_config(
            "kb.meaning",
            "true",
            "meaning search is on: its model is downloading (ptyro doctor shows how far)",
        );
    }

    /// Read the config again; `say` toasts that it was (the settings panel makes the change
    /// itself and says its own).
    pub(crate) fn reload_config_with(&mut self, say: bool) {
        let path = Config::path(&self.paths);
        match Config::load(&path) {
            Ok(config) => {
                let (keymap, errors) = Keymap::new(&config);
                self.keymap = keymap;
                self.theme_name = config.ui.theme.clone();
                self.theme = Theme::resolve(&self.theme_name, no_color());
                let old = std::mem::replace(&mut self.config, config);
                // What a change to the file does at once, beyond what is read each time it is
                // used: the sidebar's visibility and width follow the file when the file moved.
                // (The mouse is the event loop's, which toggles terminal capture to match.)
                if old.ui.sidebar != self.config.ui.sidebar && !self.opts.raw {
                    self.sidebar = self.config.ui.sidebar;
                }
                if old.ui.sidebar_width != self.config.ui.sidebar_width {
                    self.set_sidebar_width(self.config.ui.sidebar_width);
                }
                match errors.first() {
                    Some(e) => self.toast_err(format!("config: {e}")),
                    None if say => self.toast("config reloaded"),
                    None => {}
                }
                self.sync();
            }
            Err(e) => self.toast_err(e.to_string()),
        }
    }

    /// A reply: what it shows (a new shell, a session a command asked for) arrives after the
    /// command returned, so it tucks the drawer away here. Not a workspace's saved view, which
    /// brings back the drawer it was left with.
    pub fn on_reply(&mut self, msg: AppMsg) {
        if matches!(msg, AppMsg::View(..)) {
            return self.reply(msg);
        }
        let before = self.quick_stance();
        self.reply(msg);
        self.tuck_away(before);
    }

    pub(super) fn reply(&mut self, msg: AppMsg) {
        self.dirty = true;
        let (pending, res, retry) = match msg {
            AppMsg::Reply(p, r) => (p, r, None),
            AppMsg::Refused(p, e, r) => (p, Err(e), Some(r)),
            AppMsg::Health(checks) => {
                self.got_health(checks);
                return;
            }
            AppMsg::SetupFound(found) => {
                self.setup_found(found);
                return;
            }
            AppMsg::Binary { on_disk, daemon } => {
                self.got_binary(on_disk, &daemon);
                return;
            }
            AppMsg::About(doc) => {
                if let Some(Overlay::About { doc: slot, .. }) = &mut self.overlay {
                    *slot = Some(doc.unwrap_or_else(|| serde_json::json!({ "failed": true })));
                }
                return;
            }
            AppMsg::View(name, r) => {
                // Switched on again since: that view is stale.
                if name != self.workspace {
                    return;
                }
                let view = match r {
                    Ok(Reply::View { view }) => view,
                    _ => None,
                };
                self.apply_view(view);
                self.refresh_again();
                return;
            }
        };
        // The setup checklist's split started, or couldn't (BOOT2).
        if let Pending::Spawned { spec, .. } = &pending
            && self.setup_run.is_some()
        {
            let name = spec.name.clone();
            // Asked to agree first: the Confirm overlay may still start it (a `y`), so the run
            // is kept until it does, or the person declines (BOOT2's M2).
            let asked = matches!(&res, Err(e) if e.code == ErrorCode::NeedsConfirmation);
            if !asked {
                self.setup_spawned(name.as_deref(), res.is_ok());
            }
        }
        // A reply that opens a dialog must not replace the box someone is typing in: it is
        // held aside while the reply is handled, then put back (and the reply said so).
        // (A peek's own screen arrives into the box it fills in: that one is not held.)
        let held = match &self.overlay {
            Some(
                Overlay::Prompt { .. }
                | Overlay::Task { .. }
                | Overlay::Peek { .. }
                | Overlay::Form(_),
            ) if !matches!(pending, Pending::Peek(_)) => self.overlay.take(),
            _ => None,
        };
        // A refusal's way through, for the reply's error to offer (SPEC §6.6).
        self.retry = retry;
        self.handle_reply(pending, res);
        self.retry = None;
        if let Some(h) = held {
            if self.overlay.is_some() {
                self.toast("a reply arrived while you were typing: ask again when you're done");
            }
            self.overlay = Some(h);
        }
    }

    pub(super) fn handle_reply(&mut self, pending: Pending, res: Result<Reply, ptyro_core::Error>) {
        match (pending, res) {
            (Pending::Confirm(req, then), Err(e)) if e.code == ErrorCode::NeedsConfirmation => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Again(req, then),
                });
            }
            (Pending::Confirm(_, then), r) => self.handle_reply(*then, r),
            (Pending::List, Ok(Reply::Sessions { sessions })) => self.got_list(sessions),
            (Pending::Updates { note: noting }, Ok(Reply::Updates { offered, note })) => {
                self.got_updates(offered, note, noting)
            }
            // An older daemon (before protocol 1.35) can't say: nothing to offer.
            (Pending::Updates { .. }, _) => {}
            (Pending::KbRows(asked), res) => self.library_rows(asked, res),
            (Pending::KbStatus, Ok(Reply::KbStatus { status })) => self.library_status(status),
            (Pending::KbStatus, Err(_)) => {}
            (Pending::KbPreview(addr), Ok(Reply::KbDoc { item, chunks, at, .. })) => {
                self.library_previewed(&addr, item, chunks, at)
            }
            // The row went while its text was asked for (forgotten, read again).
            (Pending::KbPreview(_), Err(_)) => {}
            (Pending::KbReader(piece), Ok(Reply::KbDoc { item, chunks, .. })) => {
                self.library_read(piece, item, chunks)
            }
            (Pending::KbReaderAgain, Ok(Reply::KbDoc { item, chunks, .. })) => {
                self.library_read_again(item, chunks)
            }
            // The news was that it went (forgotten from here, or elsewhere).
            (Pending::KbReaderAgain, Err(_)) => {}
            (Pending::KbResume, Ok(Reply::KbDoc { item, .. })) => self.library_resumed(&item),
            (Pending::KbForgotten, Ok(Reply::KbForgotten { items, chunks })) => {
                self.library_forgot(items, chunks)
            }
            (Pending::KbSynced, Ok(Reply::KbSynced { notes, changed, removed, roots })) => {
                self.library_synced(notes, changed, removed, roots)
            }
            (Pending::KbOlder(asked), Ok(Reply::KbItems { items })) => {
                self.library_older_rows(asked, items)
            }
            (Pending::ClonePlan(repo), Ok(Reply::ClonePlan { into, pin, .. })) => {
                self.open_clone_form(repo, into, pin)
            }
            (Pending::KbPaths, Ok(Reply::Paths { paths })) => self.ingest_paths(paths),
            (Pending::KbPaths, Err(_)) => self.ingest_paths(Vec::new()),
            (Pending::KbIngested(machine), Ok(Reply::KbIngested { root, plan })) => {
                self.ingested(machine, &root, &plan)
            }
            (Pending::KbRemoved, Ok(Reply::KbRemoved { name, items, chunks })) => {
                self.sources_removed(&name, items, chunks)
            }
            (Pending::KbPlaced, Ok(Reply::KbPlaced { root })) => self.sources_placed(&root),
            (Pending::KbCounted(read), Ok(Reply::KbHistory { plan })) => {
                self.backfill_counted(read, &plan)
            }
            (Pending::KbBackfilled(said), Ok(Reply::KbHistory { .. })) => {
                self.toast(said);
                self.library_news();
            }
            (Pending::Registry, Ok(Reply::Profiles { profiles })) => {
                self.profiles = profiles;
                self.profiles_arrived();
            }
            (Pending::RemoteEditors(wt), Ok(Reply::Editors { names, default })) => {
                self.editor_picker(wt, names, &default, true);
            }
            (Pending::EditorOpened(_), Ok(Reply::Session { info })) => self.handle_reply(
                Pending::Spawned { split: None, spec: Box::default(), back: false },
                Ok(Reply::Session { info }),
            ),
            (Pending::EditorOpened(name), Ok(Reply::Notes { notes })) => {
                self.toast(if notes.is_empty() {
                    format!("opened in {name}")
                } else {
                    notes.join(" · ")
                });
            }
            (Pending::Spawned { split, back, .. }, Ok(Reply::Session { info })) => {
                let id = info.id;
                if back {
                    self.tool_back.insert(id);
                }
                self.refresh_again();
                self.upsert(info);
                self.show(id, split);
            }
            (Pending::Quick(style), Ok(Reply::Session { info })) => {
                let id = info.id;
                self.upsert(info);
                self.show_quick(style, id);
            }
            (Pending::Spawned { split, spec, .. }, Err(e))
                if e.code == ErrorCode::NeedsConfirmation =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Spawn(spec, split),
                });
            }
            (Pending::WorktreeCreated { split, spec }, Err(e))
                if e.code == ErrorCode::NeedsConfirmation =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Worktree(spec, split),
                });
            }
            (
                Pending::WorktreeCreated { split, .. },
                Ok(Reply::WorktreeCreated {
                    info,
                    setup,
                    agent,
                    agent_pending,
                    untrusted,
                    notes,
                    ..
                }),
            ) => {
                let pane_shown = agent.as_ref().or(setup.as_ref()).map(|s| s.id);
                self.refresh_again();
                upsert_by(&mut self.worktrees, info.clone(), |w| w.id.clone());
                for s in [setup, agent].into_iter().flatten() {
                    self.upsert(s);
                }
                match pane_shown {
                    Some(id) => self.show(id, split),
                    None => self.reveal_worktree(&info.id, &info.project),
                }
                if agent_pending {
                    self.follow = Some((info.id.clone(), self.focused));
                }
                let profile =
                    notes.iter().find(|n| n.starts_with("profile ")).cloned().unwrap_or_default();
                self.toast(format!(
                    "{} on {} · {profile}",
                    info.qualified(),
                    info.branch.as_deref().unwrap_or("-")
                ));
                if let Some(scripts) = untrusted {
                    self.overlay = Some(Overlay::Trust {
                        scripts,
                        then: AfterTrust::Setup(info.id),
                        scroll: 0,
                    });
                }
            }
            (Pending::Resolved, Ok(Reply::Resolved { profile, reason, question })) => {
                let label = self.profile_label(&profile);
                let ask = if question.is_some() { " · will ask first" } else { "" };
                self.resolved = Some(format!("{label} — {}{ask}", reason.label()));
                if let Some(Overlay::Picker {
                    palette,
                    purpose: Purpose::Agent(w) | Purpose::Target(w),
                }) = &mut self.overlay
                {
                    palette.title =
                        wizard_title(w, &self.projects, &self.worktrees, self.resolved.as_deref());
                }
            }
            (Pending::TrustDialog(then), Ok(Reply::Scripts { scripts })) => {
                if scripts.text.is_empty() {
                    let file = self.project(&scripts.project).map(|p| p.root.join(".ptyro.toml"));
                    match file {
                        Some(f) => self.toast_offer(
                            "this project has no scripts yet",
                            false,
                            Offer { label: "add some in .ptyro.toml".into(), then: Then::Edit(f) },
                        ),
                        None => self.toast("this project has no scripts yet"),
                    }
                } else if scripts.trusted {
                    self.after_trust(then);
                } else {
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll: 0 });
                }
            }
            (Pending::Trusted(then), Ok(_)) => self.after_trust(then),
            (Pending::Done(_), Ok(Reply::Notified { results })) => self.toast(results.join(" · ")),
            (Pending::Peek(id), Ok(Reply::Screen { text })) => {
                if let Some(Overlay::Peek { session, screen, .. }) = &mut self.overlay
                    && *session == id
                {
                    *screen = text;
                }
            }
            (Pending::Done(_), Ok(Reply::Notes { notes })) => {
                self.toast(notes.join(" · "));
            }
            (Pending::GcKept, Ok(Reply::Notes { notes })) => {
                self.toast(notes.join(" · "));
                self.health_again();
            }
            (Pending::Quit, Ok(_)) => self.quit = Some(AttachEnd::Stopped),
            (Pending::Quit, Err(e)) => {
                self.quitting = false;
                self.toast_err(format!("ptyro didn't stop: {}", e.message));
            }
            (Pending::Explain(id), Ok(Reply::Explain { lines })) => {
                // Newest last: start at the bottom.
                let scroll = lines.len().saturating_sub(self.overlay_body_h(2));
                self.overlay = Some(Overlay::Explain { session: id, lines, scroll });
            }
            (Pending::PreCreate(spec, split), Ok(Reply::Scripts { scripts })) => {
                if scripts.names.iter().any(|n| n == "setup") && !scripts.trusted {
                    self.overlay = Some(Overlay::Trust {
                        scripts,
                        then: AfterTrust::Create(spec, split),
                        scroll: 0,
                    });
                } else {
                    self.create_worktree(*spec, split);
                }
            }
            (Pending::PreCreate(spec, split), Err(_)) => self.create_worktree(*spec, split),
            (Pending::Branches(w), Ok(Reply::Branches { names })) => {
                if names.is_empty() {
                    self.toast("no branch to check out: every one has a worktree");
                } else {
                    let items = names
                        .into_iter()
                        .map(|b| Item {
                            label: b.clone(),
                            detail: "check it out in a new worktree".into(),
                            key: None,
                            target: Target::Path(b.into()),
                        })
                        .collect();
                    self.overlay = Some(Overlay::Picker {
                        palette: Palette::new("On which branch?", items),
                        purpose: Purpose::Branch(*w),
                    });
                }
            }
            (Pending::Removed(_) | Pending::Forget(_), Ok(Reply::Removed { notes })) => {
                self.toast(notes.join(" · "))
            }
            (Pending::Removed(id), Err(e))
                if e.fix.as_ref().is_some_and(|f| f.again == ptyro_core::error::Again::Force) =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "{}\n\ny: remove it anyway ({}) · n: keep it",
                        e.message,
                        ptyro_core::removal::FORCED
                    ),
                    action: Confirmed::RemoveWorktree { id, force: true },
                });
            }
            (Pending::Gc, Ok(Reply::Gc { entries, scratch })) => {
                if entries.is_empty() && scratch.is_empty() {
                    self.toast("nothing stale: every worktree is in use");
                } else {
                    let mut items: Vec<Item> = entries
                        .iter()
                        .map(|e| Item {
                            label: e.worktree.qualified(),
                            detail: e
                                .size_label()
                                .into_iter()
                                .chain(e.reasons.iter().cloned())
                                .collect::<Vec<_>>()
                                .join(" · "),
                            key: None,
                            target: Target::Worktree(e.worktree.id.clone()),
                        })
                        .collect();
                    // Scratch shells' directories left behind (SPEC §23.8): ⏎ deletes, asked.
                    items.extend(scratch.iter().map(|l| Item {
                        label: format!(
                            "scratch {}",
                            l.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
                        ),
                        detail: format!(
                            "{} · {} files · left behind by a scratch shell, changed {} ago · ⏎ deletes it",
                            ptyro_core::model::human_bytes(l.bytes),
                            l.files,
                            crate::ui::ago(l.modified_ms)
                        ),
                        key: None,
                        target: Target::Path(l.path.clone()),
                    }));
                    self.overlay = Some(Overlay::Picker {
                        palette: Palette::new(
                            "Stale worktrees, biggest first   ⏎ remove (asks first; refuses if work would be lost) · C-k keep it (not offered again until it changes) · Esc: not now",
                            items,
                        ),
                        purpose: Purpose::Gc,
                    });
                }
            }
            (Pending::ProjectAdded(then), Ok(Reply::Project { info, notes })) => {
                upsert_by(&mut self.projects, info.clone(), |p| p.id.clone());
                if let Some(then) = then {
                    self.after_add = Some((info.id.clone(), then));
                    self.try_after_add();
                }
                let pinned = notes.iter().any(|n| n.starts_with("pinned to profile"));
                self.toast(format!("added {} {}", info.slug, notes.join(" · ")));
                if pinned && let Some(pin) = &info.pin {
                    self.overlay = Some(Overlay::Confirm {
                        text: format!(
                            "{} matches profile {pin}'s rules and is now pinned to it. Keep the pin? [Y/n]",
                            info.slug
                        ),
                        action: Confirmed::KeepPin(info.id.clone()),
                    });
                }
            }
            (Pending::Moved(_), Ok(Reply::Project { info, notes })) => {
                upsert_by(&mut self.projects, info, |p| p.id.clone());
                self.toast(notes.join(" · "));
            }
            (Pending::FirstRunRepos, Ok(Reply::Paths { paths })) => self.first_run_repos(paths),
            (Pending::Home, Ok(Reply::Paths { paths })) => self.show_home(paths),
            (Pending::Home, Err(_)) => self.show_home(Vec::new()),
            (Pending::HomeView, res) => self.home_got(res),
            (Pending::HomeStart, res) => self.home_started(res),
            (Pending::HomeActivity(session, filter), res) => {
                self.home_activity_got(session, filter, res)
            }
            (Pending::HomeStandup, res) => self.home_standup_got(res),
            (Pending::FleetAsk, res) => self.home_ask_got(res),
            (Pending::SecondOpinion(session), res) => self.home_opinion_got(session, res),
            (Pending::Discovered(then), Ok(Reply::Paths { paths })) => {
                self.open_add_project(paths, then)
            }
            (Pending::PaletteScripts(wt), Ok(Reply::Scripts { scripts })) => {
                let place = self.worktree(&wt).map(WorktreeInfo::qualified).unwrap_or_default();
                if let Some(Overlay::Picker { palette, purpose: Purpose::Palette }) =
                    &mut self.overlay
                {
                    palette.extend(scripts.names.iter().map(|n| Item {
                        label: format!("script {}", n.trim_start_matches("run:")),
                        detail: format!("run it in {place}"),
                        key: None,
                        target: Target::RunScript(wt.clone(), n.clone()),
                    }));
                }
            }
            (Pending::Scripts(wt), Ok(Reply::Scripts { scripts })) => {
                self.open_script_picker(wt, scripts)
            }
            (Pending::Spawned { .. } | Pending::Done(_), Err(e))
                if e.code == ErrorCode::UntrustedProject =>
            {
                self.toast_offer(
                    e.message,
                    true,
                    run_offer("review and trust them", "project.trust"),
                );
            }
            (Pending::Scrollback { pane, session, then }, Ok(Reply::Scrollback { doc })) => {
                if self.panes.get(&pane).is_some_and(|p| p.session == Some(session)) {
                    self.start_copy(pane, &doc, then)
                } else if let Some(p) = self.panes.get_mut(&pane) {
                    // The pane shows another session now.
                    p.loading = false;
                }
            }
            (Pending::DeepScrollback(pane, session), Ok(Reply::Scrollback { doc })) => {
                if let Some(c) = self
                    .panes
                    .get_mut(&pane)
                    .filter(|p| p.session == Some(session))
                    .and_then(|p| p.copy.as_mut())
                {
                    c.extend(&doc);
                    self.dirty = true;
                }
            }
            (Pending::Scrollback { pane, .. }, Err(e)) => {
                if let Some(p) = self.panes.get_mut(&pane) {
                    p.loading = false;
                }
                self.toast_err(e.message);
            }
            (Pending::PanelPin(id), res) => {
                let res = match res {
                    Ok(Reply::Project { info, .. }) => {
                        let pin = info.pin.clone();
                        upsert_by(&mut self.projects, info, |p| p.id.clone());
                        Ok(pin)
                    }
                    Ok(_) => Err("unexpected reply".to_owned()),
                    Err(e) => Err(e.message),
                };
                if let Some(Overlay::Settings(p)) = self.overlay.as_mut() {
                    p.pinned(&id, res);
                } else if let Err(e) = res {
                    self.toast_err(e);
                }
            }
            (Pending::WorkspaceRenamed(name), Ok(_)) => {
                self.workspace = name.clone();
                self.toast(format!("workspace {name}"));
            }
            (Pending::WorkspaceMade(name), Ok(reply)) => {
                // Known now, not when its event arrives: the sidebar shows it at once (UX3.3).
                if let Reply::Workspace { info } = reply {
                    upsert_by(&mut self.workspaces, info, |w| w.id.clone());
                }
                self.toast(format!("workspace {name} created"));
                self.switch_workspace(name);
            }
            // A retried refusal's reply says what it did (SPEC §6.6): its notes, not the label.
            (Pending::Done(_), Ok(Reply::Removed { notes })) if !notes.is_empty() => {
                self.toast(notes.join(" · "))
            }
            (Pending::Done(msg), Ok(_)) => {
                if !msg.is_empty() {
                    self.toast(msg);
                }
            }
            (Pending::Saved, Ok(_)) => {}
            (Pending::Again(wt), Ok(Reply::LastLaunch { launch })) => {
                if self.again_for.as_ref() == Some(&wt) {
                    self.again = launch.map(|l| (wt, l));
                    self.dirty = true;
                }
            }
            // Only a label: a worktree still being made says so elsewhere.
            (Pending::Again(_), Err(_)) => {}
            // A refusal's way through (SPEC §6.6), else what its words suggest.
            (_, Err(e)) => match (self.retry.take(), &e.fix) {
                (Some(req), Some(fix)) => {
                    let label = fix.label.to_lowercase();
                    let offer = Offer { label: label.clone(), then: Then::Send(req, label) };
                    self.toast_offer(e.message, true, offer)
                }
                _ => match offer_for(&e.message) {
                    Some(offer) => self.toast_offer(e.message, true, offer),
                    None => self.toast_err(e.message),
                },
            },
            _ => {}
        }
    }
}
