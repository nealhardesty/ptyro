//! The client/daemon protocol (SPEC §6): message types, framing and encoding.
//!
//! Frames are `u32` big-endian length + payload (max 16 MiB). Payloads are MessagePack with named
//! fields, or JSON for debugging. Each frame identifies its own encoding: every message is a map,
//! so a JSON payload starts with `{` while a MessagePack map never does. The daemon answers each
//! client in the encoding of its `Hello`.

use std::path::PathBuf;

use ptyro_core::input::InputEvent;
use ptyro_core::model::{
    DiffDoc, GcEntry, ProfileInfo, ProfileReason, ProjectInfo, RemoveOpts, ScriptsInfo,
    WorkspaceInfo, WorktreeInfo, WorktreeSpec,
};
use ptyro_core::screen::{ScreenDelta, ScrollbackDoc};
use ptyro_core::session::{HistoryEntry, LastLaunch, SessionInfo, SpawnSpec, Watch};
use ptyro_core::status::{Alert, AttentionKind, Usage};
use ptyro_core::{ClientId, Error, SessionId, TermSize};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const MAX_FRAME: usize = 16 * 1024 * 1024;

/// The largest message a browser may send `ptyro serve` (H2.7): 4 MiB (a large paste), with room for the rest of the request. The limit
/// applies before login too (the WebSocket library can't change it afterwards), so it is what an
/// unauthenticated peer can make the server hold per pending login. Replies are not limited by it.
pub const MAX_CLIENT_MESSAGE: usize = (4 << 20) + (256 << 10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub major: u16,
    pub minor: u16,
}

/// This build's protocol version. A different `major` is rejected (SPEC §6.3).
pub const PROTO: Version = Version { major: 1, minor: 70 };

/// Requests an older ptyro answered and this one no longer has (the pare-down, 2026-11-17;
/// chats, 2026-12-08): the request's `t`, what went, and when. A client that still sends one is
/// told so, not "unreadable".
pub const RETIRED_REQUESTS: &[(&str, &str, &str)] = &[
    ("cs", "change sets", "2026-11-17"),
    ("run_list", "runs", "2026-11-17"),
    ("run_get", "runs", "2026-11-17"),
    ("run_events", "runs", "2026-11-17"),
    ("run_cancel", "runs", "2026-11-17"),
    ("run_retry", "runs", "2026-11-17"),
    ("run_fork", "runs", "2026-11-17"),
    ("recipe_list", "recipes", "2026-11-17"),
    ("recipe_show", "recipes", "2026-11-17"),
    ("recipe_run", "recipes", "2026-11-17"),
    ("gate_list", "gates", "2026-11-17"),
    ("gate_resolve", "gates", "2026-11-17"),
    ("fanout", "fan-out", "2026-11-17"),
    ("compare", "fan-out", "2026-11-17"),
    ("pick", "fan-out", "2026-11-17"),
    ("discard", "fan-out", "2026-11-17"),
    ("iterate", "fan-out", "2026-11-17"),
    ("msg_post", "agent mail", "2026-11-17"),
    ("msg_check", "agent mail", "2026-11-17"),
    ("msg_ack", "agent mail", "2026-11-17"),
    ("msg_list", "agent mail", "2026-11-17"),
    ("lease_claim", "file leases", "2026-11-17"),
    ("lease_release", "file leases", "2026-11-17"),
    ("lease_list", "file leases", "2026-11-17"),
    ("radar", "the collision radar", "2026-11-17"),
    ("lead_start", "lead agents", "2026-11-17"),
    ("lead", "lead agents", "2026-11-17"),
    ("worktree_diff", "the diff inspector", "2026-11-17"),
    ("worktree_log", "the diff inspector", "2026-11-17"),
    ("worktree_commit", "committing from ptyro", "2026-11-17"),
    ("worktree_integrate", "integrating worktrees", "2026-11-17"),
    ("worktree_finish", "finishing worktrees", "2026-11-17"),
    ("pr_get", "pull requests", "2026-11-17"),
    ("pr_create", "pull requests", "2026-11-17"),
    ("pr_fix", "pull requests", "2026-11-17"),
    ("pr_automerge", "pull requests", "2026-11-17"),
    ("pr_watch", "pull requests", "2026-11-17"),
    ("pr_reply", "pull requests", "2026-11-17"),
    ("review_add", "review", "2026-11-17"),
    ("review_list", "review", "2026-11-17"),
    ("review_remove", "review", "2026-11-17"),
    ("review_send", "review", "2026-11-17"),
    ("review_queue", "the review queue", "2026-11-17"),
    ("review_done", "the review queue", "2026-11-17"),
    ("set_verify", "verified-done", "2026-11-17"),
    ("scratch_get", "the scratchpad", "2026-11-17"),
    ("scratch_put", "the scratchpad", "2026-11-17"),
    ("scratch_add", "the scratchpad", "2026-11-17"),
    ("scratch_todo", "the scratchpad", "2026-11-17"),
    ("scratch_mark", "the scratchpad", "2026-11-17"),
    ("scratch_history", "the scratchpad", "2026-11-17"),
    ("scratch_restore", "the scratchpad", "2026-11-17"),
    ("scratch_pane", "the scratchpad", "2026-11-17"),
    ("inbox", "the inbox", "2026-11-17"),
    ("inbox_mark", "the inbox", "2026-11-17"),
    ("worktree_archive", "archived worktrees", "2026-11-17"),
    ("worktree_restore", "archived worktrees", "2026-11-17"),
    ("worktree_archive_delete", "archived worktrees", "2026-11-17"),
    ("worktree_archive_get", "archived worktrees", "2026-11-17"),
    ("worktree_archives", "archived worktrees", "2026-11-17"),
    ("worktree_pair", "pair mode", "2026-11-17"),
    ("worktree_lock", "locking worktrees by hand", "2026-11-17"),
    ("worktree_rename_branch", "renaming a worktree's branch", "2026-11-17"),
    ("project_suggest", "setup suggestions", "2026-11-17"),
    ("project_line_endings", "rewriting scripts' line endings", "2026-11-17"),
    ("convert", "structured sessions (`convert`, `new --structured`)", "2026-11-17"),
    ("chat_get", "structured sessions' chat view", "2026-11-17"),
    ("summarize", "session summaries", "2026-11-17"),
    ("adopt", "adopting an agent started by hand", "2026-11-17"),
    ("report", "`ptyro report`", "2026-11-17"),
    ("replay", "replaying recordings", "2026-11-17"),
    ("export", "exporting recordings", "2026-11-17"),
    ("chat_branch", "chat branches", "2026-11-17"),
    ("chat_fork", "forks and side chats", "2026-11-17"),
    ("chat_presets", "chat tool presets", "2026-11-17"),
    ("chat_compare", "comparing agents' answers", "2026-11-17"),
    ("chat_pick", "comparing agents' answers", "2026-11-17"),
    ("chat_import", "importing the agents' own histories", "2026-11-17"),
    ("chat_new", "chats", "2026-12-08"),
    ("chat_list", "chats", "2026-12-08"),
    ("chat_read", "chats", "2026-12-08"),
    ("chat_send", "chats", "2026-12-08"),
    ("chat_retry", "chats", "2026-12-08"),
    ("chat_edit", "chats", "2026-12-08"),
    ("chat_search", "chats", "2026-12-08"),
    ("chat_find", "chats", "2026-12-08"),
    ("chat_answer", "chats", "2026-12-08"),
    ("chat_stop", "chats", "2026-12-08"),
    ("chat_update", "chats", "2026-12-08"),
    ("chat_delete", "chats", "2026-12-08"),
    ("chat_export", "chats", "2026-12-08"),
    ("chat_task", "chats", "2026-12-08"),
    ("chat_subscribe", "chats", "2026-12-08"),
    ("chat_unsubscribe", "chats", "2026-12-08"),
];

/// A checkpoint of a session's worktree, taken after an agent turn (SPEC §15.6.6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkpoint {
    pub n: u32,
    pub session: String,
    pub at_ms: u64,
    /// The agent turn it closed.
    pub turn: u32,
    /// The checkpoint commit (HEAD plus uncommitted work); `ref` names it.
    pub sha: String,
    #[serde(rename = "ref")]
    pub refname: String,
    pub head: String,
    pub files: u32,
}

/// What a request this ptyro no longer has did, and the day it went (see
/// [`RETIRED_REQUESTS`]): `("the scratchpad", "2026-11-17")`.
pub fn retired_what(t: &str) -> Option<(&'static str, &'static str)> {
    RETIRED_REQUESTS.iter().find(|(name, ..)| *name == t).map(|(_, what, when)| (*what, *when))
}

/// The answer to a request this ptyro no longer has (see [`RETIRED_REQUESTS`]); `None` for any
/// other `t`.
pub fn retired_request(t: &str) -> Option<Error> {
    let (what, when) = retired_what(t)?;
    Some(Error::invalid(format!(
        "this ptyro no longer has {what} (removed {when}); the client that asked is older than the daemon: update it (`ptyro update`)"
    )))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClientKind {
    Tui,
    Cli,
    Hook,
    Web,
    Mobile,
    Proxy,
    Test,
    /// Another machine's daemon mirroring this one (MM1.B): it is answered with this machine's
    /// own workspaces, never ones this daemon mirrors, and its requests are never routed on.
    Machine,
}

/// What the client knows about the terminal it runs in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OuterTerm {
    /// Default colours, queried with OSC 10/11 at startup (SPEC §5.6).
    #[serde(default)]
    pub fg: Option<[u8; 3]>,
    #[serde(default)]
    pub bg: Option<[u8; 3]>,
    #[serde(default)]
    pub kitty_keyboard: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClientInfo {
    pub kind: ClientKind,
    pub version: String,
    pub pid: u32,
    #[serde(default)]
    pub outer: Option<OuterTerm>,
    /// A paired device's token (M9.2). Required for `web` and `mobile` clients, which the
    /// daemon then holds to the device's scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// How the client reached the daemon, for the audit trail: `ssh://host` (`--remote`),
    /// `ws:<peer>` (set by `ptyro serve`, never by the browser).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

/// What a paired device may do (M9.2). Each scope includes the ones before it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Watch: sessions, screens, status, alerts.
    Read,
    /// Also answer permission prompts, clear attention, mute.
    Approve,
    /// Also type into sessions and stop, resume or start configured agents.
    Control,
    /// Everything a local client can do (spawn any command, change config, upgrade). The
    /// default when a pairing names no scope: the whole web app needs it, and every place that
    /// pairs says so in plain words.
    #[default]
    Full,
}

impl Scope {
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Approve => "approve",
            Self::Control => "control",
            Self::Full => "full",
        }
    }
}

impl std::str::FromStr for Scope {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Ok(match s {
            "read" => Self::Read,
            "approve" => Self::Approve,
            "control" => Self::Control,
            "full" => Self::Full,
            _ => return Err(format!("unknown scope {s:?} (read, approve, control, full)")),
        })
    }
}

/// A paired device (M9.2); its token is stored only as a hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub scope: Scope,
    pub created_ms: u64,
    #[serde(default)]
    pub last_seen_ms: Option<u64>,
    #[serde(default)]
    pub last_via: Option<String>,
    /// Web Push subscriptions it registered.
    #[serde(default)]
    pub push: u32,
    /// Its pairing code hasn't been claimed yet (it has no token).
    #[serde(default)]
    pub pending: bool,
    /// Another machine's daemon (MM1.B), not a person's device.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub machine: bool,
}

