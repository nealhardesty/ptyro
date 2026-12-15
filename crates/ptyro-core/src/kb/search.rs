//! What a search of the knowledge base asks and answers, and the ranking (SPEC §25.8). No SQL
//! and no model here: `ptyro-store` finds the lists, `ptyro_meaning::fuse_lists` merges them
//! by rank, and [`rank`] orders what they found by what it is, how old it is and where you
//! are, and keeps one item from filling the page.

use serde::{Deserialize, Serialize};

use super::{ChunkKind, ItemKind, KbChunk, KbItem, Writer};

words! {
    /// What a hit is, as a search names it (`kind:` in the query, SPEC §25.8).
    HitKind {
        /// Anything of an agent's session: its card, its messages, its tools' titles.
        Session => "session",
        Note => "note",
        /// A section of a document.
        Doc => "doc",
        Comment => "comment",
        Code => "code",
        /// A file's path.
        Path => "path",
        /// A commit's message, and the files it changed.
        Commit => "commit",
        /// A shell's command, and what it printed.
        Command => "command",
    }
}

impl HitKind {
    /// What a chunk of an item is to a search.
    pub fn of(item: ItemKind, chunk: ChunkKind) -> Self {
        match (item, chunk) {
            (ItemKind::Session, _) => Self::Session,
            (ItemKind::Note, _) => Self::Note,
            (ItemKind::Commit, _) => Self::Commit,
            (ItemKind::Shell, _) => Self::Command,
            (ItemKind::File, ChunkKind::Comment) => Self::Comment,
            (ItemKind::File, ChunkKind::Code) => Self::Code,
            (ItemKind::File, ChunkKind::Path) => Self::Path,
            (ItemKind::File, _) => Self::Doc,
        }
    }

    /// The items a kind is found in, and of those the chunks (empty: all of them).
    pub fn stored(self) -> (ItemKind, &'static [ChunkKind]) {
        match self {
            Self::Session => (ItemKind::Session, &[]),
            Self::Note => (ItemKind::Note, &[]),
            Self::Commit => (ItemKind::Commit, &[]),
            Self::Command => (ItemKind::Shell, &[]),
            Self::Comment => (ItemKind::File, &[ChunkKind::Comment]),
            Self::Code => (ItemKind::File, &[ChunkKind::Code]),
            Self::Path => (ItemKind::File, &[ChunkKind::Path]),
            Self::Doc => (ItemKind::File, &[ChunkKind::Text]),
        }
    }

    /// `kind:`'s words, for an error that names them.
    pub fn words() -> String {
        Self::ALL.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")
    }
}

/// Around a match in a snippet (control characters, so no text can fake one).
pub const MARK_ON: char = '\u{2}';
pub const MARK_OFF: char = '\u{3}';

/// What a search asks (SPEC §25.8): the FTS5 expression, and the filters typed into it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Query {
    /// For `MATCH`; empty when only filters were typed.
    pub fts: String,
    /// The plain words (for a title match).
    pub words: Vec<String>,
    pub agent: Option<String>,
    pub since_ms: Option<u64>,
    pub workspace: Option<String>,
    /// `by:words` or `by:meaning`: only that kind of search; `None`: both, when meaning search
    /// is on.
    pub by: Option<String>,
    /// The words left out (`-word`), quoted for FTS5 and joined by `OR`; empty when none.
    pub not: String,
    /// The same, plain (a title with one of them isn't a hit).
    pub not_words: Vec<String>,
    /// `kind:note,doc`.
    pub kinds: Vec<HitKind>,
    /// `project:` (a name, an id or a path, as typed).
    pub project: Option<String>,
    /// `root:` (a root's name).
    pub root: Option<String>,
    /// `file:`: a part of a path (a file's own, or one a session or a commit touched).
    pub file: Option<String>,
    /// `before:7d`: older than that.
    pub before_ms: Option<u64>,
    /// `wrote:you` or `wrote:agent`.
    pub wrote: Option<String>,
    /// `machine:` (a linked machine's name).
    pub machine: Option<String>,
}

/// Parse a search of the knowledge base (SPEC §25.8): plain words (all must match), `"a phrase"`,
/// `-word`, `prefix*`, and the filters `agent:codex`, `since:7d`, `before:7d`, `workspace:work`,
/// `by:words|meaning`, `kind:session|note|doc|comment|code|path|commit|command` (several with
/// commas), `project:`, `root:`, `file:`, `wrote:you|agent` and `machine:`. Every term is quoted
/// for FTS5, so no typed character is an operator by accident.
pub fn parse_kb_query(q: &str, now_ms: u64) -> Result<Query, String> {
    parse(q, now_ms)
}

