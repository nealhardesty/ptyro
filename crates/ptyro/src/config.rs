//! `ptyro config path|check|show|edit|list|get|set|unset|add|rm|rename|schema` (SPEC §13, CFG1).

use std::io::{IsTerminal, Write};

use ptyro_core::config::Config;
use ptyro_core::model::ProjectInfo;
use ptyro_core::paths::Paths;
use ptyro_core::settings::{self, Layer, Lookups, Op, Scope};
use ptyro_core::{Error, ErrorCode};
use ptyro_protocol::{Reply, Request};

use crate::ConfigCmd;
use crate::cli::Ctx;

/// What the settings schema can't know: the actions the TUI has.
pub(crate) fn lookups() -> Lookups {
    Lookups {
        actions: ptyro_tui::keymap::ACTIONS
            .iter()
            .map(|a| (a.id.to_owned(), a.desc.to_owned()))
            .collect(),
        keys: ptyro_tui::keymap::default_keys(),
    }
}

/// The checks only the TUI can make of a whole user config: key bindings and the theme.
pub(crate) fn semantic(text: &str) -> Result<(), String> {
    let config = Config::parse(text)?;
    semantic_config(&config)
}

fn semantic_config(config: &Config) -> Result<(), String> {
    let problems = ptyro_tui::keymap::validate(config);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    if !ptyro_tui::theme::exists(&config.ui.theme) {
        return Err(format!("ui.theme: {}", ptyro_tui::theme::unknown(&config.ui.theme)));
    }
    Ok(())
}

/// The file a change goes to: yours, or with `--project` the repository's (`.ptyro.local.toml`,
/// or `.ptyro.toml` with `--shared`), with the project as the daemon has it (its pin).
async fn layer(
    ctx: &Ctx,
    project: Option<&str>,
    shared: bool,
) -> Result<(Layer, Option<ProjectInfo>), Error> {
    let Some(project) = project else { return Ok((Layer::User(Config::path(&ctx.paths)), None)) };
    // `.` is the repository you're in, as the daemon names its folder.
    let addr = crate::cli::addr_here(project.to_owned())?;
    let c = ctx.connect(false).await?;
    let Reply::Project { info, .. } = c.request(Request::ProjectGet { addr }).await? else {
        return Err(Error::internal("unexpected reply"));
    };
    let root = info.root.clone();
    Ok((if shared { Layer::Shared(root) } else { Layer::Local(root) }, Some(info)))
}

/// What the panel shows for `layer`: a project's with its pin, which ptyro keeps, not a file.
pub(crate) fn view_of(
    paths: &Paths,
    layer: &Layer,
    project: Option<&ProjectInfo>,
) -> settings::View {
    let view = settings::view(layer, &lookups());
    match project {
        Some(p) => {
            let profiles = Config::load(&Config::path(paths))
                .map(|c| c.profiles.keys().cloned().collect())
                .unwrap_or_default();
            view.with_pin(p.pin.as_deref(), profiles)
        }
        None => view,
    }
}

/// `config set|unset project.profile`: the project's pin, which the daemon keeps.
async fn pin(ctx: &Ctx, project: &ProjectInfo, profile: Option<String>) -> Result<i32, Error> {
    let c = ctx.connect(false).await?;
    c.request(Request::ProjectPin { addr: project.id.clone(), profile: profile.clone() }).await?;
    let key = settings::PIN;
    match profile {
        Some(p) => eprintln!("{key} is set: {}'s new sessions run as {p}", project.slug),
        None => eprintln!(
            "{key} is back to its default: {} is unpinned, so its sessions run as their workspace's profile",
            project.slug
        ),
    }
    eprintln!("  {}", settings::Apply::Next.says());
    Ok(0)
}

/// Set one key in this computer's own config, as `ptyro config set` does (no project layer).
pub(crate) fn set_user(paths: &Paths, key: &str, value: &str) -> Result<(), String> {
    let layer = Layer::User(Config::path(paths));
    let v = value_of(key, &[value.to_owned()]);
    settings::apply(
        &layer,
        &Op::Set { key: key.to_owned(), value: v },
        &lookups(),
        &extra_for(&layer),
    )
    .map(|_| ())
}

fn invalid(e: String) -> Error {
    Error::new(ErrorCode::Invalid, e)
}

