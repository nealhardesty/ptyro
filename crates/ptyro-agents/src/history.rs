//! Reading an agent's transcript as the conversation copy mode shows (SPEC §5.4a): every
//! user turn, the agent's text, each tool call paired with its result. Unlike the knowledge
//! base's reader (`crate::transcript`), tool results are kept; thinking never is, nor the lines
//! that are not conversation. Nothing read here is stored.
//!
//! A [`HistoryReader`] is fed the file from where it last stopped, so the daemon can keep one
//! per session and read only what was added. Pure, and it never panics, whatever the bytes.

use ptyro_core::conversation::Entry;

/// Which agent wrote the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryFormat {
    Claude,
    Codex,
    Agy,
}

/// A conversation read so far.
#[derive(Debug, Clone)]
pub struct HistoryReader {
    format: HistoryFormat,
    entries: Vec<Entry>,
    /// Where the complete lines end: the next `feed`'s `from`.
    to: u64,
}

impl HistoryReader {
    pub fn new(format: HistoryFormat) -> Self {
        Self { format, entries: Vec::new(), to: 0 }
    }

    pub fn format(&self) -> HistoryFormat {
        self.format
    }

    /// Read `bytes`, the file from offset `from` (the last `to()`; 0 at the start). A last line
    /// with no newline yet is left for the next feed. A `from` other than `to()` starts over.
    pub fn feed(&mut self, bytes: &[u8], from: u64) {
        let _ = (bytes, from);
    }

    /// Where the complete lines end.
    pub fn to(&self) -> u64 {
        self.to
    }

    /// What was said, in order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }
}