/// A browser's Web Push subscription (`PushSubscription.toJSON()`, flattened).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PushSub {
    pub endpoint: String,
    /// The browser's P-256 public key, base64url.
    pub p256dh: String,
    /// The 16-byte auth secret, base64url.
    pub auth: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScreenFormat {
    #[default]
    Plain,
    Ansi,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Short-lived wire messages: boxing the big variant (a root's options) would buy nothing.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Request {
    Spawn {
        spec: SpawnSpec,
    },
    List,
    Get {
        addr: String,
    },
    /// `signal: None` stops the session (SPEC §7.3): an agent is interrupted and given a moment
    /// to exit, then the process group gets HUP, TERM and KILL. `Some(n)` sends that signal at
    /// once (kill: 9). Either way the session stays listed.
    Kill {
        addr: String,
        #[serde(default)]
        signal: Option<i32>,
    },
    /// Forget an ended session. A live one is refused, unless `stop` (1.38): stop it, then
    /// forget it.
    Remove {
        addr: String,
        #[serde(default)]
        stop: bool,
    },
    Rename {
        addr: String,
        name: String,
    },
    /// Bytes to a session's input exactly as given: no paste brackets, no Enter (`send --raw`).
    SendBytes {
        addr: String,
        bytes: Vec<u8>,
    },
    SendText {
        addr: String,
        text: String,
        #[serde(default)]
        enter: bool,
        /// Wait (up to this many ms) until an agent is ready for input before typing: the reply
        /// comes once it was typed, or `timeout` (SPEC §8.2 readiness).
        #[serde(default)]
        wait_ready_ms: Option<u64>,
        /// The client's name for this send (1.52, WEB2.3): the same name again from the same
        /// device within ten minutes is answered as the first was, and nothing is typed twice
        /// (a retry after the connection dropped).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        once: Option<String>,
    },
    ReadScreen {
        addr: String,
        #[serde(default)]
        format: ScreenFormat,
    },
    Status,
    /// `force`: stop even with live sessions.
    Shutdown {
        #[serde(default)]
        force: bool,
    },
    /// Live upgrade (SPEC §4.5): re-exec into `binary` (default: the ptyro on disk), keeping
    /// every session. Answered before the handoff starts.
    Upgrade {
        #[serde(default)]
        binary: Option<PathBuf>,
    },
    /// Pair a device (M9.2): from this machine, or from a device with `full` scope. Answers a pairing
    /// code (`Pairing`): single-use, short-lived, what `ptyro pair` prints. The device's token
    /// comes from claiming it.
    DevicePair {
        name: String,
        #[serde(default)]
        scope: Scope,
        /// A machine, not a person's device (MM1.B): its connections are links (`Machine`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        machine: bool,
    },
    /// Exchange a pairing code for the device's token (`Paired`), once. `ptyro serve` sends it
    /// for the web app's `POST /api/pair`; `via` is where the device came from.
    DeviceClaim {
        code: String,
        #[serde(default)]
        via: Option<String>,
        /// A machine code's claimer says what it is called (protocol 1.39): the device is named
        /// after it (`bear`, `bear-2` when that's taken), not `machine`. Ignored for a person's
        /// device, whose name the one who paired it chose.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    DeviceList,
    DeviceRevoke {
        id: String,
    },
    /// The daemon's VAPID public key for `PushManager.subscribe` (M9.4).
    PushKey,
    /// Register (or replace) this device's push subscription.
    PushSubscribe {
        sub: PushSub,
    },
    PushUnsubscribe {
        endpoint: String,
    },
    /// Send a test notification to this device (or, locally, to every subscription).
    PushTest,
    /// Change what a session (`worktree`: a worktree) is titled, for people to read; `None`
    /// clears it (UX1.24). Its name, the address, stays.
    Retitle {
        addr: String,
        #[serde(default)]
        title: Option<String>,
        #[serde(default)]
        worktree: bool,
    },
    /// The quick terminal (UX1.25) of `worktree` (an address), else of the worktree `cwd` is in,
    /// else of `cwd`: one shell each, reused. With `create`, one starts when there's none
    /// (spawned as `Spawn` would, `env` and `size` included). Replies `Session`.
    QuickShell {
        #[serde(default)]
        worktree: Option<String>,
        cwd: PathBuf,
        #[serde(default)]
        create: bool,
        #[serde(default)]
        env: BTreeMap<String, String>,
        #[serde(default)]
        size: Option<TermSize>,
        /// Its home workspace, for one outside any project (default `main`).
        #[serde(default)]
        workspace: Option<String>,
    },
    /// SHELLS (SPEC §23.3, protocol 1.29): give the loose session `addr` the number `slot` in its
    /// workspace; one already there swaps with it. Replies `Session`.
    ShellMove {
        addr: String,
        slot: u32,
    },
    /// SHELLS (SPEC §23.8): `loose` sets a worktree's session loose into its workspace's SHELLS
    /// (the next free number); `!loose` adopts a loose one into `worktree` (else the worktree its
    /// directory is in), giving up its number. Replies `Session`.
    ShellPlace {
        addr: String,
        loose: bool,
        #[serde(default)]
        worktree: Option<String>,
    },
    /// SHELLS (SPEC §23.8): delete a scratch shell's directory left behind (one `Gc` lists),
    /// with what is in it. Refused for one a live shell still uses, or anywhere else. Replies
    /// `Removed`.
    ShellScratchRemove {
        path: PathBuf,
    },
    /// SHELLS (SPEC §23.9): watch a session for its command's end, output, silence or a match;
    /// `None` stops watching. Replies `Session`.
    ShellWatch {
        addr: String,
        #[serde(default)]
        watch: Option<Watch>,
    },
    /// SHELLS windows (SPEC §23.17, protocol 1.30): a copy of the loose session `addr` (a shell
    /// in its live directory, under its profile) as a new pane of its window, beside it
    /// (`right`) or below it (`down`). `env` and `size` are the client's, as for `Spawn`.
    /// Replies `Session` (the new pane).
    ShellSplit {
        addr: String,
        #[serde(default)]
        dir: ptyro_core::window::SplitDir,
        #[serde(default)]
        env: BTreeMap<String, String>,
        #[serde(default)]
        size: Option<TermSize>,
    },
    /// SHELLS windows (SPEC §23.17): move the loose session `addr` into window `into` of its
    /// workspace as a new pane (`dir` from that window's focused pane), or with no `into` out of
    /// its window to a number of its own (tmux's `join-pane` and `break-pane`). Replies `Session`.
    ShellJoin {
        addr: String,
        #[serde(default)]
        into: Option<u32>,
        #[serde(default)]
        dir: ptyro_core::window::SplitDir,
    },
    /// SHELLS windows (SPEC §23.17): the arrangement of the window `addr` is a pane of (shares,
    /// focus, zoom), as a client changed it. Fitted to the window's panes. Replies `Session`.
    ShellLayout {
        addr: String,
        layout: ptyro_core::window::WindowLayout,
    },
    /// Setup (SPEC §24.2, protocol 1.31): the checklist on the daemon's machine: what is
    /// installed, and what installing `picks` (item ids, commands and names too, `github-cli`) with what
    /// they need would run; `None`, the defaults. Replies `SetupPlan`.
    SetupPlan {
        #[serde(default)]
        picks: Option<Vec<String>>,
    },
    /// Setup (protocol 1.31): install `picks` and what they need on the daemon's machine, one
    /// run at a time. Steps that need administrator rights are never run here (a password never
    /// goes over the network): each is reported with its command. Progress comes as
    /// `SetupProgress` events. Replies `SetupStarted`.
    SetupRun {
        picks: Vec<String>,
        /// Protocol 1.36 (BOOT7): the agents installed another way to move to the recommended
        /// installer (the person ticked the offer, or chose Move). Every other agent installed
        /// another way stays as it is (updated its own way), so a client that names none, or
        /// predates this, never moves anything.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        moves: Vec<String>,
    },
    /// The agents out of date on the daemon's machine (BOOT5, protocol 1.35), as its daily look
    /// remembered them (installed versions asked again, never the network), less what
    /// `updates.ignore` skips; none with `updates.check = "off"`. `note`: also the start-up
    /// note's, those not said yet, now marked said (once per new version). Replies `Updates`.
    Updates {
        #[serde(default)]
        note: bool,
    },
    /// The other machines this daemon mirrors (MM1.B). Replies `Machines`.
    MachineList,
    /// Mirror another machine: checked first (it must answer, and run this version, unless
    /// `force`), then kept. `name` defaults to what it calls itself. `token`: from claiming its
    /// `machine pair` code (`Token` transport). Replies `Machine`.
    MachineAdd {
        #[serde(default)]
        name: Option<String>,
        transport: ptyro_core::model::MachineTransport,
        #[serde(default)]
        token: Option<String>,
        #[serde(default)]
        force: bool,
        /// The id of the device that claim made there (1.70, MM1.D): `MachineRemove` revokes
        /// it over the link while the link is up.
        #[serde(default)]
        device: Option<String>,
    },
    /// Stop mirroring it (its token is deleted here, and its device there revoked over the
    /// link while it is up, 1.70; else revoke it there too). Replies `Done`.
    MachineRemove {
        name: String,
    },
    /// Show or hide one of its workspaces here (nothing changes there). Replies `Machine`.
    MachineHide {
        name: String,
        workspace: String,
        hidden: bool,
    },
    /// Try its link again now. Replies `Machine`.
    MachineRetry {
        name: String,
    },
    /// Have that machine update its own ptyro (1.40, SPEC §24.8): over a connection of its own,
    /// whatever the link's state (a version mismatch included), it is sent `SelfUpdate`. Replies
    /// `Session` (the session there, its name qualified `turkey:…`).
    MachineUpdate {
        name: String,
    },
    /// Update this machine's own ptyro (1.40): `ptyro update ptyro --yes --here` in a session of
    /// its own on this daemon (it survives the daemon's live upgrade at its end). Refused for a
    /// binary an administrator or a package manager owns, and a build. Replies `Session`.
    SelfUpdate,
    /// What quick new (`SpawnSpec.again`) starts in `worktree` (an address; none: outside one):
    /// its last agent, else its project's default agent, else the default agent (1.26, UX3.7;
    /// removed in 1.45, back in 1.50). `workspace` is no longer read (1.19 asked by workspace).
    /// Replies `LastLaunch`.
    LastLaunch {
        #[serde(default)]
        workspace: String,
        #[serde(default)]
        worktree: Option<String>,
    },
    /// Expand a selector (SPEC §2.3): names, handles, globs (`build-*`), the `@` selectors of
    /// `ptyro_core::selector::SELECTORS`; `,` joins several.
    Resolve {
        addr: String,
    },
    /// Start an exited session's command again, in place (same id, name, cwd, size).
    Restart {
        addr: String,
    },
    /// The last `lines` lines of history plus the screen, frozen (copy mode, `read --scrollback`).
    ReadScrollback {
        addr: String,
        #[serde(default)]
        lines: Option<u32>,
        /// Which history (SPEC §5.4a); the reply's `doc.source` says which it got.
        #[serde(default)]
        view: ptyro_core::screen::ScrollbackView,
    },
    /// Persist a client's view (layout, sidebar…) under `name` (SPEC §11).
    SaveView {
        name: String,
        view: serde_json::Value,
    },
    LoadView {
        name: String,
    },
    /// Re-read the config file now (after a CLI edit), instead of waiting for the file watch.
    ReloadConfig,
    /// Sessions the store remembers, newest first, including earlier daemon runs.
    History {
        #[serde(default)]
        limit: Option<u32>,
    },

    // ── projects (SPEC §10.1) ──
    /// Register the repository containing `path`; added to `workspace` (default: the one the
    /// TUI showed last, else `main`).
    ProjectAdd {
        path: PathBuf,
        #[serde(default)]
        workspace: Option<String>,
        /// It is the repository a registered project lost (its main checkout gone): move that
        /// project here instead of registering another (1.53, the refusal's fix `moved`).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        moved: bool,
        /// Register it as a project of its own even so; that project isn't offered this place
        /// again (1.53).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        separate: bool,
    },
    /// Clone a repository and register it as a project (1.69, `ptyro project clone`, SPEC
    /// §10.1a): `OWNER/REPO` is cloned with `gh` under the profile's own login, a URL with git;
    /// whole, into `into` (default: `projects.clone_into`, else the folder that holds most of
    /// your projects), added to `workspace` and pinned to `pin` (default: the profile of the
    /// GitHub account the knowledge base reads it for, if it does). The knowledge base reads
    /// the new checkout from then on and drops its shallow copy. → `Project`. With `plan`:
    /// nothing is cloned, and `ClonePlan` says where it would go and as whom (`repo` may then
    /// be empty: the folder alone).
    ProjectClone {
        repo: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        into: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        workspace: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pin: Option<String>,
        /// Pin it to no profile, whatever account the knowledge base reads it for (1.69,
        /// `--no-pin`): it is cloned as the default profile. Not with `pin`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        no_pin: bool,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        plan: bool,
    },
    ProjectList,
    ProjectGet {
        addr: String,
    },
    /// Forget a project (its worktrees stay on disk). It is never registered on its own again
    /// (UX1.5). `release`: let its running sessions go instead of refusing (they keep running,
    /// outside any project), as undoing an automatic registration does.
    ProjectRemove {
        addr: String,
        #[serde(default)]
        release: bool,
    },
    /// Rename a project: its slug, its address (1.38, SPEC §2.3). Its worktrees' directories
    /// stay where they are.
    ProjectRename {
        addr: String,
        name: String,
    },
    /// Point a project at where its repository is now (1.53, SPEC §10.1): the same repository,
    /// moved. It keeps its id (so its trust, pin, workspaces, sessions and worktrees); its
    /// worktrees are linked to the new place. A project already registered there is folded in.
    ProjectMove {
        addr: String,
        path: PathBuf,
    },
    /// Pin to a profile, or unpin with `None` (SPEC §10.10).
    ProjectPin {
        addr: String,
        #[serde(default)]
        profile: Option<String>,
    },
    /// The lifecycle scripts as they'd run in `worktree` (default `@root`), with trust state.
    ProjectScripts {
        addr: String,
        #[serde(default)]
        worktree: Option<String>,
    },
    /// Trust exactly the scripts with this fingerprint (what the user was shown).
    ProjectTrust {
        addr: String,
        fingerprint: String,
    },
    ProjectUntrust {
        addr: String,
    },
    /// Git repositories under `discover.roots` (cached; `refresh` rescans).
    Discover {
        #[serde(default)]
        refresh: bool,
    },

    // ── workspaces (SPEC §2.1, §9.6) ──
    WorkspaceList,
    WorkspaceNew {
        name: String,
        #[serde(default)]
        profile: Option<String>,
        #[serde(default)]
        notify: Option<String>,
    },
    WorkspaceSet {
        name: String,
        #[serde(default)]
        profile: Option<String>,
        #[serde(default)]
        notify: Option<String>,
    },
    WorkspaceRename {
        name: String,
        new_name: String,
    },
    WorkspaceRemove {
        name: String,
    },
    /// Add a project to a workspace, or (with `remove`) take it out.
    WorkspaceMember {
        name: String,
        project: String,
        #[serde(default)]
        remove: bool,
    },

    // ── worktrees (SPEC §10.2–10.9) ──
    WorktreeList {
        #[serde(default)]
        project: Option<String>,
    },
    WorktreeGet {
        addr: String,
    },
    WorktreeNew {
        spec: WorktreeSpec,
    },
    WorktreeRemove {
        addr: String,
        #[serde(default)]
        opts: RemoveOpts,
    },
    /// Recompute repository status now.
    WorktreeRefresh {
        addr: String,
    },
    /// Run a lifecycle script in a `script` session: `setup`, a run script name, or `None` for
    /// the default run script.
    WorktreeRun {
        addr: String,
        #[serde(default)]
        script: Option<String>,
        #[serde(default)]
        size: Option<TermSize>,
    },
    /// Rename a worktree: its name, its address `project/name` (1.38, SPEC §2.3). Its branch and
    /// its directory stay as they are; `@root` can't be renamed.
    WorktreeRename {
        addr: String,
        name: String,
    },
    /// Stale worktrees (never removes anything).
    Gc,
    /// Keep a stale worktree (an address) from clean-up (1.51, SPEC §10.8): `Gc` leaves it out
    /// until it is unused for another `stale_days`, or its branch moves on. Replies `Notes`.
    GcKeep {
        worktree: String,
    },
    /// A project's branches a worktree could check out (UX1.10): local ones not checked out
    /// anywhere, then the main remote's without a local branch.
    Branches {
        project: String,
    },

    // ── profiles (SPEC §10.10) ──
    ProfileList,
    /// The environment a session would get, secrets redacted.
    ProfileEnv {
        name: String,
    },
    /// Rewrite every stored reference to a profile (the CLI edits the config file).
    ProfileRename {
        old: String,
        new: String,
    },
    /// Which profile a spawn would get, and why (the wizard shows it).
    ProfileResolve {
        spec: SpawnSpec,
    },

    // ── agents (SPEC §8, §9) ──
    /// From `ptyro hook <adapter> <event>` inside a session (SPEC §8.3).
    Hook {
        /// `PTYRO_SESSION_ID`.
        session: String,
        adapter: String,
        event: String,
        #[serde(default)]
        payload: serde_json::Value,
        /// Selected variables of the hook's environment (Claude's messaging socket).
        #[serde(default)]
        env: std::collections::BTreeMap<String, String>,
    },
    /// Claude's statusline JSON, from `ptyro statusline-relay` (usage meters, M4.17).
    StatusLine {
        session: String,
        payload: serde_json::Value,
    },
    /// The status engine's recent decisions for a session ("why is it blocked?").
    StatusExplain {
        addr: String,
    },
    /// Relaunch a dormant (or exited, resumable) agent into its conversation (SPEC §7.4).
    Resume {
        addr: String,
    },
    /// Stop an idle agent and keep it resumable.
    Hibernate {
        addr: String,
    },
    ClearAttention {
        addr: String,
    },
    /// Answer the agent's permission prompt: `allow`, `always` or `deny`.
    Answer {
        addr: String,
        decision: String,
        /// The prompt this answers: the blocked status's `since_ms` the client showed. A
        /// different prompt pending now is refused (a stale notification never approves a newer
        /// request). `None`: whatever is pending.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        expect: Option<u64>,
    },
    /// Silence notifications for a session, `project:<slug>` or
    /// `workspace:<name>`, for `minutes` (default: until unmuted).
    Mute {
        target: String,
        #[serde(default)]
        minutes: Option<u32>,
        #[serde(default)]
        unmute: bool,
    },
    Usage,
    /// The agents a session can run (built-in and configured) and which is the default, for
    /// clients that don't read the config themselves (the web app's new-session form).
    Agents,
    /// The editors a worktree can be opened in (built in and configured) and the default.
    Editors,
    /// Open a worktree in an editor (default: `editors.default`): a terminal editor starts as a
    /// session (replies `Session`), any other on the computer running the daemon (`Notes`).
    WorktreeOpen {
        addr: String,
        #[serde(default)]
        editor: Option<String>,
    },
    /// A project's configuration as TOML, with where each value comes from (`project config
    /// --explain`), as `Text`.
    ProjectConfig {
        addr: String,
    },
    /// The web app's server, when the daemon runs it (`[remote] serve`, 1.16): `None` asks how
    /// it is; `Some(true)` or `Some(false)` turns the setting on or off (edits the config file)
    /// and starts or stops it. `via` says who can reach it when turning it on
    /// (`[remote] access`): `localhost`, `tailscale` or `open` (`here` and `lan` are the old words
    /// for the first and last); left out, the config's choice stands, else one is made. Replies `Web`. Turning it on or off is `full` scope.
    Web {
        #[serde(default)]
        on: Option<bool>,
        #[serde(default)]
        via: Option<String>,
    },
    /// Send a test notification through every configured channel and sink.
    NotifyTest,

    // ── scripting and diagnostics (SPEC §12, M5) ──
    /// Persisted session events, newest last (`ptyro events` without `--follow`).
    Events {
        #[serde(default)]
        session: Option<String>,
        #[serde(default)]
        limit: Option<u32>,
    },
    /// What the daemon can tell `ptyro doctor` about itself.
    Doctor,
    /// Run `ptyro fake-agent --as <adapter>` through the real integration and report which
    /// signals arrived (`ptyro doctor`'s hook self-test).
    SelfTest {
        adapter: String,
    },

    // ── checkpoints (SPEC §15.6.6) ──
    /// Checkpoints of a session (or of every session in a worktree).
    CheckpointList {
        addr: String,
    },
    CheckpointDiff {
        addr: String,
        n: u32,
        /// Against this checkpoint (default: the working tree now).
        #[serde(default)]
        to: Option<u32>,
    },
    /// Put the worktree back to checkpoint `n` (or the one that closed turn `turn`); the state
    /// before is checkpointed first.
    CheckpointRestore {
        addr: String,
        #[serde(default)]
        n: Option<u32>,
        #[serde(default)]
        turn: Option<u32>,
    },
    /// Search the knowledge base (1.54, SPEC §25.8, §25.14; on this machine,
    /// and on every linked one with `machines`, 1.57):
    /// agent sessions, and whatever else is kept, best first. `query` is the search box's:
    /// words, `"phrases"`, `-word`, `prefix*`, `kind:`, `project:`, `since:`, `before:`,
    /// `agent:`, `workspace:`, `file:`, `wrote:`, `by:meaning`, `by:words`. The options narrow
    /// what the query says, never widen it. → `KbHits`.
    KbSearch {
        query: String,
        /// Only this project's (its name, id or a path in it).
        #[serde(default)]
        project: Option<String>,
        /// Only these kinds; empty: every kind.
        #[serde(default)]
        kinds: Vec<ptyro_core::kb::search::HitKind>,
        #[serde(default)]
        since_ms: Option<u64>,
        #[serde(default)]
        before_ms: Option<u64>,
        /// `None`: 20; at most 100.
        #[serde(default)]
        limit: Option<u32>,
        /// Where you are: a project (its id or name) or a path (the working directory). What
        /// is of that project ranks higher; it is never a filter, and a place that is no
        /// project's is nothing.
        #[serde(default)]
        here: Option<String>,
        /// Every linked machine that is up searches its own too (1.57, SPEC §25.11): the
        /// answers are interleaved, each hit of another machine with its `machine` and its
        /// address under it (`laptop2:k:7f3k/12`), and a machine that didn't answer is named
        /// in `KbHits.left_out`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        machines: bool,
        /// Only this machine's (1.57): a linked machine's name, or this one's own (or
        /// `here`). The query's `machine:` says the same.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        /// Only what that profile may see (1.57): an agent's search asking another machine,
        /// which is given the caller's profile by name (SPEC §25.9, §25.11). It narrows,
        /// never widens.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        /// Only what was kept of this ptyro session (its id; 1.63): a search within a row's
        /// history, as `KbRecent.session` lists it. A session is one machine's: with it (or
        /// `worktree`) no other machine is asked unless `machine` names one.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
        /// Only what happened in this worktree (its id; 1.63).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        /// Count the best `COUNT_DEPTH` (300) hits by the profile they are stamped with,
        /// whatever `profile` says (1.69, the Library's lens, SPEC §25.10): `KbHits.by_profile`.
        /// Within the caller's own wall, as everything else.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        by_profile: bool,
    },
    /// Open an address a search gave (1.54): `k:7f3k/12` with `before` and `after` of its
    /// neighbours (`None`: 2 each), or `k:7f3k`, the item from its start (`after`: how many
    /// pieces, `None`: all). Another machine's
    /// (`laptop2:k:7f3k/12`, 1.57) is read there. → `KbDoc`.
    KbRead {
        addr: String,
        #[serde(default)]
        before: Option<u32>,
        #[serde(default)]
        after: Option<u32>,
        /// Only if that profile may see it (1.57): as `KbSearch.profile`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    /// The history (1.54): items newest first, `before_ms` for the next page. → `KbItems`.
    KbRecent {
        /// Empty: every kind.
        #[serde(default)]
        kinds: Vec<ptyro_core::kb::ItemKind>,
        #[serde(default)]
        project: Option<String>,
        /// Only what was kept of this ptyro session (its id; 1.56): a row's history.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
        /// Only what happened in this worktree (its id; 1.56).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        worktree: Option<String>,
        /// Only items no older than this (1.56).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since_ms: Option<u64>,
        #[serde(default)]
        before_ms: Option<u64>,
        /// `None`: 20; at most 100.
        #[serde(default)]
        limit: Option<u32>,
        /// A linked machine's history instead of this one's (1.57).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        /// Only what you wrote (`user`), or what agents did (`agent`; 1.58).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        writer: Option<ptyro_core::kb::Writer>,
        /// Only what that profile may see (1.69, the Library's lens): its items and those of
        /// no profile, as `KbSearch.profile`. It narrows, never widens.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    /// Forget items for good (1.54, SPEC §25.12): their text is deleted and zeroed, and their
    /// URIs are never kept again. `addrs` (addresses or ids), or every item `query` finds (its
    /// best 100 hits' items). Without `confirmed` nothing is deleted: the answer is
    /// `needs_confirmation`, saying what would go. → `KbForgotten`.
    ///
    /// `session` (1.55, SPEC §25.7a): a ptyro session instead. Everything kept of it goes, and
    /// it is private from then on.
    KbForget {
        #[serde(default)]
        addrs: Vec<String>,
        #[serde(default)]
        query: Option<String>,
        #[serde(default)]
        confirmed: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
    },
    /// Home (1.64, SPEC §26): everything, ranked. A row per project (this machine's and every
    /// linked one's), by what is next there: what needs you, what was left hanging, what is
    /// being worked on, what is quiet; with every profile's usage. Answered by the daemon
    /// asked. A caller inside an agent's session gets live state only (§25.9). → `Home`.
    Home {
        /// Unfold this row (its key, or its project's name): the reply carries its trail.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        trail: Option<String>,
        /// Put a thing away until it changes: its `key` and `stamp` as the view gave them.
        /// Only what was left hanging can be. Needs `control`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dismiss: Option<HomeDismiss>,
        /// Bring back everything that was put away. Needs `control`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        restore: bool,
        /// A person is looking: they opened home, or came back to it. Set by a client when it
        /// asks because of something you did, never when it asks again because something
        /// changed. It is the sign that ends being away (§26.6).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        here: bool,
    },
    /// On-demand Activity X-Ray for a single session (1.66, SPEC §26.12). Reads the tail of the
    /// session's live transcript without writing to any database. Needs `read`. → `HomeActivity`.
    HomeActivity {
        session: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        filter: Option<ptyro_core::home::ActivityFilter>,
    },
    /// Queue an immediate clean-room Living Mission Brief refresh (1.66, SPEC §26.13). `None`
    /// queues all active non-private agent sessions. Needs `control`. → `Done`.
    HomeRefreshBrief {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
    },
    /// Return-from-away Executive Standup for one profile (1.67, SPEC §26.16). Read-only,
    /// strictly single-profile, never crosses work/personal. Needs `read`. → `HomeStandup`.
    HomeStandup {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        #[serde(default)]
        force: bool,
    },
    /// Read-only "Ask Your Fleet" Q&A over one profile's active Mission Cards and `kb.db`
    /// (1.67, SPEC §26.16). Needs `read`. → `FleetAnswer`.
    FleetAsk {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        question: String,
    },
    /// On-demand Cross-Vendor Second Opinion on a session's bounded git diff (1.67, SPEC §26.16).
    /// Needs `control`. → `SecondOpinion`.
    SecondOpinion {
        session: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent: Option<String>,
    },
    /// What the knowledge base holds and how it stands (1.54); answered when it is off too.
    /// → `KbStatus`.
    KbStatus,
    /// Write a note (1.58, SPEC §25.6.4): a Markdown file in the notes folder, indexed at once.
    /// Who wrote it is the daemon's word, never the request's: a caller inside an agent's
    /// session (its `remember` tool) writes as that agent, under its own profile, within the
    /// limits (8 KiB, 20 a session a day, `kb.remember`); anyone else writes as you.
    ///
    /// `text` is the note; `title` goes above it as its heading. `project`: what it is about
    /// (a project's name, id or a path in it; `_global`: none; absent: none for you, the
    /// session's project for an agent). `profile`: whose agents may see it (absent: every
    /// profile's; an agent's note is always its own profile's). `replaces`: the note this one
    /// takes the place of (an address), which is moved to `_old/` and out of search.
    ///
    /// `addr`: write an existing note again instead (you only): `text` is then the whole
    /// file, header and all, and nothing else is read. `base` (1.63) is the `version` its
    /// text was read with (`KbNoteText`): when the file is no longer that text (it was
    /// edited elsewhere meanwhile, or is gone) nothing is written and the answer is
    /// `conflict`. Without it the file is written whatever it holds. → `KbNoted`.
    KbNote {
        text: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        tags: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replaces: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        addr: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<String>,
    },
    /// The notes (1.58), newest first: all of them, or a project's (`_global`: those about
    /// none), or one writer's. → `KbItems`.
    KbNotes {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        writer: Option<ptyro_core::kb::Writer>,
        /// Only the notes that profile may see (1.69, the Library's lens): its own and those
        /// seen by every profile.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    /// A note's file as it is, for editing (1.58). → `KbNoteText`.
    KbNoteRead {
        addr: String,
    },
    /// Read the notes folder again now (1.58): what was written, changed or deleted by hand
    /// is found (the daemon also watches the folder). And (1.59) look at the roots again:
    /// every one of them when `roots` is empty, else only those named (by name, id or path;
    /// the notes folder is then left alone). The notes are read before the answer; a root's
    /// pass runs after it (`KbRoots` and `KbProgress` say how far it is). → `KbSynced`.
    KbSync {
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        roots: Vec<String>,
        /// A linked machine's instead of this one's (1.60, SPEC §25.11): its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        /// What a root's pass kept for you to confirm (`KbRootInfo`'s `waiting`) is removed by
        /// this one (1.69, KB6.7): the roots named, or every one that waits.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confirm_removal: bool,
    },
    /// Say whose agents see a root that has no profile of its own (1.69, KB6.5, `ptyro kb
    /// place`): a profile's name, `all` (every profile's), or `auto` (the profiles' `match`
    /// rules, which hold a root they don't place). Its items change hands at once.
    /// → `KbPlaced`.
    KbPlace {
        root: String,
        profile: String,
        /// A linked machine's instead of this one's: its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    /// The roots (1.59, SPEC §25.6.3): every project and folder that is read into the
    /// knowledge base, with what each holds and how it stands. → `KbRoots`.
    KbRoots {
        /// A linked machine's instead of this one's (1.60, SPEC §25.11): its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
        /// Only the roots whose files that profile may see (1.69, the Library's lens): its
        /// own and those of no profile.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
    },
    /// Read a folder or a file into the knowledge base and keep reading it (1.59, `ptyro
    /// ingest PATH`). A path that is a root already, or inside one, is read again instead
    /// (and takes the options given, when it is that root's own path). The answer says what
    /// will be read; the reading itself goes on after it. → `KbIngested`.
    KbIngest {
        spec: ptyro_core::kb::RootSpec,
        /// A linked machine's instead of this one's (1.60, SPEC §25.11): its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    /// Stop reading a root and drop what was kept of it (1.59, `ptyro kb rm`): its files'
    /// and commits' items go, with no tombstones (ingest it again and it is back). Unless
    /// `confirmed`, nothing goes and the answer is `needs_confirmation`. A project's own root
    /// is not removed this way. → `KbRemoved`.
    KbRemove {
        root: String,
        #[serde(default)]
        confirmed: bool,
        /// A linked machine's instead of this one's (1.60, SPEC §25.11): its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    /// Read what the agents kept before ptyro did (1.59, `ptyro ingest --history`): every
    /// conversation in each profile's Claude Code and Codex folders, and Antigravity's, that is not kept
    /// already, not forgotten, not private and not older than
    /// `kb.retain_days`. `agent`: only that agent's; `profile`: only that profile's;
    /// `since_ms`: only files written since. `dry_run`: count, and read nothing.
    /// → `KbHistory`.
    KbHistory {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        agent: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        profile: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        since_ms: Option<u64>,
        #[serde(default)]
        dry_run: bool,
        /// A linked machine's instead of this one's (1.60, SPEC §25.11): its name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
}

/// A thing of home's put away (`Request::Home.dismiss`, 1.64).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeDismiss {
    pub key: String,
    pub stamp: String,
}

/// One persisted session event (`session_event`, SPEC §14.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventRecord {
    pub session: String,
    pub at_ms: u64,
    pub kind: String,
    #[serde(default)]
    pub detail: serde_json::Value,
}

/// The daemon's side of `ptyro doctor`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonDoctor {
    /// Account-selecting variables set in the daemon's own environment; they would leak into
    /// every `default`-profile session (SPEC §10.10).
    #[serde(default)]
    pub leaked_vars: Vec<String>,
    /// `PATH` as sessions see it (a service manager's PATH can be short).
    #[serde(default)]
    pub path: String,
    /// Problems the daemon noticed while running (an agent's hooks needing review, …).
    #[serde(default)]
    pub warnings: Vec<String>,
    /// The daemon's config failed to load and it runs on defaults.
    #[serde(default)]
    pub config_error: Option<String>,
    /// Meaning search: off, downloading, how many pieces it has embedded, or why it can't
    /// run (SPEC §25.8).
    #[serde(default)]
    pub meaning: Option<String>,
    /// `kb.db`, the knowledge base: what it holds, or why it can't be opened (SPEC §25.4).
    #[serde(default)]
    pub kb: Option<String>,
    /// What removed features left in ptyro's records that is still the person's (archived
    /// worktrees' snapshots, a main checkout still paired), each with how to get it back (1.45).
    #[serde(default)]
    pub left_behind: Vec<String>,
}

/// The result of a hook self-test.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfTestResult {
    pub adapter: String,
    pub ok: bool,
    /// The statuses seen, in order, with their source (`working via hook`).
    pub seen: Vec<String>,
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DaemonStatus {
    pub version: String,
    pub proto: Version,
    pub pid: u32,
    pub started_ms: u64,
    pub sessions: u32,
    pub live_sessions: u32,
    pub clients: u32,
    pub socket: PathBuf,
    pub log_dir: PathBuf,
    /// Live upgrades since the daemon started (M8.1).
    #[serde(default)]
    pub generation: u32,
    #[serde(default)]
    pub upgraded_ms: Option<u64>,
    /// The last upgrade was refused by the new binary and rolled back.
    #[serde(default)]
    pub rolled_back: bool,
    /// Health (M8.5).
    #[serde(default)]
    pub metrics: Option<Metrics>,
    /// The web app's server (1.16).
    #[serde(default)]
    pub web: Option<WebServe>,
    /// The short name of the computer the daemon runs on (`[daemon] machine_name`, else its host
    /// name): what a client of a remote daemon shows, not its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// Inside WSL: the daemon holding WSL open while it runs (`[daemon] hold_wsl`, SPEC §20.10).
    /// `None` outside WSL (and from a daemon older than 0.0.48).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wsl_hold: Option<WslHold>,
    /// The computer's load average (1.37), while `[ui] load` is on and the system has one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load: Option<HostLoad>,
    /// `[shell] alt_digits` (1.52): whether Alt-1…9 show SHELLS' shells, so a client that can't
    /// read the settings (a web device below `full`) follows it too. `None` from an older daemon.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt_digits: Option<bool>,
}

/// The load average of the computer the daemon runs on (tmux users keep it in their status bar):
/// runnable processes averaged over 1, 5 and 15 minutes, in hundredths, and how many CPUs share
/// them (a load at or above that many is a machine that is busy).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostLoad {
    pub avg: [u32; 3],
    pub cpus: u32,
}

impl HostLoad {
    /// `0.52 0.48 0.40`.
    pub fn text(&self) -> String {
        let f = |h: u32| format!("{}.{:02}", h / 100, h % 100);
        self.avg.map(f).join(" ")
    }

    /// How busy: 0 under one runnable process per CPU, 1 from there, 2 from twice that.
    pub fn level(&self) -> u8 {
        let per = self.cpus.max(1) * 100;
        match self.avg[0] {
            a if a >= 2 * per => 2,
            a if a >= per => 1,
            _ => 0,
        }
    }
}

/// The daemon's hold on WSL: a `wsl.exe` back into its own distro, so WSL doesn't stop the distro
/// (and every agent in it) once the last terminal closes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WslHold {
    /// The holder runs now.
    pub holding: bool,
    pub pid: Option<u32>,
    pub since_ms: Option<u64>,
    /// Why it doesn't hold: the setting is off, interop is off, the distro has no name…
    #[serde(default)]
    pub why_not: Option<String>,
    /// How the last holder ended, when it ended by itself.
    #[serde(default)]
    pub last_exit: Option<String>,
    #[serde(default)]
    pub restarts: u32,
}

/// The web app's server, `ptyro serve`, as the daemon sees it (`[remote] serve`, SPEC §16.3).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebServe {
    /// `[remote] serve` is on: the daemon runs the server and brings it back when it dies.
    pub wanted: bool,
    /// It is listening now (it has said where).
    pub up: bool,
    pub pid: Option<u32>,
    /// What phones open (the address `ptyro pair` puts in its link).
    pub url: Option<String>,
    /// Where it listens, as configured (the address `access` and `port` make).
    pub listen: String,
    /// Who can reach it: `localhost`, `tailscale` or `open` (`[remote] access`).
    #[serde(default)]
    pub access: String,
    /// The port it listens on (`[remote] port`).
    #[serde(default)]
    pub port: u16,
    /// SHA-256 of the certificate authority ptyro made, to check it against when trusting it.
    pub ca_fingerprint: Option<String>,
    /// Whose certificate the web app shows (1.21): `tailscale` (Tailscale's for its `*.ts.net`
    /// name, ptyro's CA for any other), `ptyro`, `own` (`tls_cert`), or empty.
    #[serde(default)]
    pub cert: String,
    /// Why Tailscale's certificate isn't in use when it should be, with the fix.
    #[serde(default)]
    pub cert_note: Option<String>,
    pub since_ms: Option<u64>,
    /// Times the daemon started it again after it died.
    pub restarts: u32,
    /// How the last run ended, and the end of what it said then.
    pub last_exit: Option<String>,
    /// A `ptyro serve` someone started by hand is running (its pid): the daemon's can't share
    /// its port, and it won't come back after a restart.
    pub by_hand: Option<u32>,
    /// The server's log.
    pub log: PathBuf,
}

/// An agent a session can run (`Request::Agents`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentChoice {
    pub name: String,
    /// The program it runs.
    pub program: String,
    /// The program is on `PATH`, or where npm, nvm or `npx` put it.
    pub installed: bool,
    /// Where it was found, for people (`~/.npm/_npx/…/opencode.js (npx cache)`; 1.24).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub found: Option<String>,
}

/// What the daemon's watchdog measures (M8.5).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metrics {
    pub rss_kib: u64,
    pub open_fds: u32,
    pub tasks_alive: u32,
    /// The runtime's scheduling delay: the watchdog ticks every second and measures how late.
    pub loop_lag_ms_max: u64,
    pub loop_lag_ms_p99: u64,
    pub pty_readers: u32,
    pub bytes_read: u64,
    pub frames_sent: u64,
    /// Panics caught (crash reports in `state/crashes/`).
    pub crashes: u32,
    pub scrollback_bytes: u64,
    /// Per session: `(name, approximate bytes of terminal state)`.
    pub sessions: Vec<(String, u64)>,
}

impl Request {
    /// One that a refusal's way through can apply to (see [`Request::with_fix`]).
    pub fn fixable(&self) -> bool {
        matches!(
            self,
            Request::Remove { .. }
                | Request::WorktreeRemove { .. }
                | Request::ProjectRemove { .. }
                | Request::ProjectAdd { .. }
                | Request::Shutdown { .. }
        )
    }

    /// This request again with a refusal's way through said (SPEC §6.6), for the TUI's
    /// button; `None` when it can't say that.
    pub fn with_fix(&self, again: &ptyro_core::error::Again) -> Option<Request> {
        use ptyro_core::error::Again as A;
        let mut r = self.clone();
        match (&mut r, again) {
            (Request::Remove { stop, .. }, A::Stop) => *stop = true,
            (Request::WorktreeRemove { opts, .. }, A::Force) => opts.force = true,
            (Request::WorktreeRemove { opts, .. }, A::StopSessions) => opts.stop_sessions = true,
            (Request::ProjectRemove { release, .. }, A::Release) => *release = true,
            (Request::ProjectAdd { moved, .. }, A::Moved) => *moved = true,
            (Request::Shutdown { force }, A::Force) => *force = true,
            _ => return None,
        }
        Some(r)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Short-lived wire messages: boxing the big variant would buy nothing.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Reply {
    Session {
        info: SessionInfo,
    },
    Machines {
        machines: Vec<ptyro_core::model::MachineInfo>,
    },
    Machine {
        info: ptyro_core::model::MachineInfo,
    },
    /// What quick new starts there (always some, from 1.26; `None` from an older daemon: the
    /// default agent).
    LastLaunch {
        #[serde(default)]
        launch: Option<LastLaunch>,
    },
    Sessions {
        sessions: Vec<SessionInfo>,
    },
    Screen {
        text: String,
    },
    Status {
        status: DaemonStatus,
    },
    Scrollback {
        doc: ScrollbackDoc,
    },
    View {
        #[serde(default)]
        view: Option<serde_json::Value>,
    },
    History {
        entries: Vec<HistoryEntry>,
    },
    Project {
        info: ProjectInfo,
        /// What happened on the way (auto-pin, discovered default branch).
        #[serde(default)]
        notes: Vec<String>,
    },
    Projects {
        projects: Vec<ProjectInfo>,
    },
    /// Where `ProjectClone { plan: true }` would clone (1.69): the folder it goes into, the
    /// whole path (when a repository was named), and the profile it would be pinned to.
    ClonePlan {
        into: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pin: Option<String>,
    },
    Scripts {
        scripts: ScriptsInfo,
    },
    Paths {
        paths: Vec<PathBuf>,
    },
    Workspace {
        info: WorkspaceInfo,
    },
    Workspaces {
        workspaces: Vec<WorkspaceInfo>,
    },
    Worktree {
        info: WorktreeInfo,
    },
    Worktrees {
        worktrees: Vec<WorktreeInfo>,
    },
    WorktreeCreated {
        info: WorktreeInfo,
        /// The setup script's session, when it runs.
        #[serde(default)]
        setup: Option<SessionInfo>,
        /// The agent, if it started right away.
        #[serde(default)]
        agent: Option<SessionInfo>,
        /// The agent starts when setup finishes.
        #[serde(default)]
        agent_pending: bool,
        /// Scripts that did not run because they aren't trusted.
        #[serde(default)]
        untrusted: Option<ScriptsInfo>,
        #[serde(default)]
        notes: Vec<String>,
        /// From an issue with no agent in the spec: the first prompt for the agent the client
        /// starts itself (`ptyro new --issue`).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        issue_prompt: Option<String>,
    },
    /// What a removal did (kept branches).
    Removed {
        notes: Vec<String>,
    },
    Gc {
        entries: Vec<GcEntry>,
        /// Scratch shells' directories left behind (SPEC §23.8), newest first.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        scratch: Vec<ptyro_core::model::ScratchLeftover>,
    },
    Branches {
        names: Vec<String>,
    },
    Profiles {
        profiles: Vec<ProfileInfo>,
    },
    Env {
        vars: Vec<(String, String)>,
    },
    Explain {
        lines: Vec<ExplainLine>,
    },
    Usage {
        usage: Vec<Usage>,
    },
    Agents {
        agents: Vec<AgentChoice>,
        default: String,
        /// A new session is private unless the person says otherwise (`kb.private`; 1.55).
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        private: bool,
        /// A task typed to start a session is left in the agent's input box, not sent
        /// (`ui.first_prompt = "draft"`): the new-task form's default. An older daemon omits it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        draft: bool,
    },
    /// How the web app's server is, and what a change did (`Request::Web`).
    Web {
        web: WebServe,
        notes: Vec<String>,
    },
    Editors {
        names: Vec<String>,
        default: String,
    },
    /// A document as text (an export, a file).
    Text {
        text: String,
    },
    /// What a notification test did, per channel.
    Notified {
        results: Vec<String>,
    },
    Events {
        events: Vec<EventRecord>,
    },
    Diff {
        doc: DiffDoc,
    },
    Notes {
        notes: Vec<String>,
    },
    Doctor {
        report: DaemonDoctor,
    },
    SelfTest {
        result: SelfTestResult,
    },
    Checkpoints {
        checkpoints: Vec<Checkpoint>,
    },
    /// What a hook should print for the agent (a phone's answer to a permission prompt).
    HookOutput {
        stdout: String,
    },
    /// A device waiting for its pairing code to be claimed (until `expires_ms`).
    Pairing {
        device: DeviceInfo,
        code: String,
        expires_ms: u64,
        /// A device with this name is already paired: claiming this code replaces it (its
        /// token stops working, its connections close, this scope is the one that counts).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replaces: Option<DeviceInfo>,
    },
    /// A claimed pairing: the device's token, returned only this once.
    Paired {
        device: DeviceInfo,
        token: String,
        /// The earlier device of the same name this claim replaced.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        replaced: Option<DeviceInfo>,
    },
    /// What a search of the knowledge base found, best first (1.54).
    KbHits {
        /// (A hit of a kind this ptyro doesn't have, an older machine's chat, is left out.)
        #[serde(deserialize_with = "ptyro_core::kb::search::known_hits")]
        hits: Vec<ptyro_core::kb::search::KbHit>,
        /// Why it was by words alone when the query didn't ask for that: meaning search is
        /// off, or its model isn't here yet.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        words_only: Option<String>,
        /// The linked machines that were asked and are not in the answer, each with why
        /// (1.57): `laptop2 is offline since 10:02`, `laptop3 didn't answer within 5s`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        left_out: Vec<String>,
        /// The best `COUNT_DEPTH` (300) hits counted by the profile they are stamped with (1.69, asked by
        /// `KbSearch.by_profile`): this machine's, within the caller's own wall. A profile's
        /// lens shows its own and those of no profile (`profile: None`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        by_profile: Vec<ptyro_core::kb::search::KbProfileCount>,
    },
    /// What an address opened (1.54): the item, and the pieces asked for in its order. `at`:
    /// the piece the address named; `stale`: it named one the item no longer has, and the
    /// item is shown from its start.
    KbDoc {
        item: ptyro_core::kb::search::KbListed,
        chunks: Vec<ptyro_core::kb::KbChunk>,
        #[serde(default)]
        at: Option<u32>,
        #[serde(default)]
        stale: bool,
    },
    /// Items, newest first (1.54).
    KbItems {
        items: Vec<ptyro_core::kb::search::KbListed>,
    },
    /// What was forgotten (1.54): how many items, and how many pieces of text they held.
    KbForgotten {
        items: u32,
        chunks: u32,
    },
    /// Home (1.64): the ranked view, with the trail that was asked for.
    Home {
        home: Box<ptyro_core::home::HomeView>,
    },
    /// On-demand Activity X-Ray for a single session (1.66, SPEC §26.12).
    HomeActivity {
        activity: Box<ptyro_core::home::ActivityXRay>,
    },
    /// Return-from-away Executive Standup for a profile (1.67, SPEC §26.16).
    HomeStandup {
        standup: Box<ptyro_core::home::StandupBrief>,
    },
    /// Grounded answer to a fleet question (1.67, SPEC §26.16).
    FleetAnswer {
        answer: Box<ptyro_core::home::FleetAnswer>,
    },
    /// Cross-vendor second opinion verdict for a session (1.67, SPEC §26.16).
    SecondOpinion {
        opinion: Box<ptyro_core::home::SecondOpinion>,
    },
    /// The knowledge base's state (1.54).
    KbStatus {
        status: ptyro_core::kb::search::KbStatusInfo,
    },
    /// A note was written (1.58): its item, and its file.
    KbNoted {
        item: ptyro_core::kb::search::KbListed,
        path: String,
    },
    /// A note's file (1.58): its item, its whole text (header and all) and where it is.
    KbNoteText {
        item: ptyro_core::kb::search::KbListed,
        text: String,
        path: String,
        /// What this text is known by (1.63): `KbNote.base` when it is written again. Empty
        /// from a daemon before it.
        #[serde(default, skip_serializing_if = "String::is_empty")]
        version: String,
    },
    /// The notes folder was read again (1.58): how many notes it holds, how many of them
    /// were new or changed, and how many that were kept are gone.
    KbSynced {
        notes: u32,
        changed: u32,
        removed: u32,
        /// How many roots are being looked at again (1.59).
        #[serde(default)]
        roots: u32,
    },
    /// The roots (1.59), by name.
    KbRoots {
        roots: Vec<ptyro_core::kb::KbRootInfo>,
    },
    /// A root was added, or was one already (`plan.existing`), and is being read (1.59).
    KbIngested {
        root: ptyro_core::kb::KbRootInfo,
        plan: ptyro_core::kb::KbPlan,
    },
    /// A root was placed (1.69): as it is now.
    KbPlaced {
        root: ptyro_core::kb::KbRootInfo,
    },
    /// A root is being removed (1.59): what it held, which goes in the background.
    KbRemoved {
        name: String,
        items: u64,
        chunks: u64,
    },
    /// What the agents' folders hold (1.59), and whether it is being read.
    KbHistory {
        plan: ptyro_core::kb::KbHistoryPlan,
    },
    Devices {
        devices: Vec<DeviceInfo>,
    },
    PushKey {
        /// Uncompressed P-256 point, base64url.
        key: String,
    },
    /// The setup checklist (protocol 1.31).
    SetupPlan {
        plan: ptyro_agents::setup::Plan,
        /// Protocol 1.34 (BOOT3): what the checklist says of each entry, in the TUI's words,
        /// for a client without the catalog (the web).
        #[serde(default)]
        lines: Vec<ptyro_agents::setup::checklist::Line>,
        /// Protocol 1.34: the agent sessions start with (`agents.default`), marked in Already here.
        #[serde(default)]
        default_agent: String,
        /// Protocol 1.34: the run going now (one at a time), with its progress so far, so a
        /// client that didn't start it shows it instead of offering a second.
        #[serde(default)]
        running: Option<SetupRunning>,
        /// Protocol 1.34: setup is running on this machine but not as this daemon's run (`ptyro
        /// install` in a terminal, the TUI's checklist): who holds the machine's setup lock. A
        /// `SetupRun` now would be refused.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        held_by: Option<String>,
    },
    /// The agents out of date on the daemon's machine (protocol 1.35).
    Updates {
        offered: Vec<ptyro_agents::updates::Outdated>,
        /// With `note`: the start-up note's, said now (a subset of `offered`).
        #[serde(default)]
        note: Vec<ptyro_agents::updates::Outdated>,
    },
    /// A setup run started: `SetupProgress` events with this `run` follow.
    SetupStarted {
        run: String,
        plan: ptyro_agents::setup::Plan,
    },
    /// The handoff starts now; the connection will close.
    Upgrading {
        from: String,
        to: String,
        binary: PathBuf,
        sessions: u32,
    },
    Resolved {
        profile: String,
        reason: ProfileReason,
        /// Set when spawning would ask first (guard or pin override).
        #[serde(default)]
        question: Option<String>,
    },
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Short-lived wire messages: boxing the big variant would buy nothing.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Outcome {
    Ok { reply: Reply },
    Err { error: Error },
}

impl From<Result<Reply, Error>> for Outcome {
    fn from(r: Result<Reply, Error>) -> Self {
        match r {
            Ok(reply) => Self::Ok { reply },
            Err(error) => Self::Err { error },
        }
    }
}

impl From<Outcome> for Result<Reply, Error> {
    fn from(o: Outcome) -> Self {
        match o {
            Outcome::Ok { reply } => Ok(reply),
            Outcome::Err { error } => Err(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Short-lived wire messages, like `ServerMsg`: boxing the big variant would buy nothing.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ClientMsg {
    Hello {
        proto: Version,
        client: ClientInfo,
        #[serde(default)]
        features: Vec<String>,
    },
    Request {
        id: u32,
        req: Request,
    },
    /// Start receiving frames. `control`: become the controller (its size wins, SPEC §5.8).
    Subscribe {
        session: SessionId,
        #[serde(default)]
        size: Option<TermSize>,
        #[serde(default)]
        control: bool,
    },
    Unsubscribe {
        session: SessionId,
    },
    /// Finished painting up to `seq` (one unacked frame per subscription, SPEC §6.5).
    Ack {
        session: SessionId,
        seq: u64,
    },
    Input {
        session: SessionId,
        event: InputEvent,
    },
    /// Keys exactly once (1.52, WEB2.3; sent only to a daemon whose `Welcome` lists
    /// [`FEATURE_INPUT_SEQ`]): input numbered within a client's `stream` (one per page and
    /// session, from 1, kept across reconnects), so the daemon types each number at most once and
    /// says how far it got (`ServerMsg::Typed`). `replay`: keys sent again after a reconnect or
    /// an unanswered wait; the daemon types those it hasn't seen only if the first was typed at
    /// most [`REPLAY_WINDOW_MS`] ago and every one carries the session's `state_token` as it is
    /// now, else it refuses them all. Live keys are typed as they come unless they arrive late
    /// (`SeqKey::typed_ms`): more than [`REPLAY_WINDOW_MS`] after they were typed they are judged
    /// by their tokens, more than [`LATE_LIMIT_MS`] after they are refused (SPEC §16.4 WEB1.8,
    /// "Every key exactly once").
    Keys {
        session: SessionId,
        stream: String,
        keys: Vec<SeqKey>,
        #[serde(default)]
        replay: bool,
    },
    /// Honoured only from the controller.
    Resize {
        session: SessionId,
        size: TermSize,
    },
    WatchEvents,
    /// The session this client's user is looking at (`@focused`), and whether the client's
    /// terminal window has focus: a session shown in a focused terminal raises no attention.
    Focus {
        session: SessionId,
        #[serde(default = "yes")]
        terminal_focused: bool,
    },
    Ping,
}

/// One numbered input event of a [`ClientMsg::Keys`] (1.52).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeqKey {
    /// Its number in its stream: from 1, one more for each event.
    pub n: u64,
    pub event: InputEvent,
    /// The session's `state_token` of the last frame the client applied when this was typed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// A replay's: how long ago it was typed, in ms.
    #[serde(default)]
    pub age_ms: u64,
    /// When it was typed, on the daemon's clock as the client reckons it: the `at_ms` of the last
    /// frame it applied plus the time since that frame arrived (no clocks need agree). The
    /// daemon's `now_ms` minus this is how late the key is, its time on the wire included (a
    /// dying connection can deliver keys long after they were typed). `None`: no frame seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub typed_ms: Option<u64>,
    /// The highest refused number of its stream the client had heard of (`Typed.refused`) when
    /// this was typed. A key typed before its client heard of a refusal before it follows keys
    /// that weren't typed, so it isn't either (half a command is worse than none); one typed
    /// after is judged on its own.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub heard: u64,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// A replay waits at most this long (from its first key being typed) to be typed: older keys are
/// refused (1.52, WEB2.3), whatever the session.
pub const REPLAY_WINDOW_MS: u64 = 5_000;
/// Keys arriving this long after they were typed (`SeqKey::typed_ms`) are refused, live or not
/// (1.52): well before the web client gives up on an unanswered key (15 s) and says so, so a
/// key it said may not have arrived is never typed after the person typed it again.
pub const LATE_LIMIT_MS: u64 = 10_000;
/// The most events one [`ClientMsg::Keys`] may carry.
pub const MAX_SEQ_KEYS: usize = 4_096;
/// The feature a client lists in its `Hello` to number its input, and the daemon lists back
/// when it can (1.52).
pub const FEATURE_INPUT_SEQ: &str = "input_seq";

/// A stream's name: 1 to 64 of `A-Z a-z 0-9 - _`.
pub fn valid_stream(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Why keys of a [`ClientMsg::Keys`] weren't typed (1.52).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefusedWhy {
    /// A replay: what the session waits for changed since they were typed.
    Changed,
    /// A replay: the first was typed more than [`REPLAY_WINDOW_MS`] ago.
    Stale,
    /// A replay: the daemon can't tell whether they were typed already (it lost track of the
    /// stream), or the session's machine runs a ptyro that can't check.
    Unknown,
    /// This device may only watch.
    Scope,
    /// The session isn't running (or is a lifecycle script, which is read-only).
    Ended,
    /// The session's machine is offline.
    Offline,
    /// Malformed: a bad stream name, numbers not rising, too many.
    Invalid,
    /// The session isn't reading its input (stopped, or stuck) and its input queue is full: these
    /// were dropped, not typed.
    Overflow,
    /// A reason a later daemon has.
    #[serde(other)]
    Other,
}

/// Keys `from..=to` of a stream were not typed and never will be.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Refused {
    pub from: u64,
    pub to: u64,
    pub why: RefusedWhy,
    /// For people.
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenFrame {
    pub session: SessionId,
    /// Applying this frame brings the client up to `seq`.
    pub seq: u64,
    /// Discard the cache (and style table) first.
    pub keyframe: bool,
    pub delta: ScreenDelta,
    /// The session's `state_token` as this frame was made (1.52; `SessionInfo::state_token`),
    /// taken before its screen: never newer than what the frame shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state_token: Option<String>,
    /// The daemon's clock (`now_ms`) as this frame was made (1.52): keys typed after it say when
    /// on this clock (`SeqKey::typed_ms`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum DomainEvent {
    SessionCreated {
        info: SessionInfo,
    },
    SessionUpdated {
        info: SessionInfo,
    },
    SessionExited {
        info: SessionInfo,
    },
    SessionRemoved {
        id: SessionId,
    },
    ControllerChanged {
        session: SessionId,
        #[serde(default)]
        controller: Option<ClientId>,
    },
    Bell {
        session: SessionId,
    },
    /// OSC 52 copy from the program; sent only to the session's controller (SPEC §17).
    Clipboard {
        session: SessionId,
        text: String,
    },
    /// The session's own process was suspended (Ctrl-Z) with no shell to `fg` it, so the daemon
    /// resumed it.
    SessionResumed {
        session: SessionId,
    },
    /// OSC 9/777/99 notification from the program.
    Notification {
        session: SessionId,
        text: String,
    },
    /// The session's command was started again (same id); viewers should resubscribe.
    SessionRestarted {
        info: SessionInfo,
    },
    /// The user config file changed; `error` is set if it no longer parses (the old one stays).
    ConfigReloaded {
        #[serde(default)]
        error: Option<String>,
    },
    ProjectUpdated {
        info: ProjectInfo,
    },
    ProjectRemoved {
        id: String,
    },
    /// A repository a session runs in was registered on its own (UX1.5), in `workspace`.
    ProjectAutoAdded {
        info: ProjectInfo,
        workspace: String,
        #[serde(default)]
        notes: Vec<String>,
    },
    WorkspaceUpdated {
        info: WorkspaceInfo,
    },
    WorkspaceRemoved {
        id: String,
    },
    /// A mirrored machine was added or its link changed state (MM1.B).
    MachineUpdated {
        info: ptyro_core::model::MachineInfo,
    },
    MachineRemoved {
        name: String,
    },
    /// Created, changed state, or new repository status.
    WorktreeUpdated {
        info: WorktreeInfo,
    },
    WorktreeRemoved {
        id: String,
    },
    /// A step of worktree creation or removal (SPEC §10.3: progress streamed as events).
    WorktreeProgress {
        worktree: String,
        step: String,
    },
    /// A session wants you (what the notifier was given, before mute, quiet hours or channels):
    /// how a linked machine's alerts reach the daemon that mirrors it (SPEC §16.4b).
    Alert {
        alert: Alert,
    },
    /// Show this notification (TUIs: OSC 9/777 to the outer terminal, and a bell).
    Notify {
        session: SessionId,
        kind: AttentionKind,
        title: String,
        body: String,
        /// Ring the bell too.
        bell: bool,
    },
    UsageUpdated {
        usage: Usage,
    },
    /// The daemon's computer's load average changed (1.37; `[ui] load`): `None` once it is off.
    HostLoad {
        #[serde(default)]
        load: Option<HostLoad>,
    },
    /// This client fell behind and missed `count` events (only it gets this): re-read state.
    EventsLost {
        count: u64,
    },
    /// The knowledge base changed (1.56, SPEC §25.14): something new can be found (an item
    /// written or grown), or something went (forgotten, expired). `kinds`: the kinds of the
    /// items that changed. It says nothing of what they hold: a client that shows the Library
    /// asks again. To every watcher; never mirrored from another machine.
    KbUpdated {
        #[serde(default)]
        kinds: Vec<ptyro_core::kb::ItemKind>,
    },
    /// A pass over a root is under way (1.59): `done` of `of` files and commits are read.
    /// At most a few a second, and one when the pass ends (`done` = `of`). To every watcher.
    KbProgress {
        /// The root's id.
        root: String,
        name: String,
        done: u64,
        of: u64,
    },
    /// A setup run's progress (protocol 1.31): a step started, a line of its output, ✓, ✗ with
    /// the fix, and at the end the report.
    SetupProgress {
        run: String,
        event: ptyro_agents::setup::Event,
        /// Protocol 1.34: the event's number in its run, from 1 (0: an older daemon's,
        /// unnumbered), so a client joining a run mid-way can tell what `SetupRunning` held.
        #[serde(default)]
        seq: u64,
    },
}

/// The setup run going now (protocol 1.34, `Reply::SetupPlan`): its id, the plan it runs, and its
/// events so far (the latest few hundred).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupRunning {
    pub run: String,
    pub plan: ptyro_agents::setup::Plan,
    pub events: Vec<SetupLogged>,
}

/// One event of a setup run, as `DomainEvent::SetupProgress` carried it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupLogged {
    pub seq: u64,
    pub event: ptyro_agents::setup::Event,
}

fn yes() -> bool {
    true
}

/// One status-engine decision, for `ptyro status --explain` (SPEC §9.2).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExplainLine {
    pub at_ms: u64,
    pub source: String,
    pub signal: String,
    pub applied: bool,
    /// Why it was or wasn't applied.
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Short-lived wire messages: boxing the big variant would buy nothing.
#[allow(clippy::large_enum_variant)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        proto: Version,
        daemon_version: String,
        client_id: ClientId,
        #[serde(default)]
        features: Vec<String>,
        started_ms: u64,
        /// What a paired device may do (1.15); absent for a local client, which may do anything.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        scope: Option<Scope>,
        /// The daemon's machine (see `DaemonStatus::machine`), so a client can show it at once.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        machine: Option<String>,
    },
    Reject {
        reason: String,
        daemon_version: String,
    },
    Response {
        id: u32,
        outcome: Outcome,
    },
    Screen {
        frame: ScreenFrame,
    },
    Event {
        event: DomainEvent,
    },
    /// The daemon is going away; clients may reconnect.
    Goodbye {
        reason: String,
    },
    Pong,
    /// Keys of a `stream` (1.52, `ClientMsg::Keys`): every number up to `upto` is settled (typed,
    /// or refused), and `refused` says which weren't typed, and why: this message's, and those
    /// of keys it brought again (that answer may have been lost with its connection).
    Typed {
        session: SessionId,
        stream: String,
        upto: u64,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        refused: Vec<Refused>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Encoding {
    #[default]
    MsgPack,
    Json,
}

#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("msgpack encode: {0}")]
    Encode(#[from] rmp_serde::encode::Error),
    #[error("msgpack decode: {0}")]
    Decode(#[from] rmp_serde::decode::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("empty frame")]
    Empty,
    #[error("zstd: {0}")]
    Zstd(std::io::Error),
}

/// The feature both sides list to compress frames (M8.7).
pub const FEATURE_ZSTD: &str = "zstd";
/// Frames smaller than this aren't worth compressing.
pub const COMPRESS_MIN: usize = 512;
/// A zstd frame's magic number; no MessagePack map or JSON object starts with it, so a payload
/// says itself whether it is compressed.
pub const ZSTD_MAGIC: [u8; 4] = [0x28, 0xb5, 0x2f, 0xfd];

/// [`encode`], then zstd (level 1: fast; screens compress ~5–10×) when it pays.
pub fn encode_compressed<T: Serialize>(msg: &T, enc: Encoding) -> Result<bytes::Bytes, CodecError> {
    let raw = encode(msg, enc)?;
    if raw.len() < COMPRESS_MIN {
        return Ok(raw);
    }
    let z = zstd::bulk::compress(&raw, 1).map_err(CodecError::Zstd)?;
    Ok(if z.len() < raw.len() { z.into() } else { raw })
}

pub fn encode<T: Serialize>(msg: &T, enc: Encoding) -> Result<bytes::Bytes, CodecError> {
    Ok(match enc {
        Encoding::MsgPack => rmp_serde::to_vec_named(msg)?.into(),
        Encoding::Json => serde_json::to_vec(msg)?.into(),
    })
}

/// Decode a payload, reporting which encoding it used.
pub fn decode<T: serde::de::DeserializeOwned>(payload: &[u8]) -> Result<(T, Encoding), CodecError> {
    if payload.starts_with(&ZSTD_MAGIC) {
        let raw = zstd::bulk::decompress(payload, MAX_FRAME).map_err(CodecError::Zstd)?;
        if raw.starts_with(&ZSTD_MAGIC) {
            return Err(CodecError::Empty);
        }
        return decode(&raw);
    }
    match payload.first() {
        None => Err(CodecError::Empty),
        Some(b'{') => Ok((serde_json::from_slice(payload)?, Encoding::Json)),
        Some(_) => Ok((rmp_serde::from_slice(payload)?, Encoding::MsgPack)),
    }
}

/// The length-delimited framing shared by every transport.
pub fn framing() -> tokio_util::codec::LengthDelimitedCodec {
    tokio_util::codec::LengthDelimitedCodec::builder()
        .length_field_type::<u32>()
        .big_endian()
        .max_frame_length(MAX_FRAME)
        .new_codec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptyro_core::input::{KeyCode, KeyEvent, Mods};
    use ptyro_core::screen::{Color, RowUpdate, Run, Style, StyleDef};

    fn round_trip<T: Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(m: T) {
        for enc in [Encoding::MsgPack, Encoding::Json] {
            let bytes = encode(&m, enc).unwrap();
            let (back, got): (T, _) = decode(&bytes).unwrap();
            assert_eq!(back, m);
            assert_eq!(got, enc);
        }
    }

    #[test]
    fn client_messages_round_trip() {
        let id = SessionId::new();
        round_trip(ClientMsg::Hello {
            proto: PROTO,
            client: ClientInfo {
                kind: ClientKind::Tui,
                version: "0".into(),
                pid: 1,
                outer: Some(OuterTerm { fg: Some([1, 2, 3]), bg: None, kitty_keyboard: true }),
                token: Some("ptd_x".into()),
                via: Some("ws:100.64.0.7:51000".into()),
            },
            features: vec![],
        });
        round_trip(ClientMsg::Request {
            id: 8,
            req: Request::PushSubscribe {
                sub: PushSub {
                    endpoint: "https://push.example/x".into(),
                    p256dh: "k".into(),
                    auth: "a".into(),
                },
            },
        });
        round_trip(ClientMsg::Request {
            id: 9,
            req: Request::DevicePair {
                name: "phone".into(),
                scope: Scope::Approve,
                machine: false,
            },
        });
        round_trip(ClientMsg::Request {
            id: 10,
            req: Request::DeviceClaim {
                code: "ptp_x".into(),
                via: Some("ws:127.0.0.1".into()),
                name: None,
            },
        });
        round_trip(ClientMsg::Request {
            id: 7,
            req: Request::Spawn {
                spec: SpawnSpec {
                    argv: vec!["sh".into()],
                    cwd: "/".into(),
                    ..SpawnSpec::default()
                },
            },
        });
        round_trip(ClientMsg::Input {
            session: id,
            event: InputEvent::Key {
                key: KeyEvent::new(KeyCode::Char { c: 'x' }, Mods(Mods::CTRL)),
            },
        });
        round_trip(ClientMsg::Subscribe {
            session: id,
            size: Some(TermSize::new(80, 24)),
            control: true,
        });
        round_trip(ClientMsg::Keys {
            session: id,
            stream: "a-1_B".into(),
            keys: vec![
                SeqKey {
                    n: 4,
                    event: InputEvent::Paste { text: "y".into() },
                    token: Some("t".into()),
                    age_ms: 1200,
                    typed_ms: Some(1_700_000_000_000),
                    heard: 3,
                },
                SeqKey {
                    n: 5,
                    event: InputEvent::Key { key: KeyEvent::new(KeyCode::Enter, Mods(0)) },
                    token: None,
                    age_ms: 0,
                    typed_ms: None,
                    heard: 0,
                },
            ],
            replay: true,
        });
    }

    /// The knowledge base's messages (1.54): each way round, and as a page writes them (JSON,
    /// what it has no use for left out).
    #[test]
    fn knowledge_base_messages_round_trip() {
        use ptyro_core::kb::search::{HitKind, KbCount, KbHit, KbListed, KbSkipped, KbStatusInfo};
        use ptyro_core::kb::{ChunkKind, ItemKind, KbChunk, KbItem, Writer};
        round_trip(Request::KbSearch {
            query: "retry policy kind:session".into(),
            project: Some("ptyro".into()),
            kinds: vec![HitKind::Session, HitKind::Note],
            since_ms: Some(1),
            before_ms: Some(2),
            limit: Some(5),
            here: Some("/src/ptyro".into()),
            machines: true,
            machine: Some("laptop2".into()),
            profile: Some("work".into()),
            session: Some("01JB0000000000000000000S01".into()),
            worktree: Some("w1".into()),
            by_profile: true,
        });
        // 1.63: a search within a row's history, and a note written again from the text it
        // was read as; an older client's messages say neither.
        let m: Request = serde_json::from_str(r#"{"t":"kb_search","query":"x"}"#).unwrap();
        assert!(matches!(m, Request::KbSearch { session: None, worktree: None, .. }));
        round_trip(Request::KbNote {
            text: "# X\n".into(),
            title: None,
            project: None,
            profile: None,
            tags: Vec::new(),
            replaces: None,
            addr: Some("k:7f3k".into()),
            base: Some("9f2c".into()),
        });
        round_trip(Request::KbRead {
            addr: "laptop2:k:7f3k/12".into(),
            before: Some(1),
            after: None,
            profile: Some("work".into()),
        });
        round_trip(Request::KbRecent {
            kinds: vec![ItemKind::Session],
            project: None,
            session: Some("01JB0000000000000000000S01".into()),
            worktree: Some("w1".into()),
            since_ms: Some(3),
            before_ms: Some(9),
            limit: None,
            machine: Some("laptop2".into()),
            writer: Some(Writer::User),
            profile: Some("work".into()),
        });
        round_trip(Request::KbNote {
            text: "we chose X because Y".into(),
            title: Some("X".into()),
            project: Some("web".into()),
            profile: Some("work".into()),
            tags: vec!["decision".into()],
            replaces: Some("k:7f3k".into()),
            addr: None,
            base: None,
        });
        round_trip(Request::KbNotes {
            project: Some("_global".into()),
            writer: Some(Writer::Agent),
            profile: None,
        });
        // 1.69: the Library's lens. An older client's message is everything.
        round_trip(Request::KbNotes { project: None, writer: None, profile: Some("work".into()) });
        round_trip(Request::KbRoots { machine: None, profile: Some("work".into()) });
        let m: Request = serde_json::from_str(r#"{"t":"kb_notes"}"#).unwrap();
        assert!(matches!(m, Request::KbNotes { profile: None, .. }));
        round_trip(Request::KbNoteRead { addr: "k:7f3k".into() });
        round_trip(Request::KbSync {
            roots: vec!["docs".into()],
            machine: None,
            confirm_removal: false,
        });
        round_trip(Request::KbSync { roots: vec![], machine: None, confirm_removal: true });
        round_trip(Request::KbPlace {
            root: "docs".into(),
            profile: "all".into(),
            machine: Some("laptop2".into()),
        });
        let m: Request = serde_json::from_str(r#"{"t":"kb_sync"}"#).unwrap();
        assert_eq!(m, Request::KbSync { roots: Vec::new(), machine: None, confirm_removal: false });
        round_trip(Request::KbRoots { machine: None, profile: None });
        // 1.60: a linked machine's roots; an older client's message is this machine's.
        round_trip(Request::KbRoots { machine: Some("laptop2".into()), profile: None });
        let m: Request = serde_json::from_str(r#"{"t":"kb_roots"}"#).unwrap();
        assert_eq!(m, Request::KbRoots { machine: None, profile: None });
        round_trip(Request::KbSync {
            roots: Vec::new(),
            machine: Some("laptop2".into()),
            confirm_removal: false,
        });
        let m: Request =
            serde_json::from_str(r#"{"t":"kb_remove","root":"docs","machine":"laptop2"}"#).unwrap();
        assert!(
            matches!(m, Request::KbRemove { confirmed: false, machine: Some(m), .. } if m == "laptop2")
        );
        round_trip(Request::KbIngest {
            spec: ptyro_core::kb::RootSpec {
                path: "/src/docs".into(),
                name: Some("docs".into()),
                options: ptyro_core::kb::RootOptions {
                    include: vec!["*.md".into()],
                    code: Some(true),
                    once: true,
                    ..Default::default()
                },
                ..Default::default()
            },
            machine: Some("laptop2".into()),
        });
        let m: Request = serde_json::from_str(r#"{"t":"kb_ingest","spec":{"path":"/x"}}"#).unwrap();
        assert!(
            matches!(m, Request::KbIngest { spec, machine: None } if spec.path == "/x" && spec.options == Default::default())
        );
        round_trip(Request::KbRemove { root: "docs".into(), confirmed: true, machine: None });
        round_trip(Request::KbHistory {
            agent: Some("claude".into()),
            profile: None,
            since_ms: Some(5),
            dry_run: true,
            machine: None,
        });
        let m: Request = serde_json::from_str(r#"{"t":"kb_history"}"#).unwrap();
        assert!(matches!(m, Request::KbHistory { agent: None, dry_run: false, .. }));
        round_trip(ServerMsg::Event {
            event: DomainEvent::KbProgress {
                root: "r1".into(),
                name: "docs".into(),
                done: 3,
                of: 9,
            },
        });
        let root = ptyro_core::kb::KbRootInfo {
            root: ptyro_core::kb::KbRoot {
                id: "r1".into(),
                name: "docs".into(),
                kind: ptyro_core::kb::RootKind::Folder,
                path: "/src/docs".into(),
                project: None,
                profile: Some("work".into()),
                options: Default::default(),
                head: Some("abc".into()),
                state: ptyro_core::kb::RootState::Syncing,
                error: None,
                added_ms: Some(1),
                synced_ms: None,
            },
            project_name: None,
            files: 3,
            commits: 2,
            chunks: 9,
            progress: Some((1, 4)),
            removing: false,
            seen_by: Some("work".into()),
        };
        round_trip(Reply::KbRoots { roots: vec![root.clone()] });
        round_trip(Reply::KbPlaced { root: root.clone() });
        round_trip(Reply::KbIngested {
            root,
            plan: ptyro_core::kb::KbPlan {
                files: 3,
                documents: 1,
                git: true,
                ..Default::default()
            },
        });
        round_trip(Reply::KbRemoved { name: "docs".into(), items: 3, chunks: 9 });
        round_trip(Reply::KbHistory {
            plan: ptyro_core::kb::KbHistoryPlan {
                found: 4,
                new: 2,
                places: vec![ptyro_core::kb::KbHistoryPlace {
                    agent: "claude".into(),
                    profile: "default".into(),
                    dir: "/home/u/.claude".into(),
                    found: 4,
                    new: 2,
                }],
                ..Default::default()
            },
        });
        round_trip(ServerMsg::Event {
            event: DomainEvent::KbUpdated { kinds: vec![ItemKind::Session] },
        });
        round_trip(Request::KbForget {
            addrs: vec!["k:7f3k".into()],
            query: None,
            confirmed: true,
            session: None,
        });
        round_trip(Request::KbForget {
            addrs: Vec::new(),
            query: None,
            confirmed: true,
            session: Some("brisk-rook".into()),
        });
        round_trip(Request::KbStatus);
        // 1.64: home.
        round_trip(Request::Home { trail: None, dismiss: None, restore: false, here: false });
        round_trip(Request::Home {
            trail: Some("ptyro".into()),
            dismiss: Some(HomeDismiss { key: "commit:w1".into(), stamp: "2:0:abc".into() }),
            restore: true,
            here: true,
        });
        assert_eq!(
            serde_json::to_string(&Request::Home {
                trail: None,
                dismiss: None,
                restore: false,
                here: false
            })
            .unwrap(),
            r#"{"t":"home"}"#
        );
        round_trip(Reply::Home { home: Box::default() });
        // 1.66: Home Mission Control Activity X-Ray & brief refresh.
        round_trip(Request::HomeActivity { session: "s1".into(), filter: None });
        round_trip(Request::HomeActivity {
            session: "s1".into(),
            filter: Some(ptyro_core::home::ActivityFilter::Attention),
        });
        round_trip(Request::HomeRefreshBrief { session: None });
        round_trip(Request::HomeRefreshBrief { session: Some("s1".into()) });
        round_trip(Request::HomeStandup { profile: Some("work".into()), force: true });
        round_trip(Request::FleetAsk {
            profile: Some("work".into()),
            question: "What broke the auth tests?".into(),
        });
        round_trip(Request::SecondOpinion { session: "s1".into(), agent: Some("codex".into()) });
        round_trip(Reply::HomeStandup {
            standup: Box::new(ptyro_core::home::StandupBrief {
                profile: "work".into(),
                at_ms: 1000,
                away_ms: 1_800_000,
                headline: "1 blocked, 2 working".into(),
                bullets: vec!["auth-oauth needs approval".into()],
                triage_order: vec!["auth-oauth".into()],
            }),
        });
        round_trip(Reply::FleetAnswer {
            answer: Box::new(ptyro_core::home::FleetAnswer {
                profile: "work".into(),
                question: "status?".into(),
                answer: "auth-oauth is waiting on cargo test".into(),
                cited_sessions: vec!["auth-oauth".into()],
                at_ms: 1000,
            }),
        });
        round_trip(Reply::SecondOpinion {
            opinion: Box::new(ptyro_core::home::SecondOpinion {
                verdict: ptyro_core::home::OpinionVerdict::Caution,
                reviewer_agent: "codex".into(),
                reviewer_model: Some("gpt-5.4-mini".into()),
                bullets: vec!["Missing null check in callback".into()],
                head_sha: Some("abc1234".into()),
                at_ms: 1000,
            }),
        });
        round_trip(Reply::HomeActivity {
            activity: Box::new(ptyro_core::home::ActivityXRay {
                session: "s1".into(),
                available: true,
                reason: None,
                counts: ptyro_core::home::ActivityCounts {
                    commands: 2,
                    reads: 1,
                    edits: 1,
                    failures: 1,
                    risky: 1,
                    subagent_steps: 1,
                },
                entries: vec![ptyro_core::home::ActivityEntry {
                    at_ms: 42,
                    kind: ptyro_core::home::ActivityKind::Command,
                    tool: "Bash".into(),
                    title: "cargo test".into(),
                    detail: "cargo test".into(),
                    failed: true,
                    risky: false,
                    duration_ms: Some(1200),
                    output_tail: Some("failed".into()),
                    subagent: Some("Explore".into()),
                }],
            }),
        });
        let item = KbItem {
            id: "01JB0000000000000000007F3K".into(),
            uri: "session://claude/c1".into(),
            kind: ItemKind::Session,
            root: None,
            title: Some("retry policy".into()),
            rel: None,
            project: Some("p1".into()),
            workspace: Some("w1".into()),
            worktree: None,
            branch: Some("main".into()),
            profile: Some("work".into()),
            agent: Some("claude".into()),
            model: None,
            session: None,
            writer: Writer::Agent,
            files: vec!["src/retry.rs".into()],
            hash: None,
            cursor: Some(serde_json::json!({ "offset": 12 })),
            chunks: 3,
            started_ms: Some(1),
            ended_ms: Some(2),
            ingested_ms: Some(3),
            origin: "m1".into(),
            forgotten_ms: None,
        };
        let listed = KbListed {
            addr: "k:7f3k".into(),
            item,
            project_name: Some("ptyro".into()),
            workspace_name: None,
        };
        round_trip(Reply::KbHits {
            hits: vec![KbHit {
                addr: "k:7f3k/1".into(),
                item: "01JB0000000000000000007F3K".into(),
                idx: 1,
                uri: "session://claude/c1".into(),
                kind: HitKind::Session,
                part: "user".into(),
                title: Some("retry policy".into()),
                heading: None,
                snippet: "the \u{2}retry\u{3} policy".into(),
                at_ms: 2,
                project: Some("p1".into()),
                workspace: Some("w1".into()),
                project_name: Some("ptyro".into()),
                workspace_name: Some("main".into()),
                profile: Some("work".into()),
                agent: Some("claude".into()),
                writer: Some(Writer::Agent),
                machine: None,
                how: "both".into(),
                score: 0.031,
            }],
            words_only: Some("by words only: meaning search is off".into()),
            left_out: vec!["laptop2 is offline since 10:02".into()],
            // 1.69: the best hits counted by whose they are.
            by_profile: vec![
                ptyro_core::kb::search::KbProfileCount { profile: None, items: 2, today: 0 },
                ptyro_core::kb::search::KbProfileCount {
                    profile: Some("work".into()),
                    items: 5,
                    today: 0,
                },
            ],
        });
        round_trip(Reply::KbDoc {
            item: listed.clone(),
            chunks: vec![KbChunk {
                seq: 7,
                item: "01JB0000000000000000007F3K".into(),
                idx: 1,
                kind: ChunkKind::User,
                anchor: Some("u1".into()),
                heading: None,
                text: "the retry policy".into(),
                meta: None,
                at_ms: 2,
            }],
            at: Some(1),
            stale: false,
        });
        round_trip(Reply::KbNoted { item: listed.clone(), path: "/data/kb/notes/x.md".into() });
        let text = Reply::KbNoteText {
            item: listed.clone(),
            text: "# X\n".into(),
            path: "/data/kb/notes/x.md".into(),
            version: "9f2c".into(),
        };
        // (A daemon from before 1.63 says no version: read as none.)
        let mut older = serde_json::to_value(&text).unwrap();
        older.as_object_mut().unwrap().remove("version");
        let m: Reply = serde_json::from_value(older).unwrap();
        assert!(matches!(m, Reply::KbNoteText { version, .. } if version.is_empty()));
        round_trip(text);
        round_trip(Reply::KbSynced { notes: 3, changed: 1, removed: 0, roots: 2 });
        round_trip(Reply::KbItems { items: vec![listed] });
        round_trip(Reply::KbForgotten { items: 1, chunks: 3 });
        round_trip(Reply::KbStatus {
            status: KbStatusInfo {
                enabled: true,
                sessions: true,
                shell: "commands".into(),
                retain_days: 90,
                error: None,
                path: "/data/kb.db".into(),
                bytes: 4096,
                notes: "/data/kb/notes".into(),
                kinds: vec![KbCount { kind: ItemKind::Session, items: 1, chunks: 3 }],
                vectors: 2,
                meaning: Some("meaning search: off".into()),
                roots: 0,
                failing: vec!["docs: /src/docs is gone".into()],
                forgotten: 1,
                queued: 0,
                skipped: vec![KbSkipped {
                    uri: "file:///x/.env".into(),
                    why: "never read".into(),
                    at_ms: 5,
                }],
                inject: true,
                offered: vec![ptyro_core::kb::offer::KbOffer {
                    at_ms: 6,
                    session: "01JB0000000000000000000S01".into(),
                    name: "fix-login".into(),
                    pointers: vec![ptyro_core::kb::offer::KbPointer {
                        addr: "k:7f3k/4".into(),
                        kind: HitKind::Session,
                        title: Some("Retry policy".into()),
                        at_ms: 3,
                        project: Some("api".into()),
                    }],
                }],
                profiles: vec![ptyro_core::kb::search::KbProfileCount {
                    profile: Some("work".into()),
                    items: 9,
                    today: 2,
                }],
            },
        });
        // 1.61: what is kept of shells; a daemon from before says nothing of it. 1.62: nor
        // of what is offered at a prompt.
        let old: Reply =
            serde_json::from_str(r#"{"t":"kb_status","status":{"enabled":true}}"#).unwrap();
        assert!(
            matches!(old, Reply::KbStatus { status } if status.shell.is_empty() && !status.inject && status.offered.is_empty())
        );
        // As a page writes them.
        let (m, _): (Request, _) = decode(br#"{"t":"kb_search","query":"retry"}"#).unwrap();
        assert!(
            matches!(m, Request::KbSearch { limit: None, here: None, machines: false, machine: None, profile: None, ref kinds, .. } if kinds.is_empty())
        );
        let (m, _): (Request, _) = decode(br#"{"t":"kb_read","addr":"k:7f3k"}"#).unwrap();
        assert!(matches!(m, Request::KbRead { before: None, after: None, .. }));
        let (m, _): (Request, _) = decode(br#"{"t":"kb_recent"}"#).unwrap();
        assert!(matches!(
            m,
            Request::KbRecent { limit: None, session: None, worktree: None, since_ms: None, .. }
        ));
        // Nothing is forgotten by a request that doesn't say it was agreed to.
        let (m, _): (Request, _) = decode(br#"{"t":"kb_forget","addrs":["k:7f3k"]}"#).unwrap();
        assert!(matches!(m, Request::KbForget { confirmed: false, query: None, .. }));
        let (m, _): (Request, _) = decode(br#"{"t":"kb_status"}"#).unwrap();
        assert_eq!(m, Request::KbStatus);
        // A note is its text; everything else has a default.
        let (m, _): (Request, _) = decode(br#"{"t":"kb_note","text":"x"}"#).unwrap();
        assert!(
            matches!(m, Request::KbNote { title: None, project: None, profile: None, replaces: None, addr: None, ref tags, .. } if tags.is_empty())
        );
        let (m, _): (Request, _) = decode(br#"{"t":"kb_notes"}"#).unwrap();
        assert_eq!(m, Request::KbNotes { project: None, writer: None, profile: None });
        // A status from a daemon that says less still reads.
        let (m, _): (Reply, _) =
            decode(br#"{"t":"kb_status","status":{"enabled":false}}"#).unwrap();
        assert!(
            matches!(m, Reply::KbStatus { status } if !status.enabled && status.kinds.is_empty())
        );
    }

    /// The web app's shapes (JSON, fields left out) read; what 1.51 sent still reads the same.
    #[test]
    fn numbered_keys_read_as_the_web_app_sends_them() {
        let id = SessionId::new();
        let j = format!(
            r#"{{"t":"keys","session":"{id}","stream":"x","keys":[{{"n":1,"event":{{"t":"paste","text":"hi"}}}}]}}"#
        );
        let (m, _): (ClientMsg, _) = decode(j.as_bytes()).unwrap();
        let ClientMsg::Keys { keys, replay, .. } = m else { panic!("{m:?}") };
        assert!(!replay);
        assert_eq!((keys[0].n, keys[0].token.as_deref(), keys[0].age_ms), (1, None, 0));
        assert_eq!((keys[0].typed_ms, keys[0].heard), (None, 0));
        // A frame and a send without the 1.52 fields.
        let j = format!(
            r#"{{"t":"screen","frame":{{"session":"{id}","seq":1,"keyframe":true,"delta":{{"rows":[],"styles":[]}}}}}}"#
        );
        let (m, _): (ServerMsg, _) = decode(j.as_bytes()).unwrap();
        assert!(
            matches!(m, ServerMsg::Screen { frame } if frame.state_token.is_none() && frame.at_ms.is_none())
        );
        let (m, _): (Request, _) =
            decode(br#"{"t":"send_text","addr":"a","text":"x","enter":true}"#).unwrap();
        assert!(matches!(m, Request::SendText { once: None, .. }));
        // A reason from a later daemon still reads.
        let r: Refused =
            serde_json::from_str(r#"{"from":1,"to":2,"why":"brand_new","reason":"r"}"#).unwrap();
        assert_eq!(r.why, RefusedWhy::Other);
    }

    #[test]
    fn stream_names_are_short_and_plain() {
        assert!(valid_stream("Ab-9_z"));
        assert!(valid_stream(&"a".repeat(64)));
        for bad in ["", "a b", "é", "a/b", &"a".repeat(65)] {
            assert!(!valid_stream(bad), "{bad:?}");
        }
    }

    #[test]
    fn server_messages_round_trip() {
        round_trip(ServerMsg::Screen {
            frame: ScreenFrame {
                session: SessionId::new(),
                seq: u64::MAX - 1,
                keyframe: true,
                delta: ScreenDelta {
                    size: Some(TermSize::new(10, 2)),
                    styles: vec![StyleDef {
                        id: 1,
                        style: Style { fg: Color::Indexed { i: 3 }, ..Style::default() },
                    }],
                    rows: vec![RowUpdate {
                        y: 0,
                        runs: vec![Run {
                            style: 1,
                            text: "é漢".into(),
                            wide: false,
                            clusters: Some(vec![1, 1]),
                        }],
                        wrapped: true,
                        prompt: true,
                    }],
                    title: Some(String::new()),
                    ..ScreenDelta::default()
                },
                state_token: Some("00ff00ff00ff00ff".into()),
                at_ms: Some(1_700_000_000_123),
            },
        });
        round_trip(ServerMsg::Typed {
            session: SessionId::new(),
            stream: "s1".into(),
            upto: 9,
            refused: vec![Refused {
                from: 7,
                to: 9,
                why: RefusedWhy::Changed,
                reason: "it asked something new".into(),
            }],
        });
        round_trip(ServerMsg::Typed {
            session: SessionId::new(),
            stream: "s1".into(),
            upto: 3,
            refused: vec![],
        });
        round_trip(ServerMsg::Response {
            id: 1,
            outcome: Outcome::Err { error: Error::missing("session", "x") },
        });
        round_trip(ServerMsg::Response {
            id: 1,
            outcome: Outcome::Err {
                error: Error::conflict("x").with_fix(ptyro_core::error::Again::Force, "Go"),
            },
        });
    }

    /// A fix kind from a later daemon reads as none, in both encodings; the reply still reads.
    #[test]
    fn a_later_fix_kind_does_not_break_the_reply() {
        let json = r#"{"t":"response","id":1,"outcome":{"t":"err","error":{"code":"conflict","message":"m","fix":{"fix":"keep_branch","label":"Keep"}}}}"#;
        let v: serde_json::Value = serde_json::from_str(json).unwrap();
        for enc in [Encoding::MsgPack, Encoding::Json] {
            let bytes = encode(&v, enc).unwrap();
            let (back, _): (ServerMsg, _) = decode(&bytes).unwrap();
            let ServerMsg::Response { outcome: Outcome::Err { error }, .. } = back else {
                panic!("not an error: {back:?}")
            };
            assert_eq!((error.message.as_str(), error.fix), ("m", None));
        }
    }

    #[test]
    fn compressed_frames_decode_like_plain_ones() {
        let big = ServerMsg::Event {
            event: DomainEvent::Notification { session: SessionId::new(), text: "x".repeat(5000) },
        };
        for enc in [Encoding::MsgPack, Encoding::Json] {
            let z = encode_compressed(&big, enc).unwrap();
            assert!(z.starts_with(&ZSTD_MAGIC) && z.len() < 1000, "{}", z.len());
            let (back, got): (ServerMsg, _) = decode(&z).unwrap();
            assert_eq!(back, big);
            assert_eq!(got, enc);
        }
        // Small ones stay plain.
        assert!(
            !encode_compressed(&ServerMsg::Pong, Encoding::MsgPack)
                .unwrap()
                .starts_with(&ZSTD_MAGIC)
        );
        // A bomb is refused, not allocated.
        let bomb = zstd::bulk::compress(&vec![b'{'; MAX_FRAME + 10], 1).unwrap();
        assert!(decode::<ServerMsg>(&bomb).is_err());
    }

    #[test]
    fn unknown_fields_are_ignored_for_forward_compatibility() {
        let json = br#"{"t":"ping","future_field":42}"#;
        let (m, _): (ClientMsg, _) = decode(json).unwrap();
        assert_eq!(m, ClientMsg::Ping);
    }
}
