//! The TUI's state and behaviour (SPEC §11, M2): sessions, panes, focus and modes, and what every
//! key, click, frame and event does to them. Drawing lives in `ui.rs`.

mod actions;
mod geometry;
mod server;
mod sessions;
mod wizard;
mod workspaces;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ptyro_client::{Client, ConnectOptions};
use ptyro_core::cache::ScreenCache;
use ptyro_core::config::Config;
use ptyro_core::input::{InputEvent, KeyCode, KeyEvent, Mods};
use ptyro_core::model::{
    MAIN_WORKSPACE, ProfileInfo, ProjectInfo, RemoveOpts, ScriptsInfo, WorkspaceInfo, WorktreeInfo,
    WorktreeSpec, WorktreeState,
};
use ptyro_core::paths::Paths;
use ptyro_core::scope::{Scope, Tab};
use ptyro_core::screen::{ScrollbackDoc, ScrollbackView};
use ptyro_core::session::{ProcessState, SessionInfo, SessionKind, Show, SpawnSpec};
use ptyro_core::status::{AgentStatus, AttentionKind, Usage};
use ptyro_core::{Error, ErrorCode, SessionId, TermSize};
use ptyro_protocol::{ClientMsg, DomainEvent, Reply, Request, ServerMsg};
use ratatui::layout::Rect;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::copy::{CopyMode, Outcome as CopyOutcome, Pos, SelMode};
use crate::keymap::{self, Command, Keymap, Table};
use crate::layout::{Dir, Layout, PaneId, Toward};
use crate::palette::{Item, Palette, Picked, Target};
use crate::quick::Drawer;
use crate::theme::{Depth, Theme};
use crate::tree::{self, Row};
use crate::{AttachEnd, Options};

/// Saved per view (SPEC §11, M2.10): the layout and what each pane shows.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedView {
    pub v: u32,
    pub layout: Layout,
    pub panes: HashMap<PaneId, Option<String>>,
    pub focus: PaneId,
    pub zoom: bool,
    pub sidebar: bool,
    pub sidebar_width: u16,
    /// Which sessions the sidebar lists.
    #[serde(default)]
    pub show: Show,
    /// The tab over the sidebar (SPEC §11.2k); `None` is `all`. One that is gone by the time
    /// it is loaded is `all`.
    #[serde(default)]
    pub scope: Option<ptyro_core::scope::Scope>,
    /// The quick terminal's drawer (UX1.25), and its share of its host's height.
    #[serde(default)]
    pub drawer: Option<Drawer>,
    #[serde(default = "drawer_share")]
    pub drawer_share: f32,
    /// The split layout a full-sized panel replaced (UX3.1).
    #[serde(default)]
    pub kept: Option<crate::screens::Screen>,
}

/// What a tab is called on the strip: `all`, or its label (`laptop2`, `[work]`).
pub(crate) fn scope_label(tabs: &[Tab], scope: Option<&Scope>) -> String {
    match scope {
        None => "all".into(),
        Some(s) => tabs
            .iter()
            .find(|t| t.scope == *s)
            .map_or_else(|| s.profile_name().to_owned(), |t| t.label.clone()),
    }
}

fn drawer_share() -> f32 {
    crate::quick::DRAWER_SHARE
}

/// What the tab keys say while there is no strip (SPEC §11.2k).
/// How a terminal pastes its clipboard, for messages.
const PASTE_KEYS: &str = "Ctrl-Shift-V, Cmd-V on a Mac";
const NO_TABS: &str = "no tabs: every session here is one machine's and one profile's";

/// How long after the wheel moved a tab its next turn waits.
const TAB_WHEEL_GAP: Duration = Duration::from_millis(150);

/// Where the TUI remembers which workspace it showed last.
pub const LAST_WORKSPACE: &str = "_tui";

/// The one layout for every workspace (MM1.B: they are all on screen at once). Before, each
/// workspace had its own, under its name: the last one's is taken over once.
pub const ALL_VIEW: &str = "_all";

/// The widest the sidebar gets (the settings schema's range ends here too).
const SIDEBAR_MAX: u16 = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Pane,
    Sidebar,
}

pub enum Overlay {
    Help {
        filter: String,
        scroll: usize,
    },
    /// A session's last screen and what it wants, with an inline reply (SPEC §11.3 `p`).
    Peek {
        session: SessionId,
        screen: String,
        reply: String,
    },
    /// `status --explain` for a session.
    Explain {
        session: SessionId,
        lines: Vec<ptyro_protocol::ExplainLine>,
        scroll: usize,
    },
    Picker {
        palette: Palette,
        purpose: Purpose,
    },
    Prompt {
        title: String,
        text: String,
        kind: PromptKind,
    },
    Confirm {
        text: String,
        action: Confirmed,
    },
    /// `n` (UX1.9): "what should it do?", one box. ⏎ starts the default agent on it in a new
    /// worktree named after it; Tab edits the name; `C-o` opens the full wizard.
    Task {
        text: String,
        /// The name typed over the suggestion; `None` follows the prompt.
        name: Option<String>,
        /// Typing goes to the name, not the prompt.
        naming: bool,
        wizard: Wizard,
    },
    /// Lifecycle scripts shown in full before trusting them (SPEC §10.5).
    Trust {
        scripts: ScriptsInfo,
        then: AfterTrust,
        scroll: usize,
    },
    /// Every configuration option, edited in place (CFG1.1).
    Settings(Box<crate::settings::Panel>),
    /// Something being made, every option of it on one screen (SPEC §11.5a).
    Form(Box<crate::form::Form>),
    /// About (UX2.1): `ptyro about --json` (`None` while it runs), the picked row of
    /// `about::picks`, and how far it is scrolled.
    About {
        doc: Option<serde_json::Value>,
        sel: usize,
        scroll: usize,
    },
}

/// Where a new session or worktree goes, gathered by the wizard (SPEC §11.5, M3.13).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Wizard {
    pub project: Option<String>,
    pub worktree: Option<String>,
    pub split: Option<Dir>,
    /// The agent picked in step one (`None`: a shell; `Some("")`: ask for a command).
    pub agent: Option<String>,
    /// For `N`: the new worktree's name.
    pub name: Option<String>,
    /// The first prompt, from the task box (UX1.9); also the title and, slugged, the name.
    pub prompt: Option<String>,
    /// Type the prompt into the agent's input box without sending it (`ui.first_prompt`, the
    /// form's Prompt field).
    pub draft: bool,
    /// Where the work comes from (UX1.10): a PR, an issue, or an existing branch.
    pub pr: Option<u32>,
    pub issue: Option<String>,
    pub branch: Option<String>,
    /// The rest of `ptyro new`'s options, from the form (SPEC §11.5a): the profile (`None`
    /// resolves), a new worktree's base, whether it skips setup or fetching, a command line for
    /// `@command`, and a title apart from the prompt.
    pub profile: Option<String>,
    pub base: Option<String>,
    pub no_setup: bool,
    pub no_fetch: bool,
    pub command: Option<String>,
    pub title: Option<String>,
    /// Private (SPEC §25.7a), as the form says it; `None` (quick new): as `kb.private` says.
    pub private: Option<bool>,
}

/// A PR or an issue named in text (UX1.10): a GitHub URL, or `pr 12` / `issue 12`.
pub fn work_source(text: &str) -> Option<(Option<u32>, Option<String>)> {
    let t = text.trim();
    let number_after = |key: &str| {
        t.split(key).nth(1).and_then(|r| {
            r.trim_start_matches('#')
                .split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse::<u32>()
                .ok()
        })
    };
    if t.contains("github.com/") && t.contains("/pull/") {
        return number_after("/pull/").map(|n| (Some(n), None));
    }
    if t.contains("github.com/") && t.contains("/issues/") {
        return number_after("/issues/")
            .map(|_| (None, Some(t.split_whitespace().next().unwrap_or(t).to_owned())));
    }
    let lower = t.to_lowercase();
    let rest = |p: &str| {
        lower.strip_prefix(p).and_then(|r| r.trim().trim_start_matches('#').parse::<u32>().ok())
    };
    if let Some(n) = rest("pr ").or_else(|| rest("pr#")) {
        return Some((Some(n), None));
    }
    if let Some(n) = rest("issue ").or_else(|| rest("issue#")) {
        return Some((None, Some(n.to_string())));
    }
    None
}

