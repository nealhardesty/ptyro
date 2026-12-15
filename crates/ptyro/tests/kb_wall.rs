//! The wall between profiles (SPEC §25.9), asked from inside an agent's session by every way
//! in, over a real daemon with the fake agents. What a session may see is decided by where its
//! process runs, never by what it says of itself or by which request it sends:
//!
//! - a process in a session that calls itself another machine's link is still that session;
//! - `KbStatus` names nothing another profile's sources were refused for;
//! - a note an agent writes has no secret in its file's name, its address or the tool's answer.

use std::time::{Duration, Instant};

use ptyro_client::Client;
use ptyro_core::kb::ChunkKind;
use ptyro_core::kb::RootSpec;
use ptyro_protocol::Request;

mod kbkit;
use kbkit::*;

/// Two profiles, each with its fake agents; `work` has a secret.
fn profiles() -> String {
    format!(
        "{}[profiles.work]\nclaude = \"~/.claude-work\"\n[profiles.work.secrets]\nDB_PASS = 'hunter2-value'\n[profiles.home]\nclaude = \"~/.claude-home\"\n",
        agents("")
    )
}

impl World {
    /// A request sent from inside the session `name`, by a client that calls itself `kind`:
    /// `ok: <reply as JSON>` or `error: <message>`.
    async fn asks(&self, c: &Client, name: &str, kind: &str, req: &Request) -> String {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let file = self.home().join(format!("as-{n}.txt"));
        let json = serde_json::to_string(req).unwrap();
        self.type_line(c, name, &format!("as {kind} {} {json}", file.display())).await;
        let deadline = Instant::now() + WAIT;
        loop {
            if let Ok(said) = std::fs::read_to_string(&file) {
                return said;
            }
            assert!(Instant::now() < deadline, "{name}: {json} never answered");
            tokio::time::sleep(Duration::from_millis(40)).await;
        }
    }
}

fn search(query: &str) -> Request {
    Request::KbSearch {
        query: query.into(),
        project: None,
        kinds: Vec::new(),
        since_ms: None,
        before_ms: None,
        limit: None,
        here: None,
        machines: false,
        machine: None,
        profile: None,
        session: None,
        worktree: None,
        by_profile: false,
    }
}

fn note(text: &str) -> Request {
    Request::KbNote {
        text: text.into(),
        title: None,
        project: None,
        profile: None,
        tags: Vec::new(),
        replaces: None,
        addr: None,
        base: None,
    }
}

