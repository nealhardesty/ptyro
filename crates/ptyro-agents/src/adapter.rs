//! The adapter contract (SPEC §8.1): how to launch and resume an agent, how its hooks, titles and
//! screens map onto normalized [`Signal`]s, how to answer its permission prompt, and how to stop
//! it gracefully. Everything here is synchronous and pure except [`random_hex`]/[`uuid_v4`];
//! the daemon does the I/O (writing integration files, running sidecars).

use std::path::{Path, PathBuf};
use std::time::Duration;

use ptyro_core::config::AgentDef;
use ptyro_core::status::Signal;
use serde_json::Value;

use crate::transcript::{Transcript, TranscriptAt};

/// What an adapter can do (SPEC §8.1 capabilities).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Caps {
    /// ptyro chooses the conversation id at launch.
    pub preset_conversation: bool,
    /// The id is learned from hooks or events.
    pub learn_conversation: bool,
    pub resume: bool,
    pub hooks: bool,
    pub osc_status: bool,
    pub title_status: bool,
    /// A reliable "blocked on permission" signal.
    pub permission_signal: bool,
    pub turn_end_signal: bool,
    /// The permission prompt can be answered by ptyro (keys or API).
    pub answer: bool,
}

/// Inputs for a launch.
pub struct LaunchCtx<'a> {
    /// The configured agent name (`claude`, `claude-work`, `aider`).
    pub agent: &'a str,
    pub def: &'a AgentDef,
    /// `command` + `args` from config (or the built-in CLI).
    pub base_argv: Vec<String>,
    /// ptyro's session id (hooks report it back via `PTYRO_SESSION_ID`).
    pub session: &'a str,
    /// The session's name (Claude's `-n`).
    pub name: &'a str,
    pub cwd: &'a Path,
    /// `<data>/integrations`.
    pub integrations: &'a Path,
    /// Absolute path of the `ptyro` binary, for hook commands.
    pub ptyro: &'a str,
    /// A free port, for adapters that run a server (OpenCode).
    pub port: Option<u16>,
    /// The agent's config dir under this session's profile (`CODEX_HOME`, `CLAUDE_CONFIG_DIR`).
    pub agent_home: Option<PathBuf>,
    /// The project's main checkout (Codex directory trust).
    pub project_root: Option<&'a Path>,
    /// Give the session the knowledge base's tools (SPEC §25.9): the daemon's socket, which
    /// `ptyro mcp` is told with the session's id. `None`: no tools (`kb.tools`, the agent's
    /// `kb = false`, the knowledge base off).
    pub kb: Option<&'a Path>,
    /// With them, the tool that writes a note (`remember`; `kb.remember`).
    pub remember: bool,
}

/// The knowledge base's tools (SPEC §25.9), as `ptyro mcp` names them: the two that read,
/// then `remember`, which writes a note.
pub const KB_TOOLS: [&str; 3] = ["recall", "recall_read", "remember"];

/// The tools a session is given: all of them, or without `remember` (`kb.remember = false`).
pub fn kb_tools(remember: bool) -> &'static [&'static str] {
    if remember { &KB_TOOLS } else { &KB_TOOLS[..2] }
}

/// What tells `ptyro mcp` to offer `remember` (the daemon refuses it anyway when it may not).
pub const KB_REMEMBER_ENV: &str = "PTYRO_KB_REMEMBER";

/// The environment `ptyro mcp` is started with in a session: which session, which daemon,
/// and whether it may write notes.
/// (Who is asking is the kernel's word, never this: the daemon places the caller's process.)
pub fn kb_env(ctx: &LaunchCtx<'_>, socket: &Path) -> Vec<(&'static str, String)> {
    let mut env = vec![
        ("PTYRO_SESSION_ID", ctx.session.to_owned()),
        ("PTYRO_SOCKET", socket.to_string_lossy().into_owned()),
    ];
    if ctx.remember {
        env.push((KB_REMEMBER_ENV, "1".to_owned()));
    }
    env
}

/// A side channel the daemon runs next to the session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sidecar {
    /// OpenCode's embedded server: SSE `/event` with basic auth.
    OpenCode { port: u16, password: String },
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchPlan {
    pub argv: Vec<String>,
    pub env: Vec<(String, String)>,
    /// Integration files to write (absolute paths under `integrations`; SPEC §8.1).
    pub files: Vec<(PathBuf, String)>,
    /// The conversation id ptyro pre-assigned.
    pub conversation: Option<String>,
    pub sidecar: Option<Sidecar>,
}

