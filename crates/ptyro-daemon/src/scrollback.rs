//! Scrollback as a client asks for it (`ReadScrollback { view }`, SPEC §5.4a): the terminal's
//! own lines, or an agent's conversation drawn above its live screen.
//!
//! An agent that draws its own full-screen UI (Claude Code, Codex, agy) runs on the alternate
//! screen, which keeps no history: its conversation is read from its transcript instead, the
//! file the knowledge base finds (`kb::sessions`), by a [`HistoryReader`] the session keeps
//! ([`Read`]) so that each request reads only what was added. When that file is gone, what the
//! knowledge base kept of the conversation stands in (`ScrollbackSource::Stored`, no tool
//! output). Nothing here is stored, so a private session's conversation is shown too: the
//! knowledge base's gate is not asked. Text sent to a paired device goes through the knowledge
//! base's redactor first; a local client sees it as it is.

use std::io::{Read as _, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ptyro_agents::TranscriptAt;
use ptyro_agents::history::{HistoryFormat, HistoryReader};
use ptyro_core::config::AgentScrollback;
use ptyro_core::conversation::{Entry, Said, Shown, Tool};
use ptyro_core::kb::redact::Redactor;
use ptyro_core::kb::{ChunkKind, KbChunk};
use ptyro_core::screen::{ScrollbackDoc, ScrollbackSource, ScrollbackView};
use ptyro_core::session::{ProcessState, SessionKind};
use ptyro_core::sync::MutexExt;
use ptyro_core::{Error, ErrorCode, now_ms};
use ptyro_term::conversation::{Look, conversation_doc};
use ptyro_term::emulator::Emulator as _;

use crate::daemon::Daemon;
use crate::kb::sessions::file_id;
use crate::session::Session;

/// The most of a transcript read at once; a longer one is read in several pieces.
const PIECE: u64 = 32 << 20;

/// What the knowledge base's stand-in says first.
pub(crate) const STORED_NOTICE: &str = "From the knowledge base: the agent's transcript file is gone, and tool output isn't kept there.";

/// A conversation as copy mode last read it: its file, and where the reading stopped.
pub(crate) struct Read {
    conversation: String,
    path: PathBuf,
    /// The file's identity (device, inode) and length when it was read.
    id: (u64, u64),
    len: u64,
    reader: HistoryReader,
}

/// What a session's meta says of its conversation.
struct Want {
    name: String,
    adapter: String,
    format: HistoryFormat,
    conversation: String,
    cwd: PathBuf,
    hook: Option<PathBuf>,
    profile: String,
    turns: u32,
}

/// Why a session has no conversation to show.
enum Why {
    NotAgent {
        name: String,
        shell: bool,
    },
    NoHistory {
        name: String,
        adapter: String,
    },
    NoConversation {
        name: String,
        adapter: String,
    },
    NotWritten {
        name: String,
        adapter: String,
    },
    Gone {
        name: String,
        kb_on: bool,
    },
    Secrets {
        name: String,
        profile: String,
    },
    /// Drawing it failed (a bug): the next request reads the file again.
    Broken {
        name: String,
    },
}

impl Why {
    /// In plain words, with the fix where there is one.
    fn error(self) -> Error {
        match self {
            Why::NotAgent { name, shell: true } => Error::new(
                ErrorCode::Unsupported,
                format!(
                    "{name} is a shell, not an agent: its scrollback is the terminal's own lines"
                ),
            ),
            Why::NotAgent { name, shell: false } => Error::new(
                ErrorCode::Unsupported,
                format!(
                    "{name} isn't an agent's session: its scrollback is the terminal's own lines"
                ),
            ),
            Why::NoHistory { name, adapter } => Error::new(
                ErrorCode::Unsupported,
                format!(
                    "{name} runs {adapter}, whose transcript ptyro can't read: its scrollback is the terminal's own lines"
                ),
            ),
            Why::NoConversation { name, adapter } => Error::new(
                ErrorCode::NotFound,
                format!(
                    "ptyro doesn't know which conversation {name} is in yet: {adapter} says when it starts one, so send it a first prompt and look again"
                ),
            ),
            Why::NotWritten { name, adapter } => Error::new(
                ErrorCode::NotFound,
                format!(
                    "{adapter} hasn't written {name}'s transcript yet: it does after the first reply"
                ),
            ),
            Why::Gone { name, kb_on: true } => Error::new(
                ErrorCode::NotFound,
                format!(
                    "{name}'s transcript file is gone, and the knowledge base kept none of this conversation"
                ),
            ),
            Why::Gone { name, kb_on: false } => Error::new(
                ErrorCode::NotFound,
                format!(
                    "{name}'s transcript file is gone: switch the knowledge base on in the settings (Knowledge → enabled) and it keeps conversations from now on, for when their files go"
                ),
            ),
            Why::Secrets { name, profile } => Error::new(
                ErrorCode::Unsupported,
                format!(
                    "{name}'s conversation isn't sent to a paired device while profile {profile}'s secrets can't be read to hide them: once its secret commands run again, it shows"
                ),
            ),
            Why::Broken { name } => Error::internal(format!(
                "{name}'s conversation couldn't be drawn; ptyro reads it again the next time you look"
            )),
        }
    }
}

impl Daemon {
    /// `s`'s scrollback as `view` asks (SPEC §5.4a). `lines`: copy mode's deep request (`gg`
    /// at the top), which may reach into the recording for the terminal's lines and takes
    /// every entry of a conversation. `device`: the caller is a paired device, so the
    /// conversation's text is redacted.
    pub(crate) async fn read_scrollback(
        self: &Arc<Self>,
        s: Arc<Session>,
        lines: Option<u32>,
        view: ScrollbackView,
        device: bool,
    ) -> Result<ScrollbackDoc, Error> {
        match view {
            ScrollbackView::Terminal => terminal(s, lines).await,
            ScrollbackView::Conversation => {
                self.conversation(&s, lines, device).await.map_err(Why::error)
            }
            ScrollbackView::Auto => {
                if self.config().ui.agent_scrollback == AgentScrollback::Conversation
                    && own_screen(&s)
                    && let Ok(doc) = self.conversation(&s, lines, device).await
                {
                    return Ok(doc);
                }
                terminal(s, lines).await
            }
        }
    }

    /// The conversation drawn above the live screen, from its file, else from the knowledge
    /// base.
    async fn conversation(
        self: &Arc<Self>,
        s: &Arc<Session>,
        lines: Option<u32>,
        device: bool,
    ) -> Result<ScrollbackDoc, Why> {
        let want = want(s)?;
        let redactor = match device {
            true => Some(self.kb_redactor(Some(&want.profile)).await.map_err(|_| {
                Why::Secrets { name: want.name.clone(), profile: want.profile.clone() }
            })?),
            false => None,
        };
        let (screen, cols) = {
            let term = s.term.locked();
            (ptyro_term::frame::scrollback_doc(&term.emu, 0), term.emu.size().cols)
        };
        let utc_offset_s = i64::try_from(now_ms() / 1000)
            .ok()
            .and_then(ptyro_pty::local_offset_at)
            .and_then(|o| i32::try_from(o).ok())
            .unwrap_or(0);
        let look = |source| Look { cols, utc_offset_s, deep: lines.is_some(), source };
        // One reader a session: two requests at once read the file one after the other.
        let mut slot = s.history.lock().await;
        let was = slot.take().filter(|r| r.conversation == want.conversation);
        let had = was.is_some();
        // The file read before, when it is still there (no need to look for it again).
        let mut read = None;
        if let Some(r) = was {
            let (path, format, conversation) =
                (r.path.clone(), want.format, want.conversation.clone());
            read = blocking(move || read_on(Some(r), &path, format, &conversation)).await;
        }
        if read.is_none() {
            let home = self.agent_home(&want.adapter, Some(&want.profile)).await.ok().flatten();
            let (adapter, conversation) = (want.adapter.clone(), want.conversation.clone());
            let (cwd, hook, format) = (want.cwd.clone(), want.hook.clone(), want.format);
            read = blocking(move || {
                let adapter = ptyro_agents::adapter(&adapter);
                let home = home?;
                let at = TranscriptAt {
                    home: &home,
                    cwd: &cwd,
                    conversation: &conversation,
                    hook: hook.as_deref(),
                };
                read_on(None, &adapter.transcript(&at)?, format, &conversation)
            })
            .await;
        }
        if let Some(r) = read {
            let look = look(ScrollbackSource::Conversation);
            let drawn = blocking(move || {
                let doc = draw(r.reader.entries(), redactor.as_ref(), &screen, &look);
                Some((r, doc))
            })
            .await;
            let Some((r, doc)) = drawn else {
                return Err(Why::Broken { name: want.name });
            };
            *slot = Some(r);
            return Ok(doc);
        }
        drop(slot);
        // No file to read: what the knowledge base kept, when it kept anything.
        if let Some(entries) = self.stored(&want.adapter, &want.conversation).await {
            return Ok(draw(&entries, redactor.as_ref(), &screen, &look(ScrollbackSource::Stored)));
        }
        Err(match had || want.turns > 0 {
            true => Why::Gone { name: want.name, kb_on: self.config().kb.enabled },
            false => Why::NotWritten { name: want.name, adapter: want.adapter },
        })
    }

    /// What the knowledge base kept of a conversation, as entries, after a notice that says
    /// so. `None`: it is off, or kept nothing.
    async fn stored(&self, adapter: &str, conversation: &str) -> Option<Vec<Entry>> {
        let db = self.kb_db().ok()?;
        let item = db.item_by_uri(format!("session://{adapter}/{conversation}")).await.ok()??;
        let entries = from_chunks(&db.chunks(item.id, 0, 0).await.ok()?);
        if entries.is_empty() {
            return None;
        }
        let notice = Entry { at_ms: 0, said: Said::Notice(STORED_NOTICE.to_owned()) };
        Some(std::iter::once(notice).chain(entries).collect())
    }
}

/// The terminal's own lines, as before: an explicit count may reach past memory into the
/// recording (M8.2).
async fn terminal(s: Arc<Session>, lines: Option<u32>) -> Result<ScrollbackDoc, Error> {
    match lines {
        Some(n) => tokio::task::spawn_blocking(move || s.scrollback_deep(n))
            .await
            .map_err(|e| Error::internal(e.to_string())),
        None => Ok(s.scrollback(u32::MAX)),
    }
}

/// Whether the agent hides its history from the terminal: it draws its own full-screen UI (on
/// the alternate screen), or it no longer runs (what is left is its last screen).
fn own_screen(s: &Session) -> bool {
    let running = matches!(s.meta.locked().state, ProcessState::Running | ProcessState::Starting);
    !running || s.term.locked().emu.modes().alt_screen
}

/// Where `s`'s conversation is, or why it has none.
fn want(s: &Session) -> Result<Want, Why> {
    let m = s.meta.locked();
    let name = m.name.clone();
    if m.kind != SessionKind::Agent {
        return Err(Why::NotAgent { name, shell: m.kind == SessionKind::Shell });
    }
    let Some(adapter) = m.adapter.clone() else {
        return Err(Why::NotAgent { name, shell: false });
    };
    let Some(format) = ptyro_agents::adapter(&adapter).history() else {
        return Err(Why::NoHistory { name, adapter });
    };
    let Some(conversation) = m.conversation.clone() else {
        return Err(Why::NoConversation { name, adapter });
    };
    Ok(Want {
        name,
        adapter,
        format,
        conversation,
        cwd: m.cwd.clone(),
        hook: m.transcript.clone(),
        profile: m.place.profile.clone(),
        turns: m.turns,
    })
}

/// Blocking work off the runtime (a task that panicked reads as nothing found).
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Option<T> + Send + 'static) -> Option<T> {
    tokio::task::spawn_blocking(f).await.ok().flatten()
}

