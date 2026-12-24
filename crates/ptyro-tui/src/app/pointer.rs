//! Copy mode and the mouse.

use super::*;

impl App {
    // ── copy mode ───────────────────────────────────────────────────────────

    pub(super) fn enter_copy(&mut self, then: CopyStart) {
        let pane = self.focused;
        let Some(id) = self.panes.get(&pane).and_then(|p| p.session) else { return };
        if let Some(p) = self.panes.get_mut(&pane) {
            if p.loading {
                return;
            }
            p.loading = true;
        }
        self.request(
            Pending::Scrollback { pane, session: id, then },
            Request::ReadScrollback { addr: id.full(), lines: None, view: Default::default() },
        );
    }

    pub(super) fn start_copy(&mut self, pane: PaneId, doc: &ScrollbackDoc, then: CopyStart) {
        // A drag let go of before the scrollback arrived selects nothing: entering copy mode
        // now would leave a selection nobody is dragging.
        if matches!(then, CopyStart::Drag { .. })
            && !matches!(self.drag, Some(Drag::Select { pane: p, .. }) if p == pane)
        {
            if let Some(p) = self.panes.get_mut(&pane) {
                p.loading = false;
            }
            return;
        }
        let height = self
            .pane_rects()
            .iter()
            .find(|(p, _)| *p == pane)
            .map_or(doc.size.rows as usize, |(_, r)| self.inner(*r).height as usize);
        let Some(p) = self.panes.get_mut(&pane) else { return };
        p.loading = false;
        let mut c = CopyMode::new(doc, height);
        match then {
            CopyStart::Keys { page_up: true } => c.scroll(-(height as isize)),
            CopyStart::Keys { page_up: false } => {}
            CopyStart::Wheel(n) => c.scroll(-(n as isize)),
            CopyStart::Drag { x, y } => {
                // The same base the rest of the drag uses (`top` follows the live screen's pan).
                let anchor = Pos { row: c.top + y as usize, col: x as usize };
                c.select_from(anchor, SelMode::Char);
                c.move_cursor(anchor);
            }
        }
        p.copy = Some(c);
        self.dirty = true;
    }

    pub(super) fn copy_key(&mut self, key: KeyEvent) {
        if let Some((pending, req)) = self.copy_key_ask(key) {
            self.request(pending, req);
        }
    }

    /// A key in copy mode, and what it asks the daemon for: the deep `gg`'s older lines, or
    /// `Tab`'s other history (SPEC §5.4a).
    pub(super) fn copy_key_ask(&mut self, key: KeyEvent) -> Option<(Pending, Request)> {
        let pane = self.focused;
        let p = self.panes.get_mut(&pane)?;
        let id = p.session;
        let c = p.copy.as_mut()?;
        let source = c.source;
        match c.key(key) {
            CopyOutcome::Stay => None,
            // The same history as shown, longer: never `Auto`, which could pick the other.
            CopyOutcome::MoreHistory => id.map(|id| {
                let view = crate::copy::view_of(source);
                let req = Request::ReadScrollback { addr: id.full(), lines: Some(1_000_000), view };
                (Pending::DeepScrollback(pane, id), req)
            }),
            // The current copy mode stays until the other arrives, and stays if the daemon says
            // there is none (its words, as a toast).
            CopyOutcome::SwitchView => {
                let id = id?;
                if p.loading {
                    return None;
                }
                p.loading = true;
                let view = crate::copy::other_view(source);
                c.note = Some(match view {
                    ScrollbackView::Terminal => "loading the terminal's lines…".into(),
                    _ => "loading the conversation…".into(),
                });
                self.dirty = true;
                let then = CopyStart::Keys { page_up: false };
                let req = Request::ReadScrollback { addr: id.full(), lines: None, view };
                Some((Pending::Scrollback { pane, session: id, then }, req))
            }
            CopyOutcome::Exit => {
                self.exit_copy();
                None
            }
            CopyOutcome::Yank(text) => {
                self.yank(text);
                self.exit_copy();
                None
            }
        }
    }

    fn exit_copy(&mut self) {
        if let Some(p) = self.panes.get_mut(&self.focused) {
            p.copy = None;
        }
        self.dirty = true;
    }

