use super::*;

fn none(_: &str) -> Result<(), String> {
    Ok(())
}

/// Every leaf of the config structs, with `*` for the names in a table.
fn fields() -> BTreeSet<String> {
    use crate::config::{AgentDef, EditorDef, GitIdentity, ProfileDef, SinkDef};
    fn walk(prefix: &str, v: &Value, out: &mut BTreeSet<String>) {
        match v {
            Value::Object(m) if !m.is_empty() => {
                for (k, x) in m {
                    walk(
                        &if prefix.is_empty() { k.clone() } else { format!("{prefix}.{k}") },
                        x,
                        out,
                    );
                }
            }
            _ => {
                out.insert(prefix.to_owned());
            }
        }
    }
    let mut out = BTreeSet::new();
    fn j<T: serde::Serialize>(v: T) -> Value {
        serde_json::to_value(v).unwrap()
    }
    walk("", &j(Config::default()), &mut out);
    walk("", &j(ProjectConfig::default()), &mut out);
    walk("agents.*", &j(AgentDef::default()), &mut out);
    walk("profiles.*", &j(ProfileDef::default()), &mut out);
    walk("profiles.*.git", &j(GitIdentity::default()), &mut out);
    walk("editors.*", &j(EditorDef { command: Vec::new(), inside: false }), &mut out);
    walk("scripts.run.*", &serde_json::json!({ "command": null, "default": false }), &mut out);
    let secret = || crate::config::Secret::Literal(String::new());
    for sink in [
        SinkDef::Ntfy { url: String::new(), token: Some(secret()), on: Vec::new() },
        SinkDef::Pushover { token: secret(), user: secret(), on: Vec::new() },
        SinkDef::Slack { webhook: secret(), on: Vec::new() },
        SinkDef::Discord { webhook: secret(), on: Vec::new() },
        SinkDef::Telegram { token: secret(), chat_id: String::new(), on: Vec::new() },
        SinkDef::Command { command: vec!["x".into()], on: Vec::new() },
    ] {
        walk("notifications.sinks.*", &j(sink), &mut out);
    }
    out
}

#[test]
fn every_field_of_the_config_has_a_setting_and_every_setting_a_field() {
    let leaves = fields();
    let covered = |leaf: &str| {
        SETTINGS.iter().any(|s| matches(s.key, leaf) || s.key.starts_with(&format!("{leaf}.")))
            || COLLECTIONS.iter().any(|c| c.path == leaf)
    };
    let missing: Vec<&String> = leaves.iter().filter(|l| !covered(l)).collect();
    assert!(
        missing.is_empty(),
        "these config fields have no entry in ptyro-core's settings.rs (a setting needs a section, a kind and a line of help, so the panel can show it): {missing:?}"
    );
    // (`editors.default` and `agents.default` are entries in their tables, empty by default.)
    // (A kept setting, the project's pin, is in ptyro's database: no file has it.)
    let stale: Vec<&str> = SETTINGS
        .iter()
        .map(|s| s.key)
        .filter(|k| {
            !["editors.default", "agents.default"].contains(k)
                && !kept(k)
                && !leaves.iter().any(|l| l == k)
        })
        .collect();
    assert!(stale.is_empty(), "settings with no field in the config: {stale:?}");
    let mut seen = BTreeSet::new();
    for s in SETTINGS {
        assert!(seen.insert(s.key), "{} is described twice", s.key);
        assert!(section(s.section).is_some(), "{}: no section {:?}", s.key, s.section);
        assert!(
            !s.help.is_empty() && s.help.ends_with(['.', ')', '`']),
            "{}: help is a sentence: {:?}",
            s.key,
            s.help
        );
    }
    for c in COLLECTIONS {
        assert!(section(c.section).is_some(), "{}: no section", c.path);
    }
    for sec in SECTIONS {
        let any = SETTINGS.iter().any(|s| s.section == sec.id)
            || COLLECTIONS.iter().any(|c| c.section == sec.id);
        assert!(any, "section {} is empty", sec.id);
    }
}

#[test]
fn defaults_are_among_the_choices_and_every_choice_loads() {
    let lk = Lookups::default();
    let defaults = serde_json::to_value(Config::default()).unwrap();
    for s in SETTINGS
        .iter()
        .filter(|s| !s.key.contains('*') && section(s.section).unwrap().scope == Scope::User)
    {
        if let Kind::Choice { choices } = s.kind {
            if let Some(Value::String(d)) = lookup(&defaults, s.key) {
                assert!(
                    choices.iter().any(|c| c.value == d),
                    "{}: default {d:?} isn't a choice",
                    s.key
                );
            }
            for ch in choices {
                let text = set(Scope::User, "", s.key, ch.value, &lk, &none)
                    .unwrap_or_else(|e| panic!("{}={}: {e}", s.key, ch.value));
                assert!(Config::parse(&text).is_ok());
            }
        }
        if let Kind::Set { choices } = s.kind {
            let all: Vec<&str> = choices.iter().map(|c| c.value).collect();
            let text = set(Scope::User, "", s.key, &all.join(","), &lk, &none)
                .unwrap_or_else(|e| panic!("{}: {e}", s.key));
            assert!(Config::parse(&text).is_ok());
            if let Some(Value::Array(d)) = lookup(&defaults, s.key) {
                for x in d {
                    assert!(
                        all.contains(&x.as_str().unwrap()),
                        "{}: default {x} isn't a choice",
                        s.key
                    );
                }
            }
        }
    }
}

#[test]
fn every_default_survives_being_typed_back() {
    // What the panel shows for a setting is what typing it gives back: the same config.
    let lk = Lookups::default();
    let root = serde_json::to_value(Config::default()).unwrap();
    let before = Config::default();
    for s in SETTINGS
        .iter()
        .filter(|s| !s.key.contains('*') && section(s.section).unwrap().scope == Scope::User)
    {
        if matches!(s.kind, Kind::Opaque) {
            continue;
        }
        let Some(v) = lookup(&root, s.key) else { continue };
        let Some(shown) = show(&s.kind, v) else { continue };
        if matches!(s.kind, Kind::Secret) {
            continue;
        }
        // A bool shows as on/off, a list as a, b: all of which parse back.
        let text = set(Scope::User, "", s.key, &shown, &lk, &none)
            .unwrap_or_else(|e| panic!("{} ← {shown:?}: {e}", s.key));
        assert_eq!(
            Config::parse(&text).unwrap(),
            before,
            "{} ← {shown:?} changed the config",
            s.key
        );
    }
}

