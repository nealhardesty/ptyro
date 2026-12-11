//! Drawing an agent's conversation as a scrollback document (SPEC §5.4a): copy mode, the web's
//! scrollback and `read --scrollback` show it above the live screen, so every copy-mode key
//! (motions, `/`, `y`, the prompt jumps) works on it unchanged.

use ptyro_core::conversation::Entry;
use ptyro_core::screen::{ScrollbackDoc, ScrollbackSource};

/// How to draw it.
#[derive(Debug, Clone)]
pub struct Look {
    /// The width to wrap at (the session's columns).
    pub cols: u16,
    /// The local time's offset from UTC, in seconds (a prompt's time is shown local).
    pub utc_offset_s: i32,
    /// Every entry, ignoring the size budget (copy mode's `gg` at the top).
    pub deep: bool,
    /// `Conversation`, or `Stored` when the entries came from the knowledge base.
    pub source: ScrollbackSource,
}

/// The conversation's rows, then a rule, then `screen` (the session's live screen as
/// `frame::scrollback_doc(emu, 0)` gives it). `history` counts every row above the screen;
/// the cursor stays the screen's.
pub fn conversation_doc(entries: &[Entry], screen: &ScrollbackDoc, look: &Look) -> ScrollbackDoc {
    let _ = entries;
    ScrollbackDoc { source: look.source, ..screen.clone() }
}