/// A value from the command line: several words make a list or a command.
fn value_of(key: &str, words: &[String]) -> String {
    let listy = settings::find(key).is_some_and(|s| {
        matches!(
            s.kind,
            settings::Kind::List
                | settings::Kind::Argv
                | settings::Kind::Keys
                | settings::Kind::Set { .. }
        )
    });
    if listy && words.len() > 1 {
        serde_json::to_string(words).unwrap_or_default()
    } else {
        words.join(" ")
    }
}

/// Make the change and say what happened and when it applies. `backup` (a doctor's fix): copy
/// the file aside first, once: it is cleared when the copy is made, so a command's later changes
/// don't copy it again.
fn change(layer: &Layer, op: &Op, what: &str, backup: &mut bool) -> Result<(), Error> {
    let done = if *backup {
        settings::apply_backed_up(layer, op, &lookups(), &extra_for(layer))
    } else {
        settings::apply(layer, op, &lookups(), &extra_for(layer))
    }
    .map_err(invalid)?;
    if let Some(copy) = &done.backup {
        *backup = false;
        eprintln!("{what} (the file as it was is in {})", copy.display());
    } else if done.changed {
        eprintln!("{what}");
    }
    for n in &done.notes {
        eprintln!("  {n}");
    }
    if done.apply == settings::Apply::Restart && done.changed {
        eprintln!("  restart it with `ptyro daemon restart`");
    }
    Ok(())
}

/// The `[keys]` name when `key` is `keys.<name>` in your own config: keys are changed with
/// [`Op::Bind`], which knows the defaults (a default can be unbound or put back).
fn bound_key(layer: &Layer, key: &str) -> Option<String> {
    match settings::member_of(key) {
        Some((c, name)) if c.path == "keys" && layer.scope() == Scope::User => Some(name),
        _ => None,
    }
}

/// Make a key run `value` (`none` unbinds), or with `None` put it back to its default, saying
/// what it ran before when that was something else.
fn bind(layer: &Layer, name: &str, value: Option<String>, backup: &mut bool) -> Result<i32, Error> {
    let before = settings::view(layer, &lookups()).bindings;
    let was =
        value.as_ref().and_then(|v| settings::owner(&before, name).filter(|b| b.action != *v));
    let what = match &value {
        Some(v) if v == "none" => {
            format!("{name} is unbound (`ptyro config unset keys.{name}` brings the default back)")
        }
        Some(v) => format!("{name} runs {v}"),
        None => format!("{name} is back to its default"),
    };
    if let Some(b) = was {
        eprintln!("note: {name} ran {}: {}", b.action, b.help);
    }
    change(layer, &Op::Bind { changes: vec![(name.to_owned(), value)] }, &what, backup)?;
    Ok(0)
}

fn extra_for(layer: &Layer) -> impl Fn(&str) -> Result<(), String> + use<> {
    let user = layer.scope() == Scope::User;
    move |text: &str| if user { semantic(text) } else { Ok(()) }
}

/// With a remote daemon (over ssh), a setting it reads lives in its own file, not this
/// computer's: say so after changing this one, and how to change it there (WIN3).
fn elsewhere(ctx: &Ctx, user: bool, key: &str, args: &str) {
    if let Some(r) = ctx.remote.as_deref().filter(|_| user && !settings::read_by_client(key)) {
        eprintln!("note: {}", there(r, key, args));
    }
}

/// What [`elsewhere`] says, for the remote `r`.
fn there(r: &str, key: &str, args: &str) -> String {
    let run = match ptyro_client::remote::parse(r) {
        (dest, Some(port)) => format!("ssh -p {port} {dest} ptyro config {args}"),
        (dest, None) => format!("ssh {dest} ptyro config {args}"),
    };
    format!(
        "the daemon on {r} reads {key} from its own config, not this computer's: change it there with `{run}` (or in the TUI's settings, which opens it there)"
    )
}

pub async fn run(ctx: &Ctx, cmd: ConfigCmd) -> Result<i32, Error> {
    run_paths(&ctx.paths, cmd, ctx).await
}