/// `entries` drawn over `screen`, their text redacted first when it goes to a device.
fn draw(
    entries: &[Entry],
    redactor: Option<&Redactor>,
    screen: &ScrollbackDoc,
    look: &Look,
) -> ScrollbackDoc {
    match redactor {
        None => conversation_doc(entries, screen, look),
        Some(r) => conversation_doc(&redacted(entries, r), screen, look),
    }
}

/// A copy of `entries` with every secret in their text replaced.
fn redacted(entries: &[Entry], r: &Redactor) -> Vec<Entry> {
    let mut entries = entries.to_vec();
    for e in &mut entries {
        for text in e.said.texts_mut() {
            let hidden = r.redact(text);
            if hidden.hits > 0 {
                *text = hidden.text;
            }
        }
    }
    entries
}

/// Read `path` on from where `was` stopped, when it is the same file and no shorter (it only
/// grew); else from the start with a new reader (a `/clear`'s new conversation, a file put in
/// its place, one cut back). `None`: the file can't be read.
fn read_on(
    was: Option<Read>,
    path: &Path,
    format: HistoryFormat,
    conversation: &str,
) -> Option<Read> {
    let mut file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    let (id, len) = (file_id(&meta), meta.len());
    let mut r = match was {
        Some(r)
            if r.path == path
                && r.id == id
                && len >= r.len
                && r.reader.format() == format
                && ends_line(&mut file, r.reader.to()) =>
        {
            r
        }
        _ => Read {
            conversation: conversation.to_owned(),
            path: path.to_owned(),
            id,
            len: 0,
            reader: HistoryReader::new(format),
        },
    };
    loop {
        let from = r.reader.to();
        if from >= len {
            break;
        }
        file.seek(SeekFrom::Start(from)).ok()?;
        let mut bytes = Vec::new();
        (&mut file).take(PIECE.min(len - from)).read_to_end(&mut bytes).ok()?;
        r.reader.feed(&bytes, from);
        // (A line not ended yet waits for the next request.)
        if r.reader.to() <= from {
            break;
        }
    }
    r.len = len;
    Some(r)
}

