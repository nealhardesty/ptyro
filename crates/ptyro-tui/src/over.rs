//! What is shown over the panes beside the sidebar: the Library (`library.rs`) or Home
//! (`home.rs`). A session shown puts it aside, as it is; `session.last` (`` ` ``) brings it
//! back; Esc (each panel's own) closes it.

use ptyro_core::input::{KeyEvent, KeyKind};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::widgets::Clear;

use crate::app::{App, Focus, Overlay, Purpose};
use crate::palette::{Item, Palette, Target};

/// The panel over the panes.
pub enum Over {
    Library(Box<crate::library::Library>),
    /// Home: everything, ranked.
    Home(Box<crate::home::HomeScreen>),
}

impl App {
    /// A panel just opened has the keyboard, wherever the keys were: typing goes into it, not
    /// to the sidebar it was opened from (as a session shown from there does).
    pub(crate) fn over_takes_keys(&mut self) {
        self.focus = Focus::Pane;
        self.sidebar_zoom = false;
    }

    pub(crate) fn close_over(&mut self) {
        self.over = None;
        self.dirty = true;
    }

    /// Put the panel shown aside, as it is, for `session.last`.
    pub(crate) fn set_over_aside(&mut self) {
        self.over_aside = self.over.take();
        self.dirty = true;
    }

    /// No way back to the panel put aside.
    pub(crate) fn drop_over_aside(&mut self) {
        self.over_aside = None;
    }

    /// The panel put aside, shown again as it was; false when there is none.
    pub(crate) fn bring_over_back(&mut self) -> bool {
        let Some(p) = self.over_aside.take() else { return false };
        self.over_takes_keys();
        self.over = Some(p);
        // (The Library, back from a session: what was kept meanwhile is in it.)
        self.library_news();
        self.dirty = true;
        true
    }

    /// A key for the panel shown.
    pub(crate) fn over_key(&mut self, key: KeyEvent) {
        if key.kind == KeyKind::Release {
            return;
        }
        self.dirty = true;
        match self.over.take() {
            Some(Over::Library(l)) => self.library_key(l, key),
            Some(Over::Home(h)) => self.home_key(h, key),
            None => {}
        }
    }

    pub(crate) fn over_paste(&mut self, text: &str) {
        if let Some(Over::Library(_)) = &self.over {
            self.library_paste(text);
        }
        self.dirty = true;
    }

    /// `row.menu` over the Library: what it can do.
    pub(crate) fn library_menu(&mut self) {
        let items = crate::library::ACTIONS
            .iter()
            .filter_map(|a| crate::keymap::spec(a))
            .map(|a| Item {
                label: a.id.into(),
                detail: a.desc.into(),
                key: self.keymap.key_for(a.id),
                target: Target::Action(crate::keymap::Command { action: a.id, arg: None }),
            })
            .collect();
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Library", items),
            purpose: Purpose::Palette,
        });
    }
}

pub(crate) fn draw(app: &App, f: &mut Frame<'_>, area: Rect) {
    let Some(panel) = &app.over else { return };
    f.render_widget(Clear, area);
    match panel {
        Over::Library(l) => crate::library::draw(app, f, area, l),
        Over::Home(h) => crate::home::draw(app, f, area, h),
    }
}
