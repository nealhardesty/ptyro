//! The new-session wizard, and the sidebar rows' actions and hints.

use super::*;

impl App {
    // ── the new-session wizard (SPEC §11.5, M3.13) ─────────────────────────

    /// Ask the daemon which profile a spawn there would get (shown in the wizard title).
    pub(crate) fn resolve_for(&mut self, w: &Wizard) {
        self.resolved = None;
        let target = w.worktree.clone().or_else(|| {
            w.project
                .as_ref()
                .and_then(|p| self.worktrees.iter().find(|x| x.project == *p && x.is_root))
                .map(|x| x.id.clone())
        });
        let spec = SpawnSpec {
            agent: w.agent.clone().filter(|a| !a.is_empty()),
            cwd: std::env::current_dir().unwrap_or_else(|_| "/".into()),
            workspace: self.workspace_for(target.as_deref(), None, None),
            worktree: target,
            ..SpawnSpec::default()
        };
        self.request(Pending::Resolved, Request::ProfileResolve { spec });
    }

    /// A workspace name to offer: a defined profile's without a workspace yet (`work`), else
    /// `workspace-2`, `-3`… (UX1.24).
    pub(crate) fn free_workspace_name(&self) -> String {
        let taken = |n: &str| self.workspaces.iter().any(|w| w.name == n);
        self.profiles
            .iter()
            .filter(|p| p.defined && p.name != ptyro_core::model::DEFAULT_PROFILE)
            .map(|p| p.name.clone())
            .find(|n| !taken(n))
            .unwrap_or_else(|| {
                (2..).map(|k| format!("workspace-{k}")).find(|n| !taken(n)).expect("infinite")
            })
    }

    /// A worktree name not taken in `project`: `want` (a slug of a prompt) or a friendly pair,
    /// with `-2`, `-3` when taken (UX1.24).
    pub fn free_worktree_name(&self, project: &str, want: Option<&str>) -> String {
        let taken = |n: &str| self.worktrees.iter().any(|w| w.project == project && w.name == n);
        match want {
            Some(n) if !taken(n) => n.to_owned(),
            Some(n) => (2..)
                .map(|k| ptyro_core::names::numbered(n, k))
                .find(|c| !taken(c))
                .expect("infinite"),
            None => ptyro_core::names::friendly(SessionId::new().seed(), taken),
        }
    }

    /// `n` (UX1.9): "what should it do?" in the context's project (or here).
    pub fn open_task(&mut self, split: Option<Dir>) {
        let (project, worktree) = self.context();
        let wizard = Wizard { project, worktree, split, ..Wizard::default() };
        self.resolve_for(&wizard);
        self.overlay =
            Some(Overlay::Task { text: String::new(), name: None, naming: false, wizard });
    }

    /// What the task box will make of what's typed: the name (an edited one, else a slug of the
    /// prompt, else a random one when the daemon picks), the agent, and where.
    pub fn task_plan(
        &self,
        text: &str,
        name: Option<&str>,
        w: &Wizard,
    ) -> (Option<String>, String, String) {
        let agent = ptyro_agents::default_agent(&self.config);
        // A PR or issue pasted in: a worktree on it (UX1.10).
        if let Some((pr, issue)) = work_source(text) {
            let slug = name.map(str::to_owned).or_else(|| pr.map(|n| format!("pr-{n}")));
            let place = match (pr, &issue) {
                (Some(n), _) => format!("PR #{n}'s branch, in a new worktree"),
                (None, Some(i)) => {
                    format!("a new worktree for issue {}", i.rsplit('/').next().unwrap_or(i))
                }
                _ => String::new(),
            };
            return (slug, agent, place);
        }
        let slug = name.map(str::to_owned).or_else(|| ptyro_core::names::from_text(text)).map(
            |n| match &w.project {
                Some(p) if name.is_none() => self.free_worktree_name(p, Some(&n)),
                _ => n,
            },
        );
        let place = match w.project.as_ref().and_then(|p| self.project(p)) {
            Some(p) => format!("new worktree in {}", p.slug),
            None => format!("here, {}", self.here().display()),
        };
        (slug, agent, place)
    }

