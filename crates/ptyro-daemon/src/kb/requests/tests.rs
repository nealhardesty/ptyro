use std::sync::Arc;

use ptyro_core::ErrorCode;
use ptyro_core::kb::chunk::Part;
use ptyro_core::kb::ingest::{Skip, Stamp};
use ptyro_core::kb::{ChunkKind, ItemKind, Writer};
use ptyro_core::model::{ProjectInfo, WorkspaceInfo};
use ptyro_protocol::{Reply, Request};
use ptyro_store::Registry;
use ptyro_store::kb::ItemFilter;

use super::super::search::tests::{prepared, set_config};
use super::super::{Facts, Prepared, Refused};
use crate::daemon::Daemon;
use crate::guard::Caller;

const DAY: u64 = 86_400_000;

fn registry(root: &std::path::Path) -> Registry {
    let workspace = WorkspaceInfo {
        id: "w1".into(),
        machine: None,
        name: "main".into(),
        profile: "work".into(),
        notify: "all".into(),
        projects: vec!["p1".into()],
        created_ms: 0,
    };
    Registry {
        projects: vec![ProjectInfo {
            id: "p1".into(),
            machine: None,
            slug: "feeder".into(),
            root: root.to_path_buf(),
            default_branch: None,
            remote_url: None,
            pin: None,
            created_ms: 0,
            last_used_ms: None,
            moved_to: None,
        }],
        workspaces: vec![workspace],
        ..Registry::default()
    }
}

/// A session of `claude` under `work` in project `p1`, said at `at_ms`.
pub(crate) fn session(uri: &str, said: &str, at_ms: u64) -> Prepared {
    let mut p = prepared(
        ItemKind::Session,
        uri,
        said,
        vec![
            Part::new(ChunkKind::Card, format!("task: {said}"), at_ms).anchor("card"),
            Part::new(ChunkKind::User, said, at_ms).anchor("u1"),
            Part::new(ChunkKind::Assistant, format!("done: {said}"), at_ms).anchor("a1"),
        ],
        Stamp {
            project: Some("p1".into()),
            workspace: Some("w1".into()),
            agent: Some("claude".into()),
            session: Some(format!("ptyro-{uri}")),
            ..Stamp::new(Writer::Agent, Some("work".into()))
        },
    );
    p.source.append = true;
    (p.source.started_ms, p.source.ended_ms) = (Some(at_ms), Some(at_ms));
    p.facts = Facts { session: true, ..Facts::default() };
    p
}

/// A document of nobody's.
fn doc(uri: &str) -> Prepared {
    prepared(
        ItemKind::File,
        uri,
        "a document",
        vec![Part::new(ChunkKind::Text, "a switch test document", 1)],
        Stamp::new(Writer::File, None),
    )
}

pub(crate) fn daemon(t: &tempfile::TempDir, config: &str) -> Arc<Daemon> {
    let d = crate::daemon::test_daemon(t.path(), registry(t.path()));
    set_config(&d, config);
    d
}

pub(crate) async fn ask(d: &Arc<Daemon>, req: Request) -> Result<Reply, ptyro_core::Error> {
    d.handle_kb(req, Caller::default()).await
}

/// The history, all of it.
fn recent_all() -> Request {
    Request::KbRecent {
        kinds: Vec::new(),
        project: None,
        session: None,
        worktree: None,
        since_ms: None,
        before_ms: None,
        limit: None,
        machine: None,
        writer: None,
        profile: None,
    }
}