    pub(super) fn yank(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        crate::osc52(&text);
        let n = text.chars().count();
        self.buffer = Some(text);
        self.yanked_at = Some(Instant::now());
        let paste = format!("{} ]", ptyro_core::config::key_label(&self.keymap.prefix));
        use crate::outer::Clipboard as C;
        self.toast(match &self.clipboard {
            C::Yes => format!("copied {n} characters to your clipboard ({paste} pastes it too)"),
            C::No(why) => format!(
                "copied {n} characters to ptyro's buffer only ({paste} pastes); not to your \
                 clipboard: {why}"
            ),
            C::Unknown => format!(
                "copied {n} characters: {paste} pastes, and so does your terminal's paste if it \
                 takes clipboard writes"
            ),
        });
    }

    /// The clipboard may have a program's copy (it isn't known to drop them).
    pub(super) fn clipboard_may_work(&self) -> bool {
        !matches!(self.clipboard, crate::outer::Clipboard::No(_))
    }

    /// After `]` pasted your last copy: a word when a program copied something newer to the
    /// clipboard, which your terminal's paste has.
    pub(super) fn newer_on_clipboard(&self) -> Option<String> {
        let (name, at) = self.program_copy.as_ref()?;
        let newer = self.yanked_at.is_none_or(|y| *at > y);
        (newer && self.clipboard_may_work()).then(|| {
            format!(
                "pasted your last copy; {name} copied something newer to your clipboard: your \
                 terminal's paste ({PASTE_KEYS}) has it"
            )
        })
    }

    // ── mouse ───────────────────────────────────────────────────────────────

    fn pane_at(&self, x: u16, y: u16) -> Option<(PaneId, Rect)> {
        self.pane_rects().into_iter().find(|(_, r)| r.contains((x, y).into()))
    }

    pub fn on_mouse(&mut self, m: &crossterm::event::MouseEvent) {
        self.last_input = Instant::now();
        let before = self.quick_stance();
        self.mouse_event(m);
        self.tuck_away(before);
    }

