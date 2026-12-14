//! What the web app asks of the machine ptyro runs on (ROADMAP WEB1.6): the config file, the
//! doctor's checks, profiles, the login service, the daemon's log and its
//! restart. The CLI does these with files and subprocesses of its own; a browser can't, so
//! `ptyro serve` does them for it at `POST /api/host`, for a device with `full` scope only (they
//! change the machine). The work is the CLI's own, shared, not copied.
//!
//! A request is `{"op": "config.get", …}`; the answer is JSON, or an error `{code, message}`.

use ptyro_core::config::Config;
use ptyro_core::{Error, ErrorCode};
use serde_json::{Value, json};

use crate::cli::Ctx;

fn str_of<'a>(a: &'a Value, k: &str) -> Result<&'a str, Error> {
    a[k].as_str().ok_or_else(|| Error::invalid(format!("{k} is needed")))
}

fn opt(a: &Value, k: &str) -> Option<String> {
    a[k].as_str().filter(|s| !s.is_empty()).map(str::to_owned)
}

/// Run ptyro itself with `args` (the CLI's own non-interactive commands) and say what it did.
async fn cli(args: &[&str]) -> Result<Value, Error> {
    let exe = std::env::current_exe().map_err(|e| Error::internal(format!("ptyro's path: {e}")))?;
    let out = tokio::process::Command::new(exe)
        .args(args)
        .stdin(std::process::Stdio::null())
        .output()
        .await
        .map_err(|e| Error::internal(format!("ptyro {}: {e}", args.join(" "))))?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_owned();
    Ok(json!({ "ok": out.status.success(), "out": text(&out.stdout), "err": text(&out.stderr) }))
}

/// Start `args` as a ptyro of its own, detached: it may outlive (or end) whatever asked.
fn detached(args: &[&str]) -> Result<(), Error> {
    let exe = std::env::current_exe().map_err(|e| Error::internal(format!("ptyro's path: {e}")))?;
    let mut cmd = std::process::Command::new(exe);
    cmd.args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    ptyro_core::os::detach(&mut cmd)
        .spawn()
        .map(|_| ())
        .map_err(|e| Error::internal(format!("ptyro {}: {e}", args.join(" "))))
}

/// What a CLI run said, as lines.
fn notes(r: &Value) -> Vec<String> {
    [&r["err"], &r["out"]]
        .iter()
        .filter_map(|v| v.as_str().filter(|s| !s.is_empty()).map(str::to_owned))
        .collect()
}

fn checks(r: &crate::doctor::Report) -> Value {
    json!({ "checks": r.0 })
}