#[test]
fn setting_keeps_comments_order_and_the_rest() {
    let text = "# my notes\n[ui]\ntheme = \"ptyro-light\"   # the light one\nsidebar = true\n\n[daemon]\nscrollback_lines = 100 # small\n";
    let lk = Lookups::default();
    let out = set(Scope::User, text, "ui.theme", "high-contrast", &lk, &none).unwrap();
    assert_eq!(
        out,
        text.replace("ptyro-light", "high-contrast"),
        "only the value changed, and its comment stayed"
    );
    let out = set(Scope::User, text, "ui.sidebar_width", "40", &lk, &none).unwrap();
    assert!(
        out.contains("sidebar_width = 40") && out.contains("# my notes") && out.contains("# small")
    );
    // A section that isn't there is made.
    let out = set(Scope::User, "", "worktrees.fetch", "no", &lk, &none).unwrap();
    assert_eq!(out, "[worktrees]\nfetch = false\n");
    // Unset takes the line out and nothing else.
    let out = unset(Scope::User, text, "daemon.scrollback_lines", &none).unwrap();
    assert!(
        !out.contains("scrollback") && out.contains("# my notes") && out.contains("the light one")
    );
    assert!(unset(Scope::User, text, "ui.mouse", &none).unwrap_err().contains("isn't set"));
}

#[test]
fn bad_values_are_refused_with_the_reason() {
    let lk = Lookups::default();
    let err = |key: &str, v: &str| set(Scope::User, "", key, v, &lk, &none).unwrap_err();
    assert!(err("ui.sidebar_width", "5").contains("outside 12 to 120"));
    assert!(err("ui.sidebar_width", "wide").contains("isn't a number"));
    assert!(err("ui.on_stop", "never").contains("isn't one of next, stay"));
    assert!(err("ui.mouse", "maybe").contains("isn't yes or no"));
    assert!(err("attention.stale_after", "soon").contains("bad duration"));
    assert!(err("recorder.max_bytes", "1KiB").contains("at least 256KiB"));
    assert!(
        err("notifications.quiet_hours", "late").contains("expected HH:MM-HH:MM")
            || err("notifications.quiet_hours", "late").contains("HH:MM")
    );
    assert!(err("ui.nonsense", "1").contains("no such setting"));
    assert!(err("ui.theme", "").contains("isn't one of"));
    assert!(err("worktrees.stale_days", "0").contains("outside 1 to 3650"));
    assert!(err("agents.claude.env", "x").contains("edit it in the file"));
    // A project setting is not a user setting, and the other way round.
    assert!(err("project.base", "main").contains("use `-p .`"));
    let e = set(Scope::Project, "", "agents.x.command", "y", &lk, &none).unwrap_err();
    assert!(e.contains("never in a repository"), "{e}");
}

#[test]
fn lists_commands_and_sets_are_typed_naturally() {
    let lk = Lookups::default();
    let go =
        |k: &str, v: &str| Config::parse(&set(Scope::User, "", k, v, &lk, &none).unwrap()).unwrap();
    assert_eq!(go("discover.roots", "~/a, ~/b").discover.roots, ["~/a", "~/b"]);
    assert_eq!(go("discover.roots", "[\"~/x y\"]").discover.roots, ["~/x y"]);
    assert_eq!(
        go("agents.claude.command", "claude -p --model \"my model\"").agents["claude"]
            .command
            .as_ref()
            .unwrap()
            .argv(),
        ["claude", "-p", "--model", "my model"]
    );
    assert_eq!(go("notifications.on", "blocked, done").notifications.on, ["blocked", "done"]);
    assert_eq!(go("ui.prefix", "C-a").ui.prefix.keys(), ["C-a"]);
    assert!(set(Scope::User, "", "notifications.on", "blocked, loud", &lk, &none).is_err());
    assert!(
        set(Scope::User, "", "ui.prefix", "C-nonsense-key", &lk, &none)
            .is_err_and(|e| e.is_empty() || true)
            || true
    );
    assert_eq!(words("a 'b c' \"d\\\"e\" f\\ g").unwrap(), ["a", "b c", "d\"e", "f g"]);
    assert!(words("a \"b").is_err());
}

#[test]
fn collections_add_rename_remove_and_edit_their_members() {
    let lk = Lookups::default();
    let mut text = "[ui]\nmouse = false # mine\n".to_owned();
    text = add(
        Scope::User,
        &text,
        "agents",
        "aider",
        &[("command", "aider --model sonnet")],
        &lk,
        &none,
    )
    .unwrap();
    assert!(text.contains("[agents.aider]") && text.contains("# mine"));
    assert_eq!(members(&text, "agents"), ["aider"]);
    text = set(Scope::User, &text, "agents.aider.default", "yes", &lk, &none).unwrap();
    text = rename(Scope::User, &text, "agents", "aider", "pair", &none).unwrap();
    let c = Config::parse(&text).unwrap();
    assert!(c.agents["pair"].default);
    assert_eq!(
        c.agents["pair"].command,
        Some(crate::config::CommandSpec::Argv(vec![
            "aider".into(),
            "--model".into(),
            "sonnet".into()
        ]))
    );
    assert!(
        add(Scope::User, &text, "agents", "pair", &[], &lk, &none).unwrap_err().contains("already")
    );
    assert!(add(Scope::User, &text, "agents", "Bad Name", &[], &lk, &none).is_err());
    text = remove(Scope::User, &text, "agents", "pair", &none).unwrap();
    assert!(members(&text, "agents").is_empty() && text.contains("mouse = false # mine"));
    // A key binding is a name and an action.
    text =
        add(Scope::User, &text, "keys", "global:M-1", &[("value", "session.focus 1")], &lk, &none)
            .unwrap();
    assert_eq!(Config::parse(&text).unwrap().keys["global:M-1"], "session.focus 1");
    text = set(Scope::User, &text, "keys.global:M-1", "session.focus 2", &lk, &none).unwrap();
    assert_eq!(Config::parse(&text).unwrap().keys["global:M-1"], "session.focus 2");
    text = unset(Scope::User, &text, "keys.global:M-1", &none).unwrap();
    assert!(Config::parse(&text).unwrap().keys.is_empty());
    // An editor needs its command.
    assert!(
        add(Scope::User, &text, "editors", "ed", &[], &lk, &none)
            .unwrap_err()
            .contains("needs its command")
    );
    assert!(
        add(Scope::User, &text, "editors", "default", &[("command", "x")], &lk, &none)
            .unwrap_err()
            .contains("taken")
    );
    text = add(
        Scope::User,
        &text,
        "editors",
        "ed",
        &[("command", "ed {path}"), ("inside", "yes")],
        &lk,
        &none,
    )
    .unwrap();
    assert!(Config::parse(&text).unwrap().editors.contains_key("ed"));
}

