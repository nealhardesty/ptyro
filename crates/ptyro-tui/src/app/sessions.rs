//! Showing sessions in panes, and what is typed into them.

use super::*;

impl App {
    // ── showing sessions ────────────────────────────────────────────────────

    /// Show `id`: in a new split when one is asked for, else without a split (UX3.1, `place`):
    /// where it shows already, in the kept layout that has it, or full sized (the split it
    /// replaces is kept). For something new: a session just started, a tool.
    pub fn show(&mut self, id: SessionId, split: Option<Dir>) {
        self.show_in(id, split, false);
    }

    /// Show a session you picked (the sidebar, `/`, `1`–`9`, `j`/`k`): as [`Self::show`], but
    /// in a split it takes the focused pane instead of the whole screen (`place_picked`).
    pub fn pick(&mut self, id: SessionId) {
        self.show_in(id, None, true);
    }

    fn show_in(&mut self, id: SessionId, split: Option<Dir>, picked: bool) {
        // A session shown takes the place of the Library or Home, which `session.last` brings
        // back; shown from the panes, it ends a way back to them.
        if self.over.is_some() {
            self.set_over_aside();
        } else {
            self.drop_over_aside();
        }
        let pane = match split {
            // The drawer hangs from its host: splitting it would nest a pane inside it.
            Some(_) if self.drawer.is_some_and(|d| d.pane == self.focused) => {
                self.toast_err("the drawer can't be split: focus another pane first");
                return;
            }
            Some(dir) => match self.layout.split(self.focused, dir) {
                Some(p) => {
                    self.panes.insert(p, PaneState::default());
                    self.zoom = false;
                    p
                }
                // Not shown in the pane that has a session already: that one stays as it is.
                None => {
                    self.toast_err(format!(
                        "at most {} panes: close one to open another (it is in the sidebar)",
                        crate::layout::MAX_PANES
                    ));
                    return;
                }
            },
            None if picked => self.place_picked(id),
            None => self.place(id),
        };
        let p = self.panes.entry(pane).or_default();
        if p.session != Some(id) {
            // (An empty pane keeps the way back it was given: the session before a split went.)
            p.last = p.session.or(p.last).filter(|l| *l != id);
            p.session = Some(id);
            p.copy = None;
        }
        self.focused = pane;
        self.focus = Focus::Pane;
        self.sidebar_zoom = false;
        // A session from another workspace brings its workspace along.
        if let Some(s) = self.session(id).cloned()
            && !self.ordered().contains(&id)
        {
            let ws = self.home_of(&s);
            if ws != self.workspace {
                self.workspace = ws;
            }
        }
        self.reveal(id);
        self.view_changed();
    }

    pub(super) fn cycle(&mut self, step: isize) {
        let ordered = self.ordered();
        if ordered.is_empty() {
            return;
        }
        let n = ordered.len() as isize;
        let cur = self.focused_session().and_then(|id| ordered.iter().position(|s| *s == id));
        let next = cur.map_or(0, |c| ((c as isize + step).rem_euclid(n)) as usize);
        self.pick(ordered[next]);
    }

    /// Move the sidebar selection, skipping group labels.
    pub(super) fn nav_move(&mut self, to: usize) {
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        let to = to.min(rows.len() - 1);
        let forward = to >= self.sel_index(&rows);
        let mut i = to;
        while !rows[i].selectable() {
            i = if forward { i + 1 } else { i.wrapping_sub(1) };
            if i >= rows.len() {
                return;
            }
        }
        self.set_sel(&rows, i);
    }

    /// The selected row's index in `rows`: where it is now, else the nearest selectable row to
    /// where it was.
    pub fn sel_index(&self, rows: &[Row]) -> usize {
        anchor_index(rows, self.sidebar_row.as_ref(), self.sidebar_sel)
    }

    pub(crate) fn selected_row(&self) -> Option<Row> {
        let rows = self.rows();
        rows.get(self.sel_index(&rows)).cloned()
    }

    pub(crate) fn set_sel(&mut self, rows: &[Row], i: usize) {
        self.sidebar_sel = i;
        self.sidebar_row = rows.get(i).cloned();
        if self.focus == Focus::Sidebar
            && let Some(w) = tree::Inputs::workspace_of(rows, i)
        {
            self.enter_workspace(w);
        }
    }

    /// The workspace you're in (MM1.B: all are on screen at once) is the selected row's in the
    /// sidebar, else the focused session's: what `n`, quick new, the status bar and new
    /// workspace-wide things go by.
    pub(crate) fn enter_workspace(&mut self, w: String) {
        if w != self.workspace {
            self.workspace = w;
            self.view_dirty_since.get_or_insert_with(Instant::now);
            self.refresh_again();
        }
    }

    /// After the focus moved to a pane: its session's workspace.
    pub(super) fn follow_focused_workspace(&mut self) {
        if self.focus == Focus::Pane
            && let Some(s) = self.focused_session().and_then(|id| self.session(id))
        {
            let w = self.tree().home(s);
            self.enter_workspace(w);
        }
    }

    // ── terminal input ──────────────────────────────────────────────────────

    pub fn on_key(&mut self, ck: &crossterm::event::KeyEvent) {
        // Not every key goes through `run` (the Library's, an overlay's pick): whatever it shows
        // tucks the drawer away too.
        let before = self.quick_stance();
        self.key_event(ck);
        self.tuck_away(before);
    }