async fn run_paths(paths: &Paths, cmd: ConfigCmd, ctx: &Ctx) -> Result<i32, Error> {
    let path = Config::path(paths);
    match cmd {
        ConfigCmd::List { section, changed, project, json } => {
            let (layer, info) = layer(ctx, project.as_deref(), false).await?;
            list(&view_of(paths, &layer, info.as_ref()), section.as_deref(), changed, json)
        }
        ConfigCmd::Get { key, explain, project, json } => {
            let (layer, info) = layer(ctx, project.as_deref(), false).await?;
            get(&view_of(paths, &layer, info.as_ref()), &key, explain, json)
        }
        ConfigCmd::Set { key, value, project, shared, mut backup } => {
            let (layer, info) = layer(ctx, project.as_deref(), shared).await?;
            let v = value_of(&key, &value);
            if let Some(info) = info.filter(|_| settings::kept(&key)) {
                return pin(ctx, &info, Some(v).filter(|v| !v.trim().is_empty())).await;
            }
            if let Some(name) = bound_key(&layer, &key) {
                return bind(&layer, &name, Some(v), &mut backup);
            }
            let op = Op::Set { key: key.clone(), value: v };
            change(&layer, &op, &format!("{key} is set"), &mut backup)?;
            elsewhere(ctx, project.is_none(), &key, &format!("set {key} {}", value.join(" ")));
            Ok(0)
        }
        ConfigCmd::Unset { keys, project, shared, mut backup } => {
            let (layer, info) = layer(ctx, project.as_deref(), shared).await?;
            // Keys go back to their defaults in one change: the file is checked as a whole, so
            // several bindings to actions ptyro no longer has (`ptyro doctor`'s fix) go together.
            let bound: Vec<String> = keys.iter().filter_map(|k| bound_key(&layer, k)).collect();
            match bound.as_slice() {
                [] => {}
                [one] => {
                    bind(&layer, one, None, &mut backup)?;
                }
                many => {
                    let changes = many.iter().map(|n| (n.clone(), None)).collect();
                    let what = format!("{} are back to their defaults", many.join(", "));
                    change(&layer, &Op::Bind { changes }, &what, &mut backup)?;
                }
            }
            for key in keys {
                if bound_key(&layer, &key).is_some() {
                    continue;
                }
                if let Some(info) = info.as_ref().filter(|_| settings::kept(&key)) {
                    pin(ctx, info, None).await?;
                    continue;
                }
                let done = if ptyro_core::retired::find(&key).is_some() {
                    format!("{key} is removed (ptyro no longer uses it)")
                } else {
                    format!("{key} is back to its default")
                };
                change(&layer, &Op::Unset { key: key.clone() }, &done, &mut backup)?;
                elsewhere(ctx, project.is_none(), &key, &format!("unset {key}"));
            }
            Ok(0)
        }
        ConfigCmd::Add { collection, name, fields, project, shared } => {
            let (layer, _) = layer(ctx, project.as_deref(), shared).await?;
            // A sink has no name: whatever stands where it would is its first field.
            let (name, fields) = match (&name, settings::collection(&collection).map(|c| c.layout))
            {
                (Some(n), Some(settings::Layout::Array)) => {
                    (None, std::iter::once(n.clone()).chain(fields).collect::<Vec<_>>())
                }
                _ => (name, fields),
            };
            let mut f = Vec::new();
            for x in &fields {
                let (k, v) = x.split_once('=').ok_or_else(|| {
                    invalid(format!(
                        "{x:?}: say FIELD=VALUE, like command=\"aider --model sonnet\""
                    ))
                })?;
                f.push((k.to_owned(), v.to_owned()));
            }
            let name = name.unwrap_or_default();
            if collection == "keys" && layer.scope() == Scope::User {
                let value = f.iter().find(|(k, _)| k == "value").map(|(_, v)| v.clone());
                return bind(
                    &layer,
                    &name,
                    Some(value.ok_or_else(|| {
                        invalid(
                            "a key needs what it runs: ptyro config add keys x value=session.next"
                                .into(),
                        )
                    })?),
                    &mut false,
                );
            }
            change(
                &layer,
                &Op::Add { path: collection.clone(), name: name.clone(), fields: f },
                &format!("added {collection} {name}"),
                &mut false,
            )?;
            Ok(0)
        }
        ConfigCmd::Rm { collection, name, project, shared, yes, mut backup } => {
            // Found first, then asked: one that isn't there is refused without a question.
            let (layer, _) = layer(ctx, project.as_deref(), shared).await?;
            let op = Op::Remove { path: collection.clone(), name: name.clone() };
            settings::preview(&layer, &op, &lookups(), &extra_for(&layer)).map_err(invalid)?;
            let q = format!("Remove {collection} {name}? {}", ptyro_core::removal::CONFIG_ENTRY);
            crate::cli::ask_first(&q, yes)?;
            change(&layer, &op, &format!("removed {collection} {name}"), &mut backup)?;
            Ok(0)
        }
        ConfigCmd::Rename { collection, from, to, project, shared } => {
            let (layer, _) = layer(ctx, project.as_deref(), shared).await?;
            change(
                &layer,
                &Op::Rename { path: collection.clone(), from: from.clone(), to: to.clone() },
                &format!("{from} is now {to}"),
                &mut false,
            )?;
            Ok(0)
        }
        ConfigCmd::Schema { project } => {
            let scope = if project.is_some() { Scope::Project } else { Scope::User };
            println!(
                "{}",
                serde_json::to_string_pretty(&settings::schema_json(scope)).unwrap_or_default()
            );
            Ok(0)
        }
        ConfigCmd::Path => {
            println!("{}", path.display());
            Ok(0)
        }
        ConfigCmd::Check { json: true } => {
            let (ok, notes, error) = match check(&path) {
                Ok(n) => (true, n, None),
                Err(e) => (false, Vec::new(), Some(e)),
            };
            // The keys a removed feature had, apart from the notes, for a client to offer removing.
            let retired =
                ptyro_core::retired::found(&std::fs::read_to_string(&path).unwrap_or_default());
            let v = serde_json::json!({ "path": path, "exists": path.exists(), "ok": ok, "notes": notes, "error": error, "retired": retired });
            println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
            Ok(if ok { 0 } else { ErrorCode::Invalid.exit_code() })
        }
        ConfigCmd::Check { json: false } => match check(&path) {
            Ok(notes) => {
                let what = if path.exists() {
                    path.display().to_string()
                } else {
                    "no config file (all defaults)".into()
                };
                println!("ok: {what}");
                for n in notes {
                    println!("note: {n}");
                }
                Ok(0)
            }
            Err(e) => Err(Error::new(ErrorCode::Invalid, e)),
        },
        ConfigCmd::Show { effective: _, json } => {
            let config =
                Config::load(&path).map_err(|e| Error::new(ErrorCode::Invalid, e.to_string()))?;
            if json {
                println!("{}", serde_json::to_string_pretty(&config).unwrap_or_default());
                return Ok(0);
            }
            let text =
                toml::to_string_pretty(&config).map_err(|e| Error::internal(e.to_string()))?;
            println!("# effective configuration ({}; defaults filled in)\n{text}", path.display());
            Ok(0)
        }
        ConfigCmd::Edit { key } => edit(&path, key.as_deref()),
    }
}

