//! MM1.A and MM1.D (SPEC §16.4b): a web app served by one machine talks to others itself. The
//! server side of it, over real `ptyro serve` processes: another page may use a server only after
//! it claimed a code of that server (and only while that device lives), a page's policy names only
//! the machines it was told to, and behind a proxy on this computer the login lockout counts the
//! client the proxy names.

use std::io::{Read, Write};
use std::process::{Child, Stdio};
use std::time::{Duration, Instant};

use ptyro_testkit::TempDaemon;
use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_ptyro");
const WAIT: Duration = Duration::from_secs(30);
/// The page of another machine's app.
const PAGE: &str = "http://127.0.0.1:19999";

struct Killed(Child);
impl Drop for Killed {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Machine {
    d: TempDaemon,
    port: u16,
    _serve: Killed,
}

impl Machine {
    fn start(name: &str) -> Self {
        let d = TempDaemon::start_with(
            BIN,
            &[],
            Some(&format!("[daemon]\nmachine_name = \"{name}\"\n")),
        )
        .unwrap();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let serve = Killed(
            d.cmd()
                .args(["serve", "--loopback-http", "--port", &port.to_string()])
                .env("PTYRO_TEST_PEER_PRUNE_MS", "100")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let deadline = Instant::now() + WAIT;
        while !ptyro_testkit::listening(port) {
            assert!(Instant::now() < deadline, "ptyro serve never listened on {port}");
            std::thread::sleep(Duration::from_millis(50));
        }
        Self { d, port, _serve: serve }
    }

    /// `ptyro pair` → (device id, code).
    fn code(&self, name: &str, scope: &str) -> (String, String) {
        let out = self.d.cmd().args(["pair", name, "--scope", scope, "--json"]).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        let code = v["url"].as_str().unwrap().split("#pair=").nth(1).unwrap().to_owned();
        (v["device"]["id"].as_str().unwrap().to_owned(), code)
    }

    /// A raw request: (status, headers + body).
    fn http(&self, head: &str, body: &str, extra: &[(&str, &str)]) -> (u16, String) {
        let mut req = format!("{head} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
        for (k, v) in extra {
            req.push_str(&format!("{k}: {v}\r\n"));
        }
        if !body.is_empty() {
            req.push_str(&format!(
                "Content-Type: application/json\r\nContent-Length: {}\r\n",
                body.len()
            ));
        }
        req.push_str("\r\n");
        req.push_str(body);
        let mut s = std::net::TcpStream::connect(("127.0.0.1", self.port)).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        // The head is enough (a WebSocket upgrade never ends).
        let mut buf = Vec::new();
        let mut chunk = [0u8; 4096];
        while let Ok(n) = s.read(&mut chunk) {
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if buf.starts_with(b"HTTP/1.1 101") {
                break;
            }
        }
        let text = String::from_utf8_lossy(&buf).into_owned();
        let code = text.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
        (code, text)
    }

    fn claim(&self, code: &str, origin: Option<&str>) -> (u16, String) {
        let body = json!({ "code": code }).to_string();
        let extra: Vec<(&str, &str)> = origin.map(|o| ("Origin", o)).into_iter().collect();
        self.http("POST /api/pair", &body, &extra)
    }

    fn ws(&self, origin: &str) -> u16 {
        self.http(
            "GET /ws",
            "",
            &[
                ("Origin", origin),
                ("Upgrade", "websocket"),
                ("Connection", "Upgrade"),
                ("Sec-WebSocket-Key", "dGhlIHNhbXBsZSBub25jZQ=="),
                ("Sec-WebSocket-Version", "13"),
            ],
        )
        .0
    }

    fn host(&self, token: &str, body: Value, extra: &[(&str, &str)]) -> Value {
        let auth = format!("Bearer {token}");
        let mut e = vec![("Authorization", auth.as_str())];
        e.extend_from_slice(extra);
        let (status, text) = self.http("POST /api/host", &body.to_string(), &e);
        assert_eq!(status, 200, "{text}");
        serde_json::from_str(text.split("\r\n\r\n").nth(1).unwrap()).unwrap()
    }

    fn token(&self, name: &str, scope: &str) -> String {
        let (_, code) = self.code(name, scope);
        let (status, text) = self.claim(&code, None);
        assert_eq!(status, 200, "{text}");
        let v: Value = serde_json::from_str(text.split("\r\n\r\n").nth(1).unwrap()).unwrap();
        v["token"].as_str().unwrap().to_owned()
    }
}

fn header<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.eq_ignore_ascii_case(name).then(|| v.trim())
    })
}