#[derive(Debug, Clone)]
pub enum Purpose {
    Palette,
    /// What goes in a new split (`v`, `s`): a clone (⏎), a new shell, or a session.
    Split(Dir),
    /// Show the pick in the focused pane.
    Show,
    /// Where a new workspace goes: this machine or another (MM1.B).
    NewWorkspaceOn,
    /// A machine's hidden workspace to show again (`machine:workspace`).
    MachineUnhide,
    /// A machine to act on (MM1.B): retry, hide its workspace, remove it.
    MachinePick(&'static str),
    /// Wizard step one: what to run.
    Agent(Wizard),
    /// Wizard step two: where.
    Target(Wizard),
    Workspace,
    Editor(String),
    Script(String),
    /// Add a project, then carry on (UX1.6).
    AddProject(Option<AfterAdd>),
    /// A row's actions (UX1.15): run with that row selected in the sidebar.
    RowMenu(Row),
    /// What to watch a SHELLS shell for (SPEC §23.9).
    ShellWatch(SessionId),
    /// Home (UX1.19): what to do next.
    Home,
    /// What the doctor found, to fix (UX1.20).
    Health,
    /// A word of a `ptyro …` command being put together (UX1.21).
    CliPick(Box<crate::cli_actions::CliJob>),
    /// One of the Library's filters (SPEC §25.10).
    Library(crate::library::Filter),
    /// The folder to read into the knowledge base (`kb.ingest`): then its form.
    KbIngest,
    /// The profile to pin this project to.
    Pin(String),
    /// Whose agents see a root of the knowledge base (KB6.5): it, and every held root of its
    /// owner (for a pick that places them all), on a linked machine or here.
    KbPlace {
        root: String,
        group: Vec<String>,
        machine: Option<String>,
    },
    /// This workspace's profile, or how it notifies.
    WorkspaceProfile,
    WorkspaceNotify,
    /// A stale worktree to clean up: ⏎ removes it, `C-k` keeps it from clean-up.
    Gc,
    /// The existing branch a new worktree checks out (UX1.10).
    Branch(Wizard),
}

/// What asked for a project when there was none (UX1.6): done once the project is added.
#[derive(Debug, Clone)]
pub enum AfterAdd {
    /// Re-run this action, in the new project's main checkout.
    Run(&'static str),
    /// The wizard's second step, in the new project.
    Targets(Box<Wizard>),
}

#[derive(Debug, Clone)]
pub enum PromptKind {
    /// A command line; empty runs your shell.
    Command(Wizard),
    Rename(SessionId),
    /// One prompt for these sessions (`b`).
    Broadcast(Vec<SessionId>),
    /// A session's title (UX1.24): free text; empty clears it.
    Retitle(SessionId),
    /// A worktree's title (by id).
    RetitleWorktree(String),
    /// A PR or issue to start a worktree from (UX1.10).
    WorkSource(Wizard),
    /// A word for a `ptyro …` command being put together (UX1.21); `true`: `k=v` variables.
    CliAsk(Box<crate::cli_actions::CliJob>),
    /// A workspace's new name.
    RenameWorkspace(String),
    /// A worktree's new name (by id).
    RenameWorktree(String),
    /// A project's new slug (by id).
    RenameProject(String),
    /// A SHELLS shell's new number (SPEC §23.3).
    ShellMove(SessionId),
    /// The window a SHELLS shell joins as a pane (SPEC §23.17).
    ShellJoin(SessionId),
    /// The pattern a SHELLS shell is watched for (SPEC §23.9).
    ShellMatch(SessionId),
    /// An address to open in the Library (`kb.show`), or to forget (`kb.forget`).
    KbShow,
    KbForget,
    /// Find in the Library's reader.
    KbFind,
}

/// A key that starts a new line in a text box instead of sending it (UX1.26): Shift+Enter
/// (with the kitty keyboard protocol), Alt+Enter, or Ctrl+J (every terminal).
pub(crate) fn is_newline_key(key: &KeyEvent) -> bool {
    match key.code {
        KeyCode::Enter => key.mods.has(Mods::SHIFT | Mods::ALT | Mods::META),
        KeyCode::Char { c: 'j' } => key.mods.has(Mods::CTRL),
        _ => false,
    }
}

/// A name as its own machine knows it: `laptop2:work` → `work` for a thing mirrored from
/// `laptop2` (MM1.B). A rename types and checks this, and the daemon renames it there.
pub(crate) fn bare<'a>(machine: Option<&str>, name: &'a str) -> &'a str {
    machine.and_then(|m| name.strip_prefix(m)?.strip_prefix(':')).unwrap_or(name)
}

/// `bare`'s inverse: `work` on `laptop2` is `laptop2:work` here.
fn on_machine(machine: Option<&str>, name: &str) -> String {
    machine.map_or_else(|| name.to_owned(), |m| format!("{m}:{name}"))
}

impl PromptKind {
    /// Free text that may run over several lines (UX1.26): a prompt for agents. Names, titles and
    /// command lines stay on one line.
    pub fn multiline(&self) -> bool {
        matches!(self, Self::Broadcast(_))
    }

    /// The text is a name (`[a-z0-9._-]`): bad characters are marked and Tab tidies it.
    pub fn is_name(&self) -> bool {
        matches!(
            self,
            Self::Rename(_)
                | Self::RenameWorkspace(_)
                | Self::RenameWorktree(_)
                | Self::RenameProject(_)
        )
    }

    /// Whether a name here may hold `c`: a project's slug is the narrower `[a-z0-9-]`.
    pub fn allowed(&self, c: char) -> bool {
        match self {
            Self::RenameProject(_) => ptyro_core::names::slug_allowed(c),
            _ => ptyro_core::names::allowed(c),
        }
    }

    /// The name Tab makes of `text`, when that fixes it.
    pub fn tidy(&self, text: &str) -> Option<String> {
        match self {
            Self::RenameProject(_) => ptyro_core::names::slug_tidy(text),
            _ => ptyro_core::names::tidy(text),
        }
    }