fn list(
    view: &settings::View,
    section: Option<&str>,
    changed: bool,
    json: bool,
) -> Result<i32, Error> {
    let mut entries: Vec<&settings::Entry> = view.entries.iter().collect();
    if let Some(s) = section {
        entries.retain(|e| {
            e.setting.section == s || e.key == s || e.key.starts_with(&format!("{s}."))
        });
        if entries.is_empty() && view.maps.iter().all(|(p, _)| p != s) {
            let known: Vec<&str> =
                settings::SECTIONS.iter().filter(|x| x.scope == view.scope).map(|x| x.id).collect();
            return Err(Error::new(
                ErrorCode::NotFound,
                format!("nothing under {s:?}; sections: {}", known.join(", ")),
            ));
        }
    }
    if changed {
        entries.retain(|e| e.changed());
    }
    // Every key, the defaults too (`--changed`: only what differs from them).
    let bindings: Vec<&settings::Binding> = view
        .bindings
        .iter()
        .filter(|_| section.is_none_or(|s| s == "keys"))
        .filter(|b| !changed || b.standing != settings::Standing::Default)
        .collect();
    if json {
        let v = serde_json::json!({
            "problem": view.problem,
            "files": view.to_json()["files"],
            "settings": entries.iter().map(|e| e.to_json()).collect::<Vec<_>>(),
            "maps": view.maps.iter().filter(|(p, _)| section.is_none_or(|s| s == p || settings::collection(p).is_some_and(|c| c.section == s))).map(|(p, m)| serde_json::json!({ "path": p, "items": m })).collect::<Vec<_>>(),
            "bindings": if section.is_none_or(|s| s == "keys") { bindings.clone() } else { Vec::new() },
        });
        println!("{}", serde_json::to_string_pretty(&v).unwrap_or_default());
        return Ok(0);
    }
    if let Some(p) = &view.problem {
        eprintln!(
            "note: the config doesn't load ({p}); defaults are shown. Fix it with `ptyro config edit`."
        );
    }
    let width = entries.iter().map(|e| e.key.len()).max().unwrap_or(0);
    let mut last = "";
    for e in &entries {
        if e.setting.section != last {
            last = e.setting.section;
            let title = settings::section(last).map_or(last, |s| s.title);
            println!("\n{title}");
        }
        let from = if e.changed() { format!("  ← {}", e.origin.says()) } else { String::new() };
        println!("  {:<width$}  {}{from}", e.key, e.shown());
    }
    print_bindings(&bindings);
    for (path, items) in view.maps.iter().filter(|(p, _)| p != "keys") {
        if section
            .is_some_and(|s| s != path && settings::collection(path).is_none_or(|c| c.section != s))
            || items.is_empty()
        {
            continue;
        }
        println!("\n{path}");
        for (k, v) in items {
            println!("  {k} = {v}");
        }
    }
    println!();
    Ok(0)
}