#[test]
fn another_machines_page_uses_this_server_only_after_claiming_a_code_of_it() {
    let b = Machine::start("bear");
    // Strangers: a page that never paired gets nothing, not even a preflight, but may try a code
    // (the code is the secret) and says so with a CORS answer it can read.
    assert_eq!(b.ws(PAGE), 403);
    assert_eq!(b.http("OPTIONS /api/host", "", &[("Origin", PAGE)]).0, 403);
    let (status, text) = b.http(
        "OPTIONS /api/pair",
        "",
        &[("Origin", PAGE), ("Access-Control-Request-Method", "POST")],
    );
    assert_eq!(status, 204, "{text}");
    assert_eq!(header(&text, "access-control-allow-origin"), Some(PAGE));
    let (status, text) = b.claim("ptp_wrong", Some(PAGE));
    assert_eq!(status, 401, "{text}");
    assert_eq!(header(&text, "access-control-allow-origin"), Some(PAGE));
    // An origin that is no address (`null`, a sandboxed page) never gets anything.
    assert_eq!(b.claim("ptp_wrong", Some("null")).0, 403);
    assert_eq!(b.ws("null"), 403);

    // Claiming a code makes this page welcome for as long as that device lives.
    let (device, code) = b.code("web-of-bear", "control");
    let (status, text) = b.claim(&code, Some(PAGE));
    assert_eq!(status, 200, "{text}");
    assert_eq!(header(&text, "access-control-allow-origin"), Some(PAGE));
    assert_eq!(b.ws(PAGE), 101, "the page that claimed may open a connection");
    assert_eq!(b.ws("http://127.0.0.1:19998"), 403, "another page may not");
    assert_eq!(b.ws("https://evil.example"), 403);
    // The pairing is in `web.peers` for the owner to see; the file holds no secret.
    let file = std::fs::read_to_string(b.d.paths.data.join("web-peers.json")).unwrap();
    assert!(file.contains(PAGE) && file.contains(&device) && !file.contains("ptd_"), "{file}");

    // Revoked: its page is refused again.
    let out = b.d.cmd().args(["devices", "revoke", "--yes", &device]).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let deadline = Instant::now() + WAIT;
    while b.ws(PAGE) != 403 {
        assert!(Instant::now() < deadline, "a revoked device's page is still welcome");
        std::thread::sleep(Duration::from_millis(150));
    }
}

#[test]
fn a_page_names_only_the_machines_it_was_told_to_reach() {
    let a = Machine::start("turkey");
    let full = a.token("phone", "full");
    let asks = |op: Value| a.host(&full, op, &[]);
    let csp = || {
        let (_, text) = a.http("GET /", "", &[]);
        header(&text, "content-security-policy").unwrap().to_owned()
    };
    assert!(csp().contains("connect-src 'self';"), "{}", csp());

    let r = asks(json!({ "op": "web.peer.add", "url": "https://bear.tail1234.ts.net:7091/" }));
    assert_eq!(r["t"], "ok", "{r}");
    assert_eq!(r["reply"]["machines"], json!(["https://bear.tail1234.ts.net:7091"]));
    assert!(
        csp().contains(
            "connect-src 'self' https://bear.tail1234.ts.net:7091 wss://bear.tail1234.ts.net:7091;"
        ),
        "{}",
        csp()
    );
    // Nothing that could break the policy, nothing plain off this computer.
    for bad in [
        "https://x;img-src *",
        "http://192.168.1.5:7091",
        "javascript:alert(1)",
        "https://a b",
        "*",
    ] {
        let r = asks(json!({ "op": "web.peer.add", "url": bad }));
        assert_eq!(r["t"], "err", "{bad}: {r}");
    }
    assert_eq!(csp().matches("connect-src").count(), 1);
    assert!(!csp().contains("img-src *"), "{}", csp());
    // Only a device that may do anything changes it.
    let control = a.token("tablet", "control");
    let r = a.host(&control, json!({ "op": "web.peer.add", "url": "https://c.ts.net" }), &[]);
    assert_eq!(r["error"]["code"], "permission_denied", "{r}");
    // Removing it takes it out of the policy.
    asks(json!({ "op": "web.peer.remove", "url": "https://bear.tail1234.ts.net:7091" }));
    assert!(!csp().contains("bear"), "{}", csp());
}

#[test]
fn behind_a_proxy_on_this_computer_each_client_has_its_own_lockout() {
    let m = Machine::start("turkey");
    let wrong = |from: Option<&str>| {
        let mut extra = vec![("Authorization", "Bearer ptd_wrong")];
        if let Some(f) = from {
            extra.push(("X-Forwarded-For", f));
        }
        m.http("POST /api/host", "{\"op\":\"about\"}", &extra).0
    };
    for _ in 0..10 {
        assert_eq!(wrong(Some("203.0.113.7")), 401);
    }
    assert_eq!(wrong(Some("203.0.113.7")), 429, "the tenth failure locked that client out");
    // Another client behind the same proxy, and the proxy's own address, are not.
    assert_eq!(wrong(Some("198.51.100.9")), 401);
    assert_eq!(wrong(None), 401);
    // A client can't borrow another's address by writing it first: the last entry is the proxy's.
    assert_eq!(wrong(Some("198.51.100.9, 203.0.113.7")), 429);
    assert_eq!(wrong(Some("203.0.113.7, 198.51.100.10")), 401);
}