/// One step of a graceful stop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopStep {
    /// Only if the agent is working: these keys (interrupt the turn).
    InterruptKeys(Vec<u8>),
    /// Type these keys.
    Keys(Vec<u8>),
    /// Wait this long for the process to exit.
    Wait(Duration),
}

/// The answer to a permission prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Allow,
    /// Allow, and don't ask again for this kind of action.
    Always,
    Deny,
}

impl Decision {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "allow" | "yes" | "y" | "approve" => Self::Allow,
            "always" | "a" => Self::Always,
            "deny" | "no" | "n" | "reject" => Self::Deny,
            _ => return None,
        })
    }
}

pub trait Adapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn caps(&self) -> Caps;
    fn launch(&self, ctx: &LaunchCtx<'_>) -> Result<LaunchPlan, String>;
    /// Relaunch into an existing conversation.
    fn resume(&self, ctx: &LaunchCtx<'_>, conversation: &str) -> Result<LaunchPlan, String>;
    /// A hook payload (from `ptyro hook <adapter> <event>`) as signals.
    fn on_hook(&self, event: &str, payload: &Value) -> Vec<Signal> {
        let _ = (event, payload);
        Vec::new()
    }
    /// The window title (OSC 0/2) as a medium-confidence status, where the agent encodes one.
    fn on_title(&self, title: &str) -> Option<Signal> {
        let _ = title;
        None
    }
    /// OSC 7501 `done` from this agent means "turn over, waiting for you" (agents) rather than
    /// "task complete" (one-shot tools).
    fn done_means_idle(&self) -> bool {
        true
    }
    /// A status read off the screen, for dialogs that come before any hook (trust, login,
    /// updates). Medium confidence; only consulted while no hook or OSC 7501 has spoken.
    fn on_screen(&self, screen: &str) -> Option<Signal> {
        let _ = screen;
        None
    }
    /// The status the screen shows, for an agent started by hand in a shell session, so with
    /// none of ptyro's hooks (UX1.4): working, blocked on a dialog, else idle. Low confidence;
    /// `None` when this agent's screen says nothing ptyro can read.
    fn screen_status(&self, screen: &str) -> Option<Signal> {
        let _ = screen;
        None
    }
    /// Whether the screen shows the input box (prompt delivery fallback, SPEC §8.2/§8.4).
    fn ready(&self, screen: &str) -> bool {
        let _ = screen;
        false
    }
    /// Whether a hook's idle is not enough for typed input: the input box must be on screen
    /// too. Claude's `SessionStart` comes while a resumed one still loads its transcript, and an
    /// Enter typed then is lost (encoded for keyboard modes it hasn't turned on yet).
    fn ready_needs_screen(&self) -> bool {
        false
    }
    /// Whether it is known to drop a prompt's Enter while it says it is idle, so ptyro may press
    /// Enter again (WIN8, SPEC §8.2): Codex 0.166 does, as it starts. Off for every other agent:
    /// in Claude's dialogs Enter is "Yes", and its box has never been seen to drop one, so a
    /// prompt left in its box is reported, never entered again.
    fn drops_enter(&self) -> bool {
        false
    }
    /// What sits in its input box, typed and not sent, when it shows one: a prompt whose Enter
    /// was dropped (Codex 0.166 is busy for a moment after it first says idle) is still there.
    fn pending_input(&self, screen: &str) -> Option<String> {
        let _ = screen;
        None
    }
    /// Keys that answer the permission prompt on screen, where the agent takes keys.
    fn answer(&self, d: Decision) -> Option<Vec<u8>> {
        let _ = d;
        None
    }
    /// Keys that answer whatever question is on `screen` (a folder-trust dialog takes other
    /// keys than a permission prompt); by default, [`Adapter::answer`].
    fn answer_screen(&self, screen: &str, d: Decision) -> Option<Vec<u8>> {
        let _ = screen;
        self.answer(d)
    }
    fn stop(&self) -> Vec<StopStep> {
        vec![StopStep::Wait(Duration::ZERO)]
    }
    /// The file this agent keeps a conversation in, for the knowledge base (SPEC §25.6.1):
    /// the one a hook named when it is that conversation's, else where the agent puts it.
    /// `None`: there is none to read (yet).
    fn transcript(&self, at: &TranscriptAt<'_>) -> Option<PathBuf> {
        let _ = at;
        None
    }
    /// What a hook says of the transcript: the file it names (`transcript_path`), and whether
    /// this hook is a time to read it (a turn's end, the session's end).
    fn hook_transcript(&self, event: &str, payload: &Value) -> (Option<PathBuf>, bool) {
        let _ = (event, payload);
        (None, false)
    }
    /// The prompt a hook carries, when this hook is one whose answer the agent adds to the
    /// model's context beside that prompt (SPEC §25.9: what is offered at a prompt). `None`:
    /// this hook can add nothing, or this agent takes nothing.
    fn hook_prompt(&self, event: &str, payload: &Value) -> Option<String> {
        let _ = (event, payload);
        None
    }
    /// What the hook must print for the agent to add `context` to what the model is given
    /// with the prompt. `None`: as [`Adapter::hook_prompt`].
    fn hook_context(&self, event: &str, context: &str) -> Option<String> {
        let _ = (event, context);
        None
    }
    /// What a piece of that file says: `bytes` are the file from offset `from`. `None`: this
    /// agent's transcripts are not read.
    fn read_transcript(&self, bytes: &[u8], from: u64) -> Option<Transcript> {
        let _ = (bytes, from);
        None
    }
    /// How copy mode reads this agent's transcript as a conversation (SPEC §5.4a). `None`:
    /// it can't; copy mode shows the terminal's lines.
    fn history(&self) -> Option<crate::history::HistoryFormat> {
        None
    }
    /// Every conversation the agent kept under its config directory `home`, each with the
    /// id it is known by and its file (the history's backfill, SPEC §25.6.1). Empty for an
    /// agent whose transcripts are not read.
    fn transcripts(&self, home: &Path) -> Vec<(String, PathBuf)> {
        let _ = home;
        Vec::new()
    }

    /// A conversation's title, when the agent keeps it outside the transcript.
    fn transcript_title(&self, at: &TranscriptAt<'_>) -> Option<String> {
        let _ = at;
        None
    }

    /// The folder a conversation ran in, when the agent keeps it outside the transcript (the
    /// history's backfill: it names the project).
    fn conversation_cwd(&self, home: &Path, conversation: &str) -> Option<String> {
        let _ = (home, conversation);
        None
    }
}

/// 32 random hex characters from the OS's CSPRNG (also an HMAC key, so there is no weak
/// fallback: if the random source fails twice, this panics).
pub fn random_hex() -> String {
    let b = ptyro_core::secret::random_bytes(16)
        .or_else(|_| ptyro_core::secret::random_bytes(16))
        .expect("the OS random source (/dev/urandom) is unavailable");
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// A random UUIDv4 (Claude accepts these as `--session-id`).
pub fn uuid_v4() -> String {
    let h = random_hex();
    let mut c: Vec<char> = h.chars().collect();
    c[12] = '4';
    let v = c[16].to_digit(16).unwrap_or(0);
    c[16] = std::char::from_digit((v & 0x3) | 0x8, 16).unwrap_or('8');
    let s: String = c.into_iter().collect();
    format!("{}-{}-{}-{}-{}", &s[0..8], &s[8..12], &s[12..16], &s[16..20], &s[20..32])
}

/// A stable directory for integration files with this content: `<root>/<agent>/<hash>/`.
pub fn integration_dir(root: &Path, agent: &str, content: &str) -> PathBuf {
    use sha2::{Digest, Sha256};
    let h = Sha256::digest(content.as_bytes());
    let hex: String = h.iter().take(8).map(|b| format!("{b:02x}")).collect();
    root.join(agent).join(hex)
}

/// `"Bash: cargo test"`, `"Edit: src/x.rs"`: a tool call in a few words.
pub fn tool_summary(tool: &str, input: &Value) -> String {
    let pick = ["command", "file_path", "path", "pattern", "url", "query", "description", "prompt"];
    let detail = pick
        .iter()
        .find_map(|k| input.get(*k).and_then(Value::as_str))
        .map(|d| d.lines().next().unwrap_or("").trim().to_owned())
        .filter(|d| !d.is_empty());
    let mut s = match detail {
        Some(d) => format!("{tool}: {d}"),
        None => tool.to_owned(),
    };
    if s.chars().count() > 120 {
        s = s.chars().take(119).collect::<String>() + "…";
    }
    s
}

pub fn str_of<'a>(v: &'a Value, k: &str) -> Option<&'a str> {
    v.get(k).and_then(Value::as_str).filter(|s| !s.is_empty())
}