pub(crate) fn search(query: &str) -> Request {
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

async fn uris(d: &Arc<Daemon>, query: &str) -> Vec<String> {
    match ask(d, search(query)).await.unwrap() {
        Reply::KbHits { hits, .. } => hits.into_iter().map(|h| h.uri).collect(),
        r => panic!("{r:?}"),
    }
}

#[tokio::test]
async fn the_requests_search_read_and_list_with_names_and_addresses() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    d.kb_ingest(session("session://claude/c1", "the hopper jams every morning", now))
        .await
        .unwrap();
    d.kb_ingest(session("session://claude/c2", "the hopper motor hums", now - DAY)).await.unwrap();

    let Reply::KbHits { hits, words_only, .. } = ask(&d, search("hopper jams")).await.unwrap()
    else {
        panic!()
    };
    assert!(words_only.is_some_and(|w| w.contains("meaning search is off")));
    let h = &hits[0];
    assert_eq!(h.uri, "session://claude/c1");
    // The ids, and what they are called here.
    assert_eq!((h.project.as_deref(), h.workspace.as_deref()), (Some("p1"), Some("w1")));
    assert_eq!(
        (h.project_name.as_deref(), h.workspace_name.as_deref()),
        (Some("feeder"), Some("main"))
    );
    assert!(h.addr.starts_with("k:") && h.addr.contains('/'), "{}", h.addr);

    // `here`: a project by its id, its name or a path in it; a place that is none is nothing.
    for here in ["p1", "feeder", &t.path().display().to_string(), "/nowhere/at/all"] {
        let mut req = search("hopper");
        if let Request::KbSearch { here: h, .. } = &mut req {
            *h = Some(here.to_owned());
        }
        assert!(
            matches!(ask(&d, req).await.unwrap(), Reply::KbHits { hits, .. } if hits.len() == 2)
        );
    }

    // A piece with two neighbours each side unless told; an item, all of it.
    let read = |addr: &str, before, after| Request::KbRead {
        addr: addr.into(),
        before,
        after,
        profile: None,
    };
    let Reply::KbDoc { item, chunks, at, stale } =
        ask(&d, read(&h.addr, None, None)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!((at, stale, chunks.len()), (Some(h.idx), false, 3));
    assert_eq!(
        (item.item.uri.as_str(), item.project_name.as_deref()),
        ("session://claude/c1", Some("feeder"))
    );
    assert!(h.addr.starts_with(&format!("{}/", item.addr)), "{} of {}", h.addr, item.addr);
    let Reply::KbDoc { chunks, at, .. } = ask(&d, read(&item.addr, None, None)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!((at, chunks.len()), (None, 3));
    let Reply::KbDoc { chunks, .. } =
        ask(&d, read(&format!("{}/1", item.addr), Some(0), Some(0))).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(
        chunks.iter().map(|c| c.text.as_str()).collect::<Vec<_>>(),
        ["the hopper jams every morning"]
    );
    // A removed chat's address (`c:7f3k/01JB`) isn't one: it says what one is.
    let e = ask(&d, read("c:7f3k/01JB", None, None)).await.unwrap_err();
    assert!(e.message.contains("`k:7f3k/12`"), "{}", e.message);

    // The history, newest first, paged.
    let recent = |before_ms, limit| Request::KbRecent {
        kinds: vec![ItemKind::Session],
        project: Some("feeder".into()),
        session: None,
        worktree: None,
        since_ms: None,
        before_ms,
        limit,
        machine: None,
        writer: None,
        profile: None,
    };
    let Reply::KbItems { items } = ask(&d, recent(None, Some(1))).await.unwrap() else { panic!() };
    assert_eq!(items.len(), 1);
    assert_eq!(
        (items[0].item.uri.as_str(), items[0].addr.as_str()),
        ("session://claude/c1", item.addr.as_str())
    );
    let Reply::KbItems { items } = ask(&d, recent(items[0].item.ended_ms, None)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(
        items.iter().map(|i| i.item.uri.as_str()).collect::<Vec<_>>(),
        ["session://claude/c2"]
    );
}

/// 1.56: the history of one ptyro session, of one worktree, and since a time; and every
/// change (a write, a forgetting) is said to whoever watches, with the kinds it touched.
#[tokio::test]
async fn the_history_of_a_session_or_a_worktree_and_the_news_of_a_change() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let mut events = d.events.subscribe();
    let now = ptyro_core::now_ms();
    let mut one = session("session://claude/c1", "the hopper jams", now);
    one.stamp.worktree = Some("wt1".into());
    d.kb_ingest(one).await.unwrap();
    d.kb_ingest(session("session://claude/c2", "the motor hums", now - 3 * DAY)).await.unwrap();
    for _ in 0..2 {
        assert_eq!(
            events.try_recv().ok(),
            Some(ptyro_protocol::DomainEvent::KbUpdated { kinds: vec![ItemKind::Session] })
        );
    }
    // The same text again changes nothing, and says nothing.
    d.kb_ingest(session("session://claude/c2", "the motor hums", now - 3 * DAY)).await.unwrap();
    assert!(events.try_recv().is_err());

    let uris = |r: Reply| match r {
        Reply::KbItems { items } => items.into_iter().map(|i| i.item.uri).collect::<Vec<_>>(),
        r => panic!("{r:?}"),
    };
    let of = |session: Option<&str>, worktree: Option<&str>, since_ms| Request::KbRecent {
        kinds: Vec::new(),
        project: None,
        session: session.map(str::to_owned),
        worktree: worktree.map(str::to_owned),
        since_ms,
        before_ms: None,
        limit: None,
        machine: None,
        writer: None,
        profile: None,
    };
    let c2 = "ptyro-session://claude/c2";
    assert_eq!(uris(ask(&d, of(Some(c2), None, None)).await.unwrap()), ["session://claude/c2"]);
    assert_eq!(uris(ask(&d, of(None, Some("wt1"), None)).await.unwrap()), ["session://claude/c1"]);
    assert_eq!(
        uris(ask(&d, of(None, None, Some(now - DAY))).await.unwrap()),
        ["session://claude/c1"]
    );
    assert!(uris(ask(&d, of(Some("nobody"), None, None)).await.unwrap()).is_empty());

    // A search within one (1.63, review D3): the store filters, so what is found is that
    // session's or worktree's whatever else holds the words, however much else there is.
    let within = |query: &str, session: Option<&str>, worktree: Option<&str>| {
        let mut req = search(query);
        if let Request::KbSearch { session: s, worktree: w, machines, .. } = &mut req {
            (*s, *w) = (session.map(str::to_owned), worktree.map(str::to_owned));
            *machines = true;
        }
        req
    };
    let found = |r: Reply| match r {
        Reply::KbHits { hits, .. } => hits.into_iter().map(|h| h.uri).collect::<Vec<_>>(),
        r => panic!("{r:?}"),
    };
    assert_eq!(found(ask(&d, search("the")).await.unwrap()).len(), 2);
    assert_eq!(
        found(ask(&d, within("the", Some(c2), None)).await.unwrap()),
        ["session://claude/c2"]
    );
    assert_eq!(
        found(ask(&d, within("the", None, Some("wt1"))).await.unwrap()),
        ["session://claude/c1"]
    );
    assert!(found(ask(&d, within("hopper", Some(c2), None)).await.unwrap()).is_empty());
    assert!(found(ask(&d, within("the", Some("nobody"), None)).await.unwrap()).is_empty());

    // Forgetting is news too.
    let forget = Request::KbForget {
        addrs: Vec::new(),
        query: Some("hopper".into()),
        confirmed: true,
        session: None,
    };
    ask(&d, forget).await.unwrap();
    assert_eq!(
        events.try_recv().ok(),
        Some(ptyro_protocol::DomainEvent::KbUpdated { kinds: vec![ItemKind::Session] })
    );
}

#[tokio::test]
async fn forgetting_asks_first_then_deletes_for_good() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    for (uri, said) in [
        ("session://claude/c1", "the zebra crossing plan"),
        ("session://claude/c2", "the zebra stripes paint"),
        ("session://claude/c3", "an unrelated giraffe"),
    ] {
        d.kb_ingest(session(uri, said, now)).await.unwrap();
    }
    let forget = |addrs: &[&str], query: Option<&str>, confirmed| Request::KbForget {
        session: None,
        addrs: addrs.iter().map(|a| (*a).to_owned()).collect(),
        query: query.map(str::to_owned),
        confirmed,
    };
    // Nothing named.
    assert_eq!(ask(&d, forget(&[], None, true)).await.unwrap_err().code, ErrorCode::Invalid);
    assert_eq!(
        ask(&d, forget(&["k:zzzz"], None, true)).await.unwrap_err().code,
        ErrorCode::NotFound
    );
    let e = ask(&d, forget(&["c:7f3k"], None, true)).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::NotFound, "{}", e.message);
    let e = ask(&d, forget(&[], Some("walrus"), true)).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::NotFound);
    // Filters alone (or `*`) list the newest of everything: never what to forget.
    for q in ["*", "kind:session", "since:7d"] {
        let e = ask(&d, forget(&[], Some(q), true)).await.unwrap_err();
        assert!(e.code == ErrorCode::Invalid && e.message.contains("words"), "{q}: {e:?}");
    }

    // Not agreed to: the question says what would go, and nothing does.
    let e = ask(&d, forget(&[], Some("zebra"), false)).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::NeedsConfirmation);
    assert!(e.message.starts_with("Forget 2 items: "), "{}", e.message);
    assert!(
        e.message.contains("“the zebra crossing plan”") && e.message.contains("for good"),
        "{}",
        e.message
    );
    assert_eq!(uris(&d, "zebra").await.len(), 2);

    // Agreed to: both are gone from every answer, their URIs are never kept again, and the
    // third is as it was.
    let Reply::KbForgotten { items, chunks } =
        ask(&d, forget(&[], Some("zebra"), true)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!((items, chunks), (2, 6));
    assert!(uris(&d, "zebra").await.is_empty());
    assert!(matches!(
        d.kb_ingest(session("session://claude/c1", "the zebra is back", now)).await,
        Err(Refused::Skip(Skip::Forgotten))
    ));
    assert!(uris(&d, "zebra").await.is_empty());
    // One by its address.
    let Reply::KbItems { items } = ask(&d, recent_all()).await.unwrap() else { panic!() };
    assert_eq!(items.len(), 1);
    let e = ask(&d, forget(&[&items[0].addr], None, false)).await.unwrap_err();
    assert!(
        e.message.starts_with("Forget 1 item: session “an unrelated giraffe”?"),
        "{}",
        e.message
    );
    assert!(matches!(
        ask(&d, forget(&[&items[0].addr, &items[0].item.id], None, true)).await.unwrap(),
        Reply::KbForgotten { items: 1, chunks: 3 }
    ));
    let Reply::KbStatus { status } = ask(&d, Request::KbStatus).await.unwrap() else { panic!() };
    assert_eq!((status.forgotten, status.kinds.len()), (3, 0));
}

