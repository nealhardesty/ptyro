//! Agent adapters: claude, codex, agy, opencode, shell, generic (SPEC §8). The only crate with
//! agent-specific knowledge.
//!
//! M3 has what workspaces and profiles need: how to start an agent, which variables point each
//! agent at an account, profile resolution and the environment a session gets (SPEC §10.10), and
//! detection of existing multi-account setups. Adapters proper (hooks, status, resume) are M4.

pub mod activity;
pub mod adapter;
pub mod agy;
pub mod catalog;
pub mod claude;
pub mod codex;
pub mod detect;
pub mod glob;
pub mod history;
pub mod locate;
pub mod others;
pub mod own;
pub mod profile;
pub mod setup;
pub mod transcript;
pub mod updates;

use std::path::PathBuf;

use ptyro_core::config::{AgentDef, Config, expand_home};

pub use activity::{is_risky_command, primary_command, read_activity};
pub use adapter::{Adapter, Caps, Decision, LaunchCtx, LaunchPlan, Sidecar, StopStep};
pub use transcript::{Transcript, TranscriptAt};

/// Build the clean-room, zero-tool, non-persistent command line for Home's Living Mission Briefs
/// and Fleet Overwatch synthesis (SPEC §26.13).
///
/// The prompt payload is delivered on stdin by the caller.
pub fn clean_room_brief_argv(
    adapter: &str,
    bin: &str,
    model: &str,
    system_prompt: &str,
    json_schema: &str,
) -> Option<Vec<String>> {
    let model = model.trim();
    match adapter {
        "claude" => {
            let mut argv = vec![
                bin.to_owned(),
                "-p".into(),
                "--safe-mode".into(),
                "--no-session-persistence".into(),
                "--tools".into(),
                String::new(),
            ];
            if !model.is_empty() {
                argv.extend(["--model".into(), model.to_owned()]);
            }
            argv.extend([
                "--output-format".into(),
                "json".into(),
                "--system-prompt".into(),
                system_prompt.to_owned(),
            ]);
            Some(argv)
        }
        "codex" => {
            let mut argv = vec![
                bin.to_owned(),
                "exec".into(),
                "--ephemeral".into(),
                "--sandbox".into(),
                "read-only".into(),
                "--color".into(),
                "never".into(),
            ];
            if !model.is_empty() {
                argv.extend(["-m".into(), model.to_owned()]);
            }
            argv.extend([
                "-c".into(),
                "notify=[]".into(),
                "-c".into(),
                "mcp_servers={}".into(),
                "-".into(),
            ]);
            Some(argv)
        }
        "agy" | "antigravity" => {
            let mut argv = vec![
                bin.to_owned(),
                "-p".into(),
                "--disable-slash-commands".into(),
                "--output-format".into(),
                "json".into(),
                "--json-schema".into(),
                json_schema.to_owned(),
            ];
            if !model.is_empty() {
                argv.extend(["-m".into(), model.to_owned()]);
            }
            argv.extend(["--effort".into(), "low".into(), "--print-timeout".into(), "30s".into()]);
            Some(argv)
        }
        _ => None,
    }
}

/// Agents ptyro knows without configuration: name → the CLI on `PATH`.
pub const BUILTIN: &[(&str, &str)] =
    &[("claude", "claude"), ("codex", "codex"), ("agy", "agy"), ("opencode", "opencode")];

/// Adapter ids.
pub const ADAPTERS: &[&str] = &["claude", "codex", "agy", "opencode", "generic"];

/// `claude@work` → (`claude`, `Some("work")`).
pub fn split_agent(spec: &str) -> (&str, Option<&str>) {
    match spec.split_once('@') {
        Some((a, p)) if !p.is_empty() => (a, Some(p)),
        Some((a, _)) => (a, None),
        None => (spec, None),
    }
}

/// The agent's definition (an empty one for built-ins without config).
pub fn def(config: &Config, agent: &str) -> AgentDef {
    config.agents.get(agent).cloned().unwrap_or_default()
}

/// How to start `agent`: `[agents.<name>] command` plus `args`, else the built-in CLI.
pub fn command(config: &Config, agent: &str) -> Option<Vec<String>> {
    let d = config.agents.get(agent);
    let mut argv = match d.and_then(|d| d.command.as_ref()) {
        Some(c) => c.argv(),
        None => {
            // (`antigravity` is `agy`'s other name.)
            let b = ptyro_core::config::builtin_agent(agent)?;
            vec![BUILTIN.iter().find(|(n, _)| *n == b).map(|(_, c)| (*c).to_owned())?]
        }
    };
    argv.extend(d.map(|d| d.args.clone()).unwrap_or_default());
    (!argv.is_empty()).then_some(argv)
}

