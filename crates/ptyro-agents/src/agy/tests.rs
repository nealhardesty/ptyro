use std::path::Path;

use ptyro_core::config::AgentDef;
use ptyro_core::status::{AgentStatus, Signal};
use serde_json::{Value, json};

use super::*;

/// A hook payload a real agy 1.5.26 sent (`tests/fixtures/agy-1.5.26/hooks`).
fn hook(name: &str) -> Value {
    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/agy-1.5.26/hooks")
        .join(format!("{name}.json"));
    serde_json::from_str(&std::fs::read_to_string(&p).unwrap()).unwrap()
}

fn ctx<'a>(def: &'a AgentDef, home: &Path) -> LaunchCtx<'a> {
    LaunchCtx {
        agent: "agy",
        def,
        base_argv: vec!["agy".into()],
        session: "s",
        name: "n",
        cwd: Path::new("/wt/one"),
        integrations: Path::new("/i"),
        ptyro: "/bin/ptyro",
        port: None,
        agent_home: Some(home.to_path_buf()),
        project_root: Some(Path::new("/repo")),
        kb: None,
        remember: false,
    }
}

fn env<'a>(plan: &'a LaunchPlan, k: &str) -> Option<&'a str> {
    plan.env.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

fn settings(plan: &LaunchPlan) -> Option<Value> {
    let at = plan.argv.iter().position(|a| a == "--settings")?;
    Some(serde_json::from_str(&plan.argv[at + 1]).unwrap())
}

/// The plugin folder: what agy 1.5.26 loaded and ran (hooks in its plugin form, the tool hooks
/// with a matcher), every hook ptyro's relay for `agy`.
#[test]
fn the_plugin_is_what_agy_loads() {
    let files = plugin_files(Path::new("/h/.gemini"), "/bin/ptyro");
    let names: Vec<_> = files.iter().map(|(p, _)| p.to_string_lossy().into_owned()).collect();
    assert_eq!(
        names,
        [
            "/h/.gemini/config/plugins/ptyro/plugin.json",
            "/h/.gemini/config/plugins/ptyro/hooks.json",
            "/h/.gemini/config/plugins/ptyro/mcp_config.json",
        ]
    );
    let json = |i: usize| serde_json::from_str::<Value>(&files[i].1).unwrap();
    assert_eq!(json(0)["name"], "ptyro");
    let hooks = &json(1)["ptyro"];
    assert_eq!(hooks.as_object().unwrap().len(), EVENTS.len());
    assert_eq!(hooks["Stop"][0]["command"], "/bin/ptyro hook agy Stop");
    assert_eq!(hooks["PreToolUse"][0]["matcher"], "*");
    assert_eq!(hooks["PreToolUse"][0]["hooks"][0]["command"], "/bin/ptyro hook agy PreToolUse");
    assert_eq!(json(2)["mcpServers"]["kb"], json!({ "command": "/bin/ptyro", "args": ["mcp"] }));
}

#[test]
fn a_launch_turns_osc_7501_on_and_writes_the_plugin() {
    let home = tempfile::tempdir().unwrap();
    let def = AgentDef::default();
    let p = Agy.launch(&ctx(&def, home.path())).unwrap();
    assert_eq!(p.argv, ["agy"], "no settings needed: no tools, no trust");
    assert_eq!(env(&p, "AGY_CLI_OSC7501"), Some("on"));
    assert_eq!(env(&p, KB_OFF_ENV), Some("1"), "no tools: `ptyro mcp` stays out");
    assert_eq!(env(&p, HOOKS_OFF_ENV), None);
    assert_eq!(p.files[0].0, home.path().join("config/plugins/ptyro/plugin.json"));
    assert_eq!(p.conversation, None, "learned from the hooks");
    let off = AgentDef { hooks: Some(false), ..AgentDef::default() };
    assert_eq!(env(&Agy.launch(&ctx(&off, home.path())).unwrap(), HOOKS_OFF_ENV), Some("1"));
}