#[tokio::test]
async fn each_switch_keeps_a_session_out_and_the_status_says_why() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    let kept = |d: &Arc<Daemon>, uri: &str, facts: Facts| {
        let d = Arc::clone(d);
        let mut p =
            if uri.starts_with("file:") { doc(uri) } else { session(uri, "a switch test", now) };
        p.facts = facts;
        async move { d.kb_ingest(p).await.map(|_| ()) }
    };
    let session_facts = || Facts { session: true, ..Facts::default() };
    kept(&d, "session://claude/on", session_facts()).await.unwrap();

    // `kb.sessions = false`: no session is kept; a document still is.
    set_config(&d, "[kb]\nsessions = false\n");
    assert!(matches!(
        kept(&d, "session://claude/s-off", session_facts()).await,
        Err(Refused::Skip(Skip::SessionsOff))
    ));
    kept(&d, "file:///doc.md", Facts::default()).await.unwrap();

    // `[agents.claude] kb = false`: that agent's, by its name (`claude@work` is claude).
    set_config(&d, "[agents.claude]\nkb = false\n");
    assert!(d.kb_agent_off(Some("claude")) && d.kb_agent_off(Some("claude@work")));
    assert!(!d.kb_agent_off(Some("codex")) && !d.kb_agent_off(None));
    let facts = Facts { agent_off: d.kb_agent_off(Some("claude")), ..session_facts() };
    assert!(matches!(
        kept(&d, "session://claude/a-off", facts).await,
        Err(Refused::Skip(Skip::AgentOff))
    ));

    // The project's own switch, in its `.ptyro.toml`; a repository can't switch it on.
    set_config(&d, "");
    assert!(!d.kb_project_off(Some("p1"), None) && !d.kb_project_off(None, None));
    std::fs::write(t.path().join(".ptyro.toml"), "[knowledge]\nenabled = false\n").unwrap();
    assert!(d.kb_project_off(Some("p1"), None) && !d.kb_project_off(Some("p9"), None));
    let facts = Facts { project_off: true, ..session_facts() };
    assert!(matches!(
        kept(&d, "session://claude/p-off", facts).await,
        Err(Refused::Skip(Skip::ProjectOff))
    ));
    std::fs::write(t.path().join(".ptyro.toml"), "[knowledge]\nenabled = true\n").unwrap();
    assert!(!d.kb_project_off(Some("p1"), None));
    let e = ptyro_core::project::ProjectConfig::load(t.path(), t.path());
    assert!(e.is_ok());
    std::fs::write(t.path().join(".ptyro.toml"), "[kb]\nenabled = true\n").unwrap();
    let e = ptyro_core::project::ProjectConfig::load(t.path(), t.path()).unwrap_err();
    assert!(e.contains("[knowledge] enabled = false"), "{e}");

    // `kb.max_file`: the gate's limit is the setting's.
    set_config(&d, "[kb]\nmax_file = '1KiB'\n");
    let facts = Facts { bytes: Some(1025), ..Facts::default() };
    assert!(matches!(
        kept(&d, "file:///big.md", facts).await,
        Err(Refused::Skip(Skip::TooBig { bytes: 1025, max: 1024 }))
    ));
    let facts = Facts { bytes: Some(1024), ..Facts::default() };
    kept(&d, "file:///fits.md", facts).await.unwrap();

    // Only what was let through is there.
    let db = d.kb_db().unwrap();
    let mut have: Vec<String> =
        db.list(ItemFilter::default()).await.unwrap().into_iter().map(|i| i.uri).collect();
    have.sort();
    assert_eq!(have, ["file:///doc.md", "file:///fits.md", "session://claude/on"]);

    // The status: on, what it holds; off, that it is, and nothing is opened or searched.
    set_config(&d, "[kb]\nretain_days = 30\n");
    let Reply::KbStatus { status } = ask(&d, Request::KbStatus).await.unwrap() else { panic!() };
    assert!(status.enabled && status.sessions && status.error.is_none());
    assert_eq!((status.retain_days, status.queued, status.forgotten), (30, 0, 0));
    assert!(status.path.ends_with("kb.db") && status.bytes > 0);
    assert_eq!(
        status.kinds.iter().map(|k| (k.kind, k.items, k.chunks)).collect::<Vec<_>>(),
        [(ItemKind::File, 2, 2), (ItemKind::Session, 1, 3)]
    );
    assert!(status.meaning.is_some_and(|m| m.contains("off")));
    set_config(&d, "[kb]\nenabled = false\n");
    let Reply::KbStatus { status } = ask(&d, Request::KbStatus).await.unwrap() else { panic!() };
    assert!(!status.enabled && status.kinds.is_empty() && status.bytes > 0);
    let e = ask(&d, search("switch")).await.unwrap_err();
    assert_eq!(e.code, ErrorCode::Unsupported);
    assert!(e.message.contains("the knowledge base is off"), "{}", e.message);
}

