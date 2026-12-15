//! The knowledge base's plain parts (SPEC §25.15): what is made of a source before it is stored.
//! Text in, pieces out; nothing here reads a file or talks to a database.
//!
//! - [`ingest`]: the one way in (§25.5). A [`ingest::Source`] is gated, redacted, chunked and
//!   hashed into an [`ingest::Plan`], which is the only thing `kb.db` writes.
//! - [`redact`]: secrets out of text (§25.7).
//! - [`card`]: a session's first chunk, made from what is known of it.
//! - [`chunk`]: the cutters: any text, Markdown by its headings, messages by their turns.
//! - [`comments`]: the comments of a source file.
//! - [`mod@file`]: what is made of a file under a root, and of a commit.
//! - [`note`]: a note's file: its header, its title, where it lives.
//! - [`shell`]: a shell's commands, and what is never kept of one.
//! - [`search`]: what a search asks and answers, and the ranking (§25.8).
//! - [`offer`]: what is offered at a prompt (§25.9): the gates on a prompt, the pointers, the cap.
//! - The types of what is stored: [`KbItem`], [`KbChunk`], [`KbRoot`].

use serde::{Deserialize, Serialize};

pub mod card;
pub mod chunk;
pub mod comments;
pub mod file;
pub mod ingest;
pub mod note;
pub mod redact;
pub mod shell;