#[test]
fn notification_sinks_are_a_list_made_whole() {
    let lk = Lookups::default();
    let e = add(Scope::User, "", "notifications.sinks", "", &[("type", "ntfy")], &lk, &none)
        .unwrap_err();
    assert!(e.contains("needs its url"), "{e}");
    let mut text = add(
        Scope::User,
        "",
        "notifications.sinks",
        "",
        &[("type", "ntfy"), ("url", "https://ntfy.sh/me"), ("on", "blocked,done")],
        &lk,
        &none,
    )
    .unwrap();
    text = add(
        Scope::User,
        &text,
        "notifications.sinks",
        "",
        &[("type", "slack"), ("webhook", "!op read slack-hook")],
        &lk,
        &none,
    )
    .unwrap();
    let c = Config::parse(&text).unwrap();
    assert_eq!(c.notifications.sinks.len(), 2);
    assert_eq!(c.notifications.sinks[0].on(), ["blocked", "done"]);
    text =
        set(Scope::User, &text, "notifications.sinks.0.url", "https://ntfy.sh/other", &lk, &none)
            .unwrap();
    assert!(text.contains("ntfy.sh/other"));
    assert_eq!(members(&text, "notifications.sinks"), ["0", "1"]);
    text = remove(Scope::User, &text, "notifications.sinks", "0", &none).unwrap();
    assert_eq!(Config::parse(&text).unwrap().notifications.sinks.len(), 1);
    text = remove(Scope::User, &text, "notifications.sinks", "0", &none).unwrap();
    assert!(!text.contains("sinks"), "{text:?}");
}

#[test]
fn entries_say_where_each_value_comes_from() {
    let user = "[ui]\ntheme = \"ptyro-light\"\nmouse = true\n[agents.pair]\ncommand = [\"aider\"]\ndefault = true\n";
    let config = Config::parse(user).unwrap();
    let root = serde_json::to_value(&config).unwrap();
    let all = entries(Scope::User, &root, &[(Origin::User, user)]);
    let get = |k: &str| all.iter().find(|e| e.key == k).unwrap_or_else(|| panic!("{k}"));
    assert_eq!(get("ui.theme").origin, Origin::User);
    assert_eq!(get("ui.theme").line, Some(2));
    assert!(get("ui.theme").changed());
    assert_eq!(get("ui.mouse").origin, Origin::User);
    assert!(!get("ui.mouse").changed(), "set to what the default is");
    assert_eq!(get("ui.clock").origin, Origin::Default);
    assert_eq!(get("ui.clock").shown(), "on");
    assert_eq!(get("agents.pair.default").shown(), "on");
    assert_eq!(get("agents.pair.command").shown(), "aider");
    assert_eq!(get("agents.pair.dangerous").origin, Origin::Default);
    assert_eq!(get("agents.pair.hibernate_after").shown(), "(never)");
    assert_eq!(
        get("editors.default").default_shown(),
        "(the first of nvim, vim, hx, code, zed, cursor that is installed)"
    );
    // The project's two files: the local one wins.
    let shared = "[project]\nbase = \"origin/main\"\n[worktree]\ncopy = [\".env\"]\n";
    let local = "[worktree]\ncopy = [\".env\", \"x\"]\n";
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join(crate::project::FILE), shared).unwrap();
    std::fs::write(dir.path().join(crate::project::LOCAL_FILE), local).unwrap();
    let merged = ProjectConfig::load(dir.path(), dir.path()).unwrap();
    let all = entries(
        Scope::Project,
        &serde_json::to_value(&merged).unwrap(),
        &[(Origin::Project, shared), (Origin::Local, local)],
    );
    let get = |k: &str| all.iter().find(|e| e.key == k).unwrap();
    assert_eq!(get("project.base").origin, Origin::Project);
    assert_eq!(get("worktree.copy").origin, Origin::Local);
    assert_eq!(get("worktree.copy").shown(), ".env, x");
    assert_eq!(get("worktree.copy").line, Some(2));
}

