//! The Library's Sources tab (SPEC §25.10, ROADMAP KB3.7): what is read into the knowledge
//! base. Every project is, by itself; a folder or a file is once it is given (`i`, the ingest
//! form, which takes what `ptyro ingest` takes). Each row says what it holds, when it was
//! last read, what went wrong, and how far a read of it is (`KbRoots`, asked again while
//! something is being read; `KbProgress` between the asks). `s` looks at one again, `S` at
//! all of them, `x` stops reading one (the daemon asks first, in its words), `b` reads what
//! the agents kept before ptyro did, `t` switches the keeping of agent sessions, `c` that of
//! shell commands and `o` that of what they print (`kb.shell`).
//!
//! **Whose a root is** (KB6.5): a root the profiles' rules don't place is held, seen by no
//! agent. Held roots are listed first, under "Place them", by who owns their remote; `P` says
//! whose agents see the selected root (a profile, every profile, or the rules again), and for
//! a held one, of every held root of its owner at once. **A removal that waits** (KB6.7): `p`
//! confirms it.
//!
//! With machines linked, the machine filter says whose roots are listed and acted on: roots
//! are each machine's own (SPEC §25.11).

use std::time::{Duration, Instant};

use ptyro_core::kb::{KbPlan, KbRootInfo, PLACE_ALL, RootKind, RootOptions, RootSpec, RootState};

use super::*;
use crate::form::{Field, Form, Make};

/// How often the tab asks again while something is being read or removed.
const POLL: Duration = Duration::from_secs(1);
/// A pick's value that places every held root of the owner, not the one alone.
const GROUP: &str = "group:";

impl Library {
    /// The selected root.
    pub(super) fn root(&self) -> Option<&KbRootInfo> {
        self.sources.get(self.sel).filter(|_| self.tab == Tab::Sources)
    }

    /// The linked machine whose roots are listed (`None`: this computer's).
    pub(super) fn far(&self) -> Option<String> {
        self.machine.clone().filter(|m| m != "here" && self.tab == Tab::Sources)
    }

    /// Something is being read or removed: the list is asked for again until it is done.
    fn busy(&self) -> bool {
        self.sources.iter().any(|r| r.progress.is_some() || r.removing)
            || self.status.as_ref().is_some_and(|s| s.queued > 0)
    }
}

/// A form's "Seen by" left as it is: the profiles' rules (`match`) say whose it is.
const RULES: &str = "whose the profiles' rules say";

/// The clone form's "none": cloned without a pin (`project clone` with no `--pin`, 1.69).
pub(crate) const NO_PIN: &str = "\u{0}none";

/// The roots as the tab lists them: each GitHub account's repositories under it, in their
/// order, the rest as the daemon gave them.
pub(super) fn arrange(roots: Vec<KbRootInfo>) -> Vec<KbRootInfo> {
    let owner =
        |r: &KbRootInfo| r.root.options.github.as_ref().map(|g| g.owner.to_ascii_lowercase());
    let (repos, rest): (Vec<_>, Vec<_>) =
        roots.into_iter().partition(|r| r.root.kind != RootKind::Account && repo_of(r).is_some());
    let mut out = Vec::new();
    for r in rest {
        let mine = (r.root.kind == RootKind::Account).then(|| owner(&r)).flatten();
        out.push(r);
        if let Some(o) = mine {
            out.extend(repos.iter().filter(|x| owner(x).as_deref() == Some(&o)).cloned());
        }
    }
    // (A repository whose account is gone: at the end, on its own.)
    let shown: Vec<String> = out.iter().map(|r| r.root.id.clone()).collect();
    out.extend(repos.into_iter().filter(|r| !shown.contains(&r.root.id)));
    out
}

/// A repository of a GitHub account (`acme/app`): the root is its clone.
pub(super) fn repo_of(r: &KbRootInfo) -> Option<String> {
    let g = r.root.options.github.as_ref()?;
    g.repo.as_ref().map(|repo| format!("{}/{repo}", g.owner))
}

/// The repository (`owner/repo`) whose clone holds the file at `uri`, if one does: an
/// account's clones are in ptyro's data folder, `<repos>/<owner>/<repo>/…`, where `repos` is
/// that folder (`<data>/kb/repos`, see [`Library::repos_dir`]). A folder of yours that only
/// happens to be called `kb/repos` is not one.
pub(crate) fn repo_of_uri(uri: &str, repos: &str) -> Option<String> {
    let path = uri.strip_prefix("file://")?;
    let rest = path.strip_prefix(repos.trim_end_matches('/'))?.strip_prefix('/')?;
    let mut parts = rest.split('/');
    let (owner, repo) = (parts.next()?, parts.next()?);
    (!owner.is_empty() && !repo.is_empty() && !repo.starts_with('.') && parts.next().is_some())
        .then(|| format!("{owner}/{repo}"))
}

/// Held roots first, by who owns their remote (the "Place them" part), then the rest as the
/// daemon lists them.
pub(super) fn order(roots: &mut [KbRootInfo]) {
    roots.sort_by_key(|r| match r.held() {
        Some(_) => (0, r.root.options.facts.owner.clone().unwrap_or_default()),
        None => (1, String::new()),
    });
}

/// Whose agents see what a root holds, in words.
fn seen(r: &KbRootInfo) -> String {
    // (A daemon from before KB6 says no `seen_by`: the root's own profile, else every one.)
    match (r.seen_by.as_deref().or(r.root.profile.as_deref()), r.held()) {
        (_, Some(why)) => format!("no agent: held, {why}"),
        (Some(PLACE_ALL) | None, _) => "every profile's agents".to_owned(),
        (Some(p), _) => format!("profile {p}'s agents"),
    }
}

