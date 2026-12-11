//! `ptyro home` (SPEC §26.8, §26.11–§26.15): Mission Control as text.
//!
//! By default (`[home] layout = "missions"`), active sessions and dirty worktrees render as
//! Mission Cards ranked by whose move it is, with quiet projects beneath them and every profile's
//! usage at the bottom. `--projects` renders the classic project-grouped table.
//!
//! `ptyro home <session>` opens a session's full Mission Dossier and honest Activity X-Ray
//! (`--activity all|commands|files|attention`). `ptyro home <project>` unfolds a project's trail:
//! where it was left off, what happened there lately, and its hot files.

use std::io::IsTerminal;
use std::time::{Duration, Instant};

use ptyro_core::Error;
use ptyro_core::config::HomeLayout;
use ptyro_core::home::{
    self, ActivityFilter, ActivityXRay, FleetAnswer, HomeView, MissionCard, OpinionVerdict,
    SecondOpinion, Section, StandupBrief,
};
use ptyro_protocol::{HomeDismiss, Reply, Request};
use serde::Serialize;

use crate::cli::Ctx;

pub struct Args {
    pub target: Option<String>,
    pub json: bool,
    pub projects: bool,
    pub missions: bool,
    pub refresh: bool,
    pub activity: Option<String>,
    pub standup: bool,
    pub profile: Option<String>,
    pub second_opinion: bool,
    pub agent: Option<String>,
    pub put_away: bool,
    pub restore: bool,
}

/// `ptyro ask "<question>" [--profile P] [--json]` (Wave 2, SPEC §26.16).
pub async fn ask_fleet(
    ctx: &Ctx,
    question: String,
    profile: Option<String>,
    json: bool,
) -> Result<i32, Error> {
    let c = ctx.connect(true).await?;
    let answer = match c.request(Request::FleetAsk { profile, question }).await? {
        Reply::FleetAnswer { answer } => *answer,
        _ => return Err(Error::internal("unexpected reply")),
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&answer).unwrap_or_default());
        return Ok(0);
    }
    print!("{}", paint(&format_fleet_answer(&answer), std::io::stdout().is_terminal()));
    Ok(0)
}

fn format_standup(s: &StandupBrief) -> String {
    let mut out = String::new();
    let away =
        if s.away_ms > 0 { format!(" · away {}", home::span(s.away_ms)) } else { String::new() };
    out.push_str(&format!("STANDUP ({}{away})\n  {}\n", s.profile, s.headline));
    for b in &s.bullets {
        out.push_str(&format!("  • {b}\n"));
    }
    if !s.triage_order.is_empty() {
        out.push_str(&format!("  triage order: {}\n", s.triage_order.join(" → ")));
    }
    out
}

fn format_fleet_answer(a: &FleetAnswer) -> String {
    let mut out = format!("FLEET ANSWER ({})\n  {}\n", a.profile, a.answer);
    if !a.cited_sessions.is_empty() {
        out.push_str(&format!("  cited: {}\n", a.cited_sessions.join(", ")));
    }
    out
}

fn format_opinion(session: &str, op: &SecondOpinion) -> String {
    let v = match op.verdict {
        OpinionVerdict::Ready => "✓ ready",
        OpinionVerdict::Caution => "⚠ caution",
        OpinionVerdict::Issues => "✗ issues",
    };
    let model = op.reviewer_model.as_deref().map(|m| format!(" ({m})")).unwrap_or_default();
    let mut out = format!("SECOND OPINION ({session} · {}{model} — {v})\n", op.reviewer_agent);
    for b in &op.bullets {
        out.push_str(&format!("  • {b}\n"));
    }
    out
}

#[derive(Serialize)]
struct DossierJson<'a> {
    mission: &'a MissionCard,
    #[serde(skip_serializing_if = "Option::is_none")]
    activity: Option<&'a ActivityXRay>,
}

async fn ask(
    c: &ptyro_client::Client,
    trail: Option<String>,
    dismiss: Option<HomeDismiss>,
    restore: bool,
) -> Result<HomeView, Error> {
    match c.request(Request::Home { trail, dismiss, restore, here: true }).await? {
        Reply::Home { home } => Ok(*home),
        _ => Err(Error::internal("unexpected reply")),
    }
}

async fn ask_activity(
    c: &ptyro_client::Client,
    session: String,
    filter: ActivityFilter,
) -> Result<Option<ActivityXRay>, Error> {
    match c.request(Request::HomeActivity { session, filter: Some(filter) }).await {
        Ok(Reply::HomeActivity { activity }) => Ok(Some(*activity)),
        Ok(_) => Err(Error::internal("unexpected reply")),
        Err(e) if e.code == ptyro_core::ErrorCode::Unsupported => Ok(None),
        Err(e) => Err(e),
    }
}