/// Names that are stored as text (`item.kind`, `chunk.kind`…): each has the word the file
/// holds, and reads it back.
macro_rules! words {
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident => $word:literal),+ $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name { $($(#[$vdoc])* $variant),+ }

        impl $name {
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The word stored for it.
            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $word),+ }
            }

            /// The kind a stored word names.
            pub fn parse(word: &str) -> Option<Self> {
                match word { $($word => Some($name::$variant),)+ _ => None }
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
    // The same, with a last variant that stands for any word this version doesn't know (a
    // newer daemon's, or a newer client's): read, it is that one, never an error.
    ($(#[$doc:meta])* $name:ident { $($(#[$vdoc:meta])* $variant:ident => $word:literal),+ $(,)? } else $(#[$odoc:meta])* $other:ident => $oword:literal) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum $name {
            $($(#[$vdoc])* $variant,)+
            $(#[$odoc])*
            #[serde(other)]
            $other,
        }

        impl $name {
            /// Every one this version knows (not the stand-in).
            pub const ALL: &'static [$name] = &[$($name::$variant),+];

            /// The word stored for it.
            pub fn as_str(self) -> &'static str {
                match self { $($name::$variant => $word,)+ $name::$other => $oword }
            }

            /// The kind a stored word names: one this version doesn't know is the stand-in.
            pub fn parse(word: &str) -> Option<Self> {
                Some(match word { $($word => $name::$variant,)+ _ => $name::$other })
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.as_str())
            }
        }
    };
}

pub mod offer;
pub mod search;

words! {
    /// What an item is (SPEC §25.3): one thing you can open.
    ItemKind {
        /// An agent's conversation: `session://<agent>/<conversation id>`.
        Session => "session",
        /// A file under a root: `file://<absolute path>`.
        File => "file",
        /// `commit://<root id>/<sha>`.
        Commit => "commit",
        /// `note://<profile>/<project or _global>/<slug>`.
        Note => "note",
        /// A shell's day: `shell://<session id>/<YYYY-MM-DD>`.
        Shell => "shell",
    }
}

words! {
    /// What a chunk is (SPEC §25.3): one searchable piece of an item.
    ChunkKind {
        /// A session's card: its task, outcome and files, chunk 0.
        Card => "card",
        User => "user",
        Assistant => "assistant",
        /// A tool call's title.
        Tool => "tool",
        /// A summary the agent wrote of its own session (a compaction).
        Summary => "summary",
        /// A document's or a note's section.
        Text => "text",
        /// A file's path and its name's parts; the files a commit changed.
        Path => "path",
        Comment => "comment",
        Code => "code",
        /// A commit's message.
        Message => "message",
        Command => "command",
        Output => "output",
    }
}

impl ChunkKind {
    /// Prose gets a vector (meaning search, §25.8); paths, code, tool titles, commands and
    /// output are searched by words alone.
    pub fn prose(self) -> bool {
        matches!(
            self,
            Self::Card
                | Self::User
                | Self::Assistant
                | Self::Summary
                | Self::Text
                | Self::Comment
                | Self::Message
        )
    }
}

words! {
    /// Who wrote an item, as the daemon knows it: never a caller's claim (SPEC §25.5).
    Writer {
        User => "user",
        Agent => "agent",
        /// Read from a file or a repository under a root.
        File => "file",
        /// Read from what an agent kept before ptyro did (`ingest --history`).
        Import => "import",
        Ptyro => "ptyro",
    }
}

words! {
    /// What a root is (SPEC §25.3).
    RootKind {
        Project => "project",
        Folder => "folder",
        File => "file",
        /// A GitHub account's repositories (`ptyro ingest gh:OWNER`, 1.69, §25.6.6): it reads
        /// no file of its own; each repository it lists is a `folder` root under it.
        Account => "account",
    } else
    /// A kind a newer ptyro made: listed, never read or written by this one.
    Other => "other"
}

words! {
    RootState {
        Ok => "ok",
        Syncing => "syncing",
        /// Its path is gone; its items stay until it is back or removed.
        Missing => "missing",
        Error => "error",
    }
}

/// One thing in the knowledge base (`item`, SPEC §25.4), without its text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbItem {
    /// A ULID.
    pub id: String,
    /// Its identity: writing the same URI again replaces or continues this item.
    pub uri: String,
    pub kind: ItemKind,
    /// The root it was read under (files and commits).
    #[serde(default)]
    pub root: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    /// Its path inside its root.
    #[serde(default)]
    pub rel: Option<String>,
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub workspace: Option<String>,
    #[serde(default)]
    pub worktree: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    /// `None`: every profile may see it (§25.9).
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    /// ptyro's session id, when a ptyro session made it.
    #[serde(default)]
    pub session: Option<String>,
    pub writer: Writer,
    /// A session's touched files, a commit's changed files.
    #[serde(default)]
    pub files: Vec<String>,
    /// SHA-256 of what was stored, for an item that is replaced whole ([`ingest::Plan::hash`]).
    #[serde(default)]
    pub hash: Option<String>,
    /// Where reading stopped: `{dev, ino, size, offset}` or `{mtime, size}`.
    #[serde(default)]
    pub cursor: Option<serde_json::Value>,
    pub chunks: u32,
    #[serde(default)]
    pub started_ms: Option<u64>,
    #[serde(default)]
    pub ended_ms: Option<u64>,
    #[serde(default)]
    pub ingested_ms: Option<u64>,
    /// The machine that wrote it.
    pub origin: String,
    /// A tombstone: its text is gone and must not come back (§25.12).
    #[serde(default)]
    pub forgotten_ms: Option<u64>,
}

/// One searchable piece of an item (`chunk`, SPEC §25.4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbChunk {
    /// This file's own number for it (the words' index and the vector go by it); not an
    /// address: that is the item and `idx`.
    pub seq: i64,
    pub item: String,
    pub idx: u32,
    pub kind: ChunkKind,
    /// A message's uuid, `L120-L161`, a heading's slug.
    #[serde(default)]
    pub anchor: Option<String>,
    /// `SPEC.md › 22.4 Storage`, or the line a comment stands on.
    #[serde(default)]
    pub heading: Option<String>,
    /// Redacted (§25.7).
    pub text: String,
    #[serde(default)]
    pub meta: Option<serde_json::Value>,
    pub at_ms: u64,
}