/// How a root stands, in a word or two.
fn state_of(r: &KbRootInfo) -> String {
    match (r.removing, r.progress, r.root.state) {
        (true, ..) => "being removed".to_owned(),
        (_, Some((done, of)), _) if of > 0 => format!("reading {done} of {of}"),
        (_, Some(_), _) => "waiting to be read".to_owned(),
        (.., RootState::Ok) if r.held().is_some() => "held".to_owned(),
        (.., RootState::Ok) if r.waiting() > 0 => format!("{} to remove: p", r.waiting()),
        (.., RootState::Missing) => "missing".to_owned(),
        (.., RootState::Error) => "failing".to_owned(),
        (.., RootState::Syncing) => "being read".to_owned(),
        (.., RootState::Ok) => match r.root.synced_ms {
            Some(t) => format!("read {} ago", crate::ui::ago(t)),
            None => "not read yet".to_owned(),
        },
    }
}

/// What a root holds: `12 files, 40 commits, 300 pieces`.
fn holds(r: &KbRootInfo) -> String {
    let n = |n: u64, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    let mut parts = vec![n(r.files, "file")];
    if r.commits > 0 {
        parts.push(n(r.commits, "commit"));
    }
    parts.push(pieces(r.chunks));
    parts.join(", ")
}

/// What is read of a root's files, where it says so itself (else the settings decide).
fn tiers(o: &RootOptions) -> Vec<String> {
    let mut out = Vec::new();
    for (what, v) in [("comments", o.comments), ("code", o.code), ("commits", o.commits)] {
        match v {
            Some(true) => out.push(what.to_owned()),
            Some(false) => out.push(format!("no {what}")),
            None => {}
        }
    }
    if !o.include.is_empty() {
        out.push(format!("only {}", o.include.join(", ")));
    }
    if !o.exclude.is_empty() {
        out.push(format!("not {}", o.exclude.join(", ")));
    }
    if o.once {
        out.push("read once".to_owned());
    }
    out
}

/// The line over the list: what the tab is, and whether agent sessions are kept.
pub(super) fn about(app: &App, l: &Library) -> Line<'static> {
    let dim = fg(app, app.theme.dim);
    let sessions = match l.status.as_ref().map(|s| s.sessions) {
        Some(false) => "agent sessions are not kept (t keeps them)",
        _ => "agent sessions are kept as they happen",
    };
    let whose = match l.far() {
        Some(m) => format!("what {m} reads"),
        None => "what is read: your projects by themselves, and the folders you add".to_owned(),
    };
    Line::styled(format!(" {whose} · {sessions}"), dim)
}

/// What is kept of your shells, and the keys that change it (`kb.shell`). `None`: a daemon
/// from before shells were kept, or a linked machine's sources (the switches are this
/// computer's).
pub(super) fn shells(l: &Library) -> Option<&'static str> {
    if l.far().is_some() {
        return None;
    }
    match l.status.as_ref()?.shell.as_str() {
        "off" => Some("nothing of your shells is kept · c keeps the commands you run in them"),
        "commands" => Some(
            "shell commands are kept, not what they print · c stops keeping them · o also keeps what they print",
        ),
        "output" => Some(
            "shell commands are kept, and what they print · o stops keeping what they print · c stops keeping both",
        ),
        _ => None,
    }
}

/// The keys, for the foot of the panel.
pub(super) fn keys(app: &App, l: &Library) -> String {
    let mut keys = vec!["i read a folder", "s look again", "S at all of them", "x stop reading it"];
    // (An account holds nothing itself: its repositories are placed, each.)
    if l.root().is_some_and(|r| r.root.profile.is_none() && r.root.kind != RootKind::Account) {
        keys.push("P whose it is");
    }
    if l.root().is_some_and(|r| r.waiting() > 0) {
        keys.push("p remove what waits");
    }
    let repo = l.root().is_some_and(|r| repo_of(r).is_some());
    let c = if repo { "c clone it as a project" } else { "c shell commands" };
    keys.extend(["b agents' history", "t keep sessions", c, "o their output"]);
    keys.extend(["j/k move", "y path", "[ ] as", "0 everything"]);
    if !app.machines.is_empty() {
        keys.push("Tab machine");
    }
    keys.push(if l.show_status { "v the list" } else { "v status" });
    keys.extend(["1 Search", "2 Notes", "Esc"]);
    keys.join(" · ")
}