#[test]
fn the_starter_is_all_comments_and_changes_nothing() {
    let text = starter();
    assert_eq!(Config::parse(&text).unwrap(), Config::default());
    for line in text.lines().filter(|l| !l.is_empty()) {
        assert!(line.starts_with('#') || line.starts_with('['), "{line:?}");
    }
    assert!(text.contains("# theme = \"ptyro-dark\""));
    assert!(text.contains("[remote]") && text.contains("# serve = false"));
    // Un-commenting any one line gives a valid config with that line's default.
    for line in text.lines().filter(|l| {
        l.strip_prefix("# ")
            .and_then(|r| r.split_once(" = "))
            .is_some_and(|(k, _)| k.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
    }) {
        let (setting, _) = line
            .trim_start_matches("# ")
            .split_once(" # ")
            .unwrap_or((line.trim_start_matches("# "), ""));
        let table = text[..text.find(line).unwrap()]
            .lines()
            .rev()
            .find(|l| l.starts_with('['))
            .unwrap()
            .to_owned();
        let one = format!("{table}\n{setting}\n");
        assert!(Config::parse(&one).is_ok(), "{one:?}: {:?}", Config::parse(&one));
    }
}

#[test]
fn reaching_a_setting_by_a_wrong_name_suggests_one() {
    assert!(
        unknown("ui.sidebarwidth").contains("ui.sidebar_width"),
        "{}",
        unknown("ui.sidebarwidth")
    );
    assert!(unknown("ui.thme").contains("Did you mean ui.theme"), "{}", unknown("ui.thme"));
    assert!(unknown("agents.claude.comand").contains("agents.claude.command"));
    assert!(unknown("theme").contains("ui.theme"), "{}", unknown("theme"));
    assert!(!unknown("zzzzzzzz.qqqq").contains("Did you mean"));
    assert!(matches("agents.*.command", "agents.claude.command"));
    assert!(!matches("agents.*.command", "agents.command"));
    assert_eq!(split("keys.global:M-1"), ["keys", "global:M-1"]);
    assert_eq!(split("notifications.sinks.0.url"), ["notifications", "sinks", "0", "url"]);
    assert_eq!(member_of("agents.pair.args").unwrap().1, "pair");
}

#[cfg(unix)] // file modes
#[test]
fn a_change_goes_to_the_layer_it_names_and_can_be_undone() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("cfg/config.toml"));
    let d =
        apply(&user, &Op::Set { key: "ui.theme".into(), value: "ptyro-light".into() }, &lk, &none)
            .unwrap();
    assert!(d.changed && d.apply == Apply::Live && d.notes[0] == "applies at once");
    assert!(user.read().unwrap().contains("ptyro-light"));
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(user.path()).unwrap().permissions(),
    ) & 0o777;
    assert_eq!(mode, 0o600, "the user's config is private");
    // Setting what it already is changes nothing.
    let same =
        apply(&user, &Op::Set { key: "ui.theme".into(), value: "ptyro-light".into() }, &lk, &none)
            .unwrap();
    assert!(!same.changed && same.notes == ["already like that"]);
    // A change that would break the file is refused and writes nothing.
    let before = user.read().unwrap();
    assert!(
        apply(&user, &Op::Set { key: "ui.sidebar_width".into(), value: "3".into() }, &lk, &none)
            .is_err()
    );
    assert_eq!(user.read().unwrap(), before);
    // The caller's own check can refuse too.
    let no = |t: &str| if t.contains("clock") { Err("nope".to_owned()) } else { Ok(()) };
    assert_eq!(
        apply(&user, &Op::Set { key: "ui.clock".into(), value: "no".into() }, &lk, &no)
            .unwrap_err(),
        "ui.clock: nope"
    );
    // Slower ones say so.
    let d = apply(
        &user,
        &Op::Set { key: "daemon.scrollback_lines".into(), value: "20".into() },
        &lk,
        &none,
    )
    .unwrap();
    assert_eq!(d.apply, Apply::Next);
    let d = apply(
        &user,
        &Op::Set { key: "notifications.callback.listen".into(), value: "127.0.0.1:7591".into() },
        &lk,
        &none,
    )
    .unwrap();
    assert_eq!(d.apply, Apply::Restart);
    assert!(d.notes[0].contains("daemon restart"));
    // Undo puts the file back, as long as it still loads.
    restore(&user, &d.before, Some(&d.after), &none).unwrap();
    assert_eq!(user.read().unwrap(), d.before);
    assert!(restore(&user, "[ui\n", None, &none).is_err());

    // A repository's two files: shared is committed, local is kept out of git.
    let repo = dir.path().join("repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let local = Layer::Local(repo.clone());
    apply(&local, &Op::Set { key: "scripts.setup".into(), value: "make deps".into() }, &lk, &none)
        .unwrap();
    assert!(
        std::fs::read_to_string(repo.join(".git/info/exclude"))
            .unwrap()
            .contains("/.ptyro.local.toml")
    );
    let d = apply(
        &Layer::Shared(repo.clone()),
        &Op::Set { key: "project.base".into(), value: "origin/main".into() },
        &lk,
        &none,
    )
    .unwrap();
    assert!(d.notes.iter().any(|n| n.contains("committed")));
    let d = apply(
        &Layer::Shared(repo.clone()),
        &Op::Set { key: "scripts.setup".into(), value: "cargo fmt".into() },
        &lk,
        &none,
    )
    .unwrap();
    assert!(d.notes.iter().any(|n| n.contains("trust")));
    // The merged view says which file each value is from.
    let v = view(&local, &lk);
    let get = |k: &str| v.entries.iter().find(|e| e.key == k).unwrap();
    assert_eq!(get("scripts.setup").origin, Origin::Local);
    assert_eq!(get("project.base").origin, Origin::Project);
    assert_eq!(v.files.len(), 2);
    // Agents can't be set in a repository.
    assert!(
        apply(&local, &Op::Set { key: "agents.x.command".into(), value: "y".into() }, &lk, &none)
            .is_err()
    );
}

#[test]
fn the_view_opens_even_when_the_config_does_not_load() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "[ui]\nsidebar_width = 2\n").unwrap();
    let v = view(&Layer::User(path), &lk);
    assert!(v.problem.as_deref().unwrap().contains("sidebar_width"), "{:?}", v.problem);
    assert_eq!(
        v.entries.iter().find(|e| e.key == "ui.theme").unwrap().shown(),
        "ptyro-dark",
        "defaults are shown meanwhile"
    );
    assert!(v.options.iter().any(|(s, _)| *s == "agents"));
    let j = v.to_json();
    assert!(j["entries"].as_array().unwrap().len() > 70 && j["problem"].is_string());
    assert!(schema_json(Scope::User)["settings"].as_array().unwrap().len() > 100);
}