#[tokio::test]
async fn retention_deletes_old_sessions_and_nothing_else() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    d.kb_ingest(session("session://claude/old", "an old quokka session", now - 40 * DAY))
        .await
        .unwrap();
    d.kb_ingest(session("session://claude/new", "a new quokka session", now - DAY)).await.unwrap();
    // A document of the same age: current by being read again, never aged out.
    let mut doc = prepared(
        ItemKind::File,
        "file:///old.md",
        "old.md",
        vec![Part::new(ChunkKind::Text, "an old quokka document", now - 400 * DAY)],
        Stamp::new(Writer::File, None),
    );
    (doc.source.started_ms, doc.source.ended_ms) = (Some(now - 400 * DAY), Some(now - 400 * DAY));
    d.kb_ingest(doc).await.unwrap();

    // 0: for good.
    assert_eq!((d.kb_retain_cut(), d.kb_retention_pass().await), (None, 0));
    assert_eq!(uris(&d, "quokka").await.len(), 3);
    // Off: nothing is touched while it is.
    set_config(&d, "[kb]\nenabled = false\nretain_days = 30\n");
    assert_eq!(d.kb_retention_pass().await, 0);
    set_config(&d, "[kb]\nretain_days = 30\n");
    assert_eq!(d.kb_retention_pass().await, 1);
    let mut left = uris(&d, "quokka").await;
    left.sort();
    assert_eq!(left, ["file:///old.md", "session://claude/new"]);
    assert_eq!(d.kb_retention_pass().await, 0);
    // No tombstone: a session that is carried on is kept again.
    d.kb_ingest(session("session://claude/old", "an old quokka session", now)).await.unwrap();
    assert_eq!(uris(&d, "quokka").await.len(), 3);
}

