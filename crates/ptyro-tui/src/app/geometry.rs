//! Where everything is on screen, and what is subscribed to and sized to fit it.

use super::*;

impl App {
    // ── geometry, subscriptions, sizes ─────────────────────────────────────

    pub fn main_area(&self) -> Rect {
        let mut a = self.area;
        if !self.opts.raw && self.config.ui.status_bar && a.height > 2 {
            a.height -= 1;
        }
        if self.sidebar && !self.zoom && a.width > self.sidebar_width.saturating_add(20) {
            a.x += self.sidebar_width + 1;
            a.width -= self.sidebar_width + 1;
        }
        a
    }

    pub fn sidebar_area(&self) -> Option<Rect> {
        let main = self.main_area();
        if self.sidebar_zoom {
            // Over the panes, which keep their size: nothing is resized for a look.
            return Some(Rect {
                width: self.area.width.saturating_sub(1),
                height: main.height,
                ..self.area
            });
        }
        (main.x > self.area.x).then_some(Rect {
            x: self.area.x,
            y: self.area.y,
            width: self.sidebar_width,
            height: main.height,
        })
    }

    /// Visible panes with their outer rects (header included).
    pub fn pane_rects(&self) -> Vec<(PaneId, Rect)> {
        let main = self.main_area();
        if self.zoom {
            // A zoomed pane keeps its drawer, and the drawer zooms with its host (UX1.25).
            if let Some(d) = self.drawer
                && (self.focused == d.host || self.focused == d.pane)
            {
                let (top, _, bottom) = self.layout.stacked(main, d.pane);
                return vec![(d.host, top), (d.pane, bottom)];
            }
            return vec![(self.focused, main)];
        }
        self.layout.rects(main)
    }

    /// The part of a pane rect the session draws in (below the header).
    pub fn inner(&self, r: Rect) -> Rect {
        if self.opts.raw || r.height < 3 {
            r
        } else {
            Rect { y: r.y + 1, height: r.height - 1, ..r }
        }
    }

    pub fn session(&self, id: SessionId) -> Option<&SessionInfo> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn focused_session(&self) -> Option<SessionId> {
        self.panes.get(&self.focused).and_then(|p| p.session)
    }