/// A3, A4: `kind` in a client's hello is the client's own word. A process in an agent's
/// session that says it is a machine's link is answered as that session: behind the wall,
/// writing as the agent, refused what a person decides, and told nothing of other profiles'
/// refusals.
#[tokio::test(flavor = "multi_thread")]
async fn a_session_that_calls_itself_a_machine_is_still_behind_the_wall() {
    let w = World::new(&profiles());
    let c = w.d.client().await.unwrap();
    let b = w.agent_in(&c, "hb", "claude", Some("home")).await;
    let home = format!("session://claude/{}", b.conversation.unwrap());
    w.turn(&c, "hb", "edit other.txt zqhomeword").await;
    w.kept(&home, "the home turn", |k| k.has(ChunkKind::User, "edit other.txt zqhomeword")).await;
    // A source of the home profile that was refused: the status names it, to you.
    let dir = w.d.home.path().join("data/kb/notes/home/_global");
    std::fs::create_dir_all(&dir).unwrap();
    let keys: String = (0..30).map(|i| format!("API_TOKEN=abc{i}def456\n")).collect();
    std::fs::write(dir.join("zqkeys.md"), keys).unwrap();
    w.skipped("note://home/_global/zqkeys", "credentials").await;

    w.agent_in(&c, "wa", "claude", Some("work")).await;
    for kind in ["cli", "machine"] {
        // Search and read: nothing of the other profile.
        let said = w.asks(&c, "wa", kind, &search("zqhomeword")).await;
        assert!(said.starts_with("ok: ") && said.contains("\"hits\":[]"), "{kind}: {said}");
        assert!(!said.contains("other.txt"), "{kind}: {said}");
        // The status: no other profile's refusals, and what was offered to others is not said.
        let said = w.asks(&c, "wa", kind, &Request::KbStatus).await;
        assert!(said.starts_with("ok: ") && !said.contains("zqkeys"), "{kind}: {said}");
        // What is read and dropped is a person's to say.
        let spec = RootSpec { path: w.home().display().to_string(), ..RootSpec::default() };
        let said = w.asks(&c, "wa", kind, &Request::KbIngest { spec, machine: None }).await;
        assert!(said.starts_with("error: an agent's session doesn't add"), "{kind}: {said}");
        // A note is the agent's, under its profile, redacted.
        let text = format!("zq{kind}note pw hunter2-value");
        let said = w.asks(&c, "wa", kind, &note(&text)).await;
        assert!(said.starts_with("ok: ") && !said.contains("hunter2-value"), "{kind}: {said}");
        let file =
            w.d.home
                .path()
                .join(format!("data/kb/notes/work/_global/zq{kind}note-pw-secret-db-pass.md"));
        let text = std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{kind}: {e}: {said}"));
        assert!(text.starts_with("---\nby: claude"), "{kind}: {text}");
        assert!(text.contains("note pw <secret:DB_PASS>"), "{kind}: {text}");
    }
    assert!(!w.d.home.path().join("data/kb/notes/_all").exists(), "no note as `you`");
    // You still see it all.
    let found = w.json(&["recall", "--json", "zqhomeword"]);
    assert!(!found.as_array().unwrap().is_empty(), "{found}");
}

/// A2, C1: a secret in a note's first line is in no file name, no address, no heading and
/// not in what the tool answers.
#[tokio::test(flavor = "multi_thread")]
async fn a_remembered_notes_title_is_redacted_before_it_names_the_file() {
    let w = World::new(&profiles());
    let c = w.d.client().await.unwrap();
    w.agent_in(&c, "wa", "claude", Some("work")).await;
    let text = "hunter2-value opens staging\n\nzqstaging: rotate it monthly.";
    let said = w.mcp(&c, "wa", "remember", serde_json::json!({ "text": text })).await;
    assert!(said.starts_with("noted as k:"), "{said}");
    assert!(!said.contains("hunter2"), "{said}");
    let dir = w.d.home.path().join("data/kb/notes/work/_global");
    let names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["secret-db-pass-opens-staging.md"]);
    let found = w.json(&["recall", "--json", "zqstaging"]);
    assert_eq!(found[0]["uri"], "note://work/_global/secret-db-pass-opens-staging");
    assert!(!found.to_string().contains("hunter2"), "{found}");
    assert!(!w.bytes_hold("hunter2-value"), "the secret is in kb.db");
}