    fn mouse_event(&mut self, m: &crossterm::event::MouseEvent) {
        use crossterm::event::MouseEventKind as K;
        self.dirty = true;
        let (x, y) = (m.column, m.row);
        if let Some(Overlay::Settings(p)) = &mut self.overlay {
            let acts = p.mouse(m.kind, x, y);
            if acts.contains(&crate::settings::Action::Close) {
                self.overlay = None;
            }
            self.settings_actions(acts);
            return;
        }
        if self.overlay.is_some() {
            if matches!(m.kind, K::Down(_)) {
                self.overlay = None;
            }
            return;
        }
        if self.full_view() {
            return;
        }
        // A number on a shell's header strip shows that shell; its `＋` starts one.
        if matches!(m.kind, K::Down(crossterm::event::MouseButton::Left)) && self.strip_click(x, y)
        {
            return;
        }
        // Dragging a divider or a selection continues wherever the mouse goes.
        match (&self.drag, m.kind) {
            (Some(Drag::Sidebar), K::Drag(_)) => {
                self.set_sidebar_width(x);
                return;
            }
            (Some(Drag::Sidebar), K::Up(_)) => {
                self.drag = None;
                return;
            }
            (Some(Drag::Divider(d)), K::Drag(_)) => {
                let d = d.clone();
                self.layout.drag(&d, x, y);
                self.view_changed();
                return;
            }
            (Some(Drag::Divider(_)), K::Up(_)) => {
                self.drag = None;
                return;
            }
            (Some(Drag::Select { pane, started }), K::Drag(_)) => {
                let (pane, started) = (*pane, *started);
                self.drag_select(pane, x, y, started);
                return;
            }
            (Some(Drag::Select { pane, .. }), K::Up(_)) => {
                let pane = *pane;
                self.drag = None;
                let text = self
                    .panes
                    .get(&pane)
                    .and_then(|p| p.copy.as_ref())
                    .filter(|c| c.selection.is_some())
                    .map(CopyMode::selected_text);
                if let Some(text) = text {
                    self.focused = pane;
                    self.yank(text);
                    self.exit_copy();
                }
                return;
            }
            _ => {}
        }
        // The sidebar's edge: drag it to resize the sidebar (UX1.7).
        if let Some(side) = self.sidebar_area().filter(|_| !self.sidebar_zoom)
            && matches!(m.kind, K::Down(crossterm::event::MouseButton::Left))
            && x == side.right()
            && y < side.bottom()
        {
            self.drag = Some(Drag::Sidebar);
            return;
        }
        if let Some(side) = self.sidebar_area()
            && side.contains((x, y).into())
        {
            match m.kind {
                // Right-click: that row's actions (UX1.15).
                K::Down(crossterm::event::MouseButton::Right) => {
                    let rows = self.rows();
                    let body = crate::ui::sidebar_body(self, side);
                    let head = crate::ui::sidebar_head(self);
                    // (Not the tabs, the title, the filter strip or the hint line: no row.)
                    let row = y
                        .checked_sub(side.y + head)
                        .filter(|l| *l < side.height.saturating_sub(head + 1))
                        .and_then(|l| body.lines.get(l as usize + body.skip))
                        .map(|(i, _)| *i);
                    if let Some(i) = row.filter(|i| rows.get(*i).is_some_and(Row::selectable)) {
                        self.set_sel(&rows, i);
                        self.focus = Focus::Sidebar;
                        self.open_row_menu();
                    }
                }
                K::Down(_) => {
                    let rows = self.rows();
                    let body = crate::ui::sidebar_body(self, side);
                    let head = crate::ui::sidebar_head(self);
                    // The tab strip over the title picks a machine and profile (SPEC §11.2k).
                    if head > 2 && y == side.y {
                        self.tab_click(x - side.x, side.width);
                        return;
                    }
                    // The filter strip under the title picks what the sidebar lists.
                    if y == side.y + head - 1 {
                        let col = x - side.x;
                        if let Some((show, ..)) = crate::ui::filter_chips(self, side.width)
                            .into_iter()
                            .find(|(_, _, from, to)| (*from..*to).contains(&col))
                        {
                            self.set_show(show);
                        }
                        return;
                    }
                    // The title line has no row; a row may span several lines (UX1.2).
                    let row = y
                        .checked_sub(side.y + head)
                        .filter(|l| *l < side.height.saturating_sub(head + 1))
                        .and_then(|l| body.lines.get(l as usize + body.skip))
                        .map_or(usize::MAX, |(i, _)| *i);
                    match rows.get(row).cloned() {
                        Some(Row::Session(id)) => {
                            self.set_sel(&rows, row);
                            self.pick(id);
                        }
                        Some(Row::Quick(id)) => {
                            self.set_sel(&rows, row);
                            self.toggle_quick(Some(id), None, None);
                        }
                        // SHELLS: its `＋` starts a shell in that workspace (SPEC §23.6).
                        Some(Row::Shells(_)) if x - side.x > crate::shells::HEADING_PLUS => {
                            self.set_sel(&rows, row);
                            self.focus = Focus::Sidebar;
                            self.shells_new(None, false);
                        }
                        Some(Row::ShellNew(_)) => {
                            self.set_sel(&rows, row);
                            self.focus = Focus::Sidebar;
                            self.shells_new(None, false);
                        }
                        Some(
                            r @ (Row::Shells(_)
                            | Row::Workspace(_)
                            | Row::Project(_)
                            | Row::Worktree(_)),
                        ) => {
                            self.set_sel(&rows, row);
                            let key = r.fold_key().unwrap_or_default();
                            let collapse = !self.collapsed.contains(&key);
                            self.fold_by_hand(key, collapse);
                        }
                        _ => {}
                    }
                }
                // The wheel over the tab strip moves among the tabs.
                K::ScrollDown | K::ScrollUp if y == side.y && crate::ui::sidebar_head(self) > 2 => {
                    self.wheel_tab(if matches!(m.kind, K::ScrollDown) { 1 } else { -1 });
                }
                K::ScrollDown => {
                    let rows = self.rows();
                    let cur = self.sel_index(&rows);
                    self.nav_move((cur + 1).min(rows.len().saturating_sub(1)));
                }
                K::ScrollUp => {
                    let cur = self.sel_index(&self.rows());
                    self.nav_move(cur.saturating_sub(1));
                }
                _ => {}
            }
            return;
        }
        // The Library or Home covers the panes: the wheel scrolls it, nothing reaches what's
        // behind.
        if self.over.is_some() && self.main_area().contains((x, y).into()) {
            self.focus = Focus::Pane;
            match &mut self.over {
                Some(crate::over::Over::Library(_)) => match m.kind {
                    K::Down(crossterm::event::MouseButton::Left) => self.library_mouse(x, y, None),
                    K::ScrollUp => self.library_mouse(x, y, Some(true)),
                    K::ScrollDown => self.library_mouse(x, y, Some(false)),
                    _ => {}
                },
                Some(crate::over::Over::Home(_)) => match m.kind {
                    K::Down(crossterm::event::MouseButton::Left) => self.home_mouse(y, None),
                    K::ScrollUp => self.home_mouse(y, Some(true)),
                    K::ScrollDown => self.home_mouse(y, Some(false)),
                    _ => {}
                },
                None => {}
            }
            return;
        }
        if matches!(m.kind, K::Down(crossterm::event::MouseButton::Left)) && !self.zoom {
            let hit = self
                .layout
                .dividers(self.main_area())
                .into_iter()
                .find(|d| d.rect.contains((x, y).into()));
            if let Some(d) = hit {
                self.drag = Some(Drag::Divider(d));
                return;
            }
        }
        let Some((pane, rect)) = self.pane_at(x, y) else { return };
        let inner = self.inner(rect);
        if matches!(m.kind, K::Down(_)) && pane != self.focused {
            self.focus_pane(pane);
        }
        self.focus = Focus::Pane;
        if !inner.contains((x, y).into()) {
            return; // the header
        }
        let (cx, cy) = (x - inner.x, y - inner.y);
        let copying = self.panes.get(&pane).is_some_and(|p| p.copy.is_some());
        let wants_mouse = self
            .panes
            .get(&pane)
            .and_then(|p| p.session)
            .and_then(|id| self.caches.get(&id))
            .is_some_and(|c| c.modes.mouse);
        if wants_mouse && !copying {
            let mut mouse = crate::keys::mouse(m);
            mouse.x = cx;
            mouse.y = cy;
            // To the session of the pane under the pointer, not the focused one: the
            // coordinates are this pane's.
            if let Some(id) = self.panes.get(&pane).and_then(|p| p.session)
                && !self.opts.view_only
                && self.session(id).is_some_and(|s| s.state.is_live())
            {
                self.send(ClientMsg::Input { session: id, event: InputEvent::Mouse { mouse } });
            }
            return;
        }
        match m.kind {
            K::ScrollUp => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    c.scroll(-3);
                } else {
                    self.focused = pane;
                    self.enter_copy(CopyStart::Wheel(3));
                }
            }
            K::ScrollDown => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    c.scroll(3);
                    // Scrolled back to the live screen without a selection: leave copy mode.
                    if c.at_bottom() && c.selection.is_none() {
                        self.focused = pane;
                        self.exit_copy();
                    }
                }
            }
            K::Down(crossterm::event::MouseButton::Left) => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    let p = Pos { row: c.top + cy as usize, col: cx as usize };
                    c.selection = None;
                    c.move_cursor(p);
                }
                self.drag = Some(Drag::Select { pane, started: false });
            }
            _ => {}
        }
    }

    fn drag_select(&mut self, pane: PaneId, x: u16, y: u16, started: bool) {
        let Some((_, rect)) = self.pane_rects().into_iter().find(|(p, _)| *p == pane) else {
            return;
        };
        let inner = self.inner(rect);
        let cx = x.clamp(inner.x, inner.right().saturating_sub(1)) - inner.x;
        let cy = y.clamp(inner.y, inner.bottom().saturating_sub(1)) - inner.y;
        let has_copy = self.panes.get(&pane).is_some_and(|p| p.copy.is_some());
        if !has_copy {
            if !started {
                self.focused = pane;
                self.enter_copy(CopyStart::Drag { x: cx, y: cy });
                self.drag = Some(Drag::Select { pane, started: true });
            }
            return;
        }
        if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
            // Dragging past the top or bottom edge scrolls.
            if y < inner.y {
                c.scroll(-1);
            } else if y >= inner.bottom() {
                c.scroll(1);
            }
            if c.selection.is_none() {
                let anchor = c.cursor;
                c.select_from(anchor, SelMode::Char);
            }
            let p = Pos { row: c.top + cy as usize, col: cx as usize };
            c.move_cursor(p);
        }
        self.drag = Some(Drag::Select { pane, started: true });
    }
}