/// KB6.1, the Library's lens: `profile` on a search and on the history shows only that
/// profile's and what is no profile's; a search asked `by_profile` counts its hits by whose they
/// are, whatever the lens; the status counts by profile, with what is of the last day.
#[tokio::test]
async fn a_lens_shows_that_profiles_and_no_ones_and_counts_by_profile() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    d.kb_ingest(session("session://claude/w1", "the hopper jams at work", now)).await.unwrap();
    let mut home = session("session://claude/h1", "the hopper jams at home", now - 3 * DAY);
    home.stamp.profile = Some("home".into());
    d.kb_ingest(home).await.unwrap();
    // A document of nobody's: every profile sees it.
    let manual = prepared(
        ItemKind::File,
        "file:///r/hopper.md",
        "the hopper manual",
        vec![Part::new(ChunkKind::Text, "how to clear the hopper when it jams", 1)],
        Stamp::new(Writer::File, None),
    );
    d.kb_ingest(manual).await.unwrap();

    let as_ = |profile: Option<&str>, mut req: Request| {
        match &mut req {
            Request::KbSearch { profile: p, by_profile, .. } => {
                (*p, *by_profile) = (profile.map(str::to_owned), true);
            }
            Request::KbRecent { profile: p, .. } => *p = profile.map(str::to_owned),
            _ => unreachable!(),
        }
        req
    };
    let seen = |r: Reply| match r {
        Reply::KbHits { hits, .. } => {
            let mut u: Vec<String> = hits.into_iter().map(|h| h.uri).collect();
            u.sort();
            u
        }
        Reply::KbItems { items } => {
            let mut u: Vec<String> = items.into_iter().map(|i| i.item.uri).collect();
            u.sort();
            u
        }
        r => panic!("{r:?}"),
    };
    let ask_ = |req| ask(&d, req);
    // Searched as work: work's and nobody's; as home: home's and nobody's; everything: all.
    let work = seen(ask_(as_(Some("work"), search("hopper"))).await.unwrap());
    assert_eq!(work, ["file:///r/hopper.md", "session://claude/w1"]);
    let home = seen(ask_(as_(Some("home"), search("hopper"))).await.unwrap());
    assert_eq!(home, ["file:///r/hopper.md", "session://claude/h1"]);
    assert_eq!(seen(ask_(as_(None, search("hopper"))).await.unwrap()).len(), 3);
    // The history the same way.
    let work = seen(ask_(as_(Some("work"), recent_all())).await.unwrap());
    assert_eq!(work, ["file:///r/hopper.md", "session://claude/w1"]);
    assert_eq!(seen(ask_(as_(None, recent_all())).await.unwrap()).len(), 3);

    // The counts are of every hit, whatever the lens: they are what each tab would show.
    let Reply::KbHits { by_profile, .. } = ask_(as_(Some("work"), search("hopper"))).await.unwrap()
    else {
        panic!()
    };
    let of =
        |p: Option<&str>| by_profile.iter().find(|c| c.profile.as_deref() == p).map(|c| c.items);
    assert_eq!((of(None), of(Some("home")), of(Some("work"))), (Some(1), Some(1), Some(1)));
    // Unasked, none (the CLI and the agents' tool don't pay for them).
    let Reply::KbHits { by_profile, .. } = ask_(search("hopper")).await.unwrap() else { panic!() };
    assert!(by_profile.is_empty());

    // The status: items by profile, and what of them is of the last 24 hours.
    let Reply::KbStatus { status } = ask_(Request::KbStatus).await.unwrap() else { panic!() };
    let of = |p: Option<&str>| status.profiles.iter().find(|c| c.profile.as_deref() == p).cloned();
    let work = of(Some("work")).unwrap();
    assert_eq!((work.items, work.today), (1, 1));
    let home = of(Some("home")).unwrap();
    assert_eq!((home.items, home.today), (1, 0), "three days old");
    assert_eq!(of(None).unwrap().items, 1);
}

