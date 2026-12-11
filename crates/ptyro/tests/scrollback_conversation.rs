//! An agent's conversation as its scrollback (SPEC §5.4a), end to end: `ReadScrollback { view }`
//! on a daemon whose fake Claude keeps a transcript as the real one does and draws on the
//! alternate screen (`PTYRO_FAKE_ALT=1`), as Claude Code's full-screen renderer does.
//!
//! `auto` gives the conversation for such an agent, and the terminal's lines for a shell or an
//! agent on the primary screen; `terminal` is always the terminal's; `conversation` is the
//! conversation or an error that says why. A private session's conversation is shown (nothing
//! is stored); a file that grew is read on; a file that is gone gives what the knowledge base
//! kept; a paired device gets the text redacted, a local client doesn't; `ptyro read
//! --scrollback --source` says which it got.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use ptyro_client::Client;
use ptyro_core::Error;
use ptyro_core::kb::ChunkKind;
use ptyro_core::screen::{ScrollbackDoc, ScrollbackSource, ScrollbackView};
use ptyro_core::session::SpawnSpec;
use ptyro_protocol::{Reply, Request};

mod kbkit;
use kbkit::*;

/// What the renderer draws a prompt as (on a row marked `prompt`).
const PROMPT: &str = "❯ ";
/// The knowledge base's stand-in's first words.
const STORED: &str = "From the knowledge base";

/// Every agent fake, keeping a transcript, on the alternate screen.
fn alt_agents(more: &str) -> String {
    agents(", PTYRO_FAKE_ALT = \"1\"") + more
}

async fn scrollback(
    c: &Client,
    addr: &str,
    view: ScrollbackView,
    lines: Option<u32>,
) -> Result<ScrollbackDoc, Error> {
    match c.request(Request::ReadScrollback { addr: addr.into(), lines, view }).await? {
        Reply::Scrollback { doc } => Ok(doc),
        other => panic!("{other:?}"),
    }
}

/// The rows above the screen, as text, each with whether it starts a prompt.
fn history(doc: &ScrollbackDoc) -> Vec<(String, bool)> {
    let cells = ptyro_core::cache::doc_rows(doc);
    doc.rows
        .iter()
        .zip(cells)
        .take(doc.history as usize)
        .map(|(r, cells)| {
            let text: String = cells.iter().map(|c| c.text.as_str()).collect();
            (text.trim_end().to_owned(), r.prompt)
        })
        .collect()
}

fn all_text(doc: &ScrollbackDoc) -> String {
    ptyro_core::cache::plain_text(&ptyro_core::cache::doc_rows(doc))
}

/// Whether a prompt row above the screen says `prompt`.
fn has_prompt(doc: &ScrollbackDoc, prompt: &str) -> bool {
    history(doc).iter().any(|(t, p)| *p && t.contains(&format!("{PROMPT}{prompt}")))
}

/// The transcript of `conversation` under the home's `.claude` (where the fake keeps it).
fn transcript(home: &Path, conversation: &str) -> PathBuf {
    fn find(dir: &Path, name: &str) -> Option<PathBuf> {
        for e in std::fs::read_dir(dir).ok()?.flatten() {
            let p = e.path();
            if p.is_dir() {
                if let Some(f) = find(&p, name) {
                    return Some(f);
                }
            } else if p.file_name().is_some_and(|n| n == name) {
                return Some(p);
            }
        }
        None
    }
    find(&home.join(".claude"), &format!("{conversation}.jsonl"))
        .unwrap_or_else(|| panic!("no transcript of {conversation} under {home:?}"))
}

