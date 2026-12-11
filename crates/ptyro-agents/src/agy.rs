//! Antigravity CLI, `agy` (SPEC §8.5; every fact here checked against a signed-in 1.5.26 on
//! 2026-12-08, `crates/ptyro-agents/tests/fixtures/agy-1.5.26`).
//!
//! - **Hooks and the knowledge base's tools come from a plugin folder**, ptyro's own:
//!   `~/.gemini/config/plugins/ptyro/` (`plugin.json`, `hooks.json`, `mcp_config.json`). agy
//!   finds and enables it without asking. It has no flag that adds hooks to one launch
//!   (`--settings` refuses `hooks`), so the folder is global. That is why both are inert
//!   outside ptyro: the relay does nothing without `PTYRO_SESSION_ID`, and `ptyro mcp` exits
//!   (which agy ignores without a word). A ptyro session with them off says so in its
//!   environment ([`HOOKS_OFF_ENV`], [`KB_OFF_ENV`]).
//! - **Status is OSC 7501**, which agy sends when `AGY_CLI_OSC7501=on`: idle, working,
//!   `done` (the reply's start), `blocked:kind=permission` ("Approve Bash: …") and
//!   `blocked:kind=auth`. The hooks add the conversation, the model, the prompt and the tools.
//! - **One launch's settings** go through `--settings` (never saved): the knowledge base's
//!   tools approved (`permissions.allow`: `mcp(ptyro_kb/*)`), and with `trust_worktrees` a
//!   worktree of a trusted project trusted (`trustedWorkspaces`). The user's own lists are
//!   kept in both.
//! - **One account per user**: nothing relocates `~/.gemini` (neither variable agy reads
//!   moves it), so profiles can't give it another.

use std::path::{Path, PathBuf};
use std::time::Duration;

use ptyro_core::home::clean;
use ptyro_core::status::{AgentStatus, SessionStep, Signal, StepStatus};
use serde_json::{Value, json};

use crate::activity::{is_risky_command, primary_command};

use crate::adapter::{Adapter, Caps, Decision, LaunchCtx, LaunchPlan, StopStep, str_of};
use crate::claude::hook_word;
use crate::transcript::{Transcript, TranscriptAt};

pub struct Agy;

/// The hooks ptyro listens to (agy's names). `UserPromptSubmit` exists in its strings but
/// never fired; the first `PreInvocation` of a turn is the prompt.
pub const EVENTS: &[&str] =
    &["SessionStart", "PreInvocation", "PreToolUse", "PostToolUse", "PostInvocation", "Stop"];

/// ptyro's plugin's name: its folder, and the prefix agy gives its MCP servers (`ptyro_kb`).
pub const PLUGIN: &str = "ptyro";

/// Set in a session whose hooks are off (`[agents.agy] hooks = false`): the relay does
/// nothing, as it does outside ptyro.
pub const HOOKS_OFF_ENV: &str = "PTYRO_HOOKS_OFF";

/// Set in a session that is given no knowledge base tools: `ptyro mcp` exits.
pub const KB_OFF_ENV: &str = "PTYRO_KB_OFF";

/// What agy turns OSC 7501 on with.
pub const OSC_ENV: (&str, &str) = ("AGY_CLI_OSC7501", "on");

/// Where agy keeps its own settings, under its home (`~/.gemini`).
fn settings_file(home: &Path) -> PathBuf {
    home.join("antigravity-cli").join("settings.json")
}

/// ptyro's plugin folder under agy's home.
pub fn plugin_dir(home: &Path) -> PathBuf {
    home.join("config").join("plugins").join(PLUGIN)
}

/// The plugin's files: its manifest, the hooks (each `ptyro hook agy <Event>`) and the
/// knowledge base's server (`ptyro mcp`).
pub fn plugin_files(home: &Path, ptyro: &str) -> Vec<(PathBuf, String)> {
    let dir = plugin_dir(home);
    let pretty = |v: Value| serde_json::to_string_pretty(&v).unwrap_or_default() + "\n";
    let manifest = json!({
        "name": PLUGIN,
        "version": env!("CARGO_PKG_VERSION"),
        "description": "ptyro's status hooks and knowledge base tools, written by ptyro. They do nothing outside a ptyro session."
    });
    let mut hooks = serde_json::Map::new();
    for ev in EVENTS {
        let h = json!({ "type": "command", "command": format!("{} hook agy {ev}", hook_word(ptyro)), "timeout": 10 });
        // Tool hooks take a matcher, the others the hook itself.
        let entry =
            if ev.ends_with("ToolUse") { json!({ "matcher": "*", "hooks": [h] }) } else { h };
        hooks.insert((*ev).into(), json!([entry]));
    }
    let mcp = json!({ "mcpServers": { "kb": { "command": ptyro, "args": ["mcp"] } } });
    vec![
        (dir.join("plugin.json"), pretty(manifest)),
        (dir.join("hooks.json"), pretty(json!({ PLUGIN: hooks }))),
        (dir.join("mcp_config.json"), pretty(mcp)),
    ]
}