/// Find a MissionCard matching a session name/id, mission key, or prefix.
fn find_mission<'a>(view: &'a HomeView, word: &str) -> Option<&'a MissionCard> {
    let w = word.trim();
    if w.is_empty() {
        return None;
    }
    let wl = w.to_ascii_lowercase();
    // 1. Exact match on key, session_id, or session_name.
    if let Some(m) = view.missions.iter().find(|m| {
        m.key.eq_ignore_ascii_case(w)
            || m.session_id.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(w))
            || m.session_name.as_deref().is_some_and(|s| s.eq_ignore_ascii_case(w))
    }) {
        return Some(m);
    }
    // 2. Prefix match on session_id or session_name.
    if let Some(m) = view.missions.iter().find(|m| {
        m.session_id.as_deref().is_some_and(|s| s.to_ascii_lowercase().starts_with(&wl))
            || m.session_name.as_deref().is_some_and(|s| s.to_ascii_lowercase().starts_with(&wl))
    }) {
        return Some(m);
    }
    None
}

pub async fn run(ctx: &Ctx, a: Args) -> Result<i32, Error> {
    let filter = match a.activity.as_deref() {
        Some(raw) => ActivityFilter::parse(raw).ok_or_else(|| {
            Error::invalid(format!(
                "unknown --activity filter {raw:?} (expected all, commands, files, or attention)"
            ))
        })?,
        None => ActivityFilter::All,
    };

    // Home is worth having with nothing running: the daemon is started for it.
    let c = ctx.connect(true).await?;

    if a.standup {
        let standup = match c
            .request(Request::HomeStandup { profile: a.profile.clone(), force: a.refresh })
            .await?
        {
            Reply::HomeStandup { standup } => *standup,
            _ => return Err(Error::internal("unexpected reply")),
        };
        if a.json {
            println!("{}", serde_json::to_string_pretty(&standup).unwrap_or_default());
        } else {
            print!("{}", paint(&format_standup(&standup), std::io::stdout().is_terminal()));
        }
        return Ok(0);
    }

    if a.second_opinion {
        let Some(target) = a.target.clone() else {
            return Err(Error::invalid(
                "--second-opinion needs a session: `ptyro home <session> --second-opinion`",
            ));
        };
        let opinion = match c
            .request(Request::SecondOpinion { session: target.clone(), agent: a.agent.clone() })
            .await?
        {
            Reply::SecondOpinion { opinion } => *opinion,
            _ => return Err(Error::internal("unexpected reply")),
        };
        if a.json {
            println!("{}", serde_json::to_string_pretty(&opinion).unwrap_or_default());
        } else {
            print!(
                "{}",
                paint(&format_opinion(&target, &opinion), std::io::stdout().is_terminal())
            );
        }
        return Ok(0);
    }

    let mut view = ask(&c, a.target.clone(), None, a.restore).await?;

    if a.refresh {
        let session = match a.target.as_deref() {
            Some(word) => match find_mission(&view, word) {
                Some(m) => m.session_id.clone().or_else(|| Some(word.to_owned())),
                None => Some(word.to_owned()),
            },
            None => None,
        };
        c.request(Request::HomeRefreshBrief { session: session.clone() }).await?;
        // Wait briefly so fast briefs (and test hooks) show up in this invocation's output.
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            view = ask(&c, a.target.clone(), None, false).await?;
            let still_refreshing = match &session {
                Some(sid) => view.missions.iter().any(|m| {
                    m.brief_refreshing
                        && (m.session_id.as_deref() == Some(sid.as_str())
                            || m.session_name.as_deref() == Some(sid.as_str()))
                }),
                None => view.missions.iter().any(|m| m.brief_refreshing),
            };
            if !still_refreshing || Instant::now() >= deadline {
                break;
            }
            tokio::time::sleep(Duration::from_millis(80)).await;
        }
    }

    if let Some(word) = a.target.as_deref() {
        let mission_match = find_mission(&view, word).cloned();

        if a.put_away {
            if let Some(row) = view.find(word) {
                let t = row.next();
                if !t.next.dismissable() {
                    return Err(Error::invalid(format!(
                        "{}'s next thing is \"{}\": only what was left hanging can be put away",
                        row.name,
                        t.next.verb()
                    )));
                }
                let put = HomeDismiss { key: t.key.clone(), stamp: t.stamp.clone() };
                let was = format!("{}: {} {}", row.name, t.next.verb(), t.text);
                view = ask(&c, a.target.clone(), Some(put), false).await?;
                if !a.json {
                    eprintln!(
                        "put away until it changes ({was}); `ptyro home --restore` brings everything back"
                    );
                }
            } else if let Some(card) = mission_match {
                if !card.next.dismissable() {
                    return Err(Error::invalid(format!(
                        "{}'s next thing is \"{}\": only what was left hanging can be put away",
                        card.session_name.as_deref().unwrap_or(&card.project_name),
                        card.next.verb()
                    )));
                }
                let put = HomeDismiss {
                    key: card.dismiss_key.clone(),
                    stamp: card.dismiss_stamp.clone(),
                };
                let was = format!(
                    "{}: {} {}",
                    card.session_name.as_deref().unwrap_or(&card.project_name),
                    card.next.verb(),
                    card.text
                );
                view = ask(&c, None, Some(put), false).await?;
                if !a.json {
                    eprintln!(
                        "put away until it changes ({was}); `ptyro home --restore` brings everything back"
                    );
                }
                if a.json {
                    println!("{}", serde_json::to_string_pretty(&view).unwrap_or_default());
                } else {
                    print!(
                        "{}",
                        paint(&render_overview(&view, &a), std::io::stdout().is_terminal())
                    );
                }
                return Ok(0);
            } else {
                return Err(Error::invalid(
                    "--put-away needs a project or session: `ptyro home <project> --put-away`",
                ));
            }
        } else if let Some(card) = mission_match {
            let xray = match &card.session_id {
                Some(sid) => ask_activity(&c, sid.clone(), filter).await?,
                None => None,
            };
            if a.json {
                let payload = DossierJson { mission: &card, activity: xray.as_ref() };
                println!("{}", serde_json::to_string_pretty(&payload).unwrap_or_default());
            } else {
                let text = home::dossier_text(&card, xray.as_ref());
                print!("{}", paint(&text, std::io::stdout().is_terminal()));
            }
            return Ok(0);
        } else if view.trail.is_none() {
            let names: Vec<&str> = view.rows.iter().map(|r| r.name.as_str()).collect();
            let sessions: Vec<&str> =
                view.missions.iter().filter_map(|m| m.session_name.as_deref()).collect();
            let mut msg = format!(
                "no project \"{word}\" on home (there {}: {})",
                if names.len() == 1 { "is" } else { "are" },
                if names.is_empty() { "none yet".to_owned() } else { names.join(", ") }
            );
            if !sessions.is_empty() {
                msg.push_str(&format!("; active missions: {}", sessions.join(", ")));
            }
            return Err(Error::invalid(msg));
        }
    }

    if a.json {
        println!("{}", serde_json::to_string_pretty(&view).unwrap_or_default());
        return Ok(0);
    }
    let rendered = if a.target.is_some() { home::text(&view) } else { render_overview(&view, &a) };
    print!("{}", paint(&rendered, std::io::stdout().is_terminal()));
    Ok(0)
}