/// [`command`], its program found where it really is (`locate`): on `path`, else where npm,
/// nvm or `npx` put it. `None` when the agent is unknown or its program is nowhere.
pub fn resolve(config: &Config, agent: &str, path: &str) -> Option<(Vec<String>, locate::Found)> {
    let argv = command(config, agent)?;
    let found = locate::find(&argv[0], path)?;
    let mut v = found.argv.clone();
    v.extend(argv.into_iter().skip(1));
    Some((v, found))
}

/// Which adapter drives `agent`: configured, else its name if that's an adapter, else generic.
pub fn adapter_name(config: &Config, agent: &str) -> String {
    if let Some(a) = config.agents.get(agent).and_then(|d| d.adapter.clone()) {
        return ptyro_core::config::builtin_agent(&a).map_or(a, str::to_owned);
    }
    match ptyro_core::config::builtin_agent(agent) {
        Some(b) if ADAPTERS.contains(&b) => b.to_owned(),
        _ if ADAPTERS.contains(&agent) => agent.to_owned(),
        _ => "generic".into(),
    }
}

pub fn adapter(id: &str) -> Box<dyn Adapter> {
    match id {
        "claude" => Box::new(claude::Claude),
        "codex" => Box::new(codex::Codex),
        "agy" | "antigravity" => Box::new(agy::Agy),
        "opencode" => Box::new(others::OpenCode),
        _ => Box::new(others::Generic),
    }
}

/// The adapter of the agent `program` (a process name, `claude`) runs, when it is one: a
/// configured agent's command, else a built-in's (UX1.4: an agent started by hand in a shell).
/// An npm package's folder names its command (`claude-code`, as WIN7 names
/// `node …/claude-code/cli.js`).
pub fn adapter_for_program(config: &Config, program: &str) -> Option<String> {
    let program = program_stem(program);
    let program = locate::program_of_package(&program).map_or(program, str::to_owned);
    let configured = names(config).into_iter().find(|a| {
        command(config, a).and_then(|c| c.first().map(|p| program_stem(p))) == Some(program.clone())
    });
    let builtin = || BUILTIN.iter().find(|(_, p)| *p == program).map(|(n, _)| (*n).to_owned());
    configured
        .map(|a| adapter_name(config, &a))
        .filter(|a| a != "generic")
        .or_else(|| builtin().map(|n| adapter_name(config, &n)))
        .filter(|a| a != "generic")
}

/// A program as a name to compare: its file name.
fn program_stem(p: &str) -> String {
    p.rsplit('/').next().unwrap_or(p).to_owned()
}

/// Every agent name: built-ins, then configured ones.
pub fn names(config: &Config) -> Vec<String> {
    let mut v: Vec<String> = BUILTIN.iter().map(|(n, _)| (*n).to_owned()).collect();
    for k in config.agents.keys() {
        if !v.contains(k) {
            v.push(k.clone());
        }
    }
    v
}

/// The configured default agent: `[agents] default`, else (the older form)
/// `[agents.<name>] default = true`, else `claude`.
pub fn default_agent(config: &Config) -> String {
    if let Some(d) = config.agents.default.as_ref().filter(|d| !d.is_empty()) {
        return d.clone();
    }
    config
        .agents
        .iter()
        .find(|(_, d)| d.default)
        .map_or_else(|| "claude".into(), |(k, _)| k.clone())
}

/// Why `name` can't start (no command, no built-in): a built-in that was removed (2026-11-17)
/// says so, with what to do instead; any other name lists the agents there are.
pub fn unknown(config: &Config, name: &str) -> String {
    let Some((n, label)) = ptyro_core::config::removed_agent(&config.agents, name) else {
        return format!("no agent named {name:?} (known: {})", names(config).join(", "));
    };
    let default = if default_agent(config) == n {
        "; it is your default agent: `ptyro doctor` switches the default"
    } else {
        ""
    };
    format!(
        "{label} ({n}) is no longer built into ptyro (removed 2026-11-17): use claude, codex, agy or opencode, or give [agents.{n}] a command to run it as an agent of your own{default}"
    )
}

/// The variable that points `agent` (or `gh`) at a config directory.
pub fn dir_var(agent: &str) -> Option<&'static str> {
    Some(match agent {
        "claude" => "CLAUDE_CONFIG_DIR",
        "codex" => "CODEX_HOME",
        "opencode" => "OPENCODE_CONFIG_DIR",
        "gh" => "GH_CONFIG_DIR",
        _ => return None,
    })
}