/// A knowledge-base query without its `machine:` words, and the machine the last of them
/// named: the daemon asked decides where to search, and each machine is sent the rest.
pub fn take_machine(q: &str) -> (String, Option<String>) {
    let (mut kept, mut machine) = (Vec::new(), None);
    let mut rest = q.trim();
    while !rest.is_empty() {
        let body = rest.strip_prefix('-').unwrap_or(rest);
        let end = match body.strip_prefix('"') {
            Some(r) => rest.len() - r.len() + r.find('"').map_or(r.len(), |i| i + 1),
            None => rest.find(char::is_whitespace).unwrap_or(rest.len()),
        };
        match rest[..end].strip_prefix("machine:") {
            Some(m) if !m.is_empty() => machine = Some(m.to_owned()),
            _ => kept.push(&rest[..end]),
        }
        rest = rest[end..].trim_start();
    }
    (kept.join(" "), machine)
}

fn parse(q: &str, now_ms: u64) -> Result<Query, String> {
    let mut out = Query::default();
    let (mut yes, mut no): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
    let mut rest = q.trim();
    while !rest.is_empty() {
        let (neg, r) = match rest.strip_prefix('-') {
            Some(r) if !r.starts_with(' ') && !r.is_empty() => (true, r),
            _ => (false, rest),
        };
        let (term, phrase, after) = if let Some(r) = r.strip_prefix('"') {
            let end = r.find('"').unwrap_or(r.len());
            (r[..end].to_owned(), true, r.get(end + 1..).unwrap_or(""))
        } else {
            let end = r.find(char::is_whitespace).unwrap_or(r.len());
            (r[..end].to_owned(), false, &r[end..])
        };
        rest = after.trim_start();
        if term.trim().is_empty() {
            continue;
        }
        if !phrase
            && !neg
            && let Some((k, v)) = term.split_once(':')
        {
            match k {
                "agent" => {
                    out.agent = Some(v.to_owned());
                    continue;
                }
                "workspace" | "ws" => {
                    out.workspace = Some(v.to_owned());
                    continue;
                }
                "by" if matches!(v, "words" | "meaning") => {
                    out.by = Some(v.to_owned());
                    continue;
                }
                "by" => return Err(format!("by:{v}: say by:words or by:meaning")),
                "since" => {
                    let d =
                        crate::config::parse_duration(v).map_err(|e| format!("since:{v}: {e}"))?;
                    out.since_ms = Some(now_ms.saturating_sub(d.as_millis() as u64));
                    continue;
                }
                "before" => {
                    let d =
                        crate::config::parse_duration(v).map_err(|e| format!("before:{v}: {e}"))?;
                    out.before_ms = Some(now_ms.saturating_sub(d.as_millis() as u64));
                    continue;
                }
                "kind" => {
                    for word in v.split(',').filter(|w| !w.is_empty()) {
                        let kind = HitKind::parse(word).ok_or_else(|| {
                            format!("kind:{word}: say one of {}", HitKind::words())
                        })?;
                        if !out.kinds.contains(&kind) {
                            out.kinds.push(kind);
                        }
                    }
                    continue;
                }
                "wrote" if matches!(v, "you" | "agent") => {
                    out.wrote = Some(v.to_owned());
                    continue;
                }
                "wrote" => return Err(format!("wrote:{v}: say wrote:you or wrote:agent")),
                "project" | "root" | "file" | "machine" if !v.is_empty() => {
                    let slot = match k {
                        "project" => &mut out.project,
                        "root" => &mut out.root,
                        "file" => &mut out.file,
                        _ => &mut out.machine,
                    };
                    *slot = Some(v.to_owned());
                    continue;
                }
                _ => {}
            }
        }
        // A lone `*` is "anything": what the filters let through (a search with no words).
        if !phrase && term == "*" {
            continue;
        }
        let prefix = !phrase && term.ends_with('*') && term.len() > 1;
        let bare = if prefix { &term[..term.len() - 1] } else { &term };
        // Quoted, with no quote inside: nothing typed is an operator. No control character
        // either: FTS5 reads its query up to the first NUL, which would leave a quote open.
        let bare: String = bare.chars().filter(|c| *c != '"' && !c.is_control()).collect();
        if bare.trim().is_empty() {
            continue;
        }
        let quoted = format!("\"{bare}\"{}", if prefix { "*" } else { "" });
        if neg {
            out.not_words.push(bare);
            no.push(quoted);
        } else {
            out.words.push(bare);
            yes.push(quoted);
        }
    }
    if yes.is_empty() && !no.is_empty() {
        return Err("say what to look for, not only what to leave out".into());
    }
    out.fts = yes.join(" ");
    out.not = no.join(" OR ");
    for n in no {
        out.fts = format!("{} NOT {n}", out.fts);
    }
    Ok(out)
}