/// The roots: what each is called and how it stands, then where it is and what it holds, then
/// what went wrong with it.
pub(super) fn draw_rows(app: &App, f: &mut Frame<'_>, area: Rect, l: &Library) {
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let width = area.width as usize;
    let mut out: Vec<(Line<'static>, Option<usize>)> = Vec::new();
    let mut sel_line = 0;
    const INDENT: &str = "          ";
    let say = |out: &mut Vec<(Line<'static>, Option<usize>)>, text: &str, st: Style| {
        for line in wrapped(text, width.saturating_sub(2)) {
            out.push((Line::styled(format!(" {line}"), st), None));
        }
    };
    if let Some(note) = &l.note {
        say(&mut out, note, dim);
    }
    if let Some(shells) = shells(l) {
        say(&mut out, shells, dim);
    }
    if l.loading && l.sources.is_empty() {
        say(&mut out, "Looking…", dim);
    } else if l.sources.is_empty() && l.note.is_none() {
        say(
            &mut out,
            "nothing is read yet: a project is, once ptyro knows it; i reads a folder or a file",
            dim,
        );
    }
    let held = l.sources.iter().filter(|r| r.held().is_some()).count();
    let mut owner: Option<Option<String>> = None;
    for (i, r) in l.sources.iter().enumerate() {
        // "Place them": the held ones first, under who owns them; then the rest.
        if held > 0 && i == 0 {
            let st = fg(app, t.blocked).add_modifier(Modifier::BOLD);
            say(
                &mut out,
                &format!("Place them: {held} held, seen by no agent until you say whose (P)"),
                st,
            );
        }
        if r.held().is_some() {
            let o = r.root.options.facts.owner.clone();
            if owner.as_ref() != Some(&o) {
                say(&mut out, &format!("  {}", o.as_deref().unwrap_or("no remote")), dim);
                owner = Some(o);
            }
        } else if held > 0 && i == held {
            out.push((Line::raw(""), None));
        }
        if i == l.sel {
            sel_line = out.len();
        }
        let state = state_of(r);
        let mut name = r.root.name.clone();
        crate::ui::truncate_width(&mut name, width.saturating_sub(13 + state.chars().count()));
        let mut st = fg(app, t.text);
        if i == l.sel {
            st = st.add_modifier(Modifier::REVERSED);
        }
        let bad = matches!(r.root.state, RootState::Missing | RootState::Error);
        // (An account's repositories, under it.)
        let kind = if repo_of(r).is_some() { "  repo".to_owned() } else { r.root.kind.to_string() };
        let warn = r.held().is_some() || r.waiting() > 0;
        let state_st = if bad {
            fg(app, t.error)
        } else if warn {
            fg(app, t.blocked)
        } else {
            dim
        };
        out.push((
            Line::from(vec![
                Span::styled(format!(" {kind:<8}"), fg(app, t.accent)),
                Span::styled(format!(" {name} "), st),
                Span::styled(format!(" {state}"), state_st),
            ]),
            Some(i),
        ));
        let mut about = vec![holds(r)];
        about.extend(
            (r.seen_by.as_ref().or(r.root.profile.as_ref()))
                .filter(|p| *p != PLACE_ALL)
                .map(|p| format!("profile {p}")),
        );
        about.push(r.root.path.clone());
        for line in wrapped(&about.join(" · "), width.saturating_sub(INDENT.len() + 1)) {
            out.push((Line::styled(format!("{INDENT}{line}"), dim), Some(i)));
        }
        if let Some(e) = &r.root.error {
            for line in wrapped(e, width.saturating_sub(INDENT.len() + 1)) {
                let st = if bad { fg(app, t.error) } else { dim };
                out.push((Line::styled(format!("{INDENT}{line}"), st), Some(i)));
            }
        }
    }
    // The agents' own history, while it is read behind everything else.
    if let Some(n) = l.status.as_ref().map(|s| s.queued).filter(|n| *n > 0) {
        out.push((Line::raw(""), None));
        say(&mut out, &format!("{n} waiting to be read (agent sessions, and their history)"), dim);
    }
    let room = area.height as usize;
    let skip = sel_line.saturating_sub(room.saturating_sub(4));
    let mut drawn = l.drawn.borrow_mut();
    let mut lines = Vec::new();
    for (n, (line, row)) in out.into_iter().skip(skip).take(room).enumerate() {
        if let Some(r) = row {
            drawn.push((area.y + n as u16, r));
        }
        lines.push(line);
    }
    f.render_widget(Paragraph::new(lines), area);
}

/// The selected root, in full, beside the list.
pub(super) fn draw_root(app: &App, f: &mut Frame<'_>, area: Rect, l: &Library) {
    let t = &app.theme;
    let dim = fg(app, t.dim);
    let Some(r) = l.root() else { return };
    let mut lines =
        vec![Line::styled(r.root.name.clone(), fg(app, t.text).add_modifier(Modifier::BOLD))];
    let fact = |label: &str, value: String| {
        Line::from(vec![
            Span::styled(format!("{label:<10}"), dim),
            Span::styled(value, fg(app, t.text)),
        ])
    };
    let kind = match (r.root.kind, repo_of(r)) {
        (_, Some(_)) => "a repository of a GitHub account, cloned shallow and read",
        (RootKind::Project, _) => "a project: read for as long as ptyro has it",
        (RootKind::Folder, _) => "a folder you gave",
        (RootKind::File, _) => "a file you gave",
        (RootKind::Account, _) => "a GitHub account: each of its repositories, cloned and read",
        (RootKind::Other, _) => "a kind of root a newer ptyro made, which this one doesn't read",
    };
    lines.push(fact("it is", kind.to_owned()));
    if let Some(g) = &r.root.options.github {
        match &g.repo {
            None => {
                let take = match (g.only.is_empty(), g.except.is_empty()) {
                    (true, true) => "every repository (not archived ones or forks)".to_owned(),
                    (false, true) => format!("only {}", g.only.join(", ")),
                    (true, false) => format!("all but {}", g.except.join(", ")),
                    (false, false) => {
                        format!("only {}, not {}", g.only.join(", "), g.except.join(", "))
                    }
                };
                lines.push(fact("takes", take));
                if let Some(at) = g.listed_ms {
                    lines.push(fact("listed", when(at)));
                }
            }
            Some(_) => {
                lines.extend(g.url.clone().map(|u| fact("on GitHub", u)));
                if let (Some(b), Some(h)) = (&g.branch, &g.cloned) {
                    let short: String = h.chars().take(10).collect();
                    lines.push(fact("cloned", format!("{b} at {short}")));
                }
            }
        }
    }
    lines.push(fact("at", r.root.path.clone()));
    lines.push(fact("state", state_of(r)));
    lines.push(fact("holds", holds(r)));
    if let Some(p) = &r.project_name {
        lines.push(fact("project", p.clone()));
    }
    lines.push(fact("seen by", seen(r)));
    if let Some(o) = &r.root.options.facts.owner {
        lines.push(fact("owner", o.clone()));
    }
    let own = tiers(&r.root.options);
    let reads = if own.is_empty() {
        "what your settings say (Knowledge: comments, code, commits)".to_owned()
    } else {
        own.join(" · ")
    };
    lines.push(fact("reads", reads));
    if let Some(at) = r.root.added_ms {
        lines.push(fact("since", when(at)));
    }
    if let Some(at) = r.root.synced_ms {
        lines.push(fact("last read", when(at)));
    }
    if let Some(e) = &r.root.error {
        lines.push(Line::raw(""));
        let bad = matches!(r.root.state, RootState::Missing | RootState::Error);
        lines.push(Line::styled(e.clone(), if bad { fg(app, t.error) } else { dim }));
    }
    lines.push(Line::raw(""));
    let stop = match (r.root.kind, repo_of(r)) {
        (_, Some(_)) => {
            "x leaves it out of its account from now on · c clones it as a project of yours"
        }
        (RootKind::Project, _) => "it stops being read when the project is removed from ptyro",
        (RootKind::Account, _) => {
            "x stops reading the account and drops its repositories' clones and what was kept"
        }
        _ => "x stops reading it and drops what was kept of it (your files aren't touched)",
    };
    lines.push(Line::styled(format!("s looks at it again now · {stop}"), dim));
    if r.root.profile.is_none() {
        let what = if r.held().is_some() {
            "P says whose it is: a profile, or every profile"
        } else {
            "P says whose it is instead"
        };
        lines.push(Line::styled(what.to_owned(), dim));
    }
    if r.waiting() > 0 {
        lines.push(Line::styled(
            format!("p removes the {} file(s) that went, which it kept for you", r.waiting()),
            fg(app, t.blocked),
        ));
    }
    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), area);
}