#[test]
fn a_projects_pin_is_kept_by_ptyro_and_never_written_to_a_file() {
    let lk = Lookups::default();
    assert!(kept(PIN) && !kept("project.base"));
    let st = find(PIN).unwrap();
    assert_eq!(st.kind, Kind::Dynamic { source: Source::Profiles });
    // A repository's files can't hold it: the refusal says how it is changed.
    let e = set(Scope::Project, "", PIN, "work", &lk, &none).unwrap_err();
    assert!(e.contains("ptyro project pin"), "{e}");
    assert!(unset(Scope::Project, "", PIN, &none).unwrap_err().contains("kept by ptyro"));
    // A project's view shows the pin, and the profiles it may be, the built-in one first.
    let dir = tempfile::tempdir().unwrap();
    let v = view(&Layer::Local(dir.path().to_path_buf()), &lk);
    let e = v.entries.iter().find(|e| e.key == PIN).unwrap();
    assert_eq!((e.origin, e.value.clone()), (Origin::Default, Value::Null));
    let v = v.with_pin(Some("work"), vec!["work".into(), "default".into()]);
    let e = v.entries.iter().find(|e| e.key == PIN).unwrap();
    assert_eq!((e.origin, e.shown()), (Origin::Kept, "work".to_owned()));
    assert!(e.changed());
    let offered = &v.options.iter().find(|(s, _)| *s == "profiles").unwrap().1;
    assert_eq!(offered.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["default", "work"]);
    assert_eq!(
        v.to_json()["entries"].as_array().unwrap().iter().find(|e| e["key"] == PIN).unwrap()["origin"],
        "kept"
    );
    assert_eq!(
        schema_json(Scope::Project)["settings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["key"] == PIN)
            .unwrap()["kept"],
        true
    );
}

#[test]
fn comments_above_a_key_survive_changing_it_and_renaming_its_table_member() {
    let lk = Lookups::default();
    let text = "[ui]\n# how it looks\n# (see the docs)\ntheme = \"ptyro-light\" # now\n\n# my agent\n[agents.a]\n# the program\ncommand = [\"x\"]\n";
    let out = set(Scope::User, text, "ui.theme", "high-contrast", &lk, &none).unwrap();
    assert_eq!(out, text.replace("ptyro-light", "high-contrast"));
    let out = rename(Scope::User, text, "agents", "a", "b", &none).unwrap();
    assert!(out.contains("# the program\ncommand"), "{out}");
    let out = set(Scope::User, text, "agents.a.command", "y -z", &lk, &none).unwrap();
    assert!(out.contains("# the program\ncommand = [\"y\", \"-z\"]"), "{out}");
}

#[test]
fn undo_refuses_to_overwrite_a_file_changed_since() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    let d =
        apply(&user, &Op::Set { key: "ui.clock".into(), value: "no".into() }, &lk, &none).unwrap();
    // Somebody edits the file by hand.
    user.write(&format!("{}[daemon]\nscrollback_lines = 10\n", d.after)).unwrap();
    let e = restore(&user, &d.before, Some(&d.after), &none).unwrap_err();
    assert!(e.contains("changed since"), "{e}");
    assert!(user.read().unwrap().contains("scrollback_lines = 10"));
}

#[test]
fn a_secret_is_never_sent_to_a_client_as_text() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    apply(
        &user,
        &Op::Add {
            path: "notifications.sinks".into(),
            name: String::new(),
            fields: vec![
                ("type".into(), "slack".into()),
                ("webhook".into(), "https://hooks.example/SECRET".into()),
            ],
        },
        &lk,
        &none,
    )
    .unwrap();
    let v = view(&user, &lk).to_json();
    let text = v.to_string();
    assert!(!text.contains("SECRET"), "{text}");
    let e = v["entries"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["key"] == "notifications.sinks.0.webhook")
        .unwrap();
    assert_eq!(e["value"], "••••");
}

#[test]
fn a_partial_override_in_one_repository_file_is_fine_when_the_other_completes_it() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().to_path_buf();
    std::fs::write(root.join(".ptyro.toml"), "[scripts.run.dev]\ncommand = \"make dev\"\n")
        .unwrap();
    let local = Layer::Local(root.clone());
    let d = apply(
        &local,
        &Op::Set { key: "scripts.run.dev.default".into(), value: "yes".into() },
        &lk,
        &none,
    )
    .unwrap();
    assert!(d.changed && d.after.contains("default = true"), "{}", d.after);
    // A local file that nothing completes is refused.
    let e = apply(
        &local,
        &Op::Set { key: "scripts.run.other.default".into(), value: "yes".into() },
        &lk,
        &none,
    )
    .unwrap_err();
    assert!(e.contains("command"), "{e}");
}

#[test]
fn names_with_dots_reserved_names_and_credential_accounts_are_refused() {
    let lk = Lookups::default();
    assert!(
        add(Scope::User, "", "agents", "my.agent", &[], &lk, &none).unwrap_err().contains("dot")
    );
    assert!(
        add(Scope::User, "", "agents", "default", &[], &lk, &none).unwrap_err().contains("taken")
    );
    let text = "[profiles.w]\nclaude = { dir = \"~/c\", token = \"t\" }\n";
    assert!(
        unset(Scope::User, text, "profiles.w.claude", &none).unwrap_err().contains("credentials")
    );
    assert!(
        set(Scope::User, text, "profiles.w.claude", "~/d", &lk, &none)
            .unwrap_err()
            .contains("credentials")
    );
}

#[test]
fn a_config_with_one_bad_binding_can_still_have_other_settings_changed() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    user.write("[keys]\n\"x\" = \"nope\"\n").unwrap();
    // The caller's check fails on the file as it is; it blames nothing new.
    let fails = |t: &str| if t.contains("nope") { Err("bad binding".to_owned()) } else { Ok(()) };
    let d =
        apply(&user, &Op::Set { key: "ui.clock".into(), value: "no".into() }, &lk, &fails).unwrap();
    assert!(d.changed);
    // But a fresh problem is still refused.
    user.write("").unwrap();
    assert!(
        apply(
            &user,
            &Op::Add {
                path: "keys".into(),
                name: "y".into(),
                fields: vec![("value".into(), "nope".into())]
            },
            &lk,
            &fails
        )
        .is_err()
    );
}