    fn key_event(&mut self, ck: &crossterm::event::KeyEvent) {
        self.last_input = Instant::now();
        self.dirty = true;
        let Some(key) = crate::keys::key(ck) else { return };
        if key.kind == ptyro_core::input::KeyKind::Release {
            // Releases only matter to the program (kitty REPORT_EVENT_TYPES).
            if self.overlay.is_none()
                && !self.prefix
                && self.focus == Focus::Pane
                && !self.in_copy()
            {
                self.forward(InputEvent::Key { key });
            }
            return;
        }
        self.learn_alt(key);
        if self.first_run.is_some() && !self.prefix && !self.keymap.is_prefix(key) {
            self.first_run_key(key);
            return;
        }
        if self.overlay.is_some() {
            // The prefix always works: it closes whatever is open and starts a command.
            if self.keymap.is_prefix(key)
                && !matches!(self.overlay, Some(Overlay::Prompt { .. } | Overlay::Form(_)))
            {
                self.overlay = None;
                self.start_prefix(key);
                return;
            }
            // A prefix still waiting when the overlay came up (a dialog an event opened) must
            // not turn the overlay's closing key into a command afterwards.
            self.prefix = false;
            self.overlay_key(key);
            return;
        }
        // The Library or Home has the keyboard while the panes have focus (the sidebar keeps its
        // own).
        if self.over.is_some() && !self.prefix && self.focus == Focus::Pane && !self.full_view() {
            if self.keymap.is_prefix(key) {
                self.start_prefix(key);
            } else if let Some(cmd) = self.keymap.lookup(Table::Global, key).cloned() {
                // Global keys (`Alt-1`…, shells) mean anywhere, a search being typed included.
                self.run(&cmd);
            } else {
                self.over_key(key);
            }
            return;
        }
        if self.prefix {
            self.prefix = false;
            match self.keymap.lookup(Table::Prefix, key).cloned() {
                Some(cmd) => self.run(&cmd),
                None if key.code == KeyCode::Esc => {}
                None => self.toast_offer(
                    format!(
                        "{} {}: not bound",
                        ptyro_core::config::key_label(&self.keymap.prefix),
                        ptyro_core::config::key_label(&keymap::normalize(key))
                    ),
                    false,
                    run_offer("list the keys", "help"),
                ),
            }
            return;
        }
        if self.keymap.is_prefix(key) {
            self.start_prefix(key);
            return;
        }
        if let Some(cmd) = self.keymap.lookup(Table::Global, key).cloned() {
            self.run(&cmd);
            return;
        }
        // (With the sidebar focused, the sidebar's keys: copy mode waits in its pane.)
        if self.focus == Focus::Pane && self.in_copy() {
            self.copy_key(key);
            return;
        }
        if self.focus == Focus::Sidebar {
            if let Some(cmd) = self.keymap.lookup(Table::Nav, key).cloned() {
                self.run(&cmd);
            }
            return;
        }
        // An exited pane offers Enter to restart; a dormant one, to resume.
        if let Some(id) = self.focused_session()
            && let Some(state) =
                self.session(id).map(|s| s.state.clone()).filter(|st| !st.is_live())
        {
            if key.code == KeyCode::Enter {
                let req = if state == ProcessState::Dormant {
                    Request::Resume { addr: id.full() }
                } else {
                    Request::Restart { addr: id.full() }
                };
                self.request(Pending::Done(String::new()), req);
            }
            return;
        }
        self.forward(InputEvent::Key { key });
    }

    /// A full-screen view (the first run) is drawn over the panes:
    /// the mouse and pastes are not for what is hidden under it.
    pub(super) fn full_view(&self) -> bool {
        self.first_run.is_some()
    }

    pub fn on_paste(&mut self, text: String) {
        self.last_input = Instant::now();
        // Into the box that's open, new lines kept where it takes several (UX1.26); never on
        // to the session behind it.
        let lines = text.replace("\r\n", "\n").replace('\r', "\n");
        let flat = || lines.replace('\n', " ");
        let (full, copying) = (self.full_view(), self.in_copy());
        match &mut self.overlay {
            Some(Overlay::Prompt { text: t, kind, .. }) => {
                t.push_str(&if kind.multiline() { lines.clone() } else { flat() });
                *t = kind.fit(t);
            }
            Some(Overlay::Task { text: t, name, naming, .. }) => {
                if *naming {
                    let n = name.get_or_insert_with(String::new);
                    n.push_str(&flat());
                    *n = ptyro_core::names::typed(n);
                } else {
                    t.push_str(&lines);
                }
            }
            Some(Overlay::Peek { reply, .. }) => reply.push_str(&lines),
            Some(Overlay::Settings(p)) => p.paste(&text),
            Some(Overlay::Form(form)) => form.paste(&text),
            Some(Overlay::Picker { palette, .. }) => palette.paste(&text),
            Some(Overlay::Help { filter, scroll }) => {
                filter.push_str(&flat());
                *scroll = 0;
            }
            Some(_) => {}
            None if full => {}
            None if self.over.is_some() && self.focus == Focus::Pane => {
                self.over_paste(&lines);
                return;
            }
            None if copying => {}
            None => {
                self.forward(InputEvent::Paste { text });
                return;
            }
        }
        self.dirty = true;
    }

    pub fn on_focus(&mut self, gained: bool) {
        self.forward(InputEvent::Focus { gained });
        self.terminal_focused = gained;
        self.sync();
    }

    pub(super) fn in_copy(&self) -> bool {
        self.panes.get(&self.focused).is_some_and(|p| p.copy.is_some())
    }

    /// Send input to the focused session (never in view-only mode).
    pub(super) fn forward(&self, event: InputEvent) {
        if self.opts.view_only || self.focus != Focus::Pane {
            return;
        }
        if let Some(id) = self.focused_session()
            && self.session(id).is_some_and(|s| s.state.is_live())
        {
            self.send(ClientMsg::Input { session: id, event });
        }
    }

    pub fn on_resize(&mut self, w: u16, h: u16) {
        self.area = Rect::new(0, 0, w, h);
        self.sync();
    }
}