#[tokio::test(flavor = "multi_thread")]
async fn auto_is_the_conversation_for_a_full_screen_agent_and_the_terminal_otherwise() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kc", "claude").await;
    w.turn(&c, "kc", "zq first prompt").await;
    w.turn(&c, "kc", "sh echo zqtool").await;
    assert!(w.info(&c, "kc").await.status.is_some());

    // Auto: the conversation, the prompt above the screen on a prompt row, the tool with its
    // name and input.
    let doc = scrollback(&c, "kc", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Conversation);
    assert!(has_prompt(&doc, "zq first prompt"), "{:#?}", history(&doc));
    assert!(
        history(&doc).iter().any(|(t, _)| t.contains("● Bash(echo zqtool)")),
        "{:#?}",
        history(&doc)
    );
    // The deep request (copy mode's `gg` at the top) too.
    let deep = scrollback(&c, "kc", ScrollbackView::Auto, Some(1_000_000)).await.unwrap();
    assert_eq!(deep.source, ScrollbackSource::Conversation);
    assert!(has_prompt(&deep, "zq first prompt"));

    // Terminal: the terminal's own lines, as ever.
    let doc = scrollback(&c, "kc", ScrollbackView::Terminal, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Terminal);
    assert!(!has_prompt(&doc, "zq first prompt"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shell_has_the_terminal_and_asking_it_for_a_conversation_says_why() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    let o = w.cli(&["new", "-d", "-n", "sh1"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let doc = scrollback(&c, "sh1", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Terminal);
    let e = scrollback(&c, "sh1", ScrollbackView::Conversation, None).await.unwrap_err();
    assert!(e.message.contains("sh1 is a shell, not an agent"), "{}", e.message);

    // The CLI says the same, and fails.
    let o = w.cli(&["read", "sh1", "--scrollback", "--source", "conversation"]);
    assert!(!o.status.success());
    let err = String::from_utf8_lossy(&o.stderr);
    assert!(err.contains("sh1 is a shell, not an agent"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_agent_on_the_primary_screen_keeps_the_terminal_unless_asked() {
    let w = World::new(&agents(""));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kp", "claude").await;
    w.turn(&c, "kp", "zq primary prompt").await;
    let doc = scrollback(&c, "kp", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Terminal, "it keeps its own history");
    // Asked for, the conversation is there all the same.
    let doc = scrollback(&c, "kp", ScrollbackView::Conversation, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Conversation);
    assert!(has_prompt(&doc, "zq primary prompt"), "{:#?}", history(&doc));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_setting_terminal_keeps_auto_on_the_terminal() {
    let w = World::new(&alt_agents("[ui]\nagent_scrollback = \"terminal\"\n"));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kt", "claude").await;
    w.turn(&c, "kt", "zq setting prompt").await;
    let doc = scrollback(&c, "kt", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Terminal);
    let doc = scrollback(&c, "kt", ScrollbackView::Conversation, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Conversation, "asking for it still gives it");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_private_session_still_shows_its_conversation() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    let spec = SpawnSpec {
        agent: Some("claude".into()),
        private: Some(true),
        cwd: w.home(),
        name: Some("sp".into()),
        size: Some(ptyro_core::TermSize::new(100, 20)),
        ..SpawnSpec::default()
    };
    c.request(Request::Spawn { spec }).await.unwrap();
    w.d.wait_for_text(&c, "sp", "resumed=", WAIT).await.unwrap();
    assert!(w.info(&c, "sp").await.private);
    w.turn(&c, "sp", "zq private prompt").await;
    let doc = scrollback(&c, "sp", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Conversation);
    assert!(has_prompt(&doc, "zq private prompt"), "{:#?}", history(&doc));
    assert!(!w.bytes_hold("zq private prompt"), "showing it stored nothing");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_file_that_grew_is_read_on() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kg", "claude").await;
    w.turn(&c, "kg", "zq turn one").await;
    let doc = scrollback(&c, "kg", ScrollbackView::Auto, None).await.unwrap();
    assert!(has_prompt(&doc, "zq turn one"), "{:#?}", history(&doc));
    assert!(!has_prompt(&doc, "zq turn two"));
    w.turn(&c, "kg", "zq turn two").await;
    let doc = scrollback(&c, "kg", ScrollbackView::Auto, None).await.unwrap();
    assert!(has_prompt(&doc, "zq turn one"), "what was read before stays");
    assert!(has_prompt(&doc, "zq turn two"), "{:#?}", history(&doc));
    // Each prompt once: the reader went on from where it stopped, it didn't read it twice.
    let ones = history(&doc).iter().filter(|(t, p)| *p && t.contains("zq turn one")).count();
    assert_eq!(ones, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_transcript_that_is_gone_gives_what_the_knowledge_base_kept() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    let s = w.agent(&c, "kd", "claude").await;
    let conv = s.conversation.clone().unwrap();
    w.turn(&c, "kd", "zq kept prompt").await;
    let uri = format!("session://claude/{conv}");
    // (The reply too: the fake writes it a moment after the prompt, and a line written after
    // the file is removed would make a new file.)
    w.kept(&uri, "the turn", |k| {
        k.has(ChunkKind::User, "zq kept prompt") && k.has(ChunkKind::Assistant, "read it")
    })
    .await;
    // Read once from the file (the session keeps a reader), then the file goes.
    let doc = scrollback(&c, "kd", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Conversation);
    std::fs::remove_file(transcript(&w.home(), &conv)).unwrap();

    let doc = scrollback(&c, "kd", ScrollbackView::Conversation, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Stored);
    let text = all_text(&doc);
    assert!(text.contains(STORED), "{text}");
    assert!(has_prompt(&doc, "zq kept prompt"), "{:#?}", history(&doc));
    let auto = scrollback(&c, "kd", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(auto.source, ScrollbackSource::Stored);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_transcript_that_is_gone_with_the_knowledge_base_off_says_why() {
    let w = World::new(&alt_agents("[kb]\nenabled = false\n"));
    let c = w.d.client().await.unwrap();
    let s = w.agent(&c, "ko", "claude").await;
    let conv = s.conversation.clone().unwrap();
    w.turn(&c, "ko", "zq unkept prompt").await;
    std::fs::remove_file(transcript(&w.home(), &conv)).unwrap();
    let e = scrollback(&c, "ko", ScrollbackView::Conversation, None).await.unwrap_err();
    assert!(e.message.contains("ko's transcript file is gone"), "{}", e.message);
    assert!(e.message.contains("switch the knowledge base on"), "{}", e.message);
    // Auto falls back to the terminal, never an error.
    let doc = scrollback(&c, "ko", ScrollbackView::Auto, None).await.unwrap();
    assert_eq!(doc.source, ScrollbackSource::Terminal);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cli_reads_the_conversation_and_says_its_source() {
    let w = World::new(&alt_agents(""));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kj", "claude").await;
    w.turn(&c, "kj", "zq cli prompt").await;
    let v = w.json(&["read", "kj", "--scrollback", "--source", "conversation", "--json"]);
    assert_eq!(v["view"], "scrollback");
    assert_eq!(v["source"], "conversation", "{v:#}");
    let text = v["text"].as_str().unwrap();
    assert!(text.contains("❯ zq cli prompt"), "{text}");
    let v = w.json(&["read", "kj", "--scrollback", "--source", "terminal", "--json"]);
    assert_eq!(v["source"], "terminal");
    // The screen alone says no source.
    let v = w.json(&["read", "kj", "--json"]);
    assert!(v.get("source").is_none(), "{v:#}");
}

// ── A paired device ─────────────────────────────────────────────────────────────────────────

struct Serve {
    child: Child,
    port: u16,
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn http(port: u16, req: &str) -> String {
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    s.write_all(req.as_bytes()).unwrap();
    let mut out = Vec::new();
    let _ = s.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

fn post(port: u16, path: &str, auth: Option<&str>, body: &str) -> serde_json::Value {
    let auth = auth.map(|t| format!("Authorization: Bearer {t}\r\n")).unwrap_or_default();
    let text = http(
        port,
        &format!(
            "POST {path} HTTP/1.1\r\nHost: 127.0.0.1\r\n{auth}Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    let body = text.split("\r\n\r\n").nth(1).unwrap_or_default();
    serde_json::from_str(body).unwrap_or_else(|e| panic!("{e}: {text}"))
}

/// `ptyro serve` on a free port, and a device paired to it (read scope) → its token.
fn paired(w: &World) -> (Serve, String) {
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let child =
        w.d.cmd()
            .args(["serve", "--loopback-http", "--port", &port.to_string()])
            .env("HOME", w.home())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
    let serve = Serve { child, port };
    let deadline = Instant::now() + WAIT;
    while !ptyro_testkit::listening(port) {
        assert!(Instant::now() < deadline, "ptyro serve never listened on {port}");
        std::thread::sleep(Duration::from_millis(50));
    }
    let v = w.json(&["pair", "phone", "--scope", "read", "--json"]);
    let code = v["url"].as_str().unwrap().split("#pair=").nth(1).unwrap().to_owned();
    let claimed = post(port, "/api/pair", None, &serde_json::json!({ "code": code }).to_string());
    let token = claimed["token"].as_str().unwrap_or_else(|| panic!("{claimed}")).to_owned();
    (serve, token)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_paired_device_gets_the_conversation_redacted_and_a_local_client_does_not() {
    let w = World::new(&alt_agents("[kb]\nredact = [\"zqsecret-[0-9]+\"]\n"));
    let c = w.d.client().await.unwrap();
    w.agent(&c, "kr", "claude").await;
    w.turn(&c, "kr", "remember zqsecret-4242 please").await;

    // Local: as it is.
    let doc = scrollback(&c, "kr", ScrollbackView::Conversation, None).await.unwrap();
    assert!(all_text(&doc).contains("zqsecret-4242"), "{}", all_text(&doc));

    // A device: redacted, by the knowledge base's own rules.
    let (serve, token) = paired(&w);
    let body = r#"{"t":"read_scrollback","addr":"kr","view":"conversation"}"#;
    let reply = post(serve.port, "/api/request", Some(&token), body);
    let raw = reply.to_string();
    let doc: ScrollbackDoc = serde_json::from_value(reply["reply"]["doc"].clone())
        .or_else(|_| serde_json::from_value(reply["doc"].clone()))
        .unwrap_or_else(|e| panic!("{e}: {raw}"));
    assert_eq!(doc.source, ScrollbackSource::Conversation);
    // (The live screen below it is the terminal's, which the device watches anyway.)
    let above: String = history(&doc).into_iter().map(|(t, _)| t + "\n").collect();
    assert!(!above.contains("zqsecret-4242"), "{above}");
    assert!(above.contains("<redacted>"), "{above}");
}