/// The hook whose answer Claude Code and Codex add to the model's context: the one a prompt
/// fires. (`SessionStart`'s answer is added too, but there is no prompt then to offer
/// anything for.) **[verified 2026-11-20, Claude Code 2.1.329 and Codex 0.167.1; `make
/// verify-kb ARGS=--offer`]**
const PROMPT_HOOK: &str = "UserPromptSubmit";

/// [`Adapter::hook_prompt`] as Claude Code and Codex have it: `prompt` of `UserPromptSubmit`.
pub fn prompt_hook(event: &str, p: &Value) -> Option<String> {
    (event == PROMPT_HOOK).then(|| str_of(p, "prompt").map(str::to_owned)).flatten()
}

/// [`Adapter::hook_context`] as Claude Code and Codex take it: one line of JSON on the hook's
/// stdout, `{"hookSpecificOutput": {"hookEventName": …, "additionalContext": …}}`.
pub fn prompt_context(event: &str, context: &str) -> Option<String> {
    (event == PROMPT_HOOK).then(|| {
        serde_json::json!({
            "hookSpecificOutput": { "hookEventName": event, "additionalContext": context }
        })
        .to_string()
    })
}

/// The model a hook payload names: its own `model` (Claude's `SessionStart`, every Codex hook).
pub fn model_in(p: &Value) -> Option<Signal> {
    str_of(p, "model").map(|id| Signal::Model { id: id.to_owned() })
}