    /// Subscribe to what's visible, unsubscribe the rest, size every visible session to its pane,
    /// and tell the daemon what's focused.
    pub fn sync(&mut self) {
        // Keys never go to a sidebar nobody can see (zoomed pane, narrow terminal).
        if self.focus == Focus::Sidebar && self.sidebar_area().is_none() {
            self.focus = Focus::Pane;
        }
        self.follow_focused_workspace();
        let rects = self.pane_rects();
        let mut visible: HashMap<SessionId, TermSize> = HashMap::new();
        for (pane, rect) in &rects {
            let Some(id) = self.panes.get(pane).and_then(|p| p.session) else { continue };
            let inner = self.inner(*rect);
            let size = TermSize::new(inner.width.max(2), inner.height.max(1));
            // The focused pane wins when one session is shown twice.
            if *pane == self.focused || !visible.contains_key(&id) {
                visible.insert(id, size);
            }
        }
        let control = !self.opts.view_only;
        for id in self.subscribed.clone() {
            if !visible.contains_key(&id) {
                self.send(ClientMsg::Unsubscribe { session: id });
                self.subscribed.remove(&id);
                self.caches.remove(&id);
                self.sizes.remove(&id);
            }
        }
        for (id, size) in visible {
            let live = self.session(id).is_some_and(|s| s.state.is_live());
            if self.subscribed.insert(id) {
                let info_size = self.session(id).map_or(size, |s| s.size);
                self.caches.insert(id, ScreenCache::new(info_size));
                self.send(ClientMsg::Subscribe {
                    session: id,
                    size: Some(size),
                    control: control && live,
                });
                self.sizes.insert(id, size);
            } else if self.sizes.get(&id) != Some(&size) {
                self.sizes.insert(id, size);
                if control && live {
                    self.send(ClientMsg::Resize { session: id, size });
                }
            }
        }
        for (pane, rect) in rects {
            let inner = self.inner(rect);
            if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                c.set_height(inner.height as usize);
            }
        }
        let focused = self.focused_session().map(|id| (id, self.terminal_focused));
        if focused != self.reported_focus && !self.opts.view_only {
            if let Some((id, tf)) = focused {
                self.send(ClientMsg::Focus { session: id, terminal_focused: tf });
            }
            self.reported_focus = focused;
        }
        self.dirty = true;
    }

    /// Remove `pane` from the layout; focus (and zoom) leave it if it had them. False for the last pane.
    pub(crate) fn close_pane(&mut self, pane: PaneId) -> bool {
        // The drawer goes with its host; closing the drawer is hiding it (UX1.25).
        match self.drawer {
            Some(d) if d.pane == pane => {
                self.hide_drawer();
                return true;
            }
            Some(d) if d.host == pane => self.hide_drawer(),
            _ => {}
        }
        if !self.layout.close(pane) {
            return false;
        }
        self.panes.remove(&pane);
        if self.focused == pane {
            self.focused = self.layout.first();
            self.zoom = false;
        }
        true
    }

    /// Panes showing `gone` show its neighbour instead (UX1.23). `removed`: it's leaving the
    /// list, so a pane with no neighbour to show closes (a split) or shows the empty state
    /// (the last pane); a stopped one stays put when there's nothing else to show.
    pub(super) fn move_on(&mut self, gone: SessionId, order: &[SessionId], removed: bool) {
        let Some(info) = self.session(gone).cloned() else { return };
        let mut panes: Vec<PaneId> =
            self.panes.iter().filter(|(_, p)| p.session == Some(gone)).map(|(k, _)| *k).collect();
        // The focused pane picks first: it gets the nearest neighbour.
        panes.sort_by_key(|p| (*p != self.focused, *p));
        for pane in panes {
            // Only a split command fills a split (UX3.1): a split's pane closes instead, unless
            // it was stopped and stays to show its last screen.
            if self.is_split() && self.drawer.is_none_or(|d| d.pane != pane) {
                if removed {
                    self.close_pane(pane);
                }
                continue;
            }
            let shown: Vec<SessionId> = self
                .panes
                .iter()
                .filter(|(k, _)| **k != pane)
                .filter_map(|(_, p)| p.session)
                .collect();
            match neighbour(order, &info, &self.sessions, &shown) {
                Some(next) => {
                    if let Some(p) = self.panes.get_mut(&pane) {
                        p.session = Some(next);
                        p.copy = None;
                        p.loading = false;
                        // `` ` `` brings a stopped session back; a removed one is gone.
                        p.last = (!removed).then_some(gone);
                    }
                    if pane == self.focused {
                        let rows = self.rows();
                        if let Some(i) = rows.iter().position(|r| *r == Row::Session(next)) {
                            self.set_sel(&rows, i);
                        }
                    }
                }
                None if removed => {
                    if !self.close_pane(pane)
                        && let Some(p) = self.panes.get_mut(&pane)
                    {
                        p.session = None;
                        p.copy = None;
                    }
                }
                None => {}
            }
        }
        self.view_changed();
    }

    pub(crate) fn view_changed(&mut self) {
        if !self.opts.raw && !self.opts.view_only {
            self.view_dirty_since = Some(Instant::now());
        }
        self.sync();
    }

    /// The requests that save this workspace's view and remember it as the last one.
    pub(super) fn view_requests(&self) -> Option<[Request; 2]> {
        let saved = SavedView {
            v: 1,
            layout: self.layout.clone(),
            panes: self.panes.iter().map(|(k, p)| (*k, p.session.map(|s| s.full()))).collect(),
            focus: self.focused,
            zoom: self.zoom,
            sidebar: self.sidebar,
            sidebar_width: self.sidebar_width,
            show: self.show,
            scope: self.scope.clone(),
            drawer: self.drawer,
            drawer_share: self.drawer_share,
            kept: self.kept.as_deref().cloned(),
        };
        let view = serde_json::to_value(saved).ok()?;
        let last = serde_json::json!({ "workspace": self.workspace });
        Some([
            Request::SaveView { name: ALL_VIEW.into(), view },
            Request::SaveView { name: LAST_WORKSPACE.into(), view: last },
        ])
    }

    pub fn save_view(&mut self) {
        if self.opts.raw || self.opts.view_only {
            self.view_dirty_since = None;
            return;
        }
        // With no daemon to take it the change stays unsaved (and is saved on reconnect):
        // clearing the flag here would drop a layout changed during an outage.
        if self.client.is_none() {
            return;
        }
        self.view_dirty_since = None;
        if let Some(reqs) = self.view_requests() {
            for r in reqs {
                self.request(Pending::Saved, r);
            }
        }
    }
}