/// The knowledge base's tools are approved for the launch (`mcp(ptyro_kb/*)`), the user's own
/// rules kept beside it; `remember` is told to `ptyro mcp` through the environment.
#[test]
fn the_tools_are_approved_for_one_launch() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("antigravity-cli")).unwrap();
    std::fs::write(
        home.path().join("antigravity-cli/settings.json"),
        r#"{"permissions":{"allow":["command(git status)"]},"trustedWorkspaces":["/repo"]}"#,
    )
    .unwrap();
    let def = AgentDef::default();
    let c =
        LaunchCtx { kb: Some(Path::new("/run/p.sock")), remember: true, ..ctx(&def, home.path()) };
    for p in [Agy.launch(&c).unwrap(), Agy.resume(&c, "c1").unwrap()] {
        let s = settings(&p).unwrap();
        assert_eq!(s["permissions"]["allow"], json!(["command(git status)", "mcp(ptyro_kb/*)"]));
        assert!(s.get("trustedWorkspaces").is_none(), "trust_worktrees is off");
        assert_eq!(env(&p, KB_OFF_ENV), None);
        assert_eq!(env(&p, "PTYRO_SOCKET"), Some("/run/p.sock"));
        assert_eq!(env(&p, crate::adapter::KB_REMEMBER_ENV), Some("1"));
    }
    // Settings of the user's own win.
    let mine = LaunchCtx { base_argv: vec!["agy".into(), "--settings={}".into()], ..c };
    assert!(settings(&Agy.launch(&mine).unwrap()).is_none());
}