/// A list in agy's own settings (`trustedWorkspaces`, `permissions.allow`).
fn user_list(home: Option<&Path>, pointer: &str) -> Vec<Value> {
    let Some(home) = home else { return Vec::new() };
    std::fs::read_to_string(settings_file(home))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|v| v.pointer(pointer).and_then(Value::as_array).cloned())
        .unwrap_or_default()
}

/// Whether the user gave this launch settings or a conversation of their own.
fn has_flag(argv: &[String], flags: &[&str]) -> bool {
    argv.iter().any(|a| flags.iter().any(|f| a == f || a.starts_with(&format!("{f}="))))
}

impl Agy {
    /// The `--settings` of this launch, when it needs any.
    fn settings(ctx: &LaunchCtx<'_>) -> Option<String> {
        let home = ctx.agent_home.as_deref();
        let mut s = serde_json::Map::new();
        if ctx.kb.is_some() {
            let mut allow = user_list(home, "/permissions/allow");
            let ours = json!(format!("mcp({PLUGIN}_kb/*)"));
            if !allow.contains(&ours) {
                allow.push(ours);
            }
            s.insert("permissions".into(), json!({ "allow": allow }));
        }
        let trusted = user_list(home, "/trustedWorkspaces");
        let is_trusted =
            |p: &Path| trusted.iter().any(|t| t.as_str() == Some(&p.to_string_lossy()));
        if ctx.def.trust_worktrees
            && let Some(root) = ctx.project_root
            && is_trusted(root)
            && !is_trusted(ctx.cwd)
        {
            let mut list = trusted.clone();
            list.push(json!(ctx.cwd.to_string_lossy()));
            s.insert("trustedWorkspaces".into(), Value::Array(list));
        }
        (!s.is_empty()).then(|| Value::Object(s).to_string())
    }

    fn plan(ctx: &LaunchCtx<'_>, mut argv: Vec<String>) -> LaunchPlan {
        // Settings of the user's own win: two `--settings` aren't merged.
        if !has_flag(&ctx.base_argv, &["--settings"])
            && let Some(s) = Self::settings(ctx)
        {
            argv.extend(["--settings".into(), s]);
        }
        let mut env = vec![(OSC_ENV.0.to_owned(), OSC_ENV.1.to_owned())];
        if !ctx.def.hooks() {
            env.push((HOOKS_OFF_ENV.into(), "1".into()));
        }
        match ctx.kb {
            Some(socket) => env.extend(
                crate::adapter::kb_env(ctx, socket).into_iter().map(|(k, v)| (k.to_owned(), v)),
            ),
            None => env.push((KB_OFF_ENV.into(), "1".into())),
        }
        let home =
            ctx.agent_home.clone().unwrap_or_else(|| ptyro_core::config::expand_home("~/.gemini"));
        LaunchPlan { argv, env, files: plugin_files(&home, ctx.ptyro), ..LaunchPlan::default() }
    }
}

/// A tool call in a few words: `Shell: cargo test`, `ptyro_kb/recall`, `view_file: src/x.rs`.
pub fn tool_title(name: &str, args: &Value) -> String {
    if name == "call_mcp_tool" {
        let server = str_of(args, "ServerName").unwrap_or("mcp");
        return format!("{server}/{}", str_of(args, "ToolName").unwrap_or("tool"));
    }
    let name = if name == "run_command" { "Shell" } else { name };
    const KEYS: [&str; 10] = [
        "CommandLine",
        "TargetFile",
        "AbsolutePath",
        "Path",
        "FilePath",
        "SearchPath",
        "DirectoryPath",
        "Query",
        "Url",
        "toolSummary",
    ];
    let detail = KEYS.iter().find_map(|k| str_of(args, k)).and_then(|d| d.lines().next());
    let mut s = match detail.map(str::trim).filter(|d| !d.is_empty()) {
        Some(d) => format!("{name}: {d}"),
        None => name.to_owned(),
    };
    if s.chars().count() > 120 {
        s = s.chars().take(119).collect::<String>() + "…";
    }
    s
}