pub async fn run(ctx: &Ctx, op: &str, a: &Value) -> Result<Value, Error> {
    let config_path = Config::path(&ctx.paths);
    match op {
        // ── the config file ──
        "config.get" => {
            let exists = config_path.exists();
            let text = if exists {
                std::fs::read_to_string(&config_path)
                    .map_err(|e| Error::internal(format!("{}: {e}", config_path.display())))?
            } else {
                ptyro_core::settings::starter()
            };
            Ok(json!({ "path": config_path, "exists": exists, "text": text }))
        }
        "config.check" => {
            let notes = crate::config::check_text(str_of(a, "text")?, &config_path)
                .map_err(|e| Error::new(ErrorCode::Invalid, e))?;
            Ok(json!({ "notes": notes }))
        }
        "config.save" => {
            let text = str_of(a, "text")?;
            let notes = crate::config::check_text(text, &config_path)
                .map_err(|e| Error::new(ErrorCode::Invalid, e))?;
            // `base`: the text the editor was opened on. If the file is something else now (the
            // settings page, a command or an editor changed it), saving would silently undo that.
            let base = a["base"].as_str();
            crate::config::with_lock(&config_path, || {
                if let Some(base) = base {
                    let now = std::fs::read_to_string(&config_path).unwrap_or_default();
                    let was =
                        if now.is_empty() { ptyro_core::settings::starter() } else { now.clone() };
                    if now != base && was != base {
                        return Err(Error::new(
                            ErrorCode::Conflict,
                            "the file changed since you opened it: reload it to see what changed, then save again",
                        ));
                    }
                }
                crate::config::write_private(&config_path, text)
            })?;
            if let Ok(c) = ctx.connect(false).await {
                let _ = c.request(ptyro_protocol::Request::ReloadConfig).await;
            }
            Ok(json!({ "notes": notes }))
        }
        // ── the settings panel (CFG1.3): the schema, a view of the values, one change at a time ──
        "settings.schema" => Ok(json!({
            "user": ptyro_core::settings::schema_json(ptyro_core::settings::Scope::User),
            "project": ptyro_core::settings::schema_json(ptyro_core::settings::Scope::Project),
        })),
        "settings.view" => {
            let (layer, project) = settings_layer(ctx, a).await?;
            Ok(settings_view(&ctx.paths, &layer, project.as_ref()))
        }
        "settings.apply" => {
            let (layer, project) = settings_layer(ctx, a).await?;
            let op = settings_op(&a["change"])?;
            // The project's pin is the daemon's to keep, not a file's (SPEC §13.7).
            if let Some(p) = &project
                && let ptyro_core::settings::Op::Set { key, .. }
                | ptyro_core::settings::Op::Unset { key } = &op
                && ptyro_core::settings::kept(key)
            {
                let profile = match &op {
                    ptyro_core::settings::Op::Set { value, .. } => {
                        Some(value.trim().to_owned()).filter(|v| !v.is_empty())
                    }
                    _ => None,
                };
                if a["dry"].as_bool().unwrap_or(false) {
                    return Ok(json!({ "ok": true }));
                }
                let c = ctx.connect(false).await?;
                let ptyro_protocol::Reply::Project { info, .. } = c
                    .request(ptyro_protocol::Request::ProjectPin { addr: p.id.clone(), profile })
                    .await?
                else {
                    return Err(Error::internal("unexpected reply"));
                };
                let changed = info.pin != p.pin;
                let said = match &info.pin {
                    Some(pr) => format!("{}'s new sessions run as {pr}", info.slug),
                    None => format!(
                        "{} is unpinned: its sessions run as their workspace's profile",
                        info.slug
                    ),
                };
                return Ok(json!({
                    "changed": changed,
                    "notes": if changed { vec![said] } else { vec!["already like that".to_owned()] },
                    "apply": ptyro_core::settings::Apply::Next,
                    "before": null, "after": null, "backup": null, "kept": true,
                    "view": settings_view(&ctx.paths, &layer, Some(&info)),
                }));
            }
            let lk = crate::config::lookups();
            let extra = |t: &str| {
                if layer.scope() == ptyro_core::settings::Scope::User {
                    crate::config::semantic(t)
                } else {
                    Ok(())
                }
            };
            // `dry`: only whether it would be accepted (a form checking as you type).
            if a["dry"].as_bool().unwrap_or(false) {
                ptyro_core::settings::preview(&layer, &op, &lk, &extra)
                    .map_err(|e| Error::new(ErrorCode::Invalid, e))?;
                return Ok(json!({ "ok": true }));
            }
            // `backup`: a doctor's fix (the Health page), the file copied aside first.
            let done = if a["backup"].as_bool().unwrap_or(false) {
                ptyro_core::settings::apply_backed_up(&layer, &op, &lk, &extra)
            } else {
                ptyro_core::settings::apply(&layer, &op, &lk, &extra)
            }
            .map_err(|e| Error::new(ErrorCode::Invalid, e))?;
            Ok(json!({
                "changed": done.changed, "notes": done.notes, "apply": done.apply,
                "before": done.before, "after": done.after, "backup": done.backup,
                "view": settings_view(&ctx.paths, &layer, project.as_ref()),
            }))
        }
        "settings.restore" => {
            let (layer, project) = settings_layer(ctx, a).await?;
            let user = layer.scope() == ptyro_core::settings::Scope::User;
            // `expect`: the file as the change left it. If it is something else now, putting the
            // old text back would undo what happened since.
            ptyro_core::settings::restore(
                &layer,
                str_of(a, "text")?,
                a["expect"].as_str(),
                &|t: &str| {
                    if user { crate::config::semantic(t) } else { Ok(()) }
                },
            )
            .map_err(|e| Error::new(ErrorCode::Invalid, e))?;
            Ok(json!({ "view": settings_view(&ctx.paths, &layer, project.as_ref()) }))
        }
        "config.show" => {
            let config = Config::load(&config_path)
                .map_err(|e| Error::new(ErrorCode::Invalid, e.to_string()))?;
            let text =
                toml::to_string_pretty(&config).map_err(|e| Error::internal(e.to_string()))?;
            Ok(json!({ "path": config_path, "text": text }))
        }

        // ── about (UX2.1): the same document as `ptyro about --json` ──
        "about" => serde_json::to_value(crate::about::collect(ctx).await)
            .map_err(|e| Error::internal(e.to_string())),

        // ── health ──
        "doctor" => Ok(checks(
            // The agents' newest versions as the daemon's daily look remembered them (BOOT5):
            // `updates.check` (the page's "Look for newer versions now") looks afresh.
            &crate::doctor::collect(ctx, a["quick"].as_bool().unwrap_or(false), false, false).await,
        )),
        "profile.doctor" => Ok(checks(&crate::doctor::profile_checks(ctx, opt(a, "name")).await?)),
        // Newer versions of the agents, looked up now (BOOT5): `ptyro update --check --json`.
        "updates.check" => {
            let r = cli(&["update", "--check", "--json"]).await?;
            let out = r["out"].as_str().unwrap_or_default();
            serde_json::from_str(out).map_err(|_| {
                Error::internal(format!("ptyro update --check: {}", notes(&r).join("; ")))
            })
        }

        // Keep an agent installed another way as it is (BOOT7): added to the computer's
        // `updates.keep_installer`, so the move isn't offered again; the daemon reads it live.
        "updates.keep" => {
            let name = str_of(a, "name")?;
            let item = ptyro_agents::setup::resolve(name)
                .map_err(|e| Error::new(ptyro_core::ErrorCode::NotFound, e))?;
            crate::setup::keep_installer(&ctx.paths, std::slice::from_ref(&item.id))
                .map_err(Error::invalid)?;
            // The daemon reads it now, not when its watcher next looks: the page asks for the
            // plan again at once.
            if let Ok(c) = ctx.connect(false).await {
                let _ = c.request(ptyro_protocol::Request::ReloadConfig).await;
            }
            Ok(json!({ "kept": item.id }))
        }

        // ptyro itself (BOOT6): `ptyro update ptyro --yes` in a session on the daemon, which the
        // page opens; an administrator's binary is refused with the command to run there.
        "updates.self" => {
            let info = crate::own::spawn_update(ctx).await?;
            Ok(json!({ "session": info.id.full() }))
        }

        // ── profiles ──
        "profile.new" => {
            let adopt = a["adopt"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned())))
                        .collect()
                })
                .unwrap_or_default();
            let new = crate::profiles::NewProfile {
                name: str_of(a, "name")?.to_owned(),
                adopt,
                label: opt(a, "label"),
                color: opt(a, "color"),
                git_name: opt(a, "git_name"),
                git_email: opt(a, "git_email"),
                ssh_key: opt(a, "ssh_key"),
                matches: a["matches"]
                    .as_array()
                    .map(|m| m.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect())
                    .unwrap_or_default(),
            };
            Ok(json!({ "notes": crate::profiles::create(ctx, new).await? }))
        }
        "profile.rm" => Ok(
            json!({ "notes": crate::profiles::remove(ctx, str_of(a, "name")?, a["force"].as_bool().unwrap_or(false)).await? }),
        ),
        "profile.rename" => Ok(
            json!({ "notes": crate::profiles::rename(ctx, str_of(a, "old")?, str_of(a, "new")?).await? }),
        ),
        "profile.sync" => Ok(json!({ "notes": crate::profiles::sync(ctx, str_of(a, "name")?)? })),
        "profile.detect" => {
            let found: Vec<Value> = crate::profiles::detect_list(ctx)?
                .into_iter()
                .map(|(s, known)| json!({ "profile": s.profile, "sources": s.sources, "toml": s.to_toml(), "known": known }))
                .collect();
            Ok(json!({ "found": found }))
        }
        "profile.detect_apply" => {
            let only: Option<Vec<String>> = a["profiles"]
                .as_array()
                .map(|m| m.iter().filter_map(|x| x.as_str().map(str::to_owned)).collect());
            Ok(json!({ "notes": crate::profiles::detect_apply(ctx, only.as_deref()).await? }))
        }
        "profile.login" => {
            let (_c, info) =
                crate::profiles::login(ctx, str_of(a, "name")?, str_of(a, "target")?, false)
                    .await?;
            Ok(json!({ "session": info.id.full() }))
        }

        // ── logins (BOOT4): where each stands, and one run in a session the web shows ──
        "login.list" => {
            let r = cli(&["login", "--check", "--json"]).await?;
            let rows: Value =
                serde_json::from_str(r["out"].as_str().unwrap_or("")).map_err(|_| {
                    Error::internal(format!("ptyro login --check: {}", notes(&r).join("; ")))
                })?;
            Ok(json!({ "logins": rows, "profiles": ptyro_agents::setup::login::PROFILES_HINT }))
        }
        "login.start" => {
            let info = crate::logins::spawn(ctx, str_of(a, "id")?).await?;
            Ok(json!({ "session": info.id.full() }))
        }

        // `ptyro pair --open`: the computer's own browser (inside WSL, Windows') gets a paired
        // web app. `--json` returns at once instead of waiting for the browser.
        // A session in a new tab of a terminal on the computer (WIN3). The server has no terminal
        // of its own (the daemon started it), so inside WSL it asks Windows Terminal, when it's
        // there; elsewhere there is none to ask.
        "session.tab" => {
            let id = str_of(a, "session")?;
            let mut here = ptyro_tui::tab::here();
            here.tmux = false;
            here.windows_terminal = here.wt_exe.is_some();
            let plan = ptyro_tui::tab::plan(ptyro_tui::tab::Place::Tab, id, None, &here).map_err(|_| {
                Error::new(
                    ErrorCode::Unsupported,
                    "nothing on the computer can be asked for a terminal tab: that works when it is \
                     WSL with Windows Terminal",
                )
            })?;
            let (exe, args) =
                plan.argv.split_first().ok_or_else(|| Error::internal("no command"))?;
            let ok = tokio::process::Command::new(exe)
                .args(args)
                .stdin(std::process::Stdio::null())
                .status()
                .await
                .is_ok_and(|s| s.success());
            if !ok {
                return Err(Error::internal(format!("{exe} didn't open it")));
            }
            Ok(json!({ "said": format!("Opened in {}", plan.what) }))
        }
        "pair.open" => {
            let r = cli(&["pair", "--open", "--json"]).await?;
            if r["ok"] == json!(false) {
                return Err(Error::invalid(r["err"].as_str().unwrap_or("failed").to_owned()));
            }
            let doc: Value =
                serde_json::from_str(r["out"].as_str().unwrap_or("{}")).unwrap_or_default();
            Ok(json!({
                "opened": doc["opened"],
                "url": doc["url"],
                "device": doc["device"]["name"],
                "notes": doc["notes"],
            }))
        }
        "service.install" | "service.uninstall" => {
            let verb =
                if op.ends_with("uninstall") { "uninstall-service" } else { "install-service" };
            let r = cli(&["daemon", verb]).await?;
            if r["ok"] == json!(false) {
                return Err(Error::invalid(r["err"].as_str().unwrap_or("failed").to_owned()));
            }
            Ok(json!({ "notes": notes(&r) }))
        }

        // ── the daemon ──
        "daemon.logs" => {
            let dir = ctx.paths.log_dir();
            let newest = std::fs::read_dir(&dir)
                .map_err(|e| Error::new(ErrorCode::NotFound, format!("{}: {e}", dir.display())))?
                .filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().starts_with("daemon"))
                .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
                .ok_or_else(|| {
                    Error::new(ErrorCode::NotFound, format!("no daemon logs in {}", dir.display()))
                })?;
            let lines = a["lines"].as_u64().unwrap_or(200).min(5000) as usize;
            Ok(json!({ "path": newest.path(), "text": tail(&newest.path(), lines) }))
        }
        "web.logs" => {
            let path = ctx.paths.state.join("serve.log");
            let lines = a["lines"].as_u64().unwrap_or(200).min(5000) as usize;
            Ok(json!({ "path": path, "text": tail(&path, lines) }))
        }
        // These end the connection that asked: they go on by themselves, and the app reconnects.
        // ── leaving: what an uninstall would remove (read-only) ──
        "uninstall.plan" => {
            let env = crate::uninstall::Env::current();
            let plan =
                crate::uninstall::plan(ctx, &env, &crate::uninstall::Opts::default()).await?;
            Ok(
                json!({ "plan": plan, "text": crate::uninstall::render(&plan, &env), "command": plan.command }),
            )
        }
        // What the removed chats left (2026-12-08): the Health page's "Delete chat.db", which
        // asked first; as `ptyro doctor --fix` deletes it.
        "chats.delete" => Ok(json!({ "freed": crate::doctor::delete_chat_leftovers(&ctx.paths)? })),
        "agy.plugin.enable" => {
            crate::doctor::enable_agy_plugin(ctx).await?;
            Ok(json!({}))
        }
        "daemon.restart" => {
            detached(&["daemon", "restart", "--force"])?;
            Ok(json!({ "started": true }))
        }
        "daemon.stop" => {
            detached(&["daemon", "stop", "--force"])?;
            Ok(json!({ "started": true }))
        }

        // ── other machines (MM1.B): claiming a code is an HTTPS request from this machine ──
        "machine.add" => {
            let mut args = vec!["machine", "add", str_of(a, "target")?, "--json"];
            let name = opt(a, "name");
            if let Some(n) = name.as_deref() {
                args.extend(["--name", n]);
            }
            if a["force"].as_bool().unwrap_or(false) {
                args.push("--force");
            }
            let r = cli(&args).await?;
            if r["ok"] != true {
                return Err(Error::invalid(notes(&r).join(" ")));
            }
            Ok(serde_json::from_str(r["out"].as_str().unwrap_or("{}")).unwrap_or(r))
        }
        "machine.pair" => {
            let url = opt(a, "url");
            let mut args = vec!["machine", "pair", "--json"];
            if let Some(u) = url.as_deref() {
                args.extend(["--url", u]);
            }
            let r = cli(&args).await?;
            if r["ok"] != true {
                return Err(Error::invalid(notes(&r).join(" ")));
            }
            Ok(serde_json::from_str(r["out"].as_str().unwrap_or("{}")).unwrap_or(r))
        }
        // Removed (2026-11-17, the pare-down): an older page that still asks is told so.
        "integrations.ls"
        | "integrations.install"
        | "integrations.uninstall"
        | "backup.create"
        | "tour.start"
        | "tour.end" => Err(Error::new(
            ErrorCode::Unsupported,
            format!(
                "{op} was removed from ptyro on 2026-11-17: reload this page for the current web app"
            ),
        )),

        other => Err(Error::invalid(format!("no such operation: {other}"))),
    }
}