/// KB6.1: a profile a request names never widens an agent's own wall. Whatever `KbSearch`,
/// `KbRead`, `KbRecent`, `KbNotes` or `KbRoots` says, an agent of `work` is answered as
/// `work`; with no wall of its own (you), the request's lens is the wall.
#[test]
fn a_lens_never_widens_an_agents_own_wall() {
    let work = super::super::search::KbScope::of("profile", "work", None);
    let home = Some("home".to_owned());
    let mut asks = vec![
        Request::KbRead { addr: "k:ab12".into(), before: None, after: None, profile: home.clone() },
        Request::KbNotes { project: None, writer: None, profile: home.clone() },
        Request::KbRoots { machine: None, profile: home.clone() },
    ];
    let mut s = search("hopper");
    if let Request::KbSearch { profile, .. } = &mut s {
        *profile = home.clone();
    }
    asks.push(s);
    let mut r = recent_all();
    if let Request::KbRecent { profile, .. } = &mut r {
        *profile = home.clone();
    }
    asks.push(r);
    for req in &asks {
        let asked = super::asked_wall(req);
        assert_eq!(asked.as_ref().and_then(|a| a.profile.as_deref()), Some("home"), "{req:?}");
        assert_eq!(super::wall(Some(&work), asked.as_ref()), Some(&work), "{req:?}");
        assert_eq!(super::wall(None, asked.as_ref()), asked.as_ref(), "{req:?}");
    }
}