/// Its folder-trust question, before anything else: `> Yes, I trust this folder` / `No, exit`.
fn trust_dialog(screen: &str) -> bool {
    screen.contains("Do you trust the contents of this")
}

/// Its permission prompt: "Requesting permission for:", a numbered list of answers.
fn permission_prompt(screen: &str) -> bool {
    screen.contains("Requesting permission for")
}

/// The numbered answers of the prompt at the bottom of `screen`, and which one is chosen.
fn options(screen: &str) -> (Vec<String>, Option<usize>) {
    let start = screen.rfind("Requesting permission for").unwrap_or(0);
    let mut opts = Vec::new();
    let mut chosen = None;
    for line in screen[start..].lines() {
        let t = line.trim_start();
        let (sel, t) = match t.strip_prefix('>').or_else(|| t.strip_prefix('❯')) {
            Some(rest) => (true, rest.trim_start()),
            None => (false, t),
        };
        let Some((n, text)) = t.split_once(". ") else { continue };
        if n.parse::<usize>().ok() != Some(opts.len() + 1) {
            continue;
        }
        if sel {
            chosen = Some(opts.len());
        }
        opts.push(text.to_lowercase());
    }
    (opts, chosen)
}

/// Arrow keys from the chosen answer to answer `to`, then Enter.
fn go_to(chosen: usize, to: usize) -> Vec<u8> {
    let key: &[u8] = if to >= chosen { b"\x1b[B" } else { b"\x1b[A" };
    let mut keys = key.repeat(to.abs_diff(chosen));
    keys.push(b'\r');
    keys
}