/// What a root reads (`root.options`, SPEC §25.6.3). The switches are `None` where the user's
/// settings decide.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RootOptions {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub include: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exclude: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commits: Option<bool>,
    /// Read now and never again.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub once: bool,
    /// A GitHub account, or one of its repositories (1.69, §25.6.6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub github: Option<RootGithub>,
    /// Whose agents see it, as you placed it (1.69, `ptyro kb place`, KB6.5): a profile's
    /// name, or [`PLACE_ALL`]. `None`: the profiles' `match` rules say, and a root they don't
    /// place is held. A root with a profile of its own (a pin, `ingest --profile`) needs none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// What the passes found and keep between them (1.69): never asked for.
    #[serde(skip_serializing_if = "RootFacts::is_empty")]
    pub facts: RootFacts,
}

/// What a root knows of GitHub (`root.options.github`, §25.6.6): an account (`repo` is
/// `None`) or one of its repositories, cloned shallow into ptyro's data folder.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RootGithub {
    /// The account: a user or an organization (`acme`).
    pub owner: String,
    /// A repository of the account: its name (`app`). `None`: the account itself.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    /// The account: only these repositories (none: all of them).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub only: Vec<String>,
    /// The account: all but these.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub except: Vec<String>,
    /// Asked of `ingest gh:OWNER` again (1.69, `--all`): every repository from now on, its
    /// `only` and `except` cleared. (Without it, an ingest that names neither keeps them.)
    /// Never kept.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub all: bool,
    /// The account: when its repositories were last listed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub listed_ms: Option<u64>,
    /// The account: its repositories that are read from your own checkout instead (they are
    /// projects of yours), each `repo=project`.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub projects: Vec<String>,
    /// A repository: where it is on GitHub (`https://github.com/acme/app`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// A repository: its default branch.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// A repository: the head of its default branch when it was cloned. It is cloned again
    /// when GitHub's head moves.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cloned: Option<String>,
    /// A repository: what kind of failure its last clone had (the root's error says it).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failure: Option<GhFailure>,
    /// A repository: when its last clone failed, and how many failed in a row. A clone that
    /// failed is tried again between listings only when it may have been the network's
    /// fault, and less often each time.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed_ms: Option<u64>,
    #[serde(skip_serializing_if = "no_tries")]
    pub tries: u32,
}

fn no_tries(n: &u32) -> bool {
    *n == 0
}

impl RootGithub {
    /// `acme/app`, or `acme` for the account.
    pub fn full_name(&self) -> String {
        match &self.repo {
            Some(r) => format!("{}/{r}", self.owner),
            None => self.owner.clone(),
        }
    }

    /// Whether the account takes `repo` (its `only` and `except`, case ignored as GitHub
    /// does).
    pub fn takes(&self, repo: &str) -> bool {
        let is = |l: &Vec<String>| l.iter().any(|r| r.eq_ignore_ascii_case(repo));
        (self.only.is_empty() || is(&self.only)) && !is(&self.except)
    }
}

words! {
    /// Why cloning a repository of an account failed (§25.6.6).
    GhFailure {
        /// GitHub could not be reached.
        Network => "network",
        /// `gh` is not signed in, or its login was refused.
        SignIn => "sign_in",
        /// The repository or the account is not there for this login.
        Access => "access",
        /// The clone wrote nothing for 45 seconds and was stopped.
        Stalled => "stalled",
    }
}

impl RootOptions {
    /// The options as a request gives them, over a root's own: what you choose is the
    /// request's, the placement and the facts stay the root's.
    pub fn chosen(&self, root: &RootOptions) -> RootOptions {
        RootOptions { place: root.place.clone(), facts: root.facts.clone(), ..self.clone() }
    }
}

/// `kb place ROOT all`: every profile's agents see it.
pub const PLACE_ALL: &str = "all";
/// The profile a held root's items carry (KB6.5): no profile is called that, so no agent's
/// search and no profile's view holds them; you see them, marked held.
pub const HELD: &str = "(held)";
/// The profile an agent's search names when it asks another machine with no profile wall
/// (`kb.scope = "all"`, 1.69, §25.11): every profile's items, never a held one. (An older
/// machine takes it for a profile of that name and answers only what is no profile's:
/// narrower, never wider.)
pub const EVERY_AGENT: &str = "*";