/// KB6.1: each tab's number is what that lens's list would show. The count looks deeper
/// than a list, so a lens whose hits rank below the others' is still counted whole; with no
/// lens one search is both the list and the count.
#[tokio::test]
async fn the_counts_look_deeper_than_a_list_and_no_lens_searches_once() {
    let t = tempfile::tempdir().unwrap();
    let d = daemon(&t, "");
    let now = ptyro_core::now_ms();
    // 120 of work's and 5 of home's, every one about the hopper: more than a request may
    // list (`MAX_LIMIT`, 100).
    for i in 0..120 {
        let s = session(&format!("session://claude/w{i}"), "the hopper jams at work", now);
        d.kb_ingest(s).await.unwrap();
    }
    for i in 0..5 {
        let mut s = session(&format!("session://claude/h{i}"), "the hopper jams at home", now);
        s.stamp.profile = Some("home".into());
        d.kb_ingest(s).await.unwrap();
    }
    let counted = |profile: Option<&str>, limit: u32| {
        let mut req = search("hopper");
        if let Request::KbSearch { profile: p, by_profile, limit: l, .. } = &mut req {
            (*p, *by_profile, *l) = (profile.map(str::to_owned), true, Some(limit));
        }
        req
    };
    let Reply::KbHits { hits, by_profile, .. } = ask(&d, counted(None, 10)).await.unwrap() else {
        panic!()
    };
    // The list is as long as asked; the counts are of every hit, past the list.
    assert_eq!(hits.len(), 10);
    let of =
        |p: Option<&str>| by_profile.iter().find(|c| c.profile.as_deref() == p).map(|c| c.items);
    assert_eq!((of(Some("work")), of(Some("home"))), (Some(120), Some(5)));
    // Under a lens the same: the counts are everyone's, the list the lens's.
    let Reply::KbHits { hits, by_profile: lensed, .. } =
        ask(&d, counted(Some("home"), 10)).await.unwrap()
    else {
        panic!()
    };
    assert_eq!(hits.len(), 5);
    assert_eq!(lensed, by_profile);
}
