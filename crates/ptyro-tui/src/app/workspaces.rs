//! Workspaces, projects and worktrees, their editors and scripts, and the overlays that pick,
//! prompt and confirm.

use super::*;

impl App {
    // ── workspaces, editors, scripts, projects ─────────────────────────────

    pub(super) fn open_workspaces(&mut self) {
        // In the sidebar's order: this machine's, then each other machine's (MM1.B).
        let order: Vec<WorkspaceInfo> = self.tree().order().into_iter().cloned().collect();
        let mut items: Vec<Item> = order
            .iter()
            .map(|w| {
                let n = self.sessions.iter().filter(|s| self.home_of(s) == w.name).count();
                let current = if w.name == self.workspace { " · current" } else { "" };
                let state = self
                    .machine_of_name(&w.name)
                    .filter(|m| m.state != ptyro_core::model::MachineState::Online)
                    .map(|m| format!(" · {}", m.state.label()))
                    .unwrap_or_default();
                Item {
                    label: crate::ui::workspace_label(&w.name),
                    detail: format!(
                        "[{}] {} project(s), {n} session(s){current}{state}",
                        self.profile_label(&w.profile),
                        w.projects.len()
                    ),
                    key: None,
                    target: Target::Workspace(w.name.clone()),
                }
            })
            .collect();
        items.push(Item {
            label: "+ new workspace".into(),
            detail: String::new(),
            key: None,
            target: Target::NewWorkspace,
        });
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Workspaces", items),
            purpose: Purpose::Workspace,
        });
    }

    /// `+ new workspace` with other machines (MM1.B): this machine, or one of them.
    fn open_new_workspace_where(&mut self) {
        let here = self.machine.clone().unwrap_or_else(|| "this machine".into());
        let mut items = vec![Item {
            label: format!("{here} (this machine)"),
            detail: String::new(),
            key: None,
            target: Target::Machine(String::new()),
        }];
        for m in &self.machines {
            let online = m.state == ptyro_core::model::MachineState::Online;
            items.push(Item {
                label: m.name.clone(),
                detail: if online {
                    String::new()
                } else {
                    format!("{}: can't make one there now", m.state.label())
                },
                key: None,
                target: Target::Machine(m.name.clone()),
            });
        }
        // Under a tab, its machine is the one picked (SPEC §11.2k).
        let at = match self.scope_shown().and_then(|s| s.machine.as_ref()) {
            Some(m) => self.machines.iter().position(|x| x.name == *m).map_or(0, |i| i + 1),
            None => 0,
        };
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("New workspace — on which machine?", items)
                .with_query(String::new(), at),
            purpose: Purpose::NewWorkspaceOn,
        });
    }

    pub(super) fn open_editors(&mut self, wt: String) {
        // On another computer the paths are the daemon's: it lists its editors, and opens them.
        if self.connect.remote.is_some() {
            self.request(Pending::RemoteEditors(wt), Request::Editors);
            return;
        }
        let default = self.config.default_editor();
        let names = self.config.editor_names();
        self.editor_picker(wt, names, &default, false);
    }

    /// The "open in" list: `names` (the default first), then a new shell. `remote`: the daemon's
    /// editors, which open on its computer.
    pub(super) fn editor_picker(
        &mut self,
        wt: String,
        mut names: Vec<String>,
        default: &str,
        remote: bool,
    ) {
        names.sort_by_key(|n| n != default);
        // Only what's installed (editor_names), then a new shell: `!` picks it, as it starts one
        // anywhere else.
        let mut items: Vec<Item> = names
            .into_iter()
            .filter_map(|n| {
                if remote {
                    let how = if n == ptyro_core::config::FILE_MANAGER {
                        "shows the folder, on the computer running the daemon"
                    } else {
                        "opens on the computer running the daemon"
                    };
                    return Some(Item {
                        label: n.clone(),
                        detail: how.into(),
                        key: None,
                        target: Target::Editor(n),
                    });
                }
                let def = self.config.editor(&n)?;
                let how = if def.inside {
                    "opens here, as a session"
                } else if n == ptyro_core::config::FILE_MANAGER {
                    "shows the folder in the file manager"
                } else if ptyro_core::config::TERMINAL_APPS.contains(&n.as_str()) {
                    "opens a terminal window there"
                } else {
                    "opens its own window"
                };
                Some(Item {
                    label: n.clone(),
                    detail: format!("{} — {how}", def.command.join(" ")),
                    key: None,
                    target: Target::Editor(n),
                })
            })
            .collect();
        items.push(Item {
            label: "shell".into(),
            detail: "a new shell in it, as a session".into(),
            key: Some("!".into()),
            target: Target::NewShell,
        });
        let title = format!(
            "Open {} in",
            self.worktree(&wt).map_or_else(String::new, WorktreeInfo::qualified)
        );
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title, items).with_hotkeys(),
            purpose: Purpose::Editor(wt),
        });
    }

    fn open_editor(&mut self, wt: &str, name: &str) {
        if self.connect.remote.is_some() {
            self.request(
                Pending::EditorOpened(name.to_owned()),
                Request::WorktreeOpen { addr: wt.to_owned(), editor: Some(name.to_owned()) },
            );
            return;
        }
        let (Some(def), Some(w)) = (self.config.editor(name), self.worktree(wt).cloned()) else {
            return;
        };
        let argv = def.argv(&w.path);
        if def.inside {
            self.spawn_spec(
                SpawnSpec {
                    argv,
                    worktree: Some(w.id.clone()),
                    confirmed: true,
                    ..SpawnSpec::default()
                },
                None,
            );
            return;
        }
        let Some((prog, args)) = argv.split_first() else { return };
        match std::process::Command::new(prog)
            .args(args)
            .current_dir(&w.path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(_) => self.toast(format!("opened {} in {name}", w.qualified())),
            Err(e) => self.toast_err(format!("{prog}: {e}")),
        }
    }

    pub(super) fn run_script(&mut self, wt: String, script: Option<String>) {
        let size = self.focused_session().and_then(|id| self.sizes.get(&id).copied());
        let addr = wt.clone();
        let req = Request::WorktreeRun { addr, script: script.clone(), size };
        let Some(client) = self.client().cloned() else { return };
        let tx = self.tx.clone();
        let project = self.worktree(&wt).map(|w| w.project.clone()).unwrap_or_default();
        tokio::spawn(async move {
            let res = client.request(req).await;
            let msg = match res {
                Err(e) if e.code == ErrorCode::UntrustedProject => AppMsg::Reply(
                    Pending::TrustDialog(AfterTrust::Run(wt.clone(), script)),
                    client
                        .request(Request::ProjectScripts { addr: project, worktree: Some(wt) })
                        .await,
                ),
                other => AppMsg::Reply(
                    Pending::Spawned { split: None, spec: Box::default(), back: false },
                    other,
                ),
            };
            let _ = tx.send(msg);
        });
    }

    pub(super) fn open_script_picker(&mut self, wt: String, scripts: ScriptsInfo) {
        if scripts.names.is_empty() {
            let file = self
                .worktree(&wt)
                .and_then(|w| self.project(&w.project))
                .map(|p| p.root.join(".ptyro.toml"));
            match file {
                Some(f) => self.toast_offer(
                    "no scripts yet",
                    false,
                    Offer { label: "add some in .ptyro.toml".into(), then: Then::Edit(f) },
                ),
                None => self.toast("no scripts yet"),
            }
            return;
        }
        let items = scripts
            .names
            .iter()
            .map(|n| Item {
                label: n.trim_start_matches("run:").to_owned(),
                detail: if n.starts_with("run:") {
                    "run script".into()
                } else {
                    "lifecycle script".into()
                },
                key: None,
                target: Target::Script(n.clone()),
            })
            .collect();
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Run script", items),
            purpose: Purpose::Script(wt),
        });
    }

    pub(super) fn after_trust(&mut self, then: AfterTrust) {
        match then {
            AfterTrust::Create(spec, split) => self.create_worktree(*spec, split),
            AfterTrust::Setup(wt) => self.run_script(wt, Some("setup".into())),
            AfterTrust::Run(wt, script) => self.run_script(wt, script),
            AfterTrust::Nothing => self.toast("scripts trusted"),
        }
    }

    /// The discovery picker; once a project is picked and added, `then` (UX1.6).
    pub(super) fn pick_project(&mut self, then: Option<AfterAdd>) {
        self.request(Pending::Discovered(then), Request::Discover { refresh: false })
    }

    /// Once the project `after_add` waits for has its main checkout here, do what asked for it.
    pub(super) fn try_after_add(&mut self) {
        let Some((project, _)) = &self.after_add else { return };
        if !self.worktrees.iter().any(|w| w.project == *project && w.is_root) {
            return;
        }
        let Some((project, then)) = self.after_add.take() else { return };
        self.context_hint = Some(project.clone());
        match then {
            AfterAdd::Run(action) => self.run(&Command { action, arg: None }),
            AfterAdd::Targets(w) => {
                let root = self.root_of(&project);
                let w = Wizard { project: Some(project), worktree: root, ..*w };
                self.resolve_for(&w);
                self.open_targets(w);
            }
        }
        self.context_hint = None;
    }

    /// Its main checkout is gone (its `@root` missing), or ptyro found it moved (SPEC §10.1).
    pub(crate) fn project_missing(&self, project: &str) -> bool {
        self.project(project).is_some_and(|p| p.moved_to.is_some())
            || self.worktrees.iter().any(|w| {
                w.project == project
                    && w.is_root
                    && w.state == ptyro_core::model::WorktreeState::Missing
            })
    }

    pub(crate) fn root_of(&self, project: &str) -> Option<String> {
        self.worktrees.iter().find(|w| w.project == project && w.is_root).map(|w| w.id.clone())
    }

    pub(super) fn open_add_project(
        &mut self,
        paths: Vec<std::path::PathBuf>,
        then: Option<AfterAdd>,
    ) {
        let mut items = Vec::new();
        if let Ok(here) = std::env::current_dir() {
            items.push(Item {
                label: "here".into(),
                detail: here.display().to_string(),
                key: None,
                target: Target::Path(here),
            });
        }
        if then.is_none() {
            items.push(Item {
                label: "+ another path…".into(),
                detail: "type where the repository is".into(),
                key: None,
                target: Target::NewProjectPath,
            });
            items.push(Item {
                label: "+ clone a repository…".into(),
                detail: "owner/repo or a URL: cloned, then added".into(),
                key: None,
                target: Target::CloneRepo,
            });
        }
        for p in paths.into_iter().filter(|p| !self.projects.iter().any(|x| x.root == *p)) {
            let label = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            items.push(Item {
                label,
                detail: p.display().to_string(),
                key: None,
                target: Target::Path(p),
            });
        }
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(
                match &then {
                    Some(_) => {
                        format!("No project here yet: pick one to add to {}", self.workspace)
                    }
                    None => format!("Add a project to {}", self.workspace),
                },
                items,
            ),
            purpose: Purpose::AddProject(then),
        });
    }

    /// "Quit ptyro?", saying what stops: agents that can resume hibernate, the rest end.
    pub(super) fn confirm_quit(&mut self) {
        let live: Vec<&SessionInfo> = self.sessions.iter().filter(|s| s.state.is_live()).collect();
        let (sleep, end): (Vec<&SessionInfo>, Vec<&SessionInfo>) =
            live.iter().partition(|s| s.kind == SessionKind::Agent && s.conversation.is_some());
        let names = |v: &[&SessionInfo]| {
            let mut n: Vec<&str> = v.iter().take(4).map(|s| s.name.as_str()).collect();
            if v.len() > 4 {
                n.push("…");
            }
            n.join(", ")
        };
        let mut text = String::from("Quit ptyro: stop the daemon and every session?");
        if !sleep.is_empty() {
            text.push_str(&format!(
                "\n{} agent(s) hibernate and resume next time: {}",
                sleep.len(),
                names(&sleep)
            ));
        }
        if !end.is_empty() {
            text.push_str(&format!("\n{} session(s) end for good: {}", end.len(), names(&end)));
        }
        let detach = self.keymap.key_for("app.detach").unwrap_or_else(|| "detach".into());
        text.push_str(&format!("\n[y/N] · {detach} detaches instead, keeping everything running"));
        self.overlay = Some(Overlay::Confirm { action: Confirmed::Quit, text });
    }

    pub(super) fn confirm_remove(&mut self, w: &WorktreeInfo) {
        let live = self
            .sessions
            .iter()
            .filter(|s| s.worktree.as_deref() == Some(w.id.as_str()) && s.state.is_live())
            .count();
        let note = if live > 0 {
            format!(" Its {live} running session(s) will be stopped.")
        } else {
            String::new()
        };
        self.overlay = Some(Overlay::Confirm {
            text: format!(
                "Remove worktree {} ({})? {} {}{note} [y/N]",
                w.qualified(),
                w.branch.as_deref().unwrap_or("-"),
                ptyro_core::removal::WORKTREE,
                ptyro_core::removal::SAFE,
            ),
            action: Confirmed::RemoveWorktree { id: w.id.clone(), force: false },
        });
    }

    pub(crate) fn session_items(&self, include_new: bool) -> Vec<Item> {
        let mut items: Vec<Item> = Vec::new();
        if include_new {
            items.push(Item {
                label: "+ new shell".into(),
                detail: "start your shell in a new session".into(),
                key: None,
                target: Target::NewShell,
            });
        }
        let numbered = self.numbered();
        let mut order: Vec<&SessionInfo> =
            self.ordered().iter().filter_map(|id| self.session(*id)).collect();
        // Sessions of other workspaces stay findable, after this one's.
        let rest: Vec<&SessionInfo> =
            self.sessions.iter().filter(|s| !order.iter().any(|o| o.id == s.id)).collect();
        order.extend(rest);
        for s in order {
            let i = numbered.iter().position(|id| *id == s.id).unwrap_or(usize::MAX);
            let what = s.foreground.clone().unwrap_or_else(|| s.argv.join(" "));
            let status =
                s.program_status.as_ref().map(|p| format!(" · {}", p.state)).unwrap_or_default();
            items.push(Item {
                label: s.name.clone(),
                detail: format!("{what} · {}{status}", s.state.label()),
                key: (i < 9).then(|| (i + 1).to_string()),
                target: Target::Session(s.id),
            });
        }
        items
    }

    pub(super) fn open_finder(&mut self, title: &str, purpose: Purpose, include_new: bool) {
        let items = self.session_items(include_new);
        self.overlay = Some(Overlay::Picker { palette: Palette::new(title, items), purpose });
    }

    pub(super) fn open_palette(&mut self) {
        let mut items: Vec<Item> = keymap::ACTIONS
            .iter()
            .filter(|a| a.arg == keymap::Arg::None && !a.id.starts_with("nav."))
            .map(|a| Item {
                label: a.id.into(),
                detail: a.desc.into(),
                key: self.keymap.key_for(a.id),
                target: Target::Action(Command { action: a.id, arg: None }),
            })
            .collect();
        for s in self.session_items(false) {
            items.push(Item { label: format!("go {}", s.label), ..s });
        }
        // Worktrees and projects (UX1.18): go to them.
        let here = self.tree().project_ids();
        for w in self.worktrees.iter().filter(|w| here.contains(&w.project)) {
            items.push(Item {
                label: format!("worktree {}", w.qualified()),
                detail: [w.branch.clone(), w.title.clone()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                key: None,
                target: Target::Worktree(w.id.clone()),
            });
        }
        for p in self.projects.iter().filter(|p| here.contains(&p.id)) {
            items.push(Item {
                label: format!("project {}", p.slug),
                detail: p.root.display().to_string(),
                key: None,
                target: Target::Project(p.id.clone()),
            });
        }
        for w in &self.workspaces {
            if w.name != self.workspace {
                items.push(Item {
                    label: format!("workspace {}", w.name),
                    detail: format!("switch to it [{}]", self.profile_label(&w.profile)),
                    key: None,
                    target: Target::Workspace(w.name.clone()),
                });
            }
        }
        // The tabs over the sidebar, while there is a strip (SPEC §11.2k).
        let tabs = self.tabs();
        if ptyro_core::scope::drawn(&tabs) {
            let scopes = std::iter::once(None).chain(tabs.iter().map(|t| Some(t.scope.clone())));
            for scope in scopes {
                let label = scope_label(&tabs, scope.as_ref());
                items.push(Item {
                    label: format!("tab {label}"),
                    detail: if scope.as_ref() == self.scope_shown() {
                        "the tab shown".into()
                    } else if scope.is_none() {
                        "the sidebar lists every machine and profile".into()
                    } else {
                        format!("the sidebar lists only {label}'s sessions")
                    },
                    key: None,
                    target: Target::Tab(scope),
                });
            }
        }
        // The built-in themes: one pick switches and keeps it (`ui.theme`).
        for t in crate::theme::BUILTIN {
            items.push(Item {
                label: format!("theme {t}"),
                detail: if *t == self.theme_name {
                    "the theme in use".into()
                } else {
                    "switch to it (kept as ui.theme)".into()
                },
                key: None,
                target: Target::Theme((*t).into()),
            });
        }
        // Every setting, to find it by what it does (CFG1.1).
        for s in ptyro_core::settings::settings(ptyro_core::settings::Scope::User)
            .filter(|s| !s.key.contains('*'))
        {
            items.push(Item {
                label: format!("setting {}", s.key),
                detail: s.help.into(),
                key: None,
                target: Target::Setting(s.key.into()),
            });
        }
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Command palette", items),
            purpose: Purpose::Palette,
        });
        // The context worktree's scripts join as soon as the daemon says what they are.
        if let (Some(project), Some(wt)) = self.context() {
            let addr = self.worktree(&wt).map_or_else(|| wt.clone(), WorktreeInfo::qualified);
            self.request(
                Pending::PaletteScripts(wt),
                Request::ProjectScripts { addr: project, worktree: Some(addr) },
            );
        }
    }

    pub(crate) fn overlay_key(&mut self, key: KeyEvent) {
        let Some(overlay) = self.overlay.take() else { return };
        match overlay {
            Overlay::Peek { session, screen, reply } => self.peek_key(key, session, screen, reply),
            Overlay::About { doc, sel, scroll } => self.about_key(key, doc, sel, scroll),
            Overlay::Explain { session, lines, mut scroll } => {
                match key.code {
                    KeyCode::Esc | KeyCode::Char { c: 'q' } => return,
                    KeyCode::Down | KeyCode::Char { c: 'j' } => scroll += 1,
                    KeyCode::Up | KeyCode::Char { c: 'k' } => scroll = scroll.saturating_sub(1),
                    _ => {}
                }
                let scroll = scroll.min(lines.len().saturating_sub(self.overlay_body_h(2)));
                self.overlay = Some(Overlay::Explain { session, lines, scroll });
            }
            Overlay::Help { mut filter, mut scroll } => {
                match key.code {
                    KeyCode::Esc => return,
                    KeyCode::Char { c: 'c' } if key.mods.has(Mods::CTRL) => return,
                    KeyCode::Char { c: 'u' } if key.mods.has(Mods::CTRL) => filter.clear(),
                    KeyCode::Down => scroll += 1,
                    KeyCode::Up => scroll = scroll.saturating_sub(1),
                    KeyCode::PageDown => scroll += 10,
                    KeyCode::PageUp => scroll = scroll.saturating_sub(10),
                    KeyCode::Backspace => {
                        filter.pop();
                        scroll = 0;
                    }
                    KeyCode::Char { c } if !key.mods.has(Mods::CTRL) => {
                        filter.push(c);
                        scroll = 0;
                    }
                    _ => {}
                }
                let max = crate::ui::help_lines(self, &filter)
                    .len()
                    .saturating_sub(self.overlay_body_h(2));
                self.overlay = Some(Overlay::Help { filter, scroll: scroll.min(max) });
            }
            Overlay::Settings(mut p) => {
                let acts = p.key(key);
                let closing = acts.contains(&crate::settings::Action::Close);
                if !closing {
                    self.overlay = Some(Overlay::Settings(p));
                }
                self.settings_actions(acts);
            }
            Overlay::Task { text, name, naming, wizard } => {
                self.task_key(key, text, name, naming, wizard)
            }
            Overlay::Form(form) => self.form_key(form, key),
            // The clean-up list's C-k: keep that worktree; the list goes on without it.
            Overlay::Picker { mut palette, purpose: Purpose::Gc }
                if key.code == KeyCode::Char { c: 'k' } && key.mods.has(Mods::CTRL) =>
            {
                if let Some(Target::Worktree(id)) = palette.selected_target().cloned() {
                    self.request(Pending::GcKept, Request::GcKeep { worktree: id.clone() });
                    palette.retain(|it| it.target != Target::Worktree(id.clone()));
                }
                if !palette.filtered.is_empty() {
                    self.overlay = Some(Overlay::Picker { palette, purpose: Purpose::Gc });
                }
            }
            Overlay::Picker { mut palette, purpose } => match palette.key(key) {
                Picked::Stay => self.overlay = Some(Overlay::Picker { palette, purpose }),
                Picked::Close => {}
                Picked::Pick(target) => self.picked(target, purpose),
            },
            Overlay::Prompt { title, mut text, kind } => match key.code {
                KeyCode::Esc => {}
                _ if kind.multiline() && is_newline_key(&key) => {
                    text.push('\n');
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                // The problem is already on screen; keep what was typed so it can be fixed.
                KeyCode::Enter if self.prompt_check(&kind, &text).is_err() => {
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Enter => self.prompt_done(text, kind),
                KeyCode::Tab if kind.is_name() => {
                    let text = kind.tidy(&text).unwrap_or(text);
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Backspace => {
                    text.pop();
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Char { c: 'u' } if key.mods.has(Mods::CTRL) => {
                    self.overlay = Some(Overlay::Prompt { title, text: String::new(), kind });
                }
                // Renaming: C-t edits the title instead (UX1.24).
                KeyCode::Char { c: 't' } if key.mods.has(Mods::CTRL) => match kind {
                    PromptKind::Rename(id) => self.open_retitle(id),
                    PromptKind::RenameWorktree(id) => self.open_retitle_worktree(&id),
                    kind => self.overlay = Some(Overlay::Prompt { title, text, kind }),
                },
                KeyCode::Char { c } if !key.mods.has(Mods::CTRL) => {
                    text.push(c);
                    let text = kind.fit(&text);
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                _ => self.overlay = Some(Overlay::Prompt { title, text, kind }),
            },
            Overlay::Confirm { action, text } => match (key.code, &action) {
                // "Keep the pin? [Y/n]": Enter keeps it.
                (KeyCode::Enter, Confirmed::KeepPin(_)) => {}
                (KeyCode::Char { c: 'n' | 'N' }, Confirmed::KeepPin(id)) => {
                    let id = id.clone();
                    self.request(
                        Pending::Done("unpinned".into()),
                        Request::ProjectPin { addr: id, profile: None },
                    );
                }
                (KeyCode::Char { c: 'y' | 'Y' }, _) => self.confirmed(action),
                // The setup checklist's split declined: it never starts, so the run is over.
                (
                    KeyCode::Char { c: 'n' | 'N' } | KeyCode::Esc | KeyCode::Enter,
                    Confirmed::Spawn(spec, _),
                ) => {
                    let name = spec.name.clone();
                    self.setup_spawned(name.as_deref(), false);
                }
                (KeyCode::Char { c: 'n' | 'N' } | KeyCode::Esc | KeyCode::Enter, _) => {}
                _ => self.overlay = Some(Overlay::Confirm { action, text }),
            },
            Overlay::Trust { scripts, then, mut scroll } => match key.code {
                KeyCode::Char { c: 'y' | 'Y' } => {
                    let req = Request::ProjectTrust {
                        addr: scripts.project.clone(),
                        fingerprint: scripts.fingerprint.clone(),
                    };
                    self.request(Pending::Trusted(then), req);
                }
                // Esc and q back out; n goes on without running the scripts.
                KeyCode::Esc | KeyCode::Char { c: 'q' } => self.toast("cancelled"),
                KeyCode::Char { c: 'n' | 'N' } => {
                    if let AfterTrust::Create(mut spec, split) = then {
                        // Still make the worktree, just without running its scripts.
                        spec.setup = false;
                        self.create_worktree(*spec, split);
                    }
                    self.toast_offer(
                        format!("{}'s scripts not trusted", scripts.project),
                        false,
                        run_offer("trust them after all", "project.trust"),
                    );
                }
                KeyCode::Down | KeyCode::Char { c: 'j' } => {
                    // Three header lines above the scripts.
                    let max =
                        (scripts.text.lines().count() + 3).saturating_sub(self.overlay_body_h(4));
                    scroll = (scroll + 1).min(max);
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll });
                }
                KeyCode::Up | KeyCode::Char { c: 'k' } => {
                    scroll = scroll.saturating_sub(1);
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll });
                }
                _ => self.overlay = Some(Overlay::Trust { scripts, then, scroll }),
            },
        }
    }

    /// Text rows inside a full-height overlay box (help, explain, trust), less `chrome` rows.
    /// The settings panel (CFG1.1), on `key` when given (`ui.theme`).
    pub fn open_settings(&mut self, key: Option<&str>) {
        let (project, _) = self.context();
        let proj = project
            .and_then(|id| self.projects.iter().find(|p| p.id == id || p.slug == id))
            .map(|p| crate::settings::Proj {
                id: p.id.clone(),
                name: p.slug.clone(),
                root: p.root.clone(),
                pin: p.pin.clone(),
                profiles: self.profiles.iter().map(|x| x.name.clone()).collect(),
            });
        let mut panel = crate::settings::Panel::new(Config::path(&self.paths), proj);
        panel.remote = self.connect.remote.clone();
        if let Some(k) = key {
            panel.jump(k);
        }
        self.overlay = Some(Overlay::Settings(Box::new(panel)));
    }

    /// What the settings panel asked for.
    pub(super) fn settings_actions(&mut self, acts: Vec<crate::settings::Action>) {
        use crate::settings::Action as A;
        for a in acts {
            match a {
                A::Close => self.overlay = None,
                A::Reload => self.reload_config_with(false),
                A::Toast(s) => self.toast(s),
                A::ToastErr(s) => self.toast_err(s),
                A::Run(id) => {
                    self.overlay = None;
                    self.run(&Command { action: id, arg: None });
                }
                // Tools run where the daemon runs: a remote one's file is the one to edit there.
                A::EditFile(..) | A::Daemon(None) if self.connect.remote.is_some() => {
                    self.overlay = None;
                    self.spawn_tool(
                        vec![self.daemon_ptyro(), "config".into(), "edit".into()],
                        None,
                        true,
                    );
                    self.toast(self.daemon_file_note());
                }
                A::Daemon(at) => {
                    self.overlay = None;
                    let mut argv = vec![self.daemon_ptyro(), "config".into(), "edit".into()];
                    argv.extend(at);
                    self.spawn_tool(argv, None, true);
                    self.toast(self.daemon_file_note());
                }
                A::EditFile(path, line) => {
                    self.overlay = None;
                    self.edit_file(path, line);
                }
                A::Pin { project, profile } => self.request(
                    Pending::PanelPin(project.clone()),
                    Request::ProjectPin { addr: project, profile },
                ),
            }
        }
    }

    /// ptyro as the daemon's computer runs it, for a tool session (those run there): this binary
    /// when the daemon is this computer's, else that computer's own (`PTYRO_REMOTE_BIN`, as the
    /// proxy finds it), never this one's path.
    pub(crate) fn daemon_ptyro(&self) -> String {
        if self.connect.remote.is_some() {
            return std::env::var("PTYRO_REMOTE_BIN").unwrap_or_else(|_| "ptyro".into());
        }
        std::env::current_exe()
            .map_or_else(|_| "ptyro".into(), |p| p.to_string_lossy().into_owned())
    }

    pub(super) fn daemon_file_note(&self) -> String {
        format!(
            "the config file of the daemon on {}: what it reads (the screen's own settings stay in this computer's)",
            self.connect.remote.as_deref().unwrap_or("this computer")
        )
    }

    /// Open a file in `$VISUAL` / `$EDITOR`, full sized, at a line when the editor knows how.
    pub(super) fn edit_file(&mut self, path: std::path::PathBuf, line: Option<usize>) {
        let editor = std::env::var("VISUAL")
            .or_else(|_| std::env::var("EDITOR"))
            .unwrap_or_else(|_| "vi".into());
        let mut argv: Vec<String> = editor.split_whitespace().map(str::to_owned).collect();
        let prog =
            argv.first().map(|p| p.rsplit('/').next().unwrap_or(p).to_owned()).unwrap_or_default();
        if let Some(l) = line
            && ["vi", "vim", "nvim", "nano", "emacs", "view", "less"].contains(&prog.as_str())
        {
            argv.push(format!("+{l}"));
        }
        argv.push(path.to_string_lossy().into_owned());
        self.spawn_tool(argv, None, true);
    }

    pub(super) fn overlay_body_h(&self, chrome: u16) -> usize {
        let r = crate::ui::boxed(self.area, 0, self.area.height.saturating_sub(4));
        r.height.saturating_sub(chrome) as usize
    }

    pub(super) fn confirmed(&mut self, action: Confirmed) {
        match action {
            Confirmed::Send(req, toast) => self.request(Pending::Done(toast), *req),
            Confirmed::Forget(id) => self.request(
                Pending::Forget(id.clone()),
                Request::ProjectRemove { addr: id, release: false },
            ),
            Confirmed::Again(mut req, then) => {
                if let Request::KbForget { confirmed, .. } | Request::KbRemove { confirmed, .. } =
                    req.as_mut()
                {
                    *confirmed = true;
                }
                self.request(*then, *req);
            }
            Confirmed::MeaningOn => self.meaning_on(),
            Confirmed::RestartDaemon => {
                self.run_cli(&["daemon".into(), "restart".into(), "--force".into()]);
            }
            Confirmed::Quit => {
                self.quitting = true;
                self.toast("stopping ptyro…");
                self.request(Pending::Quit, Request::Shutdown { force: true });
            }
            Confirmed::Stop(id) | Confirmed::Kill(id) | Confirmed::StopRemove(id) => {
                let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
                let addr = id.full();
                let (said, req) = match action {
                    Confirmed::Stop(_) => ("stopped", Request::Kill { addr, signal: None }),
                    Confirmed::Kill(_) => ("killed", Request::Kill { addr, signal: Some(9) }),
                    _ => ("stopped and removed", Request::Remove { addr, stop: true }),
                };
                self.stopping.insert(id);
                self.request(Pending::Done(format!("{said} {name}")), req);
            }
            Confirmed::Remove(id) => {
                let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
                self.request(
                    Pending::Done(format!("removed {name}")),
                    Request::Remove { addr: id.full(), stop: false },
                );
            }
            Confirmed::Spawn(mut spec, split) => {
                spec.override_pin = true;
                spec.confirmed = true;
                self.spawn_spec(*spec, split);
            }
            Confirmed::Worktree(mut spec, split) => {
                spec.override_pin = true;
                spec.confirmed = true;
                self.create_worktree(*spec, split);
            }
            Confirmed::RemoveWorktree { id, force } => {
                let opts = RemoveOpts { force, stop_sessions: true, keep_branch: false };
                self.request(
                    Pending::Removed(id.clone()),
                    Request::WorktreeRemove { addr: id, opts },
                );
            }
            Confirmed::KeepPin(_) => {}
            Confirmed::Append(file, line) => self.append_line(file, line),
        }
    }

    pub(crate) fn picked(&mut self, target: Target, purpose: Purpose) {
        if let Purpose::Split(dir) = purpose {
            return match target {
                Target::Clone => self.split_clone(dir),
                Target::NewShell => self.split_shell(dir),
                Target::Session(id) => self.show(id, Some(dir)),
                _ => {}
            };
        }
        match (target, purpose) {
            (Target::Agent(a), Purpose::Agent(mut w)) => {
                w.agent = (a != "@shell").then_some(a);
                if w.name.is_some() {
                    // `N`: the target is the new worktree.
                    let project = w.project.clone().unwrap_or_default();
                    self.wizard_done(w, Target::NewWorktree(project));
                } else {
                    self.resolve_for(&w);
                    self.open_targets(w);
                }
            }
            (
                t @ (Target::NewWorktree(_) | Target::Worktree(_) | Target::Here),
                Purpose::Target(w),
            ) => self.wizard_done(w, t),
            // The wizard's other sources (UX1.10).
            (Target::Action(Command { action: "wizard.from", .. }), Purpose::Target(w)) => {
                self.overlay = Some(Overlay::Prompt {
                    title: "From which PR or issue? (its URL, `pr 12` or `issue 34`)".into(),
                    text: String::new(),
                    kind: PromptKind::WorkSource(w),
                });
            }
            (Target::Action(Command { action: "wizard.branch", .. }), Purpose::Target(w)) => {
                let project = w.project.clone().unwrap_or_default();
                self.request(Pending::Branches(Box::new(w)), Request::Branches { project });
            }
            (Target::Path(b), Purpose::Branch(w)) => {
                let project = w.project.clone().unwrap_or_default();
                let branch = b.to_string_lossy().into_owned();
                let w = Wizard {
                    name: w.name.clone().or_else(|| ptyro_core::names::from_text(&branch)),
                    branch: Some(branch),
                    ..w
                };
                self.wizard_done(w, Target::NewWorktree(project));
            }
            (Target::Workspace(name), _) => self.switch_workspace(name),
            // With other machines (MM1.B): which one, first.
            (Target::NewWorkspace, _) if !self.machines.is_empty() => {
                self.open_new_workspace_where()
            }
            (Target::NewWorkspace, _) => self.open_workspace_form(None),
            (Target::Machine(m), Purpose::MachineUnhide) => {
                if let Some((name, ws)) = m.split_once(':') {
                    let req = Request::MachineHide {
                        name: name.into(),
                        workspace: ws.into(),
                        hidden: false,
                    };
                    self.request(Pending::Done(format!("{m} is shown again")), req);
                }
            }
            (Target::Machine(m), Purpose::MachinePick(action)) => self.machine_on(action, m),
            (Target::Machine(m), Purpose::NewWorkspaceOn) => {
                self.open_workspace_form((!m.is_empty()).then_some(m))
            }
            (Target::Editor(name), Purpose::Editor(wt)) => self.open_editor(&wt, &name),
            (Target::NewShell, Purpose::Editor(wt)) => {
                self.spawn_spec(SpawnSpec { worktree: Some(wt), ..SpawnSpec::default() }, None)
            }
            (Target::Script(name), Purpose::Script(wt)) => self.run_script(wt, Some(name)),
            (Target::Worktree(id), Purpose::Gc) => {
                if let Some(w) = self.worktree(&id).cloned() {
                    self.confirm_remove(&w);
                }
            }
            (Target::Path(path), Purpose::Gc) => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Delete the scratch directory {}? {} [y/N]",
                        path.display(),
                        ptyro_core::removal::SCRATCH
                    ),
                    action: Confirmed::Send(
                        Box::new(Request::ShellScratchRemove { path }),
                        "deleted".into(),
                    ),
                });
            }
            (Target::Path(v), Purpose::Library(f)) => self.library_picked(f, &v.to_string_lossy()),
            (Target::Path(path), Purpose::KbIngest) => self.open_ingest_form(Some(path)),
            (Target::NewProjectPath, Purpose::KbIngest) => self.open_ingest_form(None),
            (Target::GithubAccount, _) => self.open_account_form(),
            (Target::CloneRepo, _) => self.clone_repo(String::new()),
            (Target::Path(word), Purpose::CliPick(mut job)) => {
                job.done.push(word.to_string_lossy().into_owned());
                self.cli_step(*job);
            }
            (Target::Path(v), Purpose::KbPlace { root, group, machine }) => {
                self.sources_placed_pick(root, group, machine, &v.to_string_lossy())
            }
            (Target::Path(p), Purpose::Pin(project)) => self.request(
                Pending::Done("pinned".into()),
                Request::ProjectPin {
                    addr: project,
                    profile: Some(p.to_string_lossy().into_owned()),
                },
            ),
            (Target::Path(p), Purpose::WorkspaceProfile) => self.request(
                Pending::Done("workspace profile set".into()),
                Request::WorkspaceSet {
                    name: self.workspace.clone(),
                    profile: Some(p.to_string_lossy().into_owned()),
                    notify: None,
                },
            ),
            (Target::Path(n), Purpose::WorkspaceNotify) => self.request(
                Pending::Done("workspace notifications set".into()),
                Request::WorkspaceSet {
                    name: self.workspace.clone(),
                    profile: None,
                    notify: Some(n.to_string_lossy().into_owned()),
                },
            ),
            // Picked on its own: where it goes, on the form (SPEC §11.5a).
            (Target::Path(path), Purpose::AddProject(None)) => self.open_project_form(Some(path)),
            (Target::Path(path), purpose) => {
                let then = match purpose {
                    Purpose::AddProject(then) => then,
                    _ => None,
                };
                let workspace = Some(self.workspace.clone());
                self.request(
                    Pending::ProjectAdded(then),
                    Request::ProjectAdd { path, workspace, moved: false, separate: false },
                );
            }
            (Target::NewProjectPath, _) => self.open_project_form(None),
            (Target::AddProject, Purpose::Target(w)) => {
                self.pick_project(Some(AfterAdd::Targets(Box::new(w))))
            }
            (target, Purpose::Home) => self.home_picked(target),
            (Target::Fix(i), Purpose::Health) => self.fix(i),
            // A row's action: with that row selected, so it's what the action works on.
            (Target::Action(cmd), Purpose::RowMenu(row)) => {
                let rows = self.rows();
                // Its row went while the menu was open: running the action would hit whichever
                // row is nearest now (a kill meant for A landing on B).
                let Some(i) = rows.iter().position(|r| *r == row) else {
                    self.toast("that row is gone");
                    return;
                };
                self.set_sel(&rows, i);
                self.focus = Focus::Sidebar;
                self.run(&cmd);
            }
            (Target::Action(cmd), Purpose::ShellWatch(id)) if cmd.action == "shells.watch_set" => {
                self.shell_watch_picked(id, cmd.arg.as_deref().unwrap_or("done"));
            }
            (Target::Action(cmd), _) => self.run(&cmd),
            // From the palette: go to a worktree (its first session) or a project.
            (Target::Worktree(id), _) => {
                let rows = self.rows_with(&Row::Worktree(id.clone()));
                if let Some(i) = rows.iter().position(|r| *r == Row::Worktree(id.clone())) {
                    self.set_sel(&rows, i);
                }
                // One the tab (switched to the worktree's, if it had to) lists, so it doesn't
                // switch again.
                let shown = self.scope_shown();
                let mut there =
                    self.sessions.iter().filter(|s| s.worktree.as_deref() == Some(id.as_str()));
                let first = there.clone().next();
                match there.find(|s| shown.is_none_or(|t| t.keeps_session(s))).or(first) {
                    Some(s) => {
                        let sid = s.id;
                        self.show(sid, None);
                    }
                    None => self.focus = Focus::Sidebar,
                }
            }
            (Target::Project(id), _) => {
                self.collapsed.remove(&id);
                let rows = self.rows_with(&Row::Project(id.clone()));
                if let Some(i) = rows.iter().position(|r| *r == Row::Project(id.clone())) {
                    self.set_sel(&rows, i);
                }
                self.focus = Focus::Sidebar;
            }
            (Target::RunScript(wt, name), _) => self.run_script(wt, Some(name)),
            (Target::Session(id), _) => self.pick(id),
            (Target::Setting(key), _) => self.open_settings(Some(&key)),
            (Target::Tab(scope), _) => self.set_scope(scope),
            (Target::Theme(name), _) => {
                let done = if no_color() {
                    format!("theme {name} kept as ui.theme; NO_COLOR is set, so there is no colour")
                } else {
                    format!("theme {name} (kept as ui.theme)")
                };
                self.set_config("ui.theme", &name, &done);
            }
            (Target::NewShell, _) => self.spawn(Vec::new(), None, None),
            _ => {}
        }
    }

    /// What the prompt's text would do, checked on every keystroke and shown under it: `Err`
    /// is a problem (⏎ is refused until it's fixed), `Ok(Some)` a note. The daemon checks
    /// again; this only says it sooner, mirroring its rules from what the TUI already knows.
    pub(crate) fn prompt_check(
        &self,
        kind: &PromptKind,
        text: &str,
    ) -> Result<Option<String>, String> {
        let t = text.trim();
        let name = |t: &str| ptyro_core::names::problem(t).map_or(Ok(()), Err);
        match kind {
            PromptKind::Rename(id) => {
                let me = self.session(*id);
                let machine = me.and_then(|s| s.machine.as_deref());
                if t.is_empty() || me.is_some_and(|s| bare(machine, &s.name) == t) {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                // Unique per project (SPEC §2.3): another project's session may share it.
                let project = me.and_then(|s| s.project.clone());
                if self.sessions.iter().any(|s| {
                    s.id != *id
                        && s.machine.as_deref() == machine
                        && bare(machine, &s.name) == t
                        && s.project == project
                }) {
                    return Err(match project.as_deref().and_then(|p| self.project(p)) {
                        Some(p) => format!("a session named {t} exists in {}", p.slug),
                        None => format!("a session named {t} exists"),
                    });
                }
            }
            PromptKind::RenameWorkspace(old) => {
                let machine = self.workspace_machine(old);
                let old = bare(machine.as_deref(), old);
                if old == "main" {
                    return Err("the main workspace can't be renamed".into());
                }
                if t.is_empty() || t == old {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                if self.workspaces.iter().any(|w| w.name == on_machine(machine.as_deref(), t)) {
                    return Err(format!("workspace {t} exists"));
                }
            }
            // Unique among the project's worktrees (SPEC §2.3).
            PromptKind::RenameWorktree(id) => {
                let Some(wt) = self.worktree(id) else { return Ok(None) };
                if t.is_empty() || t == wt.name {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                if self
                    .worktrees
                    .iter()
                    .any(|w| w.id != wt.id && w.project == wt.project && w.name == t)
                {
                    return Err(format!("{}/{t} exists", wt.project_slug));
                }
            }
            PromptKind::RenameProject(id) => {
                let Some(p) = self.project(id) else { return Ok(None) };
                let machine = p.machine.as_deref();
                if t.is_empty() || t == bare(machine, &p.slug) {
                    return Ok(Some("unchanged".into()));
                }
                if let Some(p) = ptyro_core::names::slug_problem(t) {
                    return Err(p);
                }
                if self.projects.iter().any(|o| o.id != p.id && o.slug == on_machine(machine, t)) {
                    return Err(format!("a project named {t} exists"));
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn prompt_done(&mut self, text: String, kind: PromptKind) {
        match kind {
            PromptKind::Command(w) => {
                // Run through the daemon's shell, so pipes, quotes and $VARS work as typed;
                // nothing typed is a shell.
                let command = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let cwd =
                    if w.worktree.is_some() { std::path::PathBuf::new() } else { self.here() };
                self.spawn_spec(
                    SpawnSpec { command, worktree: w.worktree, cwd, ..SpawnSpec::default() },
                    w.split,
                );
            }
            PromptKind::KbFind => self.library_find(&text),
            kind @ (PromptKind::KbShow | PromptKind::KbForget) => self.library_typed(&kind, &text),
            PromptKind::ShellMove(id) => self.shell_move_typed(id, &text),
            PromptKind::ShellJoin(id) => self.window_join_typed(id, &text),
            PromptKind::ShellMatch(id) => {
                let re = text.trim().to_owned();
                if !re.is_empty() {
                    self.set_watch(id, Some(ptyro_core::session::Watch::Match { re }));
                }
            }
            PromptKind::Retitle(id) => {
                let title = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let done = if title.is_some() { "retitled" } else { "title cleared" };
                self.request(
                    Pending::Done(done.into()),
                    Request::Retitle { addr: id.full(), title, worktree: false },
                );
            }
            PromptKind::CliAsk(job) => self.cli_answer(*job, &text),
            PromptKind::RenameWorkspace(old) => {
                let machine = self.workspace_machine(&old);
                let new_name = on_machine(machine.as_deref(), text.trim());
                if !text.trim().is_empty() && new_name != old {
                    // The name changes here once the daemon has accepted it: it refuses `main`
                    // and bad names, and a rename that failed must not leave this TUI on a
                    // workspace that doesn't exist.
                    self.request(
                        Pending::WorkspaceRenamed(new_name.clone()),
                        Request::WorkspaceRename { name: old, new_name },
                    );
                }
            }
            PromptKind::RenameWorktree(id) => {
                let name = text.trim().to_owned();
                if !name.is_empty() && self.worktree(&id).is_some_and(|w| w.name != name) {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::WorktreeRename { addr: id, name },
                    );
                }
            }
            PromptKind::RenameProject(id) => {
                let name = text.trim().to_owned();
                if !name.is_empty()
                    && self
                        .project(&id)
                        .is_some_and(|p| bare(p.machine.as_deref(), &p.slug) != name)
                {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::ProjectRename { addr: id, name },
                    );
                }
            }
            PromptKind::WorkSource(w) => match work_source(&text) {
                Some((pr, issue)) => {
                    let project = w.project.clone().unwrap_or_default();
                    self.wizard_done(Wizard { pr, issue, ..w }, Target::NewWorktree(project));
                }
                None => self.toast_err("not a PR or issue: paste its GitHub URL, or `pr 12`"),
            },
            PromptKind::RetitleWorktree(id) => {
                let title = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let done = if title.is_some() { "retitled" } else { "title cleared" };
                self.request(
                    Pending::Done(done.into()),
                    Request::Retitle { addr: id, title, worktree: true },
                );
            }
            PromptKind::Broadcast(ids) => {
                if text.trim().is_empty() {
                    return;
                }
                for id in &ids {
                    let req = Request::SendText {
                        addr: id.full(),
                        text: text.clone(),
                        enter: true,
                        // Each gets it once it's ready (never typed into a dialog).
                        wait_ready_ms: Some(120_000),
                        once: None,
                    };
                    self.request(Pending::Done(String::new()), req);
                }
                self.toast(format!("sent to {} session(s), each once it's ready", ids.len()));
                self.marked.clear();
            }
            PromptKind::Rename(id) => {
                let name = text.trim().to_owned();
                let same =
                    self.session(id).is_some_and(|s| bare(s.machine.as_deref(), &s.name) == name);
                if !name.is_empty() && !same {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::Rename { addr: id.full(), name },
                    );
                }
            }
        }
    }

    // ── workspaces, projects, worktrees ─────────────────────────────────────

    pub fn tree(&self) -> tree::Inputs<'_> {
        tree::Inputs {
            workspaces: &self.workspaces,
            projects: &self.projects,
            worktrees: &self.worktrees,
            sessions: &self.sessions,
            collapsed: &self.collapsed,
            show: self.show,
            scope: self.scope_shown(),
            shells: self.config.shell.section,
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        self.tree().rows()
    }

    /// The workspace's sessions in tree order (collapsed ones included).
    pub fn ordered(&self) -> Vec<SessionId> {
        self.tree().sessions()
    }

    /// Visible session rows, in order: what `1`–`9` pick. SHELLS have their own numbers
    /// (`Alt-1…9`, SPEC §23.6), so they aren't counted.
    pub fn numbered(&self) -> Vec<SessionId> {
        self.numbered_from(&self.rows())
    }

    pub fn numbered_from(&self, rows: &[Row]) -> Vec<SessionId> {
        rows.iter()
            .filter_map(|r| match r {
                Row::Session(id) if !self.session(*id).is_some_and(|s| s.loose) => Some(*id),
                _ => None,
            })
            .collect()
    }

    pub fn worktree(&self, id: &str) -> Option<&WorktreeInfo> {
        self.worktrees.iter().find(|w| w.id == id)
    }

    /// The machine a workspace (by name) is mirrored from, if any.
    pub(super) fn workspace_machine(&self, name: &str) -> Option<String> {
        self.workspaces.iter().find(|w| w.name == name).and_then(|w| w.machine.clone())
    }

    pub fn project(&self, id: &str) -> Option<&ProjectInfo> {
        self.projects.iter().find(|p| p.id == id)
    }

    pub fn profile(&self, name: &str) -> Option<&ProfileInfo> {
        self.profiles.iter().find(|p| p.name == name)
    }

    pub fn profile_label(&self, name: &str) -> String {
        self.profile(name).map_or_else(|| name.to_owned(), |p| p.label.clone())
    }

    pub fn workspace_profile(&self) -> String {
        self.workspaces
            .iter()
            .find(|w| w.name == self.workspace)
            .map_or_else(|| ptyro_core::model::DEFAULT_PROFILE.into(), |w| w.profile.clone())
    }

    /// The worktree (and project) a new session would go in: the selected sidebar row's, else
    /// the focused session's, else the workspace's first project's main checkout.
    pub fn context(&self) -> (Option<String>, Option<String>) {
        if let Some(p) = &self.context_hint {
            return (Some(p.clone()), self.root_of(p));
        }
        if self.focus == Focus::Sidebar
            && let Some(r) = self.selected_row()
        {
            match &r {
                Row::Project(p) => {
                    let root = self
                        .worktrees
                        .iter()
                        .find(|w| w.project == *p && w.is_root)
                        .map(|w| w.id.clone());
                    return (Some(p.clone()), root);
                }
                Row::Worktree(w) => {
                    return (self.worktree(w).map(|x| x.project.clone()), Some(w.clone()));
                }
                Row::Session(id) | Row::Quick(id) => {
                    if let Some(s) = self.session(*id) {
                        return (s.project.clone(), s.worktree.clone());
                    }
                }
                // A workspace's header: its first project's main checkout.
                Row::Workspace(w) => {
                    let first = self.tree().project_ids_of(w).into_iter().next();
                    let root = first.as_deref().and_then(|p| self.root_of(p));
                    return (first, root);
                }
                Row::Group(_) | Row::Shells(_) | Row::ShellNew(_) => return (None, None),
            }
        }
        if let Some(s) = self.focused_session().and_then(|id| self.session(id)) {
            if s.project.is_some() {
                return (s.project.clone(), s.worktree.clone());
            }
            // A shell of SHELLS is nobody's worktree (SPEC §23.6): no project here.
            if s.loose {
                return (None, None);
            }
        }
        let first = self
            .tree()
            .project_ids_of(&self.workspace)
            .into_iter()
            .next()
            .or_else(|| self.tree().project_ids().into_iter().next());
        let root = first
            .as_ref()
            .and_then(|p| self.worktrees.iter().find(|w| w.project == *p && w.is_root))
            .map(|w| w.id.clone());
        (first, root)
    }

    /// `w` (MM1.B: every workspace is on screen): go to a workspace's header, unfolded, in the
    /// sidebar. The panes stay as they are.
    pub fn switch_workspace(&mut self, name: String) {
        self.collapsed.remove(&tree::fold_key(&name));
        self.focus = Focus::Sidebar;
        self.sidebar_zoom = false;
        if !self.sidebar {
            self.sidebar = true;
            self.view_changed();
        }
        let rows = self.rows_with(&Row::Workspace(name.clone()));
        match rows.iter().position(|r| *r == Row::Workspace(name.clone())) {
            Some(i) => self.set_sel(&rows, i),
            None => self.enter_workspace(name.clone()),
        }
        self.toast(format!("workspace {}", crate::ui::workspace_label(&name)));
    }

    /// Apply a loaded workspace view (or a fresh layout).
    pub fn apply_view(&mut self, view: Option<serde_json::Value>) {
        self.layout = Layout::default();
        self.panes = HashMap::from([(1, PaneState::default())]);
        self.focused = 1;
        self.zoom = false;
        self.drawer = None;
        self.kept = None;
        let ordered = self.ordered();
        let quick: Vec<SessionId> =
            self.sessions.iter().filter(|s| s.quick).map(|s| s.id).collect();
        if let Some(saved) = view.and_then(|v| serde_json::from_value::<SavedView>(v).ok()) {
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
                        .filter(|id| ordered.contains(id) || quick.contains(id));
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
            let known: Vec<SessionId> = ordered.iter().chain(&quick).copied().collect();
            self.restore_kept(saved.kept, &known);
        }
        self.settle_empty_panes(&ordered);
        self.sync();
    }
}
