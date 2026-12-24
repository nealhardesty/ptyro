//! The TUI's state and behaviour (SPEC §11, M2): sessions, panes, focus and modes, and what every
//! key, click, frame and event does to them. Drawing lives in `ui.rs`.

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

    // ── connection ──────────────────────────────────────────────────────────

    pub async fn connect(&mut self) -> Result<(), String> {
        let mut client = Client::connect(&self.connect).await.map_err(|e| e.to_string())?;
        self.pushes = Some(client.pushes());
        let client = Arc::new(client);
        client.send(ClientMsg::WatchEvents).map_err(|e| e.message)?;
        let sessions = match client.request(Request::List).await.map_err(|e| e.message)? {
            Reply::Sessions { sessions } => sessions,
            _ => Vec::new(),
        };
        self.last_listed = sessions.iter().map(|s| s.id).collect();
        self.sessions = sessions;
        self.load_registry(&client).await;
        self.client = Some(Arc::clone(&client));
        self.lost_since = None;
        self.subscribed.clear();
        self.sizes.clear();
        self.caches.clear();
        // A new daemon (or connection) knows nothing of our focus or control.
        self.reported_focus = None;
        self.controller.clear();
        // A daemon of another version: an update may have replaced this TUI's binary too.
        self.check_binary();
        Ok(())
    }

    /// Workspaces, projects, worktrees and profiles (events keep them current).
    async fn load_registry(&mut self, client: &Client) {
        if let Ok(Reply::Workspaces { workspaces }) = client.request(Request::WorkspaceList).await {
            self.workspaces = workspaces;
        }
        if let Ok(Reply::Projects { projects }) = client.request(Request::ProjectList).await {
            self.projects = projects;
        }
        if let Ok(Reply::Worktrees { worktrees }) =
            client.request(Request::WorktreeList { project: None }).await
        {
            self.worktrees = worktrees;
        }
        if let Ok(Reply::Profiles { profiles }) = client.request(Request::ProfileList).await {
            self.profiles = profiles;
        }
        if let Ok(Reply::Machines { machines }) = client.request(Request::MachineList).await {
            self.machines = machines;
        }
        if let Ok(Reply::Status { status }) = client.request(Request::Status).await {
            self.machine = status.machine;
            self.host_load = status.load;
        }
        if let Ok(Reply::Usage { usage }) = client.request(Request::Usage).await {
            self.usage =
                usage.into_iter().map(|u| ((u.profile.clone(), u.agent.clone()), u)).collect();
        }
    }

    /// Restore the saved view (unless raw or view-only), then make sure `opts.focus` is shown.
    pub async fn restore_view(&mut self) {
        // A layout changed while the daemon was away is newer than the one it kept: send it
        // first, and stay on the workspace it belongs to, instead of loading the old one over it.
        let unsaved = self.view_dirty_since.is_some() && !self.opts.raw && !self.opts.view_only;
        if unsaved
            && let Some(client) = &self.client
            && let Some(reqs) = self.view_requests()
        {
            for r in reqs {
                let _ = client.request(r).await;
            }
            self.view_dirty_since = None;
        }
        if self.opts.workspace.is_none()
            && !unsaved
            && !self.opts.raw
            && let Some(client) = &self.client
            && let Ok(Reply::View { view: Some(v) }) =
                client.request(Request::LoadView { name: LAST_WORKSPACE.into() }).await
            && let Some(ws) = v["workspace"].as_str()
            && self.workspaces.iter().any(|w| w.name == ws)
        {
            self.workspace = ws.to_owned();
        }
        if let Some(id) = self.opts.focus
            && let Some(ws) = self.session(id).map(|s| self.home_of(s))
        {
            self.workspace = ws;
        }
        self.load_view().await;
        self.refresh_again();
    }

    /// The workspace a session shows up under in the sidebar (MM1.B: the first that has its
    /// project, else its home, else its machine's `main`).
    pub fn home_of(&self, s: &SessionInfo) -> String {
        self.tree().home(s)
    }

    /// Load the current workspace's saved view.
    async fn load_view(&mut self) {
        self.layout = Layout::default();
        self.panes = HashMap::from([(1, PaneState::default())]);
        self.focused = 1;
        self.zoom = false;
        self.drawer = None;
        self.kept = None;
        let saved = match &self.client {
            Some(client) if !self.opts.raw => {
                let load = |name: String| async move {
                    match client.request(Request::LoadView { name }).await {
                        Ok(Reply::View { view: Some(v) }) => {
                            serde_json::from_value::<SavedView>(v).ok()
                        }
                        _ => None,
                    }
                };
                match load(ALL_VIEW.into()).await {
                    Some(v) => Some(v),
                    // From before one layout for all: the last workspace's, once.
                    None => load(self.workspace.clone()).await,
                }
            }
            _ => None,
        };
        if let Some(saved) = saved {
            let mut ordered_all = self.ordered();
            ordered_all.extend(self.sessions.iter().filter(|s| s.quick).map(|s| s.id));
            self.layout = saved.layout.sanitize();
            self.panes = self
                .layout
                .panes()
                .into_iter()
                .map(|p| {
                    let session = saved
                        .panes
                        .get(&p)
                        .cloned()
                        .flatten()
                        .and_then(|s| s.parse::<SessionId>().ok())
                        .filter(|id| ordered_all.contains(id));
                    (p, PaneState { session, ..PaneState::default() })
                })
                .collect();
            self.focused =
                if self.layout.contains(saved.focus) { saved.focus } else { self.layout.first() };
            self.zoom = saved.zoom;
            self.sidebar = saved.sidebar;
            self.sidebar_width = saved.sidebar_width.clamp(12, SIDEBAR_MAX);
            self.show = saved.show;
            self.scope = saved.scope;
            self.restore_drawer(saved.drawer, saved.drawer_share);
            self.restore_kept(saved.kept, &ordered_all);
        }
        let ordered = self.ordered();
        // `ptyro shell` asks for a quick terminal: it opens in the drawer (UX1.25).
        let focus = self.opts.focus.take();
        // Opened on a session (`ptyro attach NAME`) or a workspace outside the saved tab: the tab
        // that has it.
        if let Some(id) = focus {
            self.follow_tab_to_session(id);
        } else if let Some(w) = self.opts.workspace.clone().filter(|_| !self.opened_on_workspace) {
            self.opened_on_workspace = true;
            self.rows_with(&Row::Workspace(w));
        }
        let quick = focus.filter(|id| self.session(*id).is_some_and(|s| s.quick));
        let want = focus.filter(|_| quick.is_none()).or_else(|| {
            let shown = self.panes.get(&self.focused).and_then(|p| p.session);
            shown.or_else(|| {
                ordered
                    .iter()
                    .rev()
                    .copied()
                    .find(|id| self.session(*id).is_some_and(|s| s.state.is_live()))
            })
        });
        if let Some(id) = want {
            if let Some((pane, _)) = self.panes.iter().find(|(_, p)| p.session == Some(id)) {
                self.focused = *pane;
            } else if let Some(p) = self.panes.get_mut(&self.focused) {
                p.session = Some(id);
            }
        }
        self.settle_empty_panes(&ordered);
        self.sync();
        if let Some(id) = quick {
            self.toggle_quick(Some(id), None, None);
        }
    }

    pub(crate) fn client(&self) -> Option<&Arc<Client>> {
        self.client.as_ref()
    }

    pub(crate) fn send(&self, msg: ClientMsg) {
        if let Some(c) = self.client() {
            let _ = c.send(msg);
        }
    }

    pub(crate) fn request(&self, pending: Pending, req: Request) {
        let Some(client) = self.client().cloned() else {
            // Not connected (the daemon is restarting): say so for what the person asked for,
            // instead of silently doing nothing. Background refreshes just try again.
            if !matches!(
                pending,
                Pending::Saved
                    | Pending::List
                    | Pending::Registry
                    | Pending::Resolved
                    | Pending::Updates { .. }
            ) {
                let why = "not connected: waiting for the daemon to come back";
                let _ = self.tx.send(AppMsg::Reply(
                    pending,
                    Err(ptyro_core::Error::new(ErrorCode::DaemonUnavailable, why)),
                ));
            }
            return;
        };
        let tx = self.tx.clone();
        // Kept for a refusal's way through (SPEC §6.6): the same request, said again.
        let again = req.fixable().then(|| req.clone());
        tokio::spawn(async move {
            let res = client.request(req).await;
            let retry = match (&res, again) {
                (Err(e), Some(r)) => e.fix.as_ref().and_then(|f| r.with_fix(&f.again)),
                _ => None,
            };
            let _ = tx.send(match (res, retry) {
                (Err(e), Some(r)) => AppMsg::Refused(pending, e, Box::new(r)),
                (res, _) => AppMsg::Reply(pending, res),
            });
        });
    }

    pub fn lost(&mut self, reason: &str) {
        if self.quitting {
            self.client = None;
            self.pushes = None;
            self.quit = Some(AttachEnd::Stopped);
            return;
        }
        if self.client.is_some() {
            self.toast_err(format!("lost the daemon ({reason}); reconnecting…"));
        }
        self.client = None;
        self.pushes = None;
        self.lost_since.get_or_insert_with(Instant::now);
        self.dirty = true;
    }

    // ── geometry, subscriptions, sizes ─────────────────────────────────────

    pub fn main_area(&self) -> Rect {
        let mut a = self.area;
        if !self.opts.raw && self.config.ui.status_bar && a.height > 2 {
            a.height -= 1;
        }
        if self.sidebar && !self.zoom && a.width > self.sidebar_width.saturating_add(20) {
            a.x += self.sidebar_width + 1;
            a.width -= self.sidebar_width + 1;
        }
        a
    }

    pub fn sidebar_area(&self) -> Option<Rect> {
        let main = self.main_area();
        if self.sidebar_zoom {
            // Over the panes, which keep their size: nothing is resized for a look.
            return Some(Rect {
                width: self.area.width.saturating_sub(1),
                height: main.height,
                ..self.area
            });
        }
        (main.x > self.area.x).then_some(Rect {
            x: self.area.x,
            y: self.area.y,
            width: self.sidebar_width,
            height: main.height,
        })
    }

    /// Visible panes with their outer rects (header included).
    pub fn pane_rects(&self) -> Vec<(PaneId, Rect)> {
        let main = self.main_area();
        if self.zoom {
            // A zoomed pane keeps its drawer, and the drawer zooms with its host (UX1.25).
            if let Some(d) = self.drawer
                && (self.focused == d.host || self.focused == d.pane)
            {
                let (top, _, bottom) = self.layout.stacked(main, d.pane);
                return vec![(d.host, top), (d.pane, bottom)];
            }
            return vec![(self.focused, main)];
        }
        self.layout.rects(main)
    }

    /// The part of a pane rect the session draws in (below the header).
    pub fn inner(&self, r: Rect) -> Rect {
        if self.opts.raw || r.height < 3 {
            r
        } else {
            Rect { y: r.y + 1, height: r.height - 1, ..r }
        }
    }

    pub fn session(&self, id: SessionId) -> Option<&SessionInfo> {
        self.sessions.iter().find(|s| s.id == id)
    }

    pub fn focused_session(&self) -> Option<SessionId> {
        self.panes.get(&self.focused).and_then(|p| p.session)
    }

    /// Subscribe to what's visible, unsubscribe the rest, size every visible session to its pane,
    /// and tell the daemon what's focused.
    pub fn sync(&mut self) {
        // Keys never go to a sidebar nobody can see (zoomed pane, narrow terminal).
        if self.focus == Focus::Sidebar && self.sidebar_area().is_none() {
            self.focus = Focus::Pane;
        }
        self.follow_focused_workspace();
        let rects = self.pane_rects();
        let mut visible: HashMap<SessionId, TermSize> = HashMap::new();
        for (pane, rect) in &rects {
            let Some(id) = self.panes.get(pane).and_then(|p| p.session) else { continue };
            let inner = self.inner(*rect);
            let size = TermSize::new(inner.width.max(2), inner.height.max(1));
            // The focused pane wins when one session is shown twice.
            if *pane == self.focused || !visible.contains_key(&id) {
                visible.insert(id, size);
            }
        }
        let control = !self.opts.view_only;
        for id in self.subscribed.clone() {
            if !visible.contains_key(&id) {
                self.send(ClientMsg::Unsubscribe { session: id });
                self.subscribed.remove(&id);
                self.caches.remove(&id);
                self.sizes.remove(&id);
            }
        }
        for (id, size) in visible {
            let live = self.session(id).is_some_and(|s| s.state.is_live());
            if self.subscribed.insert(id) {
                let info_size = self.session(id).map_or(size, |s| s.size);
                self.caches.insert(id, ScreenCache::new(info_size));
                self.send(ClientMsg::Subscribe {
                    session: id,
                    size: Some(size),
                    control: control && live,
                });
                self.sizes.insert(id, size);
            } else if self.sizes.get(&id) != Some(&size) {
                self.sizes.insert(id, size);
                if control && live {
                    self.send(ClientMsg::Resize { session: id, size });
                }
            }
        }
        for (pane, rect) in rects {
            let inner = self.inner(rect);
            if let Some(c) = self.panes.get_mut(&pane).and_then(|p| p.copy.as_mut()) {
                c.set_height(inner.height as usize);
            }
        }
        let focused = self.focused_session().map(|id| (id, self.terminal_focused));
        if focused != self.reported_focus && !self.opts.view_only {
            if let Some((id, tf)) = focused {
                self.send(ClientMsg::Focus { session: id, terminal_focused: tf });
            }
            self.reported_focus = focused;
        }
        self.dirty = true;
    }

    /// Remove `pane` from the layout; focus (and zoom) leave it if it had them. False for the last pane.
    pub(crate) fn close_pane(&mut self, pane: PaneId) -> bool {
        // The drawer goes with its host; closing the drawer is hiding it (UX1.25).
        match self.drawer {
            Some(d) if d.pane == pane => {
                self.hide_drawer();
                return true;
            }
            Some(d) if d.host == pane => self.hide_drawer(),
            _ => {}
        }
        if !self.layout.close(pane) {
            return false;
        }
        self.panes.remove(&pane);
        if self.focused == pane {
            self.focused = self.layout.first();
            self.zoom = false;
        }
        true
    }

    /// Panes showing `gone` show its neighbour instead (UX1.23). `removed`: it's leaving the
    /// list, so a pane with no neighbour to show closes (a split) or shows the empty state
    /// (the last pane); a stopped one stays put when there's nothing else to show.
    fn move_on(&mut self, gone: SessionId, order: &[SessionId], removed: bool) {
        let Some(info) = self.session(gone).cloned() else { return };
        let mut panes: Vec<PaneId> =
            self.panes.iter().filter(|(_, p)| p.session == Some(gone)).map(|(k, _)| *k).collect();
        // The focused pane picks first: it gets the nearest neighbour.
        panes.sort_by_key(|p| (*p != self.focused, *p));
        for pane in panes {
            // Only a split command fills a split (UX3.1): a split's pane closes instead, unless
            // it was stopped and stays to show its last screen.
            if self.is_split() && self.drawer.is_none_or(|d| d.pane != pane) {
                if removed {
                    self.close_pane(pane);
                }
                continue;
            }
            let shown: Vec<SessionId> = self
                .panes
                .iter()
                .filter(|(k, _)| **k != pane)
                .filter_map(|(_, p)| p.session)
                .collect();
            match neighbour(order, &info, &self.sessions, &shown) {
                Some(next) => {
                    if let Some(p) = self.panes.get_mut(&pane) {
                        p.session = Some(next);
                        p.copy = None;
                        p.loading = false;
                        // `` ` `` brings a stopped session back; a removed one is gone.
                        p.last = (!removed).then_some(gone);
                    }
                    if pane == self.focused {
                        let rows = self.rows();
                        if let Some(i) = rows.iter().position(|r| *r == Row::Session(next)) {
                            self.set_sel(&rows, i);
                        }
                    }
                }
                None if removed => {
                    if !self.close_pane(pane)
                        && let Some(p) = self.panes.get_mut(&pane)
                    {
                        p.session = None;
                        p.copy = None;
                    }
                }
                None => {}
            }
        }
        self.view_changed();
    }

    pub(crate) fn view_changed(&mut self) {
        if !self.opts.raw && !self.opts.view_only {
            self.view_dirty_since = Some(Instant::now());
        }
        self.sync();
    }

    /// The requests that save this workspace's view and remember it as the last one.
    fn view_requests(&self) -> Option<[Request; 2]> {
        let saved = SavedView {
            v: 1,
            layout: self.layout.clone(),
            panes: self.panes.iter().map(|(k, p)| (*k, p.session.map(|s| s.full()))).collect(),
            focus: self.focused,
            zoom: self.zoom,
            sidebar: self.sidebar,
            sidebar_width: self.sidebar_width,
            show: self.show,
            scope: self.scope.clone(),
            drawer: self.drawer,
            drawer_share: self.drawer_share,
            kept: self.kept.as_deref().cloned(),
        };
        let view = serde_json::to_value(saved).ok()?;
        let last = serde_json::json!({ "workspace": self.workspace });
        Some([
            Request::SaveView { name: ALL_VIEW.into(), view },
            Request::SaveView { name: LAST_WORKSPACE.into(), view: last },
        ])
    }

    pub fn save_view(&mut self) {
        if self.opts.raw || self.opts.view_only {
            self.view_dirty_since = None;
            return;
        }
        // With no daemon to take it the change stays unsaved (and is saved on reconnect):
        // clearing the flag here would drop a layout changed during an outage.
        if self.client.is_none() {
            return;
        }
        self.view_dirty_since = None;
        if let Some(reqs) = self.view_requests() {
            for r in reqs {
                self.request(Pending::Saved, r);
            }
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

    // ── server messages ─────────────────────────────────────────────────────

    /// What the daemon says: a pane that now shows another session (another device's window,
    /// a session gone and its pane refilled) tucks the drawer away, as a command does.
    pub fn on_server(&mut self, msg: ServerMsg) {
        let before = self.quick_stance();
        self.server_msg(msg);
        self.tuck_away(before);
    }

    fn server_msg(&mut self, msg: ServerMsg) {
        self.dirty = true;
        match msg {
            ServerMsg::Screen { frame } => {
                if let Some(cache) = self.caches.get_mut(&frame.session) {
                    cache.apply(frame.keyframe, frame.seq, &frame.delta);
                }
                self.send(ClientMsg::Ack { session: frame.session, seq: frame.seq });
            }
            ServerMsg::Event { event } => {
                self.on_event(event);
                self.retry_reveal();
            }
            ServerMsg::Goodbye { reason } => self.lost(&reason),
            _ => {}
        }
    }

    /// A `List` reply (every 2 s, and after events were lost): it is the truth about what
    /// exists, so a session it no longer names (whose removal event never came) is gone from
    /// panes and every per-session map. One made by an event after the reply was asked for
    /// isn't in it yet and stays.
    fn got_list(&mut self, listed: Vec<SessionInfo>) {
        let named: HashSet<SessionId> = listed.iter().map(|s| s.id).collect();
        let gone: Vec<SessionId> = self
            .sessions
            .iter()
            .map(|s| s.id)
            .filter(|id| self.last_listed.contains(id) && !named.contains(id))
            .collect();
        if !gone.is_empty() && !self.opts.raw {
            let order = self.ordered();
            for id in &gone {
                if self.drawer_session() == Some(*id) {
                    self.hide_drawer();
                }
                self.forget_kept(*id);
                self.move_on(*id, &order, true);
            }
        }
        let newer: Vec<SessionInfo> = self
            .sessions
            .iter()
            .filter(|s| !self.last_listed.contains(&s.id) && !named.contains(&s.id))
            .cloned()
            .collect();
        self.sessions = listed;
        self.sessions.extend(newer);
        for id in gone {
            self.forget_session(id);
        }
        self.last_listed = named;
    }

    /// Drop what is kept per session once it is gone (these maps would only grow).
    fn forget_session(&mut self, id: SessionId) {
        self.stopping.remove(&id);
        self.marked.retain(|m| *m != id);
        self.controller.remove(&id);
        self.caches.remove(&id);
        self.sizes.remove(&id);
        self.subscribed.remove(&id);
        for p in self.panes.values_mut() {
            if p.last == Some(id) {
                p.last = None;
            }
        }
    }

    pub(crate) fn upsert(&mut self, info: SessionInfo) {
        match self.sessions.iter_mut().find(|s| s.id == info.id) {
            Some(s) => *s = info,
            None => self.sessions.push(info),
        }
    }

    fn on_event(&mut self, event: DomainEvent) {
        // Home shows all of it: whatever changed, it asks again shortly.
        self.home_news();
        match event {
            // We fell behind: what we know may be stale.
            DomainEvent::EventsLost { .. } => {
                self.request(Pending::List, Request::List);
            }
            DomainEvent::SessionCreated { info } => {
                // The agent a new worktree was waiting for (after its setup script).
                let follow = self.follow.as_ref().is_some_and(|(w, _)| {
                    info.worktree.as_deref() == Some(w.as_str()) && info.kind == SessionKind::Agent
                });
                let id = info.id;
                self.upsert(info);
                if follow && let Some((_, pane)) = self.follow.take() {
                    if self.layout.contains(pane) {
                        self.focused = pane;
                    }
                    self.show(id, None);
                }
            }
            DomainEvent::SessionUpdated { info } => self.upsert(info),
            DomainEvent::SessionExited { info } => {
                if self.opts.raw && self.focused_session() == Some(info.id) {
                    self.quit = Some(AttachEnd::Exited(info.state.clone()));
                }
                let id = info.id;
                self.upsert(info);
                // An editor that's done gives its screen back to what it replaced (UX3.1).
                if self.tool_back.remove(&id) && self.focused_session() == Some(id) {
                    self.go_back();
                }
                // You stopped it here: its panes move on, and it stays in the sidebar.
                if self.stopping.remove(&id)
                    && !self.opts.raw
                    && self.config.ui.on_stop == ptyro_core::config::OnStop::Next
                {
                    let order = self.ordered();
                    self.move_on(id, &order, false);
                }
            }
            DomainEvent::SessionRestarted { info } => {
                let id = info.id;
                self.upsert(info);
                // Fresh process, fresh screen: resubscribe.
                if self.subscribed.remove(&id) {
                    self.send(ClientMsg::Unsubscribe { session: id });
                    self.sizes.remove(&id);
                }
                self.sync();
            }
            DomainEvent::SessionRemoved { id } => {
                self.stopping.remove(&id);
                if self.opts.raw {
                    self.sessions.retain(|s| s.id != id);
                    if self.focused_session() == Some(id) {
                        self.quit = Some(AttachEnd::Gone);
                    }
                    self.sync();
                    return;
                }
                // `exit` in the quick terminal: its drawer closes (UX1.25).
                if self.drawer_session() == Some(id) {
                    self.hide_drawer();
                }
                // The order as it was, so "the next one" means the one after it in the sidebar.
                let order = self.ordered();
                self.forget_kept(id);
                self.tool_back.remove(&id);
                self.move_on(id, &order, true);
                self.sessions.retain(|s| s.id != id);
                self.forget_session(id);
                self.view_changed();
            }
            DomainEvent::ControllerChanged { session, controller } => {
                let me = self.client().map(|c| c.id);
                self.controller.insert(session, controller.is_none_or(|c| Some(c) == me));
            }
            DomainEvent::Bell { session } => {
                if self.subscribed.contains(&session) {
                    crate::bell();
                }
            }
            // A program's copy goes to your terminal's clipboard, not ptyro's paste buffer (that
            // holds only what you yanked, so a session can't plant text for another).
            DomainEvent::Clipboard { session, text } => {
                if self.subscribed.contains(&session) && self.config.clipboard.allow_write {
                    crate::osc52(&text);
                    let name = self.session(session).map_or("a session", |s| s.name.as_str());
                    let name = name.to_owned();
                    if let crate::outer::Clipboard::No(why) = &self.clipboard {
                        let why = why.clone();
                        self.toast(format!(
                            "{name} copied text, but it can't reach your clipboard: {why}"
                        ));
                    }
                    self.program_copy = Some((name, Instant::now()));
                }
            }
            DomainEvent::SessionResumed { session } => {
                if self.subscribed.contains(&session) {
                    let name = self.session(session).map_or("the session", |s| s.name.as_str());
                    self.toast(format!(
                        "resumed {name}: Ctrl-Z suspended it, and there's no shell here to fg it"
                    ));
                }
            }
            DomainEvent::Notification { .. } | DomainEvent::Alert { .. } => {}
            DomainEvent::Notify { session, title, body, bell, .. } => {
                // Our outer terminal shows it (SPEC §9.5); not for what we're looking at.
                if !(self.terminal_focused && self.focused_session() == Some(session)) {
                    crate::notify_outer(&title, &body);
                    if bell {
                        crate::bell();
                    }
                }
            }
            DomainEvent::UsageUpdated { usage } => {
                self.usage.insert((usage.profile.clone(), usage.agent.clone()), usage);
            }
            DomainEvent::HostLoad { load } => self.host_load = load,
            // The web's setup runs (the TUI runs its own, `ptyro setup` in a split).
            DomainEvent::KbUpdated { .. } => self.library_news(),
            // A pass over a root: the Sources tab shows how far it is.
            DomainEvent::KbProgress { root, done, of, .. } => {
                self.sources_progress(&root, done, of)
            }
            DomainEvent::SetupProgress { .. } => {}
            DomainEvent::ProjectUpdated { info } => {
                // Found where its repository is now (SPEC §10.1): said once, the move one key away.
                let was = self.project(&info.id).and_then(|p| p.moved_to.clone());
                if let Some(to) = info.moved_to.clone().filter(|to| was.as_ref() != Some(to)) {
                    self.toast_offer(
                        format!("{} seems to have moved to {}", info.slug, to.display()),
                        false,
                        move_offer(&info.id, &info.slug, &to),
                    );
                }
                if let Some(Overlay::Settings(p)) = self.overlay.as_mut() {
                    p.set_pin(&info.id, info.pin.clone());
                }
                upsert_by(&mut self.projects, info, |p| p.id.clone())
            }
            DomainEvent::ProjectRemoved { id } => self.projects.retain(|p| p.id != id),
            DomainEvent::ProjectAutoAdded { info, workspace, notes } => {
                upsert_by(&mut self.projects, info.clone(), |p| p.id.clone());
                let undo = Request::ProjectRemove { addr: info.id.clone(), release: true };
                let done = format!("forgot {}; it won't be registered on its own again", info.slug);
                self.toast_offer(
                    format!("registered {} in {workspace}", info.slug),
                    false,
                    Offer { label: "undo".into(), then: Then::Send(Box::new(undo), done) },
                );
                // A pin its rules suggest still asks, as adding it by hand does (SPEC §10.10).
                if self.overlay.is_none()
                    && notes.iter().any(|n| n.starts_with("pinned to profile"))
                    && let Some(pin) = &info.pin
                {
                    self.overlay = Some(Overlay::Confirm {
                        text: format!(
                            "{} matches profile {pin}'s rules and is now pinned to it. Keep the pin? [Y/n]",
                            info.slug
                        ),
                        action: Confirmed::KeepPin(info.id.clone()),
                    });
                }
            }
            DomainEvent::WorkspaceUpdated { info } => {
                upsert_by(&mut self.workspaces, info, |w| w.id.clone())
            }
            DomainEvent::MachineUpdated { info } => {
                self.machine_news(info);
            }
            DomainEvent::MachineRemoved { name } => self.machines.retain(|m| m.name != name),
            DomainEvent::WorkspaceRemoved { id } => {
                let name = self.workspaces.iter().find(|w| w.id == id).map(|w| w.name.clone());
                self.workspaces.retain(|w| w.id != id);
                if name.as_deref() == Some(self.workspace.as_str()) {
                    self.switch_workspace(MAIN_WORKSPACE.into());
                }
            }
            DomainEvent::WorktreeUpdated { info } => {
                // Locked now: kept, so no longer stale.
                if info.locked && self.worktree(&info.id).is_some_and(|w| !w.locked) {
                    self.stale_changed();
                }
                upsert_by(&mut self.worktrees, info, |w| w.id.clone());
                self.try_after_add();
            }
            DomainEvent::WorktreeRemoved { id } => {
                self.worktrees.retain(|w| w.id != id);
                self.stale_changed();
            }
            DomainEvent::WorktreeProgress { worktree, step } => {
                self.toast(format!("{worktree}: {step}"))
            }
            DomainEvent::ConfigReloaded { error } => match error {
                Some(e) => self.toast_err(format!("config not applied: {e}")),
                None => {
                    // The panel made this change (or is showing the file): it says its own.
                    let in_panel = matches!(self.overlay, Some(Overlay::Settings(_)));
                    self.reload_config_with(!in_panel);
                    if let Some(Overlay::Settings(p)) = &mut self.overlay {
                        p.refresh();
                    }
                    self.request(Pending::Registry, Request::ProfileList);
                    // The knowledge base's switches may have moved.
                    self.library_news();
                }
            },
        }
    }

    /// Set `key` in the config file, as the settings panel would, and read the file again.
    pub(crate) fn set_config(&mut self, key: &str, value: &str, done: &str) {
        let layer =
            ptyro_core::settings::Layer::User(ptyro_core::config::Config::path(&self.paths));
        let op = ptyro_core::settings::Op::Set { key: key.into(), value: value.into() };
        let lk = ptyro_core::settings::Lookups::default();
        match ptyro_core::settings::apply(&layer, &op, &lk, &|_| Ok(())) {
            Ok(_) => {
                self.toast(done);
                self.reload_config_with(false);
            }
            Err(e) => self.toast_err(format!("{key}: {e}")),
        }
    }

    /// Switch meaning search on in the config file, as the settings panel would; the daemon
    /// sees the change and downloads its model.
    pub(crate) fn meaning_on(&mut self) {
        self.set_config(
            "kb.meaning",
            "true",
            "meaning search is on: its model is downloading (ptyro doctor shows how far)",
        );
    }

    /// Read the config again; `say` toasts that it was (the settings panel makes the change
    /// itself and says its own).
    pub(crate) fn reload_config_with(&mut self, say: bool) {
        let path = Config::path(&self.paths);
        match Config::load(&path) {
            Ok(config) => {
                let (keymap, errors) = Keymap::new(&config);
                self.keymap = keymap;
                self.theme_name = config.ui.theme.clone();
                self.theme = Theme::resolve(&self.theme_name, no_color());
                let old = std::mem::replace(&mut self.config, config);
                // What a change to the file does at once, beyond what is read each time it is
                // used: the sidebar's visibility and width follow the file when the file moved.
                // (The mouse is the event loop's, which toggles terminal capture to match.)
                if old.ui.sidebar != self.config.ui.sidebar && !self.opts.raw {
                    self.sidebar = self.config.ui.sidebar;
                }
                if old.ui.sidebar_width != self.config.ui.sidebar_width {
                    self.set_sidebar_width(self.config.ui.sidebar_width);
                }
                match errors.first() {
                    Some(e) => self.toast_err(format!("config: {e}")),
                    None if say => self.toast("config reloaded"),
                    None => {}
                }
                self.sync();
            }
            Err(e) => self.toast_err(e.to_string()),
        }
    }

    /// A reply: what it shows (a new shell, a session a command asked for) arrives after the
    /// command returned, so it tucks the drawer away here. Not a workspace's saved view, which
    /// brings back the drawer it was left with.
    pub fn on_reply(&mut self, msg: AppMsg) {
        if matches!(msg, AppMsg::View(..)) {
            return self.reply(msg);
        }
        let before = self.quick_stance();
        self.reply(msg);
        self.tuck_away(before);
    }

    fn reply(&mut self, msg: AppMsg) {
        self.dirty = true;
        let (pending, res, retry) = match msg {
            AppMsg::Reply(p, r) => (p, r, None),
            AppMsg::Refused(p, e, r) => (p, Err(e), Some(r)),
            AppMsg::Health(checks) => {
                self.got_health(checks);
                return;
            }
            AppMsg::SetupFound(found) => {
                self.setup_found(found);
                return;
            }
            AppMsg::Binary { on_disk, daemon } => {
                self.got_binary(on_disk, &daemon);
                return;
            }
            AppMsg::About(doc) => {
                if let Some(Overlay::About { doc: slot, .. }) = &mut self.overlay {
                    *slot = Some(doc.unwrap_or_else(|| serde_json::json!({ "failed": true })));
                }
                return;
            }
            AppMsg::View(name, r) => {
                // Switched on again since: that view is stale.
                if name != self.workspace {
                    return;
                }
                let view = match r {
                    Ok(Reply::View { view }) => view,
                    _ => None,
                };
                self.apply_view(view);
                self.refresh_again();
                return;
            }
        };
        // The setup checklist's split started, or couldn't (BOOT2).
        if let Pending::Spawned { spec, .. } = &pending
            && self.setup_run.is_some()
        {
            let name = spec.name.clone();
            // Asked to agree first: the Confirm overlay may still start it (a `y`), so the run
            // is kept until it does, or the person declines (BOOT2's M2).
            let asked = matches!(&res, Err(e) if e.code == ErrorCode::NeedsConfirmation);
            if !asked {
                self.setup_spawned(name.as_deref(), res.is_ok());
            }
        }
        // A reply that opens a dialog must not replace the box someone is typing in: it is
        // held aside while the reply is handled, then put back (and the reply said so).
        // (A peek's own screen arrives into the box it fills in: that one is not held.)
        let held = match &self.overlay {
            Some(
                Overlay::Prompt { .. }
                | Overlay::Task { .. }
                | Overlay::Peek { .. }
                | Overlay::Form(_),
            ) if !matches!(pending, Pending::Peek(_)) => self.overlay.take(),
            _ => None,
        };
        // A refusal's way through, for the reply's error to offer (SPEC §6.6).
        self.retry = retry;
        self.handle_reply(pending, res);
        self.retry = None;
        if let Some(h) = held {
            if self.overlay.is_some() {
                self.toast("a reply arrived while you were typing: ask again when you're done");
            }
            self.overlay = Some(h);
        }
    }

    fn handle_reply(&mut self, pending: Pending, res: Result<Reply, ptyro_core::Error>) {
        match (pending, res) {
            (Pending::Confirm(req, then), Err(e)) if e.code == ErrorCode::NeedsConfirmation => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Again(req, then),
                });
            }
            (Pending::Confirm(_, then), r) => self.handle_reply(*then, r),
            (Pending::List, Ok(Reply::Sessions { sessions })) => self.got_list(sessions),
            (Pending::Updates { note: noting }, Ok(Reply::Updates { offered, note })) => {
                self.got_updates(offered, note, noting)
            }
            // An older daemon (before protocol 1.35) can't say: nothing to offer.
            (Pending::Updates { .. }, _) => {}
            (Pending::KbRows(asked), res) => self.library_rows(asked, res),
            (Pending::KbStatus, Ok(Reply::KbStatus { status })) => self.library_status(status),
            (Pending::KbStatus, Err(_)) => {}
            (Pending::KbPreview(addr), Ok(Reply::KbDoc { item, chunks, at, .. })) => {
                self.library_previewed(&addr, item, chunks, at)
            }
            // The row went while its text was asked for (forgotten, read again).
            (Pending::KbPreview(_), Err(_)) => {}
            (Pending::KbReader(piece), Ok(Reply::KbDoc { item, chunks, .. })) => {
                self.library_read(piece, item, chunks)
            }
            (Pending::KbReaderAgain, Ok(Reply::KbDoc { item, chunks, .. })) => {
                self.library_read_again(item, chunks)
            }
            // The news was that it went (forgotten from here, or elsewhere).
            (Pending::KbReaderAgain, Err(_)) => {}
            (Pending::KbResume, Ok(Reply::KbDoc { item, .. })) => self.library_resumed(&item),
            (Pending::KbForgotten, Ok(Reply::KbForgotten { items, chunks })) => {
                self.library_forgot(items, chunks)
            }
            (Pending::KbSynced, Ok(Reply::KbSynced { notes, changed, removed, roots })) => {
                self.library_synced(notes, changed, removed, roots)
            }
            (Pending::KbOlder(asked), Ok(Reply::KbItems { items })) => {
                self.library_older_rows(asked, items)
            }
            (Pending::ClonePlan(repo), Ok(Reply::ClonePlan { into, pin, .. })) => {
                self.open_clone_form(repo, into, pin)
            }
            (Pending::KbPaths, Ok(Reply::Paths { paths })) => self.ingest_paths(paths),
            (Pending::KbPaths, Err(_)) => self.ingest_paths(Vec::new()),
            (Pending::KbIngested(machine), Ok(Reply::KbIngested { root, plan })) => {
                self.ingested(machine, &root, &plan)
            }
            (Pending::KbRemoved, Ok(Reply::KbRemoved { name, items, chunks })) => {
                self.sources_removed(&name, items, chunks)
            }
            (Pending::KbPlaced, Ok(Reply::KbPlaced { root })) => self.sources_placed(&root),
            (Pending::KbCounted(read), Ok(Reply::KbHistory { plan })) => {
                self.backfill_counted(read, &plan)
            }
            (Pending::KbBackfilled(said), Ok(Reply::KbHistory { .. })) => {
                self.toast(said);
                self.library_news();
            }
            (Pending::Registry, Ok(Reply::Profiles { profiles })) => {
                self.profiles = profiles;
                self.profiles_arrived();
            }
            (Pending::RemoteEditors(wt), Ok(Reply::Editors { names, default })) => {
                self.editor_picker(wt, names, &default, true);
            }
            (Pending::EditorOpened(_), Ok(Reply::Session { info })) => self.handle_reply(
                Pending::Spawned { split: None, spec: Box::default(), back: false },
                Ok(Reply::Session { info }),
            ),
            (Pending::EditorOpened(name), Ok(Reply::Notes { notes })) => {
                self.toast(if notes.is_empty() {
                    format!("opened in {name}")
                } else {
                    notes.join(" · ")
                });
            }
            (Pending::Spawned { split, back, .. }, Ok(Reply::Session { info })) => {
                let id = info.id;
                if back {
                    self.tool_back.insert(id);
                }
                self.refresh_again();
                self.upsert(info);
                self.show(id, split);
            }
            (Pending::Quick(style), Ok(Reply::Session { info })) => {
                let id = info.id;
                self.upsert(info);
                self.show_quick(style, id);
            }
            (Pending::Spawned { split, spec, .. }, Err(e))
                if e.code == ErrorCode::NeedsConfirmation =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Spawn(spec, split),
                });
            }
            (Pending::WorktreeCreated { split, spec }, Err(e))
                if e.code == ErrorCode::NeedsConfirmation =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!("{} [y/N]", e.message),
                    action: Confirmed::Worktree(spec, split),
                });
            }
            (
                Pending::WorktreeCreated { split, .. },
                Ok(Reply::WorktreeCreated {
                    info,
                    setup,
                    agent,
                    agent_pending,
                    untrusted,
                    notes,
                    ..
                }),
            ) => {
                let pane_shown = agent.as_ref().or(setup.as_ref()).map(|s| s.id);
                self.refresh_again();
                upsert_by(&mut self.worktrees, info.clone(), |w| w.id.clone());
                for s in [setup, agent].into_iter().flatten() {
                    self.upsert(s);
                }
                match pane_shown {
                    Some(id) => self.show(id, split),
                    None => self.reveal_worktree(&info.id, &info.project),
                }
                if agent_pending {
                    self.follow = Some((info.id.clone(), self.focused));
                }
                let profile =
                    notes.iter().find(|n| n.starts_with("profile ")).cloned().unwrap_or_default();
                self.toast(format!(
                    "{} on {} · {profile}",
                    info.qualified(),
                    info.branch.as_deref().unwrap_or("-")
                ));
                if let Some(scripts) = untrusted {
                    self.overlay = Some(Overlay::Trust {
                        scripts,
                        then: AfterTrust::Setup(info.id),
                        scroll: 0,
                    });
                }
            }
            (Pending::Resolved, Ok(Reply::Resolved { profile, reason, question })) => {
                let label = self.profile_label(&profile);
                let ask = if question.is_some() { " · will ask first" } else { "" };
                self.resolved = Some(format!("{label} — {}{ask}", reason.label()));
                if let Some(Overlay::Picker {
                    palette,
                    purpose: Purpose::Agent(w) | Purpose::Target(w),
                }) = &mut self.overlay
                {
                    palette.title =
                        wizard_title(w, &self.projects, &self.worktrees, self.resolved.as_deref());
                }
            }
            (Pending::TrustDialog(then), Ok(Reply::Scripts { scripts })) => {
                if scripts.text.is_empty() {
                    let file = self.project(&scripts.project).map(|p| p.root.join(".ptyro.toml"));
                    match file {
                        Some(f) => self.toast_offer(
                            "this project has no scripts yet",
                            false,
                            Offer { label: "add some in .ptyro.toml".into(), then: Then::Edit(f) },
                        ),
                        None => self.toast("this project has no scripts yet"),
                    }
                } else if scripts.trusted {
                    self.after_trust(then);
                } else {
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll: 0 });
                }
            }
            (Pending::Trusted(then), Ok(_)) => self.after_trust(then),
            (Pending::Done(_), Ok(Reply::Notified { results })) => self.toast(results.join(" · ")),
            (Pending::Peek(id), Ok(Reply::Screen { text })) => {
                if let Some(Overlay::Peek { session, screen, .. }) = &mut self.overlay
                    && *session == id
                {
                    *screen = text;
                }
            }
            (Pending::Done(_), Ok(Reply::Notes { notes })) => {
                self.toast(notes.join(" · "));
            }
            (Pending::GcKept, Ok(Reply::Notes { notes })) => {
                self.toast(notes.join(" · "));
                self.health_again();
            }
            (Pending::Quit, Ok(_)) => self.quit = Some(AttachEnd::Stopped),
            (Pending::Quit, Err(e)) => {
                self.quitting = false;
                self.toast_err(format!("ptyro didn't stop: {}", e.message));
            }
            (Pending::Explain(id), Ok(Reply::Explain { lines })) => {
                // Newest last: start at the bottom.
                let scroll = lines.len().saturating_sub(self.overlay_body_h(2));
                self.overlay = Some(Overlay::Explain { session: id, lines, scroll });
            }
            (Pending::PreCreate(spec, split), Ok(Reply::Scripts { scripts })) => {
                if scripts.names.iter().any(|n| n == "setup") && !scripts.trusted {
                    self.overlay = Some(Overlay::Trust {
                        scripts,
                        then: AfterTrust::Create(spec, split),
                        scroll: 0,
                    });
                } else {
                    self.create_worktree(*spec, split);
                }
            }
            (Pending::PreCreate(spec, split), Err(_)) => self.create_worktree(*spec, split),
            (Pending::Branches(w), Ok(Reply::Branches { names })) => {
                if names.is_empty() {
                    self.toast("no branch to check out: every one has a worktree");
                } else {
                    let items = names
                        .into_iter()
                        .map(|b| Item {
                            label: b.clone(),
                            detail: "check it out in a new worktree".into(),
                            key: None,
                            target: Target::Path(b.into()),
                        })
                        .collect();
                    self.overlay = Some(Overlay::Picker {
                        palette: Palette::new("On which branch?", items),
                        purpose: Purpose::Branch(*w),
                    });
                }
            }
            (Pending::Removed(_) | Pending::Forget(_), Ok(Reply::Removed { notes })) => {
                self.toast(notes.join(" · "))
            }
            (Pending::Removed(id), Err(e))
                if e.fix.as_ref().is_some_and(|f| f.again == ptyro_core::error::Again::Force) =>
            {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "{}\n\ny: remove it anyway ({}) · n: keep it",
                        e.message,
                        ptyro_core::removal::FORCED
                    ),
                    action: Confirmed::RemoveWorktree { id, force: true },
                });
            }
            (Pending::Gc, Ok(Reply::Gc { entries, scratch })) => {
                if entries.is_empty() && scratch.is_empty() {
                    self.toast("nothing stale: every worktree is in use");
                } else {
                    let mut items: Vec<Item> = entries
                        .iter()
                        .map(|e| Item {
                            label: e.worktree.qualified(),
                            detail: e
                                .size_label()
                                .into_iter()
                                .chain(e.reasons.iter().cloned())
                                .collect::<Vec<_>>()
                                .join(" · "),
                            key: None,
                            target: Target::Worktree(e.worktree.id.clone()),
                        })
                        .collect();
                    // Scratch shells' directories left behind (SPEC §23.8): ⏎ deletes, asked.
                    items.extend(scratch.iter().map(|l| Item {
                        label: format!(
                            "scratch {}",
                            l.path.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
                        ),
                        detail: format!(
                            "{} · {} files · left behind by a scratch shell, changed {} ago · ⏎ deletes it",
                            ptyro_core::model::human_bytes(l.bytes),
                            l.files,
                            crate::ui::ago(l.modified_ms)
                        ),
                        key: None,
                        target: Target::Path(l.path.clone()),
                    }));
                    self.overlay = Some(Overlay::Picker {
                        palette: Palette::new(
                            "Stale worktrees, biggest first   ⏎ remove (asks first; refuses if work would be lost) · C-k keep it (not offered again until it changes) · Esc: not now",
                            items,
                        ),
                        purpose: Purpose::Gc,
                    });
                }
            }
            (Pending::ProjectAdded(then), Ok(Reply::Project { info, notes })) => {
                upsert_by(&mut self.projects, info.clone(), |p| p.id.clone());
                if let Some(then) = then {
                    self.after_add = Some((info.id.clone(), then));
                    self.try_after_add();
                }
                let pinned = notes.iter().any(|n| n.starts_with("pinned to profile"));
                self.toast(format!("added {} {}", info.slug, notes.join(" · ")));
                if pinned && let Some(pin) = &info.pin {
                    self.overlay = Some(Overlay::Confirm {
                        text: format!(
                            "{} matches profile {pin}'s rules and is now pinned to it. Keep the pin? [Y/n]",
                            info.slug
                        ),
                        action: Confirmed::KeepPin(info.id.clone()),
                    });
                }
            }
            (Pending::Moved(_), Ok(Reply::Project { info, notes })) => {
                upsert_by(&mut self.projects, info, |p| p.id.clone());
                self.toast(notes.join(" · "));
            }
            (Pending::FirstRunRepos, Ok(Reply::Paths { paths })) => self.first_run_repos(paths),
            (Pending::Home, Ok(Reply::Paths { paths })) => self.show_home(paths),
            (Pending::Home, Err(_)) => self.show_home(Vec::new()),
            (Pending::HomeView, res) => self.home_got(res),
            (Pending::HomeStart, res) => self.home_started(res),
            (Pending::HomeActivity(session, filter), res) => {
                self.home_activity_got(session, filter, res)
            }
            (Pending::HomeStandup, res) => self.home_standup_got(res),
            (Pending::FleetAsk, res) => self.home_ask_got(res),
            (Pending::SecondOpinion(session), res) => self.home_opinion_got(session, res),
            (Pending::Discovered(then), Ok(Reply::Paths { paths })) => {
                self.open_add_project(paths, then)
            }
            (Pending::PaletteScripts(wt), Ok(Reply::Scripts { scripts })) => {
                let place = self.worktree(&wt).map(WorktreeInfo::qualified).unwrap_or_default();
                if let Some(Overlay::Picker { palette, purpose: Purpose::Palette }) =
                    &mut self.overlay
                {
                    palette.extend(scripts.names.iter().map(|n| Item {
                        label: format!("script {}", n.trim_start_matches("run:")),
                        detail: format!("run it in {place}"),
                        key: None,
                        target: Target::RunScript(wt.clone(), n.clone()),
                    }));
                }
            }
            (Pending::Scripts(wt), Ok(Reply::Scripts { scripts })) => {
                self.open_script_picker(wt, scripts)
            }
            (Pending::Spawned { .. } | Pending::Done(_), Err(e))
                if e.code == ErrorCode::UntrustedProject =>
            {
                self.toast_offer(
                    e.message,
                    true,
                    run_offer("review and trust them", "project.trust"),
                );
            }
            (Pending::Scrollback { pane, session, then }, Ok(Reply::Scrollback { doc })) => {
                if self.panes.get(&pane).is_some_and(|p| p.session == Some(session)) {
                    self.start_copy(pane, &doc, then)
                } else if let Some(p) = self.panes.get_mut(&pane) {
                    // The pane shows another session now.
                    p.loading = false;
                }
            }
            (Pending::DeepScrollback(pane, session), Ok(Reply::Scrollback { doc })) => {
                if let Some(c) = self
                    .panes
                    .get_mut(&pane)
                    .filter(|p| p.session == Some(session))
                    .and_then(|p| p.copy.as_mut())
                {
                    c.extend(&doc);
                    self.dirty = true;
                }
            }
            (Pending::Scrollback { pane, .. }, Err(e)) => {
                if let Some(p) = self.panes.get_mut(&pane) {
                    p.loading = false;
                }
                self.toast_err(e.message);
            }
            (Pending::PanelPin(id), res) => {
                let res = match res {
                    Ok(Reply::Project { info, .. }) => {
                        let pin = info.pin.clone();
                        upsert_by(&mut self.projects, info, |p| p.id.clone());
                        Ok(pin)
                    }
                    Ok(_) => Err("unexpected reply".to_owned()),
                    Err(e) => Err(e.message),
                };
                if let Some(Overlay::Settings(p)) = self.overlay.as_mut() {
                    p.pinned(&id, res);
                } else if let Err(e) = res {
                    self.toast_err(e);
                }
            }
            (Pending::WorkspaceRenamed(name), Ok(_)) => {
                self.workspace = name.clone();
                self.toast(format!("workspace {name}"));
            }
            (Pending::WorkspaceMade(name), Ok(reply)) => {
                // Known now, not when its event arrives: the sidebar shows it at once (UX3.3).
                if let Reply::Workspace { info } = reply {
                    upsert_by(&mut self.workspaces, info, |w| w.id.clone());
                }
                self.toast(format!("workspace {name} created"));
                self.switch_workspace(name);
            }
            // A retried refusal's reply says what it did (SPEC §6.6): its notes, not the label.
            (Pending::Done(_), Ok(Reply::Removed { notes })) if !notes.is_empty() => {
                self.toast(notes.join(" · "))
            }
            (Pending::Done(msg), Ok(_)) => {
                if !msg.is_empty() {
                    self.toast(msg);
                }
            }
            (Pending::Saved, Ok(_)) => {}
            (Pending::Again(wt), Ok(Reply::LastLaunch { launch })) => {
                if self.again_for.as_ref() == Some(&wt) {
                    self.again = launch.map(|l| (wt, l));
                    self.dirty = true;
                }
            }
            // Only a label: a worktree still being made says so elsewhere.
            (Pending::Again(_), Err(_)) => {}
            // A refusal's way through (SPEC §6.6), else what its words suggest.
            (_, Err(e)) => match (self.retry.take(), &e.fix) {
                (Some(req), Some(fix)) => {
                    let label = fix.label.to_lowercase();
                    let offer = Offer { label: label.clone(), then: Then::Send(req, label) };
                    self.toast_offer(e.message, true, offer)
                }
                _ => match offer_for(&e.message) {
                    Some(offer) => self.toast_offer(e.message, true, offer),
                    None => self.toast_err(e.message),
                },
            },
            _ => {}
        }
    }

    // ── showing sessions ────────────────────────────────────────────────────

    /// Show `id`: in a new split when one is asked for, else without a split (UX3.1, `place`):
    /// where it shows already, in the kept layout that has it, or full sized (the split it
    /// replaces is kept). For something new: a session just started, a tool.
    pub fn show(&mut self, id: SessionId, split: Option<Dir>) {
        self.show_in(id, split, false);
    }

    /// Show a session you picked (the sidebar, `/`, `1`–`9`, `j`/`k`): as [`Self::show`], but
    /// in a split it takes the focused pane instead of the whole screen (`place_picked`).
    pub fn pick(&mut self, id: SessionId) {
        self.show_in(id, None, true);
    }

    fn show_in(&mut self, id: SessionId, split: Option<Dir>, picked: bool) {
        // A session shown takes the place of the Library or Home, which `session.last` brings
        // back; shown from the panes, it ends a way back to them.
        if self.over.is_some() {
            self.set_over_aside();
        } else {
            self.drop_over_aside();
        }
        let pane = match split {
            // The drawer hangs from its host: splitting it would nest a pane inside it.
            Some(_) if self.drawer.is_some_and(|d| d.pane == self.focused) => {
                self.toast_err("the drawer can't be split: focus another pane first");
                return;
            }
            Some(dir) => match self.layout.split(self.focused, dir) {
                Some(p) => {
                    self.panes.insert(p, PaneState::default());
                    self.zoom = false;
                    p
                }
                // Not shown in the pane that has a session already: that one stays as it is.
                None => {
                    self.toast_err(format!(
                        "at most {} panes: close one to open another (it is in the sidebar)",
                        crate::layout::MAX_PANES
                    ));
                    return;
                }
            },
            None if picked => self.place_picked(id),
            None => self.place(id),
        };
        let p = self.panes.entry(pane).or_default();
        if p.session != Some(id) {
            // (An empty pane keeps the way back it was given: the session before a split went.)
            p.last = p.session.or(p.last).filter(|l| *l != id);
            p.session = Some(id);
            p.copy = None;
        }
        self.focused = pane;
        self.focus = Focus::Pane;
        self.sidebar_zoom = false;
        // A session from another workspace brings its workspace along.
        if let Some(s) = self.session(id).cloned()
            && !self.ordered().contains(&id)
        {
            let ws = self.home_of(&s);
            if ws != self.workspace {
                self.workspace = ws;
            }
        }
        self.reveal(id);
        self.view_changed();
    }

    fn cycle(&mut self, step: isize) {
        let ordered = self.ordered();
        if ordered.is_empty() {
            return;
        }
        let n = ordered.len() as isize;
        let cur = self.focused_session().and_then(|id| ordered.iter().position(|s| *s == id));
        let next = cur.map_or(0, |c| ((c as isize + step).rem_euclid(n)) as usize);
        self.pick(ordered[next]);
    }

    /// Move the sidebar selection, skipping group labels.
    fn nav_move(&mut self, to: usize) {
        let rows = self.rows();
        if rows.is_empty() {
            return;
        }
        let to = to.min(rows.len() - 1);
        let forward = to >= self.sel_index(&rows);
        let mut i = to;
        while !rows[i].selectable() {
            i = if forward { i + 1 } else { i.wrapping_sub(1) };
            if i >= rows.len() {
                return;
            }
        }
        self.set_sel(&rows, i);
    }

    /// The selected row's index in `rows`: where it is now, else the nearest selectable row to
    /// where it was.
    pub fn sel_index(&self, rows: &[Row]) -> usize {
        anchor_index(rows, self.sidebar_row.as_ref(), self.sidebar_sel)
    }

    pub(crate) fn selected_row(&self) -> Option<Row> {
        let rows = self.rows();
        rows.get(self.sel_index(&rows)).cloned()
    }

    pub(crate) fn set_sel(&mut self, rows: &[Row], i: usize) {
        self.sidebar_sel = i;
        self.sidebar_row = rows.get(i).cloned();
        if self.focus == Focus::Sidebar
            && let Some(w) = tree::Inputs::workspace_of(rows, i)
        {
            self.enter_workspace(w);
        }
    }

    /// The workspace you're in (MM1.B: all are on screen at once) is the selected row's in the
    /// sidebar, else the focused session's: what `n`, quick new, the status bar and new
    /// workspace-wide things go by.
    pub(crate) fn enter_workspace(&mut self, w: String) {
        if w != self.workspace {
            self.workspace = w;
            self.view_dirty_since.get_or_insert_with(Instant::now);
            self.refresh_again();
        }
    }

    /// After the focus moved to a pane: its session's workspace.
    fn follow_focused_workspace(&mut self) {
        if self.focus == Focus::Pane
            && let Some(s) = self.focused_session().and_then(|id| self.session(id))
        {
            let w = self.tree().home(s);
            self.enter_workspace(w);
        }
    }

    // ── terminal input ──────────────────────────────────────────────────────

    pub fn on_key(&mut self, ck: &crossterm::event::KeyEvent) {
        // Not every key goes through `run` (the Library's, an overlay's pick): whatever it shows
        // tucks the drawer away too.
        let before = self.quick_stance();
        self.key_event(ck);
        self.tuck_away(before);
    }

    fn key_event(&mut self, ck: &crossterm::event::KeyEvent) {
        self.last_input = Instant::now();
        self.dirty = true;
        let Some(key) = crate::keys::key(ck) else { return };
        if key.kind == ptyro_core::input::KeyKind::Release {
            // Releases only matter to the program (kitty REPORT_EVENT_TYPES).
            if self.overlay.is_none()
                && !self.prefix
                && self.focus == Focus::Pane
                && !self.in_copy()
            {
                self.forward(InputEvent::Key { key });
            }
            return;
        }
        self.learn_alt(key);
        if self.first_run.is_some() && !self.prefix && !self.keymap.is_prefix(key) {
            self.first_run_key(key);
            return;
        }
        if self.overlay.is_some() {
            // The prefix always works: it closes whatever is open and starts a command.
            if self.keymap.is_prefix(key)
                && !matches!(self.overlay, Some(Overlay::Prompt { .. } | Overlay::Form(_)))
            {
                self.overlay = None;
                self.start_prefix(key);
                return;
            }
            // A prefix still waiting when the overlay came up (a dialog an event opened) must
            // not turn the overlay's closing key into a command afterwards.
            self.prefix = false;
            self.overlay_key(key);
            return;
        }
        // The Library or Home has the keyboard while the panes have focus (the sidebar keeps its
        // own).
        if self.over.is_some() && !self.prefix && self.focus == Focus::Pane && !self.full_view() {
            if self.keymap.is_prefix(key) {
                self.start_prefix(key);
            } else if let Some(cmd) = self.keymap.lookup(Table::Global, key).cloned() {
                // Global keys (`Alt-1`…, shells) mean anywhere, a search being typed included.
                self.run(&cmd);
            } else {
                self.over_key(key);
            }
            return;
        }
        if self.prefix {
            self.prefix = false;
            match self.keymap.lookup(Table::Prefix, key).cloned() {
                Some(cmd) => self.run(&cmd),
                None if key.code == KeyCode::Esc => {}
                None => self.toast_offer(
                    format!(
                        "{} {}: not bound",
                        ptyro_core::config::key_label(&self.keymap.prefix),
                        ptyro_core::config::key_label(&keymap::normalize(key))
                    ),
                    false,
                    run_offer("list the keys", "help"),
                ),
            }
            return;
        }
        if self.keymap.is_prefix(key) {
            self.start_prefix(key);
            return;
        }
        if let Some(cmd) = self.keymap.lookup(Table::Global, key).cloned() {
            self.run(&cmd);
            return;
        }
        // (With the sidebar focused, the sidebar's keys: copy mode waits in its pane.)
        if self.focus == Focus::Pane && self.in_copy() {
            self.copy_key(key);
            return;
        }
        if self.focus == Focus::Sidebar {
            if let Some(cmd) = self.keymap.lookup(Table::Nav, key).cloned() {
                self.run(&cmd);
            }
            return;
        }
        // An exited pane offers Enter to restart; a dormant one, to resume.
        if let Some(id) = self.focused_session()
            && let Some(state) =
                self.session(id).map(|s| s.state.clone()).filter(|st| !st.is_live())
        {
            if key.code == KeyCode::Enter {
                let req = if state == ProcessState::Dormant {
                    Request::Resume { addr: id.full() }
                } else {
                    Request::Restart { addr: id.full() }
                };
                self.request(Pending::Done(String::new()), req);
            }
            return;
        }
        self.forward(InputEvent::Key { key });
    }

    /// A full-screen view (the first run) is drawn over the panes:
    /// the mouse and pastes are not for what is hidden under it.
    fn full_view(&self) -> bool {
        self.first_run.is_some()
    }

    pub fn on_paste(&mut self, text: String) {
        self.last_input = Instant::now();
        // Into the box that's open, new lines kept where it takes several (UX1.26); never on
        // to the session behind it.
        let lines = text.replace("\r\n", "\n").replace('\r', "\n");
        let flat = || lines.replace('\n', " ");
        let (full, copying) = (self.full_view(), self.in_copy());
        match &mut self.overlay {
            Some(Overlay::Prompt { text: t, kind, .. }) => {
                t.push_str(&if kind.multiline() { lines.clone() } else { flat() });
                *t = kind.fit(t);
            }
            Some(Overlay::Task { text: t, name, naming, .. }) => {
                if *naming {
                    let n = name.get_or_insert_with(String::new);
                    n.push_str(&flat());
                    *n = ptyro_core::names::typed(n);
                } else {
                    t.push_str(&lines);
                }
            }
            Some(Overlay::Peek { reply, .. }) => reply.push_str(&lines),
            Some(Overlay::Settings(p)) => p.paste(&text),
            Some(Overlay::Form(form)) => form.paste(&text),
            Some(Overlay::Picker { palette, .. }) => palette.paste(&text),
            Some(Overlay::Help { filter, scroll }) => {
                filter.push_str(&flat());
                *scroll = 0;
            }
            Some(_) => {}
            None if full => {}
            None if self.over.is_some() && self.focus == Focus::Pane => {
                self.over_paste(&lines);
                return;
            }
            None if copying => {}
            None => {
                self.forward(InputEvent::Paste { text });
                return;
            }
        }
        self.dirty = true;
    }

    pub fn on_focus(&mut self, gained: bool) {
        self.forward(InputEvent::Focus { gained });
        self.terminal_focused = gained;
        self.sync();
    }

    fn in_copy(&self) -> bool {
        self.panes.get(&self.focused).is_some_and(|p| p.copy.is_some())
    }

    /// Send input to the focused session (never in view-only mode).
    fn forward(&self, event: InputEvent) {
        if self.opts.view_only || self.focus != Focus::Pane {
            return;
        }
        if let Some(id) = self.focused_session()
            && self.session(id).is_some_and(|s| s.state.is_live())
        {
            self.send(ClientMsg::Input { session: id, event });
        }
    }

    pub fn on_resize(&mut self, w: u16, h: u16) {
        self.area = Rect::new(0, 0, w, h);
        self.sync();
    }

    // ── actions ─────────────────────────────────────────────────────────────

    pub fn run(&mut self, cmd: &Command) {
        let before = self.quick_stance();
        self.run_command(cmd);
        self.tuck_away(before);
    }

    fn run_command(&mut self, cmd: &Command) {
        self.dirty = true;
        let focused = self.focused_session();
        match cmd.action {
            "help" => self.overlay = Some(Overlay::Help { filter: String::new(), scroll: 0 }),
            "palette" => self.open_palette(),
            "app.detach" => self.quit = Some(AttachEnd::Detached),
            "app.quit" => self.confirm_quit(),
            "session.new" => self.open_task(None),
            "session.again" => self.quick_new(),
            "attention.next" => self.next_attention(),
            "peek" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    self.attention_order(false).first().copied().or(focused)
                };
                match target {
                    Some(id) => self.open_peek(id),
                    None => self.toast("nothing to peek at"),
                }
            }
            "session.tab" | "session.pane" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast("no session here");
                    return;
                };
                let place = if cmd.action == "session.pane" {
                    crate::tab::Place::Pane
                } else {
                    crate::tab::Place::Tab
                };
                match crate::tab::open(place, &id.full(), self.connect.remote.as_deref()) {
                    Ok(said) => self.toast(said),
                    Err(e) => self.toast_err(e),
                }
            }
            "session.resume" | "session.hibernate" | "session.explain" | "session.mute"
            | "session.private" => {
                let target = if self.focus == Focus::Sidebar {
                    self.selected_row().and_then(|r| r.session())
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast_offer(
                        "no session here",
                        false,
                        run_offer("start one", "session.new"),
                    );
                    return;
                };
                let addr = id.full();
                match cmd.action {
                    "session.resume" => {
                        self.request(Pending::Done("resumed".into()), Request::Resume { addr })
                    }
                    "session.hibernate" => self
                        .request(Pending::Done("hibernated".into()), Request::Hibernate { addr }),
                    "session.mute" => self.request(
                        Pending::Done("notifications muted for 1h".into()),
                        Request::Mute { target: addr, minutes: Some(60), unmute: false },
                    ),
                    // The daemon asks first, in its words (`kb forget --session`, §25.7a).
                    "session.private" => {
                        let req = Request::KbForget {
                            addrs: Vec::new(),
                            query: None,
                            confirmed: false,
                            session: Some(addr),
                        };
                        let done = Pending::Done("private: nothing of it is kept".into());
                        self.request(Pending::Confirm(Box::new(req.clone()), Box::new(done)), req);
                    }
                    _ => self.request(Pending::Explain(id), Request::StatusExplain { addr }),
                }
            }
            "notify.test" => self.request(Pending::Done(String::new()), Request::NotifyTest),
            "session.command" => {
                let (project, worktree) = self.context();
                self.prompt_command(Wizard { project, worktree, ..Wizard::default() });
            }
            "worktree.new" => {
                let (project, _) = self.context();
                match project {
                    // Every option on one form, a free name already in it (SPEC §11.5a).
                    Some(project) => {
                        let name = Some(self.free_worktree_name(&project, None));
                        self.open_session_form(Wizard {
                            project: Some(project),
                            name,
                            ..Wizard::default()
                        });
                    }
                    None => self.pick_project(Some(AfterAdd::Run("worktree.new"))),
                }
            }
            "workspace.switch" => self.open_workspaces(),
            "worktree.open" => match self.context().1 {
                Some(wt) => self.open_editors(wt),
                None => self.pick_project(Some(AfterAdd::Run("worktree.open"))),
            },
            "script.run" => match self.context().1 {
                Some(wt) => self.run_script(wt, None),
                None => self.pick_project(Some(AfterAdd::Run("script.run"))),
            },
            "script.pick" => match self.context().1 {
                Some(wt) => {
                    let addr =
                        self.worktree(&wt).map_or_else(|| wt.clone(), WorktreeInfo::qualified);
                    let project = self.worktree(&wt).map(|w| w.project.clone()).unwrap_or_default();
                    self.request(
                        Pending::Scripts(wt),
                        Request::ProjectScripts { addr: project, worktree: Some(addr) },
                    );
                }
                None => self.pick_project(Some(AfterAdd::Run("script.pick"))),
            },
            "project.add" => self.pick_project(None),
            "project.clone" => self.clone_repo(String::new()),
            "project.trust" => match self.context().0 {
                Some(p) => self.request(
                    Pending::TrustDialog(AfterTrust::Nothing),
                    Request::ProjectScripts { addr: p, worktree: None },
                ),
                None => self.pick_project(Some(AfterAdd::Run("project.trust"))),
            },
            "worktree.gc" => self.request(Pending::Gc, Request::Gc),
            "shell.new" => self.new_shell(),
            // SHELLS (SPEC §23.6).
            "shells.go" => match cmd.number() {
                Some(n) if n > 0 => self.shells_go(n as u32),
                _ => self.shells_menu(),
            },
            "shells.new" => self.shells_new(None, false),
            "shells.menu" => self.shells_menu(),
            a if a.starts_with("shells.") => self.shells_action(a),
            a if a.starts_with("machine.") => self.machine_action(a),
            "shell.here" | "shell.drawer" | "shell.pane" => {
                // A quick terminal row is that one; anything else is where you are.
                let want = match (self.focus, self.selected_row()) {
                    (Focus::Sidebar, Some(Row::Quick(id))) => Some(id),
                    _ => None,
                };
                // It belongs to a worktree (UX3.4): with none here, pick a project, then go on.
                if want.is_none() && self.context().1.is_none() {
                    self.pick_project(Some(AfterAdd::Run(cmd.action)));
                    return;
                }
                if cmd.action == "shell.here" {
                    self.toggle_quick(want, None, None);
                    return;
                }
                let style = if cmd.action == "shell.pane" {
                    ptyro_core::config::ShellStyle::Pane
                } else {
                    ptyro_core::config::ShellStyle::Drawer
                };
                self.toggle_quick_as(style, want, None, None);
            }
            "worktree.remove" => match self.context().1.and_then(|w| self.worktree(&w).cloned()) {
                Some(w) if w.is_root => self.toast("that's the main checkout; it can't be removed"),
                Some(w) => self.confirm_remove(&w),
                None => self.toast("not in a worktree"),
            },
            "session.next" => self.cycle(1),
            "session.prev" => self.cycle(-1),
            "session.focus" => {
                let n = cmd.number().unwrap_or(1);
                match self.numbered().get(n.saturating_sub(1)) {
                    Some(id) => self.pick(*id),
                    None => self.toast(format!("no session {n}")),
                }
            }
            "session.find" => self.open_finder("Show session", Purpose::Show, false),
            // Back and forth: from the Library or Home to the session under it, and back; else
            // the previous session here.
            "session.last" => {
                if self.over.is_some() && !self.full_view() {
                    self.set_over_aside();
                    self.focus = Focus::Pane;
                } else if !self.bring_over_back() && !self.go_back() {
                    self.toast("no previous session in this pane");
                }
            }
            "session.stop"
            | "session.kill"
            | "session.remove"
            | "session.restart"
            | "session.rename"
            | "session.take_control" => {
                // An offer names its session: it acts on that one, wherever the selection went.
                if let Some(id) = cmd.arg.as_deref().and_then(|a| a.parse().ok()) {
                    return self.session_action(cmd.action, id);
                }
                // With the Library or Home over the panes, they never mean the hidden session.
                if self.focus == Focus::Pane && self.over.is_some() {
                    let back = self.keymap.key_for("session.last").unwrap_or_default();
                    let what = match self.over {
                        Some(crate::over::Over::Library(_)) => "Library",
                        _ => "Home screen",
                    };
                    return self.toast(format!(
                        "that's a session's: the {what} covers it ({back} shows the session)"
                    ));
                }
                let target = if self.focus == Focus::Sidebar {
                    match self.selected_row() {
                        Some(Row::Session(id) | Row::Quick(id)) => Some(id),
                        Some(Row::Worktree(w)) if cmd.action == "session.stop" => {
                            if let Some(w) = self.worktree(&w).cloned().filter(|w| !w.is_root) {
                                self.confirm_remove(&w);
                            }
                            return;
                        }
                        _ => None,
                    }
                } else {
                    focused
                };
                let Some(id) = target else {
                    self.toast_offer(
                        "no session here",
                        false,
                        run_offer("start one", "session.new"),
                    );
                    return;
                };
                self.session_action(cmd.action, id);
            }
            "prefix.send" => {
                let key = self.prefix_key.unwrap_or(self.keymap.prefix);
                self.forward(InputEvent::Key { key });
            }
            "focus.toggle" if self.sidebar_zoom => {
                self.sidebar_zoom = false;
                self.focus = Focus::Pane;
            }
            "focus.toggle" => {
                self.focus = match self.focus {
                    Focus::Pane if self.sidebar_area().is_some() => {
                        let rows = self.rows();
                        if let Some(i) =
                            focused.and_then(|id| rows.iter().position(|r| *r == Row::Session(id)))
                        {
                            self.set_sel(&rows, i);
                        }
                        Focus::Sidebar
                    }
                    Focus::Pane => {
                        if !self.sidebar {
                            self.toast_offer(
                                "the sidebar is hidden",
                                false,
                                run_offer("show it", "sidebar.toggle"),
                            );
                        } else if self.zoom {
                            self.toast("the sidebar is hidden while a pane is zoomed");
                        } else {
                            self.toast("the terminal is too narrow for the sidebar");
                        }
                        Focus::Pane
                    }
                    Focus::Sidebar => Focus::Pane,
                };
            }
            "row.menu"
                if matches!(self.over, Some(crate::over::Over::Library(_)))
                    && self.focus == Focus::Pane =>
            {
                self.library_menu()
            }
            "row.menu" => self.open_row_menu(),
            "home" => self.toggle_home(),
            "home.add" => self.open_home(),
            "home.restore" => {
                self.request(
                    Pending::HomeView,
                    Request::Home { trail: None, dismiss: None, restore: true, here: true },
                );
                self.toast("everything put away on home is back");
            }
            "home.layout" => self.home_toggle_layout(),
            "home.refresh_brief" => self.home_refresh_brief(),
            "home.standup" => self.home_toggle_standup(),
            "home.ask" => self.home_open_ask(),
            "home.opinion" => self.home_second_opinion(),
            "app.about" => self.open_about(),
            a if a.starts_with("kb.") => self.library_action(a),
            "health" => self.open_health(),
            "daemon.logs" => self.run_cli(&["daemon".into(), "logs".into(), "-f".into()]),
            "daemon.status" => self.run_cli(&["daemon".into(), "status".into()]),
            // Asked, as the web asks, in the same words (`removal::DAEMON_RESTART`).
            "daemon.restart" => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Restart the daemon? {} [y/N]",
                        ptyro_core::removal::DAEMON_RESTART
                    ),
                    action: Confirmed::RestartDaemon,
                });
            }
            "daemon.upgrade" => self.run_cli(&["daemon".into(), "upgrade".into()]),
            "daemon.service" => self.run_cli(&["daemon".into(), "install-service".into()]),
            "daemon.unservice" => self.run_cli(&["daemon".into(), "uninstall-service".into()]),
            "doctor" => self.run_cli(&["doctor".into()]),
            "first.run" => self.open_first_run(),
            // With names: those ticked (a message's offer, BOOT9).
            "app.setup" => self.open_setup(
                cmd.arg.as_deref().map(|a| a.split_whitespace().map(str::to_owned).collect()),
            ),
            "app.update" => self.update_agents(
                cmd.arg.as_deref().unwrap_or("").split_whitespace().map(str::to_owned).collect(),
            ),
            "toast.act" => match self.toast.take().and_then(|t| t.offer) {
                Some(Offer { then: Then::Run(cmd), .. }) => self.run(&cmd),
                Some(Offer { then: Then::Send(req, done), .. }) => {
                    // A refusal's "Stop and remove" asks as Stop and remove does (SPEC §7.3).
                    let stop_remove = match &*req {
                        Request::Remove { addr, stop: true } => {
                            self.sessions.iter().find(|s| s.id.full() == *addr).map(|s| s.id)
                        }
                        _ => None,
                    };
                    match stop_remove {
                        Some(id) => self.ask_end(Confirmed::StopRemove(id)),
                        None => self.request(Pending::Done(done), *req),
                    }
                }
                Some(Offer { then: Then::Edit(path), .. }) => self.edit_file(path, None),
                Some(Offer { then: Then::Set { key, value, done }, .. }) => {
                    self.set_config(&key, &value, &done)
                }
                None => self.toast("nothing to undo or fix right now"),
            },
            "sidebar.wider" => self.set_sidebar_width(self.sidebar_width + 1),
            "sidebar.narrower" => self.set_sidebar_width(self.sidebar_width.saturating_sub(1)),
            "sidebar.zoom" => {
                self.sidebar_zoom = !self.sidebar_zoom;
                if self.sidebar_zoom {
                    let rows = self.rows();
                    if let Some(i) = self
                        .focused_session()
                        .and_then(|id| rows.iter().position(|r| *r == Row::Session(id)))
                    {
                        self.set_sel(&rows, i);
                    }
                    self.focus = Focus::Sidebar;
                } else {
                    self.focus = Focus::Pane;
                }
            }
            "sidebar.fold_all" => self.fold_all(),
            "sidebar.filter" => self.set_show(self.show.next()),
            "sidebar.show_all" => self.set_show(Show::All),
            "sidebar.show_running" => self.set_show(Show::Running),
            "sidebar.show_active" => self.set_show(Show::Active),
            "sidebar.tab_next" => self.cycle_tab(1),
            "sidebar.tab_prev" => self.cycle_tab(-1),
            "sidebar.tab_all" if !ptyro_core::scope::drawn(&self.tabs()) => self.toast(NO_TABS),
            "sidebar.tab_all" => self.set_scope(None),
            "sidebar.toggle" => {
                self.sidebar = !self.sidebar;
                if !self.sidebar {
                    self.focus = Focus::Pane;
                }
                self.view_changed();
            }
            "pane.split_right" => self.open_split_picker(Dir::Right),
            "pane.split_down" => self.open_split_picker(Dir::Down),
            "pane.close" => {
                if self.close_pane(self.focused) {
                    self.view_changed();
                } else {
                    self.toast("this is the only pane");
                }
            }
            "pane.zoom" => {
                if self.layout.panes().len() > 1 || self.zoom {
                    self.zoom = !self.zoom;
                    self.view_changed();
                } else {
                    self.toast("nothing to zoom: only one pane");
                }
            }
            "pane.next" | "pane.prev" => {
                let panes = self.layout.panes();
                if let Some(i) = panes.iter().position(|p| *p == self.focused) {
                    let n = panes.len();
                    let j = if cmd.action == "pane.next" { (i + 1) % n } else { (i + n - 1) % n };
                    self.focus_pane(panes[j]);
                }
            }
            "pane.left" | "pane.right" | "pane.up" | "pane.down" => {
                let toward = match cmd.action {
                    "pane.left" => Toward::Left,
                    "pane.right" => Toward::Right,
                    "pane.up" => Toward::Up,
                    _ => Toward::Down,
                };
                if let Some(p) = self.layout.neighbor(self.main_area(), self.focused, toward) {
                    self.focus_pane(p);
                }
            }
            "pane.wider" | "pane.narrower" | "pane.taller" | "pane.shorter" => {
                let (dir, delta) = match cmd.action {
                    "pane.wider" => (Dir::Right, 4),
                    "pane.narrower" => (Dir::Right, -4),
                    "pane.taller" => (Dir::Down, 2),
                    _ => (Dir::Down, -2),
                };
                if self.layout.resize(self.main_area(), self.focused, dir, delta) {
                    self.view_changed();
                } else {
                    self.toast("no split in that direction");
                }
            }
            "copy.enter" => self.enter_copy(CopyStart::Keys { page_up: false }),
            "copy.page_up" => self.enter_copy(CopyStart::Keys { page_up: true }),
            "paste.buffer" => match self.buffer.clone() {
                Some(text) => {
                    self.forward(InputEvent::Paste { text });
                    if let Some(note) = self.newer_on_clipboard() {
                        self.toast(note);
                    }
                }
                None if self.program_copy.is_some() && self.clipboard_may_work() => {
                    let name = self.program_copy.as_ref().map_or("", |(n, _)| n.as_str());
                    self.toast(format!(
                        "nothing of yours to paste: {name}'s copy went to your clipboard; paste it \
                         with your terminal's paste ({PASTE_KEYS})"
                    ));
                }
                None => self.toast_offer(
                    "nothing yanked yet",
                    false,
                    Offer {
                        label: "copy something".into(),
                        then: Then::Run(Command { action: "copy.enter", arg: None }),
                    },
                ),
            },
            "view.redraw" => {
                for id in self.subscribed.drain().collect::<Vec<_>>() {
                    self.send(ClientMsg::Unsubscribe { session: id });
                    self.sizes.remove(&id);
                }
                self.sync();
            }
            "config.panel" => self.open_settings(cmd.arg.as_deref()),
            "config.edit" => {
                let argv = vec![self.daemon_ptyro(), "config".into(), "edit".into()];
                self.spawn_tool(argv, None, true);
                if self.connect.remote.is_some() {
                    self.toast(self.daemon_file_note());
                }
            }
            "nav.down" | "nav.up" | "nav.top" | "nav.bottom" => {
                let rows = self.rows();
                let (n, cur) = (rows.len(), self.sel_index(&rows));
                if n > 0 {
                    let to = match cmd.action {
                        "nav.down" => (cur + 1).min(n - 1),
                        "nav.up" => cur.saturating_sub(1),
                        "nav.top" => 0,
                        _ => n - 1,
                    };
                    self.nav_move(to);
                }
            }
            "nav.select" => match self.selected_row() {
                Some(Row::Session(id)) => {
                    match self.marked.iter().position(|m| *m == id) {
                        Some(i) => {
                            self.marked.remove(i);
                        }
                        None => self.marked.push(id),
                    }
                    if !self.marked.is_empty() {
                        let key = self.keymap.key_for("broadcast").unwrap_or_else(|| "b".into());
                        self.toast(format!(
                            "{} marked: b (or {key}) broadcasts to them",
                            self.marked.len()
                        ));
                    }
                }
                _ => self.run(&Command { action: "nav.open", arg: None }),
            },
            "broadcast" => {
                self.marked
                    .retain(|id| self.sessions.iter().any(|s| s.id == *id && s.state.is_live()));
                if self.marked.is_empty() {
                    self.toast_offer(
                        "mark sessions with Space in the sidebar first",
                        false,
                        run_offer("go to the sidebar", "focus.toggle"),
                    );
                    return;
                }
                let names: Vec<String> = self
                    .marked
                    .iter()
                    .filter_map(|id| self.session(*id).map(|s| s.name.clone()))
                    .collect();
                self.overlay = Some(Overlay::Prompt {
                    title: format!("Broadcast to {}", names.join(", ")),
                    text: String::new(),
                    kind: PromptKind::Broadcast(self.marked.clone()),
                });
            }
            "nav.open" | "nav.collapse" | "nav.expand" => match self.selected_row() {
                Some(Row::Session(id)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.pick(id)
                }
                Some(Row::Quick(id)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.toggle_quick(Some(id), None, None);
                }
                Some(Row::ShellNew(_)) if cmd.action == "nav.open" => {
                    self.sidebar_zoom = false;
                    self.shells_new(None, false);
                }
                // A workspace, project, worktree or SHELLS heading: ⏎ (and Space) fold it, h/l
                // close and open it.
                Some(r) if r.fold_key().is_some() => {
                    let key = r.fold_key().unwrap_or_default();
                    let collapse = match cmd.action {
                        "nav.collapse" => true,
                        "nav.expand" => false,
                        _ => !self.collapsed.contains(&key),
                    };
                    self.fold_by_hand(key, collapse);
                }
                _ => {}
            },
            other if crate::cli_actions::template(other).is_some() => self.start_cli(other),
            other => self.native_extra(other),
        }
    }

    /// The sidebar's width, kept within 12–80 and leaving the panes at least 21 columns, saved
    /// with the workspace's view (UX1.7, UX1.8).
    /// What the sidebar lists (the strip under its title), saved with the view. The sidebar is
    /// shown, so the change is seen; its selection stays on its row when that still shows.
    pub(crate) fn set_show(&mut self, show: Show) {
        self.show = show;
        self.sidebar = true;
        let n = self.sessions.iter().filter(|s| show.keeps(s)).count();
        self.toast(format!("sidebar: {} ({n})", show.label()));
        self.view_changed();
    }

    /// The tabs over the sidebar, after `all` (SPEC §11.2k): each machine and profile in use.
    pub fn tabs(&self) -> Vec<Tab> {
        if let Some(tabs) = self.tabs_frame.borrow().as_ref() {
            return tabs.clone();
        }
        let here = self.machine.as_deref().unwrap_or("this machine");
        ptyro_core::scope::tabs(&self.workspaces, &self.sessions, here)
    }

    /// The tab in effect: the one picked while it is a tab and the strip is drawn, else `None`
    /// (`all`). The pick itself stays, so a linked machine's tab comes back with its mirror.
    pub(crate) fn scope_shown(&self) -> Option<&Scope> {
        let picked = self.scope.as_ref()?;
        ptyro_core::scope::resolve(Some(picked), &self.tabs()).is_some().then_some(picked)
    }

    /// Pick a tab (`None`: `all`), saved with the view. The sidebar is shown, so the change is
    /// seen, as with the filter. A reveal still waiting for its row no longer switches tab.
    pub(crate) fn set_scope(&mut self, scope: Option<Scope>) {
        let label = scope_label(&self.tabs(), scope.as_ref());
        self.scope = scope;
        self.sidebar = true;
        if let Some(r) = &mut self.revealing {
            r.2 = false;
        }
        self.toast(format!("sidebar: {label}"));
        self.scope_changed();
    }

    /// After the tab changed: the sidebar's selection on a row the tab shows, so the workspace
    /// you're in is one of its; then the view is saved.
    fn scope_changed(&mut self) {
        if self.focus == Focus::Sidebar {
            let rows = self.rows();
            let i = self.sel_index(&rows);
            self.set_sel(&rows, i);
        }
        self.view_changed();
    }

    /// The next or previous tab from the one in effect, `all` among them, round.
    fn cycle_tab(&mut self, step: isize) {
        let tabs = self.tabs();
        if !ptyro_core::scope::drawn(&tabs) {
            self.toast(NO_TABS);
            return;
        }
        let shown = self.scope_shown().cloned();
        let every: Vec<Option<Scope>> =
            std::iter::once(None).chain(tabs.into_iter().map(|t| Some(t.scope))).collect();
        let cur = every.iter().position(|s| *s == shown).unwrap_or(0);
        let next = (cur as isize + step).rem_euclid(every.len() as isize) as usize;
        self.set_scope(every[next].clone());
    }

    /// The wheel over the strip: a tab per turn, not one per event of a trackpad's flick.
    fn wheel_tab(&mut self, step: isize) {
        if self.tab_wheel_at.is_some_and(|t| t.elapsed() < TAB_WHEEL_GAP) {
            return;
        }
        self.tab_wheel_at = Some(Instant::now());
        self.cycle_tab(step);
    }

    /// Going to something outside the tab (SPEC §11.2k): the tab `to` when it is one, else
    /// `all`, said in a short message. Nothing changes under `all`, or when `to` is the tab.
    pub(crate) fn follow_tab(&mut self, to: Option<Scope>) {
        let shown = self.scope_shown().cloned();
        if shown.is_none() || shown == to {
            return;
        }
        let tabs = self.tabs();
        self.scope = ptyro_core::scope::resolve(to.as_ref(), &tabs);
        self.toast(format!("showing {}", scope_label(&tabs, self.scope.as_ref())));
        self.scope_changed();
    }

    /// A session going on screen that the tab doesn't list: its own tab. A quick terminal goes
    /// with its worktree, so it moves nothing; nor does one the filter hides anyway.
    pub(crate) fn follow_tab_to_session(&mut self, id: SessionId) {
        let shown = self.scope_shown();
        let to = self
            .session(id)
            .filter(|s| !s.quick && self.show.keeps(s))
            .filter(|s| shown.is_some_and(|t| !t.keeps_session(s)))
            .map(Scope::of);
        if let Some(to) = to {
            self.follow_tab(Some(to));
        }
    }

    /// The sidebar's rows with `row` among them: under a tab that doesn't list it, the tab of
    /// the workspace it is in (where it shows whole), else `all`. When the filter hides it
    /// anyway, the tab stays.
    pub(crate) fn rows_with(&mut self, row: &Row) -> Vec<Row> {
        let rows = self.rows();
        if self.scope_shown().is_none() || rows.contains(row) {
            return rows;
        }
        let project = match row {
            Row::Project(p) => Some(p.clone()),
            Row::Worktree(w) => self.worktree(w).map(|w| w.project.clone()),
            _ => None,
        };
        let own = self
            .workspaces
            .iter()
            .find(|w| match (row, &project) {
                (Row::Workspace(name), _) => w.name == *name,
                (_, Some(p)) => w.projects.contains(p),
                _ => false,
            })
            .map(Scope::of_workspace);
        let lists =
            |scope: Option<&Scope>| tree::Inputs { scope, ..self.tree() }.rows().contains(row);
        let to = match own {
            Some(own) if lists(Some(&own)) => Some(own),
            _ if lists(None) => None,
            _ => return rows,
        };
        self.follow_tab(to);
        self.rows()
    }

    /// A click on the tab strip at column `col` of a sidebar `width` wide: the tab there, or
    /// the next one out of sight on a `‹` / `›`.
    pub(crate) fn tab_click(&mut self, col: u16, width: u16) {
        let Some(strip) = crate::ui::tab_strip(self, width) else { return };
        if strip.left == Some(col) {
            self.cycle_tab(-1);
        } else if strip.right == Some(col) {
            self.cycle_tab(1);
        } else if let Some(c) = strip.chips.into_iter().find(|c| (c.from..c.to).contains(&col)) {
            self.set_scope(c.scope);
        }
    }

    /// Fold or open one row the user picked. A change of their own makes the layout `Z` saved
    /// stale, so the next `Z` saves this one instead (opening a workspace to show a session
    /// doesn't: that is ptyro's, not theirs).
    fn fold_by_hand(&mut self, key: String, collapse: bool) {
        self.folded_before = None;
        if collapse {
            self.collapsed.insert(key);
        } else {
            self.collapsed.remove(&key);
        }
    }

    /// `Z` in the sidebar (`sidebar.fold_all`): fold every row that folds, so the sidebar is one
    /// line a workspace. Once every row on screen is folded, it puts back what was open before the
    /// first fold (with nothing saved, it opens the rows on screen); what arrived meanwhile under a
    /// folded row doesn't count, and opens with the rest. The selection moves to the row it folded
    /// into.
    fn fold_all(&mut self) {
        let before = self.rows();
        let shown: Vec<String> = before.iter().filter_map(Row::fold_key).collect();
        if shown.is_empty() {
            self.toast("nothing in the sidebar to fold");
            return;
        }
        let at = self.sel_index(&before);
        if shown.iter().all(|k| self.collapsed.contains(k)) {
            match self.folded_before.take() {
                Some(was) => {
                    self.collapsed = was;
                    self.toast("sidebar unfolded as it was");
                }
                // Folded by hand: open what shows, and keep the folds under it.
                None => {
                    for k in &shown {
                        self.collapsed.remove(k);
                    }
                    self.toast("sidebar unfolded");
                }
            }
        } else {
            // Folding again before it was unfolded (going to a session opened its workspace):
            // what was open before the first fold is still what comes back.
            if self.folded_before.is_none() {
                self.folded_before = Some(self.collapsed.clone());
            }
            self.collapsed.extend(self.tree().fold_keys());
            let again = self.keymap.key_in(Table::Nav, "sidebar.fold_all");
            self.toast(match again {
                Some(k) => format!("sidebar folded ({k} again unfolds it)"),
                None => "sidebar folded".to_owned(),
            });
        }
        // The row it was on, else the nearest one above it still shown: what it folded into.
        let rows = self.rows();
        let i = before
            .get(..=at.min(before.len().saturating_sub(1)))
            .unwrap_or_default()
            .iter()
            .rev()
            .find_map(|r| rows.iter().position(|x| x == r))
            .unwrap_or(0);
        self.set_sel(&rows, i);
    }

    fn set_sidebar_width(&mut self, width: u16) {
        let max = SIDEBAR_MAX.min(self.area.width.saturating_sub(22)).max(12);
        let w = width.clamp(12, max);
        if w != self.sidebar_width {
            self.sidebar_width = w;
            self.view_changed();
        }
    }

    fn focus_pane(&mut self, p: PaneId) {
        self.focused = p;
        self.focus = Focus::Pane;
        self.view_changed();
    }

    /// Stop, kill, or stop and remove a running session: `ui.confirm_kill` asks first, in the
    /// web's words (`removal::STOP`, `KILL`, `STOP_REMOVE`; SPEC §7.3).
    fn ask_end(&mut self, end: Confirmed) {
        let (verb, what, id) = match &end {
            Confirmed::Stop(id) => ("Stop", ptyro_core::removal::STOP, *id),
            Confirmed::Kill(id) => ("Kill", ptyro_core::removal::KILL, *id),
            Confirmed::StopRemove(id) => ("Stop and remove", ptyro_core::removal::STOP_REMOVE, *id),
            _ => return self.confirmed(end),
        };
        if !self.config.ui.confirm_kill {
            return self.confirmed(end);
        }
        let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
        self.overlay =
            Some(Overlay::Confirm { text: format!("{verb} {name}? {what} [y/N]"), action: end });
    }

    fn session_action(&mut self, action: &str, id: SessionId) {
        let Some(info) = self.session(id).cloned() else { return };
        let addr = id.full();
        match action {
            // `x` takes the row away: on an ended session it removes it (owner, 2026-11-10), a
            // dormant one asking first, as remove does.
            "session.stop" if !info.state.is_live() => self.session_action("session.remove", id),
            // Kill never forgets: an ended session isn't running, and remove is offered.
            "session.kill" if !info.state.is_live() => self.toast_offer(
                format!("{} isn't running", info.name),
                false,
                session_offer("remove it", "session.remove", id),
            ),
            // A dormant agent can still be resumed: forgetting it asks, as the CLI's rm does.
            "session.remove" if info.state == ProcessState::Dormant => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Remove the dormant session {}? {} [y/N]",
                        info.name,
                        ptyro_core::removal::DORMANT
                    ),
                    action: Confirmed::Remove(id),
                });
            }
            "session.remove" if !info.state.is_live() => self.confirmed(Confirmed::Remove(id)),
            "session.stop" => self.ask_end(Confirmed::Stop(id)),
            "session.kill" => self.ask_end(Confirmed::Kill(id)),
            "session.remove" => self.ask_end(Confirmed::StopRemove(id)),
            "session.restart" if info.state.is_live() => self.toast_offer(
                format!("{} is still running", info.name),
                false,
                session_offer("stop it", "session.stop", id),
            ),
            "session.restart" => self.request(
                Pending::Done(format!("restarted {}", info.name)),
                Request::Restart { addr },
            ),
            "session.rename" => {
                self.overlay = Some(Overlay::Prompt {
                    title: format!(
                        "Rename {}: its name, the address (C-t: its title, what people read)",
                        info.name
                    ),
                    text: bare(info.machine.as_deref(), &info.name).to_owned(),
                    kind: PromptKind::Rename(id),
                });
            }
            "session.take_control" => {
                if let Some(size) = self.sizes.get(&id).copied() {
                    self.send(ClientMsg::Resize { session: id, size });
                    // Input makes us the controller even when another client resized last.
                    self.send(ClientMsg::Input {
                        session: id,
                        event: InputEvent::Raw { bytes: Vec::new() },
                    });
                }
            }
            _ => {}
        }
    }

    /// A worktree's title prompt, filled with its title.
    fn open_retitle_worktree(&mut self, id: &str) {
        let Some(w) = self.worktree(id).cloned() else { return };
        self.overlay = Some(Overlay::Prompt {
            title: format!("Title of {}: what people read (empty clears it)", w.qualified()),
            text: w.title.clone().unwrap_or_default(),
            kind: PromptKind::RetitleWorktree(w.id.clone()),
        });
    }

    /// The title prompt (UX1.24), filled with the current title.
    fn open_retitle(&mut self, id: SessionId) {
        let Some(info) = self.session(id) else { return };
        let current = info.title.clone().filter(|t| info.window_title.as_ref() != Some(t));
        self.overlay = Some(Overlay::Prompt {
            title: format!("Title of {}: what people read (empty clears it)", info.name),
            text: current.unwrap_or_default(),
            kind: PromptKind::Retitle(id),
        });
    }

    pub(crate) fn client_env() -> BTreeMap<String, String> {
        ptyro_core::os::CLIENT_ENV
            .iter()
            .filter_map(|k| std::env::var(k).ok().map(|v| ((*k).to_owned(), v)))
            .collect()
    }

    /// "Here": the focused session's directory, else the TUI's own.
    pub(crate) fn here(&self) -> std::path::PathBuf {
        self.focused_session()
            .and_then(|id| self.session(id))
            .and_then(|s| s.live_cwd.clone().or_else(|| Some(s.cwd.clone())))
            .filter(|p| p.is_dir())
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_else(|| "/".into())
    }

    /// A spawn in the focused session's directory (or the current one).
    pub(crate) fn spawn(&mut self, argv: Vec<String>, split: Option<Dir>, name: Option<String>) {
        let spec = SpawnSpec { argv, cwd: self.here(), name, ..SpawnSpec::default() };
        self.spawn_spec(spec, split);
    }

    /// Send a spawn with this client's environment, size and workspace filled in.
    pub(crate) fn spawn_spec(&mut self, spec: SpawnSpec, split: Option<Dir>) {
        self.spawn_spec_as(spec, split, false);
    }

    /// `spawn_spec`; `back`: a tool whose screen goes back to what it replaced when it exits.
    pub(crate) fn spawn_spec_as(&mut self, mut spec: SpawnSpec, split: Option<Dir>, back: bool) {
        spec.env = Self::client_env();
        spec.size = spec
            .size
            .or_else(|| self.focused_session().and_then(|id| self.sizes.get(&id).copied()));
        spec.workspace = self.workspace_for(spec.worktree.as_deref(), None, spec.workspace);
        if spec.cwd.as_os_str().is_empty() {
            spec.cwd = std::env::current_dir().unwrap_or_else(|_| "/".into());
        }
        let req = Request::Spawn { spec: spec.clone() };
        self.request(Pending::Spawned { split, spec: Box::new(spec), back }, req);
    }

    /// The workspace a spawn or a new worktree is made in. A worktree (or project) shown in a
    /// workspace goes there, whichever machine that is: the selected row may be in another
    /// workspace, and a request naming a workspace on one machine and a worktree of another
    /// can't be served by either. Else `given`, else the current workspace.
    fn workspace_for(
        &self,
        worktree: Option<&str>,
        project: Option<&str>,
        given: Option<String>,
    ) -> Option<String> {
        let project = project.map(str::to_owned).or_else(|| {
            let id = worktree?;
            self.worktrees.iter().find(|w| w.id == id).map(|w| w.project.clone())
        });
        let owner = project.and_then(|p| {
            let tree = self.tree();
            let order = tree.order();
            // The current workspace first, when it lists the project too.
            order
                .iter()
                .find(|w| w.name == self.workspace && w.projects.contains(&p))
                .or_else(|| order.iter().find(|w| w.projects.contains(&p)))
                .map(|w| w.name.clone())
        });
        owner.or(given).or_else(|| Some(self.workspace.clone()))
    }

    fn create_worktree(&mut self, spec: WorktreeSpec, split: Option<Dir>) {
        let mut spec = spec;
        spec.env = Self::client_env();
        spec.size = spec
            .size
            .or_else(|| self.focused_session().and_then(|id| self.sizes.get(&id).copied()));
        spec.workspace = self.workspace_for(None, Some(&spec.project), spec.workspace);
        let req = Request::WorktreeNew { spec: spec.clone() };
        self.request(Pending::WorktreeCreated { split, spec: Box::new(spec) }, req);
    }

    // ── the new-session wizard (SPEC §11.5, M3.13) ─────────────────────────

    /// Ask the daemon which profile a spawn there would get (shown in the wizard title).
    pub(crate) fn resolve_for(&mut self, w: &Wizard) {
        self.resolved = None;
        let target = w.worktree.clone().or_else(|| {
            w.project
                .as_ref()
                .and_then(|p| self.worktrees.iter().find(|x| x.project == *p && x.is_root))
                .map(|x| x.id.clone())
        });
        let spec = SpawnSpec {
            agent: w.agent.clone().filter(|a| !a.is_empty()),
            cwd: std::env::current_dir().unwrap_or_else(|_| "/".into()),
            workspace: self.workspace_for(target.as_deref(), None, None),
            worktree: target,
            ..SpawnSpec::default()
        };
        self.request(Pending::Resolved, Request::ProfileResolve { spec });
    }

    /// A workspace name to offer: a defined profile's without a workspace yet (`work`), else
    /// `workspace-2`, `-3`… (UX1.24).
    pub(crate) fn free_workspace_name(&self) -> String {
        let taken = |n: &str| self.workspaces.iter().any(|w| w.name == n);
        self.profiles
            .iter()
            .filter(|p| p.defined && p.name != ptyro_core::model::DEFAULT_PROFILE)
            .map(|p| p.name.clone())
            .find(|n| !taken(n))
            .unwrap_or_else(|| {
                (2..).map(|k| format!("workspace-{k}")).find(|n| !taken(n)).expect("infinite")
            })
    }

    /// A worktree name not taken in `project`: `want` (a slug of a prompt) or a friendly pair,
    /// with `-2`, `-3` when taken (UX1.24).
    pub fn free_worktree_name(&self, project: &str, want: Option<&str>) -> String {
        let taken = |n: &str| self.worktrees.iter().any(|w| w.project == project && w.name == n);
        match want {
            Some(n) if !taken(n) => n.to_owned(),
            Some(n) => (2..)
                .map(|k| ptyro_core::names::numbered(n, k))
                .find(|c| !taken(c))
                .expect("infinite"),
            None => ptyro_core::names::friendly(SessionId::new().seed(), taken),
        }
    }

    /// `n` (UX1.9): "what should it do?" in the context's project (or here).
    pub fn open_task(&mut self, split: Option<Dir>) {
        let (project, worktree) = self.context();
        let wizard = Wizard { project, worktree, split, ..Wizard::default() };
        self.resolve_for(&wizard);
        self.overlay =
            Some(Overlay::Task { text: String::new(), name: None, naming: false, wizard });
    }

    /// What the task box will make of what's typed: the name (an edited one, else a slug of the
    /// prompt, else a random one when the daemon picks), the agent, and where.
    pub fn task_plan(
        &self,
        text: &str,
        name: Option<&str>,
        w: &Wizard,
    ) -> (Option<String>, String, String) {
        let agent = ptyro_agents::default_agent(&self.config);
        // A PR or issue pasted in: a worktree on it (UX1.10).
        if let Some((pr, issue)) = work_source(text) {
            let slug = name.map(str::to_owned).or_else(|| pr.map(|n| format!("pr-{n}")));
            let place = match (pr, &issue) {
                (Some(n), _) => format!("PR #{n}'s branch, in a new worktree"),
                (None, Some(i)) => {
                    format!("a new worktree for issue {}", i.rsplit('/').next().unwrap_or(i))
                }
                _ => String::new(),
            };
            return (slug, agent, place);
        }
        let slug = name.map(str::to_owned).or_else(|| ptyro_core::names::from_text(text)).map(
            |n| match &w.project {
                Some(p) if name.is_none() => self.free_worktree_name(p, Some(&n)),
                _ => n,
            },
        );
        let place = match w.project.as_ref().and_then(|p| self.project(p)) {
            Some(p) => format!("new worktree in {}", p.slug),
            None => format!("here, {}", self.here().display()),
        };
        (slug, agent, place)
    }

    /// A key for `action` where the focus is: the sidebar's own (no prefix), else after the
    /// prefix.
    fn hint_key(&self, action: &str) -> Option<String> {
        if self.focus == Focus::Sidebar
            && let Some(k) = self.keymap.key_in(Table::Nav, action)
        {
            return Some(k);
        }
        self.keymap.key_for(action)
    }

    /// The status bar's hint for what's selected (UX1.16): what you'd most likely do next with
    /// it, and the key. `None` when there's nothing in particular.
    pub fn context_hint(&self) -> Option<String> {
        let row = match self.focus {
            Focus::Sidebar => self.selected_row()?,
            Focus::Pane if self.in_drawer() => Row::Quick(self.focused_session()?),
            Focus::Pane => Row::Session(self.focused_session()?),
        };
        let with = |action: &str, what: &str| self.hint_key(action).map(|k| format!("{k} {what}"));
        match row {
            Row::Session(id) => {
                let s = self.session(id)?;
                if s.state == ProcessState::Dormant {
                    return Some("⏎ resumes it".into());
                }
                if !s.state.is_live() {
                    let restart = if self.focus == Focus::Sidebar { "R" } else { "⏎" };
                    return Some(format!(
                        "{restart} restart · {}",
                        with("session.stop", "remove").unwrap_or_default()
                    ));
                }
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    return with("peek", "answer it");
                }
                if self.attention_order(false).iter().any(|a| *a != id) {
                    return with("attention.next", "who needs you");
                }
                None
            }
            Row::Worktree(_) => with("session.new", "start a task here"),
            // Its main checkout is gone (SPEC §10.1): find it, or forget it.
            Row::Project(id) if self.project_missing(&id) => {
                let p = self.project(&id)?;
                let what = match &p.moved_to {
                    Some(to) => format!("moved to {}? ", to.display()),
                    None => "its directory is gone: ".into(),
                };
                Some(format!(
                    "{what}{}",
                    with("row.menu", "move it, or forget it").unwrap_or_default()
                ))
            }
            Row::Project(_) => with("worktree.new", "new worktree"),
            Row::Shells(_) => Some(match with("shells.new", "a new shell") {
                Some(l) => format!("⏎ fold · {l} · {} jumps", self.shells_jump_hint()),
                None => "⏎ fold".into(),
            }),
            Row::ShellNew(_) => Some("⏎ start a shell here".into()),
            // A quick terminal (UX1.25): the key that shows or hides it.
            Row::Quick(id) => {
                let s = self.session(id)?;
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    return with("peek", "answer it");
                }
                if self.focus == Focus::Pane {
                    return self.quick_key().map(|k| format!("{k} hide it"));
                }
                let open = self.drawer_session() == Some(id) || self.quick_panel(id).is_some();
                Some(format!("⏎ {} it", if open { "hide" } else { "show" }))
            }
            // A workspace on another machine that isn't reachable says why, and what to do.
            Row::Workspace(w) => match self.machine_of_name(&w) {
                Some(m) if m.state != ptyro_core::model::MachineState::Online => Some(
                    m.fix.clone().unwrap_or_else(|| format!("{} is {}", m.name, m.state.label())),
                ),
                _ => with("session.new", "start a task here"),
            },
            Row::Group(_) => None,
        }
    }

    /// The UX1.21 actions done here rather than through the CLI.
    fn native_extra(&mut self, action: &str) {
        let (project, wt) = self.context();
        let worktree = wt.as_deref().and_then(|w| self.worktree(w)).cloned();
        let need_wt = |me: &mut Self| {
            me.toast_offer("pick a worktree first", false, run_offer("make one", "worktree.new"))
        };
        match action {
            "project.remove" | "project.rename" | "project.untrust" | "project.pin"
            | "project.unpin" | "project.leave" | "project.workspaces" | "project.move" => {
                let Some(p) = project.and_then(|p| self.project(&p).cloned()) else {
                    self.pick_project(None);
                    return;
                };
                match action {
                    "project.remove" => {
                        self.overlay = Some(Overlay::Confirm {
                            text: format!(
                                "Forget project {}? {} [y/N]",
                                p.slug,
                                ptyro_core::removal::PROJECT
                            ),
                            action: Confirmed::Forget(p.id),
                        });
                    }
                    "project.rename" => {
                        self.overlay = Some(Overlay::Prompt {
                            title: format!(
                                "Rename project {} (its address: {}/name finds its worktrees)",
                                p.slug, p.slug
                            ),
                            text: bare(p.machine.as_deref(), &p.slug).to_owned(),
                            kind: PromptKind::RenameProject(p.id),
                        });
                    }
                    "project.untrust" => self.request(
                        Pending::Done("scripts no longer trusted".into()),
                        Request::ProjectUntrust { addr: p.id },
                    ),
                    "project.unpin" => self.request(
                        Pending::Done("unpinned".into()),
                        Request::ProjectPin { addr: p.id, profile: None },
                    ),
                    "project.workspaces" => self.open_project_workspaces(&p),
                    "project.move" => self.open_project_move(&p),
                    "project.leave" => self.request(
                        Pending::Done(format!("{} left {}", p.slug, self.workspace)),
                        Request::WorkspaceMember {
                            name: self.workspace.clone(),
                            project: p.id,
                            remove: true,
                        },
                    ),
                    _ => {
                        let items = self
                            .profiles
                            .iter()
                            .map(|x| Item {
                                label: x.name.clone(),
                                detail: x.label.clone(),
                                key: None,
                                target: Target::Path(x.name.clone().into()),
                            })
                            .collect();
                        self.overlay = Some(Overlay::Picker {
                            palette: Palette::new(
                                format!("Pin {} to which profile?", p.slug),
                                items,
                            ),
                            purpose: Purpose::Pin(p.id),
                        });
                    }
                }
            }
            "worktree.rename" => match worktree {
                // The main checkout's name is always @root: only its title changes.
                Some(w) if w.is_root => self.open_retitle_worktree(&w.id),
                Some(w) => {
                    self.overlay = Some(Overlay::Prompt {
                        title: format!(
                            "Rename {}: its name, the address; branch and directory stay (C-t: its title, what people read)",
                            w.qualified()
                        ),
                        text: w.name.clone(),
                        kind: PromptKind::RenameWorktree(w.id),
                    });
                }
                None => need_wt(self),
            },
            "workspace.rename" => {
                let machine = self.workspace_machine(&self.workspace);
                self.overlay = Some(Overlay::Prompt {
                    title: format!("Rename workspace {}", self.workspace),
                    text: bare(machine.as_deref(), &self.workspace).to_owned(),
                    kind: PromptKind::RenameWorkspace(self.workspace.clone()),
                });
            }
            "workspace.remove" => {
                let name = self.workspace.clone();
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Remove workspace {name}? {} [y/N]",
                        ptyro_core::removal::WORKSPACE
                    ),
                    action: Confirmed::Send(
                        Box::new(Request::WorkspaceRemove { name }),
                        "workspace removed".into(),
                    ),
                });
            }
            // Every option `ptyro profile new` takes, on one screen (SPEC §11.5a).
            "profile.new" => self.open_profile_form("", None),
            // The CLI's creating commands, every option on one screen (SPEC §11.5a).
            "remote.pair" => self.open_pair_form(),
            "workspace.profile" => {
                let items = self
                    .profiles
                    .iter()
                    .map(|x| Item {
                        label: x.name.clone(),
                        detail: x.label.clone(),
                        key: None,
                        target: Target::Path(x.name.clone().into()),
                    })
                    .collect();
                self.overlay = Some(Overlay::Picker {
                    palette: Palette::new(
                        format!("Workspace {} runs as which profile?", self.workspace),
                        items,
                    ),
                    purpose: Purpose::WorkspaceProfile,
                });
            }
            "workspace.notify" => {
                let items = [
                    ("all", "notify for everything"),
                    ("badge", "only a badge in the status bar"),
                    ("mute", "nothing"),
                ]
                .iter()
                .map(|(n, d)| Item {
                    label: (*n).into(),
                    detail: (*d).into(),
                    key: None,
                    target: Target::Path((*n).into()),
                })
                .collect();
                self.overlay = Some(Overlay::Picker {
                    palette: Palette::new(
                        format!("How does {} notify you?", self.workspace),
                        items,
                    ),
                    purpose: Purpose::WorkspaceNotify,
                });
            }
            "workspace.mute" | "project.mute" => {
                let target = if action == "workspace.mute" {
                    Some(format!("workspace:{}", self.workspace))
                } else {
                    project.and_then(|p| self.project(&p).map(|p| format!("project:{}", p.slug)))
                };
                match target {
                    Some(target) => self.request(
                        Pending::Done("muted for 1h (rows still show what wants you)".into()),
                        Request::Mute { target, minutes: Some(60), unmute: false },
                    ),
                    None => self.pick_project(None),
                }
            }
            other => self.toast(format!("{other}: not available yet")),
        }
    }

    /// The actions that apply to a row (UX1.15), for its menu: a session's, a worktree's, a
    /// project's. Only what makes sense now (a stopped session restarts, a live one stops).
    pub fn row_actions(&self, row: &Row) -> Vec<&'static str> {
        match row {
            Row::Session(id) => {
                let Some(s) = self.session(*id) else { return Vec::new() };
                let mut v = vec!["peek"];
                if s.state == ProcessState::Dormant {
                    v.push("session.resume");
                } else if !s.state.is_live() {
                    v.push("session.restart");
                }
                v.extend(["session.rename", "session.explain", "session.events"]);
                if s.kind == SessionKind::Agent && s.state.is_live() {
                    v.extend(["session.hibernate", "session.mute"]);
                }
                if !s.private {
                    v.push("session.private");
                }
                if s.kind == SessionKind::Agent {
                    v.push("kb.history");
                }
                if s.worktree.is_some() {
                    v.extend(["worktree.open", "script.run", "script.pick"]);
                }
                // SHELLS (SPEC §23.8): its number, a watch, back into a worktree; or there.
                if s.loose {
                    v.extend(["shells.move", "shells.watch", "shells.adopt"]);
                    // Its window (SPEC §23.17): out to a number of its own, or into another.
                    if s.layout.is_some() {
                        v.push("shells.break");
                    }
                    v.push("shells.join");
                } else if !s.quick && s.machine.is_none() {
                    v.push("shells.loose");
                }
                v.push("pane.split_right");
                if crate::tab::plan(crate::tab::Place::Tab, "", None, &crate::tab::here()).is_ok() {
                    v.extend(["session.tab", "session.pane"]);
                }
                if s.state.is_live() {
                    v.extend(["session.stop", "session.kill"]);
                }
                v.push("session.remove");
                v
            }
            Row::Worktree(w) => {
                let root = self.worktree(w).is_some_and(|w| w.is_root);
                let mut v =
                    vec!["session.new", "session.again", "shell.new", "shell.drawer", "shell.pane"];
                v.extend(["worktree.open", "script.run", "script.pick", "worktree.rename"]);
                v.push("kb.history");
                if !root {
                    v.push("worktree.remove");
                }
                v
            }
            // One whose main checkout is gone leads with finding it, or forgetting it (SPEC §10.1).
            Row::Project(id) if self.project_missing(id) => vec![
                "project.move",
                "project.remove",
                "project.show",
                "project.workspaces",
                "project.leave",
                "project.rename",
            ],
            Row::Project(_) => vec![
                "session.new",
                "session.again",
                "worktree.new",
                "shell.new",
                "shell.drawer",
                "shell.pane",
                "project.trust",
                "project.workspaces",
                "project.rename",
                "script.pick",
                "worktree.open",
                "project.move",
                "project.leave",
                "project.remove",
                "kb.history",
            ],
            // A quick terminal (UX1.25): show or hide it, and what a shell offers.
            Row::Quick(id) => {
                let Some(s) = self.session(*id) else { return Vec::new() };
                let mut v = vec!["shell.drawer", "shell.pane", "shell.new"];
                if s.status.as_ref().is_some_and(|r| r.status == AgentStatus::Blocked) {
                    v.push("peek");
                }
                v.extend(["session.rename", "session.explain", "session.stop"]);
                v
            }
            // A workspace (MM1.B): start something in it, set it up; another machine's adds what
            // its link can do.
            Row::Workspace(w) => {
                let mut v = vec!["session.new", "session.again", "worktree.new", "project.add"];
                v.push("project.clone");
                if let Some(m) = self.machine_of_name(w) {
                    if m.state != ptyro_core::model::MachineState::Online {
                        v.insert(0, "machine.retry");
                    }
                    // On an older ptyro than this TUI's daemon: offered first (SPEC §24.8).
                    let ours = self.client.as_ref().map(|c| c.daemon_version.clone());
                    if let (Some(theirs), Some(ours)) = (m.version.as_deref(), ours)
                        && crate::restart::newer(&ours, theirs)
                    {
                        v.insert(0, "machine.update");
                    }
                    v.extend(["machine.hide", "machine.remove"]);
                } else {
                    v.extend(["workspace.rename", "workspace.profile", "workspace.notify"]);
                }
                v.extend(["machine.add", "machine.list"]);
                v
            }
            Row::Shells(_) | Row::ShellNew(_) => {
                vec!["shells.new", "shells.scratch", "shells.menu"]
            }
            Row::Group(_) => Vec::new(),
        }
    }

    /// `.` / right-click (UX1.15): the row's actions, with their keys. In the pane, the focused
    /// session's.
    fn open_row_menu(&mut self) {
        let row = match (self.focus, self.selected_row(), self.focused_session()) {
            (Focus::Sidebar, Some(r), _) => r,
            (_, _, Some(id)) if self.in_drawer() => Row::Quick(id),
            (_, _, Some(id)) => Row::Session(id),
            _ => {
                self.toast_offer(
                    "nothing here yet",
                    false,
                    run_offer("start a task", "session.new"),
                );
                return;
            }
        };
        let title = match &row {
            Row::Session(id) => self.session(*id).map(|s| format!("Session {}", s.name)),
            Row::Quick(_) => Some("Quick terminal".into()),
            Row::Worktree(w) => self.worktree(w).map(|w| format!("Worktree {}", w.qualified())),
            Row::Project(p) => self.project(p).map(|p| format!("Project {}", p.slug)),
            Row::Workspace(w) => Some(format!("Workspace {}", crate::ui::workspace_label(w))),
            Row::Shells(_) | Row::ShellNew(_) => Some("Shells".into()),
            Row::Group(_) => None,
        };
        let items: Vec<Item> = self
            .row_actions(&row)
            .into_iter()
            .filter_map(|a| keymap::spec(a))
            .map(|a| Item {
                label: a.id.into(),
                detail: a.desc.into(),
                key: self.keymap.key_for(a.id),
                target: Target::Action(Command { action: a.id, arg: None }),
            })
            .collect();
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title.unwrap_or_else(|| "Actions".into()), items),
            purpose: Purpose::RowMenu(row),
        });
    }

    /// The task box's ⏎: the default agent on the prompt, in a new worktree named after it (or
    /// here, with no project). Nothing typed: today's fast path, a random name.
    pub(crate) fn start_task(&mut self, text: String, name: Option<String>, w: Wizard) {
        let text = text.trim().to_owned();
        // The task is left in the agent's input box unless `ui.first_prompt` says send.
        let w = Wizard {
            draft: self.config.ui.first_prompt == ptyro_core::config::FirstPrompt::Draft,
            ..w
        };
        let (slug, agent, _) = self.task_plan(&text, name.as_deref(), &w);
        if let (Some((pr, issue)), Some(p)) = (work_source(&text), w.project.clone()) {
            // The issue's text becomes the prompt (the daemon's); a PR's agent starts on its branch.
            let w = Wizard { agent: Some(agent), name: slug, pr, issue, ..w };
            self.wizard_done(w, Target::NewWorktree(p));
            return;
        }
        let prompt = (!text.is_empty()).then_some(text);
        let w = Wizard { agent: Some(agent), name: slug, prompt, ..w };
        match w.project.clone() {
            Some(p) => self.wizard_done(w, Target::NewWorktree(p)),
            None => self.start_in(w, None),
        }
    }

    fn task_key(
        &mut self,
        key: KeyEvent,
        mut text: String,
        mut name: Option<String>,
        mut naming: bool,
        w: Wizard,
    ) {
        let ctrl = key.mods.has(Mods::CTRL);
        match key.code {
            KeyCode::Esc => return,
            // A new line in what it should do; a name stays one word.
            _ if is_newline_key(&key) => {
                if !naming {
                    text.push('\n');
                }
            }
            KeyCode::Enter => {
                if let Some(n) = name.as_deref().filter(|n| !n.is_empty())
                    && let Some(e) = ptyro_core::names::problem(n)
                {
                    self.toast_err(format!("name: {e}"));
                } else {
                    self.start_task(text, name.filter(|n| !n.is_empty()), w);
                    return;
                }
            }
            // Every option on one form (SPEC §11.5a), what was typed carried along.
            KeyCode::Char { c: 'o' } if ctrl => {
                let prompt = (!text.trim().is_empty()).then(|| text.trim().to_owned());
                self.open_session_form(Wizard {
                    prompt,
                    name: name.filter(|n| !n.is_empty()),
                    ..w
                });
                return;
            }
            KeyCode::Tab | KeyCode::BackTab => {
                naming = !naming;
                if naming && name.is_none() {
                    name = self.task_plan(&text, None, &w).0;
                }
            }
            KeyCode::Char { c: 'u' } if ctrl => {
                if naming {
                    name = Some(String::new());
                } else {
                    text.clear();
                }
            }
            KeyCode::Backspace => {
                if naming {
                    name.get_or_insert_with(String::new).pop();
                } else {
                    text.pop();
                }
            }
            KeyCode::Char { c } if !ctrl => {
                if naming {
                    let n = name.get_or_insert_with(String::new);
                    n.push(c);
                    *n = ptyro_core::names::typed(n);
                } else {
                    text.push(c);
                }
            }
            _ => {}
        }
        self.overlay = Some(Overlay::Task { text, name, naming, wizard: w });
    }

    /// Step two: where, fewest keystrokes first: the current project's main checkout, the
    /// worktree in context, its others, then a new worktree of it; then the other projects'
    /// worktrees. With no project, after "here", adding one (then a new worktree in it).
    fn open_targets(&mut self, w: Wizard) {
        let mut items = Vec::new();
        let project = w.project.as_ref().and_then(|p| self.project(p)).cloned();
        let mut wts: Vec<&WorktreeInfo> = self
            .worktrees
            .iter()
            .filter(|x| {
                x.state == WorktreeState::Ready && self.tree().project_ids().contains(&x.project)
            })
            .collect();
        wts.sort_by_key(|x| {
            (Some(&x.project) != w.project.as_ref(), !x.is_root, Some(&x.id) != w.worktree.as_ref())
        });
        let mut new_wt = project.map(|p| Item {
            label: format!("+ new worktree in {}", p.slug),
            detail: "an isolated checkout on a new branch, random name".into(),
            key: None,
            target: Target::NewWorktree(p.id.clone()),
        });
        let has_project = new_wt.is_some();
        for x in wts {
            // The new worktree sits after the project's own worktrees.
            if Some(&x.project) != w.project.as_ref() {
                items.extend(new_wt.take());
            }
            let branch = x.branch.clone().unwrap_or_default();
            items.push(Item {
                label: x.qualified(),
                detail: branch,
                key: None,
                target: Target::Worktree(x.id.clone()),
            });
        }
        items.extend(new_wt.take());
        // Where else the work can come from (UX1.10).
        if has_project {
            items.push(Item {
                label: "+ from a PR or an issue…".into(),
                detail: "paste its URL, or its number".into(),
                key: None,
                target: Target::Action(Command { action: "wizard.from", arg: None }),
            });
            items.push(Item {
                label: "+ on an existing branch…".into(),
                detail: "a branch without a worktree, local or the remote's".into(),
                key: None,
                target: Target::Action(Command { action: "wizard.branch", arg: None }),
            });
        }
        let here = self.here().display().to_string();
        items.push(Item { label: "here".into(), detail: here, key: None, target: Target::Here });
        if !has_project {
            items.push(Item {
                label: "+ add a project…".into(),
                detail: "pick a repository, then start in a new worktree of it".into(),
                key: None,
                target: Target::AddProject,
            });
        }
        let title = wizard_title(&w, &self.projects, &self.worktrees, self.resolved.as_deref());
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title, items),
            purpose: Purpose::Target(w),
        });
    }

    fn prompt_command(&mut self, w: Wizard) {
        let place = w
            .worktree
            .as_ref()
            .and_then(|x| self.worktree(x))
            .map(|x| format!(" in {}", x.qualified()))
            .unwrap_or_default();
        self.overlay = Some(Overlay::Prompt {
            title: format!("New session{place} — command (empty: your shell)"),
            text: String::new(),
            kind: PromptKind::Command(w),
        });
    }

    /// Wizard finished: start it.
    pub(crate) fn wizard_done(&mut self, w: Wizard, target: Target) {
        match target {
            Target::NewWorktree(project) => {
                let spec = worktree_spec(&w, &project);
                let req = Request::ProjectScripts { addr: project, worktree: None };
                self.request(Pending::PreCreate(Box::new(spec), w.split), req);
            }
            Target::Worktree(id) => self.start_in(w, Some(id)),
            Target::Here => self.start_in(w, None),
            _ => {}
        }
    }

    pub(crate) fn start_in(&mut self, w: Wizard, worktree: Option<String>) {
        match w.agent.as_deref() {
            // The form gave the command line: run it; else ask for one.
            Some("@command") if w.command.is_some() => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                let spec = SpawnSpec {
                    command: w.command.clone(),
                    worktree,
                    cwd,
                    profile: w.profile.clone(),
                    name: w.name.clone().filter(|n| !n.is_empty()),
                    title: w.title.clone(),
                    private: w.private,
                    ..SpawnSpec::default()
                };
                self.spawn_spec(spec, w.split);
            }
            Some("@command") => self.prompt_command(Wizard { worktree, ..w }),
            Some("@shell") | None => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                let spec = SpawnSpec {
                    cwd,
                    worktree,
                    profile: w.profile.clone(),
                    name: w.name.clone().filter(|n| !n.is_empty()),
                    title: w.title.clone(),
                    private: w.private,
                    ..SpawnSpec::default()
                };
                self.spawn_spec(spec, w.split);
            }
            Some(a) => {
                let cwd = if worktree.is_some() { Default::default() } else { self.here() };
                self.spawn_spec(
                    SpawnSpec {
                        agent: Some(a.to_owned()),
                        cwd,
                        worktree,
                        prompt: w.prompt.clone(),
                        draft: w.draft,
                        title: w.title.clone().or_else(|| w.prompt.clone()),
                        name: w.name.clone().filter(|n| !n.is_empty()),
                        profile: w.profile.clone(),
                        private: w.private,
                        ..SpawnSpec::default()
                    },
                    w.split,
                );
            }
        }
    }

    // ── workspaces, editors, scripts, projects ─────────────────────────────

    fn open_workspaces(&mut self) {
        // In the sidebar's order: this machine's, then each other machine's (MM1.B).
        let order: Vec<WorkspaceInfo> = self.tree().order().into_iter().cloned().collect();
        let mut items: Vec<Item> = order
            .iter()
            .map(|w| {
                let n = self.sessions.iter().filter(|s| self.home_of(s) == w.name).count();
                let current = if w.name == self.workspace { " · current" } else { "" };
                let state = self
                    .machine_of_name(&w.name)
                    .filter(|m| m.state != ptyro_core::model::MachineState::Online)
                    .map(|m| format!(" · {}", m.state.label()))
                    .unwrap_or_default();
                Item {
                    label: crate::ui::workspace_label(&w.name),
                    detail: format!(
                        "[{}] {} project(s), {n} session(s){current}{state}",
                        self.profile_label(&w.profile),
                        w.projects.len()
                    ),
                    key: None,
                    target: Target::Workspace(w.name.clone()),
                }
            })
            .collect();
        items.push(Item {
            label: "+ new workspace".into(),
            detail: String::new(),
            key: None,
            target: Target::NewWorkspace,
        });
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Workspaces", items),
            purpose: Purpose::Workspace,
        });
    }

    /// `+ new workspace` with other machines (MM1.B): this machine, or one of them.
    fn open_new_workspace_where(&mut self) {
        let here = self.machine.clone().unwrap_or_else(|| "this machine".into());
        let mut items = vec![Item {
            label: format!("{here} (this machine)"),
            detail: String::new(),
            key: None,
            target: Target::Machine(String::new()),
        }];
        for m in &self.machines {
            let online = m.state == ptyro_core::model::MachineState::Online;
            items.push(Item {
                label: m.name.clone(),
                detail: if online {
                    String::new()
                } else {
                    format!("{}: can't make one there now", m.state.label())
                },
                key: None,
                target: Target::Machine(m.name.clone()),
            });
        }
        // Under a tab, its machine is the one picked (SPEC §11.2k).
        let at = match self.scope_shown().and_then(|s| s.machine.as_ref()) {
            Some(m) => self.machines.iter().position(|x| x.name == *m).map_or(0, |i| i + 1),
            None => 0,
        };
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("New workspace — on which machine?", items)
                .with_query(String::new(), at),
            purpose: Purpose::NewWorkspaceOn,
        });
    }

    fn open_editors(&mut self, wt: String) {
        // On another computer the paths are the daemon's: it lists its editors, and opens them.
        if self.connect.remote.is_some() {
            self.request(Pending::RemoteEditors(wt), Request::Editors);
            return;
        }
        let default = self.config.default_editor();
        let names = self.config.editor_names();
        self.editor_picker(wt, names, &default, false);
    }

    /// The "open in" list: `names` (the default first), then a new shell. `remote`: the daemon's
    /// editors, which open on its computer.
    fn editor_picker(&mut self, wt: String, mut names: Vec<String>, default: &str, remote: bool) {
        names.sort_by_key(|n| n != default);
        // Only what's installed (editor_names), then a new shell: `!` picks it, as it starts one
        // anywhere else.
        let mut items: Vec<Item> = names
            .into_iter()
            .filter_map(|n| {
                if remote {
                    let how = if n == ptyro_core::config::FILE_MANAGER {
                        "shows the folder, on the computer running the daemon"
                    } else {
                        "opens on the computer running the daemon"
                    };
                    return Some(Item {
                        label: n.clone(),
                        detail: how.into(),
                        key: None,
                        target: Target::Editor(n),
                    });
                }
                let def = self.config.editor(&n)?;
                let how = if def.inside {
                    "opens here, as a session"
                } else if n == ptyro_core::config::FILE_MANAGER {
                    "shows the folder in the file manager"
                } else if ptyro_core::config::TERMINAL_APPS.contains(&n.as_str()) {
                    "opens a terminal window there"
                } else {
                    "opens its own window"
                };
                Some(Item {
                    label: n.clone(),
                    detail: format!("{} — {how}", def.command.join(" ")),
                    key: None,
                    target: Target::Editor(n),
                })
            })
            .collect();
        items.push(Item {
            label: "shell".into(),
            detail: "a new shell in it, as a session".into(),
            key: Some("!".into()),
            target: Target::NewShell,
        });
        let title = format!(
            "Open {} in",
            self.worktree(&wt).map_or_else(String::new, WorktreeInfo::qualified)
        );
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new(title, items).with_hotkeys(),
            purpose: Purpose::Editor(wt),
        });
    }

    fn open_editor(&mut self, wt: &str, name: &str) {
        if self.connect.remote.is_some() {
            self.request(
                Pending::EditorOpened(name.to_owned()),
                Request::WorktreeOpen { addr: wt.to_owned(), editor: Some(name.to_owned()) },
            );
            return;
        }
        let (Some(def), Some(w)) = (self.config.editor(name), self.worktree(wt).cloned()) else {
            return;
        };
        let argv = def.argv(&w.path);
        if def.inside {
            self.spawn_spec(
                SpawnSpec {
                    argv,
                    worktree: Some(w.id.clone()),
                    confirmed: true,
                    ..SpawnSpec::default()
                },
                None,
            );
            return;
        }
        let Some((prog, args)) = argv.split_first() else { return };
        match std::process::Command::new(prog)
            .args(args)
            .current_dir(&w.path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            Ok(_) => self.toast(format!("opened {} in {name}", w.qualified())),
            Err(e) => self.toast_err(format!("{prog}: {e}")),
        }
    }

    fn run_script(&mut self, wt: String, script: Option<String>) {
        let size = self.focused_session().and_then(|id| self.sizes.get(&id).copied());
        let addr = wt.clone();
        let req = Request::WorktreeRun { addr, script: script.clone(), size };
        let Some(client) = self.client().cloned() else { return };
        let tx = self.tx.clone();
        let project = self.worktree(&wt).map(|w| w.project.clone()).unwrap_or_default();
        tokio::spawn(async move {
            let res = client.request(req).await;
            let msg = match res {
                Err(e) if e.code == ErrorCode::UntrustedProject => AppMsg::Reply(
                    Pending::TrustDialog(AfterTrust::Run(wt.clone(), script)),
                    client
                        .request(Request::ProjectScripts { addr: project, worktree: Some(wt) })
                        .await,
                ),
                other => AppMsg::Reply(
                    Pending::Spawned { split: None, spec: Box::default(), back: false },
                    other,
                ),
            };
            let _ = tx.send(msg);
        });
    }

    fn open_script_picker(&mut self, wt: String, scripts: ScriptsInfo) {
        if scripts.names.is_empty() {
            let file = self
                .worktree(&wt)
                .and_then(|w| self.project(&w.project))
                .map(|p| p.root.join(".ptyro.toml"));
            match file {
                Some(f) => self.toast_offer(
                    "no scripts yet",
                    false,
                    Offer { label: "add some in .ptyro.toml".into(), then: Then::Edit(f) },
                ),
                None => self.toast("no scripts yet"),
            }
            return;
        }
        let items = scripts
            .names
            .iter()
            .map(|n| Item {
                label: n.trim_start_matches("run:").to_owned(),
                detail: if n.starts_with("run:") {
                    "run script".into()
                } else {
                    "lifecycle script".into()
                },
                key: None,
                target: Target::Script(n.clone()),
            })
            .collect();
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Run script", items),
            purpose: Purpose::Script(wt),
        });
    }

    fn after_trust(&mut self, then: AfterTrust) {
        match then {
            AfterTrust::Create(spec, split) => self.create_worktree(*spec, split),
            AfterTrust::Setup(wt) => self.run_script(wt, Some("setup".into())),
            AfterTrust::Run(wt, script) => self.run_script(wt, script),
            AfterTrust::Nothing => self.toast("scripts trusted"),
        }
    }

    /// The discovery picker; once a project is picked and added, `then` (UX1.6).
    fn pick_project(&mut self, then: Option<AfterAdd>) {
        self.request(Pending::Discovered(then), Request::Discover { refresh: false })
    }

    /// Once the project `after_add` waits for has its main checkout here, do what asked for it.
    fn try_after_add(&mut self) {
        let Some((project, _)) = &self.after_add else { return };
        if !self.worktrees.iter().any(|w| w.project == *project && w.is_root) {
            return;
        }
        let Some((project, then)) = self.after_add.take() else { return };
        self.context_hint = Some(project.clone());
        match then {
            AfterAdd::Run(action) => self.run(&Command { action, arg: None }),
            AfterAdd::Targets(w) => {
                let root = self.root_of(&project);
                let w = Wizard { project: Some(project), worktree: root, ..*w };
                self.resolve_for(&w);
                self.open_targets(w);
            }
        }
        self.context_hint = None;
    }

    /// Its main checkout is gone (its `@root` missing), or ptyro found it moved (SPEC §10.1).
    pub(crate) fn project_missing(&self, project: &str) -> bool {
        self.project(project).is_some_and(|p| p.moved_to.is_some())
            || self.worktrees.iter().any(|w| {
                w.project == project
                    && w.is_root
                    && w.state == ptyro_core::model::WorktreeState::Missing
            })
    }

    pub(crate) fn root_of(&self, project: &str) -> Option<String> {
        self.worktrees.iter().find(|w| w.project == project && w.is_root).map(|w| w.id.clone())
    }

    fn open_add_project(&mut self, paths: Vec<std::path::PathBuf>, then: Option<AfterAdd>) {
        let mut items = Vec::new();
        if let Ok(here) = std::env::current_dir() {
            items.push(Item {
                label: "here".into(),
                detail: here.display().to_string(),
                key: None,
                target: Target::Path(here),
            });
        }
        if then.is_none() {
            items.push(Item {
                label: "+ another path…".into(),
                detail: "type where the repository is".into(),
                key: None,
                target: Target::NewProjectPath,
            });
            items.push(Item {
                label: "+ clone a repository…".into(),
                detail: "owner/repo or a URL: cloned, then added".into(),
                key: None,
                target: Target::CloneRepo,
            });
        }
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
            palette: Palette::new(
                match &then {
                    Some(_) => {
                        format!("No project here yet: pick one to add to {}", self.workspace)
                    }
                    None => format!("Add a project to {}", self.workspace),
                },
                items,
            ),
            purpose: Purpose::AddProject(then),
        });
    }

    /// "Quit ptyro?", saying what stops: agents that can resume hibernate, the rest end.
    fn confirm_quit(&mut self) {
        let live: Vec<&SessionInfo> = self.sessions.iter().filter(|s| s.state.is_live()).collect();
        let (sleep, end): (Vec<&SessionInfo>, Vec<&SessionInfo>) =
            live.iter().partition(|s| s.kind == SessionKind::Agent && s.conversation.is_some());
        let names = |v: &[&SessionInfo]| {
            let mut n: Vec<&str> = v.iter().take(4).map(|s| s.name.as_str()).collect();
            if v.len() > 4 {
                n.push("…");
            }
            n.join(", ")
        };
        let mut text = String::from("Quit ptyro: stop the daemon and every session?");
        if !sleep.is_empty() {
            text.push_str(&format!(
                "\n{} agent(s) hibernate and resume next time: {}",
                sleep.len(),
                names(&sleep)
            ));
        }
        if !end.is_empty() {
            text.push_str(&format!("\n{} session(s) end for good: {}", end.len(), names(&end)));
        }
        let detach = self.keymap.key_for("app.detach").unwrap_or_else(|| "detach".into());
        text.push_str(&format!("\n[y/N] · {detach} detaches instead, keeping everything running"));
        self.overlay = Some(Overlay::Confirm { action: Confirmed::Quit, text });
    }

    fn confirm_remove(&mut self, w: &WorktreeInfo) {
        let live = self
            .sessions
            .iter()
            .filter(|s| s.worktree.as_deref() == Some(w.id.as_str()) && s.state.is_live())
            .count();
        let note = if live > 0 {
            format!(" Its {live} running session(s) will be stopped.")
        } else {
            String::new()
        };
        self.overlay = Some(Overlay::Confirm {
            text: format!(
                "Remove worktree {} ({})? {} {}{note} [y/N]",
                w.qualified(),
                w.branch.as_deref().unwrap_or("-"),
                ptyro_core::removal::WORKTREE,
                ptyro_core::removal::SAFE,
            ),
            action: Confirmed::RemoveWorktree { id: w.id.clone(), force: false },
        });
    }

    pub(crate) fn session_items(&self, include_new: bool) -> Vec<Item> {
        let mut items: Vec<Item> = Vec::new();
        if include_new {
            items.push(Item {
                label: "+ new shell".into(),
                detail: "start your shell in a new session".into(),
                key: None,
                target: Target::NewShell,
            });
        }
        let numbered = self.numbered();
        let mut order: Vec<&SessionInfo> =
            self.ordered().iter().filter_map(|id| self.session(*id)).collect();
        // Sessions of other workspaces stay findable, after this one's.
        let rest: Vec<&SessionInfo> =
            self.sessions.iter().filter(|s| !order.iter().any(|o| o.id == s.id)).collect();
        order.extend(rest);
        for s in order {
            let i = numbered.iter().position(|id| *id == s.id).unwrap_or(usize::MAX);
            let what = s.foreground.clone().unwrap_or_else(|| s.argv.join(" "));
            let status =
                s.program_status.as_ref().map(|p| format!(" · {}", p.state)).unwrap_or_default();
            items.push(Item {
                label: s.name.clone(),
                detail: format!("{what} · {}{status}", s.state.label()),
                key: (i < 9).then(|| (i + 1).to_string()),
                target: Target::Session(s.id),
            });
        }
        items
    }

    fn open_finder(&mut self, title: &str, purpose: Purpose, include_new: bool) {
        let items = self.session_items(include_new);
        self.overlay = Some(Overlay::Picker { palette: Palette::new(title, items), purpose });
    }

    fn open_palette(&mut self) {
        let mut items: Vec<Item> = keymap::ACTIONS
            .iter()
            .filter(|a| a.arg == keymap::Arg::None && !a.id.starts_with("nav."))
            .map(|a| Item {
                label: a.id.into(),
                detail: a.desc.into(),
                key: self.keymap.key_for(a.id),
                target: Target::Action(Command { action: a.id, arg: None }),
            })
            .collect();
        for s in self.session_items(false) {
            items.push(Item { label: format!("go {}", s.label), ..s });
        }
        // Worktrees and projects (UX1.18): go to them.
        let here = self.tree().project_ids();
        for w in self.worktrees.iter().filter(|w| here.contains(&w.project)) {
            items.push(Item {
                label: format!("worktree {}", w.qualified()),
                detail: [w.branch.clone(), w.title.clone()]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" · "),
                key: None,
                target: Target::Worktree(w.id.clone()),
            });
        }
        for p in self.projects.iter().filter(|p| here.contains(&p.id)) {
            items.push(Item {
                label: format!("project {}", p.slug),
                detail: p.root.display().to_string(),
                key: None,
                target: Target::Project(p.id.clone()),
            });
        }
        for w in &self.workspaces {
            if w.name != self.workspace {
                items.push(Item {
                    label: format!("workspace {}", w.name),
                    detail: format!("switch to it [{}]", self.profile_label(&w.profile)),
                    key: None,
                    target: Target::Workspace(w.name.clone()),
                });
            }
        }
        // The tabs over the sidebar, while there is a strip (SPEC §11.2k).
        let tabs = self.tabs();
        if ptyro_core::scope::drawn(&tabs) {
            let scopes = std::iter::once(None).chain(tabs.iter().map(|t| Some(t.scope.clone())));
            for scope in scopes {
                let label = scope_label(&tabs, scope.as_ref());
                items.push(Item {
                    label: format!("tab {label}"),
                    detail: if scope.as_ref() == self.scope_shown() {
                        "the tab shown".into()
                    } else if scope.is_none() {
                        "the sidebar lists every machine and profile".into()
                    } else {
                        format!("the sidebar lists only {label}'s sessions")
                    },
                    key: None,
                    target: Target::Tab(scope),
                });
            }
        }
        // The built-in themes: one pick switches and keeps it (`ui.theme`).
        for t in crate::theme::BUILTIN {
            items.push(Item {
                label: format!("theme {t}"),
                detail: if *t == self.theme_name {
                    "the theme in use".into()
                } else {
                    "switch to it (kept as ui.theme)".into()
                },
                key: None,
                target: Target::Theme((*t).into()),
            });
        }
        // Every setting, to find it by what it does (CFG1.1).
        for s in ptyro_core::settings::settings(ptyro_core::settings::Scope::User)
            .filter(|s| !s.key.contains('*'))
        {
            items.push(Item {
                label: format!("setting {}", s.key),
                detail: s.help.into(),
                key: None,
                target: Target::Setting(s.key.into()),
            });
        }
        self.overlay = Some(Overlay::Picker {
            palette: Palette::new("Command palette", items),
            purpose: Purpose::Palette,
        });
        // The context worktree's scripts join as soon as the daemon says what they are.
        if let (Some(project), Some(wt)) = self.context() {
            let addr = self.worktree(&wt).map_or_else(|| wt.clone(), WorktreeInfo::qualified);
            self.request(
                Pending::PaletteScripts(wt),
                Request::ProjectScripts { addr: project, worktree: Some(addr) },
            );
        }
    }

    pub(crate) fn overlay_key(&mut self, key: KeyEvent) {
        let Some(overlay) = self.overlay.take() else { return };
        match overlay {
            Overlay::Peek { session, screen, reply } => self.peek_key(key, session, screen, reply),
            Overlay::About { doc, sel, scroll } => self.about_key(key, doc, sel, scroll),
            Overlay::Explain { session, lines, mut scroll } => {
                match key.code {
                    KeyCode::Esc | KeyCode::Char { c: 'q' } => return,
                    KeyCode::Down | KeyCode::Char { c: 'j' } => scroll += 1,
                    KeyCode::Up | KeyCode::Char { c: 'k' } => scroll = scroll.saturating_sub(1),
                    _ => {}
                }
                let scroll = scroll.min(lines.len().saturating_sub(self.overlay_body_h(2)));
                self.overlay = Some(Overlay::Explain { session, lines, scroll });
            }
            Overlay::Help { mut filter, mut scroll } => {
                match key.code {
                    KeyCode::Esc => return,
                    KeyCode::Char { c: 'c' } if key.mods.has(Mods::CTRL) => return,
                    KeyCode::Char { c: 'u' } if key.mods.has(Mods::CTRL) => filter.clear(),
                    KeyCode::Down => scroll += 1,
                    KeyCode::Up => scroll = scroll.saturating_sub(1),
                    KeyCode::PageDown => scroll += 10,
                    KeyCode::PageUp => scroll = scroll.saturating_sub(10),
                    KeyCode::Backspace => {
                        filter.pop();
                        scroll = 0;
                    }
                    KeyCode::Char { c } if !key.mods.has(Mods::CTRL) => {
                        filter.push(c);
                        scroll = 0;
                    }
                    _ => {}
                }
                let max = crate::ui::help_lines(self, &filter)
                    .len()
                    .saturating_sub(self.overlay_body_h(2));
                self.overlay = Some(Overlay::Help { filter, scroll: scroll.min(max) });
            }
            Overlay::Settings(mut p) => {
                let acts = p.key(key);
                let closing = acts.contains(&crate::settings::Action::Close);
                if !closing {
                    self.overlay = Some(Overlay::Settings(p));
                }
                self.settings_actions(acts);
            }
            Overlay::Task { text, name, naming, wizard } => {
                self.task_key(key, text, name, naming, wizard)
            }
            Overlay::Form(form) => self.form_key(form, key),
            // The clean-up list's C-k: keep that worktree; the list goes on without it.
            Overlay::Picker { mut palette, purpose: Purpose::Gc }
                if key.code == KeyCode::Char { c: 'k' } && key.mods.has(Mods::CTRL) =>
            {
                if let Some(Target::Worktree(id)) = palette.selected_target().cloned() {
                    self.request(Pending::GcKept, Request::GcKeep { worktree: id.clone() });
                    palette.retain(|it| it.target != Target::Worktree(id.clone()));
                }
                if !palette.filtered.is_empty() {
                    self.overlay = Some(Overlay::Picker { palette, purpose: Purpose::Gc });
                }
            }
            Overlay::Picker { mut palette, purpose } => match palette.key(key) {
                Picked::Stay => self.overlay = Some(Overlay::Picker { palette, purpose }),
                Picked::Close => {}
                Picked::Pick(target) => self.picked(target, purpose),
            },
            Overlay::Prompt { title, mut text, kind } => match key.code {
                KeyCode::Esc => {}
                _ if kind.multiline() && is_newline_key(&key) => {
                    text.push('\n');
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                // The problem is already on screen; keep what was typed so it can be fixed.
                KeyCode::Enter if self.prompt_check(&kind, &text).is_err() => {
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Enter => self.prompt_done(text, kind),
                KeyCode::Tab if kind.is_name() => {
                    let text = kind.tidy(&text).unwrap_or(text);
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Backspace => {
                    text.pop();
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                KeyCode::Char { c: 'u' } if key.mods.has(Mods::CTRL) => {
                    self.overlay = Some(Overlay::Prompt { title, text: String::new(), kind });
                }
                // Renaming: C-t edits the title instead (UX1.24).
                KeyCode::Char { c: 't' } if key.mods.has(Mods::CTRL) => match kind {
                    PromptKind::Rename(id) => self.open_retitle(id),
                    PromptKind::RenameWorktree(id) => self.open_retitle_worktree(&id),
                    kind => self.overlay = Some(Overlay::Prompt { title, text, kind }),
                },
                KeyCode::Char { c } if !key.mods.has(Mods::CTRL) => {
                    text.push(c);
                    let text = kind.fit(&text);
                    self.overlay = Some(Overlay::Prompt { title, text, kind });
                }
                _ => self.overlay = Some(Overlay::Prompt { title, text, kind }),
            },
            Overlay::Confirm { action, text } => match (key.code, &action) {
                // "Keep the pin? [Y/n]": Enter keeps it.
                (KeyCode::Enter, Confirmed::KeepPin(_)) => {}
                (KeyCode::Char { c: 'n' | 'N' }, Confirmed::KeepPin(id)) => {
                    let id = id.clone();
                    self.request(
                        Pending::Done("unpinned".into()),
                        Request::ProjectPin { addr: id, profile: None },
                    );
                }
                (KeyCode::Char { c: 'y' | 'Y' }, _) => self.confirmed(action),
                // The setup checklist's split declined: it never starts, so the run is over.
                (
                    KeyCode::Char { c: 'n' | 'N' } | KeyCode::Esc | KeyCode::Enter,
                    Confirmed::Spawn(spec, _),
                ) => {
                    let name = spec.name.clone();
                    self.setup_spawned(name.as_deref(), false);
                }
                (KeyCode::Char { c: 'n' | 'N' } | KeyCode::Esc | KeyCode::Enter, _) => {}
                _ => self.overlay = Some(Overlay::Confirm { action, text }),
            },
            Overlay::Trust { scripts, then, mut scroll } => match key.code {
                KeyCode::Char { c: 'y' | 'Y' } => {
                    let req = Request::ProjectTrust {
                        addr: scripts.project.clone(),
                        fingerprint: scripts.fingerprint.clone(),
                    };
                    self.request(Pending::Trusted(then), req);
                }
                // Esc and q back out; n goes on without running the scripts.
                KeyCode::Esc | KeyCode::Char { c: 'q' } => self.toast("cancelled"),
                KeyCode::Char { c: 'n' | 'N' } => {
                    if let AfterTrust::Create(mut spec, split) = then {
                        // Still make the worktree, just without running its scripts.
                        spec.setup = false;
                        self.create_worktree(*spec, split);
                    }
                    self.toast_offer(
                        format!("{}'s scripts not trusted", scripts.project),
                        false,
                        run_offer("trust them after all", "project.trust"),
                    );
                }
                KeyCode::Down | KeyCode::Char { c: 'j' } => {
                    // Three header lines above the scripts.
                    let max =
                        (scripts.text.lines().count() + 3).saturating_sub(self.overlay_body_h(4));
                    scroll = (scroll + 1).min(max);
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll });
                }
                KeyCode::Up | KeyCode::Char { c: 'k' } => {
                    scroll = scroll.saturating_sub(1);
                    self.overlay = Some(Overlay::Trust { scripts, then, scroll });
                }
                _ => self.overlay = Some(Overlay::Trust { scripts, then, scroll }),
            },
        }
    }

    /// Text rows inside a full-height overlay box (help, explain, trust), less `chrome` rows.
    /// The settings panel (CFG1.1), on `key` when given (`ui.theme`).
    pub fn open_settings(&mut self, key: Option<&str>) {
        let (project, _) = self.context();
        let proj = project
            .and_then(|id| self.projects.iter().find(|p| p.id == id || p.slug == id))
            .map(|p| crate::settings::Proj {
                id: p.id.clone(),
                name: p.slug.clone(),
                root: p.root.clone(),
                pin: p.pin.clone(),
                profiles: self.profiles.iter().map(|x| x.name.clone()).collect(),
            });
        let mut panel = crate::settings::Panel::new(Config::path(&self.paths), proj);
        panel.remote = self.connect.remote.clone();
        if let Some(k) = key {
            panel.jump(k);
        }
        self.overlay = Some(Overlay::Settings(Box::new(panel)));
    }

    /// What the settings panel asked for.
    fn settings_actions(&mut self, acts: Vec<crate::settings::Action>) {
        use crate::settings::Action as A;
        for a in acts {
            match a {
                A::Close => self.overlay = None,
                A::Reload => self.reload_config_with(false),
                A::Toast(s) => self.toast(s),
                A::ToastErr(s) => self.toast_err(s),
                A::Run(id) => {
                    self.overlay = None;
                    self.run(&Command { action: id, arg: None });
                }
                // Tools run where the daemon runs: a remote one's file is the one to edit there.
                A::EditFile(..) | A::Daemon(None) if self.connect.remote.is_some() => {
                    self.overlay = None;
                    self.spawn_tool(
                        vec![self.daemon_ptyro(), "config".into(), "edit".into()],
                        None,
                        true,
                    );
                    self.toast(self.daemon_file_note());
                }
                A::Daemon(at) => {
                    self.overlay = None;
                    let mut argv = vec![self.daemon_ptyro(), "config".into(), "edit".into()];
                    argv.extend(at);
                    self.spawn_tool(argv, None, true);
                    self.toast(self.daemon_file_note());
                }
                A::EditFile(path, line) => {
                    self.overlay = None;
                    self.edit_file(path, line);
                }
                A::Pin { project, profile } => self.request(
                    Pending::PanelPin(project.clone()),
                    Request::ProjectPin { addr: project, profile },
                ),
            }
        }
    }

    /// ptyro as the daemon's computer runs it, for a tool session (those run there): this binary
    /// when the daemon is this computer's, else that computer's own (`PTYRO_REMOTE_BIN`, as the
    /// proxy finds it), never this one's path.
    pub(crate) fn daemon_ptyro(&self) -> String {
        if self.connect.remote.is_some() {
            return std::env::var("PTYRO_REMOTE_BIN").unwrap_or_else(|_| "ptyro".into());
        }
        std::env::current_exe()
            .map_or_else(|_| "ptyro".into(), |p| p.to_string_lossy().into_owned())
    }

    fn daemon_file_note(&self) -> String {
        format!(
            "the config file of the daemon on {}: what it reads (the screen's own settings stay in this computer's)",
            self.connect.remote.as_deref().unwrap_or("this computer")
        )
    }

    /// Open a file in `$VISUAL` / `$EDITOR`, full sized, at a line when the editor knows how.
    fn edit_file(&mut self, path: std::path::PathBuf, line: Option<usize>) {
        let editor = std::env::var("VISUAL")
            .or_else(|_| std::env::var("EDITOR"))
            .unwrap_or_else(|_| "vi".into());
        let mut argv: Vec<String> = editor.split_whitespace().map(str::to_owned).collect();
        let prog =
            argv.first().map(|p| p.rsplit('/').next().unwrap_or(p).to_owned()).unwrap_or_default();
        if let Some(l) = line
            && ["vi", "vim", "nvim", "nano", "emacs", "view", "less"].contains(&prog.as_str())
        {
            argv.push(format!("+{l}"));
        }
        argv.push(path.to_string_lossy().into_owned());
        self.spawn_tool(argv, None, true);
    }

    fn overlay_body_h(&self, chrome: u16) -> usize {
        let r = crate::ui::boxed(self.area, 0, self.area.height.saturating_sub(4));
        r.height.saturating_sub(chrome) as usize
    }

    fn confirmed(&mut self, action: Confirmed) {
        match action {
            Confirmed::Send(req, toast) => self.request(Pending::Done(toast), *req),
            Confirmed::Forget(id) => self.request(
                Pending::Forget(id.clone()),
                Request::ProjectRemove { addr: id, release: false },
            ),
            Confirmed::Again(mut req, then) => {
                if let Request::KbForget { confirmed, .. } | Request::KbRemove { confirmed, .. } =
                    req.as_mut()
                {
                    *confirmed = true;
                }
                self.request(*then, *req);
            }
            Confirmed::MeaningOn => self.meaning_on(),
            Confirmed::RestartDaemon => {
                self.run_cli(&["daemon".into(), "restart".into(), "--force".into()]);
            }
            Confirmed::Quit => {
                self.quitting = true;
                self.toast("stopping ptyro…");
                self.request(Pending::Quit, Request::Shutdown { force: true });
            }
            Confirmed::Stop(id) | Confirmed::Kill(id) | Confirmed::StopRemove(id) => {
                let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
                let addr = id.full();
                let (said, req) = match action {
                    Confirmed::Stop(_) => ("stopped", Request::Kill { addr, signal: None }),
                    Confirmed::Kill(_) => ("killed", Request::Kill { addr, signal: Some(9) }),
                    _ => ("stopped and removed", Request::Remove { addr, stop: true }),
                };
                self.stopping.insert(id);
                self.request(Pending::Done(format!("{said} {name}")), req);
            }
            Confirmed::Remove(id) => {
                let name = self.session(id).map(|s| s.name.clone()).unwrap_or_default();
                self.request(
                    Pending::Done(format!("removed {name}")),
                    Request::Remove { addr: id.full(), stop: false },
                );
            }
            Confirmed::Spawn(mut spec, split) => {
                spec.override_pin = true;
                spec.confirmed = true;
                self.spawn_spec(*spec, split);
            }
            Confirmed::Worktree(mut spec, split) => {
                spec.override_pin = true;
                spec.confirmed = true;
                self.create_worktree(*spec, split);
            }
            Confirmed::RemoveWorktree { id, force } => {
                let opts = RemoveOpts { force, stop_sessions: true, keep_branch: false };
                self.request(
                    Pending::Removed(id.clone()),
                    Request::WorktreeRemove { addr: id, opts },
                );
            }
            Confirmed::KeepPin(_) => {}
            Confirmed::Append(file, line) => self.append_line(file, line),
        }
    }

    pub(crate) fn picked(&mut self, target: Target, purpose: Purpose) {
        if let Purpose::Split(dir) = purpose {
            return match target {
                Target::Clone => self.split_clone(dir),
                Target::NewShell => self.split_shell(dir),
                Target::Session(id) => self.show(id, Some(dir)),
                _ => {}
            };
        }
        match (target, purpose) {
            (Target::Agent(a), Purpose::Agent(mut w)) => {
                w.agent = (a != "@shell").then_some(a);
                if w.name.is_some() {
                    // `N`: the target is the new worktree.
                    let project = w.project.clone().unwrap_or_default();
                    self.wizard_done(w, Target::NewWorktree(project));
                } else {
                    self.resolve_for(&w);
                    self.open_targets(w);
                }
            }
            (
                t @ (Target::NewWorktree(_) | Target::Worktree(_) | Target::Here),
                Purpose::Target(w),
            ) => self.wizard_done(w, t),
            // The wizard's other sources (UX1.10).
            (Target::Action(Command { action: "wizard.from", .. }), Purpose::Target(w)) => {
                self.overlay = Some(Overlay::Prompt {
                    title: "From which PR or issue? (its URL, `pr 12` or `issue 34`)".into(),
                    text: String::new(),
                    kind: PromptKind::WorkSource(w),
                });
            }
            (Target::Action(Command { action: "wizard.branch", .. }), Purpose::Target(w)) => {
                let project = w.project.clone().unwrap_or_default();
                self.request(Pending::Branches(Box::new(w)), Request::Branches { project });
            }
            (Target::Path(b), Purpose::Branch(w)) => {
                let project = w.project.clone().unwrap_or_default();
                let branch = b.to_string_lossy().into_owned();
                let w = Wizard {
                    name: w.name.clone().or_else(|| ptyro_core::names::from_text(&branch)),
                    branch: Some(branch),
                    ..w
                };
                self.wizard_done(w, Target::NewWorktree(project));
            }
            (Target::Workspace(name), _) => self.switch_workspace(name),
            // With other machines (MM1.B): which one, first.
            (Target::NewWorkspace, _) if !self.machines.is_empty() => {
                self.open_new_workspace_where()
            }
            (Target::NewWorkspace, _) => self.open_workspace_form(None),
            (Target::Machine(m), Purpose::MachineUnhide) => {
                if let Some((name, ws)) = m.split_once(':') {
                    let req = Request::MachineHide {
                        name: name.into(),
                        workspace: ws.into(),
                        hidden: false,
                    };
                    self.request(Pending::Done(format!("{m} is shown again")), req);
                }
            }
            (Target::Machine(m), Purpose::MachinePick(action)) => self.machine_on(action, m),
            (Target::Machine(m), Purpose::NewWorkspaceOn) => {
                self.open_workspace_form((!m.is_empty()).then_some(m))
            }
            (Target::Editor(name), Purpose::Editor(wt)) => self.open_editor(&wt, &name),
            (Target::NewShell, Purpose::Editor(wt)) => {
                self.spawn_spec(SpawnSpec { worktree: Some(wt), ..SpawnSpec::default() }, None)
            }
            (Target::Script(name), Purpose::Script(wt)) => self.run_script(wt, Some(name)),
            (Target::Worktree(id), Purpose::Gc) => {
                if let Some(w) = self.worktree(&id).cloned() {
                    self.confirm_remove(&w);
                }
            }
            (Target::Path(path), Purpose::Gc) => {
                self.overlay = Some(Overlay::Confirm {
                    text: format!(
                        "Delete the scratch directory {}? {} [y/N]",
                        path.display(),
                        ptyro_core::removal::SCRATCH
                    ),
                    action: Confirmed::Send(
                        Box::new(Request::ShellScratchRemove { path }),
                        "deleted".into(),
                    ),
                });
            }
            (Target::Path(v), Purpose::Library(f)) => self.library_picked(f, &v.to_string_lossy()),
            (Target::Path(path), Purpose::KbIngest) => self.open_ingest_form(Some(path)),
            (Target::NewProjectPath, Purpose::KbIngest) => self.open_ingest_form(None),
            (Target::GithubAccount, _) => self.open_account_form(),
            (Target::CloneRepo, _) => self.clone_repo(String::new()),
            (Target::Path(word), Purpose::CliPick(mut job)) => {
                job.done.push(word.to_string_lossy().into_owned());
                self.cli_step(*job);
            }
            (Target::Path(v), Purpose::KbPlace { root, group, machine }) => {
                self.sources_placed_pick(root, group, machine, &v.to_string_lossy())
            }
            (Target::Path(p), Purpose::Pin(project)) => self.request(
                Pending::Done("pinned".into()),
                Request::ProjectPin {
                    addr: project,
                    profile: Some(p.to_string_lossy().into_owned()),
                },
            ),
            (Target::Path(p), Purpose::WorkspaceProfile) => self.request(
                Pending::Done("workspace profile set".into()),
                Request::WorkspaceSet {
                    name: self.workspace.clone(),
                    profile: Some(p.to_string_lossy().into_owned()),
                    notify: None,
                },
            ),
            (Target::Path(n), Purpose::WorkspaceNotify) => self.request(
                Pending::Done("workspace notifications set".into()),
                Request::WorkspaceSet {
                    name: self.workspace.clone(),
                    profile: None,
                    notify: Some(n.to_string_lossy().into_owned()),
                },
            ),
            // Picked on its own: where it goes, on the form (SPEC §11.5a).
            (Target::Path(path), Purpose::AddProject(None)) => self.open_project_form(Some(path)),
            (Target::Path(path), purpose) => {
                let then = match purpose {
                    Purpose::AddProject(then) => then,
                    _ => None,
                };
                let workspace = Some(self.workspace.clone());
                self.request(
                    Pending::ProjectAdded(then),
                    Request::ProjectAdd { path, workspace, moved: false, separate: false },
                );
            }
            (Target::NewProjectPath, _) => self.open_project_form(None),
            (Target::AddProject, Purpose::Target(w)) => {
                self.pick_project(Some(AfterAdd::Targets(Box::new(w))))
            }
            (target, Purpose::Home) => self.home_picked(target),
            (Target::Fix(i), Purpose::Health) => self.fix(i),
            // A row's action: with that row selected, so it's what the action works on.
            (Target::Action(cmd), Purpose::RowMenu(row)) => {
                let rows = self.rows();
                // Its row went while the menu was open: running the action would hit whichever
                // row is nearest now (a kill meant for A landing on B).
                let Some(i) = rows.iter().position(|r| *r == row) else {
                    self.toast("that row is gone");
                    return;
                };
                self.set_sel(&rows, i);
                self.focus = Focus::Sidebar;
                self.run(&cmd);
            }
            (Target::Action(cmd), Purpose::ShellWatch(id)) if cmd.action == "shells.watch_set" => {
                self.shell_watch_picked(id, cmd.arg.as_deref().unwrap_or("done"));
            }
            (Target::Action(cmd), _) => self.run(&cmd),
            // From the palette: go to a worktree (its first session) or a project.
            (Target::Worktree(id), _) => {
                let rows = self.rows_with(&Row::Worktree(id.clone()));
                if let Some(i) = rows.iter().position(|r| *r == Row::Worktree(id.clone())) {
                    self.set_sel(&rows, i);
                }
                // One the tab (switched to the worktree's, if it had to) lists, so it doesn't
                // switch again.
                let shown = self.scope_shown();
                let mut there =
                    self.sessions.iter().filter(|s| s.worktree.as_deref() == Some(id.as_str()));
                let first = there.clone().next();
                match there.find(|s| shown.is_none_or(|t| t.keeps_session(s))).or(first) {
                    Some(s) => {
                        let sid = s.id;
                        self.show(sid, None);
                    }
                    None => self.focus = Focus::Sidebar,
                }
            }
            (Target::Project(id), _) => {
                self.collapsed.remove(&id);
                let rows = self.rows_with(&Row::Project(id.clone()));
                if let Some(i) = rows.iter().position(|r| *r == Row::Project(id.clone())) {
                    self.set_sel(&rows, i);
                }
                self.focus = Focus::Sidebar;
            }
            (Target::RunScript(wt, name), _) => self.run_script(wt, Some(name)),
            (Target::Session(id), _) => self.pick(id),
            (Target::Setting(key), _) => self.open_settings(Some(&key)),
            (Target::Tab(scope), _) => self.set_scope(scope),
            (Target::Theme(name), _) => {
                let done = if no_color() {
                    format!("theme {name} kept as ui.theme; NO_COLOR is set, so there is no colour")
                } else {
                    format!("theme {name} (kept as ui.theme)")
                };
                self.set_config("ui.theme", &name, &done);
            }
            (Target::NewShell, _) => self.spawn(Vec::new(), None, None),
            _ => {}
        }
    }

    /// What the prompt's text would do, checked on every keystroke and shown under it: `Err`
    /// is a problem (⏎ is refused until it's fixed), `Ok(Some)` a note. The daemon checks
    /// again; this only says it sooner, mirroring its rules from what the TUI already knows.
    pub(crate) fn prompt_check(
        &self,
        kind: &PromptKind,
        text: &str,
    ) -> Result<Option<String>, String> {
        let t = text.trim();
        let name = |t: &str| ptyro_core::names::problem(t).map_or(Ok(()), Err);
        match kind {
            PromptKind::Rename(id) => {
                let me = self.session(*id);
                let machine = me.and_then(|s| s.machine.as_deref());
                if t.is_empty() || me.is_some_and(|s| bare(machine, &s.name) == t) {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                // Unique per project (SPEC §2.3): another project's session may share it.
                let project = me.and_then(|s| s.project.clone());
                if self.sessions.iter().any(|s| {
                    s.id != *id
                        && s.machine.as_deref() == machine
                        && bare(machine, &s.name) == t
                        && s.project == project
                }) {
                    return Err(match project.as_deref().and_then(|p| self.project(p)) {
                        Some(p) => format!("a session named {t} exists in {}", p.slug),
                        None => format!("a session named {t} exists"),
                    });
                }
            }
            PromptKind::RenameWorkspace(old) => {
                let machine = self.workspace_machine(old);
                let old = bare(machine.as_deref(), old);
                if old == "main" {
                    return Err("the main workspace can't be renamed".into());
                }
                if t.is_empty() || t == old {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                if self.workspaces.iter().any(|w| w.name == on_machine(machine.as_deref(), t)) {
                    return Err(format!("workspace {t} exists"));
                }
            }
            // Unique among the project's worktrees (SPEC §2.3).
            PromptKind::RenameWorktree(id) => {
                let Some(wt) = self.worktree(id) else { return Ok(None) };
                if t.is_empty() || t == wt.name {
                    return Ok(Some("unchanged".into()));
                }
                name(t)?;
                if self
                    .worktrees
                    .iter()
                    .any(|w| w.id != wt.id && w.project == wt.project && w.name == t)
                {
                    return Err(format!("{}/{t} exists", wt.project_slug));
                }
            }
            PromptKind::RenameProject(id) => {
                let Some(p) = self.project(id) else { return Ok(None) };
                let machine = p.machine.as_deref();
                if t.is_empty() || t == bare(machine, &p.slug) {
                    return Ok(Some("unchanged".into()));
                }
                if let Some(p) = ptyro_core::names::slug_problem(t) {
                    return Err(p);
                }
                if self.projects.iter().any(|o| o.id != p.id && o.slug == on_machine(machine, t)) {
                    return Err(format!("a project named {t} exists"));
                }
            }
            _ => {}
        }
        Ok(None)
    }

    fn prompt_done(&mut self, text: String, kind: PromptKind) {
        match kind {
            PromptKind::Command(w) => {
                // Run through the daemon's shell, so pipes, quotes and $VARS work as typed;
                // nothing typed is a shell.
                let command = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let cwd =
                    if w.worktree.is_some() { std::path::PathBuf::new() } else { self.here() };
                self.spawn_spec(
                    SpawnSpec { command, worktree: w.worktree, cwd, ..SpawnSpec::default() },
                    w.split,
                );
            }
            PromptKind::KbFind => self.library_find(&text),
            kind @ (PromptKind::KbShow | PromptKind::KbForget) => self.library_typed(&kind, &text),
            PromptKind::ShellMove(id) => self.shell_move_typed(id, &text),
            PromptKind::ShellJoin(id) => self.window_join_typed(id, &text),
            PromptKind::ShellMatch(id) => {
                let re = text.trim().to_owned();
                if !re.is_empty() {
                    self.set_watch(id, Some(ptyro_core::session::Watch::Match { re }));
                }
            }
            PromptKind::Retitle(id) => {
                let title = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let done = if title.is_some() { "retitled" } else { "title cleared" };
                self.request(
                    Pending::Done(done.into()),
                    Request::Retitle { addr: id.full(), title, worktree: false },
                );
            }
            PromptKind::CliAsk(job) => self.cli_answer(*job, &text),
            PromptKind::RenameWorkspace(old) => {
                let machine = self.workspace_machine(&old);
                let new_name = on_machine(machine.as_deref(), text.trim());
                if !text.trim().is_empty() && new_name != old {
                    // The name changes here once the daemon has accepted it: it refuses `main`
                    // and bad names, and a rename that failed must not leave this TUI on a
                    // workspace that doesn't exist.
                    self.request(
                        Pending::WorkspaceRenamed(new_name.clone()),
                        Request::WorkspaceRename { name: old, new_name },
                    );
                }
            }
            PromptKind::RenameWorktree(id) => {
                let name = text.trim().to_owned();
                if !name.is_empty() && self.worktree(&id).is_some_and(|w| w.name != name) {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::WorktreeRename { addr: id, name },
                    );
                }
            }
            PromptKind::RenameProject(id) => {
                let name = text.trim().to_owned();
                if !name.is_empty()
                    && self
                        .project(&id)
                        .is_some_and(|p| bare(p.machine.as_deref(), &p.slug) != name)
                {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::ProjectRename { addr: id, name },
                    );
                }
            }
            PromptKind::WorkSource(w) => match work_source(&text) {
                Some((pr, issue)) => {
                    let project = w.project.clone().unwrap_or_default();
                    self.wizard_done(Wizard { pr, issue, ..w }, Target::NewWorktree(project));
                }
                None => self.toast_err("not a PR or issue: paste its GitHub URL, or `pr 12`"),
            },
            PromptKind::RetitleWorktree(id) => {
                let title = Some(text.trim().to_owned()).filter(|t| !t.is_empty());
                let done = if title.is_some() { "retitled" } else { "title cleared" };
                self.request(
                    Pending::Done(done.into()),
                    Request::Retitle { addr: id, title, worktree: true },
                );
            }
            PromptKind::Broadcast(ids) => {
                if text.trim().is_empty() {
                    return;
                }
                for id in &ids {
                    let req = Request::SendText {
                        addr: id.full(),
                        text: text.clone(),
                        enter: true,
                        // Each gets it once it's ready (never typed into a dialog).
                        wait_ready_ms: Some(120_000),
                        once: None,
                    };
                    self.request(Pending::Done(String::new()), req);
                }
                self.toast(format!("sent to {} session(s), each once it's ready", ids.len()));
                self.marked.clear();
            }
            PromptKind::Rename(id) => {
                let name = text.trim().to_owned();
                let same =
                    self.session(id).is_some_and(|s| bare(s.machine.as_deref(), &s.name) == name);
                if !name.is_empty() && !same {
                    self.request(
                        Pending::Done(format!("renamed to {name}")),
                        Request::Rename { addr: id.full(), name },
                    );
                }
            }
        }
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

    // ── workspaces, projects, worktrees ─────────────────────────────────────

    pub fn tree(&self) -> tree::Inputs<'_> {
        tree::Inputs {
            workspaces: &self.workspaces,
            projects: &self.projects,
            worktrees: &self.worktrees,
            sessions: &self.sessions,
            collapsed: &self.collapsed,
            show: self.show,
            scope: self.scope_shown(),
            shells: self.config.shell.section,
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        self.tree().rows()
    }

    /// The workspace's sessions in tree order (collapsed ones included).
    pub fn ordered(&self) -> Vec<SessionId> {
        self.tree().sessions()
    }

    /// Visible session rows, in order: what `1`–`9` pick. SHELLS have their own numbers
    /// (`Alt-1…9`, SPEC §23.6), so they aren't counted.
    pub fn numbered(&self) -> Vec<SessionId> {
        self.numbered_from(&self.rows())
    }

    pub fn numbered_from(&self, rows: &[Row]) -> Vec<SessionId> {
        rows.iter()
            .filter_map(|r| match r {
                Row::Session(id) if !self.session(*id).is_some_and(|s| s.loose) => Some(*id),
                _ => None,
            })
            .collect()
    }

    pub fn worktree(&self, id: &str) -> Option<&WorktreeInfo> {
        self.worktrees.iter().find(|w| w.id == id)
    }

    /// The machine a workspace (by name) is mirrored from, if any.
    fn workspace_machine(&self, name: &str) -> Option<String> {
        self.workspaces.iter().find(|w| w.name == name).and_then(|w| w.machine.clone())
    }

    pub fn project(&self, id: &str) -> Option<&ProjectInfo> {
        self.projects.iter().find(|p| p.id == id)
    }

    pub fn profile(&self, name: &str) -> Option<&ProfileInfo> {
        self.profiles.iter().find(|p| p.name == name)
    }

    pub fn profile_label(&self, name: &str) -> String {
        self.profile(name).map_or_else(|| name.to_owned(), |p| p.label.clone())
    }

    pub fn workspace_profile(&self) -> String {
        self.workspaces
            .iter()
            .find(|w| w.name == self.workspace)
            .map_or_else(|| ptyro_core::model::DEFAULT_PROFILE.into(), |w| w.profile.clone())
    }

    /// The worktree (and project) a new session would go in: the selected sidebar row's, else
    /// the focused session's, else the workspace's first project's main checkout.
    pub fn context(&self) -> (Option<String>, Option<String>) {
        if let Some(p) = &self.context_hint {
            return (Some(p.clone()), self.root_of(p));
        }
        if self.focus == Focus::Sidebar
            && let Some(r) = self.selected_row()
        {
            match &r {
                Row::Project(p) => {
                    let root = self
                        .worktrees
                        .iter()
                        .find(|w| w.project == *p && w.is_root)
                        .map(|w| w.id.clone());
                    return (Some(p.clone()), root);
                }
                Row::Worktree(w) => {
                    return (self.worktree(w).map(|x| x.project.clone()), Some(w.clone()));
                }
                Row::Session(id) | Row::Quick(id) => {
                    if let Some(s) = self.session(*id) {
                        return (s.project.clone(), s.worktree.clone());
                    }
                }
                // A workspace's header: its first project's main checkout.
                Row::Workspace(w) => {
                    let first = self.tree().project_ids_of(w).into_iter().next();
                    let root = first.as_deref().and_then(|p| self.root_of(p));
                    return (first, root);
                }
                Row::Group(_) | Row::Shells(_) | Row::ShellNew(_) => return (None, None),
            }
        }
        if let Some(s) = self.focused_session().and_then(|id| self.session(id)) {
            if s.project.is_some() {
                return (s.project.clone(), s.worktree.clone());
            }
            // A shell of SHELLS is nobody's worktree (SPEC §23.6): no project here.
            if s.loose {
                return (None, None);
            }
        }
        let first = self
            .tree()
            .project_ids_of(&self.workspace)
            .into_iter()
            .next()
            .or_else(|| self.tree().project_ids().into_iter().next());
        let root = first
            .as_ref()
            .and_then(|p| self.worktrees.iter().find(|w| w.project == *p && w.is_root))
            .map(|w| w.id.clone());
        (first, root)
    }

    /// `w` (MM1.B: every workspace is on screen): go to a workspace's header, unfolded, in the
    /// sidebar. The panes stay as they are.
    pub fn switch_workspace(&mut self, name: String) {
        self.collapsed.remove(&tree::fold_key(&name));
        self.focus = Focus::Sidebar;
        self.sidebar_zoom = false;
        if !self.sidebar {
            self.sidebar = true;
            self.view_changed();
        }
        let rows = self.rows_with(&Row::Workspace(name.clone()));
        match rows.iter().position(|r| *r == Row::Workspace(name.clone())) {
            Some(i) => self.set_sel(&rows, i),
            None => self.enter_workspace(name.clone()),
        }
        self.toast(format!("workspace {}", crate::ui::workspace_label(&name)));
    }

    /// Apply a loaded workspace view (or a fresh layout).
    pub fn apply_view(&mut self, view: Option<serde_json::Value>) {
        self.layout = Layout::default();
        self.panes = HashMap::from([(1, PaneState::default())]);
        self.focused = 1;
        self.zoom = false;
        self.drawer = None;
        self.kept = None;
        let ordered = self.ordered();
        let quick: Vec<SessionId> =
            self.sessions.iter().filter(|s| s.quick).map(|s| s.id).collect();
        if let Some(saved) = view.and_then(|v| serde_json::from_value::<SavedView>(v).ok()) {
            self.layout = saved.layout.sanitize();
            self.panes = self
                .layout
                .panes()
                .into_iter()
                .map(|p| {
                    let session = saved
                        .panes
                        .get(&p)
                        .cloned()
                        .flatten()
                        .and_then(|s| s.parse::<SessionId>().ok())
                        .filter(|id| ordered.contains(id) || quick.contains(id));
                    (p, PaneState { session, ..PaneState::default() })
                })
                .collect();
            self.focused =
                if self.layout.contains(saved.focus) { saved.focus } else { self.layout.first() };
            self.zoom = saved.zoom;
            self.sidebar = saved.sidebar;
            self.sidebar_width = saved.sidebar_width.clamp(12, SIDEBAR_MAX);
            self.show = saved.show;
            self.scope = saved.scope;
            self.restore_drawer(saved.drawer, saved.drawer_share);
            let known: Vec<SessionId> = ordered.iter().chain(&quick).copied().collect();
            self.restore_kept(saved.kept, &known);
        }
        self.settle_empty_panes(&ordered);
        self.sync();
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