/// Whether `at` stands after a line's end: where it doesn't, the file was cut back and has
/// grown past it again.
fn ends_line(file: &mut std::fs::File, at: u64) -> bool {
    if at == 0 {
        return true;
    }
    let mut before = [0u8; 1];
    file.seek(SeekFrom::Start(at - 1)).is_ok()
        && file.read_exact(&mut before).is_ok()
        && before[0] == b'\n'
}

/// A conversation rebuilt from the knowledge base's chunks of it, in their order: what was
/// said, each tool's title (no output: none is kept), a compaction's summary. A message cut in
/// several chunks (one anchor) is one entry again.
fn from_chunks(chunks: &[KbChunk]) -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    let mut last: Option<(ChunkKind, &str)> = None;
    for c in chunks {
        let said = match c.kind {
            ChunkKind::User => Said::User(c.text.clone()),
            ChunkKind::Assistant => Said::Assistant(c.text.clone()),
            ChunkKind::Summary => Said::Summary(c.text.clone()),
            ChunkKind::Tool => Said::Tool(tool(&c.text)),
            _ => {
                last = None;
                continue;
            }
        };
        let anchor = c.anchor.as_deref();
        let more = c.kind != ChunkKind::Tool && anchor.is_some_and(|a| last == Some((c.kind, a)));
        last = anchor.map(|a| (c.kind, a));
        if more && let Some(prev) = entries.last_mut() {
            if let Said::User(t) | Said::Assistant(t) | Said::Summary(t) = &mut prev.said {
                t.push_str("\n\n");
                t.push_str(&c.text);
            }
            continue;
        }
        entries.push(Entry { at_ms: c.at_ms, said });
    }
    entries
}