/// The model of the last assistant turn in a Claude transcript (`transcript_path`): what ran the
/// latest turn, so a `/model` switch shows. Reads only the file's tail; `None` when it can't.
pub fn transcript_model(path: &str) -> Option<Signal> {
    use std::io::{Read, Seek, SeekFrom};
    const TAIL: u64 = 256 * 1024;
    let path = std::path::Path::new(path);
    if !path.is_absolute() || path.extension()? != "jsonl" {
        return None;
    }
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut tail = Vec::new();
    f.take(TAIL).read_to_end(&mut tail).ok()?;
    String::from_utf8_lossy(&tail).lines().rev().find_map(|line| {
        let v: Value = serde_json::from_str(line).ok()?;
        let id = v.pointer("/message/model")?.as_str()?;
        // Claude's own placeholder turns (an API error, a local command) name no real model.
        (v["type"] == "assistant" && !id.starts_with('<')).then(|| Signal::Model { id: id.into() })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The real agents' `UserPromptSubmit` payloads (the fixtures the KB0.2 spike wrote) carry
    /// the prompt, and only that hook's answer is context; every other agent takes none.
    #[test]
    fn a_prompt_hook_carries_the_prompt_and_takes_context() {
        let fixture = |dir: &str| -> Value {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures")
                .join(dir)
                .join("hooks/UserPromptSubmit.json");
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
        };
        for (name, dir, starts) in [
            ("claude", "claude-2.1.329", "Do these four things"),
            ("codex", "codex-0.167.1", "Call the recall tool"),
        ] {
            let a = crate::adapter(name);
            let p = fixture(dir);
            let prompt = a.hook_prompt("UserPromptSubmit", &p).unwrap();
            assert!(prompt.starts_with(starts), "{name}: {prompt}");
            assert_eq!(a.hook_prompt("Stop", &p), None, "{name}");
            assert_eq!(a.hook_prompt("SessionStart", &p), None, "{name}");
            let out = a.hook_context("UserPromptSubmit", "line one\n\"two\"").unwrap();
            assert!(!out.contains('\n'), "one line: {out}");
            let v: Value = serde_json::from_str(&out).unwrap();
            assert_eq!(v["hookSpecificOutput"]["hookEventName"], "UserPromptSubmit");
            assert_eq!(v["hookSpecificOutput"]["additionalContext"], "line one\n\"two\"");
            assert_eq!(a.hook_context("Stop", "x"), None, "{name}");
        }
        for name in ["opencode", "generic", "shell"] {
            let a = crate::adapter(name);
            let p = serde_json::json!({ "prompt": "a prompt of several words" });
            assert_eq!(a.hook_prompt("UserPromptSubmit", &p), None, "{name}");
            assert_eq!(a.hook_context("UserPromptSubmit", "x"), None, "{name}");
        }
    }

    #[test]
    fn random_hex_is_32_hex_chars_and_fresh() {
        let h = random_hex();
        assert_eq!(h.len(), 32);
        assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(random_hex(), h);
    }

    #[test]
    fn uuids_and_summaries() {
        let u = uuid_v4();
        assert_eq!(u.len(), 36);
        assert_eq!(&u[14..15], "4");
        assert!("89ab".contains(&u[19..20]));
        assert_ne!(uuid_v4(), u);
        let v: Value = serde_json::json!({"command": "cargo test\nmore", "description": "x"});
        assert_eq!(tool_summary("Bash", &v), "Bash: cargo test");
        assert_eq!(tool_summary("Read", &serde_json::json!({})), "Read");
        let a = integration_dir(Path::new("/i"), "claude", "x");
        assert_eq!(a, integration_dir(Path::new("/i"), "claude", "x"));
        assert_ne!(a, integration_dir(Path::new("/i"), "claude", "y"));
    }
}