    /// A key for `action` where the focus is: the sidebar's own (no prefix), else after the
    /// prefix.
    fn hint_key(&self, action: &str) -> Option<String> {
        if self.focus == Focus::Sidebar
            && let Some(k) = self.keymap.key_in(Table::Nav, action)
        {
            return Some(k);
        }
        self.keymap.key_for(action)
    }

    /// The status bar's hint for what's selected (UX1.16): what you'd most likely do next with
    /// it, and the key. `None` when there's nothing in particular.
    pub fn context_hint(&self) -> Option<String> {
        let row = match self.focus {
            Focus::Sidebar => self.selected_row()?,
            Focus::Pane if self.in_drawer() => Row::Quick(self.focused_session()?),
            Focus::Pane => Row::Session(self.focused_session()?),
        };
        let with = |action: &str, what: &str| self.hint_key(action).map(|k| format!("{k} {what}"));
        match row {
            Row::Session(id) => {
                let s = self.session(id)?;
                if s.state == ProcessState::Dormant {
                    return Some("⏎ resumes it".into());
                }
                if !s.state.is_live() {
                    let restart = if self.focus == Focus::Sidebar { "R" } else { "⏎" };
                    return Some(format!(
                        "{restart} restart · {}",
                        with("session.stop", "remove").unwrap_or_default()
                    ));
                }
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    return with("peek", "answer it");
                }
                if self.attention_order(false).iter().any(|a| *a != id) {
                    return with("attention.next", "who needs you");
                }
                None
            }
            Row::Worktree(_) => with("session.new", "start a task here"),
            // Its main checkout is gone (SPEC §10.1): find it, or forget it.
            Row::Project(id) if self.project_missing(&id) => {
                let p = self.project(&id)?;
                let what = match &p.moved_to {
                    Some(to) => format!("moved to {}? ", to.display()),
                    None => "its directory is gone: ".into(),
                };
                Some(format!(
                    "{what}{}",
                    with("row.menu", "move it, or forget it").unwrap_or_default()
                ))
            }
            Row::Project(_) => with("worktree.new", "new worktree"),
            Row::Shells(_) => Some(match with("shells.new", "a new shell") {
                Some(l) => format!("⏎ fold · {l} · {} jumps", self.shells_jump_hint()),
                None => "⏎ fold".into(),
            }),
            Row::ShellNew(_) => Some("⏎ start a shell here".into()),
            // A quick terminal (UX1.25): the key that shows or hides it.
            Row::Quick(id) => {
                let s = self.session(id)?;
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    return with("peek", "answer it");
                }
                if self.focus == Focus::Pane {
                    return self.quick_key().map(|k| format!("{k} hide it"));
                }
                let open = self.drawer_session() == Some(id) || self.quick_panel(id).is_some();
                Some(format!("⏎ {} it", if open { "hide" } else { "show" }))
            }
            // A workspace on another machine that isn't reachable says why, and what to do.
            Row::Workspace(w) => match self.machine_of_name(&w) {
                Some(m) if m.state != ptyro_core::model::MachineState::Online => Some(
                    m.fix.clone().unwrap_or_else(|| format!("{} is {}", m.name, m.state.label())),
                ),
                _ => with("session.new", "start a task here"),
            },
            Row::Group(_) => None,
        }
    }

    /// The UX1.21 actions done here rather than through the CLI.
    pub(super) fn native_extra(&mut self, action: &str) {
        let (project, wt) = self.context();
        let worktree = wt.as_deref().and_then(|w| self.worktree(w)).cloned();
        let need_wt = |me: &mut Self| {
            me.toast_offer("pick a worktree first", false, run_offer("make one", "worktree.new"))
        };
        match action {
            "project.remove" | "project.rename" | "project.untrust" | "project.pin"
            | "project.unpin" | "project.leave" | "project.workspaces" | "project.move" => {
                let Some(p) = project.and_then(|p| self.project(&p).cloned()) else {
                    self.pick_project(None);
                    return;
                };
                match action {
                    "project.remove" => {
                        self.overlay = Some(Overlay::Confirm {
                            text: format!(
                                "Forget project {}? {} [y/N]",
                                p.slug,
                                ptyro_core::removal::PROJECT
                            ),
                            action: Confirmed::Forget(p.id),
                        });
                    }
                    "project.rename" => {
                        self.overlay = Some(Overlay::Prompt {
                            title: format!(
                                "Rename project {} (its address: {}/name finds its worktrees)",
                                p.slug, p.slug
                            ),
                            text: bare(p.machine.as_deref(), &p.slug).to_owned(),
                            kind: PromptKind::RenameProject(p.id),
                        });
                    }
                    "project.untrust" => self.request(
                        Pending::Done("scripts no longer trusted".into()),
                        Request::ProjectUntrust { addr: p.id },
                    ),
                    "project.unpin" => self.request(
                        Pending::Done("unpinned".into()),
                        Request::ProjectPin { addr: p.id, profile: None },
                    ),
                    "project.workspaces" => self.open_project_workspaces(&p),
                    "project.move" => self.open_project_move(&p),
                    "project.leave" => self.request(
                        Pending::Done(format!("{} left {}", p.slug, self.workspace)),
                        Request::WorkspaceMember {
                            name: self.workspace.clone(),
                            project: p.id,
                            remove: true,
                        },
                    ),
                    _ => {
                        let items = self
                            .profiles
                            .iter()
                            .map(|x| Item {
                                label: x.name.clone(),
                                detail: x.label.clone(),
                                key: None,
                                target: Target::Path(x.name.clone().into()),
                            })
                            .collect();
                        self.overlay = Some(Overlay::Picker {
                            palette: Palette::new(
                                format!("Pin {} to which profile?", p.slug),
                                items,
                            ),
                            purpose: Purpose::Pin(p.id),
                        });
                    }
                }
            }
            "worktree.rename" => match worktree {
                // The main checkout's name is always @root: only its title changes.
                Some(w) if w.is_root => self.open_retitle_worktree(&w.id),
                Some(w) => {
                    self.overlay = Some(Overlay::Prompt {
                        title: format!(
                            "Rename {}: its name, the address; branch and directory stay (C-t: its title, what people read)",
                            w.qualified()
                        ),
                        text: w.name.clone(),
                        kind: PromptKind::RenameWorktree(w.id),
                    });
                }
                None => need_wt(self),
            },
            "workspace.rename" => {
                let machine = self.workspace_machine(&self.workspace);
                self.overlay = Some(Overlay::Prompt {
                    title: format!("Rename workspace {}", self.workspace),
                    text: bare(machine.as_deref(), &self.workspace).to_owned(),
                    kind: PromptKind::RenameWorkspace(self.workspace.clone()),
                });
            }
            "workspace.remove" => {
                let name = self.workspace.clone();
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Remove workspace {name}? {} [y/N]",
                        ptyro_core::removal::WORKSPACE
                    ),
                    action: Confirmed::Send(
                        Box::new(Request::WorkspaceRemove { name }),
                        "workspace removed".into(),
                    ),
                });
            }
            // Every option `ptyro profile new` takes, on one screen (SPEC §11.5a).
            "profile.new" => self.open_profile_form("", None),
            // The CLI's creating commands, every option on one screen (SPEC §11.5a).
            "remote.pair" => self.open_pair_form(),
            "workspace.profile" => {
                let items = self
                    .profiles
                    .iter()
                    .map(|x| Item {
                        label: x.name.clone(),
                        detail: x.label.clone(),
                        key: None,
                        target: Target::Path(x.name.clone().into()),
                    })
                    .collect();
                self.overlay = Some(Overlay::Picker {
                    palette: Palette::new(
                        format!("Workspace {} runs as which profile?", self.workspace),
                        items,
                    ),
                    purpose: Purpose::WorkspaceProfile,
                });
            }
            "workspace.notify" => {
                let items = [
                    ("all", "notify for everything"),
                    ("badge", "only a badge in the status bar"),
                    ("mute", "nothing"),
                ]
                .iter()
                .map(|(n, d)| Item {
                    label: (*n).into(),
                    detail: (*d).into(),
                    key: None,
                    target: Target::Path((*n).into()),
                })
                .collect();
                self.overlay = Some(Overlay::Picker {
                    palette: Palette::new(
                        format!("How does {} notify you?", self.workspace),
                        items,
                    ),
                    purpose: Purpose::WorkspaceNotify,
                });
            }
            "workspace.mute" | "project.mute" => {
                let target = if action == "workspace.mute" {
                    Some(format!("workspace:{}", self.workspace))
                } else {
                    project.and_then(|p| self.project(&p).map(|p| format!("project:{}", p.slug)))
                };
                match target {
                    Some(target) => self.request(
                        Pending::Done("muted for 1h (rows still show what wants you)".into()),
                        Request::Mute { target, minutes: Some(60), unmute: false },
                    ),
                    None => self.pick_project(None),
                }
            }
            other => self.toast(format!("{other}: not available yet")),
        }
    }

    /// The actions that apply to a row (UX1.15), for its menu: a session's, a worktree's, a
    /// project's. Only what makes sense now (a stopped session restarts, a live one stops).
    pub fn row_actions(&self, row: &Row) -> Vec<&'static str> {
        match row {
            Row::Session(id) => {
                let Some(s) = self.session(*id) else { return Vec::new() };
                let mut v = vec!["peek"];
                if s.state == ProcessState::Dormant {
                    v.push("session.resume");
                } else if !s.state.is_live() {
                    v.push("session.restart");
                }
                v.extend(["session.rename", "session.explain", "session.events"]);
                if s.kind == SessionKind::Agent && s.state.is_live() {
                    v.extend(["session.hibernate", "session.mute"]);
                }
                if !s.private {
                    v.push("session.private");
                }
                if s.kind == SessionKind::Agent {
                    v.push("kb.history");
                }
                if s.worktree.is_some() {
                    v.extend(["worktree.open", "script.run", "script.pick"]);
                }
                // SHELLS (SPEC §23.8): its number, a watch, back into a worktree; or there.
                if s.loose {
                    v.extend(["shells.move", "shells.watch", "shells.adopt"]);
                    // Its window (SPEC §23.17): out to a number of its own, or into another.
                    if s.layout.is_some() {
                        v.push("shells.break");
                    }
                    v.push("shells.join");
                } else if !s.quick && s.machine.is_none() {
                    v.push("shells.loose");
                }
                v.push("pane.split_right");
                if crate::tab::plan(crate::tab::Place::Tab, "", None, &crate::tab::here()).is_ok() {
                    v.extend(["session.tab", "session.pane"]);
                }
                if s.state.is_live() {
                    v.extend(["session.stop", "session.kill"]);
                }
                v.push("session.remove");
                v
            }
            Row::Worktree(w) => {
                let root = self.worktree(w).is_some_and(|w| w.is_root);
                let mut v =
                    vec!["session.new", "session.again", "shell.new", "shell.drawer", "shell.pane"];
                v.extend(["worktree.open", "script.run", "script.pick", "worktree.rename"]);
                v.push("kb.history");
                if !root {
                    v.push("worktree.remove");
                }
                v
            }
            // One whose main checkout is gone leads with finding it, or forgetting it (SPEC §10.1).
            Row::Project(id) if self.project_missing(id) => vec![
                "project.move",
                "project.remove",
                "project.show",
                "project.workspaces",
                "project.leave",
                "project.rename",
            ],
            Row::Project(_) => vec![
                "session.new",
                "session.again",
                "worktree.new",
                "shell.new",
                "shell.drawer",
                "shell.pane",
                "project.trust",
                "project.workspaces",
                "project.rename",
                "script.pick",
                "worktree.open",
                "project.move",
                "project.leave",
                "project.remove",
                "kb.history",
            ],
            // A quick terminal (UX1.25): show or hide it, and what a shell offers.
            Row::Quick(id) => {
                let Some(s) = self.session(*id) else { return Vec::new() };
                let mut v = vec!["shell.drawer", "shell.pane", "shell.new"];
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    v.push("peek");
                }
                v.extend(["session.rename", "session.explain", "session.stop"]);
                v
            }
            // A workspace (MM1.B): start something in it, set it up; another machine's adds what
            // its link can do.
            Row::Workspace(w) => {
                let mut v = vec!["session.new", "session.again", "worktree.new", "project.add"];
                v.push("project.clone");
                if let Some(m) = self.machine_of_name(w) {
                    if m.state != ptyro_core::model::MachineState::Online {
                        v.insert(0, "machine.retry");
                    }
                    // On an older ptyro than this TUI's daemon: offered first (SPEC §24.8).
                    let ours = self.client.as_ref().map(|c| c.daemon_version.clone());
                    if let (Some(theirs), Some(ours)) = (m.version.as_deref(), ours)
                        && crate::restart::newer(&ours, theirs)
                    {
                        v.insert(0, "machine.update");
                    }
                    v.extend(["machine.hide", "machine.remove"]);
                } else {
                    v.extend(["workspace.rename", "workspace.profile", "workspace.notify"]);
                }
                v.extend(["machine.add", "machine.list"]);
                v
            }
            Row::Shells(_) | Row::ShellNew(_) => {
                vec!["shells.new", "shells.scratch", "shells.menu"]
            }
            Row::Group(_) => Vec::new(),
        }
    }

    /// `.` / right-click (UX1.15): the row's actions, with their keys. In the pane, the focused
    /// session's.
    pub(super) fn open_row_menu(&mut self) {
        let row = match (self.focus, self.selected_row(), self.focused_session()) {
            (Focus::Sidebar, Some(r), _) => r,
            (_, _, Some(id)) if self.in_drawer() => Row::Quick(id),
            (_, _, Some(id)) => Row::Session(id),
            _ => {
                self.toast_offer(
                    "nothing here yet",
                    false,
                    run_offer("start a task", "session.new"),
                );
                return;
            }
        };
        let title = match &row {
            Row::Session(id) => self.session(*id).map(|s| format!("Session {}", s.name)),
            Row::Quick(_) => Some("Quick terminal".into()),
            Row::Worktree(w) => self.worktree(w).map(|w| format!("Worktree {}", w.qualified())),
            Row::Project(p) => self.project(p).map(|p| format!("Project {}", p.slug)),
            Row::Workspace(w) => Some(format!("Workspace {}", crate::ui::workspace_label(w))),
            Row::Shells(_) | Row::ShellNew(_) => Some("Shells".into()),
            Row::Group(_) => None,
        };
        let items: Vec<Item> = self
            .row_actions(&row)
            .into_iter()
            .filter_map(|a| keymap::spec(a))
            .map(|a| Item {
                label: a.id.into(),
                detail: a.desc.into(),
                key: self.keymap.key_for(a.id),
                target: Target::Action(Command { action: a.id, arg: None }),
            })
            .collect();
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title.unwrap_or_else(|| "Actions".into()), items),
            purpose: Purpose::RowMenu(row),
        });
    }

    /// The task box's ⏎: the default agent on the prompt, in a new worktree named after it (or
    /// here, with no project). Nothing typed: today's fast path, a random name.
    pub(crate) fn start_task(&mut self, text: String, name: Option<String>, w: Wizard) {
        let text = text.trim().to_owned();
        // The task is left in the agent's input box unless `ui.first_prompt` says send.
        let w = Wizard {
            draft: self.config.ui.first_prompt == ptyro_core::config::FirstPrompt::Draft,
            ..w
        };
        let (slug, agent, _) = self.task_plan(&text, name.as_deref(), &w);
        if let (Some((pr, issue)), Some(p)) = (work_source(&text), w.project.clone()) {
            // The issue's text becomes the prompt (the daemon's); a PR's agent starts on its branch.
            let w = Wizard { agent: Some(agent), name: slug, pr, issue, ..w };
            self.wizard_done(w, Target::NewWorktree(p));
            return;
        }
        let prompt = (!text.is_empty()).then_some(text);
        let w = Wizard { agent: Some(agent), name: slug, prompt, ..w };
        match w.project.clone() {
            Some(p) => self.wizard_done(w, Target::NewWorktree(p)),
            None => self.start_in(w, None),
        }
    }

    pub(super) fn task_key(
        &mut self,
        key: KeyEvent,
        mut text: String,
        mut name: Option<String>,
        mut naming: bool,
        w: Wizard,
    ) {
        let ctrl = key.mods.has(Mods::CTRL);
        match key.code {
            KeyCode::Esc => return,
            // A new line in what it should do; a name stays one word.
            _ if is_newline_key(&key) => {
                if !naming {
                    text.push('\n');
                }
            }
            KeyCode::Enter => {
                if let Some(n) = name.as_deref().filter(|n| !n.is_empty())
                    && let Some(e) = ptyro_core::names::problem(n)
                {
                    self.toast_err(format!("name: {e}"));
                } else {
                    self.start_task(text, name.filter(|n| !n.is_empty()), w);
                    return;
                }
            }
            // Every option on one form (SPEC §11.5a), what was typed carried along.
            KeyCode::Char { c: 'o' } if ctrl => {
                let prompt = (!text.trim().is_empty()).then(|| text.trim().to_owned());
                self.open_session_form(Wizard {
                    prompt,
                    name: name.filter(|n| !n.is_empty()),
                    ..w
                });
                return;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                naming = !naming;
                if naming && name.is_none() {
                    name = self.task_plan(&text, None, &w).0;
                }
            }
            KeyCode::Char { c: 'u' } if ctrl => {
                if naming {
                    name = Some(String::new());
                } else {
                    text.clear();
                }
            }
            KeyCode::Backspace => {
                if naming {
                    name.get_or_insert_with(String::new).pop();
                } else {
                    text.pop();
                }
            }
            KeyCode::Char { c } if !ctrl => {
                if naming {
                    let n = name.get_or_insert_with(String::new);
                    n.push(c);
                    *n = ptyro_core::names::typed(n);
                } else {
                    text.push(c);
                }
            }
            _ => {}
        }
        self.overlay = Some(Overlay::Task { text, name, naming, wizard: w });
    }

    /// Step two: where, fewest keystrokes first: the current project's main checkout, the
    /// worktree in context, its others, then a new worktree of it; then the other projects'
    /// worktrees. With no project, after "here", adding one (then a new worktree in it).
    pub(super) fn open_targets(&mut self, w: Wizard) {
        let mut items = Vec::new();
        let project = w.project.as_ref().and_then(|p| self.project(p)).cloned();
        let mut wts: Vec<&WorktreeInfo> = self
            .worktrees
            .iter()
            .filter(|x| {
                x.state == WorktreeState::Ready && self.tree().project_ids().contains(&x.project)
            })
            .collect();
        wts.sort_by_key(|x| {
            (Some(&x.project) != w.project.as_ref(), !x.is_root, Some(&x.id) != w.worktree.as_ref())
        });
        let mut new_wt = project.map(|p| Item {
            label: format!("+ new worktree in {}", p.slug),
            detail: "an isolated checkout on a new branch, random name".into(),
            key: None,
            target: Target::NewWorktree(p.id.clone()),
        });
        let has_project = new_wt.is_some();
        for x in wts {
            // The new worktree sits after the project's own worktrees.
            if Some(&x.project) != w.project.as_ref() {
                items.extend(new_wt.take());
            }
            let branch = x.branch.clone().unwrap_or_default();
            items.push(Item {
                label: x.qualified(),
                detail: branch,
                key: None,
                target: Target::Worktree(x.id.clone()),
            });
        }
        items.extend(new_wt.take());
        // Where else the work can come from (UX1.10).
        if has_project {
            items.push(Item {
                label: "+ from a PR or an issue…".into(),
                detail: "paste its URL, or its number".into(),
                key: None,
                target: Target::Action(Command { action: "wizard.from", arg: None }),
            });
            items.push(Item {
                label: "+ on an existing branch…".into(),
                detail: "a branch without a worktree, local or the remote's".into(),
                key: None,
                target: Target::Action(Command { action: "wizard.branch", arg: None }),
            });
        }
        let here = self.here().display().to_string();
        items.push(Item { label: "here".into(), detail: here, key: None, target: Target::Here });
        if !has_project {
            items.push(Item {
                label: "+ add a project…".into(),
                detail: "pick a repository, then start in a new worktree of it".into(),
                key: None,
                target: Target::AddProject,
            });
        }
        let title = wizard_title(&w, &self.projects, &self.worktrees, self.resolved.as_deref());
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title, items),
            purpose: Purpose::Target(w),
        });
    }

    pub(super) fn prompt_command(&mut self, w: Wizard) {
        let place = w
            .worktree
            .as_ref()
            .and_then(|x| self.worktree(x))
            .map(|x| format!(" in {}", x.qualified()))
            .unwrap_or_default();
        self.overlay = Some(Overlay::Prompt {
            title: format!("New session{place} — command (empty: your shell)"),
            text: String::new(),
            kind: PromptKind::Command(w),
        });
    }

    /// Wizard finished: start it.
    pub(crate) fn wizard_done(&mut self, w: Wizard, target: Target) {
        match target {
            Target::NewWorktree(project) => {
                let spec = worktree_spec(&w, &project);
                let req = Request::ProjectScripts { addr: project, worktree: None };
                self.request(Pending::PreCreate(Box::new(spec), w.split), req);
            }
            Target::Worktree(id) => self.start_in(w, Some(id)),
            Target::Here => self.start_in(w, None),
            _ => {}
        }
    }

    pub(crate) fn start_in(&mut self, w: Wizard, worktree: Option<String>) {
        match w.agent.as_deref() {
            // The form gave the command line: run it; else ask for one.
            Some("@command") if w.command.is_some() => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                let spec = SpawnSpec {
                    command: w.command.clone(),
                    worktree,
                    cwd,
                    profile: w.profile.clone(),
                    name: w.name.clone().filter(|n| !n.is_empty()),
                    title: w.title.clone(),
                    private: w.private,
                    ..SpawnSpec::default()
                };
                self.spawn_spec(spec, w.split);
            }
            Some("@command") => self.prompt_command(Wizard { worktree, ..w }),
            Some("@shell") | None => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                let spec = SpawnSpec {
                    cwd,
                    worktree,
                    profile: w.profile.clone(),
                    name: w.name.clone().filter(|n| !n.is_empty()),
                    title: w.title.clone(),
                    private: w.private,
                    ..SpawnSpec::default()
                };
                self.spawn_spec(spec, w.split);
            }
            Some(a) => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                self.spawn_spec(
                    SpawnSpec {
                        agent: Some(a.to_owned()),
                        cwd,
                        worktree,
                        prompt: w.prompt.clone(),
                        draft: w.draft,
                        title: w.title.clone().or_else(|| w.prompt.clone()),
                        name: w.name.clone().filter(|n| !n.is_empty()),
                        profile: w.profile.clone(),
                        private: w.private,
                        ..SpawnSpec::default()
                    },
                    w.split,
                );
            }
        }
    }
}