    /// What a name field says under itself.
    pub fn hint(&self) -> &'static str {
        match self {
            Self::RenameProject(_) => ptyro_core::names::SLUG_HINT,
            _ => ptyro_core::names::TYPED_HINT,
        }
    }

    /// `text` as this prompt keeps it: a name or branch swaps what it can't hold for `-`.
    pub fn fit(&self, text: &str) -> String {
        match self {
            Self::RenameProject(_) => ptyro_core::names::slug_typed(text),
            _ if self.is_name() => ptyro_core::names::typed(text),
            _ => text.to_owned(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Confirmed {
    Stop(SessionId),
    /// SIGKILL, now.
    Kill(SessionId),
    /// Stop it, then forget it (`rm --stop`).
    StopRemove(SessionId),
    /// Forget an ended session (`rm`); a dormant one was asked about first.
    Remove(SessionId),
    /// Resend with the guard / pin override acknowledged.
    Spawn(Box<SpawnSpec>, Option<Dir>),
    Worktree(Box<WorktreeSpec>, Option<Dir>),
    RemoveWorktree {
        id: String,
        force: bool,
    },
    /// "Pinned to X — keep it?" after adding a project; `n` unpins.
    KeepPin(String),
    /// Add a line to a file: a health fix (UX1.20).
    Append(std::path::PathBuf, String),
    /// Send this request, then show this.
    Send(Box<Request>, String),
    /// Forget this project (running sessions in it refuse, with a way through).
    Forget(String),
    /// Quit ptyro: stop every session and the daemon (`daemon stop --force`).
    Quit,
    /// Restart the daemon, stopping what runs (`daemon restart --force`).
    RestartDaemon,
    /// Switch meaning search on (SPEC §22.10, §25.13): `kb.meaning = true` in the config.
    MeaningOn,
    /// Send this request again, agreed to (`confirmed`), its reply going to this.
    Again(Box<Request>, Box<Pending>),
}

#[derive(Debug, Clone)]
pub enum AfterTrust {
    /// Create this worktree (asked before creating it, so its agent starts after setup).
    Create(Box<WorktreeSpec>, Option<Dir>),
    /// Run setup in the new worktree now.
    Setup(String),
    /// Run this script in this worktree.
    Run(String, Option<String>),
    Nothing,
}

/// What a background request was for, so its reply can be applied.
#[derive(Debug, Clone)]
pub enum Pending {
    Spawned {
        split: Option<Dir>,
        spec: Box<SpawnSpec>,
        /// A tool whose screen goes back to what it replaced when it exits (UX3.1).
        back: bool,
    },
    WorktreeCreated {
        split: Option<Dir>,
        spec: Box<WorktreeSpec>,
    },
    /// Copy mode for this pane, while it still shows this session.
    Scrollback {
        pane: PaneId,
        session: SessionId,
        then: CopyStart,
    },
    Done(String),
    /// The daemon's editors, for "open in" from a client on another computer (WIN3): its
    /// worktree paths are its own, so the daemon opens them (the worktree's id).
    RemoteEditors(String),
    /// A worktree opened by the daemon in this editor: a session to show, or what it said.
    EditorOpened(String),
    /// A workspace was renamed: the TUI follows it once the daemon has agreed.
    WorkspaceRenamed(String),
    /// The settings panel pinned this project (its id) or unpinned it: the panel's row follows.
    PanelPin(String),
    /// A workspace was made: switch to it once the daemon has agreed.
    WorkspaceMade(String),
    /// A quick terminal to show in the drawer (UX1.25).
    Quick(ptyro_core::config::ShellStyle),
    List,
    Registry,
    Saved,
    /// A request the daemon may ask the person to agree to first (`NeedsConfirmation`: what a
    /// forgetting would delete, SPEC §25.11); its reply is the inner one's.
    Confirm(Box<Request>, Box<Pending>),
    /// The Library's (SPEC §25.10): its list (the ask's number), the selected row's text (its
    /// address), an item for the reader (at this piece), the item whose session `r` goes to,
    /// how the knowledge base stands, and what a forgetting deleted.
    KbRows(u64),
    KbPreview(String),
    KbReader(Option<u32>),
    /// The reader's item again, after news of a change.
    KbReaderAgain,
    KbResume,
    KbStatus,
    KbForgotten,
    /// `kb.sync`: the notes folder was read again.
    KbSynced,
    /// The next page of the Library's history (the ask's number).
    KbOlder(u64),
    /// The Sources tab's (SPEC §25.10): the repositories found, for the ingest form's path
    /// picker; a root added (on this machine); a root being removed; the agents' history
    /// counted (and the request that reads it, unless it was only to count); it being read
    /// (what to say).
    KbPaths,
    KbIngested(Option<String>),
    /// Where a clone of this repository would go: then its form (§10.1a).
    ClonePlan(String),
    KbRemoved,
    /// A root was placed (KB6.5).
    KbPlaced,
    KbCounted(Option<Box<Request>>),
    KbBackfilled(String),
    /// What quick-new would start in the context's worktree (UX3.2), for its label.
    Again(Option<String>),
    /// The daemon's agents out of date (BOOT5); `note`: the start-up note's too.
    Updates {
        note: bool,
    },
    /// Wizard title: the profile a spawn would get and why.
    Resolved,
    /// Show the trust dialog for these scripts, then do `then`.
    TrustDialog(AfterTrust),
    Trusted(AfterTrust),
    Removed(String),
    /// A project forgotten (`ProjectRemove`): running sessions in it are offered a way out.
    Forget(String),
    ProjectAdded(Option<AfterAdd>),
    /// A project moved to where its repository is now (SPEC §10.1): its slug.
    Moved(String),
    Discovered(Option<AfterAdd>),
    Scripts(String),
    /// Check the project's scripts are trusted before creating a worktree.
    PreCreate(Box<WorktreeSpec>, Option<Dir>),
    Peek(SessionId),
    Explain(SessionId),
    /// `app.quit`: the daemon is stopping.
    Quit,
    /// Older history for copy mode, from the recording (M8.2).
    DeepScrollback(PaneId, SessionId),
    /// The context worktree's scripts, for an open palette (UX1.18).
    PaletteScripts(String),
    /// Stale worktrees, for the clean-up picker.
    Gc,
    /// A worktree kept from clean-up: said, and the health badge looks again.
    GcKept,
    /// The project's branches, for the wizard (UX1.10).
    Branches(Box<Wizard>),
    /// The repositories for the first run, and for home (UX1.19).
    FirstRunRepos,
    Home,
    /// Home's view (`home.rs`).
    HomeView,
    /// The view a bare `ptyro` asks for as it starts: home opens on it if it has a row.
    HomeStart,
    /// On-demand Activity X-Ray for the selected Mission Card (`home.rs`).
    HomeActivity(String, ptyro_core::home::ActivityFilter),
    /// Return-from-away Executive Standup (`home.rs`, Wave 2).
    HomeStandup,
    /// Read-only "Ask Your Fleet" Q&A (`home.rs`, Wave 2).
    FleetAsk,
    /// Cross-Vendor Second Opinion for a mission session (`home.rs`, Wave 2).
    SecondOpinion(String),
}

#[derive(Debug, Clone, Copy)]
pub enum CopyStart {
    Keys {
        page_up: bool,
    },
    /// Mouse wheel up by this many lines.
    Wheel(usize),
    /// Mouse drag selecting from this screen position.
    Drag {
        x: u16,
        y: u16,
    },
}

pub enum AppMsg {
    Reply(Pending, Result<Reply, Error>),
    /// A refusal with a way through, and the request that takes it (SPEC §6.6).
    Refused(Pending, Error, Box<Request>),
    /// A workspace's saved view, after switching to it.
    View(String, Result<Reply, Error>),
    /// What `ptyro doctor` found (UX1.20).
    Health(Vec<crate::health::Check>),
    /// What `ptyro about --json` said (UX2.1); `None` if it could not run.
    About(Option<serde_json::Value>),
    /// What this TUI's binary on disk answers to `--version`, after reaching a daemon of
    /// another version (`daemon`): an update may have replaced it (SPEC §24.8).
    Binary {
        on_disk: Option<String>,
        daemon: String,
    },
    /// What the setup checklist found (BOOT2); `None` if looking failed.
    SetupFound(Option<Box<SetupLook>>),
}

/// What [`crate::setup_list::look`] found.
pub type SetupLook = ptyro_agents::setup::Survey;

/// One pane's live state.
#[derive(Default)]
pub struct PaneState {
    pub session: Option<SessionId>,
    pub copy: Option<CopyMode>,
    /// Waiting for a scrollback snapshot.
    pub loading: bool,
    pub last: Option<SessionId>,
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub until: Instant,
    /// What `toast.act` (`C-q u`) does about it: undo it, or fix it (UX1.5, UX1.17).
    pub offer: Option<Offer>,
}

/// A message's one follow-up, run by `toast.act` while the message shows.
#[derive(Debug, Clone)]
pub struct Offer {
    /// What it does, for the message: "undo", "new one".
    pub label: String,
    pub then: Then,
}

#[derive(Debug, Clone)]
pub enum Then {
    /// Run a TUI action.
    Run(Command),
    /// Send this request; toast the text once it's done.
    Send(Box<Request>, String),
    /// Open this file in `$EDITOR`, in a split.
    Edit(std::path::PathBuf),
    /// Set a config key, as the settings panel would; toast `done`.
    Set { key: String, value: String, done: String },
}

/// An offer to run a TUI action.
pub(crate) fn run_offer(label: &str, action: &'static str) -> Offer {
    Offer { label: label.into(), then: Then::Run(Command { action, arg: None }) }
}

/// The move ptyro found for a project whose main checkout is gone (SPEC §10.1).
pub(crate) fn move_offer(id: &str, slug: &str, to: &std::path::Path) -> Offer {
    Offer {
        label: "move it there".into(),
        then: Then::Send(
            Box::new(Request::ProjectMove { addr: id.to_owned(), path: to.to_path_buf() }),
            format!("moved {slug} to {}", to.display()),
        ),
    }
}

/// An offer to run a session action on that session, whatever is selected when it's taken.
pub(crate) fn session_offer(label: &str, action: &'static str, id: SessionId) -> Offer {
    Offer { label: label.into(), then: Then::Run(Command { action, arg: Some(id.full()) }) }
}

/// The CLI commands error messages suggest, and the TUI action that does each (UX1.17): a
/// message that names one offers that action instead of leaving you to type it. Longest first.
const SUGGESTED: &[(&str, &str, &str)] = &[
    ("`ptyro project trust", "project.trust", "review and trust them"),
    ("`ptyro project add", "project.add", "add a project"),
    ("`ptyro status --explain", "session.explain", "see why"),
    ("`ptyro new --agent", "session.new", "start one"),
    ("`ptyro new", "session.new", "start one"),
    ("`ptyro events", "session.events", "see its events"),
    ("`ptyro config edit", "config.edit", "edit the config"),
];

/// What a message suggests doing, as a TUI action (see [`SUGGESTED`]). A missing agent or tool
/// (`` `ptyro install codex` installs it ``, `` `ptyro setup` installs one ``) opens the setup
/// checklist with it ticked (BOOT9).
pub fn offer_for(message: &str) -> Option<Offer> {
    if let Some(names) = ptyro_agents::locate::setup_offer(message) {
        let arg = Some(names.join(" ")).filter(|a| !a.is_empty());
        let label = if names.is_empty() { "set up agents" } else { "set it up" };
        return Some(Offer {
            label: format!("{label} (the checklist)"),
            then: Then::Run(Command { action: "app.setup", arg }),
        });
    }
    SUGGESTED
        .iter()
        .find(|(cli, _, _)| message.contains(cli))
        .map(|(_, action, label)| run_offer(label, action))
}

enum Drag {
    Divider(crate::layout::Divider),
    /// The sidebar's right edge (UX1.7).
    Sidebar,
    Select {
        pane: PaneId,
        started: bool,
    },
}

pub struct App {
    pub opts: Options,
    pub connect: ConnectOptions,
    pub paths: Paths,
    pub client: Option<Arc<Client>>,
    pub pushes: Option<mpsc::UnboundedReceiver<ServerMsg>>,
    pub tx: mpsc::UnboundedSender<AppMsg>,
    pub rx: mpsc::UnboundedReceiver<AppMsg>,
    pub config: Config,
    pub keymap: Keymap,
    pub theme: Theme,
    pub theme_name: String,
    pub depth: Depth,
    pub kitty: bool,
    pub sessions: Vec<SessionInfo>,
    pub projects: Vec<ProjectInfo>,
    pub worktrees: Vec<WorktreeInfo>,
    pub workspaces: Vec<WorkspaceInfo>,
    pub profiles: Vec<ProfileInfo>,
    /// A profile being made in a split: what happens once it shows up (SPEC §11.5a).
    pub(crate) after_profile: Option<crate::form::AfterProfile>,
    /// Other machines whose workspaces this daemon mirrors (MM1.B), and how their links stand.
    pub machines: Vec<ptyro_core::model::MachineInfo>,
    /// The workspace on screen (SPEC §2.1).
    pub workspace: String,
    /// Collapsed project and worktree ids in the sidebar.
    pub collapsed: HashSet<String>,
    /// What was folded before `sidebar.fold_all` folded everything: the next one puts it back.
    pub folded_before: Option<HashSet<String>>,
    /// Sessions marked with Space in the sidebar, for `b` (broadcast).
    pub marked: Vec<SessionId>,
    /// The Library or Home, over the panes.
    pub over: Option<crate::over::Over>,
    /// What a session took the place of, as it was: `session.last` brings it back.
    pub over_aside: Option<crate::over::Over>,
    /// Show the agent that starts in this worktree as soon as it does (after setup).
    pub follow: Option<(String, PaneId)>,
    /// The wizard's profile line ("work — pinned by project").
    pub resolved: Option<String>,
    /// Usage per (profile, agent) (M4.17).
    pub usage: HashMap<(String, String), Usage>,
    /// The short name of the machine the daemon runs on (a remote daemon's, not ours).
    pub machine: Option<String>,
    /// Its computer's load average (`[ui] load`), as the daemon last said.
    pub host_load: Option<ptyro_protocol::HostLoad>,
    /// Whether our outer terminal window has focus (a watched session raises no attention).
    pub terminal_focused: bool,
    pub caches: HashMap<SessionId, ScreenCache>,
    subscribed: HashSet<SessionId>,
    pub(crate) sizes: HashMap<SessionId, TermSize>,
    pub layout: Layout,
    pub panes: HashMap<PaneId, PaneState>,
    pub focused: PaneId,
    pub zoom: bool,
    pub focus: Focus,
    pub sidebar: bool,
    pub sidebar_width: u16,
    /// The sidebar fills the screen with every row open: everything at once (UX1.2).
    pub sidebar_zoom: bool,
    /// Which sessions the sidebar lists: all, the running ones, or the active ones.
    pub show: Show,
    /// The tab picked over the sidebar: one machine and one profile, `None` for `all` (SPEC
    /// §11.2k). Kept (and saved) while it isn't a tab, a linked machine's mirror still empty
    /// after a restart: [`App::scope_shown`] is the one in effect, `all` meanwhile.
    pub scope: Option<ptyro_core::scope::Scope>,
    /// The tabs worked out once for the frame being drawn (`ui::draw`), so the strip, the tree
    /// and the hint don't each work them out again.
    pub(crate) tabs_frame: std::cell::RefCell<Option<Vec<Tab>>>,
    /// When the wheel over the strip last moved a tab: a trackpad's flick sends many at once.
    tab_wheel_at: Option<Instant>,
    /// `opts.workspace` has moved the tab once (at attach); a reload later leaves the tab alone.
    opened_on_workspace: bool,
    /// The quick terminal's drawer, when open, and the share of its host it takes (UX1.25).
    pub drawer: Option<Drawer>,
    pub drawer_share: f32,
    /// The split layout a full-sized panel replaced, kept whole for `` ` `` (UX3.1).
    pub kept: Option<Box<crate::screens::Screen>>,
    /// A session whose row is to be selected once the tree can place it (UX3.3), since when,
    /// and whether it may still switch tab (a tab picked meanwhile is yours, SPEC §11.2k).
    pub(crate) revealing: Option<(SessionId, Instant, bool)>,
    /// Tools (an editor) whose screen goes back to what it replaced when they exit (UX3.1).
    pub(crate) tool_back: HashSet<SessionId>,
    /// What quick new (`session.again`) starts, and in which worktree (UX3.7); `None`: not
    /// known yet (the default agent).
    pub again: Option<(Option<String>, ptyro_core::session::LastLaunch)>,
    /// The worktree quick new's label was last asked about.
    pub(crate) again_for: Option<Option<String>>,
    /// The selected sidebar row, and its index when last set (the fallback once it's gone).
    sidebar_row: Option<Row>,
    sidebar_sel: usize,
    pub prefix: bool,
    /// When the prefix was pressed (the which-key menu follows, UX1.14).
    pub prefix_at: Option<Instant>,
    /// The prefix key last pressed, for `prefix.send` (`C-Space q` sends `C-Space`).
    prefix_key: Option<KeyEvent>,
    pub overlay: Option<Overlay>,
    pub toast: Option<Toast>,
    pub buffer: Option<String>,
    /// Whether a copy reaches the real terminal's clipboard (asked at startup), so a copy's
    /// message says where it went.
    pub clipboard: crate::outer::Clipboard,
    /// When you last copied into `buffer`, and the last program copy (OSC 52) that went to the
    /// clipboard instead: which session, and when. `]` says when the clipboard has newer.
    yanked_at: Option<Instant>,
    program_copy: Option<(String, Instant)>,
    pub controller: HashMap<SessionId, bool>,
    pub area: Rect,
    pub dirty: bool,
    pub quit: Option<AttachEnd>,
    /// `app.quit` was confirmed: the daemon going away ends the TUI instead of reconnecting
    /// (which would start a new one).
    quitting: bool,
    pub lost_since: Option<Instant>,
    /// The newer ptyro this TUI restarts into once it is idle (`restart.rs`).
    pub restart_to: Option<String>,
    /// It was restarted and isn't the version it was meant to be: no restart by itself again.
    pub no_restart: bool,
    /// The last key, paste or click (a restart waits for a quiet moment).
    pub last_input: Instant,
    view_dirty_since: Option<Instant>,
    last_list: Instant,
    /// The sessions the last `List` reply named (to tell "gone" from "newer than the reply").
    last_listed: HashSet<SessionId>,
    drag: Option<Drag>,
    reported_focus: Option<(SessionId, bool)>,
    /// Sessions this TUI stopped: their panes move on when they exit (`[ui] on_stop`, UX1.23).
    stopping: HashSet<SessionId>,
    /// While a refusal is handled: the request that takes its way through (SPEC §6.6).
    retry: Option<Box<Request>>,
    /// A project just added, and what to do in it once its main checkout is known (UX1.6).
    after_add: Option<(String, AfterAdd)>,
    /// The project `context()` answers while an `after_add` runs.
    context_hint: Option<String>,
    /// The first-run screen (UX1.19), drawn over everything.
    pub first_run: Option<crate::onboard::FirstRun>,
    /// What the doctor found, for the badge (UX1.20).
    pub health: crate::health::Health,
    /// The last `ptyro …` command run in a split (`run_cli`).
    pub last_cli: Option<Vec<String>>,
    /// The name of the split that command runs in.
    pub last_split: Option<String>,
    /// The setup checklist's install running in a split, and what runs after it (BOOT2).
    pub setup_run: Option<crate::setup_list::SetupRun>,
    /// Addresses drawn on screen this frame, for the terminal to make links (OSC 8, UX2.1).
    pub links: std::cell::RefCell<Vec<crate::about::Link>>,
    /// Where the pane headers' SHELLS strips were drawn this frame, for clicks (SPEC §23.6).
    pub strip_hits: std::cell::RefCell<Vec<crate::shells::StripAt>>,
    /// The terminal has sent a key with Alt: Alt-1…9 reach ptyro here, whatever it's called.
    pub alt_seen: bool,
    /// Said once that Option-digit typed a character instead of Alt (SPEC §23.6).
    pub option_said: bool,
    /// The SHELLS window on screen and its layout as last agreed with the daemon (SPEC §23.17):
    /// what tells a change made here from one made elsewhere.
    pub(crate) window_seen:
        Option<(crate::windows::WindowKey, Option<ptyro_core::window::WindowLayout>)>,
    /// The layouts sent for it lately: their echoes aren't news from elsewhere.
    pub(crate) window_sent: Vec<ptyro_core::window::WindowLayout>,
    pub started: Instant,
}

fn no_color() -> bool {
    std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty())
}

impl App {
    pub fn new(
        opts: Options,
        connect: ConnectOptions,
        paths: Paths,
        config: Config,
        kitty: bool,
        area: Rect,
    ) -> Self {
        let (keymap, _) = Keymap::new(&config);
        let theme_name = config.ui.theme.clone();
        let theme = Theme::resolve(&theme_name, no_color());
        let (tx, rx) = mpsc::unbounded_channel();
        let mut panes = HashMap::new();
        panes.insert(1, PaneState::default());
        let workspace = opts.workspace.clone().unwrap_or_else(|| MAIN_WORKSPACE.into());
        let follow = opts.follow_worktree.clone().map(|w| (w, 1));
        Self {
            projects: Vec::new(),
            worktrees: Vec::new(),
            workspaces: Vec::new(),
            profiles: Vec::new(),
            after_profile: None,
            machines: Vec::new(),
            workspace,
            collapsed: HashSet::new(),
            folded_before: None,
            marked: Vec::new(),
            over: None,
            over_aside: None,
            follow,
            resolved: None,
            usage: HashMap::new(),
            machine: None,
            host_load: None,
            terminal_focused: true,
            sidebar: config.ui.sidebar && !opts.raw,
            sidebar_width: config.ui.sidebar_width.clamp(12, SIDEBAR_MAX),
            sidebar_zoom: false,
            show: Default::default(),
            scope: None,
            tabs_frame: std::cell::RefCell::new(None),
            tab_wheel_at: None,
            opened_on_workspace: false,
            drawer: None,
            drawer_share: crate::quick::DRAWER_SHARE,
            kept: None,
            revealing: None,
            tool_back: HashSet::new(),
            again: None,
            again_for: None,
            opts,
            connect,
            paths,
            client: None,
            pushes: None,
            tx,
            rx,
            keymap,
            theme,
            theme_name,
            depth: Depth::detect(|k| std::env::var(k).ok()),
            kitty,
            config,
            sessions: Vec::new(),
            caches: HashMap::new(),
            subscribed: HashSet::new(),
            sizes: HashMap::new(),
            layout: Layout::default(),
            panes,
            focused: 1,
            zoom: false,
            focus: Focus::Pane,
            sidebar_row: None,
            sidebar_sel: 0,
            prefix: false,
            prefix_key: None,
            prefix_at: None,
            overlay: None,
            toast: None,
            buffer: None,
            clipboard: Default::default(),
            yanked_at: None,
            program_copy: None,
            controller: HashMap::new(),
            area,
            dirty: true,
            quit: None,
            quitting: false,
            lost_since: None,
            restart_to: None,
            no_restart: false,
            last_input: Instant::now(),
            view_dirty_since: None,
            last_list: Instant::now(),
            last_listed: HashSet::new(),
            drag: None,
            reported_focus: None,
            stopping: HashSet::new(),
            retry: None,
            after_add: None,
            context_hint: None,
            first_run: None,
            health: crate::health::Health::default(),
            last_cli: None,
            last_split: None,
            setup_run: None,
            links: std::cell::RefCell::new(Vec::new()),
            strip_hits: std::cell::RefCell::new(Vec::new()),
            alt_seen: false,
            option_said: false,
            window_seen: None,
            window_sent: Vec::new(),
            started: Instant::now(),
        }
    }

    /// Periodic work: toast expiry, debounced view saves, the sidebar's foreground names.
    pub fn tick(&mut self) {
        self.maybe_restart();
        if self.toast.as_ref().is_some_and(|t| Instant::now() > t.until) {
            self.toast = None;
            self.dirty = true;
        }
        if self.view_dirty_since.is_some_and(|t| t.elapsed() > Duration::from_millis(500)) {
            self.save_view();
        }
        if self.last_list.elapsed() > Duration::from_secs(2) && self.client.is_some() {
            self.last_list = Instant::now();
            self.request(Pending::List, Request::List);
        }
        if self.config.ui.clock {
            self.dirty = true;
        }
        // Quick new's label follows the context to another worktree.
        if self.client.is_some() && self.again_for.as_ref() != Some(&self.context().1) {
            self.refresh_again();
        }
        self.health_tick(self.started);
        self.sources_tick();
        self.home_tick();
        self.setup_tick();
        self.sync_window();
    }

    fn start_prefix(&mut self, key: KeyEvent) {
        self.prefix = true;
        self.prefix_key = Some(key);
        self.prefix_at = Some(Instant::now());
    }

    /// When the which-key menu is due, while the prefix waits for its key (UX1.14).
    pub fn which_key_due(&self) -> Option<Instant> {
        let delay = self.config.ui.which_key_delay;
        (self.prefix && delay > 0)
            .then(|| self.prefix_at.map(|t| t + Duration::from_millis(delay)))
            .flatten()
    }

    /// The which-key menu shows: the prefix waited long enough for its key.
    pub fn which_key_shown(&self) -> bool {
        self.which_key_due().is_some_and(|t| Instant::now() >= t)
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            error: false,
            until: Instant::now() + Duration::from_secs(3),
            offer: None,
        });
        self.dirty = true;
    }

    pub fn toast_err(&mut self, text: impl Into<String>) {
        self.toast = Some(Toast {
            text: text.into(),
            error: true,
            until: Instant::now() + Duration::from_secs(6),
            offer: None,
        });
        self.dirty = true;
    }

    /// A message with a follow-up that `toast.act` runs (`C-q u`): it stays up longer, and says
    /// which key does what.
    pub fn toast_offer(&mut self, text: impl Into<String>, error: bool, offer: Offer) {
        let key = self.keymap.key_for("toast.act").unwrap_or_else(|| "toast.act".into());
        self.toast = Some(Toast {
            text: format!("{} · {key} {}", text.into(), offer.label),
            error,
            until: Instant::now() + Duration::from_secs(10),
            offer: Some(offer),
        });
        self.dirty = true;
    }

    // ── copy mode ───────────────────────────────────────────────────────────

    fn enter_copy(&mut self, then: CopyStart) {
        let pane = self.focused;
        let Some(id) = self.panes.get(&pane).and_then(|p| p.session) else { return };
        if let Some(p) = self.panes.get_mut(&pane) {
            if p.loading {
                return;
            }
            p.loading = true;
        }
        self.request(
            Pending::Scrollback { pane, session: id, then },
            Request::ReadScrollback { addr: id.full(), lines: None, view: Default::default() },
        );
    }

    fn start_copy(&mut self, pane: PaneId, doc: &ScrollbackDoc, then: CopyStart) {
        // A drag let go of before the scrollback arrived selects nothing: entering copy mode
        // now would leave a selection nobody is dragging.
        if matches!(then, CopyStart::Drag { .. })
            && !matches!(self.drag, Some(Drag::Select { pane: p, .. }) if p == pane)
        {
            if let Some(p) = self.panes.get_mut(&pane) {
                p.loading = false;
            }
            return;
        }
        let height = self
            .pane_rects()
            .iter()
            .find(|(p, _)| *p == pane)
            .map_or(doc.size.rows as usize, |(_, r)| self.inner(*r).height as usize);
        let Some(p) = self.panes.get_mut(&pane) else { return };
        p.loading = false;
        let mut c = CopyMode::new(doc, height);
        match then {
            CopyStart::Keys { page_up: true } => c.scroll(-(height as isize)),
            CopyStart::Keys { page_up: false } => {}
            CopyStart::Wheel(n) => c.scroll(-(n as isize)),
            CopyStart::Drag { x, y } => {
                // The same base the rest of the drag uses (`top` follows the live screen's pan).
                let anchor = Pos { row: c.top + y as usize, col: x as usize };
                c.select_from(anchor, SelMode::Char);
                c.move_cursor(anchor);
            }
        }
        p.copy = Some(c);
        self.dirty = true;
    }

    fn copy_key(&mut self, key: KeyEvent) {
        if let Some((pending, req)) = self.copy_key_ask(key) {
            self.request(pending, req);
        }
    }

    /// A key in copy mode, and what it asks the daemon for: the deep `gg`'s older lines, or
    /// `Tab`'s other history (SPEC §5.4a).
    fn copy_key_ask(&mut self, key: KeyEvent) -> Option<(Pending, Request)> {
        let pane = self.focused;
        let p = self.panes.get_mut(&pane)?;
        let id = p.session;
        let c = p.copy.as_mut()?;
        let source = c.source;
        match c.key(key) {
            CopyOutcome::Stay => None,
            // The same history as shown, longer: never `Auto`, which could pick the other.
            CopyOutcome::MoreHistory => id.map(|id| {
                let view = crate::copy::view_of(source);
                let req = Request::ReadScrollback { addr: id.full(), lines: Some(1_000_000), view };
                (Pending::DeepScrollback(pane, id), req)
            }),
            // The current copy mode stays until the other arrives, and stays if the daemon says
            // there is none (its words, as a toast).
            CopyOutcome::SwitchView => {
                let id = id?;
                if p.loading {
                    return None;
                }
                p.loading = true;
                let view = crate::copy::other_view(source);
                c.note = Some(match view {
                    ScrollbackView::Terminal => "loading the terminal's lines…".into(),
                    _ => "loading the conversation…".into(),
                });
                self.dirty = true;
                let then = CopyStart::Keys { page_up: false };
                let req = Request::ReadScrollback { addr: id.full(), lines: None, view };
                Some((Pending::Scrollback { pane, session: id, then }, req))
            }
            CopyOutcome::Exit => {
                self.exit_copy();
                None
            }
            CopyOutcome::Yank(text) => {
                self.yank(text);
                self.exit_copy();
                None
            }
        }
    }

    fn exit_copy(&mut self) {
        if let Some(p) = self.panes.get_mut(&self.focused) {
            p.copy = None;
        }
        self.dirty = true;
    }

    fn yank(&mut self, text: String) {
        if text.is_empty() {
            return;
        }
        crate::osc52(&text);
        let n = text.chars().count();
        self.buffer = Some(text);
        self.yanked_at = Some(Instant::now());
        let paste = format!("{} ]", ptyro_core::config::key_label(&self.keymap.prefix));
        use crate::outer::Clipboard as C;
        self.toast(match &self.clipboard {
            C::Yes => format!("copied {n} characters to your clipboard ({paste} pastes it too)"),
            C::No(why) => format!(
                "copied {n} characters to ptyro's buffer only ({paste} pastes); not to your \
                 clipboard: {why}"
            ),
            C::Unknown => format!(
                "copied {n} characters: {paste} pastes, and so does your terminal's paste if it \
                 takes clipboard writes"
            ),
        });
    }

    /// The clipboard may have a program's copy (it isn't known to drop them).
    fn clipboard_may_work(&self) -> bool {
        !matches!(self.clipboard, crate::outer::Clipboard::No(_))
    }

    /// After `]` pasted your last copy: a word when a program copied something newer to the
    /// clipboard, which your terminal's paste has.
    fn newer_on_clipboard(&self) -> Option<String> {
        let (name, at) = self.program_copy.as_ref()?;
        let newer = self.yanked_at.is_none_or(|y| *at > y);
        (newer && self.clipboard_may_work()).then(|| {
            format!(
                "pasted your last copy; {name} copied something newer to your clipboard: your \
                 terminal's paste ({PASTE_KEYS}) has it"
            )
        })
    }

    // ── mouse ───────────────────────────────────────────────────────────────

    fn pane_at(&self, x: u16, y: u16) -> Option<(PaneId, Rect)> {
        self.pane_rects().into_iter().find(|(_, r)| r.contains((x, y).into()))
    }

    pub fn on_mouse(&mut self, m: &crossterm::event::MouseEvent) {
        self.last_input = Instant::now();
        let before = self.quick_stance();
        self.mouse_event(m);
        self.tuck_away(before);
    }

    fn mouse_event(&mut self, m: &crossterm::event::MouseEvent) {
        use crossterm::event::MouseEventKind as K;
        self.dirty = true;
        let (x, y) = (m.column, m.row);
        if let Some(Overlay::Settings(p)) = &mut self.overlay {
            let acts = p.mouse(m.kind, x, y);
            if acts.contains(&crate::settings::Action::Close) {
                self.overlay = None;
            }
            self.settings_actions(acts);
            return;
        }
        if self.overlay.is_some() {
            if matches!(m.kind, K::Down(_)) {
                self.overlay = None;
            }
            return;
        }
        if self.full_view() {
            return;
        }
        // A number on a shell's header strip shows that shell; its `＋` starts one.
        if matches!(m.kind, K::Down(crossterm::event::MouseButton::Left)) && self.strip_click(x, y)
        {
            return;
        }
        // Dragging a divider or a selection continues wherever the mouse goes.
        match (&self.drag, m.kind) {
            (Some(Drag::Sidebar), K::Drag(_)) => {
                self.set_sidebar_width(x);
                return;
            }
            (Some(Drag::Sidebar), K::Up(_)) => {
                self.drag = None;
                return;
            }
            (Some(Drag::Divider(d)), K::Drag(_)) => {
                let d = d.clone();
                self.layout.drag(&d, x, y);
                self.view_changed();
                return;
            }
            (Some(Drag::Divider(_)), K::Up(_)) => {
                self.drag = None;
                return;
            }
            (Some(Drag::Select { pane, started }), K::Drag(_)) => {
                let (pane, started) = (*pane, *started);
                self.drag_select(pane, x, y, started);
                return;
            }
            (Some(Drag::Select { pane, .. }), K::Up(_)) => {
                let pane = *pane;
                self.drag = None;
                let text = self
                    .panes
                    .get(&pane)
                    .and_then(|p| p.copy.as_ref())
                    .filter(|c| c.selection.is_some())
                    .map(CopyMode::selected_text);
                if let Some(text) = text {
                    self.focused = pane;
                    self.yank(text);
                    self.exit_copy();
                }
                return;
            }
            _ => {}
        }
        // The sidebar's edge: drag it to resize the sidebar (UX1.7).
        if let Some(side) = self.sidebar_area().filter(|_| !self.sidebar_zoom)
            && matches!(m.kind, K::Down(crossterm::event::MouseButton::Left))
            && x == side.right()
            && y < side.bottom()
        {
            self.drag = Some(Drag::Sidebar);
            return;
        }
        if let Some(side) = self.sidebar_area()
            && side.contains((x, y).into())
        {
            match m.kind {
                // Right-click: that row's actions (UX1.15).
                K::Down(crossterm::event::MouseButton::Right) => {
                    let rows = self.rows();
                    let body = crate::ui::sidebar_body(self, side);
                    let head = crate::ui::sidebar_head(self);
                    // (Not the tabs, the title, the filter strip or the hint line: no row.)
                    let row = y
                        .checked_sub(side.y + head)
                        .filter(|l| *l < side.height.saturating_sub(head + 1))
                        .and_then(|l| body.lines.get(l as usize + body.skip))
                        .map(|(i, _)| *i);
                    if let Some(i) = row.filter(|i| rows.get(*i).is_some_and(Row::selectable)) {
                        self.set_sel(&rows, i);
                        self.focus = Focus::Sidebar;
                        self.open_row_menu();
                    }
                }
                K::Down(_) => {
                    let rows = self.rows();
                    let body = crate::ui::sidebar_body(self, side);
                    let head = crate::ui::sidebar_head(self);
                    // The tab strip over the title picks a machine and profile (SPEC §11.2k).
                    if head > 2 && y == side.y {
                        self.tab_click(x - side.x, side.width);
                        return;
                    }
                    // The filter strip under the title picks what the sidebar lists.
                    if y == side.y + head - 1 {
                        let col = x - side.x;
                        if let Some((show, ..)) = crate::ui::filter_chips(self, side.width)
                            .into_iter()
                            .find(|(_, _, from, to)| (*from..*to).contains(&col))
                        {
                            self.set_show(show);
                        }
                        return;
                    }
                    // The title line has no row; a row may span several lines (UX1.2).
                    let row = y
                        .checked_sub(side.y + head)
                        .filter(|l| *l < side.height.saturating_sub(head + 1))
                        .and_then(|l| body.lines.get(l as usize + body.skip))
                        .map_or(usize::MAX, |(i, _)| *i);
                    match rows.get(row).cloned() {
                        Some(Row::Session(id)) => {
                            self.set_sel(&rows, row);
                            self.pick(id);
                        }
                        Some(Row::Quick(id)) => {
                            self.set_sel(&rows, row);
                            self.toggle_quick(Some(id), None, None);
                        }
                        // SHELLS: its `＋` starts a shell in that workspace (SPEC §23.6).
                        Some(Row::Shells(_)) if x - side.x > crate::shells::HEADING_PLUS => {
                            self.set_sel(&rows, row);
                            self.focus = Focus::Sidebar;
                            self.shells_new(None, false);
                        }
                        Some(Row::ShellNew(_)) => {
                            self.set_sel(&rows, row);
                            self.focus = Focus::Sidebar;
                            self.shells_new(None, false);
                        }
                        Some(
                            r @ (Row::Shells(_)
                            | Row::Workspace(_)
                            | Row::Project(_)
                            | Row::Worktree(_)),
                        ) => {
                            self.set_sel(&rows, row);
                            let key = r.fold_key().unwrap_or_default();
                            let collapse = !self.collapsed.contains(&key);
                            self.fold_by_hand(key, collapse);
                        }
                        _ => {}
                    }
                }
                // The wheel over the tab strip moves among the tabs.
                K::ScrollDown | K::ScrollUp if y == side.y && crate::ui::sidebar_head(self) > 2 => {
                    self.wheel_tab(if matches!(m.kind, K::ScrollDown) { 1 } else { -1 });
                }
                K::ScrollDown => {
                    let rows = self.rows();
                    let cur = self.sel_index(&rows);
                    self.nav_move((cur + 1).min(rows.len().saturating_sub(1)));
                }
                K::ScrollUp => {
                    let cur = self.sel_index(&self.rows());
                    self.nav_move(cur.saturating_sub(1));
                }
                _ => {}
            }
            return;
        }
        // The Library or Home covers the panes: the wheel scrolls it, nothing reaches what's
        // behind.
        if self.over.is_some() && self.main_area().contains((x, y).into()) {
            self.focus = Focus::Pane;
            match &mut self.over {
                Some(crate::over::Over::Library(_)) => match m.kind {
                    K::Down(crossterm::event::MouseButton::Left) => self.library_mouse(x, y, None),
                    K::ScrollUp => self.library_mouse(x, y, Some(true)),
                    K::ScrollDown => self.library_mouse(x, y, Some(false)),
                    _ => {}
                },
                Some(crate::over::Over::Home(_)) => match m.kind {
                    K::Down(crossterm::event::MouseButton::Left) => self.home_mouse(y, None),
                    K::ScrollUp => self.home_mouse(y, Some(true)),
                    K::ScrollDown => self.home_mouse(y, Some(false)),
                    _ => {}
                },
                None => {}
            }
            return;
        }
        if matches!(m.kind, K::Down(crossterm::event::MouseButton::Left)) && !self.zoom {
            let hit = self
                .layout
                .dividers(self.main_area())
                .into_iter()
                .find(|d| d.rect.contains((x, y).into()));
            if let Some(d) = hit {
                self.drag = Some(Drag::Divider(d));
                return;
            }
        }
        let Some((pane, rect)) = self.pane_at(x, y) else { return };
        let inner = self.inner(rect);
        if matches!(m.kind, K::Down(_)) && pane != self.focused {
            self.focus_pane(pane);
        }
        self.focus = Focus::Pane;
        if !inner.contains((x, y).into()) {
            return; // the header
        }
        let (cx, cy) = (x - inner.x, y - inner.y);
        let copying = self.panes.get(&pane).is_some_and(|p| p.copy.is_some());
        let wants_mouse = self
            .panes
            .get(&pane)
            .and_then(|p| p.session)
            .and_then(|id| self.caches.get(&id))
            .is_some_and(|c| c.modes.mouse);
        if wants_mouse && !copying {
            let mut mouse = crate::keys::mouse(m);
            mouse.x = cx;
            mouse.y = cy;
            // To the session of the pane under the pointer, not the focused one: the
            // coordinates are this pane's.
            if let Some(id) = self.panes.get(&pane).and_then(|p| p.session)
                && !self.opts.view_only
                && self.session(id).is_some_and(|s| s.state.is_live())
            {
                self.send(ClientMsg::Input { session: id, event: InputEvent::Mouse { mouse } });
            }
            return;
        }
        match m.kind {
            K::ScrollUp => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    c.scroll(-3);
                } else {
                    self.focused = pane;
                    self.enter_copy(CopyStart::Wheel(3));
                }
            }
            K::ScrollDown => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    c.scroll(3);
                    // Scrolled back to the live screen without a selection: leave copy mode.
                    if c.at_bottom() && c.selection.is_none() {
                        self.focused = pane;
                        self.exit_copy();
                    }
                }
            }
            K::Down(crossterm::event::MouseButton::Left) => {
                if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                    let p = Pos { row: c.top + cy as usize, col: cx as usize };
                    c.selection = None;
                    c.move_cursor(p);
                }
                self.drag = Some(Drag::Select { pane, started: false });
            }
            _ => {}
        }
    }

    fn drag_select(&mut self, pane: PaneId, x: u16, y: u16, started: bool) {
        let Some((_, rect)) = self.pane_rects().into_iter().find(|(p, _)| *p == pane) else {
            return;
        };
        let inner = self.inner(rect);
        let cx = x.clamp(inner.x, inner.right().saturating_sub(1)) - inner.x;
        let cy = y.clamp(inner.y, inner.bottom().saturating_sub(1)) - inner.y;
        let has_copy = self.panes.get(&pane).is_some_and(|p| p.copy.is_some());
        if !has_copy {
            if !started {
                self.focused = pane;
                self.enter_copy(CopyStart::Drag { x: cx, y: cy });
                self.drag = Some(Drag::Select { pane, started: true });
            }
            return;
        }
        if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
            // Dragging past the top or bottom edge scrolls.
            if y < inner.y {
                c.scroll(-1);
            } else if y >= inner.bottom() {
                c.scroll(1);
            }
            if c.selection.is_none() {
                let anchor = c.cursor;
                c.select_from(anchor, SelMode::Char);
            }
            let p = Pos { row: c.top + cy as usize, col: cx as usize };
            c.move_cursor(p);
        }
        self.drag = Some(Drag::Select { pane, started: true });
    }

    // ── attention, peek (SPEC §9.4–§9.6, M4.5) ──────────────────────────────

    /// Sessions wanting attention, most urgent first (blocked > errored > done > idle >
    /// exited, oldest first); only this workspace's unless `everywhere`.
    pub fn attention_order(&self, everywhere: bool) -> Vec<SessionId> {
        let here = self.ordered();
        let mut v: Vec<(&SessionInfo, AttentionKind, u64)> = self
            .sessions
            .iter()
            .filter(|s| everywhere || here.contains(&s.id))
            .filter_map(|s| s.attention.as_ref().map(|a| (s, a.kind, a.since_ms)))
            .collect();
        v.sort_by_key(|(_, k, t)| (*k, *t));
        v.into_iter().map(|(s, _, _)| s.id).collect()
    }

    /// `a`: the next session that wants you (`attention.scope`).
    fn next_attention(&mut self) {
        use ptyro_core::config::AttentionScope;
        let scope = self.config.attention.scope;
        let mut target = self.attention_order(scope == AttentionScope::Global).first().copied();
        if target.is_none() && scope == AttentionScope::CurrentFirst {
            target = self.attention_order(true).first().copied();
        }
        let Some(id) = target else {
            self.toast("nothing needs you");
            return;
        };
        if let Some(s) = self.session(id).cloned() {
            let ws = self.home_of(&s);
            if ws != self.workspace {
                self.toast(format!("→ {ws}"));
            }
        }
        self.pick(id);
    }

    /// Attention counts of other workspaces, for status-bar badges (`me ⚠1`).
    pub fn other_workspace_attention(&self) -> Vec<(String, usize)> {
        let mut out = Vec::new();
        for w in &self.workspaces {
            if w.name == self.workspace {
                continue;
            }
            let n = self
                .sessions
                .iter()
                .filter(|s| s.attention.is_some() && self.home_of(s) == w.name)
                .count();
            if n > 0 {
                out.push((w.name.clone(), n));
            }
        }
        out
    }

    pub(crate) fn open_peek(&mut self, id: SessionId) {
        self.overlay =
            Some(Overlay::Peek { session: id, screen: String::new(), reply: String::new() });
        self.request(
            Pending::Peek(id),
            Request::ReadScreen { addr: id.full(), format: ptyro_protocol::ScreenFormat::Plain },
        );
    }

    fn peek_key(&mut self, key: KeyEvent, session: SessionId, screen: String, mut reply: String) {
        // y/a/n answer a permission prompt only: a question wants a typed reply, and "no, use
        // sqlite" must not start by answering "deny".
        let blocked = self.session(session).and_then(|s| s.status.as_ref()).is_some_and(|r| {
            r.status == AgentStatus::Blocked && r.kind.as_deref() == Some("permission")
        });
        let ctrl = key.mods.has(Mods::CTRL);
        match key.code {
            KeyCode::Esc => return,
            _ if is_newline_key(&key) => reply.push('\n'),
            // With nothing typed, y/a/n answer a permission prompt.
            KeyCode::Char { c: c @ ('y' | 'a' | 'n') } if reply.is_empty() && blocked && !ctrl => {
                let decision = match c {
                    'y' => "allow",
                    'a' => "always",
                    _ => "deny",
                };
                self.request(
                    Pending::Done(format!("answered {decision}")),
                    Request::Answer {
                        addr: session.full(),
                        decision: decision.into(),
                        expect: None,
                    },
                );
                return;
            }
            KeyCode::Enter if reply.is_empty() => {
                self.show(session, None);
                return;
            }
            KeyCode::Enter => {
                self.request(
                    Pending::Done("sent".into()),
                    Request::SendText {
                        addr: session.full(),
                        text: reply,
                        enter: true,
                        wait_ready_ms: None,
                        once: None,
                    },
                );
                self.request(
                    Pending::Done(String::new()),
                    Request::ClearAttention { addr: session.full() },
                );
                return;
            }
            KeyCode::Backspace => {
                reply.pop();
            }
            KeyCode::Char { c: 'u' } if ctrl => reply.clear(),
            KeyCode::Char { c } if !ctrl => reply.push(c),
            _ => {}
        }
        self.overlay = Some(Overlay::Peek { session, screen, reply });
    }

    /// The focused session's profile usage, for the status bar.
    pub fn usage_for(&self, profile: &str) -> Vec<&Usage> {
        let mut v: Vec<&Usage> = self.usage.values().filter(|u| u.profile == profile).collect();
        v.sort_by(|a, b| a.agent.cmp(&b.agent));
        v
    }

    /// Status counts for the bar: (live, working, blocked).
    pub fn counts(&self) -> (usize, usize, usize) {
        let live = self.sessions.iter().filter(|s| s.state.is_live()).count();
        let status = |want: AgentStatus| {
            self.sessions
                .iter()
                .filter(|s| {
                    s.state.is_live() && s.status.as_ref().is_some_and(|r| r.status == want)
                })
                .count()
        };
        (live, status(AgentStatus::Working), status(AgentStatus::Blocked))
    }

    pub fn is_controller(&self, id: SessionId) -> bool {
        self.controller.get(&id).copied().unwrap_or(true)
    }

    pub fn exit_state(&self, id: SessionId) -> Option<ProcessState> {
        self.session(id).filter(|s| !s.state.is_live()).map(|s| s.state.clone())
    }
}