/// One search (SPEC §25.8, §25.14's `KbSearch`). The query is the search box's
/// ([`parse_kb_query`]); the rest is what a caller's options add to it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KbSearch {
    pub query: String,
    /// Only this project's (its id, name or path): a filter.
    pub project: Option<String>,
    /// Only these kinds; empty: every kind.
    pub kinds: Vec<HitKind>,
    pub since_ms: Option<u64>,
    pub before_ms: Option<u64>,
    /// 0: [`LIMIT`].
    pub limit: u32,
    /// The project you are in (its id): its hits rank higher. A boost, never a filter.
    pub here: Option<String>,
    /// Only what was kept of this ptyro session (its id): a filter.
    pub session: Option<String>,
    /// Only what happened in this worktree (its id): a filter.
    pub worktree: Option<String>,
}

/// Hits a search returns when it isn't told how many.
pub const LIMIT: u32 = 20;
/// The most it returns.
pub const MAX_LIMIT: u32 = 100;
/// How deep the Library's count of each lens looks (1.69, `KbHits.by_profile`, SPEC §25.10):
/// ten times the 30 a Library list shows, so a lens's own hits are counted whole up to its
/// list's length even where other profiles' hits rank above them. This machine's alone.
pub const COUNT_DEPTH: u32 = 300;

/// One hit (SPEC §25.8).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KbHit {
    /// Its address: `k:7f3k/12` (an item's handle and the chunk's index).
    pub addr: String,
    /// The item's id.
    pub item: String,
    /// The chunk's index in its item.
    pub idx: u32,
    /// The item's URI.
    pub uri: String,
    pub kind: HitKind,
    /// What the piece is: a chunk's kind (`card`, `user`, `text`…).
    pub part: String,
    #[serde(default)]
    pub title: Option<String>,
    /// Where in its item: `SPEC.md › 22.4 Storage`, the line a comment stands on.
    #[serde(default)]
    pub heading: Option<String>,
    /// The text around the match, each match between [`MARK_ON`] and [`MARK_OFF`];
    /// for a hit by meaning alone, the piece's opening.
    pub snippet: String,
    pub at_ms: u64,
    /// A project's id.
    #[serde(default)]
    pub project: Option<String>,
    #[serde(default)]
    pub workspace: Option<String>,
    /// What the project and the workspace are called, where the daemon that answered still
    /// knows them (`None`: it has none, or it is gone).
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub workspace_name: Option<String>,
    #[serde(default)]
    pub profile: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    /// Who wrote the item.
    #[serde(default)]
    pub writer: Option<Writer>,
    /// The machine it is on, when not this one.
    #[serde(default)]
    pub machine: Option<String>,
    /// `words`, `meaning` (shown `≈`: no word of the query is in it) or `both`.
    pub how: String,
    /// What it was ranked by, higher is better (comparable within one answer only).
    pub score: f64,
}

/// The hits that read as this ptyro's, the rest left out (see [`KbHits::hits`]); also for
/// the protocol's `Reply::KbHits`.
pub fn known_hits<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<KbHit>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Read {
        Hit(Box<KbHit>),
        Other(serde::de::IgnoredAny),
    }
    let all = Vec::<Read>::deserialize(d)?;
    Ok(all.into_iter().filter_map(|r| if let Read::Hit(h) = r { Some(*h) } else { None }).collect())
}

/// (A score is never NaN: it is a sum of reciprocal ranks times fixed weights.)
impl Eq for KbHit {}

/// What a search answers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct KbHits {
    /// (A hit of a kind this ptyro doesn't have is left out: an older linked machine's chat,
    /// removed 2026-12-08.)
    #[serde(deserialize_with = "known_hits")]
    pub hits: Vec<KbHit>,
    /// Why the search was by words alone when meaning was not asked to stay out: it is off,
    /// its model isn't here yet. `None`: meaning was searched too (or `by:words` was asked).
    #[serde(default)]
    pub words_only: Option<String>,
}

/// A piece of an item with its neighbours (SPEC §25.14's `KbDoc`): what an address opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbDoc {
    pub item: KbItem,
    /// In the item's order.
    pub chunks: Vec<KbChunk>,
    /// The chunk the address named (`None`: it named the item).
    #[serde(default)]
    pub at: Option<u32>,
    /// The address named a chunk the item no longer has (a file read again since): the
    /// item is shown from its start.
    #[serde(default)]
    pub stale: bool,
}