/// The keys, grouped by when they work, named as `config set keys.<name>` takes them.
fn print_bindings(bindings: &[&settings::Binding]) {
    let width = bindings.iter().map(|b| b.name.len()).max().unwrap_or(0);
    let action = bindings.iter().map(|b| b.action.len()).max().unwrap_or(0);
    let mut last = "";
    for b in bindings {
        if b.when != last {
            last = b.when;
            println!("\nkeys {last}");
        }
        let tag = match (b.standing, &b.default) {
            (settings::Standing::Default, _) => "(default)".to_owned(),
            (settings::Standing::Yours, _) => "← yours".to_owned(),
            (s, Some(d)) => format!("← {} (default: {d})", s.says()),
            (s, None) => format!("← {}", s.says()),
        };
        println!("  {:<width$}  {:<action$}  {tag}", b.name, b.action);
    }
}

fn get(view: &settings::View, key: &str, explain: bool, json: bool) -> Result<i32, Error> {
    let split = settings::split(key);
    // A key: what it runs now, a default's too.
    if let Some((c, name)) = settings::member_of(key)
        && c.path == "keys"
        && let Some(b) =
            view.bindings.iter().find(|b| settings::slot(&b.name) == settings::slot(&name))
    {
        if json {
            println!("{}", serde_json::to_string_pretty(b).unwrap_or_default());
        } else if explain {
            println!("{} = {}", b.name, b.action);
            println!("  {}", b.help);
            println!("  works:   {}", b.when);
            println!(
                "  default: {}",
                b.default.as_deref().unwrap_or("(no default: a key of your own)")
            );
            println!("  status:  {}", b.standing.says());
        } else {
            println!("{}", b.action);
        }
        return Ok(0);
    }
    // A binding or a prompt.
    if let Some((c, name)) = settings::member_of(key)
        && matches!(c.layout, settings::Layout::Map(_))
    {
        let value = view
            .maps
            .iter()
            .find(|(p, _)| p == c.path)
            .and_then(|(_, m)| m.iter().find(|(k, _)| *k == name))
            .map(|(_, v)| v.clone());
        let Some(value) = value else {
            return Err(Error::new(ErrorCode::NotFound, format!("{key} isn't set")));
        };
        println!(
            "{}",
            if json { serde_json::to_string(&value).unwrap_or_default() } else { value }
        );
        return Ok(0);
    }
    let Some(e) = view.entries.iter().find(|e| e.key == key) else {
        if settings::find(key).is_some() && split.len() > 2 {
            return Err(Error::new(
                ErrorCode::NotFound,
                format!(
                    "{key}: there is no such {}",
                    settings::member_of(key).map_or("entry", |(c, _)| c.noun)
                ),
            ));
        }
        return Err(Error::new(ErrorCode::NotFound, settings::unknown(key)));
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&e.to_json()).unwrap_or_default());
        return Ok(0);
    }
    if explain {
        println!("{} = {}", e.key, e.shown());
        println!("  {}", e.setting.help);
        println!("  default: {}", e.default_shown());
        let from = match (e.origin, e.line) {
            (settings::Origin::Default, _) => "the default".to_owned(),
            (o, Some(l)) => format!("{} line {l}", o.says()),
            (o, None) => o.says().to_owned(),
        };
        println!("  from:    {from}");
        println!("  {}", e.setting.apply.says());
        if let settings::Kind::Choice { choices } | settings::Kind::Set { choices } = e.setting.kind
        {
            for c in choices {
                println!("    {:<14} {}", c.value, c.help);
            }
        }
        return Ok(0);
    }
    // For scripts: the bare value, a list one per line.
    match &e.value {
        serde_json::Value::Null => {}
        serde_json::Value::String(s) => println!("{s}"),
        serde_json::Value::Array(a) => {
            for x in a {
                println!("{}", x.as_str().map_or_else(|| x.to_string(), str::to_owned));
            }
        }
        serde_json::Value::Bool(b) => println!("{b}"),
        other => println!("{other}"),
    }
    Ok(0)
}