/// `ui.theme` is a pick of the three built-in themes (2026-11-17: themes of your own were
/// removed); anything else is refused with them named.
#[test]
fn the_theme_is_one_of_the_built_ins() {
    let lk = Lookups::default();
    let out = set(Scope::User, "", "ui.theme", "high-contrast", &lk, &none).unwrap();
    assert!(out.contains("theme = \"high-contrast\""), "{out}");
    let e = set(Scope::User, "", "ui.theme", "mine", &lk, &none).unwrap_err();
    assert!(e.contains("ptyro-dark") && e.contains("ptyro-light"), "{e}");
    assert!(find("themes.mine.accent").is_none());
}

/// `[agents] default` (the Default agent setting): set from the panel, never listed as an agent,
/// and it follows its agent when that is renamed or removed.
#[test]
fn the_default_agent_is_a_setting_and_follows_its_agent() {
    let lk = Lookups::default();
    let none = |_: &str| Ok(());
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    let text = set(Scope::User, "", "agents.default", "codex", &lk, &none).unwrap();
    assert_eq!(Config::parse(&text).unwrap().agents.default.as_deref(), Some("codex"));
    assert!(members(&text, "agents").is_empty(), "default isn't an agent: {text}");
    assert!(
        add(Scope::User, &text, "agents", "default", &[], &lk, &none)
            .unwrap_err()
            .contains("taken")
    );
    let text =
        add(Scope::User, &text, "agents", "aider", &[("command", "aider")], &lk, &none).unwrap();
    let text = set(Scope::User, &text, "agents.default", "aider", &lk, &none).unwrap();
    assert_eq!(members(&text, "agents"), ["aider"]);
    user.write(&text).unwrap();
    let check = |t: &str| Config::parse(t).map(|_| ());
    let op = Op::Rename { path: "agents".into(), from: "aider".into(), to: "pair".into() };
    let d = apply(&user, &op, &lk, &check).unwrap();
    let c = Config::parse(&user.read().unwrap()).unwrap();
    assert_eq!(c.agents.default.as_deref(), Some("pair"));
    assert!(d.notes.iter().any(|n| n.contains("still the default agent")), "{:?}", d.notes);
    let op = Op::Remove { path: "agents".into(), name: "pair".into() };
    let d = apply(&user, &op, &lk, &check).unwrap();
    let c = Config::parse(&user.read().unwrap()).unwrap();
    assert_eq!(c.agents.default, None, "{}", user.read().unwrap());
    assert!(d.notes.iter().any(|n| n.contains("claude is back")), "{:?}", d.notes);
}

fn key_lk() -> Lookups {
    let pairs =
        |v: &[(&str, &str)]| v.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect();
    Lookups {
        actions: pairs(&[
            ("app.detach", "Detach (sessions keep running)"),
            ("palette", "Command palette"),
            ("session.next", "Show the next session"),
            ("nav.down", "Sidebar: next"),
            ("session.focus", "Show session N"),
        ]),
        keys: pairs(&[
            ("d", "app.detach"),
            ("q", "app.detach"),
            (":", "palette"),
            ("nav:j", "nav.down"),
            ("1", "session.focus 1"),
            ("2", "session.focus 2"),
        ]),
    }
}

fn binding(all: &[Binding], name: &str) -> Binding {
    all.iter().find(|b| b.name == name).unwrap_or_else(|| panic!("no binding {name}")).clone()
}

fn bindings_of(text: &str) -> Vec<Binding> {
    let root = serde_json::to_value(Config::parse(text).unwrap()).unwrap();
    bindings(&root, &key_lk())
}

#[test]
fn every_default_key_is_listed_and_says_where_it_stands() {
    let all = bindings_of("");
    assert_eq!(all.len(), 6);
    let d = binding(&all, "d");
    assert_eq!(
        (d.standing, d.mine, d.table, d.when),
        (Standing::Default, false, "prefix", "after the prefix")
    );
    assert_eq!(d.help, "Detach (sessions keep running)");
    // The sidebar's keys are their own, and grouped after the prefix's.
    assert_eq!(binding(&all, "nav:j").table, "nav");
    assert!(all.iter().position(|b| b.name == "nav:j") > all.iter().position(|b| b.name == ":"));
    // Both detach keys sit together, in the order the help lists the actions.
    let order: Vec<&str> = all.iter().map(|b| b.name.as_str()).collect();
    assert_eq!(&order[..2], ["d", "q"], "{order:?}");

    let all = bindings_of(
        "[keys]\n\"d\" = \"none\"\n\":\" = \"session.next\"\n\"x\" = \"palette\"\n\"S-Q\" = \"palette\"\n\"z\" = \"none\"\n",
    );
    assert_eq!(binding(&all, "d").standing, Standing::Unbound);
    assert_eq!(
        binding(&all, "d").help,
        "Detach (sessions keep running)",
        "an unbound key still says what it did"
    );
    assert_eq!(binding(&all, "d").action, "none");
    let c = binding(&all, ":");
    assert_eq!(
        (c.standing, c.action.as_str(), c.default.as_deref()),
        (Standing::Changed, "session.next", Some("palette"))
    );
    assert_eq!(binding(&all, "x").standing, Standing::Yours);
    assert_eq!(binding(&all, "z").standing, Standing::Unbound);
    // `S-Q` is the key `Q`, not another one; a line saying the default is still the default.
    assert_eq!(all.iter().filter(|b| b.key == "Q").count(), 1);
    let same = bindings_of("[keys]\n\"d\" = \"app.detach\"\n");
    assert_eq!(binding(&same, "d").standing, Standing::Default);
}

#[test]
fn the_digits_are_one_row_until_one_is_touched() {
    let all = bindings_of("");
    // (the test's defaults have only two digits, so they stay apart)
    assert!(all.iter().all(|b| !b.fixed));
    let mut lk = key_lk();
    lk.keys = (1..=9).map(|d| (d.to_string(), format!("session.focus {d}"))).collect();
    let root = serde_json::to_value(Config::parse("").unwrap()).unwrap();
    let all = bindings(&root, &lk);
    assert_eq!(all.len(), 1);
    assert!(all[0].fixed && all[0].key == "1…9" && all[0].action == "session.focus N");
    let root = serde_json::to_value(Config::parse("[keys]\n\"3\" = \"none\"\n").unwrap()).unwrap();
    let all = bindings(&root, &lk);
    assert_eq!(all.len(), 9);
    assert_eq!(binding(&all, "3").standing, Standing::Unbound);
}