fn render_overview(view: &HomeView, a: &Args) -> String {
    let layout = if a.projects {
        HomeLayout::Projects
    } else if a.missions {
        HomeLayout::Missions
    } else {
        view.layout
    };
    match layout {
        HomeLayout::Projects => home::text(view),
        HomeLayout::Missions => {
            if view.missions.is_empty() && view.rows.iter().any(|r| r.section != Section::Quiet) {
                // When only remembered hanging projects exist (no live sessions or dirty worktrees),
                // show the project-grouped view so remembered items stay visible.
                home::text(view)
            } else {
                home::mission_text(view)
            }
        }
    }
}

/// The text with its section titles bold and the first one's in colour, on a terminal.
fn paint(text: &str, terminal: bool) -> String {
    // (What was said is already without control characters: `home::clean`.)
    if !terminal {
        return text.to_owned();
    }
    text.lines()
        .map(|l| {
            if l == Section::Needs.title() || l.trim_start().starts_with("FLAG:") {
                format!("\x1b[1;33m{l}\x1b[0m\n")
            } else if Section::ALL.iter().any(|s| l == s.title())
                || l.starts_with("MISSION:")
                || l.starts_with("STANDUP")
                || l.starts_with("FLEET ANSWER")
                || l.starts_with("GOAL")
                || l.starts_with("WHERE IT STANDS")
                || l.starts_with("SINCE YOU LOOKED")
                || l.starts_with("STEPS")
                || l.starts_with("NEXT STEPS")
                || l.starts_with("SUBAGENTS")
                || l.starts_with("MODIFIED FILES")
                || l.starts_with("SECOND OPINION")
                || l.starts_with("ACTIVITY X-RAY")
            {
                format!("\x1b[1m{l}\x1b[0m\n")
            } else {
                format!("{l}\n")
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_terminal_gets_colour() {
        let text = "1 needs you\n\nNEEDS YOU\n  ptyro  answer  go?\n\nQUIET\n  blog\n";
        assert_eq!(paint(text, false), text);
        let painted = paint(text, true);
        assert!(painted.contains("\x1b[1;33mNEEDS YOU\x1b[0m\n"));
        assert!(painted.contains("\x1b[1mQUIET\x1b[0m\n"));
        assert!(painted.contains("  ptyro  answer  go?\n"));
    }

    #[test]
    fn dossier_headings_and_flags_are_painted_on_terminal() {
        let text = "MISSION: auth  [working]\n  FLAG: ↻ spinning\n\nGOAL\n  Fix login\n";
        let painted = paint(text, true);
        assert!(painted.contains("\x1b[1mMISSION: auth  [working]\x1b[0m\n"));
        assert!(painted.contains("\x1b[1;33m  FLAG: ↻ spinning\x1b[0m\n"));
        assert!(painted.contains("\x1b[1mGOAL\x1b[0m\n"));
    }
}