/// With `trust_worktrees`, a worktree of a project agy trusts is trusted for the launch, so no
/// trust question comes first (checked: `--settings '{"trustedWorkspaces":[…]}'`).
#[test]
fn a_trusted_projects_worktree_is_trusted() {
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(home.path().join("antigravity-cli")).unwrap();
    let file = home.path().join("antigravity-cli/settings.json");
    std::fs::write(&file, r#"{"trustedWorkspaces":["/repo"]}"#).unwrap();
    let def = AgentDef { trust_worktrees: true, ..AgentDef::default() };
    let s = settings(&Agy.launch(&ctx(&def, home.path())).unwrap()).unwrap();
    assert_eq!(s["trustedWorkspaces"], json!(["/repo", "/wt/one"]));
    std::fs::write(&file, r#"{"trustedWorkspaces":["/elsewhere"]}"#).unwrap();
    assert!(settings(&Agy.launch(&ctx(&def, home.path())).unwrap()).is_none());
}

#[test]
fn resume_names_the_conversation() {
    let home = tempfile::tempdir().unwrap();
    let def = AgentDef::default();
    let p = Agy.resume(&ctx(&def, home.path()), "9fd2").unwrap();
    assert_eq!(p.argv, ["agy", "--conversation", "9fd2"]);
    assert_eq!(p.conversation.as_deref(), Some("9fd2"));
}

/// The real payloads, as signals: the conversation and model from every hook, the prompt from
/// a turn's first `PreInvocation` only, the tool, the turn's end.
#[test]
fn hooks_as_signals() {
    let start = Agy.on_hook("SessionStart", &hook("SessionStart"));
    assert!(
        start.contains(&Signal::Conversation { id: "3093de7f-4524-4277-8da6-9ddc0a470e20".into() })
    );
    assert!(start.contains(&Signal::Model { id: "gemini-4-neon-high".into() }));
    assert!(start.contains(&Signal::status(AgentStatus::Idle)));
    let first = Agy.on_hook("PreInvocation", &hook("PreInvocation-first"));
    assert!(first.contains(&Signal::status(AgentStatus::Working)));
    assert!(first.iter().any(|s| matches!(s, Signal::Prompt { text } if text.starts_with("Reply with just the word ptyro-pong"))));
    let later = Agy.on_hook("PreInvocation", &hook("PreInvocation-later"));
    assert!(!later.iter().any(|s| matches!(s, Signal::Prompt { .. })));
    let tool = Agy.on_hook("PreToolUse", &hook("PreToolUse"));
    assert!(tool.contains(&Signal::Activity {
        text: "Shell: curl -s -o /dev/null -w ptyro-probe-%{http_code} https://example.com".into()
    }));
    let mcp = Agy.on_hook("PreToolUse", &hook("PreToolUse-call_mcp_tool"));
    assert!(mcp.contains(&Signal::Activity { text: "ptyro_kb/recall".into() }));
    let stop = Agy.on_hook("Stop", &hook("Stop"));
    assert!(stop.contains(&Signal::TurnEnd) && stop.contains(&Signal::status(AgentStatus::Idle)));
    let busy = Agy.on_hook("Stop", &json!({ "fullyIdle": false, "error": "" }));
    assert!(!busy.contains(&Signal::TurnEnd));
    let failed = Agy.on_hook("Stop", &json!({ "error": "quota", "terminationReason": "ERROR" }));
    assert!(matches!(&failed[0], Signal::Status { status: AgentStatus::Errored, .. }));
}

/// What is offered at a prompt goes back as a system message (checked: the model answered
/// from it), and only at a turn's first `PreInvocation`.
#[test]
fn the_prompt_hook_takes_context() {
    assert!(Agy.hook_prompt("PreInvocation", &hook("PreInvocation-first")).is_some());
    assert!(Agy.hook_prompt("PreInvocation", &hook("PreInvocation-later")).is_none());
    assert!(Agy.hook_prompt("SessionStart", &hook("SessionStart")).is_none());
    let out: Value =
        serde_json::from_str(&Agy.hook_context("PreInvocation", "ctx").unwrap()).unwrap();
    assert_eq!(out["injectSteps"][0]["systemMessage"]["systemMessage"], "ctx");
    let (path, read) = Agy.hook_transcript("Stop", &hook("Stop"));
    assert!(read && path.unwrap().ends_with(".system_generated/logs/transcript_full.jsonl"));
}

/// 1.5.26's permission prompt, as it was on screen.
const PROMPT: &str = "────────────────────────────────
Requesting permission for:
   curl -s -o /dev/null -w ptyro-probe-%{http_code} https://example.com
Run this command?
> 1. Yes, run command
  2. Yes, and always allow in this conversation for commands that start with 'curl -s -o /dev/null -w ptyro-probe-
%{http_code} https://example.com'
  3. Yes, and always allow for commands that start with 'curl -s -o /dev/null -w ptyro-probe-%{http_code}
https://example.com' (Persist to settings.json)
  4. No, cancel
  ↑/↓ Navigate · tab Amend · ctrl+g edit/expand command
esc to cancelaccept-edits · Gemini 4 Neon · high";

const IDLE: &str = "────────────────────────────────
> Accept-edits mode: file edits auto-approved (shift+tab to cycle)
────────────────────────────────
? for shortcutsaccept-edits		  Gemini 4 Neon (High)";

const TRUST: &str = "Do you trust the contents of this project?
> Yes, I trust this folder
  No, exit";

#[test]
fn answers_take_the_keys_the_screen_shows() {
    assert_eq!(Agy.answer_screen(PROMPT, Decision::Allow).unwrap(), b"\r");
    assert_eq!(Agy.answer_screen(PROMPT, Decision::Always).unwrap(), b"\x1b[B\r");
    assert_eq!(Agy.answer_screen(PROMPT, Decision::Deny).unwrap(), b"\x1b[B\x1b[B\x1b[B\r");
    // From wherever the choice is.
    let moved = PROMPT.replace("> 1. Yes", "  1. Yes").replace("  4. No", "> 4. No");
    assert_eq!(Agy.answer_screen(&moved, Decision::Allow).unwrap(), b"\x1b[A\x1b[A\x1b[A\r");
    assert_eq!(Agy.answer_screen(TRUST, Decision::Allow).unwrap(), b"\r");
    assert_eq!(Agy.answer_screen(TRUST, Decision::Deny).unwrap(), b"\x1b[B\r");
}

#[test]
fn what_the_screen_says() {
    assert!(Agy.ready(IDLE));
    assert!(!Agy.ready(PROMPT));
    assert!(!Agy.ready(TRUST));
    assert!(!Agy.ready(&IDLE.replace("? for shortcuts", "esc to cancel")), "a turn is running");
    assert_eq!(Agy.screen_status(IDLE), Some(Signal::status(AgentStatus::Idle)));
    assert_eq!(
        Agy.screen_status(PROMPT),
        Some(Signal::blocked(
            "permission",
            Some("curl -s -o /dev/null -w ptyro-probe-%{http_code} https://example.com".into())
        ))
    );
    assert!(matches!(
        Agy.on_screen(TRUST),
        Some(Signal::Status { status: AgentStatus::Blocked, .. })
    ));
    assert_eq!(Agy.on_screen(IDLE), None);
}