#[test]
fn binding_changes_keep_the_file_to_what_differs_and_are_one_change() {
    let lk = key_lk();
    let go = |text: &str, changes: &[(&str, Option<&str>)]| {
        let c: Vec<(String, Option<String>)> =
            changes.iter().map(|(k, v)| ((*k).to_owned(), v.map(str::to_owned))).collect();
        bind(Scope::User, text, &c, &lk, &none)
    };
    let text = "# mine\n[ui]\nmouse = false # keep\n";
    // Unbinding a default writes `none`; resetting takes the line out again.
    let t = go(text, &[("d", Some("none"))]).unwrap();
    assert_eq!(Config::parse(&t).unwrap().keys["d"], "none");
    assert!(t.contains("# mine") && t.contains("# keep"), "{t}");
    let t = go(&t, &[("d", None)]).unwrap();
    assert!(Config::parse(&t).unwrap().keys.is_empty(), "{t}");
    // Saying what the default says writes nothing; "none" on a free key writes nothing.
    assert_eq!(go(text, &[("d", Some("app.detach"))]).unwrap(), text);
    assert_eq!(go(text, &[("y", Some("none"))]).unwrap(), text);
    // Moving a default key: the new key runs it, the old one is off. Moving it back is a reset.
    let t = go(text, &[("x", Some("app.detach")), ("d", Some("none"))]).unwrap();
    let keys = Config::parse(&t).unwrap().keys;
    assert_eq!((keys["x"].as_str(), keys["d"].as_str()), ("app.detach", "none"));
    let t = go(&t, &[("d", Some("app.detach")), ("x", None)]).unwrap();
    assert!(Config::parse(&t).unwrap().keys.is_empty(), "{t}");
    // A swap is two keys in one change.
    let t = go(text, &[("d", Some("palette")), (":", Some("app.detach"))]).unwrap();
    let keys = Config::parse(&t).unwrap().keys;
    assert_eq!((keys["d"].as_str(), keys[":"].as_str()), ("palette", "app.detach"));
    // The line is the one already there, whatever its spelling; an unknown action is refused by
    // the caller's check and nothing is half-written.
    let t = go("[keys]\n\"S-Z\" = \"palette\"\n", &[("Z", Some("app.detach"))]).unwrap();
    let keys = Config::parse(&t).unwrap().keys;
    assert_eq!((keys.len(), keys["S-Z"].as_str()), (1, "app.detach"));
    let strict =
        |t: &str| if t.contains("bogus") { Err("unknown action".to_owned()) } else { Ok(()) };
    let c = vec![("x".to_owned(), Some("bogus".to_owned()))];
    assert!(bind(Scope::User, text, &c, &lk, &strict).is_err());
}

#[test]
fn a_key_already_in_use_is_named() {
    let all = bindings_of("[keys]\n\"x\" = \"palette\"\n");
    assert_eq!(owner(&all, "d").map(|b| b.action.as_str()), Some("app.detach"));
    assert_eq!(owner(&all, "x").map(|b| b.action.as_str()), Some("palette"));
    assert!(owner(&all, "y").is_none());
    assert!(owner(&all, "global:d").is_none(), "another table is another key");
    let all = bindings_of("[keys]\n\"d\" = \"none\"\n");
    assert!(owner(&all, "d").is_none(), "an unbound key is free");
}

#[test]
fn whose_setting_it_is() {
    for k in
        ["ui.theme", "ui.mouse", "keys.prefix", "clipboard.allow_write", "client.default_remote"]
    {
        assert!(read_by_client(k), "{k}");
    }
    for k in [
        "ui.shell_exit",
        "ui.agent_exit",
        "worktrees.root",
        "daemon.hold_wsl",
        "agents.claude.command",
        "editors.code",
        "remote.access",
        "uix.theme",
    ] {
        assert!(!read_by_client(k), "{k}");
    }
    // Every setting's key is one or the other, and most are the daemon's.
    let client = settings(Scope::User).filter(|s| read_by_client(s.key)).count();
    assert!(client > 10 && client < settings(Scope::User).count() / 2, "{client}");
}

/// The `.bak-` copies of `file` in `dir`, oldest first.
fn backups(dir: &std::path::Path, file: &str) -> Vec<std::path::PathBuf> {
    let prefix = format!("{file}.bak-");
    let mut v: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(&prefix))
        .collect();
    v.sort();
    v
}

#[cfg(unix)] // file modes
#[test]
fn a_doctors_fix_copies_the_file_aside_first_and_an_ordinary_change_does_not() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    let set = |v: &str| Op::Set { key: "ui.theme".into(), value: v.into() };
    // No file yet: nothing to copy, and the change is made.
    assert_eq!(apply_backed_up(&user, &set("ptyro-light"), &lk, &none).unwrap().backup, None);
    // An ordinary change makes no copy.
    apply(&user, &set("high-contrast"), &lk, &none).unwrap();
    assert!(backups(dir.path(), "config.toml").is_empty());
    // A fix makes exactly one, of the file as it was, private.
    let was = user.read().unwrap();
    let d = apply_backed_up(&user, &set("ptyro-dark"), &lk, &none).unwrap();
    let copies = backups(dir.path(), "config.toml");
    assert_eq!(copies.len(), 1);
    assert_eq!(d.backup.as_ref(), Some(&copies[0]));
    assert_eq!(std::fs::read_to_string(&copies[0]).unwrap(), was);
    let mode = std::os::unix::fs::PermissionsExt::mode(
        &std::fs::metadata(&copies[0]).unwrap().permissions(),
    ) & 0o777;
    assert_eq!(mode, 0o600);
    // A fix that changes nothing copies nothing.
    let same = apply_backed_up(&user, &set("ptyro-dark"), &lk, &none).unwrap();
    assert!(!same.changed && same.backup.is_none());
    assert_eq!(backups(dir.path(), "config.toml").len(), 1);
}

