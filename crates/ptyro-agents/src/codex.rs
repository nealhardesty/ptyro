//! Codex CLI (SPEC §8.4, verified against 0.143.0).
//!
//! Everything goes through `-c`, nothing is written to `CODEX_HOME`:
//! - one `hooks.<Event>=[…]` per event (the session-flags config layer);
//! - one `hooks.state={…}` pre-trusting exactly those hooks by their hash;
//! - `notify=[ptyro hook codex notify (--chain <the user's notify>)]`;
//! - with `trust_worktrees`, `projects={"<worktree>"={trust_level="trusted"}}` when the project is
//!   already trusted in that Codex home.

use std::path::Path;
use std::time::Duration;

use ptyro_core::home::clean;
use ptyro_core::status::{AgentStatus, SessionStep, Signal, StepStatus};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::activity::{is_risky_command, primary_command};

use crate::adapter::{
    Adapter, Caps, Decision, LaunchCtx, LaunchPlan, StopStep, str_of, tool_summary,
};
use crate::claude::hook_word;
use crate::transcript::{Transcript, TranscriptAt};

/// Hook events (Codex's own names) → the snake-case names its trust keys use.
pub const EVENTS: &[(&str, &str)] = &[
    ("SessionStart", "session_start"),
    ("UserPromptSubmit", "user_prompt_submit"),
    ("PreToolUse", "pre_tool_use"),
    ("PermissionRequest", "permission_request"),
    ("PostToolUse", "post_tool_use"),
    ("Stop", "stop"),
    ("Interrupt", "interrupt"),
    ("SubagentStart", "subagent_start"),
    ("SubagentStop", "subagent_stop"),
];

/// The detail ptyro reports when Codex holds our hooks for review: their trust hash no longer
/// matches this Codex version's (SPEC §8.4), so status falls back to `notify` and the title.
pub const HOOKS_REVIEW: &str = "review its hooks? (ptyro's trust hash didn't match this Codex)";

/// Codex's "hooks need review" screen ([unverified] wording: matched loosely).
fn hooks_need_review(screen: &str) -> bool {
    let l = screen.to_lowercase();
    l.contains("hook")
        && (l.contains("need review") || l.contains("needs review") || l.contains("review hooks"))
}

/// The timeout ptyro gives a hook, in seconds. It is written into the hook and hashed, so the
/// trust hash doesn't depend on Codex's defaults. Codex 0.164 clamps `interrupt` to 1–3 s
/// (default 1; SPEC §20.2), and its other hooks default to 600.
fn hook_timeout(event_snake: &str) -> u32 {
    if matches!(event_snake, "session_end" | "interrupt") { 1 } else { 600 }
}

/// Its folder-trust question: "Do you trust …" until 0.164, "Trust this folder?" in 0.166 (seen
/// on Windows, 2026-11-04), whose `› 1. Trust and continue` would pass for the composer.
fn trust_dialog(screen: &str) -> bool {
    screen.contains("Do you trust") || screen.contains("Trust this folder?")
}