/// Validate the file, including key bindings and action names; returns notes.
fn check(path: &std::path::Path) -> Result<Vec<String>, String> {
    let config = Config::load(path).map_err(|e| e.to_string())?;
    semantic_config(&config)?;
    let mut notes = check_config(config, path);
    if let Ok(text) = std::fs::read_to_string(path) {
        notes.extend(old_remote_keys(&text));
        notes.extend(retired_keys(&text));
    }
    Ok(notes)
}

/// The keys a removed feature had that the file still sets (SPEC §13.8): ignored, each with the
/// command that takes it out.
pub(crate) fn retired_keys(text: &str) -> Vec<String> {
    ptyro_core::retired::found(text)
        .iter()
        .map(|f| f.note(&format!("ptyro config unset {}", f.key)))
        .collect()
}

/// What `[remote]`'s old keys (`listen`, `tailscale`, `local`, `insecure`, `trusted_proxy`) were
/// read as, so a file written for an older ptyro says it is out of date.
fn old_remote_keys(text: &str) -> Vec<String> {
    let Some((_, notes)) = ptyro_core::config::migrate_remote(text) else { return Vec::new() };
    let mut out = vec![
        "[remote] still has keys from an older ptyro; they are read as follows, and `ptyro web on` rewrites the file (or delete those lines):".to_owned(),
    ];
    out.extend(notes.into_iter().map(|n| format!("  {n}")));
    out
}

/// `check` for text that isn't saved yet (the web app's editor). A key binding or theme that the
/// saved file already gets wrong is a note, not a refusal: the edit didn't make it, and the note
/// names its fix.
pub(crate) fn check_text(text: &str, path: &std::path::Path) -> Result<Vec<String>, String> {
    let config = Config::parse(text).map_err(|e| e.to_string())?;
    let was = std::fs::read_to_string(path).unwrap_or_default();
    settings::only_new(&semantic, &was)(text)?;
    let mut notes = semantic_config(&config)
        .err()
        .map_or_else(Vec::new, |e| e.lines().map(str::to_owned).collect());
    notes.extend(check_config(config, path));
    notes.extend(old_remote_keys(text));
    notes.extend(retired_keys(text));
    Ok(notes)
}

fn check_config(config: Config, path: &std::path::Path) -> Vec<String> {
    let mut notes: Vec<String> = config
        .reserved_in_use()
        .into_iter()
        .map(|(section, milestone)| {
            format!("[{section}] is accepted but not used until {milestone}")
        })
        .collect();
    if !path.exists() {
        notes.push(format!("create {} to change settings (`ptyro config edit`)", path.display()));
    }
    notes
}

/// Write the config (or any file that may hold secrets) atomically: the file 0600, directories
/// created for it 0700. Replacing a file also tightens an older, looser one.
pub(crate) fn write_private(path: &std::path::Path, text: &str) -> Result<(), Error> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        ptyro_core::os::create_private_dirs(dir)
            .map_err(|e| Error::internal(format!("{}: {e}", dir.display())))?;
    }
    write_atomic(path, text, 0o600)?;
    Ok(())
}