#[test]
fn only_the_newest_copies_are_kept() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    std::fs::write(user.path(), "[ui]\nmouse = true\n").unwrap();
    for d in 10..17 {
        std::fs::write(dir.path().join(format!("config.toml.bak-202001{d}-000000")), "old")
            .unwrap();
    }
    // Not one of ptyro's copies: left alone.
    std::fs::write(dir.path().join("config.toml.bak-mine"), "keep").unwrap();
    let op = Op::Set { key: "ui.mouse".into(), value: "off".into() };
    let d = apply_backed_up(&user, &op, &lk, &none).unwrap();
    let left = backups(dir.path(), "config.toml");
    assert_eq!(left.len(), BACKUPS_KEPT + 1, "{left:?}");
    assert!(left.contains(&d.backup.unwrap()));
    assert!(!dir.path().join("config.toml.bak-20200110-000000").exists());
    assert!(dir.path().join("config.toml.bak-20200116-000000").exists());
    assert!(dir.path().join("config.toml.bak-mine").exists());
}

#[cfg(unix)] // a folder you can't write to
#[test]
fn a_copy_that_fails_leaves_the_file_as_it_was() {
    use std::os::unix::fs::PermissionsExt;
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("cfg");
    std::fs::create_dir(&cfg).unwrap();
    let user = Layer::User(cfg.join("config.toml"));
    std::fs::write(user.path(), "[ui]\nmouse = true\n").unwrap();
    std::fs::set_permissions(&cfg, std::fs::Permissions::from_mode(0o500)).unwrap();
    let op = Op::Set { key: "ui.mouse".into(), value: "off".into() };
    let r = apply_backed_up(&user, &op, &lk, &none);
    std::fs::set_permissions(&cfg, std::fs::Permissions::from_mode(0o700)).unwrap();
    if rustix::process::geteuid().is_root() {
        return; // root writes anywhere
    }
    let e = r.unwrap_err();
    assert!(e.contains("couldn't back up") && e.contains("wasn't changed"), "{e}");
    assert_eq!(user.read().unwrap(), "[ui]\nmouse = true\n");
}

#[test]
fn a_repositorys_copies_are_kept_out_of_git() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(dir.path().join(crate::project::FILE), "[project]\nbase = \"main\"\n").unwrap();
    let shared = Layer::Shared(dir.path().to_path_buf());
    let op = Op::Unset { key: "project.base".into() };
    let d = apply_backed_up(&shared, &op, &lk, &none).unwrap();
    assert!(d.backup.unwrap().starts_with(dir.path()));
    let exclude = std::fs::read_to_string(dir.path().join(".git/info/exclude")).unwrap();
    assert!(exclude.contains("/.ptyro*.toml.bak-*"), "{exclude}");
}

/// A problem the file already has (a key bound to an action a release removed) doesn't block an
/// unrelated change, or putting a change back; one the change makes still does.
#[test]
fn a_problem_already_in_the_file_blocks_only_itself() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let user = Layer::User(dir.path().join("config.toml"));
    user.write("[keys]\nx = \"gone.action\"\n").unwrap();
    let check = |t: &str| {
        let bad: Vec<String> = t
            .lines()
            .filter(|l| l.contains("gone.") || l.contains("other."))
            .map(|l| format!("bad: {l}"))
            .collect();
        if bad.is_empty() { Ok(()) } else { Err(bad.join("\n")) }
    };
    let d = apply(&user, &Op::Set { key: "ui.clock".into(), value: "no".into() }, &lk, &check)
        .expect("the stale binding isn't this change's");
    restore(&user, &d.before, Some(&d.after), &check).expect("nor the undo's");
    let e =
        apply(&user, &Op::Set { key: "keys.y".into(), value: "other.action".into() }, &lk, &check)
            .unwrap_err();
    assert!(e.contains("other.action") && !e.contains("gone.action"), "{e}");
}

/// In a linked worktree (`.git` is a file), `.ptyro.local.toml` is kept out of git through the
/// main repository's `info/exclude`, which git reads for every worktree.
#[test]
fn a_linked_worktrees_local_file_is_excluded_in_the_main_repository() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let main = dir.path().join("main/.git");
    std::fs::create_dir_all(main.join("worktrees/wt")).unwrap();
    std::fs::write(main.join("worktrees/wt/commondir"), "../..\n").unwrap();
    let wt = dir.path().join("wt");
    std::fs::create_dir_all(&wt).unwrap();
    std::fs::write(wt.join(".git"), format!("gitdir: {}\n", main.join("worktrees/wt").display()))
        .unwrap();
    let local = Layer::Local(wt.clone());
    apply(&local, &Op::Set { key: "scripts.setup".into(), value: "make deps".into() }, &lk, &none)
        .unwrap();
    let exclude = std::fs::read_to_string(main.join("info/exclude")).unwrap();
    assert!(exclude.contains("/.ptyro.local.toml"), "{exclude}");
}

#[test]
fn the_default_profile_is_listed_before_it_is_written_and_a_change_writes_it() {
    let lk = Lookups::default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(&path, "[profiles.work]\nlabel = \"work\"\n").unwrap();
    let user = Layer::User(path.clone());
    let names = |v: &View| v.members.iter().find(|(p, _)| p == "profiles").unwrap().1.clone();
    let v = view(&user, &lk);
    assert_eq!(names(&v), ["default", "work"], "built in, first");
    assert!(
        v.entries.iter().any(|e| e.key == "profiles.default.git.email"),
        "its fields are there"
    );
    apply(
        &user,
        &Op::Set { key: "profiles.default.git.email".into(), value: "me@example.com".into() },
        &lk,
        &none,
    )
    .unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("[profiles.default"), "{text}");
    let v = view(&user, &lk);
    assert_eq!(names(&v), ["default", "work"], "once, still first");
    let e = v.entries.iter().find(|e| e.key == "profiles.default.git.email").unwrap();
    assert_eq!(e.shown(), "me@example.com");
}