/// What the passes over a root found, kept in its options (1.69, SPEC §25.6.3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RootFacts {
    /// The profile its items carry now: a name, [`HELD`], or `*` for every profile. `None`:
    /// none was given yet (they carry the root's own).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placed: Option<String>,
    /// Why it is held: no profile's rules place it, or several do (KB6.5).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub held: Option<String>,
    /// Who owns its remote (`github.com/acme`), which "Place them" groups by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// When it was last read on its default branch (KB6.4).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch_read_ms: Option<u64>,
    /// The branch its checkout is on when that is not the default one, which it is not read
    /// on (KB6.4): `(branch, default)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub off_branch: Option<(String, String)>,
    /// Items a pass would have removed and kept, waiting for you to confirm (KB6.7).
    #[serde(skip_serializing_if = "is_zero")]
    pub waiting: u64,
    /// You confirmed the removal: the next pass makes it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub confirmed: bool,
    /// How many were waiting when you confirmed: a pass that would remove many more than
    /// that waits again (`0`: any number, as a confirmation made before this was kept).
    #[serde(skip_serializing_if = "is_zero")]
    pub confirmed_of: u64,
}

impl RootFacts {
    /// Whether a confirmation covers removing `gone` items: up to twice what was waiting
    /// when it was given, and never fewer than [`WAIT_SLACK`] more.
    pub fn confirms(&self, gone: u64) -> bool {
        self.confirmed
            && (self.confirmed_of == 0
                || gone <= self.confirmed_of.saturating_mul(2).max(self.confirmed_of + WAIT_SLACK))
    }
}

/// See [`RootFacts::confirms`].
pub const WAIT_SLACK: u64 = 50;

fn is_zero(n: &u64) -> bool {
    *n == 0
}

impl RootFacts {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }
}

/// A root as one word of a command a message offers (`` `ptyro kb sync WORD` ``): its name
/// where that is one plain word, the name between single quotes where a shell (and the
/// clients, which run such a command for you) would take the quoted text for one word, else
/// its id. A name is never split into words of its own: one that ends in ` --yes` must not
/// answer the question the command asks. Empty when the name can't be said and no id is known.
pub fn root_word(name: &str, id: &str) -> String {
    let plain = |c: char| c.is_alphanumeric() || "-_./+@%,=".contains(c);
    let quotable = |c: char| !c.is_control() && !"'\"`\\".contains(c);
    if name.is_empty() || name.starts_with('-') || !name.chars().all(quotable) {
        id.to_owned()
    } else if name.chars().all(plain) {
        name.to_owned()
    } else {
        format!("'{name}'")
    }
}

/// A place that was registered (`root`, SPEC §25.3): a project, or a folder or file given to
/// `ptyro ingest`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbRoot {
    /// A ULID.
    pub id: String,
    /// What it is called (a project's slug, a folder's name), unique.
    pub name: String,
    pub kind: RootKind,
    /// Absolute and canonical, unique.
    pub path: String,
    /// The project in `ptyro.db`, when it is one or was given.
    #[serde(default)]
    pub project: Option<String>,
    /// `None`: every profile may see it.
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub options: RootOptions,
    /// The newest commit ingested.
    #[serde(default)]
    pub head: Option<String>,
    pub state: RootState,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub added_ms: Option<u64>,
    #[serde(default)]
    pub synced_ms: Option<u64>,
}

/// What `ptyro ingest PATH` asks for (SPEC §25.6.3): a folder or a file to read and keep
/// reading.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RootSpec {
    /// Absolute, or under `~`.
    pub path: String,
    /// What it is called (default: the folder's name).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The project it belongs to: a name, an id or a path in it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Only this profile's agents may see it (default: every profile's).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    pub options: RootOptions,
}