/// Replace `path` with `text` whole: written to a uniquely named file beside it (so two writers
/// never share one), flushed to disk, then renamed over it, so a crash leaves the old file or
/// the new one and never an empty one. A symlink is followed: the file it points at is what
/// changes, so a config kept in a dotfiles repository stays a link.
pub(crate) fn write_atomic(path: &std::path::Path, text: &str, mode: u32) -> Result<(), Error> {
    let err =
        |p: &std::path::Path, e: std::io::Error| Error::internal(format!("{}: {e}", p.display()));
    // Where the file really is (a dangling link is replaced where it points).
    let target = match std::fs::canonicalize(path) {
        Ok(real) => real,
        Err(_) => match std::fs::read_link(path) {
            Ok(to) => path.parent().map_or(to.clone(), |d| d.join(&to)),
            Err(_) => path.to_path_buf(),
        },
    };
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let name =
        target.file_name().map_or_else(|| "file".into(), |n| n.to_string_lossy().into_owned());
    let tmp = target.with_file_name(format!(
        ".{name}.{}.{}.{}.tmp",
        std::process::id(),
        ptyro_core::now_ms(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let written = (|| -> std::io::Result<()> {
        let mut f = ptyro_core::os::with_mode(
            std::fs::OpenOptions::new().write(true).create_new(true),
            mode,
        )
        .open(&tmp)?;
        f.write_all(text.as_bytes())?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, &target)
    })();
    if let Err(e) = written {
        let _ = std::fs::remove_file(&tmp);
        return Err(err(&target, e));
    }
    // (The new name is only durable once its directory is.)
    if let Some(dir) = target.parent()
        && let Ok(d) = std::fs::File::open(dir)
    {
        let _ = d.sync_all();
    }
    Ok(())
}

/// Hold an exclusive advisory lock on `<file>.lock` while `f` runs, so two writers (the web app,
/// a CLI, a TUI) don't both read the file, change it and lose each other's change. A lock that
/// can't be taken (a read-only directory) is not a reason to refuse the write.
pub(crate) fn with_lock<T>(path: &std::path::Path, f: impl FnOnce() -> T) -> T {
    let lock = path.with_file_name(format!(
        ".{}.lock",
        path.file_name().map_or_else(|| "file".into(), |n| n.to_string_lossy().into_owned())
    ));
    let guard = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&lock)
        .ok()
        .filter(|g| g.lock().is_ok());
    let out = f();
    drop(guard);
    out
}

/// Who besides its owner can read the file: its mode (`644`) when group or others can read or
/// write it.
pub(crate) fn too_open(path: &std::path::Path) -> Option<String> {
    ptyro_pty::acl::readable_by_others(path)
}

/// The editor's own way to open a file at a line: `+N` for the vi family, nano and emacs.
fn at_line(editor: &str, line: usize) -> String {
    let prog = editor.split_whitespace().next().unwrap_or("");
    let prog = prog.rsplit('/').next().unwrap_or(prog);
    match prog {
        "vi" | "vim" | "nvim" | "nano" | "emacs" | "emacsclient" | "less" | "view" => {
            format!(" +{line}")
        }
        _ => String::new(),
    }
}

fn edit(path: &std::path::Path, key: Option<&str>) -> Result<i32, Error> {
    if !path.exists() {
        write_private(path, &settings::starter())?;
    }
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_else(|_| "vi".into());
    let jump = match key {
        Some(k) => {
            let view = settings::view(&Layer::User(path.to_path_buf()), &lookups());
            match view.entries.iter().find(|e| e.key == k) {
                Some(e) => e.line.map(|l| at_line(&editor, l)).unwrap_or_default(),
                None if settings::member_of(k).is_some() => String::new(),
                None => return Err(Error::new(ErrorCode::NotFound, settings::unknown(k))),
            }
        }
        None => String::new(),
    };
    loop {
        let argv = ptyro_core::shell::editor_command(&format!("{editor}{jump}"), path);
        let status = std::process::Command::new(&argv[0])
            .args(&argv[1..])
            .status()
            .map_err(|e| Error::internal(format!("{editor}: {e}")))?;
        if !status.success() {
            return Err(Error::internal(format!("{editor} exited with {status}")));
        }
        match check(path) {
            Ok(notes) => {
                println!("ok: {}", path.display());
                for n in notes {
                    println!("note: {n}");
                }
                return Ok(0);
            }
            Err(e) => {
                eprintln!("ptyro: {e}");
                if !std::io::stdin().is_terminal() {
                    return Ok(ErrorCode::Invalid.exit_code());
                }
                eprint!("edit again? [Y/n] ");
                let _ = std::io::stderr().flush();
                let mut answer = String::new();
                let _ = std::io::stdin().read_line(&mut answer);
                if answer.trim().eq_ignore_ascii_case("n") {
                    return Ok(ErrorCode::Invalid.exit_code());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn a_remote_daemons_setting_says_where_to_change_it() {
        let s = there("ssh://me@box:2222", "k", "unset k");
        assert!(s.contains("`ssh -p 2222 me@box ptyro config unset k`"), "{s}");
        assert!(there("box", "k", "unset k").contains("`ssh box ptyro config unset k`"));
    }

    #[test]
    fn project_takes_its_value_like_every_other_flag() {
        use clap::Parser;
        // (The whole command tree is built on the stack: more than a test thread's 2 MiB.)
        std::thread::Builder::new()
            .stack_size(32 << 20)
            .spawn(|| {
                let parse = |args: &[&str]| {
                    let mut v = vec!["ptyro", "config"];
                    v.extend_from_slice(args);
                    crate::Cli::try_parse_from(v).ok().and_then(|c| match c.cmd {
                        Some(crate::Cmd::Config { cmd }) => Some(cmd),
                        _ => None,
                    })
                };
                // `--project P` and `--project=P` mean the same, as everywhere else.
                for args in
                    [&["list", "--project", "app", "ui"][..], &["list", "ui", "--project=app"]]
                {
                    let Some(ConfigCmd::List { section, project, .. }) = parse(args) else {
                        panic!("{args:?}")
                    };
                    assert_eq!((section.as_deref(), project.as_deref()), (Some("ui"), Some("app")));
                }
                let Some(ConfigCmd::Add { collection, name, project, .. }) =
                    parse(&["add", "-p", ".", "scripts.run", "dev", "command=make"])
                else {
                    panic!()
                };
                assert_eq!(
                    (collection.as_str(), name.as_deref(), project.as_deref()),
                    ("scripts.run", Some("dev"), Some("."))
                );
                // A bare `--project` is an error, never the next word taken quietly.
                assert!(parse(&["set", "x", "v", "--project"]).is_none());
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn a_write_is_whole_unique_and_follows_a_link() {
        let d = tempfile::tempdir().unwrap();
        let real = d.path().join("dotfiles/ptyro.toml");
        std::fs::create_dir_all(real.parent().unwrap()).unwrap();
        std::fs::write(&real, "[ui]\nmouse = true\n").unwrap();
        // Through a link.
        #[cfg(unix)]
        {
            let link = d.path().join("config.toml");
            std::os::unix::fs::symlink(&real, &link).unwrap();
            write_private(&link, "[ui]\nmouse = false\n").unwrap();
            // The link is still a link, and the file it points at changed.
            assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
        }
        #[cfg(not(unix))]
        write_private(&real, "[ui]\nmouse = false\n").unwrap();
        assert_eq!(std::fs::read_to_string(&real).unwrap(), "[ui]\nmouse = false\n");
        // No temporary file is left, and two writers never share a name.
        let left: Vec<_> = std::fs::read_dir(d.path().join("dotfiles"))
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left, ["ptyro.toml"], "{left:?}");
        let handles: Vec<_> = (0..8)
            .map(|i| {
                let p = real.clone();
                std::thread::spawn(move || {
                    write_private(&p, &format!("[ui]\nsidebar_width = {}\n", 20 + i))
                })
            })
            .collect();
        for h in handles {
            h.join().unwrap().unwrap();
        }
        let text = std::fs::read_to_string(&real).unwrap();
        assert!(text.starts_with("[ui]\nsidebar_width = "), "{text:?}");
        // The lock is exclusive and gives the closure's value back.
        assert_eq!(with_lock(&real, || 7), 7);
    }

    // Unix modes.
    #[cfg(unix)]
    #[test]
    fn configs_are_written_private() {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("new/ptyro/config.toml");
        let mode = |p: &std::path::Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
        write_private(&path, "[ui]\n").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        assert_eq!(mode(&d.path().join("new")), 0o700);
        assert_eq!(too_open(&path), None);
        // An older, world-readable file (and a stale temp file) get tightened.
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert_eq!(too_open(&path).as_deref(), Some("644"));
        let tmp = path.with_extension("toml.tmp");
        std::fs::write(&tmp, "").unwrap();
        std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o666)).unwrap();
        write_private(&path, "[ui]\nmouse = false\n").unwrap();
        assert_eq!(mode(&path), 0o600);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[ui]\nmouse = false\n");
    }
}