/// The last `lines` lines of a log, read from its end: a log can be large, and asking for its
/// tail must not read it all.
fn tail(path: &std::path::Path, lines: usize) -> String {
    use std::io::{Read, Seek, SeekFrom};
    const WINDOW: u64 = 1 << 20;
    let Ok(mut f) = std::fs::File::open(path) else { return String::new() };
    let len = f.metadata().map_or(0, |m| m.len());
    let start = len.saturating_sub(WINDOW);
    let mut buf = Vec::new();
    if f.seek(SeekFrom::Start(start)).is_err() || f.take(WINDOW).read_to_end(&mut buf).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&buf);
    let mut all: Vec<&str> = text.lines().collect();
    // Started mid-line: the first piece is not a whole line.
    if start > 0 && !all.is_empty() {
        all.remove(0);
    }
    all[all.len().saturating_sub(lines)..].join("\n")
}

/// The file a settings call is about: yours, or with `project` the repository's (`shared` for the
/// committed one), with the project as the daemon has it (its pin).
async fn settings_layer(
    ctx: &Ctx,
    a: &Value,
) -> Result<(ptyro_core::settings::Layer, Option<ptyro_core::model::ProjectInfo>), Error> {
    use ptyro_core::settings::Layer;
    if a["scope"].as_str() != Some("project") {
        return Ok((Layer::User(Config::path(&ctx.paths)), None));
    }
    let addr = str_of(a, "project")?.to_owned();
    let c = ctx.connect(false).await?;
    let ptyro_protocol::Reply::Project { info, .. } =
        c.request(ptyro_protocol::Request::ProjectGet { addr }).await?
    else {
        return Err(Error::internal("unexpected reply"));
    };
    let root = info.root.clone();
    let layer = if a["shared"].as_bool().unwrap_or(false) {
        Layer::Shared(root)
    } else {
        Layer::Local(root)
    };
    Ok((layer, Some(info)))
}