/// A root as a list shows it: the row, what it holds, and how far a pass over it is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbRootInfo {
    #[serde(flatten)]
    pub root: KbRoot,
    /// What its project is called here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_name: Option<String>,
    #[serde(default)]
    pub files: u64,
    #[serde(default)]
    pub commits: u64,
    /// The pieces of its files and commits.
    #[serde(default)]
    pub chunks: u64,
    /// It is being read now, or waits to be: how many files and commits of this pass are
    /// done, of how many (0 of 0 while it waits or lists).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<(u64, u64)>,
    /// It is being removed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub removing: bool,
    /// Whose agents see what it holds (1.69, KB6.5): a profile, `all` (every profile's), or
    /// `None` while it is held (`held` says why).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_by: Option<String>,
}

impl KbRootInfo {
    /// Why it is held, when it is (KB6.5): its items are in no agent's search.
    pub fn held(&self) -> Option<&str> {
        self.root.options.facts.held.as_deref()
    }

    /// How many items a pass kept for you to confirm their removal (KB6.7).
    pub fn waiting(&self) -> u64 {
        self.root.options.facts.waiting
    }
}

/// What a root's first read will take, said before it is read (`KbIngested`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KbPlan {
    /// The path was a root already, or inside one: that one is read again.
    pub existing: bool,
    /// Its files come from git (tracked, and untracked that nothing ignores).
    pub git: bool,
    /// The files that will be read (their paths are always kept).
    pub files: u64,
    /// Of those, the documents, and the source files whose comments (and code) are read.
    pub documents: u64,
    pub sources: u64,
    pub comments: bool,
    pub code: bool,
    pub commits: bool,
    /// How many files it holds when that is more than a root takes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub over: Option<u64>,
    /// A GitHub account (1.69, §25.6.6): who lists its repositories (`gh` as this profile).
    /// Its repositories are listed and cloned after the reply, so nothing above is counted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
}

impl KbPlan {
    /// The plan in a line: `212 files: 40 documents, 150 source files (comments), commits`.
    pub fn line(&self) -> String {
        if let Some(by) = &self.account {
            return format!(
                "its repositories, listed with `gh` as {by}, each cloned (shallow) and read as it comes"
            );
        }
        let n = |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
        let mut parts = Vec::new();
        if self.documents > 0 {
            parts.push(n(self.documents, "document", "documents"));
        }
        if self.sources > 0 {
            let what = match (self.comments, self.code) {
                (true, true) => " (comments and code)",
                (true, false) => " (comments)",
                (false, true) => " (code)",
                (false, false) => " (names only)",
            };
            parts.push(format!("{}{what}", n(self.sources, "source file", "source files")));
        }
        if self.commits {
            parts.push("its commits".to_owned());
        }
        let mut line = n(self.files, "file", "files");
        if !parts.is_empty() {
            line = format!("{line}: {}", parts.join(", "));
        }
        if let Some(found) = self.over {
            line = format!(
                "{line} (it holds {found}; a root takes the first {}: `--include` narrows it)",
                self.files
            );
        }
        line
    }
}

/// What `ptyro ingest --history` found in the agents' own folders (`KbHistory`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KbHistoryPlan {
    /// Conversations found.
    pub found: u64,
    /// Of those: kept already (or forgotten, or private), too old to keep, and the ones to
    /// read.
    pub known: u64,
    pub old: u64,
    pub new: u64,
    /// Where they were found: an agent under a profile, its folder, how many.
    pub places: Vec<KbHistoryPlace>,
    /// `false`: nothing was queued (`--dry-run`).
    pub reading: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbHistoryPlace {
    pub agent: String,
    pub profile: String,
    pub dir: String,
    pub found: u64,
    pub new: u64,
}

