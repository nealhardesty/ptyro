//! An agent's conversation as copy mode shows it (SPEC §5.4a): what was said, in order, with
//! each tool call's result. Read from the agent's own transcript (`ptyro_agents::history`), or
//! rebuilt from what the knowledge base kept of it; drawn into a scrollback document by
//! `ptyro_term::conversation`. Plain data: never stored anywhere.

/// One thing said, in the transcript's order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// When it was said (ms since the epoch); 0 when the transcript doesn't say.
    pub at_ms: u64,
    pub said: Said,
}

/// What an entry is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// What you typed (a slash command as `/name args`).
    User(String),
    /// The agent's text, as it wrote it (Markdown).
    Assistant(String),
    /// A tool the agent called, with its result once the transcript holds it.
    Tool(Tool),
    /// A compaction's summary of everything before it.
    Summary(String),
    /// A line about the conversation itself (where it came from, what is missing).
    Notice(String),
}

/// A tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tool {
    /// The tool's name as the agent calls it (`Bash`, `Edit`, `mcp__ptyro__recall`).
    pub name: String,
    /// Its one telling input, as the knowledge base titles it (`cargo test`, a path).
    pub title: String,
    /// What to show under it.
    pub shown: Shown,
    /// The result says it failed.
    pub error: bool,
}

/// What a tool call shows under its title.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Shown {
    /// Nothing (yet: no result in the file; or a tool whose result says nothing).
    #[default]
    Nothing,
    /// Its result's text.
    Output(String),
    /// A change to a file, as diff lines: each starts with `+`, `-` or ` `; `@@` lines may
    /// separate hunks.
    Diff(String),
    /// A file read: only how many lines (the file is on disk; its text would bury the talk).
    Read { lines: usize },
    /// An image (a screenshot, a pasted picture): never its bytes.
    Image,
}

impl Said {
    /// Every piece of text the entry shows, for a redactor to rewrite in place.
    pub fn texts_mut(&mut self) -> Vec<&mut String> {
        match self {
            Self::User(t) | Self::Assistant(t) | Self::Summary(t) | Self::Notice(t) => vec![t],
            Self::Tool(tool) => {
                let mut v = vec![&mut tool.title];
                if let Shown::Output(t) | Shown::Diff(t) = &mut tool.shown {
                    v.push(t);
                }
                v
            }
        }
    }
}