/// What the ingest form asks for. A switch (comments, code, commits) starts at what the
/// settings say (`kb`), and says something only when it was moved from there: one left as it
/// stands leaves the settings deciding, now and when they change. `kb` is `None` for another
/// computer, whose settings are its own: there every switch says what it shows. `here`: the
/// path is this computer's, so one that is not whole is made whole (another computer's paths
/// are its own).
pub(super) fn spec_of(form: &Form, here: bool, kb: Option<&ptyro_core::config::Kb>) -> RootSpec {
    let globs = |key: &str| -> Vec<String> {
        form.get(key).split(',').map(str::trim).filter(|g| !g.is_empty()).map(Into::into).collect()
    };
    let on = |key: &str| !form.get(key).is_empty();
    let said = |key: &str, set: fn(&ptyro_core::config::Kb) -> bool| {
        Some(on(key)).filter(|v| kb.map(set) != Some(*v))
    };
    let mut path = form.get("path").trim().to_owned();
    if here
        && !path.starts_with('~')
        && std::path::Path::new(&path).is_relative()
        && let Ok(dir) = std::env::current_dir()
    {
        path = dir.join(&path).display().to_string();
    }
    RootSpec {
        path,
        name: form.opt("name"),
        project: form.opt("project"),
        profile: form.opt("profile"),
        options: RootOptions {
            include: globs("include"),
            exclude: globs("exclude"),
            comments: said("comments", |kb| kb.comments),
            code: said("code", |kb| kb.code),
            commits: said("commits", |kb| kb.commits),
            once: on("once"),
            ..RootOptions::default()
        },
    }
}

/// The account form's spec: what `ptyro ingest gh:OWNER` takes. `kb`: the settings its
/// switches are shown from (`None`: another machine's, so every switch says what it shows).
/// `Err`: what is wrong with a field.
pub(crate) fn account_spec(
    form: &Form,
    kb: Option<&ptyro_core::config::Kb>,
) -> Result<RootSpec, (&'static str, String)> {
    let owner =
        form.get("owner").trim().trim_start_matches("gh:").trim_start_matches('@').to_owned();
    let ok = !owner.is_empty() && owner.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
    if !ok {
        return Err(("owner", format!("{owner:?} isn't a GitHub account's name (like acme)")));
    }
    let list = |key: &str| -> Vec<String> {
        form.get(key).split(',').map(str::trim).filter(|g| !g.is_empty()).map(Into::into).collect()
    };
    let on = |key: &str| !form.get(key).is_empty();
    let said = |key: &str, set: fn(&ptyro_core::config::Kb) -> bool| {
        Some(on(key)).filter(|v| kb.map(set) != Some(*v))
    };
    Ok(RootSpec {
        path: format!("gh:{owner}"),
        name: None,
        project: None,
        profile: form.opt("profile"),
        options: RootOptions {
            include: list("include"),
            exclude: list("exclude"),
            comments: said("comments", |kb| kb.comments),
            code: said("code", |kb| kb.code),
            commits: said("commits", |kb| kb.commits),
            once: on("once"),
            github: Some(ptyro_core::kb::RootGithub {
                owner,
                only: list("only"),
                except: list("except"),
                all: on("all"),
                ..Default::default()
            }),
            ..RootOptions::default()
        },
    })
}

/// The clone form's request: "none" clones it unpinned (`no_pin`), whatever the daemon would
/// pin it to.
pub(crate) fn clone_request(form: &Form) -> Request {
    let pin = form.opt("pin");
    let no_pin = pin.as_deref() == Some(NO_PIN);
    Request::ProjectClone {
        repo: form.get("repo").trim().to_owned(),
        into: form.opt("into"),
        workspace: form.opt("workspace"),
        pin: pin.filter(|_| !no_pin),
        no_pin,
        plan: false,
    }
}

/// What a read that was asked for will take, as the command says it.
fn planned(name: &str, path: &str, plan: &KbPlan) -> String {
    let again = if plan.existing { " (read already: looked at again)" } else { "" };
    format!("{name} ({path}): {}{again}", plan.line())
}

impl App {
    /// A key on the Sources tab's list.
    pub(super) fn sources_key(&mut self, mut l: Box<Library>, key: KeyEvent) {
        let ch = match key.code {
            KeyCode::Char { c } if !key.mods.has(Mods::CTRL) => Some(c),
            _ => None,
        };
        let last = l.sources.len().saturating_sub(1);
        let mut act = None;
        match (key.code, ch) {
            (KeyCode::Esc, _) | (_, Some('q')) => return,
            (KeyCode::Down, _) | (_, Some('j')) => l.sel = (l.sel + 1).min(last),
            (KeyCode::Up, _) | (_, Some('k')) => l.sel = l.sel.saturating_sub(1),
            (KeyCode::PageDown, _) => l.sel = (l.sel + PAGE).min(last),
            (KeyCode::PageUp, _) => l.sel = l.sel.saturating_sub(PAGE),
            (_, Some('g')) => l.sel = 0,
            (_, Some('G')) => l.sel = last,
            (_, Some('v')) => l.show_status = !l.show_status,
            (KeyCode::Tab, _) => {
                l.chip = Filter::shown(l.tab, !self.machines.is_empty()).first().copied();
            }
            (KeyCode::Enter, _) => act = Some('s'),
            (
                _,
                Some(
                    c @ ('1' | '2' | '/' | 'i' | 'a' | 's' | 'S' | 'x' | 'd' | 'b' | 't' | 'c'
                    | 'o' | 'y' | 'P' | 'p'),
                ),
            ) => act = Some(c),
            _ => {}
        }
        let path = l.root().map(|r| r.root.path.clone());
        let repo = l.root().and_then(repo_of);
        self.over = Some(Over::Library(l));
        match act {
            Some('1') => self.library_tab(Tab::Search),
            Some('2') => self.library_tab(Tab::Notes),
            Some('/') => self.library_action("kb.search"),
            Some('i' | 'a') => self.ingest_pick(),
            Some('s') => self.sources_sync(false),
            Some('S') => self.sources_sync(true),
            Some('x' | 'd') => self.sources_remove(),
            Some('b') => self.open_backfill_form(),
            Some('t') => self.sessions_switch(),
            // On a repository of an account: clone it as a project of yours (§10.1a).
            Some('c') if repo.is_some() => self.clone_repo(repo.unwrap_or_default()),
            Some('c') => self.shells_switch(false),
            Some('o') => self.shells_switch(true),
            Some('P') => self.library_action("kb.place"),
            Some('p') => self.library_action("kb.confirm"),
            Some('y') => {
                if let Some(p) = path {
                    crate::osc52(&p);
                    self.toast("copied its path");
                }
            }
            _ => {}
        }
    }