impl KbHistoryPlan {
    /// The count in words, as every client says it before anything is read: `12
    /// conversations in your agents' folders: 3 kept already…, 8 to read`, then a line a
    /// place.
    pub fn text(&self) -> String {
        if self.found == 0 {
            return "no conversations in your agents' folders\n".into();
        }
        let mut parts = Vec::new();
        for (n, what) in [
            (self.known, "kept already (or forgotten, or private)"),
            (self.old, "too old to keep"),
            (self.new, "to read"),
        ] {
            if n > 0 {
                parts.push(format!("{n} {what}"));
            }
        }
        let mut out = format!(
            "{} conversation{} in your agents' folders: {}\n",
            self.found,
            if self.found == 1 { "" } else { "s" },
            parts.join(", ")
        );
        for place in &self.places {
            out.push_str(&format!(
                "  {} ({}): {} in {}, {} to read\n",
                place.agent, place.profile, place.found, place.dir, place.new
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review B4: a root's name in a command is one word, whatever it holds.
    #[test]
    fn a_root_in_a_command_is_one_word() {
        assert_eq!(root_word("docs-2.md", "R1"), "docs-2.md");
        assert_eq!(root_word("my docs", "R1"), "'my docs'");
        assert_eq!(root_word("x --yes", "R1"), "'x --yes'");
        assert_eq!(root_word("a:b", "R1"), "'a:b'");
        for name in ["--yes", "it's", "a`b", "a\"b", "a\\b", "a\x1bb", ""] {
            assert_eq!(root_word(name, "R1"), "R1", "{name:?}");
        }
        assert_eq!(root_word("it's", ""), "");
    }

    /// A kind of root a newer ptyro made is read as one this version doesn't know, by the
    /// wire and by the file: never an error that hides every root.
    #[test]
    fn a_root_of_a_kind_not_known_yet_is_still_read() {
        let kind: RootKind = serde_json::from_str("\"bucket\"").unwrap();
        assert_eq!(kind, RootKind::Other);
        assert_eq!(RootKind::parse("bucket"), Some(RootKind::Other));
        assert_eq!(RootKind::parse("account"), Some(RootKind::Account));
        assert!(!RootKind::ALL.contains(&RootKind::Other));
        let info: RootFacts = serde_json::from_str(r#"{"confirmed":true}"#).unwrap();
        assert!(info.confirms(1_000_000), "a confirmation of before says no number");
    }

    /// A confirmation covers about what was waiting, not a pass that would remove far more.
    #[test]
    fn a_confirmation_covers_what_was_waiting() {
        let f = RootFacts { confirmed: true, confirmed_of: 60, ..RootFacts::default() };
        assert!(f.confirms(60) && f.confirms(110) && f.confirms(120));
        assert!(!f.confirms(121));
        let f = RootFacts { confirmed: true, confirmed_of: 1_000, ..RootFacts::default() };
        assert!(f.confirms(2_000) && !f.confirms(2_001));
        assert!(!RootFacts { confirmed_of: 10, ..RootFacts::default() }.confirms(1));
    }

    #[test]
    fn the_history_in_words() {
        assert_eq!(KbHistoryPlan::default().text(), "no conversations in your agents' folders\n");
        let plan = KbHistoryPlan {
            found: 12,
            known: 3,
            old: 1,
            new: 8,
            places: vec![KbHistoryPlace {
                agent: "claude".into(),
                profile: "work".into(),
                dir: "/h/.claude".into(),
                found: 12,
                new: 8,
            }],
            reading: false,
        };
        assert_eq!(
            plan.text(),
            "12 conversations in your agents' folders: 3 kept already (or forgotten, or private), 1 too old to keep, 8 to read\n  claude (work): 12 in /h/.claude, 8 to read\n"
        );
    }

    #[test]
    fn stored_words_read_back_and_match_serde() {
        for k in ChunkKind::ALL {
            assert_eq!(ChunkKind::parse(k.as_str()), Some(*k));
            assert_eq!(serde_json::to_value(k).unwrap(), k.as_str());
        }
        for k in ItemKind::ALL {
            assert_eq!(ItemKind::parse(k.as_str()), Some(*k));
            assert_eq!(serde_json::to_value(k).unwrap(), k.as_str());
        }
        for w in Writer::ALL {
            assert_eq!(Writer::parse(w.as_str()), Some(*w));
        }
        assert_eq!(ItemKind::parse("chat"), None);
        // §25.4: tool titles, paths, code, commands and output get no vector.
        let prose: Vec<_> =
            ChunkKind::ALL.iter().filter(|k| k.prose()).map(|k| k.as_str()).collect();
        assert_eq!(prose, ["card", "user", "assistant", "summary", "text", "comment", "message"]);
    }
}