/// An item as a list shows it (SPEC §25.14's `KbItems`, and what `KbRead` opened): with its
/// address and what its place is called.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbListed {
    /// `k:7f3k`.
    pub addr: String,
    pub item: KbItem,
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub workspace_name: Option<String>,
}

/// What the knowledge base holds and how it stands (SPEC §25.14's `KbStatus`; `ptyro kb`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KbStatusInfo {
    /// `kb.enabled`. Off: nothing more is kept; the rest says what is stored, if the file is
    /// there to be read.
    pub enabled: bool,
    /// `kb.sessions`: agent sessions are kept.
    pub sessions: bool,
    /// `kb.shell` (1.61): `off`, `commands` or `output` (what is kept of your shells). Empty: a
    /// daemon from before shells were kept.
    pub shell: String,
    /// `kb.retain_days` (0: for good).
    pub retain_days: u32,
    /// Why `kb.db` can't be opened, with the fix.
    pub error: Option<String>,
    /// `kb.db`.
    pub path: String,
    /// The file and its write-ahead log.
    pub bytes: u64,
    /// The notes folder (§25.6.4): Markdown files, yours to edit. Empty: a daemon from
    /// before notes.
    pub notes: String,
    /// Items and their pieces by kind, forgotten ones left out.
    pub kinds: Vec<KbCount>,
    /// Pieces that can be found by meaning.
    pub vectors: u64,
    /// Meaning search, in a line: off, downloading, how far (`ptyro doctor`'s).
    pub meaning: Option<String>,
    pub roots: u64,
    /// The roots that are missing or could not be read, each in a line.
    pub failing: Vec<String>,
    /// Items forgotten: their text is gone, their URIs are never kept again.
    pub forgotten: u64,
    /// Sources waiting to be read.
    pub queued: u64,
    /// What was not kept since the daemon started, newest last, with why (at most 100).
    pub skipped: Vec<KbSkipped>,
    /// `kb.inject` (1.62): agents are offered pointers at a prompt (§25.9).
    pub inject: bool,
    /// What was offered at prompts since the daemon started, newest first (at most 20;
    /// 1.62): the trace of what agents were given without asking. Empty for an agent that
    /// asks.
    pub offered: Vec<super::offer::KbOffer>,
    /// Items by the profile they are stamped with, and how many of each are of the last 24
    /// hours (1.69, the Library's lens: each tab's "new today"). Empty for an agent that asks.
    pub profiles: Vec<KbProfileCount>,
}

impl KbStatusInfo {
    /// The status in words, a line each (`ptyro kb`, and the Library's status): on or off,
    /// the file and its size, what it holds by kind, what was not kept and why.
    pub fn lines(&self) -> Vec<String> {
        let s = self;
        let mut out = Vec::new();
        let file = format!("{} ({})", s.path, crate::model::human_bytes(s.bytes));
        if !s.enabled {
            out.push("knowledge base: off. Nothing is kept and nothing is searched.".to_owned());
            if s.bytes > 0 {
                out.push(format!("  what was kept before stays in {file}"));
            }
            out.push("  switch it on: `ptyro config set kb.enabled true` (Knowledge → enabled in the settings)".into());
            return out;
        }
        if let Some(e) = &s.error {
            return vec![format!("knowledge base: on, but {e}")];
        }
        out.push(format!("knowledge base: on · {file}"));
        if s.kinds.is_empty() {
            out.push("  nothing is kept yet: agent sessions are, as they happen".into());
        }
        for k in &s.kinds {
            let plural = if k.items == 1 { "" } else { "s" };
            out.push(format!("  {} {}{plural} · {}", k.items, k.kind, pieces(k.chunks)));
        }
        let chunks: u64 = s.kinds.iter().map(|k| k.chunks).sum();
        if s.vectors > 0 {
            out.push(format!("  {} of {} can be found by meaning", s.vectors, pieces(chunks)));
        }
        if let Some(m) = &s.meaning {
            out.push(format!("  {m}"));
        }
        if !s.sessions {
            out.push("  agent sessions are not kept (`kb.sessions` is off)".into());
        }
        match s.shell.as_str() {
            "off" => out.push("  nothing of your shells is kept (`kb.shell` is off)".into()),
            "commands" => out.push(
                "  shell commands are kept, not what they print (`kb.shell`; a private shell keeps nothing)".into(),
            ),
            "output" => out.push(
                "  shell commands are kept, and what they print (`kb.shell = \"output\"`: `commands` keeps only the commands)".into(),
            ),
            _ => {}
        }
        if !s.notes.is_empty() {
            out.push(format!("  notes are Markdown files in {}: edit them with anything", s.notes));
        }
        out.push(match s.retain_days {
            0 => "  sessions are kept for good (`kb.retain_days` sets how long)".to_owned(),
            1 => "  sessions older than a day are deleted".to_owned(),
            n => format!("  sessions older than {n} days are deleted"),
        });
        match s.roots {
            0 => {}
            1 => out.push("  1 root is read (`ptyro kb ls`)".to_owned()),
            n => out.push(format!("  {n} roots are read (`ptyro kb ls`)")),
        }
        for f in &s.failing {
            out.push(format!("    {f}"));
        }
        if s.forgotten > 0 {
            out.push(format!("  {} forgotten: never kept again", s.forgotten));
        }
        if s.queued > 0 {
            out.push(format!("  {} waiting to be read", s.queued));
        }
        if s.inject {
            out.push(match s.offered.len() {
                0 => "  agents are offered pointers at a prompt (`kb.inject`): none since the daemon started".to_owned(),
                n => format!("  agents are offered pointers at a prompt (`kb.inject`); the last {n}:"),
            });
        } else if !s.offered.is_empty() {
            out.push("  offered at prompts before `kb.inject` was switched off:".to_owned());
        }
        for o in &s.offered {
            out.push(format!("    {}", o.line()));
        }
        if !s.skipped.is_empty() {
            out.push(format!("  not kept ({}):", s.skipped.len()));
            for k in s.skipped.iter().rev() {
                out.push(format!("    {}: {} ({} ago)", k.uri, k.why, crate::ago(k.at_ms)));
            }
        }
        out
    }
}