fn settings_view(
    paths: &ptyro_core::paths::Paths,
    layer: &ptyro_core::settings::Layer,
    project: Option<&ptyro_core::model::ProjectInfo>,
) -> Value {
    let mut v = crate::config::view_of(paths, layer, project).to_json();
    v["layer"] = json!({
        "kind": match layer {
            ptyro_core::settings::Layer::User(_) => "user",
            ptyro_core::settings::Layer::Shared(_) => "shared",
            ptyro_core::settings::Layer::Local(_) => "local",
        },
        "path": layer.path(),
    });
    v
}

fn settings_op(v: &Value) -> Result<ptyro_core::settings::Op, Error> {
    use ptyro_core::settings::Op;
    let s = |k: &str| str_of(v, k).map(str::to_owned);
    Ok(match v["t"].as_str() {
        Some("set") => Op::Set { key: s("key")?, value: s("value")? },
        Some("unset") => Op::Unset { key: s("key")? },
        Some("add") => Op::Add {
            path: s("path")?,
            name: v["name"].as_str().unwrap_or_default().to_owned(),
            fields: v["fields"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, x)| Some((k.clone(), x.as_str()?.to_owned())))
                        .collect()
                })
                .unwrap_or_default(),
        },
        Some("remove") => Op::Remove { path: s("path")?, name: s("name")? },
        Some("rename") => Op::Rename { path: s("path")?, from: s("from")?, to: s("to")? },
        Some("bind") => Op::Bind {
            changes: v["changes"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|c| {
                            Some((c[0].as_str()?.to_owned(), c[1].as_str().map(str::to_owned)))
                        })
                        .collect()
                })
                .unwrap_or_default(),
        },
        other => return Err(Error::invalid(format!("no such change: {other:?}"))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_logs_tail_is_read_from_its_end() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("serve.log");
        assert_eq!(tail(&p, 3), "");
        std::fs::write(&p, "one\ntwo\nthree\nfour\n").unwrap();
        assert_eq!(tail(&p, 2), "three\nfour");
        assert_eq!(tail(&p, 99), "one\ntwo\nthree\nfour");
        // A log much bigger than the window: the last lines, whole, without reading the rest.
        let big: String = (0..300_000).map(|i| format!("line {i}\n")).collect();
        std::fs::write(&p, &big).unwrap();
        assert!(big.len() > 2 << 20);
        assert_eq!(tail(&p, 2), "line 299998\nline 299999");
    }
}