/// A tool call from the title the knowledge base kept: `Name: input`, or the name alone.
fn tool(title: &str) -> Tool {
    let (name, title) = match title.split_once(": ") {
        Some((name, rest)) if !name.is_empty() && !name.contains(char::is_whitespace) => {
            (name.to_owned(), rest.to_owned())
        }
        _ => (title.to_owned(), String::new()),
    };
    Tool { name, title, shown: Shown::Nothing, error: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chunk(idx: u32, kind: ChunkKind, anchor: Option<&str>, text: &str) -> KbChunk {
        KbChunk {
            seq: i64::from(idx),
            item: "i".into(),
            idx,
            kind,
            anchor: anchor.map(str::to_owned),
            heading: None,
            text: text.into(),
            meta: None,
            at_ms: u64::from(idx),
        }
    }

    #[test]
    fn chunks_become_entries_in_order() {
        let chunks = [
            chunk(0, ChunkKind::Card, None, "the card"),
            chunk(1, ChunkKind::User, Some("u1"), "fix the bug"),
            chunk(2, ChunkKind::Assistant, Some("a1"), "first half"),
            chunk(3, ChunkKind::Assistant, Some("a1"), "second half"),
            chunk(4, ChunkKind::Tool, Some("a1"), "Bash: cargo test"),
            chunk(5, ChunkKind::Tool, Some("a1"), "Read: src/lib.rs"),
            chunk(6, ChunkKind::Tool, Some("a2"), "TodoWrite"),
            chunk(7, ChunkKind::Summary, Some("s"), "so far"),
            chunk(8, ChunkKind::Assistant, Some("a3"), "done"),
        ];
        let tool = |name: &str, title: &str| {
            Said::Tool(Tool {
                name: name.into(),
                title: title.into(),
                shown: Shown::Nothing,
                error: false,
            })
        };
        let said: Vec<Said> = from_chunks(&chunks).into_iter().map(|e| e.said).collect();
        assert_eq!(
            said,
            vec![
                Said::User("fix the bug".into()),
                Said::Assistant("first half\n\nsecond half".into()),
                tool("Bash", "cargo test"),
                tool("Read", "src/lib.rs"),
                tool("TodoWrite", ""),
                Said::Summary("so far".into()),
                Said::Assistant("done".into()),
            ]
        );
    }

    #[test]
    fn a_title_that_is_no_name_stays_whole() {
        let t = tool("a long title: with a colon");
        assert_eq!((t.name.as_str(), t.title.as_str()), ("a long title: with a colon", ""));
        let t = tool("mcp__ptyro__recall: scrollback");
        assert_eq!((t.name.as_str(), t.title.as_str()), ("mcp__ptyro__recall", "scrollback"));
    }

    #[test]
    fn redaction_rewrites_every_text() {
        let (r, _) = Redactor::new(vec![("hunter2secret".into(), "<secret:PW>".into())], &[]);
        let entries = vec![
            Entry { at_ms: 0, said: Said::User("pw hunter2secret".into()) },
            Entry {
                at_ms: 0,
                said: Said::Tool(Tool {
                    name: "Bash".into(),
                    title: "echo hunter2secret".into(),
                    shown: Shown::Output("hunter2secret\n".into()),
                    error: false,
                }),
            },
        ];
        let out = redacted(&entries, &r);
        let all: String = out
            .into_iter()
            .flat_map(|mut e| e.said.texts_mut().into_iter().map(|t| t.clone()).collect::<Vec<_>>())
            .collect();
        assert!(!all.contains("hunter2secret"), "{all}");
        assert!(all.contains("<secret:PW>"), "{all}");
    }

    #[test]
    fn a_grown_file_is_read_on_and_a_new_one_from_the_start() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.jsonl");
        std::fs::write(&path, "one\n").unwrap();
        let r = read_on(None, &path, HistoryFormat::Claude, "c").unwrap();
        assert_eq!(r.len, 4);
        let id = r.id;
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, b"two\n"))
            .unwrap();
        let r = read_on(Some(r), &path, HistoryFormat::Claude, "c").unwrap();
        assert_eq!((r.len, r.id), (8, id));
        // Shorter: a new reader, from the start.
        std::fs::write(&path, "x\n").unwrap();
        let r = read_on(Some(r), &path, HistoryFormat::Claude, "c").unwrap();
        assert_eq!(r.len, 2);
        assert!(read_on(None, &dir.path().join("none"), HistoryFormat::Claude, "c").is_none());
    }
}