/// Where the agent keeps its config when nothing redirects it.
pub fn default_dir(agent: &str) -> Option<PathBuf> {
    Some(match agent {
        "claude" => expand_home("~/.claude"),
        "codex" => expand_home("~/.codex"),
        "opencode" => expand_home("~/.config/opencode"),
        // (Nothing relocates it: `agy` has no variable, and one account per user.)
        "agy" => expand_home("~/.gemini"),
        "gh" => expand_home("~/.config/gh"),
        _ => return None,
    })
}

/// The tool's own login flow (SPEC §10.10 `profile login`); ptyro never sees the credentials.
pub fn login_argv(target: &str) -> Option<Vec<String>> {
    let v: &[&str] = match target {
        // A fresh config dir starts Claude's login on first run; `/login` switches accounts.
        "claude" => &["claude"],
        "codex" => &["codex", "login"],
        // Sign-in happens when it starts (a browser, or a code to paste over SSH).
        "agy" => &["agy"],
        "opencode" => &["opencode", "auth", "login"],
        "gh" => &["gh", "auth", "login"],
        _ => return None,
    };
    Some(v.iter().map(|s| (*s).to_owned()).collect())
}

#[cfg(test)]
mod tests {
    #[test]
    fn programs_name_their_agents() {
        let config = Config::default();
        assert_eq!(super::adapter_for_program(&config, "claude").as_deref(), Some("claude"));
        assert_eq!(super::adapter_for_program(&config, "opencode").as_deref(), Some("opencode"));
        assert_eq!(super::adapter_for_program(&config, "agy").as_deref(), Some("agy"));
        assert_eq!(super::adapter_for_program(&config, "zsh"), None);
        let mut config = Config::default();
        config.agents.insert(
            "mine".into(),
            toml::from_str("command = [\"/opt/bin/my-agent\"]\nadapter = \"codex\"").unwrap(),
        );
        assert_eq!(super::adapter_for_program(&config, "my-agent").as_deref(), Some("codex"));
        // An npm package's folder names its command: `node …\claude-code\cli.js` is Claude.
        assert_eq!(super::adapter_for_program(&config, "claude-code").as_deref(), Some("claude"));
    }

    #[test]
    fn program_names_are_file_names_with_their_case() {
        use super::program_stem;
        assert_eq!(program_stem("/opt/bin/My-Agent"), "My-Agent", "Unix keeps case");
        assert_eq!(program_stem("tool.exe"), "tool.exe");
    }

    use super::*;

    /// Gemini CLI is no longer built in (2026-11-17): naming it says so and what to do; one
    /// given a command of its own is an agent of yours.
    #[test]
    fn a_removed_built_in_says_why_it_cant_start() {
        let c = Config::parse("[agents]\ndefault = \"gemini\"\n").unwrap();
        assert!(command(&c, "gemini").is_none());
        let said = unknown(&c, "gemini");
        assert!(said.contains("Gemini CLI (gemini) is no longer built into ptyro"), "{said}");
        assert!(said.contains("`ptyro doctor` switches the default"), "{said}");
        assert!(unknown(&c, "nope").starts_with("no agent named \"nope\""));
        let mine = Config::parse("[agents.gemini]\ncommand = \"gemini\"\n").unwrap();
        assert_eq!(command(&mine, "gemini").unwrap(), ["gemini"]);
        assert_eq!(adapter_name(&mine, "gemini"), "generic");
    }

    #[test]
    fn agent_commands() {
        let c = Config::parse(
            "[agents.claude]\ncommand = [\"/opt/claude\", \"--x\"]\nargs = [\"--y\"]\n[agents.aider]\ncommand = \"aider\"\ndefault = true\n[agents.cw]\nadapter = \"claude\"\n",
        )
        .unwrap();
        assert_eq!(command(&c, "claude").unwrap(), ["/opt/claude", "--x", "--y"]);
        assert_eq!(command(&c, "codex").unwrap(), ["codex"]);
        // Built in again (2026-12-08), by its program's name and by its own.
        assert_eq!(command(&c, "agy").unwrap(), ["agy"]);
        assert_eq!(command(&c, "antigravity").unwrap(), ["agy"]);
        assert_eq!(adapter_name(&c, "antigravity"), "agy");
        assert_eq!(adapter(&adapter_name(&c, "agy")).id(), "agy");
        assert!(!names(&c).contains(&"antigravity".to_owned()), "an alias isn't listed");
        assert_eq!(command(&c, "aider").unwrap(), ["aider"]);
        assert!(command(&c, "nope").is_none());
        assert_eq!(default_agent(&c), "aider");
        assert_eq!(default_agent(&Config::default()), "claude");
        // `[agents] default` wins over the older `default = true`.
        let mut c = c;
        c.agents.default = Some("codex".into());
        assert_eq!(default_agent(&c), "codex");
        assert_eq!(split_agent("claude@work"), ("claude", Some("work")));
        assert_eq!(split_agent("claude"), ("claude", None));
        assert!(names(&c).contains(&"aider".to_owned()));
        assert_eq!(adapter_name(&c, "aider"), "generic");
        assert_eq!(adapter_name(&c, "cw"), "claude");
        assert_eq!(adapter(&adapter_name(&c, "codex")).id(), "codex");
    }