/// `4 pieces`, `1 piece`.
pub fn pieces(n: u64) -> String {
    format!("{n} piece{}", if n == 1 { "" } else { "s" })
}

/// How much of one kind the knowledge base holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbCount {
    pub kind: ItemKind,
    pub items: u64,
    pub chunks: u64,
}

/// How much one profile's items hold (1.69, the Library's lens, SPEC §25.10): in a
/// search's best [`COUNT_DEPTH`] hits (`KbHits.by_profile`: `items` is hits, `today` 0), or in the
/// whole knowledge base (`KbStatusInfo.profiles`: `today` is those of the last 24 hours).
/// `profile: None`: the items of no profile, which every profile sees.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct KbProfileCount {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    pub items: u64,
    pub today: u64,
}

impl KbProfileCount {
    /// What `profile`'s lens holds of `counts`: its own and those of no profile; `None`
    /// (everything): all of them.
    pub fn seen_by(counts: &[Self], profile: Option<&str>) -> u64 {
        counts
            .iter()
            .filter(|c| profile.is_none() || c.profile.is_none() || c.profile.as_deref() == profile)
            .map(|c| c.items)
            .sum()
    }
}

/// A source that was not kept, and why.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KbSkipped {
    pub uri: String,
    pub why: String,
    pub at_ms: u64,
}

// ── ranking ─────────────────────────────────────────────────────────────────────────────────

/// A hit in the project you are in ranks this much higher.
pub const HERE: f64 = 1.2;
/// What happened loses up to this share of its rank with age…
const AGE_SHARE: f64 = 0.15;
/// …half of it every this long.
const HALF_LIFE_MS: f64 = 180.0 * 86_400_000.0;
/// At most this many hits of one item in an answer.
pub const PER_ITEM: usize = 2;
/// A hit takes in at most this many neighbouring chunks of its item.
const NEIGHBOURS: u32 = 2;

/// How much a hit counts for what it is (the golden set tunes these, §25.16).
pub fn kind_weight(kind: HitKind, part: &str, writer: Option<Writer>) -> f64 {
    match (kind, part) {
        (HitKind::Note, _) if writer == Some(Writer::User) => 1.25,
        (HitKind::Note, _) => 1.15,
        (HitKind::Session, "card" | "summary") => 1.15,
        (HitKind::Session, "tool") => 0.7,
        (HitKind::Session, _) => 0.9,
        (HitKind::Doc, _) => 1.0,
        (HitKind::Comment, _) => 0.95,
        (HitKind::Commit, "path") => 0.8,
        (HitKind::Commit, _) => 0.85,
        (HitKind::Path, _) => 0.8,
        (HitKind::Code, _) => 0.75,
        (HitKind::Command, "output") => 0.6,
        (HitKind::Command, _) => 0.7,
    }
}

/// How much a hit counts for its age: what happened (a session, a commit, a command)
/// fades to 0.85 with a half-life of 180 days; what is current by being read again (a note,
/// a document, a comment, code, a path) has no age.
pub fn age_weight(kind: HitKind, at_ms: u64, now_ms: u64) -> f64 {
    match kind {
        HitKind::Session | HitKind::Commit | HitKind::Command => {
            let age = now_ms.saturating_sub(at_ms) as f64;
            (1.0 - AGE_SHARE) + AGE_SHARE * 0.5f64.powf(age / HALF_LIFE_MS)
        }
        _ => 1.0,
    }
}