    /// The Sources tab, asked for again while something is being read or removed (from the
    /// app's tick).
    pub(crate) fn sources_tick(&mut self) {
        let Some(l) = self.library_mut() else { return };
        if l.tab != Tab::Sources || !l.busy() || l.polled.elapsed() < POLL {
            return;
        }
        l.polled = Instant::now();
        self.library_news();
    }

    /// `KbProgress`: how far the pass over a root is, between two asks.
    pub(crate) fn sources_progress(&mut self, root: &str, done: u64, of: u64) {
        let Some(l) = self.library_mut() else { return };
        if l.tab != Tab::Sources || l.far().is_some() {
            return;
        }
        match l.sources.iter_mut().find(|r| r.root.id == root) {
            // The pass ended: what it holds now is asked for.
            Some(_) if done >= of => {
                l.polled = Instant::now();
                self.library_news();
            }
            Some(r) => {
                r.progress = Some((done, of));
                self.dirty = true;
            }
            // A root this list doesn't have yet (a project just added).
            None => self.library_news(),
        }
    }

    /// `s` and `S`: look at the selected root again, or at every one (and the notes).
    fn sources_sync(&mut self, all: bool) {
        let Some(l) = self.library() else { return };
        let machine = l.far();
        let roots = match (all, l.root()) {
            (true, _) => Vec::new(),
            (false, Some(r)) => vec![r.root.id.clone()],
            (false, None) => return self.toast("nothing is read yet: i reads a folder"),
        };
        self.request(Pending::KbSynced, Request::KbSync { roots, machine, confirm_removal: false });
    }