    #[test]
    fn clean_room_brief_argv_builds_locked_down_invocations() {
        let claude = clean_room_brief_argv("claude", "claude", "haiku", "SYS", "{}").unwrap();
        assert!(claude.contains(&"--safe-mode".to_owned()));
        assert!(claude.contains(&"--no-session-persistence".to_owned()));
        assert!(claude.windows(2).any(|w| w[0] == "--tools" && w[1].is_empty()));
        assert!(claude.windows(2).any(|w| w[0] == "--model" && w[1] == "haiku"));

        let codex = clean_room_brief_argv("codex", "codex", "", "SYS", "{}").unwrap();
        assert!(codex.contains(&"--ephemeral".to_owned()));
        assert!(codex.windows(2).any(|w| w[0] == "--sandbox" && w[1] == "read-only"));
        assert!(!codex.contains(&"-m".to_owned()));

        let agy =
            clean_room_brief_argv("agy", "agy", "flash", "SYS", r#"{"type":"object"}"#).unwrap();
        assert!(agy.contains(&"--disable-slash-commands".to_owned()));
        assert!(agy.windows(2).any(|w| w[0] == "--effort" && w[1] == "low"));
        assert!(agy.windows(2).any(|w| w[0] == "-m" && w[1] == "flash"));

        assert!(clean_room_brief_argv("generic", "x", "", "SYS", "{}").is_none());
    }

    #[test]
    fn hooks_extract_native_steps_subagents_and_risky_tools() {
        use ptyro_core::status::{SessionStep, Signal, StepStatus};
        use serde_json::json;

        // Claude TodoWrite + SubagentStart (subagent_type drift) + risky Bash
        let s = claude::Claude.on_hook(
            "PreToolUse",
            &json!({
                "tool_name": "TodoWrite",
                "tool_use_id": "u1",
                "tool_input": { "todos": [
                    {"content": "Step A", "status": "completed"},
                    {"content": "Step B", "status": "in_progress"}
                ]}
            }),
        );
        assert!(s.contains(&Signal::Steps {
            steps: vec![
                SessionStep { title: "Step A".into(), status: StepStatus::Done },
                SessionStep { title: "Step B".into(), status: StepStatus::InProgress },
            ]
        }));
        let sub = claude::Claude.on_hook(
            "SubagentStart",
            &json!({"agent_id": "a1", "subagent_type": "Explore", "description": "Find hooks"}),
        );
        assert!(sub.contains(&Signal::Child {
            id: "a1".into(),
            kind: Some("Explore".into()),
            running: true,
            summary: Some("Find hooks".into()),
        }));
        let bash = claude::Claude.on_hook(
            "PreToolUse",
            &json!({"tool_name": "Bash", "tool_use_id": "b1", "tool_input": {"command": "cd /r && git push"}}),
        );
        assert!(bash.contains(&Signal::ToolUse {
            id: Some("b1".into()),
            name: "Bash".into(),
            summary: "git push".into(),
            risky: true,
            subagent: None,
        }));

        // Codex update_plan + collaborationspawn_agent
        let cx = codex::Codex.on_hook(
            "PreToolUse",
            &json!({
                "tool_name": "update_plan",
                "tool_input": {"plan": [{"step": "Fix parser", "status": "in_progress"}]}
            }),
        );
        assert!(cx.contains(&Signal::Steps {
            steps: vec![SessionStep { title: "Fix parser".into(), status: StepStatus::InProgress }]
        }));

        // Agy update_steps + invoke_subagent + swarm add
        let ag = agy::Agy.on_hook(
            "PreToolUse",
            &json!({
                "toolCall": {
                    "name": "update_steps",
                    "args": {"steps": [{"title": "Build daemon", "status": "done"}]}
                }
            }),
        );
        assert!(ag.contains(&Signal::Steps {
            steps: vec![SessionStep { title: "Build daemon".into(), status: StepStatus::Done }]
        }));
        let ag_sub = agy::Agy.on_hook(
            "PreToolUse",
            &json!({
                "toolCall": {
                    "name": "invoke_subagent",
                    "args": {"Role": "Researcher", "TypeName": "research", "Prompt": "Scan files"}
                }
            }),
        );
        assert!(ag_sub.contains(&Signal::Child {
            id: "Researcher".into(),
            kind: Some("research".into()),
            running: true,
            summary: Some("Scan files".into()),
        }));
    }
}