/// KB6.1: the Library's lens. From your own terminal, `--as PROFILE` shows what that profile's
/// agents see (its own and what is no profile's), `--as all` everything; a search asked
/// `by_profile` counts its best hits by whose they are, whatever the lens; a name no profile
/// has is refused with the ones there are.
#[tokio::test(flavor = "multi_thread")]
async fn the_lens_shows_what_a_profiles_agents_see_and_everything_is_all_of_it() {
    let w = World::new(&profiles());
    let c = w.d.client().await.unwrap();
    let h = w.agent_in(&c, "hb", "claude", Some("home")).await;
    let a = w.agent_in(&c, "wa", "claude", Some("work")).await;
    let home = format!("session://claude/{}", h.conversation.unwrap());
    let work = format!("session://claude/{}", a.conversation.unwrap());
    w.turn(&c, "hb", "edit home.txt zqlensword").await;
    w.turn(&c, "wa", "edit work.txt zqlensword").await;
    w.kept(&home, "the home turn", |k| k.has(ChunkKind::User, "edit home.txt zqlensword")).await;
    w.kept(&work, "the work turn", |k| k.has(ChunkKind::User, "edit work.txt zqlensword")).await;
    // A note every profile sees, and one only home's agents do.
    let o = w.cli(&["kb", "note", "zqlensword for everyone", "--title", "zq shared"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let o =
        w.cli(&["kb", "note", "zqlensword home only", "--title", "zq home", "--profile", "home"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let uris = |v: &serde_json::Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|x| x["uri"].as_str().or(x["item"]["uri"].as_str()).unwrap_or_default().to_owned())
            .collect()
    };
    let found = |args: &[&str]| uris(&w.json(args));
    let deadline = Instant::now() + WAIT;
    let all = loop {
        let all = found(&["recall", "--json", "--as", "all", "zqlensword"]);
        if all.iter().filter(|u| u.starts_with("note://")).count() == 2 || Instant::now() > deadline
        {
            break all;
        }
        tokio::time::sleep(Duration::from_millis(60)).await;
    };
    // Everything: both sessions and both notes.
    assert!(all.contains(&home) && all.contains(&work), "{all:?}");
    assert_eq!(all.iter().filter(|u| u.starts_with("note://")).count(), 2, "{all:?}");
    // As work: its own session and the note everyone sees; nothing of home's.
    let as_work = found(&["recall", "--json", "--as", "work", "zqlensword"]);
    assert!(as_work.contains(&work) && !as_work.contains(&home), "{as_work:?}");
    assert_eq!(as_work.iter().filter(|u| u.starts_with("note://")).count(), 1, "{as_work:?}");
    assert!(!as_work.iter().any(|u| u.starts_with("note://home/")), "{as_work:?}");
    // The history and the notes the same way.
    let recent = found(&["kb", "recent", "--json", "--as", "home", "-l", "100"]);
    assert!(recent.contains(&home) && !recent.contains(&work), "{recent:?}");
    let notes = found(&["kb", "notes", "--json", "--as", "work"]);
    assert_eq!(notes.len(), 1, "only the note everyone sees: {notes:?}");
    let notes = found(&["kb", "notes", "--json", "--as", "home"]);
    assert_eq!(notes.len(), 2, "{notes:?}");
    // A name no profile has is refused, with the ones there are.
    let said = w.out(&["recall", "--as", "nope", "zqlensword"]);
    assert!(said.contains("no profile is called \"nope\"") && said.contains("work"), "{said}");
    // Counted by whose they are, whatever the lens: the strip's numbers.
    let mut ask = search("zqlensword");
    if let Request::KbSearch { profile, by_profile, .. } = &mut ask {
        (*profile, *by_profile) = (Some("work".into()), true);
    }
    let Ok(ptyro_protocol::Reply::KbHits { hits, by_profile, .. }) = c.request(ask).await else {
        panic!("a search's hits");
    };
    assert!(
        hits.iter().all(|h| h.profile.as_deref() != Some("home")),
        "the lens narrows: {hits:?}"
    );
    let of = |p: Option<&str>| {
        by_profile.iter().find(|c| c.profile.as_deref() == p).map_or(0, |c| c.items)
    };
    assert!(of(Some("home")) >= 2 && of(Some("work")) >= 1 && of(None) >= 1, "{by_profile:?}");
    let seen = |p| ptyro_core::kb::search::KbProfileCount::seen_by(&by_profile, p);
    assert_eq!(seen(None), seen(Some("home")) + of(Some("work")), "{by_profile:?}");
    // An agent's own wall comes first: a lens it asks for narrows, never widens.
    let mut ask = search("zqlensword");
    if let Request::KbSearch { profile, by_profile, .. } = &mut ask {
        (*profile, *by_profile) = (Some("home".into()), true);
    }
    let said = w.asks(&c, "wa", "cli", &ask).await;
    assert!(said.starts_with("ok: ") && !said.contains("home.txt"), "{said}");
    assert!(!said.contains("\"profile\":\"home\""), "no count of home's either: {said}");
}