/// What a pane shows once `gone` leaves it (UX1.23): live sessions first (a dormant one never:
/// showing it would wake it), then the nearest place (same worktree, then project, then
/// anywhere), then the nearest in the sidebar's `order`, the one after before the one before.
/// `shown` (in other panes) are skipped.
fn neighbour(
    order: &[SessionId],
    gone: &SessionInfo,
    sessions: &[SessionInfo],
    shown: &[SessionId],
) -> Option<SessionId> {
    let at = order.iter().position(|id| *id == gone.id).unwrap_or(0);
    let same = |a: &Option<String>, b: &Option<String>| a.is_some() && a == b;
    order
        .iter()
        .enumerate()
        .filter(|(_, id)| **id != gone.id && !shown.contains(id))
        .filter_map(|(i, id)| sessions.iter().find(|s| s.id == *id).map(|s| (i, s)))
        .filter(|(_, s)| s.state != ProcessState::Dormant)
        .min_by_key(|(i, s)| {
            let place = if same(&s.worktree, &gone.worktree) {
                0
            } else if same(&s.project, &gone.project) {
                1
            } else {
                2
            };
            (!s.state.is_live(), place, i.abs_diff(at), *i < at)
        })
        .map(|(_, s)| s.id)
}

/// Where `anchor` is in `rows`; once it's gone, the selectable row nearest `fallback` (its
/// index when it was selected).
fn anchor_index(rows: &[Row], anchor: Option<&Row>, fallback: usize) -> usize {
    // A project in several workspaces has a row under each: the one nearest where it was.
    if let Some(i) = anchor.and_then(|a| {
        (0..rows.len()).filter(|i| rows[*i] == *a).min_by_key(|i| i.abs_diff(fallback))
    }) {
        return i;
    }
    let at = fallback.min(rows.len().saturating_sub(1));
    (at..rows.len()).chain((0..at).rev()).find(|i| rows[*i].selectable()).unwrap_or(at)
}