    /// `P`, `kb.place`: whose agents see the selected root (KB6.5). The pick offers each
    /// profile, every profile and the rules again; for a held root whose owner has other held
    /// roots, each profile for all of them too.
    pub(super) fn sources_place(&mut self) {
        let shown = self.library().is_some_and(|l| l.tab == Tab::Sources);
        // (From the palette with the Library shut, or on another tab: Sources, to pick one.)
        let Some(r) = self.library().filter(|_| shown).and_then(Library::root).cloned() else {
            if !shown {
                self.library_tab(Tab::Sources);
            }
            return self.toast("select what to place here, then P");
        };
        let Some(l) = self.library() else { return };
        if r.root.kind == RootKind::Account {
            return self.toast(format!(
                "{} holds nothing itself: place each of its repositories (under it)",
                r.root.name
            ));
        }
        if let Some(own) = &r.root.profile {
            let how = match r.root.kind {
                RootKind::Project => "pinned to",
                _ => "read for",
            };
            return self
                .toast(format!("{} is {how} profile {own}: that says whose it is", r.root.name));
        }
        let owner = r.root.options.facts.owner.clone();
        let group: Vec<String> = match (&owner, r.held()) {
            (Some(o), Some(_)) => l
                .sources
                .iter()
                .filter(|x| x.held().is_some() && x.root.options.facts.owner.as_ref() == Some(o))
                .map(|x| x.root.id.clone())
                .collect(),
            _ => Vec::new(),
        };
        let machine = l.far();
        let item = |label: String, detail: String, value: String| Item {
            label,
            detail,
            key: None,
            target: Target::Path(value.into()),
        };
        // The profiles of the machine the root is on: this one's, or a linked machine's by
        // their names there (`laptop2:work` is `work` on laptop2).
        let names: Vec<(String, String)> = self
            .profiles
            .iter()
            .filter(|p| p.machine == machine)
            .map(|p| {
                let name = match &machine {
                    Some(m) => p.name.strip_prefix(&format!("{m}:")).unwrap_or(&p.name).to_owned(),
                    None => p.name.clone(),
                };
                (name, p.label.clone())
            })
            .collect();
        let mut items: Vec<Item> = names
            .iter()
            .map(|(name, label)| item(name.clone(), label.clone(), name.clone()))
            .collect();
        items.push(item(PLACE_ALL.into(), "every profile's agents".into(), PLACE_ALL.into()));
        items.push(item(
            "auto".into(),
            "the profiles' rules (`match`): held while none, or several, take it".into(),
            "auto".into(),
        ));
        if group.len() > 1 {
            let o = owner.unwrap_or_default();
            for (name, label) in &names {
                items.push(item(
                    format!("{name} · all {} held of {o}", group.len()),
                    label.clone(),
                    format!("{GROUP}{name}"),
                ));
            }
            items.push(item(
                format!("{PLACE_ALL} · all {} held of {o}", group.len()),
                "every profile's agents".into(),
                format!("{GROUP}{PLACE_ALL}"),
            ));
        }
        let title = format!("Whose agents see {}? ({})", r.root.name, seen(&r));
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title, items),
            purpose: Purpose::KbPlace { root: r.root.id.clone(), group, machine },
        });
    }

    /// A profile was picked for a root (or `group:` and one for every held root of its owner).
    pub(crate) fn sources_placed_pick(
        &mut self,
        root: String,
        group: Vec<String>,
        machine: Option<String>,
        value: &str,
    ) {
        let (roots, profile) = match value.strip_prefix(GROUP) {
            Some(p) => (group, p.to_owned()),
            None => (vec![root], value.to_owned()),
        };
        for root in roots {
            let req = Request::KbPlace { root, profile: profile.clone(), machine: machine.clone() };
            self.request(Pending::KbPlaced, req);
        }
    }

    /// A root was placed: said, and the list asked for again.
    pub(crate) fn sources_placed(&mut self, r: &KbRootInfo) {
        self.toast(format!("{}: {}", r.root.name, seen(r)));
        self.library_news();
    }

    /// `p`: remove what a pass kept of the selected root for you to confirm (KB6.7).
    pub(super) fn sources_confirm(&mut self) {
        let shown = self.library().is_some_and(|l| l.tab == Tab::Sources);
        // (From the palette with the Library shut, or on another tab: Sources, to pick one.)
        let Some(l) = self.library().filter(|_| shown) else {
            self.library_tab(Tab::Sources);
            return self.toast("select what waits to be removed here, then p");
        };
        let Some(r) = l.root() else {
            return self.toast("select what waits to be removed here, then p");
        };
        if r.waiting() == 0 {
            return self.toast(format!("nothing of {} waits to be removed", r.root.name));
        }
        let (roots, machine) = (vec![r.root.id.clone()], l.far());
        self.request(Pending::KbSynced, Request::KbSync { roots, machine, confirm_removal: true });
    }

    /// `x`, `kb.remove`: stop reading the selected root. The daemon says what goes, and asks.
    pub(super) fn sources_remove(&mut self) {
        let shown = self.library().is_some_and(|l| l.tab == Tab::Sources);
        let Some(r) = self.library().and_then(Library::root).cloned() else {
            if !shown {
                self.library_tab(Tab::Sources);
            }
            return self.toast("select what to stop reading here, then x");
        };
        let machine = self.library().and_then(Library::far);
        let req = Request::KbRemove { root: r.root.id.clone(), confirmed: false, machine };
        let then = Pending::Confirm(Box::new(req.clone()), Box::new(Pending::KbRemoved));
        self.request(then, req);
    }

    /// A root is being removed: said as the command says it.
    pub(crate) fn sources_removed(&mut self, name: &str, items: u64, chunks: u64) {
        self.toast(format!(
            "{name} is no longer read: dropping {items} item{} ({}); your files aren't touched",
            if items == 1 { "" } else { "s" },
            pieces(chunks)
        ));
        self.library_news();
    }

    /// `t`: whether agent sessions are kept as they happen (`kb.sessions`).
    fn sessions_switch(&mut self) {
        let on = !self.config.kb.sessions;
        let said = if on {
            "agent sessions are kept from here on"
        } else {
            "agent sessions are no longer kept (what was kept stays)"
        };
        self.set_config("kb.sessions", if on { "true" } else { "false" }, said);
        self.library_news();
    }

    /// `c` and `o`: what is kept of your shells (`kb.shell`). `c` switches the commands
    /// (`off` ↔ `commands`; from `output` it is off too); `o` switches what they print
    /// (`commands` ↔ `output`), and never switches the commands on by itself.
    fn shells_switch(&mut self, output: bool) {
        let (to, said) = match (self.config.kb.shell.as_str(), output) {
            ("off", false) => (
                "commands",
                "shell commands are kept from here on: the lines you run, not what they print (a private shell keeps nothing)",
            ),
            (_, false) => (
                "off",
                "nothing more of your shells is kept (what was kept stays until you forget it)",
            ),
            ("off", true) => {
                return self.toast(
                    "shell commands are not kept: c keeps them, then o keeps what they print too",
                );
            }
            ("output", true) => (
                "commands",
                "what shell commands print is no longer kept (the commands still are; what was kept stays)",
            ),
            (_, true) => (
                "output",
                "what shell commands print is kept from here on: the first 2 KiB and the last 6 KiB of each, never a full-screen program's or a command's you typed into · o stops it",
            ),
        };
        self.set_config("kb.shell", to, said);
        self.library_news();
    }

    // ── reading a folder (`kb.ingest`) ──────────────────────────────────────────────────────

    /// `i`, `kb.ingest`: which folder. The path picker (here, the repositories found on this
    /// computer, or a path to type), then the form; a linked machine's paths are typed.
    pub(crate) fn ingest_pick(&mut self) {
        let far = self.library().and_then(Library::far);
        if far.is_some() || self.connect.remote.is_some() {
            return self.open_ingest_form(None);
        }
        self.request(Pending::KbPaths, Request::Discover { refresh: false });
    }

    /// The repositories found on this computer arrived: the picker.
    pub(crate) fn ingest_paths(&mut self, paths: Vec<std::path::PathBuf>) {
        let mut items = vec![
            Item {
                label: "+ a path…".into(),
                detail: "type where the folder or the file is".into(),
                key: None,
                target: Target::NewProjectPath,
            },
            Item {
                label: "+ a GitHub account…".into(),
                detail: "its repositories, each cloned and read (gh:OWNER)".into(),
                key: None,
                target: Target::GithubAccount,
            },
        ];
        if let Ok(here) = std::env::current_dir() {
            items.push(Item {
                label: "here".into(),
                detail: here.display().to_string(),
                key: None,
                target: Target::Path(here),
            });
        }
        // (A project is read by itself: only what isn't one yet is offered.)
        for p in paths.into_iter().filter(|p| !self.projects.iter().any(|x| x.root == *p)) {
            let label = p.file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or_default();
            items.push(Item {
                label,
                detail: p.display().to_string(),
                key: None,
                target: Target::Path(p),
            });
        }
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Read which folder into the knowledge base?", items),
            purpose: Purpose::KbIngest,
        });
    }

    /// The linked machines, as a form's pick: this computer first, the one the Sources tab
    /// lists chosen. `None`: no machine is linked, so there is nothing to pick.
    fn machine_field(&self, hint: &str) -> Option<Field> {
        if self.machines.is_empty() {
            return None;
        }
        let mut options = vec![(String::new(), "this computer".to_owned())];
        options.extend(self.machines.iter().map(|m| (m.name.clone(), m.name.clone())));
        let far = self.library().and_then(Library::far);
        let at = far.and_then(|m| options.iter().position(|o| o.0 == m)).unwrap_or(0);
        Some(Field::choice("machine", "On", options, at, hint))
    }

    /// The ingest form: everything `ptyro ingest PATH` takes, defaults shown.
    pub(crate) fn open_ingest_form(&mut self, path: Option<std::path::PathBuf>) {
        let kb = &self.config.kb;
        let mut projects = vec![(String::new(), "none".to_owned())];
        projects.extend(
            self.projects
                .iter()
                .filter(|p| p.machine.is_none())
                .map(|p| (p.slug.clone(), p.slug.clone())),
        );
        let profiles = self.profile_options(RULES);
        let mut fields = vec![
            Field::required(
                "path",
                "Folder or file",
                "~/notes",
                "What to read and keep reading: a whole path, or one under ~",
            )
            .with(path.map(|p| p.display().to_string()).unwrap_or_default()),
            Field::text("name", "Name", "(the folder's name)", "What the Sources tab calls it"),
            Field::choice("project", "Project", projects, 0, "The project it belongs to"),
            Field::choice(
                "profile",
                "Seen by",
                profiles,
                0,
                "Whose agents may find it with recall (you always find it). Left to the rules, one they don't place is held until you place it",
            ),
            Field::text(
                "include",
                "Only",
                "(every file)",
                "Only files that match: globs like docs/** or *.md, comma separated",
            ),
            Field::text(
                "exclude",
                "Not",
                "(none)",
                "Not the files that match: globs, comma separated",
            ),
            Field::yes_no(
                "comments",
                "Comments",
                kb.comments,
                "Read source files' comments (no: only their names)",
            ),
            Field::yes_no(
                "code",
                "Code",
                kb.code,
                "Read source code itself too, found by its words (it makes the knowledge base large)",
            ),
            Field::yes_no(
                "commits",
                "Commits",
                kb.commits,
                "Read the repository's commit messages",
            ),
            Field::yes_no("once", "Only now", false, "Read it now and never look at it again"),
        ];
        fields.extend(self.machine_field(
            "The computer whose folder it is: read there, into its knowledge base (a project or a profile goes by its name there)",
        ));
        let mut form = Form::new("Read a folder into the knowledge base", fields, Make::KbIngest);
        form.verb = "read it";
        self.overlay = Some(Overlay::Form(Box::new(form)));
    }

    /// The ingest form's ⏎: `KbIngest`, with what was filled in.
    pub(crate) fn ingest_submit(&mut self, form: &Form) {
        let machine = form.opt("machine");
        // (The settings shown are the daemon's, which a remote one has its own of too: the
        // config this TUI holds is the one it was started with, as the form's defaults are.)
        let kb = machine.is_none().then_some(&self.config.kb);
        let spec = spec_of(form, machine.is_none() && self.connect.remote.is_none(), kb);
        self.request(Pending::KbIngested(machine.clone()), Request::KbIngest { spec, machine });
    }

    /// A root was added (or was one already) and is being read: said as the command says
    /// it, and shown on the Sources tab.
    pub(crate) fn ingested(&mut self, machine: Option<String>, root: &KbRootInfo, plan: &KbPlan) {
        self.show_library(|l| {
            (l.typing, l.reader, l.show_status, l.chip) = (false, None, false, None);
            // (As `library_tab` leaves another tab: its rows are not this one's.)
            if l.tab != Tab::Sources {
                (l.rows, l.sel, l.preview) = (Rows::History(Vec::new()), 0, None);
            }
            (l.tab, l.of) = (Tab::Sources, None);
            if machine.is_some() {
                l.machine = machine;
            } else if l.machine.as_deref().is_some_and(|m| m != "here") {
                l.machine = None;
            }
        });
        self.toast(planned(&root.root.name, &root.root.path, plan));
        self.library_news();
    }

    // ── a GitHub account (`ingest gh:OWNER`, §25.6.6) ──────────────────────────────────────

    /// The account's form: everything `ptyro ingest gh:OWNER` takes.
    pub(crate) fn open_account_form(&mut self) {
        let kb = &self.config.kb;
        let profiles = self.profile_options(RULES);
        let mut fields = vec![
            Field::required(
                "owner",
                "GitHub account",
                "acme",
                "A user or an organization: its repositories are listed with gh, each cloned shallow and read",
            ),
            Field::text(
                "only",
                "Repositories",
                "(every one)",
                "Only these repositories: names, comma separated (with Not these: these, less those)",
            ),
            Field::text(
                "except",
                "Not these",
                "(none)",
                "All but these repositories: names, comma separated",
            ),
            Field::yes_no(
                "all",
                "Every repository",
                false,
                "Read again: start again from every repository (with Not these: all but those), forgetting the account's Repositories and Not these; off keeps what it had where these are empty",
            ),
            Field::choice(
                "profile",
                "Seen by",
                profiles,
                0,
                "Whose agents may find it, and whose gh login lists and clones it (you always find it). Left to the rules, each repository goes by its owner, and one they don't place is held until you place it",
            ),
            Field::text(
                "include",
                "Files",
                "(every file)",
                "Only files that match, in every repository: globs like docs/** or *.md, comma separated",
            ),
            Field::text(
                "exclude",
                "Not files",
                "(none)",
                "Not the files that match: globs, comma separated",
            ),
            Field::yes_no(
                "comments",
                "Comments",
                kb.comments,
                "Read source files' comments (no: only their names)",
            ),
            Field::yes_no(
                "code",
                "Code",
                kb.code,
                "Read source code itself too, found by its words (it makes the knowledge base large)",
            ),
            Field::yes_no(
                "commits",
                "Commits",
                kb.commits,
                "Read each repository's commit messages",
            ),
            Field::yes_no(
                "once",
                "Only now",
                false,
                "List and read it now, and never look at it again",
            ),
        ];
        fields.extend(
            self.machine_field(
                "The computer whose gh lists and clones it, into its knowledge base",
            ),
        );
        let mut form =
            Form::new("Read a GitHub account into the knowledge base", fields, Make::KbAccount);
        form.verb = "read it";
        self.overlay = Some(Overlay::Form(Box::new(form)));
    }

    /// The account form's ⏎. `Err`: what is wrong with a field.
    pub(crate) fn account_submit(&mut self, form: &Form) -> Result<(), (&'static str, String)> {
        let machine = form.opt("machine");
        let spec = account_spec(form, machine.is_none().then_some(&self.config.kb))?;
        self.request(Pending::KbIngested(machine.clone()), Request::KbIngest { spec, machine });
        Ok(())
    }

    // ── cloning a repository as a project (`project clone`, §10.1a) ──────────────────────────

    /// `c` on a repository, "+ clone a repository…": where it would go is asked first, so the
    /// form shows it.
    pub(crate) fn clone_repo(&mut self, repo: String) {
        let req = Request::ProjectClone {
            repo: repo.clone(),
            into: None,
            workspace: None,
            pin: None,
            no_pin: false,
            plan: true,
        };
        self.request(Pending::ClonePlan(repo), req);
    }

    /// The clone form: everything `ptyro project clone` takes, the folder and the pin the
    /// daemon would choose shown.
    pub(crate) fn open_clone_form(&mut self, repo: String, into: String, pin: Option<String>) {
        // The first choice is the pin the daemon would choose; "none" clones it unpinned.
        let mut profiles = self.profile_options("");
        profiles.remove(0);
        profiles.insert(
            0,
            (NO_PIN.to_owned(), "none (cloned as the default profile, unpinned)".to_owned()),
        );
        let at = pin.and_then(|p| profiles.iter().position(|o| o.0 == p)).unwrap_or(0);
        let fields = vec![
            Field::required(
                "repo",
                "Repository",
                "owner/repo",
                "owner/repo (cloned with gh, signed in as the profile) or any git URL",
            )
            .with(repo.clone()),
            Field::text(
                "into",
                "Into",
                &into,
                "The folder it goes in, in a folder of its own name",
            ),
            Field::choice(
                "workspace",
                "Workspace",
                self.workspace_options(),
                0,
                "The workspace the project joins",
            ),
            Field::choice(
                "pin",
                "Profile",
                profiles,
                at,
                "The profile it is pinned to: whose gh login and git identity clone it",
            ),
        ];
        let mut form = Form::new("Clone a repository as a project", fields, Make::ProjectClone);
        form.verb = "clone it";
        // Named already: the folder is what is left to look at.
        if !repo.is_empty() {
            form.sel = 1;
        }
        self.overlay = Some(Overlay::Form(Box::new(form)));
    }

    /// The clone form's ⏎. `Err`: what is wrong with a field.
    pub(crate) fn clone_submit(&mut self, form: &Form) -> Result<(), (&'static str, String)> {
        let repo = form.get("repo").trim().to_owned();
        if repo.is_empty() {
            return Err(("repo", "say which repository: owner/repo or its URL".into()));
        }
        self.toast(format!("cloning {repo}…"));
        self.request(Pending::ProjectAdded(None), clone_request(form));
        Ok(())
    }

    // ── the agents' own history (`kb.backfill`) ─────────────────────────────────────────────

    /// The backfill's form: everything `ptyro ingest --history` takes.
    pub(crate) fn open_backfill_form(&mut self) {
        let agents = vec![
            (String::new(), "every agent's".to_owned()),
            ("claude".to_owned(), "Claude Code's".to_owned()),
            ("codex".to_owned(), "Codex's".to_owned()),
            ("agy".to_owned(), "Antigravity's".to_owned()),
        ];
        let mut profiles = vec![(String::new(), "every profile's folders".to_owned())];
        profiles.extend(
            self.profiles
                .iter()
                .filter(|p| p.machine.is_none())
                .map(|p| (p.name.clone(), format!("{} [{}]", p.name, p.label))),
        );
        let mut fields = vec![
            Field::choice("agent", "Whose", agents, 0, "Which agent's own folders to read"),
            Field::choice("profile", "Profile", profiles, 0, "Only this profile's folders"),
            Field::text(
                "since",
                "Since",
                "(everything not too old to keep)",
                "Only conversations written to since then: 30d, 12h, 2w",
            ),
            Field::yes_no("dry", "Only count", false, "Say how many there are, and read nothing"),
        ];
        fields.extend(self.machine_field("The computer whose agents' folders are read"));
        let mut form =
            Form::new("Read what your agents kept before ptyro did", fields, Make::KbBackfill);
        form.verb = "count them";
        self.overlay = Some(Overlay::Form(Box::new(form)));
    }

    /// The backfill form's ⏎: counted first (nothing is read before you saw how many).
    /// `Err`: what is wrong with a field.
    pub(crate) fn backfill_submit(&mut self, form: &Form) -> Result<(), (&'static str, String)> {
        let since_ms = match form.opt("since") {
            Some(age) => {
                let d = ptyro_core::config::parse_duration(&age)
                    .map_err(|e| ("since", format!("{age}: {e} (like 30d, 12h, 2w)")))?;
                Some(now_ms().saturating_sub(d.as_millis() as u64))
            }
            None => None,
        };
        let req = |dry_run| Request::KbHistory {
            agent: form.opt("agent"),
            profile: form.opt("profile"),
            since_ms,
            dry_run,
            machine: form.opt("machine"),
        };
        let read = form.get("dry").is_empty().then(|| Box::new(req(false)));
        self.request(Pending::KbCounted(read), req(true));
        Ok(())
    }

    /// The count arrived. With something to read and not only counting: the question, then
    /// the read (`read`); else the count is all there is to say.
    pub(crate) fn backfill_counted(
        &mut self,
        read: Option<Box<Request>>,
        plan: &ptyro_core::kb::KbHistoryPlan,
    ) {
        let text = plan.text();
        let first = text.lines().next().unwrap_or_default().to_owned();
        match read {
            Some(req) if plan.new > 0 => {
                let said = format!(
                    "reading {} conversation{} behind everything else: the Library's history lists them",
                    plan.new,
                    if plan.new == 1 { "" } else { "s" }
                );
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{}\nRead them? [y/N]", text.trim_end()),
                    action: Confirmed::Again(req, Box::new(Pending::KbBackfilled(said))),
                });
            }
            _ => self.toast(first),
        }
    }
}