impl Adapter for Agy {
    fn id(&self) -> &'static str {
        "agy"
    }

    fn caps(&self) -> Caps {
        Caps {
            preset_conversation: false,
            learn_conversation: true,
            resume: true,
            hooks: true,
            osc_status: true,
            title_status: false,
            permission_signal: true,
            turn_end_signal: true,
            answer: true,
        }
    }

    fn launch(&self, ctx: &LaunchCtx<'_>) -> Result<LaunchPlan, String> {
        Ok(Self::plan(ctx, ctx.base_argv.clone()))
    }

    fn resume(&self, ctx: &LaunchCtx<'_>, conversation: &str) -> Result<LaunchPlan, String> {
        let mut argv = ctx.base_argv.clone();
        if !has_flag(&argv, &["--conversation", "--resume", "-r", "-c"]) {
            argv.extend(["--conversation".into(), conversation.to_owned()]);
        }
        let mut plan = Self::plan(ctx, argv);
        plan.conversation = Some(conversation.to_owned());
        Ok(plan)
    }

    fn on_hook(&self, event: &str, p: &Value) -> Vec<Signal> {
        let mut out = Vec::new();
        if let Some(id) = str_of(p, "conversationId") {
            out.push(Signal::Conversation { id: id.to_owned() });
        }
        if let Some(m) = str_of(p, "modelName") {
            out.push(Signal::Model { id: m.to_owned() });
        }
        match event {
            "SessionStart" => out.push(Signal::status(AgentStatus::Idle)),
            "PreInvocation" => {
                out.push(Signal::status(AgentStatus::Working));
                if let Some(text) = self.hook_prompt(event, p) {
                    out.push(Signal::Prompt { text });
                }
            }
            "PreToolUse" => {
                out.push(Signal::status(AgentStatus::Working));
                let call = p.get("toolCall").unwrap_or(&Value::Null);
                let args = call.get("args").unwrap_or(&Value::Null);
                let name = str_of(call, "name").unwrap_or("tool");
                out.push(Signal::Activity { text: tool_title(name, args) });
                match name {
                    "update_steps" => {
                        if let Some(arr) = args.get("steps").and_then(Value::as_array) {
                            let steps: Vec<SessionStep> = arr
                                .iter()
                                .filter_map(|item| {
                                    let title = str_of(item, "title")?;
                                    let status = str_of(item, "status")
                                        .and_then(StepStatus::parse)
                                        .unwrap_or(StepStatus::Pending);
                                    Some(SessionStep { title: clean(title, 120), status })
                                })
                                .collect();
                            if !steps.is_empty() {
                                out.push(Signal::Steps { steps });
                            }
                        }
                    }
                    "invoke_subagent" => {
                        let id = str_of(args, "Role")
                            .or_else(|| str_of(args, "TypeName"))
                            .unwrap_or("subagent")
                            .to_owned();
                        let kind = str_of(args, "TypeName").map(str::to_owned);
                        let summary = str_of(args, "Prompt").map(|s| clean(s, 120));
                        out.push(Signal::Child { id, kind, running: true, summary });
                    }
                    "swarm" => match str_of(args, "action") {
                        Some("add") => {
                            let id = str_of(args, "name").unwrap_or("worker").to_owned();
                            let summary = str_of(args, "brief").map(|s| clean(s, 120));
                            out.push(Signal::Child {
                                id,
                                kind: Some("swarm".into()),
                                running: true,
                                summary,
                            });
                        }
                        Some("kill") => {
                            if let Some(id) = str_of(args, "name") {
                                out.push(Signal::Child {
                                    id: id.to_owned(),
                                    kind: Some("swarm".into()),
                                    running: false,
                                    summary: None,
                                });
                            }
                        }
                        _ => {}
                    },
                    _ => {}
                }
                let (summary, risky) = if name == "run_command" {
                    let raw = str_of(args, "CommandLine").unwrap_or("");
                    (primary_command(raw), is_risky_command(raw))
                } else {
                    let s = str_of(args, "Path")
                        .or_else(|| str_of(args, "TargetFile"))
                        .or_else(|| str_of(args, "AbsolutePath"))
                        .or_else(|| str_of(args, "FilePath"))
                        .unwrap_or("");
                    (clean(s, 120), false)
                };
                let subagent = str_of(p, "subagentRole")
                    .or_else(|| str_of(p, "agentRole"))
                    .or_else(|| str_of(p, "agentId"))
                    .map(|s| clean(s, 60));
                out.push(Signal::ToolUse {
                    id: str_of(call, "id").map(str::to_owned),
                    name: name.to_owned(),
                    summary,
                    risky,
                    subagent,
                });
            }
            "PostToolUse" => {
                out.push(Signal::status(AgentStatus::Working));
                let call = p.get("toolCall").unwrap_or(&Value::Null);
                let failed = p.get("isError").and_then(Value::as_bool).unwrap_or(false)
                    || p.get("error").and_then(Value::as_str).is_some_and(|s| !s.is_empty())
                    || p.pointer("/toolResponse/isError").and_then(Value::as_bool).unwrap_or(false)
                    || p.pointer("/toolResponse/exitCode")
                        .and_then(Value::as_i64)
                        .is_some_and(|c| c != 0);
                out.push(Signal::ToolResult { id: str_of(call, "id").map(str::to_owned), failed });
            }
            "Stop" => {
                if let Some(e) = str_of(p, "error") {
                    out.push(Signal::Status {
                        status: AgentStatus::Errored,
                        kind: str_of(p, "terminationReason").map(str::to_owned),
                        detail: Some(e.to_owned()),
                        progress: None,
                    });
                } else if p.get("fullyIdle").and_then(Value::as_bool) != Some(false) {
                    out.push(Signal::status(AgentStatus::Idle));
                    out.push(Signal::TurnEnd);
                }
            }
            _ => {}
        }
        out
    }

    fn on_screen(&self, screen: &str) -> Option<Signal> {
        if trust_dialog(screen) {
            return Some(Signal::blocked("trust", Some("trust this folder?".into())));
        }
        if screen.contains("You are currently not signed in") {
            return Some(Signal::blocked("auth", Some("Sign in required".into())));
        }
        None
    }

    fn screen_status(&self, screen: &str) -> Option<Signal> {
        if let Some(s) = self.on_screen(screen) {
            return Some(s);
        }
        if permission_prompt(screen) {
            let what = screen
                .lines()
                .skip_while(|l| !l.contains("Requesting permission for"))
                .nth(1)
                .map(|l| l.trim().to_owned())
                .filter(|l| !l.is_empty());
            return Some(Signal::blocked("permission", what));
        }
        if screen.contains("esc to cancel") {
            return Some(Signal::status(AgentStatus::Working));
        }
        screen.contains("for shortcuts").then(|| Signal::status(AgentStatus::Idle))
    }

    fn ready(&self, screen: &str) -> bool {
        // The composer: a `>` line right under a rule, nothing running and no question asked.
        let lines: Vec<&str> = screen.lines().collect();
        let rule = |l: &str| l.trim_start().starts_with('─');
        let input = |l: &str| l.trim_start().starts_with('>');
        let Some(at) = lines.windows(2).rposition(|w| rule(w[0]) && input(w[1])) else {
            return false;
        };
        let below = lines[at..].join("\n");
        !permission_prompt(&below) && !trust_dialog(screen) && !below.contains("esc to cancel")
    }

    fn answer(&self, d: Decision) -> Option<Vec<u8>> {
        // 1 Yes · 2 Yes, always in this conversation · 3 always, saved · 4 No (1.5.26).
        Some(match d {
            Decision::Allow => b"\r".to_vec(),
            Decision::Always => b"\x1b[B\r".to_vec(),
            Decision::Deny => b"\x1b[B\x1b[B\x1b[B\r".to_vec(),
        })
    }

    fn answer_screen(&self, screen: &str, d: Decision) -> Option<Vec<u8>> {
        if trust_dialog(screen) {
            // `> Yes, I trust this folder` is chosen; `No, exit` is under it.
            return Some(match d {
                Decision::Allow | Decision::Always => b"\r".to_vec(),
                Decision::Deny => b"\x1b[B\r".to_vec(),
            });
        }
        let (opts, chosen) = options(screen);
        let Some(chosen) = chosen.filter(|_| permission_prompt(screen)) else {
            return self.answer(d);
        };
        // By what each answer says, not where it is: a file's prompt has other answers.
        let find = |want: &dyn Fn(&str) -> bool| opts.iter().position(|o| want(o));
        let to = match d {
            Decision::Allow => find(&|o| o.starts_with("yes") && !o.contains("always")),
            Decision::Always => find(&|o| o.contains("always") && o.contains("this conversation"))
                .or_else(|| find(&|o| o.contains("always"))),
            Decision::Deny => find(&|o| o.starts_with("no")),
        };
        Some(to.map_or_else(|| self.answer(d).unwrap_or_default(), |to| go_to(chosen, to)))
    }

    fn stop(&self) -> Vec<StopStep> {
        vec![
            // Esc ends a running turn; Ctrl-U clears whatever was typed; then /exit.
            StopStep::InterruptKeys(b"\x1b".to_vec()),
            StopStep::Wait(Duration::from_millis(800)),
            StopStep::Keys(b"\x15/exit\r".to_vec()),
            StopStep::Wait(Duration::from_secs(5)),
        ]
    }

    fn transcript(&self, at: &TranscriptAt<'_>) -> Option<PathBuf> {
        crate::transcript::agy_path(at)
    }

    fn hook_transcript(&self, event: &str, p: &Value) -> (Option<PathBuf>, bool) {
        (str_of(p, "transcriptPath").map(Into::into), event == "Stop")
    }

    fn transcripts(&self, home: &Path) -> Vec<(String, PathBuf)> {
        crate::transcript::agy_all(home)
    }

    /// The prompt is the first `PreInvocation` of a turn's (`invocationNum` 0): its
    /// `lastUserInput`.
    fn hook_prompt(&self, event: &str, p: &Value) -> Option<String> {
        (event == "PreInvocation" && p.get("invocationNum").and_then(Value::as_u64) == Some(0))
            .then(|| str_of(p, "lastUserInput").map(str::to_owned))
            .flatten()
    }

    /// A system message beside the prompt (checked: the model answered from it).
    fn hook_context(&self, event: &str, context: &str) -> Option<String> {
        (event == "PreInvocation").then(|| {
            json!({ "injectSteps": [{ "systemMessage": { "systemMessage": context } }] })
                .to_string()
        })
    }

    fn read_transcript(&self, bytes: &[u8], from: u64) -> Option<Transcript> {
        Some(crate::transcript::agy(bytes, from))
    }

    fn history(&self) -> Option<crate::history::HistoryFormat> {
        Some(crate::history::HistoryFormat::Agy)
    }

    fn conversation_cwd(&self, home: &Path, conversation: &str) -> Option<String> {
        crate::transcript::agy_workspace(home, conversation)
    }
}

#[cfg(test)]
mod tests;