fn upsert_by<T>(v: &mut Vec<T>, item: T, key: impl Fn(&T) -> String) {
    let k = key(&item);
    match v.iter_mut().find(|x| key(x) == k) {
        Some(x) => *x = item,
        None => v.push(item),
    }
}

/// The new worktree the wizard asks for in `project`.
pub(crate) fn worktree_spec(w: &Wizard, project: &str) -> WorktreeSpec {
    let agent = w.agent.clone().filter(|a| !a.starts_with('@'));
    WorktreeSpec {
        project: project.to_owned(),
        name: w.name.clone().filter(|n| !n.is_empty()),
        setup: !w.no_setup,
        fetch: w.no_fetch.then_some(false),
        base: w.base.clone(),
        profile: w.profile.clone(),
        // The prompt goes to the agent; with no agent it's still the title.
        prompt: w.prompt.clone().filter(|_| agent.is_some()),
        draft: w.draft,
        title: w.title.clone().or_else(|| w.prompt.clone()),
        agent,
        // Where the work comes from (UX1.10).
        pr: w.pr,
        issue: w.issue.clone(),
        existing: w.branch.is_some(),
        branch: w.branch.clone(),
        private: w.private,
        ..WorktreeSpec::default()
    }
}

/// The wizard's title: where the session goes and under which profile.
pub fn wizard_title(
    w: &Wizard,
    projects: &[ProjectInfo],
    worktrees: &[WorktreeInfo],
    resolved: Option<&str>,
) -> String {
    let place = match (&w.worktree, &w.project) {
        (Some(id), _) => worktrees.iter().find(|x| x.id == *id).map(WorktreeInfo::qualified),
        (None, Some(p)) => {
            projects.iter().find(|x| x.id == *p).map(|p| format!("{} (new worktree)", p.slug))
        }
        _ => None,
    };
    let what = if w.name.is_some() { "New worktree" } else { "New session" };
    let mut t = match place {
        Some(p) => format!("{what} in {p}"),
        None => what.to_owned(),
    };
    if let Some(r) = resolved {
        t.push_str(&format!(" · profile {r}"));
    }
    t
}

#[cfg(test)]
mod tests;