fn both(a: &str, b: &str) -> String {
    if a == b { a.to_owned() } else { "both".to_owned() }
}

/// Order what the lists found (each hit's `score` is its fused rank score): by kind, by age
/// and by place; then at most [`PER_ITEM`] hits an item, neighbouring chunks of one item as
/// one hit with both snippets; the best `limit`.
pub fn rank(mut hits: Vec<KbHit>, now_ms: u64, here: Option<&str>, limit: usize) -> Vec<KbHit> {
    for h in &mut hits {
        h.score *= kind_weight(h.kind, &h.part, h.writer) * age_weight(h.kind, h.at_ms, now_ms);
        if here.is_some() && h.project.as_deref() == here {
            h.score *= HERE;
        }
    }
    // (A stable sort: ties stay in the fused order.)
    hits.sort_by(|a, b| b.score.total_cmp(&a.score));
    // A kept hit, and the chunks it covers.
    let mut out: Vec<(KbHit, u32, u32)> = Vec::new();
    for h in hits {
        // (An item's chunks may be of several kinds: a file's path, its comments, its code.)
        let of_item = |o: &(KbHit, u32, u32)| o.0.item == h.item;
        let idx = h.idx;
        if let Some((kept, lo, hi)) = out
            .iter_mut()
            .find(|o| of_item(o) && (idx + 1 == o.1 || idx == o.2 + 1) && o.2 - o.1 < NEIGHBOURS)
        {
            if idx < *lo {
                kept.snippet = format!("{} … {}", h.snippet, kept.snippet);
                *lo = idx;
            } else {
                kept.snippet = format!("{} … {}", kept.snippet, h.snippet);
                *hi = idx;
            }
            kept.how = both(&kept.how, &h.how);
            continue;
        }
        if out.len() >= limit || out.iter().filter(|o| of_item(o)).count() >= PER_ITEM {
            continue;
        }
        out.push((h, idx, idx));
    }
    out.into_iter().map(|(h, ..)| h).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: u64 = 86_400_000;

    #[test]
    fn queries() {
        let q = parse_kb_query(
            r#"retry "back off" -redis migrat* agent:codex since:7d"#,
            10 * 86_400_000,
        )
        .unwrap();
        assert_eq!(q.fts, r#""retry" "back off" "migrat"* NOT "redis""#);
        assert_eq!(q.words, ["retry", "back off", "migrat"]);
        assert_eq!(q.agent.as_deref(), Some("codex"));
        assert_eq!(q.since_ms, Some(3 * 86_400_000));
        // Nothing typed is an operator by accident.
        assert_eq!(parse_kb_query("a AND (b", 0).unwrap().fts, r#""a" "AND" "(b""#);
        assert!(parse_kb_query("-only", 0).is_err());
        assert_eq!(parse_kb_query("agent:claude", 0).unwrap().fts, "");
        assert!(parse_kb_query("since:soon x", 0).is_err());
        // Meaning search's: which kind, and the words left out on their own.
        assert_eq!(q.not, r#""redis""#);
        let m = parse_kb_query("cats -dog -bird by:meaning", 0).unwrap();
        assert_eq!((m.by.as_deref(), m.not.as_str()), (Some("meaning"), r#""dog" OR "bird""#));
        assert_eq!(m.words, ["cats"]);
        assert_eq!(m.not_words, ["dog", "bird"]);
        assert!(parse_kb_query("x by:vibes", 0).is_err());
        // A control character is never part of the expression (a NUL would end it early).
        assert_eq!(parse_kb_query("a\u{0}b \"c\u{1} d\" \u{0}", 0).unwrap().fts, r#""ab" "c d""#);
    }

    #[test]
    fn the_knowledge_bases_words() {
        let day = 86_400_000;
        let q = parse_kb_query(
            "retry kind:note,doc kind:session project:web root:docs file:src/retry.rs \
             since:30d before:7d wrote:agent machine:laptop2 -flaky",
            100 * day,
        )
        .unwrap();
        assert_eq!(q.fts, r#""retry" NOT "flaky""#);
        assert_eq!(q.kinds, [HitKind::Note, HitKind::Doc, HitKind::Session]);
        assert_eq!(q.project.as_deref(), Some("web"));
        assert_eq!(q.root.as_deref(), Some("docs"));
        assert_eq!(q.file.as_deref(), Some("src/retry.rs"));
        assert_eq!((q.since_ms, q.before_ms), (Some(70 * day), Some(93 * day)));
        assert_eq!(q.wrote.as_deref(), Some("agent"));
        assert_eq!(q.machine.as_deref(), Some("laptop2"));
        // The machine is the asked daemon's to act on: the rest goes to each machine.
        assert_eq!(
            take_machine(r#"retry machine:laptop2 "machine:x y" -machine:z -"a b" kind:note"#),
            (
                r#"retry "machine:x y" -machine:z -"a b" kind:note"#.to_owned(),
                Some("laptop2".to_owned())
            )
        );
        assert_eq!(take_machine(" retry  policy "), ("retry policy".to_owned(), None));
        // What isn't one of the words says which are.
        let e = parse_kb_query("x kind:memo", 0).unwrap_err();
        assert!(e.starts_with("kind:memo: say one of session, note"), "{e}");
        assert!(parse_kb_query("x wrote:nobody", 0).is_err());
        assert!(parse_kb_query("x before:then", 0).is_err());
        // A phrase, or a word left out, is text and no filter.
        assert_eq!(parse_kb_query(r#""kind:note" -project:web x"#, 0).unwrap().kinds, []);
    }

    fn hit(item: &str, idx: u32, kind: HitKind, part: &str, score: f64) -> KbHit {
        KbHit {
            addr: format!("k:{item}/{idx}"),
            item: item.into(),
            idx,
            uri: format!("kb://{item}"),
            kind,
            part: part.into(),
            title: None,
            heading: None,
            snippet: format!("{item}{idx}"),
            at_ms: 1000 * DAY,
            project: None,
            project_name: None,
            workspace_name: None,
            workspace: None,
            profile: None,
            agent: None,
            writer: Some(Writer::Agent),
            machine: None,
            how: "words".into(),
            score,
        }
    }

    fn order(hits: &[KbHit]) -> Vec<&str> {
        hits.iter().map(|h| h.snippet.as_str()).collect()
    }

    /// An older linked machine's chat hit (chats were removed 2026-12-08) is left out, and the
    /// rest of its answer read.
    #[test]
    fn a_hit_of_a_kind_ptyro_no_longer_has_is_left_out() {
        let mut v = serde_json::to_value(KbHits {
            hits: vec![hit("a", 1, HitKind::Note, "text", 1.0)],
            ..KbHits::default()
        })
        .unwrap();
        let chat = serde_json::json!({ "addr": "7f3k/01jb", "item": "01jb", "node": "01jc",
            "kind": "chat", "part": "user", "snippet": "hi", "at_ms": 1, "how": "words", "score": 1.0 });
        v["hits"].as_array_mut().unwrap().insert(0, chat);
        let back: KbHits = serde_json::from_value(v).unwrap();
        assert_eq!(back.hits.len(), 1);
        assert_eq!(back.hits[0].item, "a");
    }

    #[test]
    fn every_kind_has_its_words_and_its_place() {
        for k in HitKind::ALL {
            assert_eq!(HitKind::parse(k.as_str()), Some(*k));
            // What a kind is stored as reads back as that kind.
            let (item, chunks) = k.stored();
            let chunk = chunks.first().copied().unwrap_or(match item {
                ItemKind::Session => ChunkKind::User,
                ItemKind::Commit => ChunkKind::Message,
                ItemKind::Shell => ChunkKind::Command,
                _ => ChunkKind::Text,
            });
            assert_eq!(HitKind::of(item, chunk), *k);
        }
        assert_eq!(HitKind::of(ItemKind::Commit, ChunkKind::Path), HitKind::Commit);
        assert_eq!(HitKind::of(ItemKind::Shell, ChunkKind::Output), HitKind::Command);
        assert!(HitKind::words().starts_with("session, note, doc"));
    }

    #[test]
    fn ranked_by_kind_age_and_place() {
        // The same fused score: the kind decides (§25.8's table, in its order).
        let w = |k, part, writer| kind_weight(k, part, writer);
        let table = [
            w(HitKind::Note, "text", Some(Writer::User)),
            w(HitKind::Note, "text", Some(Writer::Agent)),
            w(HitKind::Doc, "text", None),
            w(HitKind::Comment, "comment", None),
            w(HitKind::Session, "assistant", None),
            w(HitKind::Commit, "message", None),
            w(HitKind::Path, "path", None),
            w(HitKind::Code, "code", None),
            w(HitKind::Command, "command", None),
            w(HitKind::Command, "output", None),
        ];
        assert!(table.windows(2).all(|p| p[0] > p[1]), "{table:?}");
        assert_eq!(w(HitKind::Session, "card", None), w(HitKind::Session, "summary", None));
        assert_eq!(w(HitKind::Doc, "text", None), 1.0);
        assert!(w(HitKind::Session, "tool", None) < w(HitKind::Session, "user", None));

        // Age: what happened fades to 0.85, by half of the rest in 180 days; a note doesn't.
        let now = 2000 * DAY;
        assert_eq!(age_weight(HitKind::Session, now, now), 1.0);
        assert!((age_weight(HitKind::Session, now - 180 * DAY, now) - 0.925).abs() < 1e-9);
        assert!(age_weight(HitKind::Commit, 0, now) < 0.851);
        assert_eq!(age_weight(HitKind::Note, 0, now), 1.0);
        assert_eq!(age_weight(HitKind::Session, now + DAY, now), 1.0, "a clock ahead");

        let mut old = hit("old", 0, HitKind::Session, "user", 1.0);
        old.at_ms = 0;
        let mut here = hit("here", 0, HitKind::Session, "user", 0.9);
        here.project = Some("p1".into());
        let hits = vec![
            hit("code", 0, HitKind::Code, "code", 1.0),
            old,
            hit("new", 0, HitKind::Session, "user", 1.0),
            hit("note", 0, HitKind::Note, "text", 1.0),
            here,
        ];
        let ranked = rank(hits.clone(), 1000 * DAY, None, 10);
        assert_eq!(order(&ranked), ["note0", "new0", "here0", "old0", "code0"]);
        // Where you are lifts a hit, and filters nothing.
        let ranked = rank(hits, 1000 * DAY, Some("p1"), 10);
        assert_eq!(order(&ranked), ["note0", "here0", "new0", "old0", "code0"]);
        assert!((ranked[1].score - 0.9 * 0.9 * HERE).abs() < 1e-9);
    }

    #[test]
    fn two_hits_an_item_and_neighbours_as_one() {
        let s = |idx, score| hit("s", idx, HitKind::Session, "user", score);
        // One long session matching everywhere can't fill the page: two hits of it.
        let hits = vec![
            s(10, 0.9),
            s(20, 0.8),
            s(30, 0.7),
            s(40, 0.6),
            hit("d", 0, HitKind::Doc, "text", 0.1),
        ];
        assert_eq!(order(&rank(hits, 0, None, 10)), ["s10", "s20", "d0"]);
        // Neighbouring chunks are one hit, its snippets in the item's order, found both ways
        // when either was; it counts once against the item's two.
        let mut near = s(11, 0.5);
        near.how = "meaning".into();
        let hits = vec![s(10, 0.9), s(20, 0.8), near, s(9, 0.4), s(30, 0.3)];
        let ranked = rank(hits, 0, None, 10);
        assert_eq!(order(&ranked), ["s9 … s10 … s11", "s20"]);
        assert_eq!((ranked[0].how.as_str(), ranked[0].idx), ("both", 10));
        assert_eq!(ranked[1].how, "words");
        // A hit takes in two neighbours and no more: the next one is a hit of its own.
        let hits = vec![s(1, 0.9), s(2, 0.8), s(3, 0.7), s(4, 0.6), s(5, 0.5)];
        assert_eq!(order(&rank(hits, 0, None, 10)), ["s1 … s2 … s3", "s4 … s5"]);
        // Whatever kinds its chunks are of: a file's path, comment and code are one item.
        let f = |idx, kind, part: &str, score| hit("f", idx, kind, part, score);
        let hits = vec![
            f(0, HitKind::Path, "path", 0.9),
            f(4, HitKind::Comment, "comment", 0.8),
            f(8, HitKind::Code, "code", 0.7),
            f(5, HitKind::Code, "code", 0.6),
        ];
        let ranked = rank(hits, 0, None, 10);
        assert_eq!(order(&ranked), ["f4 … f5", "f0"]);
        assert_eq!(ranked[0].kind, HitKind::Comment, "the better chunk's kind");
        // At most two hits an item: chunks far apart aren't joined, and the third is dropped.
        let d = |n: u32, score| hit("d", n, HitKind::Doc, "text", score);
        assert_eq!(rank(vec![d(1, 0.9), d(10, 0.8), d(20, 0.7)], 0, None, 10).len(), 2);
        // The limit counts hits, after joining.
        let hits = vec![
            s(1, 0.9),
            s(2, 0.8),
            hit("a", 0, HitKind::Doc, "text", 0.7),
            hit("b", 0, HitKind::Doc, "text", 0.6),
        ];
        assert_eq!(order(&rank(hits, 0, None, 2)), ["s1 … s2", "a0"]);
        assert!(rank(Vec::new(), 0, None, 5).is_empty());
    }
}
