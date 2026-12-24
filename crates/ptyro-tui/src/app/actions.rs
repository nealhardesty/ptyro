//! What each action does (`keymap::ACTIONS`).

use super::*;

impl App {
    // ── actions ─────────────────────────────────────────────────────────────

    pub fn run(&mut self, cmd: &Command) {
        let before = self.quick_stance();
        self.run_command(cmd);
        self.tuck_away(before);
    }

    fn run_command(&mut self, cmd: &Command) {
        self.dirty = true;
        let focused = self.focused_session();
        match cmd.action {
            "help" => self.overlay = Some(Overlay::Help { filter: String::new(), scroll: 0 }),
            "palette" => self.open_palette(),
            "app.detach" => self.quit = Some(AttachEnd::Detached),
            "app.quit" => self.confirm_quit(),
            "session.new" => self.open_task(None),
            "session.again" => self.quick_new(),
            "attention.next" => self.next_attention(),
            "peek" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    self.attention_order(false).first().copied().or(focused)
                };
                match target {
                    Some(id) => self.open_peek(id),
                    None => self.toast("nothing to peek at"),
                }
            }
            "session.tab" | "session.pane" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast("no session here");
                    return;
                };
                let place = if cmd.action == "session.pane" {
                    crate::tab::Place::Pane
                } else {
                    crate::tab::Place::Tab
                };
                match crate::tab::open(place, &id.full(), self.connect.remote.as_deref()) {
                    Ok(said) => self.toast(said),
                    Err(e) => self.toast_err(e),
                }
            }
            "session.resume" | "session.hibernate" | "session.explain" | "session.mute"
            | "session.private" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast_offer(
                        "no session here",
                        false,
                        run_offer("start one", "session.new"),
                    );
                    return;
                };
                let addr = id.full();
                match cmd.action {
                    "session.resume" => {
                        self.request(Pending::Done("resumed".into()), Request::Resume { addr })
                    }
                    "session.hibernate" => self
                        .request(Pending::Done("hibernated".into()), Request::Hibernate { addr }),
                    "session.mute" => self.request(
                        Pending::Done("notifications muted for 1h".into()),
                        Request::Mute { target: addr, minutes: Some(60), unmute: false },
                    ),
                    // The daemon asks first, in its words (`kb forget --session`, §25.7a).
                    "session.private" => {
                        let req = Request::KbForget {
                            addrs: Vec::new(),
                            query: None,
                            confirmed: false,
                            session: Some(addr),
                        };
                        let done = Pending::Done("private: nothing of it is kept".into());
                        self.request(Pending::Confirm(Box::new(req.clone()), Box::new(done)), req);
                    }
                    _ => self.request(Pending::Explain(id), Request::StatusExplain { addr }),
                }
            }
            "notify.test" => self.request(Pending::Done(String::new()), Request::NotifyTest),
            "session.command" => {
                let (project, worktree) = self.context();
                self.prompt_command(Wizard { project, worktree, ..Wizard::default() });
            }
            "worktree.new" => {
                let (project, _) = self.context();
                match project {
                    // Every option on one form, a free name already in it (SPEC §11.5a).
                    Some(project) => {
                        let name = Some(self.free_worktree_name(&project, None));
                        self.open_session_form(Wizard {
                            project: Some(project),
                            name,
                            ..Wizard::default()
                        });
                    }
                    None => self.pick_project(Some(AfterAdd::Run("worktree.new"))),
                }
            }
            "workspace.switch" => self.open_workspaces(),
            "worktree.open" => match self.context().1 {
                Some(wt) => self.open_editors(wt),
                None => self.pick_project(Some(AfterAdd::Run("worktree.open"))),
            },
            "script.run" => match self.context().1 {
                Some(wt) => self.run_script(wt, None),
                None => self.pick_project(Some(AfterAdd::Run("script.run"))),
            },
            "script.pick" => match self.context().1 {
                Some(wt) => {
                    let addr =
                        self.worktree(&wt).map_or_else(|| wt.clone(), WorktreeInfo::qualified);
                    let project = self.worktree(&wt).map(|w| w.project.clone()).unwrap_or_default();
                    self.request(
                        Pending::Scripts(wt),
                        Request::ProjectScripts { addr: project, worktree: Some(addr) },
                    );
                }
                None => self.pick_project(Some(AfterAdd::Run("script.pick"))),
            },
            "project.add" => self.pick_project(None),
            "project.clone" => self.clone_repo(String::new()),
            "project.trust" => match self.context().0 {
                Some(p) => self.request(
                    Pending::TrustDialog(AfterTrust::Nothing),
                    Request::ProjectScripts { addr: p, worktree: None },
                ),
                None => self.pick_project(Some(AfterAdd::Run("project.trust"))),
            },
            "worktree.gc" => self.request(Pending::Gc, Request::Gc),
            "shell.new" => self.new_shell(),
            // SHELLS (SPEC §23.6).
            "shells.go" => match cmd.number() {
                Some(n) if n > 0 => self.shells_go(n as u32),
                _ => self.shells_menu(),
            },
            "shells.new" => self.shells_new(None, false),
            "shells.menu" => self.shells_menu(),
            a if a.starts_with("shells.") => self.shells_action(a),
            a if a.starts_with("machine.") => self.machine_action(a),
            "shell.here" | "shell.drawer" | "shell.pane" => {
                // A quick terminal row is that one; anything else is where you are.
                let want = match (self.focus, self.selected_row()) {
                    (Focus::Sidebar, Some(Row::Quick(id))) => Some(id),
                    _ => None,
                };
                // It belongs to a worktree (UX3.4): with none here, pick a project, then go on.
                if want.is_none() && self.context().1.is_none() {
                    self.pick_project(Some(AfterAdd::Run(cmd.action)));
                    return;
                }
                if cmd.action == "shell.here" {
                    self.toggle_quick(want, None, None);
                    return;
                }
                let style = if cmd.action == "shell.pane" {
                    ptyro_core::config::ShellStyle::Pane
                } else {
                    ptyro_core::config::ShellStyle::Drawer
                };
                self.toggle_quick_as(style, want, None, None);
            }
            "worktree.remove" => match self.context().1.and_then(|w| self.worktree(&w).cloned()) {
                Some(w) if w.is_root => self.toast("that's the main checkout; it can't be removed"),
                Some(w) => self.confirm_remove(&w),
                None => self.toast("not in a worktree"),
            },
            "session.next" => self.cycle(1),
            "session.prev" => self.cycle(-1),
            "session.focus" => {
                let n = cmd.number().unwrap_or(1);
                match self.numbered().get(n.saturating_sub(1)) {
                    Some(id) => self.pick(*id),
                    None => self.toast(format!("no session {n}")),
                }
            }
            "session.find" => self.open_finder("Show session", Purpose::Show, false),
            // Back and forth: from the Library or Home to the session under it, and back; else
            // the previous session here.
            "session.last" => {
                if self.over.is_some() && !self.full_view() {
                    self.set_over_aside();
                    self.focus = Focus::Pane;
                } else if !self.bring_over_back() && !self.go_back() {
                    self.toast("no previous session in this pane");
                }
            }
            "session.stop"
            | "session.kill"
            | "session.remove"
            | "session.restart"
            | "session.rename"
            | "session.take_control" => {
                // An offer names its session: it acts on that one, wherever the selection went.
                if let Some(id) = cmd.arg.as_deref().and_then(|a| a.parse().ok()) {
                    return self.session_action(cmd.action, id);
                }
                // With the Library or Home over the panes, they never mean the hidden session.
                if self.focus == Focus::Pane && self.over.is_some() {
                    let back = self.keymap.key_for("session.last").unwrap_or_default();
                    let what = match self.over {
                        Some(crate::over::Over::Library(_)) => "Library",
                        _ => "Home screen",
                    };
                    return self.toast(format!(
                        "that's a session's: the {what} covers it ({back} shows the session)"
                    ));
                }
                let target = if self.focus == Focus::Sidebar {
                    match self.selected_row() {
                        Some(Row::Session(id) | Row::Quick(id)) => Some(id),
                        Some(Row::Worktree(w)) if cmd.action == "session.stop" => {
                            if let Some(w) = self.worktree(&w).cloned().filter(|w| !w.is_root) {
                                self.confirm_remove(&w);
                            }
                            return;
                        }
                        _ => None,
                    }
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast_offer(
                        "no session here",
                        false,
                        run_offer("start one", "session.new"),
                    );
                    return;
                };
                self.session_action(cmd.action, id);
            }
            "prefix.send" => {
                let key = self.prefix_key.unwrap_or(self.keymap.prefix);
                self.forward(InputEvent::Key { key });
            }
            "focus.toggle" if self.sidebar_zoom => {
                self.sidebar_zoom = false;
                self.focus = Focus::Pane;
            }
            "focus.toggle" => {
                self.focus = match self.focus {
                    Focus::Pane if self.sidebar_area().is_some() => {
                        let rows = self.rows();
                        if let Some(i) =
                            focused.and_then(|id| rows.iter().position(|r| *r == Row::Session(id)))
                        {
                            self.set_sel(&rows, i);
                        }
                        Focus::Sidebar
                    }
                    Focus::Pane => {
                        if !self.sidebar {
                            self.toast_offer(
                                "the sidebar is hidden",
                                false,
                                run_offer("show it", "sidebar.toggle"),
                            );
                        } else if self.zoom {
                            self.toast("the sidebar is hidden while a pane is zoomed");
                        } else {
                            self.toast("the terminal is too narrow for the sidebar");
                        }
                        Focus::Pane
                    }
                    Focus::Sidebar => Focus::Pane,
                };
            }
            "row.menu"
                if matches!(self.over, Some(crate::over::Over::Library(_)))
                    && self.focus == Focus::Pane =>
            {
                self.library_menu()
            }
            "row.menu" => self.open_row_menu(),
            "home" => self.toggle_home(),
            "home.add" => self.open_home(),
            "home.restore" => {
                self.request(
                    Pending::HomeView,
                    Request::Home { trail: None, dismiss: None, restore: true, here: true },
                );
                self.toast("everything put away on home is back");
            }
            "home.layout" => self.home_toggle_layout(),
            "home.refresh_brief" => self.home_refresh_brief(),
            "home.standup" => self.home_toggle_standup(),
            "home.ask" => self.home_open_ask(),
            "home.opinion" => self.home_second_opinion(),
            "app.about" => self.open_about(),
            a if a.starts_with("kb.") => self.library_action(a),
            "health" => self.open_health(),
            "daemon.logs" => self.run_cli(&["daemon".into(), "logs".into(), "-f".into()]),
            "daemon.status" => self.run_cli(&["daemon".into(), "status".into()]),
            // Asked, as the web asks, in the same words (`removal::DAEMON_RESTART`).
            "daemon.restart" => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Restart the daemon? {} [y/N]",
                        ptyro_core::removal::DAEMON_RESTART
                    ),
                    action: Confirmed::RestartDaemon,
                });
            }
            "daemon.upgrade" => self.run_cli(&["daemon".into(), "upgrade".into()]),
            "daemon.service" => self.run_cli(&["daemon".into(), "install-service".into()]),
            "daemon.unservice" => self.run_cli(&["daemon".into(), "uninstall-service".into()]),
            "doctor" => self.run_cli(&["doctor".into()]),
            "first.run" => self.open_first_run(),
            // With names: those ticked (a message's offer, BOOT9).
            "app.setup" => self.open_setup(
                cmd.arg.as_deref().map(|a| a.split_whitespace().map(str::to_owned).collect()),
            ),
            "app.update" => self.update_agents(
                cmd.arg.as_deref().unwrap_or("").split_whitespace().map(str::to_owned).collect(),
            ),
            "toast.act" => match self.toast.take().and_then(|t| t.offer) {
                Some(Offer { then: Then::Run(cmd), .. }) => self.run(&cmd),
                Some(Offer { then: Then::Send(req, done), .. }) => {
                    // A refusal's "Stop and remove" asks as Stop and remove does (SPEC §7.3).
                    let stop_remove = match &*req {
                        Request::Remove { addr, stop: true } => {
                            self.sessions.iter().find(|s| s.id.full() == *addr).map(|s| s.id)
                        }
                        _ => None,
                    };
                    match stop_remove {
                        Some(id) => self.ask_end(Confirmed::StopRemove(id)),
                        None => self.request(Pending::Done(done), *req),
                    }
                }
                Some(Offer { then: Then::Edit(path), .. }) => self.edit_file(path, None),
                Some(Offer { then: Then::Set { key, value, done }, .. }) => {
                    self.set_config(&key, &value, &done)
                }
                None => self.toast("nothing to undo or fix right now"),
            },
            "sidebar.wider" => self.set_sidebar_width(self.sidebar_width + 1),
            "sidebar.narrower" => self.set_sidebar_width(self.sidebar_width.saturating_sub(1)),
            "sidebar.zoom" => {
                self.sidebar_zoom = !self.sidebar_zoom;
                if self.sidebar_zoom {
                    let rows = self.rows();
                    if let Some(i) = self
                        .focused_session()
                        .and_then(|id| rows.iter().position(|r| *r == Row::Session(id)))
                    {
                        self.set_sel(&rows, i);
                    }
                    self.focus = Focus::Sidebar;
                } else {
                    self.focus = Focus::Pane;
                }
            }
            "sidebar.fold_all" => self.fold_all(),
            "sidebar.filter" => self.set_show(self.show.next()),
            "sidebar.show_all" => self.set_show(Show::All),
            "sidebar.show_running" => self.set_show(Show::Running),
            "sidebar.show_active" => self.set_show(Show::Active),
            "sidebar.tab_next" => self.cycle_tab(1),
            "sidebar.tab_prev" => self.cycle_tab(-1),
            "sidebar.tab_all" if !ptyro_core::scope::drawn(&self.tabs()) => self.toast(NO_TABS),
            "sidebar.tab_all" => self.set_scope(None),
            "sidebar.toggle" => {
                self.sidebar = !self.sidebar;
                if !self.sidebar {
                    self.focus = Focus::Pane;
                }
                self.view_changed();
            }
            "pane.split_right" => self.open_split_picker(Dir::Right),
            "pane.split_down" => self.open_split_picker(Dir::Down),
            "pane.close" => {
                if self.close_pane(self.focused) {
                    self.view_changed();
                } else {
                    self.toast("this is the only pane");
                }
            }
            "pane.zoom" => {
                if self.layout.panes().len() > 1 || self.zoom {
                    self.zoom = !self.zoom;
                    self.view_changed();
                } else {
                    self.toast("nothing to zoom: only one pane");
                }
            }
            "pane.next" | "pane.prev" => {
                let panes = self.layout.panes();
                if let Some(i) = panes.iter().position(|p| *p == self.focused) {
                    let n = panes.len();
                    let j = if cmd.action == "pane.next" { (i + 1) % n } else { (i + n - 1) % n };
                    self.focus_pane(panes[j]);
                }
            }
            "pane.left" | "pane.right" | "pane.up" | "pane.down" => {
                let toward = match cmd.action {
                    "pane.left" => Toward::Left,
                    "pane.right" => Toward::Right,
                    "pane.up" => Toward::Up,
                    _ => Toward::Down,
                };
                if let Some(p) = self.layout.neighbor(self.main_area(), self.focused, toward) {
                    self.focus_pane(p);
                }
            }
            "pane.wider" | "pane.narrower" | "pane.taller" | "pane.shorter" => {
                let (dir, delta) = match cmd.action {
                    "pane.wider" => (Dir::Right, 4),
                    "pane.narrower" => (Dir::Right, -4),
                    "pane.taller" => (Dir::Down, 2),
                    _ => (Dir::Down, -2),
                };
                if self.layout.resize(self.main_area(), self.focused, dir, delta) {
                    self.view_changed();
                } else {
                    self.toast("no split in that direction");
                }
            }
            "copy.enter" => self.enter_copy(CopyStart::Keys { page_up: false }),
            "copy.page_up" => self.enter_copy(CopyStart::Keys { page_up: true }),
            "paste.buffer" => match self.buffer.clone() {
                Some(text) => {
                    self.forward(InputEvent::Paste { text });
                    if let Some(note) = self.newer_on_clipboard() {
                        self.toast(note);
                    }
                }
                None if self.program_copy.is_some() && self.clipboard_may_work() => {
                    let name = self.program_copy.as_ref().map_or("", |(n, _)| n.as_str());
                    self.toast(format!(
                        "nothing of yours to paste: {name}'s copy went to your clipboard; paste it \
                         with your terminal's paste ({PASTE_KEYS})"
                    ));
                }
                None => self.toast_offer(
                    "nothing yanked yet",
                    false,
                    Offer {
                        label: "copy something".into(),
                        then: Then::Run(Command { action: "copy.enter", arg: None }),
                    },
                ),
            },
            "view.redraw" => {
                for id in self.subscribed.drain().collect::<Vec<_>>() {
                    self.send(ClientMsg::Unsubscribe { session: id });
                    self.sizes.remove(&id);
                }
                self.sync();
            }
            "config.panel" => self.open_settings(cmd.arg.as_deref()),
            "config.edit" => {
                let argv = vec![self.daemon_ptyro(), "config".into(), "edit".into()];
                self.spawn_tool(argv, None, true);
                if self.connect.remote.is_some() {
                    self.toast(self.daemon_file_note());
                }
            }
            "nav.down" | "nav.up" | "nav.top" | "nav.bottom" => {
                let rows = self.rows();
                let (n, cur) = (rows.len(), self.sel_index(&rows));
                if n > 0 {
                    let to = match cmd.action {
                        "nav.down" => (cur + 1).min(n - 1),
                        "nav.up" => cur.saturating_sub(1),
                        "nav.top" => 0,
                        _ => n - 1,
                    };
                    self.nav_move(to);
                }
            }
            "nav.select" => match self.selected_row() {
                Some(Row::Session(id)) => {
                    match self.marked.iter().position(|m| *m == id) {
                        Some(i) => {
                            self.marked.remove(i);
                        }
                        None => self.marked.push(id),
                    }
                    if !self.marked.is_empty() {
                        let key = self.keymap.key_for("broadcast").unwrap_or_else(|| "b".into());
                        self.toast(format!(
                            "{} marked: b (or {key}) broadcasts to them",
                            self.marked.len()
                        ));
                    }
                }
                _ => self.run(&Command { action: "nav.open", arg: None }),
            },
            "broadcast" => {
                self.marked
                    .retain(|id| self.sessions.iter().any(|s| s.id == *id && s.state.is_live()));
                if self.marked.is_empty() {
                    self.toast_offer(
                        "mark sessions with Space in the sidebar first",
                        false,
                        run_offer("go to the sidebar", "focus.toggle"),
                    );
                    return;
                }
                let names: Vec<String> = self
                    .marked
                    .iter()
                    .filter_map(|id| self.session(*id).map(|s| s.name.clone()))
                    .collect();
                self.overlay = Some(Overlay::Prompt {
                    title: format!("Broadcast to {}", names.join(", ")),
                    text: String::new(),
                    kind: PromptKind::Broadcast(self.marked.clone()),
                });
            }
            "nav.open" | "nav.collapse" | "nav.expand" => match self.selected_row() {
                Some(Row::Session(id)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.pick(id)
                }
                Some(Row::Quick(id)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.toggle_quick(Some(id), None, None);
                }
                Some(Row::ShellNew(_)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.shells_new(None, false);
                }
                // A workspace, project, worktree or SHELLS heading: ⏎ (and Space) fold it, h/l
                // close and open it.
                Some(r) if r.fold_key().is_some() => {
                    let key = r.fold_key().unwrap_or_default();
                    let collapse = match cmd.action {
                        "nav.collapse" => true,
                        "nav.expand" => false,
                        _ => !self.collapsed.contains(&key),
                    };
                    self.fold_by_hand(key, collapse);
                }
                _ => {}
            },
            other if crate::cli_actions::template(other).is_some() => self.start_cli(other),
            other => self.native_extra(other),
        }
    }

    /// The sidebar's width, kept within 12–80 and leaving the panes at least 21 columns, saved
    /// with the workspace's view (UX1.7, UX1.8).
    /// What the sidebar lists (the strip under its title), saved with the view. The sidebar is
    /// shown, so the change is seen; its selection stays on its row when that still shows.
    pub(crate) fn set_show(&mut self, show: Show) {
        self.show = show;
        self.sidebar = true;
        let n = self.sessions.iter().filter(|s| show.keeps(s)).count();
        self.toast(format!("sidebar: {} ({n})", show.label()));
        self.view_changed();
    }

    /// The tabs over the sidebar, after `all` (SPEC §11.2k): each machine and profile in use.
    pub fn tabs(&self) -> Vec<Tab> {
        if let Some(tabs) = self.tabs_frame.borrow().as_ref() {
            return tabs.clone();
        }
        let here = self.machine.as_deref().unwrap_or("this machine");
        ptyro_core::scope::tabs(&self.workspaces, &self.sessions, here)
    }

    /// The tab in effect: the one picked while it is a tab and the strip is drawn, else `None`
    /// (`all`). The pick itself stays, so a linked machine's tab comes back with its mirror.
    pub(crate) fn scope_shown(&self) -> Option<&Scope> {
        let picked = self.scope.as_ref()?;
        ptyro_core::scope::resolve(Some(picked), &self.tabs()).is_some().then_some(picked)
    }

    /// Pick a tab (`None`: `all`), saved with the view. The sidebar is shown, so the change is
    /// seen, as with the filter. A reveal still waiting for its row no longer switches tab.
    pub(crate) fn set_scope(&mut self, scope: Option<Scope>) {
        let label = scope_label(&self.tabs(), scope.as_ref());
        self.scope = scope;
        self.sidebar = true;
        if let Some(r) = &mut self.revealing {
            r.2 = false;
        }
        self.toast(format!("sidebar: {label}"));
        self.scope_changed();
    }

    /// After the tab changed: the sidebar's selection on a row the tab shows, so the workspace
    /// you're in is one of its; then the view is saved.
    fn scope_changed(&mut self) {
        if self.focus == Focus::Sidebar {
            let rows = self.rows();
            let i = self.sel_index(&rows);
            self.set_sel(&rows, i);
        }
        self.view_changed();
    }

    /// The next or previous tab from the one in effect, `all` among them, round.
    fn cycle_tab(&mut self, step: isize) {
        let tabs = self.tabs();
        if !ptyro_core::scope::drawn(&tabs) {
            self.toast(NO_TABS);
            return;
        }
        let shown = self.scope_shown().cloned();
        let every: Vec<Option<Scope>> =
            std::iter::once(None).chain(tabs.into_iter().map(|t| Some(t.scope))).collect();
        let cur = every.iter().position(|s| *s == shown).unwrap_or(0);
        let next = (cur as isize + step).rem_euclid(every.len() as isize) as usize;
        self.set_scope(every[next].clone());
    }

    /// The wheel over the strip: a tab per turn, not one per event of a trackpad's flick.
    pub(super) fn wheel_tab(&mut self, step: isize) {
        if self.tab_wheel_at.is_some_and(|t| t.elapsed() < TAB_WHEEL_GAP) {
            return;
        }
        self.tab_wheel_at = Some(Instant::now());
        self.cycle_tab(step);
    }

    /// Going to something outside the tab (SPEC §11.2k): the tab `to` when it is one, else
    /// `all`, said in a short message. Nothing changes under `all`, or when `to` is the tab.
    pub(crate) fn follow_tab(&mut self, to: Option<Scope>) {
        let shown = self.scope_shown().cloned();
        if shown.is_none() || shown == to {
            return;
        }
        let tabs = self.tabs();
        self.scope = ptyro_core::scope::resolve(to.as_ref(), &tabs);
        self.toast(format!("showing {}", scope_label(&tabs, self.scope.as_ref())));
        self.scope_changed();
    }

    /// A session going on screen that the tab doesn't list: its own tab. A quick terminal goes
    /// with its worktree, so it moves nothing; nor does one the filter hides anyway.
    pub(crate) fn follow_tab_to_session(&mut self, id: SessionId) {
        let shown = self.scope_shown();
        let to = self
            .session(id)
            .filter(|s| !s.quick && self.show.keeps(s))
            .filter(|s| shown.is_some_and(|t| !t.keeps_session(s)))
            .map(Scope::of);
        if let Some(to) = to {
            self.follow_tab(Some(to));
        }
    }

    /// The sidebar's rows with `row` among them: under a tab that doesn't list it, the tab of
    /// the workspace it is in (where it shows whole), else `all`. When the filter hides it
    /// anyway, the tab stays.
    pub(crate) fn rows_with(&mut self, row: &Row) -> Vec<Row> {
        let rows = self.rows();
        if self.scope_shown().is_none() || rows.contains(row) {
            return rows;
        }
        let project = match row {
            Row::Project(p) => Some(p.clone()),
            Row::Worktree(w) => self.worktree(w).map(|w| w.project.clone()),
            _ => None,
        };
        let own = self
            .workspaces
            .iter()
            .find(|w| match (row, &project) {
                (Row::Workspace(name), _) => w.name == *name,
                (_, Some(p)) => w.projects.contains(p),
                _ => false,
            })
            .map(Scope::of_workspace);
        let lists =
            |scope: Option<&Scope>| tree::Inputs { scope, ..self.tree() }.rows().contains(row);
        let to = match own {
            Some(own) if lists(Some(&own)) => Some(own),
            _ if lists(None) => None,
            _ => return rows,
        };
        self.follow_tab(to);
        self.rows()
    }

    /// A click on the tab strip at column `col` of a sidebar `width` wide: the tab there, or
    /// the next one out of sight on a `‹` / `›`.
    pub(crate) fn tab_click(&mut self, col: u16, width: u16) {
        let Some(strip) = crate::ui::tab_strip(self, width) else { return };
        if strip.left == Some(col) {
            self.cycle_tab(-1);
        } else if strip.right == Some(col) {
            self.cycle_tab(1);
        } else if let Some(c) = strip.chips.into_iter().find(|c| (c.from..c.to).contains(&col)) {
            self.set_scope(c.scope);
        }
    }

    /// Fold or open one row the user picked. A change of their own makes the layout `Z` saved
    /// stale, so the next `Z` saves this one instead (opening a workspace to show a session
    /// doesn't: that is ptyro's, not theirs).
    pub(super) fn fold_by_hand(&mut self, key: String, collapse: bool) {
        self.folded_before = None;
        if collapse {
            self.collapsed.insert(key);
        } else {
            self.collapsed.remove(&key);
        }
    }

    /// `Z` in the sidebar (`sidebar.fold_all`): fold every row that folds, so the sidebar is one
    /// line a workspace. Once every row on screen is folded, it puts back what was open before the
    /// first fold (with nothing saved, it opens the rows on screen); what arrived meanwhile under a
    /// folded row doesn't count, and opens with the rest. The selection moves to the row it folded
    /// into.
    pub(super) fn fold_all(&mut self) {
        let before = self.rows();
        let shown: Vec<String> = before.iter().filter_map(Row::fold_key).collect();
        if shown.is_empty() {
            self.toast("nothing in the sidebar to fold");
            return;
        }
        let at = self.sel_index(&before);
        if shown.iter().all(|k| self.collapsed.contains(k)) {
            match self.folded_before.take() {
                Some(was) => {
                    self.collapsed = was;
                    self.toast("sidebar unfolded as it was");
                }
                // Folded by hand: open what shows, and keep the folds under it.
                None => {
                    for k in &shown {
                        self.collapsed.remove(k);
                    }
                    self.toast("sidebar unfolded");
                }
            }
        } else {
            // Folding again before it was unfolded (going to a session opened its workspace):
            // what was open before the first fold is still what comes back.
            if self.folded_before.is_none() {
                self.folded_before = Some(self.collapsed.clone());
            }
            self.collapsed.extend(self.tree().fold_keys());
            let again = self.keymap.key_in(Table::Nav, "sidebar.fold_all");
            self.toast(match again {
                Some(k) => format!("sidebar folded ({k} again unfolds it)"),
                None => "sidebar folded".to_owned(),
            });
        }
        // The row it was on, else the nearest one above it still shown: what it folded into.
        let rows = self.rows();
        let i = before
            .get(..=at.min(before.len().saturating_sub(1)))
            .unwrap_or_default()
            .iter()
            .rev()
            .find_map(|r| rows.iter().position(|x| x == r))
            .unwrap_or(0);
        self.set_sel(&rows, i);
    }

    pub(super) fn set_sidebar_width(&mut self, width: u16) {
        let max = SIDEBAR_MAX.min(self.area.width.saturating_sub(22)).max(12);
        let w = width.clamp(12, max);
        if w != self.sidebar_width {
            self.sidebar_width = w;
            self.view_changed();
        }
    }

    pub(super) fn focus_pane(&mut self, p: PaneId) {
        self.focused = p;
        self.focus = Focus::Pane;
        self.view_changed();
    }

    /// Stop, kill, or stop and remove a running session: `ui.confirm_kill` asks first, in the
    /// web's words (`removal::STOP`, `KILL`, `STOP_REMOVE`; SPEC §7.3).
    fn ask_end(&mut self, end: Confirmed) {
        let (verb, what, id) = match &end {
            Confirmed::Stop(id) => ("Stop", ptyro_core::removal::STOP, *id),
            Confirmed::Kill(id) => ("Kill", ptyro_core::removal::KILL, *id),
            Confirmed::StopRemove(id) => ("Stop and remove", ptyro_core::removal::STOP_REMOVE, *id),
            _ => return self.confirmed(end),
        };
        if !self.config.ui.confirm_kill {
            return self.confirmed(end);
        }
        let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
        self.overlay =
            Some(Overlay::Confirm { text: format!("{verb} {name}? {what} [y/N]"), action: end });
    }

    pub(super) fn session_action(&mut self, action: &str, id: SessionId) {
        let Some(info) = self.session(id).cloned() else { return };
        let addr = id.full();
        match action {
            // `x` takes the row away: on an ended session it removes it (owner, 2026-11-10), a
            // dormant one asking first, as remove does.
            "session.stop" if !info.state.is_live() => self.session_action("session.remove", id),
            // Kill never forgets: an ended session isn't running, and remove is offered.
            "session.kill" if !info.state.is_live() => self.toast_offer(
                format!("{} isn't running", info.name),
                false,
                session_offer("remove it", "session.remove", id),
            ),
            // A dormant agent can still be resumed: forgetting it asks, as the CLI's rm does.
            "session.remove" if info.state == ProcessState::Dormant => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Remove the dormant session {}? {} [y/N]",
                        info.name,
                        ptyro_core::removal::DORMANT
                    ),
                    action: Confirmed::Remove(id),
                });
            }
            "session.remove" if !info.state.is_live() => self.confirmed(Confirmed::Remove(id)),
            "session.stop" => self.ask_end(Confirmed::Stop(id)),
            "session.kill" => self.ask_end(Confirmed::Kill(id)),
            "session.remove" => self.ask_end(Confirmed::StopRemove(id)),
            "session.restart" if info.state.is_live() => self.toast_offer(
                format!("{} is still running", info.name),
                false,
                session_offer("stop it", "session.stop", id),
            ),
            "session.restart" => self.request(
                Pending::Done(format!("restarted {}", info.name)),
                Request::Restart { addr },
            ),
            "session.rename" => {
                self.overlay = Some(Overlay::Prompt {
                    title: format!(
                        "Rename {}: its name, the address (C-t: its title, what people read)",
                        info.name
                    ),
                    text: bare(info.machine.as_deref(), &info.name).to_owned(),
                    kind: PromptKind::Rename(id),
                });
            }
            "session.take_control" => {
                if let Some(size) = self.sizes.get(&id).copied() {
                    self.send(ClientMsg::Resize { session: id, size });
                    // Input makes us the controller even when another client resized last.
                    self.send(ClientMsg::Input {
                        session: id,
                        event: InputEvent::Raw { bytes: Vec::new() },
                    });
                }
            }
            _ => {}
        }
    }

    /// A worktree's title prompt, filled with its title.
    pub(super) fn open_retitle_worktree(&mut self, id: &str) {
        let Some(w) = self.worktree(id).cloned() else { return };
        self.overlay = Some(Overlay::Prompt {
            title: format!("Title of {}: what people read (empty clears it)", w.qualified()),
            text: w.title.clone().unwrap_or_default(),
            kind: PromptKind::RetitleWorktree(w.id.clone()),
        });
    }

    /// The title prompt (UX1.24), filled with the current title.
    pub(super) fn open_retitle(&mut self, id: SessionId) {
        let Some(info) = self.session(id) else { return };
        let current = info.title.clone().filter(|t| info.window_title.as_ref() != Some(t));
        self.overlay = Some(Overlay::Prompt {
            title: format!("Title of {}: what people read (empty clears it)", info.name),
            text: current.unwrap_or_default(),
            kind: PromptKind::Retitle(id),
        });
    }

    pub(crate) fn client_env() -> BTreeMap<String, String> {
        ptyro_core::os::CLIENT_ENV
            .iter()
            .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
            .collect()
    }

    /// "Here": the focused session's directory, else the TUI's own.
    pub(crate) fn here(&self) -> std::path::PathBuf {
        self.focused_session()
            .and_then(|id| self.session(id))
            .and_then(|s| s.live_cwd.clone().or_else(|| Some(s.cwd.clone())))
            .filter(|p| p.is_dir())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| "/".into())
    }

    /// A spawn in the focused session's directory (or the current one).
    pub(crate) fn spawn(&mut self, argv: Vec<String>, split: Option<Dir>, name: Option<String>) {
        let spec = SpawnSpec { argv, cwd: self.here(), name, ..SpawnSpec::default() };
        self.spawn_spec(spec, split);
    }

    /// Send a spawn with this client's environment, size and workspace filled in.
    pub(crate) fn spawn_spec(&mut self, spec: SpawnSpec, split: Option<Dir>) {
        self.spawn_spec_as(spec, split, false);
    }

    /// `spawn_spec`; `back`: a tool whose screen goes back to what it replaced when it exits.
    pub(crate) fn spawn_spec_as(&mut self, mut spec: SpawnSpec, split: Option<Dir>, back: bool) {
        spec.env = Self::client_env();
        spec.size = spec
            .size
            .or_else(|| self.focused_session().and_then(|id| self.sizes.get(&id).copied()));
        spec.workspace = self.workspace_for(spec.worktree.as_deref(), None, spec.workspace);
        if spec.cwd.as_os_str().is_empty() {
            spec.cwd = std::env::current_dir().unwrap_or_else(|_| "/".into());
        }
        let req = Request::Spawn { spec: spec.clone() };
        self.request(Pending::Spawned { split, spec: Box::new(spec), back }, req);
    }

    /// The workspace a spawn or a new worktree is made in. A worktree (or project) shown in a
    /// workspace goes there, whichever machine that is: the selected row may be in another
    /// workspace, and a request naming a workspace on one machine and a worktree of another
    /// can't be served by either. Else `given`, else the current workspace.
    pub(super) fn workspace_for(
        &self,
        worktree: Option<&str>,
        project: Option<&str>,
        given: Option<String>,
    ) -> Option<String> {
        let project = project.map(str::to_owned).or_else(|| {
            let id = worktree?;
            self.worktrees.iter().find(|w| w.id == id).map(|w| w.project.clone())
        });
        let owner = project.and_then(|p| {
            let tree = self.tree();
            let order = tree.order();
            // The current workspace first, when it lists the project too.
            order
                .iter()
                .find(|w| w.name == self.workspace && w.projects.contains(&p))
                .or_else(|| order.iter().find(|w| w.projects.contains(&p)))
                .map(|w| w.name.clone())
        });
        owner.or(given).or_else(|| Some(self.workspace.clone()))
    }

    pub(super) fn create_worktree(&mut self, spec: WorktreeSpec, split: Option<Dir>) {
        let mut spec = spec;
        spec.env = Self::client_env();
        spec.size = spec
            .size
            .or_else(|| self.focused_session().and_then(|id| self.sizes.get(&id).copied()));
        spec.workspace = self.workspace_for(None, Some(&spec.project), spec.workspace);
        let req = Request::WorktreeNew { spec: spec.clone() };
        self.request(Pending::WorktreeCreated { split, spec: Box::new(spec) }, req);
    }
}