/// The trust hash Codex pins a command hook with (SPEC §8.4; Codex-internal, golden-tested).
pub fn trust_hash(event_snake: &str, command: &str) -> String {
    let timeout = hook_timeout(event_snake);
    // Keys written in sorted order, so the compact form is key-sorted even if some dependency
    // turns on serde_json's `preserve_order`.
    let v = json!({ "event_name": event_snake, "hooks": [{ "async": false, "command": command, "timeout": timeout, "type": "command" }] });
    let digest = Sha256::digest(v.to_string().as_bytes());
    format!("sha256:{}", digest.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// A TOML string literal.
fn toml_str(s: &str) -> String {
    toml::Value::String(s.to_owned()).to_string()
}

/// The user's own `notify` program from `<CODEX_HOME>/config.toml`, to chain to.
fn user_notify(home: Option<&Path>) -> Vec<String> {
    let Some(home) = home else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(home.join("config.toml")) else { return Vec::new() };
    let Ok(t) = text.parse::<toml::Table>() else { return Vec::new() };
    t.get("notify")
        .and_then(|n| n.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

/// Whether `root` is trusted in that Codex home.
fn project_trusted(home: Option<&Path>, root: &Path) -> bool {
    let Some(home) = home else { return false };
    let Ok(text) = std::fs::read_to_string(home.join("config.toml")) else { return false };
    let Ok(t) = text.parse::<toml::Table>() else { return false };
    t.get("projects")
        .and_then(|p| p.get(root.to_string_lossy().as_ref()))
        .and_then(|p| p.get("trust_level"))
        .and_then(|l| l.as_str())
        == Some("trusted")
}

pub struct Codex;

impl Codex {
    /// The knowledge base's tools (SPEC §25.9, §20.2): `ptyro mcp` as a server of this launch
    /// only (`-c`, never the user's `config.toml`), its tools approved: without the last key
    /// every call asks, and fails where nothing can answer.
    fn kb_flags(ctx: &LaunchCtx<'_>) -> Vec<String> {
        let Some(socket) = ctx.kb else { return Vec::new() };
        let env: Vec<String> = crate::adapter::kb_env(ctx, socket)
            .into_iter()
            .map(|(k, v)| format!("{k}={}", toml_str(&v)))
            .collect();
        [
            format!("mcp_servers.ptyro.command={}", toml_str(ctx.ptyro)),
            "mcp_servers.ptyro.args=[\"mcp\"]".to_owned(),
            format!("mcp_servers.ptyro.env={{{}}}", env.join(",")),
            "mcp_servers.ptyro.default_tools_approval_mode=\"approve\"".to_owned(),
        ]
        .into_iter()
        .flat_map(|kv| ["-c".to_owned(), kv])
        .collect()
    }

    fn flags(ctx: &LaunchCtx<'_>) -> Vec<String> {
        let mut a = Self::kb_flags(ctx);
        if !ctx.def.hooks() {
            return a;
        }
        let ptyro = hook_word(ctx.ptyro);
        let mut state = Vec::new();
        for (ev, snake) in EVENTS {
            let cmd = format!("{ptyro} hook codex {ev}");
            a.push("-c".into());
            a.push(format!(
                "hooks.{ev}=[{{hooks=[{{type=\"command\",command={},timeout={}}}]}}]",
                toml_str(&cmd),
                hook_timeout(snake)
            ));
            state.push(format!(
                "{}={{trusted_hash={}}}",
                toml_str(&format!("/<session-flags>/config.toml:{snake}:0:0")),
                toml_str(&trust_hash(snake, &cmd))
            ));
        }
        a.push("-c".into());
        a.push(format!("hooks.state={{{}}}", state.join(",")));
        let mut notify = vec![ctx.ptyro.to_owned(), "hook".into(), "codex".into(), "notify".into()];
        let chain = user_notify(ctx.agent_home.as_deref());
        if !chain.is_empty() {
            notify.push("--chain".into());
            notify.extend(chain);
        }
        a.push("-c".into());
        a.push(format!(
            "notify=[{}]",
            notify.iter().map(|s| toml_str(s)).collect::<Vec<_>>().join(",")
        ));
        if ctx.def.trust_worktrees
            && let Some(root) = ctx.project_root
            && project_trusted(ctx.agent_home.as_deref(), root)
        {
            a.push("-c".into());
            a.push(format!(
                "projects={{{}={{trust_level=\"trusted\"}}}}",
                toml_str(&ctx.cwd.to_string_lossy())
            ));
        }
        a
    }
}

impl Adapter for Codex {
    fn id(&self) -> &'static str {
        "codex"
    }

    fn caps(&self) -> Caps {
        Caps {
            preset_conversation: false,
            learn_conversation: true,
            resume: true,
            hooks: true,
            osc_status: false,
            title_status: true,
            permission_signal: true,
            turn_end_signal: true,
            answer: true,
        }
    }

    fn launch(&self, ctx: &LaunchCtx<'_>) -> Result<LaunchPlan, String> {
        let mut argv = ctx.base_argv.clone();
        argv.extend(Self::flags(ctx));
        Ok(LaunchPlan { argv, ..LaunchPlan::default() })
    }

    fn resume(&self, ctx: &LaunchCtx<'_>, conversation: &str) -> Result<LaunchPlan, String> {
        let mut argv = ctx.base_argv.clone();
        argv.extend(Self::flags(ctx));
        argv.extend(["resume".into(), conversation.to_owned()]);
        Ok(LaunchPlan {
            argv,
            conversation: Some(conversation.to_owned()),
            ..LaunchPlan::default()
        })
    }

    fn on_hook(&self, event: &str, p: &Value) -> Vec<Signal> {
        let mut out = Vec::new();
        if let Some(id) = str_of(p, "session_id").or_else(|| str_of(p, "thread-id")) {
            out.push(Signal::Conversation { id: id.to_owned() });
        }
        out.extend(crate::adapter::model_in(p));
        let tool = || {
            tool_summary(
                str_of(p, "tool_name").unwrap_or("tool"),
                p.get("tool_input").unwrap_or(&Value::Null),
            )
        };
        match event {
            "SessionStart" | "Interrupt" => out.push(Signal::status(AgentStatus::Idle)),
            "UserPromptSubmit" => {
                out.push(Signal::status(AgentStatus::Working));
                if let Some(t) = str_of(p, "prompt") {
                    out.push(Signal::Prompt { text: t.to_owned() });
                }
            }
            "PreToolUse" => {
                out.push(Signal::status(AgentStatus::Working));
                out.push(Signal::Activity { text: tool() });
                let tool_name = str_of(p, "tool_name").unwrap_or("tool");
                let input = p.get("tool_input").unwrap_or(&Value::Null);
                if tool_name == "update_plan"
                    && let Some(arr) = input.get("plan").and_then(Value::as_array)
                {
                    let steps: Vec<SessionStep> = arr
                        .iter()
                        .filter_map(|item| {
                            let title = str_of(item, "step").or_else(|| str_of(item, "title"))?;
                            let status = str_of(item, "status")
                                .and_then(StepStatus::parse)
                                .unwrap_or(StepStatus::Pending);
                            Some(SessionStep { title: clean(title, 120), status })
                        })
                        .collect();
                    if !steps.is_empty() {
                        out.push(Signal::Steps { steps });
                    }
                } else if matches!(tool_name, "collaborationspawn_agent" | "spawn_agent") {
                    let summary = str_of(input, "message")
                        .or_else(|| str_of(input, "prompt"))
                        .or_else(|| str_of(input, "description"))
                        .map(|s| clean(s, 120));
                    let id = str_of(input, "agent_id")
                        .or_else(|| str_of(input, "role"))
                        .or_else(|| str_of(p, "tool_use_id"))
                        .unwrap_or("subagent")
                        .to_owned();
                    out.push(Signal::Child {
                        id,
                        kind: str_of(input, "agent_type")
                            .or_else(|| str_of(input, "role"))
                            .map(str::to_owned),
                        running: true,
                        summary,
                    });
                }
                let is_shell = matches!(
                    tool_name,
                    "Bash" | "Shell" | "shell" | "exec_command" | "local_shell_call"
                );
                let (summary, risky) = if is_shell {
                    let raw =
                        str_of(input, "command").or_else(|| str_of(input, "cmd")).unwrap_or("");
                    (primary_command(raw), is_risky_command(raw))
                } else {
                    let s = str_of(input, "file_path")
                        .or_else(|| str_of(input, "path"))
                        .or_else(|| str_of(input, "pattern"))
                        .unwrap_or("");
                    (clean(s, 120), false)
                };
                let subagent = str_of(p, "agent_type")
                    .or_else(|| str_of(p, "subagent_type"))
                    .or_else(|| str_of(p, "agent_id"))
                    .or_else(|| str_of(p, "subagent_id"))
                    .map(|s| clean(s, 60));
                out.push(Signal::ToolUse {
                    id: str_of(p, "tool_use_id")
                        .or_else(|| str_of(p, "call_id"))
                        .map(str::to_owned),
                    name: tool_name.to_owned(),
                    summary,
                    risky,
                    subagent,
                });
            }
            "PostToolUse" => {
                out.push(Signal::status(AgentStatus::Working));
                let failed = p.get("is_error").and_then(Value::as_bool).unwrap_or(false)
                    || p.get("exit_code").and_then(Value::as_i64).is_some_and(|c| c != 0)
                    || p.pointer("/tool_response/is_error")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                out.push(Signal::ToolResult {
                    id: str_of(p, "tool_use_id")
                        .or_else(|| str_of(p, "call_id"))
                        .map(str::to_owned),
                    failed,
                });
            }
            "PermissionRequest" => out.push(Signal::blocked("permission", Some(tool()))),
            "Stop" => {
                // Only the session's own thread runs hooks, so this reply is the turn's.
                if let Some(m) = str_of(p, "last_assistant_message") {
                    out.push(Signal::Reply { text: m.to_owned() });
                }
                out.push(Signal::status(AgentStatus::Idle));
                out.push(Signal::TurnEnd);
            }
            // `notify` gets `{type: "agent-turn-complete", thread-id, last-assistant-message, …}`.
            "notify" if str_of(p, "type") == Some("agent-turn-complete") => {
                if let Some(m) = str_of(p, "last-assistant-message") {
                    out.push(Signal::Reply { text: m.to_owned() });
                }
                out.push(Signal::status(AgentStatus::Idle));
                out.push(Signal::TurnEnd);
                if let Some(m) = str_of(p, "last-assistant-message") {
                    out.push(Signal::Notify {
                        text: m.lines().next().unwrap_or(m).chars().take(200).collect(),
                    });
                }
            }
            "SubagentStart" | "SubagentStop" => out.push(Signal::Child {
                id: str_of(p, "agent_id")
                    .or_else(|| str_of(p, "subagent_id"))
                    .unwrap_or("subagent")
                    .to_owned(),
                kind: str_of(p, "agent_type")
                    .or_else(|| str_of(p, "subagent_type"))
                    .map(str::to_owned),
                running: event == "SubagentStart",
                summary: str_of(p, "description")
                    .or_else(|| str_of(p, "summary"))
                    .map(|s| clean(s, 120)),
            }),
            _ => {}
        }
        out
    }

    fn on_title(&self, title: &str) -> Option<Signal> {
        // `tui.terminal_title` puts a braille spinner in front while a turn runs.
        let first = title.trim_start().chars().next()?;
        ('\u{2800}'..='\u{28ff}').contains(&first).then(|| Signal::status(AgentStatus::Working))
    }

    fn on_screen(&self, screen: &str) -> Option<Signal> {
        if trust_dialog(screen) {
            Some(Signal::blocked("question", Some("trust this folder?".into())))
        } else if screen.contains("Update available") {
            Some(Signal::blocked("question", Some("update now or skip?".into())))
        } else if screen.contains("Sign in with ChatGPT") {
            Some(Signal::blocked("auth", Some("log in".into())))
        } else if hooks_need_review(screen) {
            Some(Signal::blocked("question", Some(HOOKS_REVIEW.into())))
        } else {
            None
        }
    }

    fn screen_status(&self, screen: &str) -> Option<Signal> {
        if let Some(s) = self.on_screen(screen) {
            return Some(s);
        }
        // Its approval overlay (0.166's wording, seen on Windows 2026-11-05) and its working line.
        if screen.contains("Would you like to run the following command?")
            || screen.contains("Would you like to make the following edits?")
        {
            return Some(Signal::blocked("permission", None));
        }
        Some(if screen.to_lowercase().contains("esc to interrupt") {
            Signal::status(AgentStatus::Working)
        } else {
            Signal::status(AgentStatus::Idle)
        })
    }

    fn drops_enter(&self) -> bool {
        // 0.166 says idle as it starts, then is busy for a moment: the first prompt's Enter landed
        // then and was dropped, every time (WIN8, verified 2026-11-05).
        true
    }

    fn pending_input(&self, screen: &str) -> Option<String> {
        // The composer is the last `›` line (the conversation's prompts above it have one too).
        if trust_dialog(screen) {
            return None;
        }
        let last = screen.lines().rev().find(|l| l.trim_start().starts_with('›'))?;
        let t = last.trim_start().trim_start_matches('›').trim();
        (!t.is_empty()).then(|| t.to_owned())
    }

    fn ready(&self, screen: &str) -> bool {
        // The composer line; the update prompt and trust dialog come before it (SPEC §8.4).
        screen.lines().any(|l| l.trim_start().starts_with("› ") || l.trim() == "›")
            && !screen.contains("Update available")
            && !trust_dialog(screen)
    }

    fn answer(&self, d: Decision) -> Option<Vec<u8>> {
        // The approval overlay: y yes · a always (before 0.166) · Esc no.
        Some(match d {
            Decision::Allow => b"y".to_vec(),
            Decision::Always => b"a".to_vec(),
            Decision::Deny => b"\x1b".to_vec(),
        })
    }

    fn answer_screen(&self, screen: &str, d: Decision) -> Option<Vec<u8>> {
        // Its trust question: "1. Trust and continue" is preselected, Esc quits.
        if trust_dialog(screen) {
            return Some(match d {
                Decision::Allow | Decision::Always => b"\r".to_vec(),
                Decision::Deny => b"\x1b".to_vec(),
            });
        }
        // 0.166's overlay says its keys: "Yes, proceed (y)", "Yes, and don't ask again … (p)",
        // "No, … (esc)" (seen on Windows, 2026-11-05).
        if d == Decision::Always && screen.contains("(p)") {
            return Some(b"p".to_vec());
        }
        self.answer(d)
    }

    fn stop(&self) -> Vec<StopStep> {
        vec![
            StopStep::InterruptKeys(b"\x1b".to_vec()),
            StopStep::Wait(Duration::from_millis(800)),
            StopStep::Keys(b"\x15/quit\r".to_vec()),
            StopStep::Wait(Duration::from_secs(5)),
        ]
    }

    fn transcript(&self, at: &TranscriptAt<'_>) -> Option<std::path::PathBuf> {
        crate::transcript::codex_path(at)
    }

    fn hook_transcript(&self, event: &str, p: &Value) -> (Option<std::path::PathBuf>, bool) {
        // (`notify` names no file; it is still the turn's end when the hooks are held back.)
        let ends = event == "Stop"
            || (event == "notify" && str_of(p, "type") == Some("agent-turn-complete"));
        (str_of(p, "transcript_path").map(Into::into), ends)
    }

    fn transcripts(&self, home: &std::path::Path) -> Vec<(String, std::path::PathBuf)> {
        crate::transcript::codex_all(home)
    }

    fn hook_prompt(&self, event: &str, p: &Value) -> Option<String> {
        crate::adapter::prompt_hook(event, p)
    }

    fn hook_context(&self, event: &str, context: &str) -> Option<String> {
        crate::adapter::prompt_context(event, context)
    }

    fn read_transcript(&self, bytes: &[u8], from: u64) -> Option<Transcript> {
        Some(crate::transcript::codex(bytes, from))
    }

    fn history(&self) -> Option<crate::history::HistoryFormat> {
        Some(crate::history::HistoryFormat::Codex)
    }

    fn transcript_title(&self, at: &TranscriptAt<'_>) -> Option<String> {
        crate::transcript::codex_title(at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptyro_core::config::AgentDef;

    /// Codex 0.166's approval overlay and trust question, as drawn on Windows (2026-11-05).
    #[test]
    fn answers_take_the_keys_the_screen_shows() {
        let overlay = "  Would you like to run the following command?\n  Environment: local\n  $ echo hi\n\
            › 1. Yes, proceed (y)\n  2. Yes, and don't ask again for commands that start with `echo hi` (p)\n\
            3. No, and tell Codex what to do differently (esc)\n  Press enter to confirm or esc to cancel";
        assert_eq!(Codex.answer_screen(overlay, Decision::Allow).unwrap(), b"y");
        assert_eq!(Codex.answer_screen(overlay, Decision::Always).unwrap(), b"p");
        assert_eq!(Codex.answer_screen(overlay, Decision::Deny).unwrap(), b"\x1b");
        assert_eq!(
            Codex.answer_screen("Would you like to run", Decision::Always).unwrap(),
            b"a",
            "before 0.166"
        );
        let trust = "  Trust this folder? Codex can read …\n› 1. Trust and continue\n  2. Quit";
        assert_eq!(Codex.answer_screen(trust, Decision::Allow).unwrap(), b"\r");
        assert_eq!(Codex.answer_screen(trust, Decision::Deny).unwrap(), b"\x1b");
    }

    /// As Codex 0.166 drew it on Windows with the Enter lost: the prompt still in the composer.
    #[test]
    fn what_waits_in_the_composer() {
        let unsent = "  >_ OpenAI Codex (v0.166.0)\n› Reply with just the word PONG, nothing else.\n  \
            GPT-6.1-Sol default · C:\\proj\n  ⚠ 1 warning · f2 to view";
        assert_eq!(
            Codex.pending_input(unsent).as_deref(),
            Some("Reply with just the word PONG, nothing else.")
        );
        let sent =
            "› Reply with just the word PONG, nothing else.\n• PONG\n› Ask Codex to do anything";
        assert_eq!(
            Codex.pending_input(sent).as_deref(),
            Some("Ask Codex to do anything"),
            "its placeholder: never our prompt"
        );
    }

    /// Codex 0.166's trust dialog, as it drew it on Windows: blocked, and not ready for a prompt.
    #[test]
    fn the_0_166_trust_dialog_blocks_and_is_not_the_composer() {
        let screen = "  Folder access\n  C:\\Users\\me\\proj\n  Trust this folder? Codex can read, \
            edit, and run files here, subject to your permission settings.\n\
            › 1. Trust and continue\n  2. Quit\n  enter continue · esc quit";
        let s = Codex.on_screen(screen).unwrap();
        assert!(matches!(s, Signal::Status { status: AgentStatus::Blocked, .. }), "{s:?}");
        assert!(!Codex.ready(screen));
        assert!(Codex.ready("› "), "the composer is still ready");
    }

    #[test]
    fn trust_hashes_match_codex_bit_for_bit() {
        for version in ["0.143.0", "0.164.0"] {
            let p = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(format!("tests/fixtures/codex-{version}/trust-hashes.json"));
            let f: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
            let base = f["command"].as_str().unwrap();
            for v in f["vectors"].as_array().unwrap() {
                let ev = v["event_name"].as_str().unwrap();
                // 0.164's vectors are ptyro's own hooks: the command ends with the event.
                let cmd =
                    v["event"].as_str().map_or_else(|| base.to_owned(), |e| format!("{base} {e}"));
                let want = v["trusted_hash"].as_str().unwrap();
                assert_eq!(trust_hash(ev, &cmd), want, "{version} {ev}");
            }
        }
        // Every hook ptyro installs is covered by the newest fixture.
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/codex-0.164.0/trust-hashes.json");
        let f: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        for (_, snake) in EVENTS {
            assert!(
                f["vectors"].as_array().unwrap().iter().any(|v| v["event_name"] == *snake),
                "{snake} has no vector"
            );
        }
    }

    #[test]
    fn flags_and_chain() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("config.toml"),
            "notify = [\"my-notify\", \"--x\"]\n[projects.\"/repo\"]\ntrust_level = \"trusted\"\n",
        )
        .unwrap();
        let def = AgentDef { trust_worktrees: true, ..AgentDef::default() };
        let ctx = LaunchCtx {
            agent: "codex",
            def: &def,
            base_argv: vec!["codex".into()],
            session: "s",
            name: "n",
            cwd: Path::new("/wt/one"),
            integrations: Path::new("/i"),
            ptyro: "/bin/ptyro",
            port: None,
            agent_home: Some(dir.path().to_path_buf()),
            project_root: Some(Path::new("/repo")),
            kb: None,
            remember: false,
        };
        assert!(!Codex.launch(&ctx).unwrap().argv.iter().any(|x| x.starts_with("mcp_servers.")));
        // The knowledge base's tools (SPEC §25.9): at the launch and on a resume, and with the
        // agent's hooks off too.
        let off = AgentDef { hooks: Some(false), ..AgentDef::default() };
        for ctx in [
            LaunchCtx {
                kb: Some(Path::new("/run/p.sock")),
                base_argv: vec!["codex".into()],
                agent_home: None,
                ..ctx
            },
            LaunchCtx {
                kb: Some(Path::new("/run/p.sock")),
                base_argv: vec!["codex".into()],
                agent_home: None,
                def: &off,
                ..ctx
            },
        ] {
            for a in [Codex.launch(&ctx).unwrap().argv, Codex.resume(&ctx, "t1").unwrap().argv] {
                for want in [
                    "mcp_servers.ptyro.command=\"/bin/ptyro\"",
                    "mcp_servers.ptyro.args=[\"mcp\"]",
                    "mcp_servers.ptyro.env={PTYRO_SESSION_ID=\"s\",PTYRO_SOCKET=\"/run/p.sock\"}",
                    "mcp_servers.ptyro.default_tools_approval_mode=\"approve\"",
                ] {
                    assert!(a.windows(2).any(|w| w[0] == "-c" && w[1] == want), "{want}: {a:?}");
                }
            }
        }
        let a = Codex.launch(&ctx).unwrap().argv;
        assert!(a.iter().any(|x| x == "hooks.PermissionRequest=[{hooks=[{type=\"command\",command=\"/bin/ptyro hook codex PermissionRequest\",timeout=600}]}]"), "{a:?}");
        let state = a.iter().find(|x| x.starts_with("hooks.state=")).unwrap();
        assert!(
            state.contains(
                "\"/<session-flags>/config.toml:permission_request:0:0\"={trusted_hash=\"sha256:"
            ),
            "{state}"
        );
        let notify = a.iter().find(|x| x.starts_with("notify=")).unwrap();
        assert_eq!(
            notify,
            "notify=[\"/bin/ptyro\",\"hook\",\"codex\",\"notify\",\"--chain\",\"my-notify\",\"--x\"]"
        );
        assert!(a.iter().any(|x| x == "projects={\"/wt/one\"={trust_level=\"trusted\"}}"));
        let r = Codex.resume(&ctx, "0199-abc").unwrap().argv;
        assert_eq!(&r[r.len() - 2..], ["resume", "0199-abc"]);
    }

    #[test]
    fn hooks_and_notify() {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/codex-0.143.0/hooks/SessionStart.json");
        let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let s = Codex.on_hook("SessionStart", &v);
        assert!(
            s.contains(&Signal::Conversation { id: "01a15792-d764-7782-832b-0fa3ff006082".into() })
        );
        let n = Codex.on_hook("notify", &json!({"type": "agent-turn-complete", "thread-id": "t1", "last-assistant-message": "All tests pass.\nDetails"}));
        assert!(
            n.contains(&Signal::TurnEnd)
                && n.contains(&Signal::Notify { text: "All tests pass.".into() })
                && n.contains(&Signal::Reply { text: "All tests pass.\nDetails".into() })
        );
        // 0.164's Stop carries the turn's reply (live capture, 2026-10-23).
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/codex-0.164.0/hooks/Stop.json");
        let v: Value = serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap();
        let stop = Codex.on_hook("Stop", &v);
        assert!(
            stop.contains(&Signal::Reply { text: "ok".into() }) && stop.contains(&Signal::TurnEnd)
        );
        // Every hook names the model (0.143 and 0.164 fixtures).
        assert!(stop.contains(&Signal::Model { id: "gpt-5.6-sol".into() }));
        assert!(s.contains(&Signal::Model { id: "gpt-5.5".into() }));
        // `notify` carries none.
        assert!(!n.iter().any(|x| matches!(x, Signal::Model { .. })));
        assert_eq!(Codex.on_title("⠋ codex"), Some(Signal::status(AgentStatus::Working)));
        assert_eq!(Codex.on_title("codex"), None);
        assert!(
            Codex.ready("  › Ask Codex to do anything")
                && !Codex.ready("Update available!\n› 1. Update now")
        );
    }
}
