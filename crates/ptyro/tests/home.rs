//! Home end to end (SPEC §26): `ptyro home` against a real daemon, a real repository and the
//! fake agent keeping a transcript.
//!
//! - A turn that finished unseen puts its project under "needs you", with what was said.
//! - Once the session is gone, the knowledge base still knows it ended on a question: the
//!   project is "left hanging", with the question, and unfolds into where it was left off.
//! - Put away, it stays away; `--restore` brings it back.
//! - Work nobody is running in the project's checkout is left hanging too.
//! - A project that isn't there is refused with the ones that are.
#![cfg(unix)]

use std::time::{Duration, Instant};

use ptyro_core::TermSize;
use ptyro_core::session::SpawnSpec;
use ptyro_protocol::{Reply, Request};
use serde_json::Value;

mod kbkit;
use kbkit::*;

/// `ptyro home --json`'s row for the project `name`, once `pred` holds of it.
async fn row(w: &World, name: &str, what: &str, pred: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + WAIT;
    loop {
        let v = w.json(&["home", "--json"]);
        let found =
            v["rows"].as_array().and_then(|r| r.iter().find(|r| r["name"] == name)).cloned();
        match found {
            Some(r) if pred(&r) => return r,
            r => assert!(Instant::now() < deadline, "{name} never was {what}: {r:#?}"),
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn nexts(row: &Value) -> Vec<&str> {
    row["things"].as_array().unwrap().iter().filter_map(|t| t["next"].as_str()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn home_ranks_a_project_by_what_is_live_and_then_by_what_is_remembered() {
    let w = World::new(&format!("[attention]\nmin_work = \"0s\"\n{}", agents("")));
    let repo = w.home().join("blog");
    std::fs::create_dir_all(&repo).unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "init",
        ],
    ] {
        let ok =
            std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap();
        assert!(ok.success(), "git {args:?}");
    }
    let added = w.out(&["project", "add", &repo.to_string_lossy()]);
    assert!(added.contains("blog"), "{added}");
    // Nothing yet: the project is there, and quiet.
    let quiet = row(&w, "blog", "listed", |_| true).await;
    assert_eq!((quiet["section"].as_str(), nexts(&quiet)), (Some("quiet"), vec!["nothing"]));

    let c = w.d.client().await.unwrap();
    let spec = SpawnSpec {
        agent: Some("claude".into()),
        cwd: repo.clone(),
        name: Some("post".into()),
        size: Some(TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { .. } => {}
        other => panic!("{other:?}"),
    }
    w.d.wait_for_text(&c, "post", "resumed=", WAIT).await.unwrap();
    w.turn(&c, "post", "work 1 Done. Publish as draft, or wait for the images?").await;

    // Its turn is over and nobody looked: review it, and the row says what it said.
    let r = row(&w, "blog", "to review", |r| r["section"] == "needs").await;
    assert_eq!(nexts(&r), ["review"]);
    let said = r["things"][0]["text"].as_str().unwrap();
    assert!(said.starts_with("finished: Done. Publish as draft"), "{said}");
    assert_eq!(r["things"][0]["session_name"], "post");
    let text = w.out(&["home"]);
    assert!(
        text.starts_with("1 needs you\n")
            && text.contains("\nNEEDS YOU\n")
            && text.contains("blog")
            && text.contains("[post]"),
        "{text}"
    );
    let classic = w.out(&["home", "--projects"]);
    assert!(
        classic.starts_with("1 needs you\n") && classic.contains("\nNEEDS YOU\n  blog  review"),
        "{classic}"
    );

    // `ptyro home <session>` opens the Mission Dossier + Activity X-Ray.
    let dossier = w.out(&["home", "post"]);
    assert!(
        dossier.contains("MISSION: post")
            && dossier.contains("project: blog")
            && dossier.contains("GOAL")
            && dossier.contains("ACTIVITY X-RAY"),
        "{dossier}"
    );
    let dossier_json = w.json(&["home", "post", "--activity", "commands", "--json"]);
    assert_eq!(dossier_json["mission"]["session_name"], "post");
    assert_eq!(dossier_json["mission"]["project_name"], "blog");
    assert!(dossier_json["activity"].is_object(), "{dossier_json:#}");
    let bad_filter = w.cli(&["home", "post", "--activity", "bogus"]);
    assert!(!bad_filter.status.success());
    assert!(String::from_utf8_lossy(&bad_filter.stderr).contains("unknown --activity filter"));

    // The session goes; what it ended on stays known.
    let gone = w.out(&["rm", "--stop", "-y", "post"]);
    assert!(gone.contains("post"), "{gone}");
    let r = row(&w, "blog", "left hanging", |r| r["section"] == "hanging").await;
    assert_eq!(nexts(&r), ["asked"]);
    assert_eq!(r["things"][0]["text"], "Publish as draft, or wait for the images?");
    assert!(r["things"][0]["item"].as_str().is_some_and(|a| a.starts_with("k:")), "{r:#}");
    assert!(
        r["week"].as_array().is_some_and(|w| w.len() == 7 && w[6].as_u64() >= Some(1)),
        "{r:#}"
    );

    // Unfolded (by the start of its name): where it was left off, and its trail.
    let text = w.out(&["home", "bl"]);
    assert!(text.contains("\nLEFT HANGING\n  blog  it asked   Publish as draft"), "{text}");
    assert!(text.contains("left off   you: work 1 Done."), "{text}");
    assert!(text.contains("claude: Done. Publish as draft, or wait for the images?"), "{text}");
    assert!(text.contains("session") && text.contains("[k:"), "{text}");

    // Put away, it stays away; brought back, it is there again.
    let put = w.out(&["home", "blog", "--put-away"]);
    assert!(put.contains("put away until it changes"), "{put}");
    let r = row(&w, "blog", "quiet again", |r| r["section"] == "quiet").await;
    assert_eq!(nexts(&r), ["nothing"]);
    let refused = w.cli(&["home", "blog", "--put-away"]);
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("only what was left hanging"));
    w.out(&["home", "--restore"]);
    row(&w, "blog", "hanging again", |r| r["section"] == "hanging").await;

    // Work in the checkout that nothing is running: left hanging too, under the question.
    std::fs::write(repo.join("draft.md"), "# a draft\n").unwrap();
    let r = row(&w, "blog", "with work to commit", |r| nexts(r).contains(&"commit")).await;
    assert_eq!(nexts(&r), ["asked", "commit"]);
    let commit = &r["things"][1];
    assert!(commit["text"].as_str().unwrap().starts_with("1 file not committed"), "{commit:#}");
    assert_eq!(commit["left"], "● 1");

    // A project that isn't there: refused, naming the ones that are.
    let no = w.cli(&["home", "nosuch"]);
    assert!(!no.status.success());
    let err = String::from_utf8_lossy(&no.stderr).into_owned();
    assert!(err.contains("no project \"nosuch\"") && err.contains("blog"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn home_mission_control_refresh_brief_populates_goal_steps_and_dossier() {
    let brief_json = r#"{"goal":"Ship OAuth PKCE","summary":"PKCE helper added; waiting on redirect callback tests","steps":[{"title":"Add PKCE verifier","status":"done"},{"title":"Wire redirect test","status":"in_progress"}],"next_steps":["Run integration suite"],"needs_from_you":null,"flags":[]}"#;
    let fake_brief_cmd = format!("printf '%s\\n' '{brief_json}'");
    let cfg =
        format!("[attention]\nmin_work = \"0s\"\n[home]\nbriefs = \"on_demand\"\n{}", agents(""));
    let w = World::with_env(&cfg, "/bin/sh", &[("PTYRO_TEST_BRIEF_CMD", &fake_brief_cmd)]);

    let repo = w.home().join("authapp");
    std::fs::create_dir_all(&repo).unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "init",
        ],
    ] {
        let ok =
            std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap();
        assert!(ok.success(), "git {args:?}");
    }
    w.out(&["project", "add", &repo.to_string_lossy()]);

    let c = w.d.client().await.unwrap();
    let spec = SpawnSpec {
        agent: Some("claude".into()),
        cwd: repo.clone(),
        name: Some("oauth".into()),
        size: Some(TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { .. } => {}
        other => panic!("{other:?}"),
    }
    w.d.wait_for_text(&c, "oauth", "resumed=", WAIT).await.unwrap();
    w.turn(&c, "oauth", "work 1 Added PKCE helper, ready to test redirect.").await;
    row(&w, "authapp", "to review", |r| r["section"] == "needs").await;

    // Trigger clean-room Living Mission Brief refresh via CLI `--refresh`.
    let dossier = w.out(&["home", "oauth", "--refresh"]);
    assert!(
        dossier.contains("Ship OAuth PKCE")
            && dossier.contains("PKCE helper added")
            && dossier.contains("Wire redirect test")
            && dossier.contains("Run integration suite"),
        "{dossier}"
    );
    let overview = w.out(&["home", "--missions"]);
    assert!(overview.contains("Ship OAuth PKCE") && overview.contains("authapp"), "{overview}");
}

#[tokio::test(flavor = "multi_thread")]
async fn home_overwatch_standup_ask_and_second_opinion_end_to_end() {
    // Dispatch clean-room response based on the prompt's framing so all 3 Wave 2 flows work in
    // one daemon without touching the network.
    let fake_cmd = concat!(
        "inp=$(cat); ",
        "case \"$inp\" in ",
        "*PTYRO-OPINION-BEGIN*) printf '%s\\n' '{\"verdict\":\"caution\",\"bullets\":[\"Handle empty redirect URI\"]}' ;; ",
        "*DEVELOPER\\ QUESTION*) printf '%s\\n' '{\"answer\":\"oauth is ready for review in authapp.\",\"cited_sessions\":[\"oauth\"]}' ;; ",
        "*) printf '%s\\n' '{\"headline\":\"1 session ready for review\",\"bullets\":[\"oauth finished PKCE work\"],\"triage_order\":[\"oauth\"]}' ;; ",
        "esac"
    );
    let cfg = format!("[attention]\nmin_work = \"0s\"\n[home]\nstandup = \"auto\"\n{}", agents(""));
    let w = World::with_env(&cfg, "/bin/sh", &[("PTYRO_TEST_BRIEF_CMD", fake_cmd)]);

    let repo = w.home().join("authapp");
    std::fs::create_dir_all(&repo).unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &[
            "-c",
            "user.name=T",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "init",
        ],
    ] {
        let ok =
            std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap();
        assert!(ok.success(), "git {args:?}");
    }
    std::fs::write(repo.join("oauth.rs"), "pub fn pkce() -> &'static str { \"ok\" }\n").unwrap();
    let ok = std::process::Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["add", "oauth.rs"])
        .status()
        .unwrap();
    assert!(ok.success());
    w.out(&["project", "add", &repo.to_string_lossy()]);

    let c = w.d.client().await.unwrap();
    let spec = SpawnSpec {
        agent: Some("claude".into()),
        cwd: repo.clone(),
        name: Some("oauth".into()),
        size: Some(TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    match c.request(Request::Spawn { spec }).await.expect("spawn") {
        Reply::Session { .. } => {}
        other => panic!("{other:?}"),
    }
    w.d.wait_for_text(&c, "oauth", "resumed=", WAIT).await.unwrap();
    w.turn(&c, "oauth", "work 1 Done with PKCE.").await;
    row(&w, "authapp", "to review", |r| r["section"] == "needs").await;

    // 1. `ptyro home --standup`
    let standup = w.out(&["home", "--standup"]);
    assert!(
        standup.contains("STANDUP")
            && standup.contains("1 session ready for review")
            && standup.contains("triage order: oauth"),
        "{standup}"
    );
    let standup_json = w.json(&["home", "--standup", "--json"]);
    assert_eq!(standup_json["headline"], "1 session ready for review");

    // 2. `ptyro ask "..."`
    let ask = w.out(&["ask", "what is oauth doing?"]);
    assert!(
        ask.contains("FLEET ANSWER")
            && ask.contains("oauth is ready for review")
            && ask.contains("cited: oauth"),
        "{ask}"
    );
    let ask_json = w.json(&["ask", "what is oauth doing?", "--json"]);
    assert_eq!(ask_json["cited_sessions"][0], "oauth");

    // 3. `ptyro home oauth --second-opinion --agent codex`
    let opinion = w.out(&["home", "oauth", "--second-opinion", "--agent", "codex"]);
    assert!(
        opinion.contains("SECOND OPINION")
            && opinion.contains("codex")
            && opinion.contains("caution")
            && opinion.contains("Handle empty redirect URI"),
        "{opinion}"
    );
    // Cached verdict now appears inside `ptyro home oauth` Dossier too!
    let dossier = w.out(&["home", "oauth"]);
    assert!(
        dossier.contains("SECOND OPINION") && dossier.contains("Handle empty redirect URI"),
        "{dossier}"
    );
}
