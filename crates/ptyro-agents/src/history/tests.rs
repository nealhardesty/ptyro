use std::path::Path;

use super::*;

fn fixture(path: &str) -> Vec<u8> {
    let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(path);
    std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Every fixture, with the format that reads it.
const FIXTURES: [(&str, HistoryFormat); 12] = [
    ("claude-2.1.329/transcripts/plain.jsonl", HistoryFormat::Claude),
    ("claude-2.1.329/transcripts/tools.jsonl", HistoryFormat::Claude),
    ("claude-2.1.329/transcripts/resumed.jsonl", HistoryFormat::Claude),
    ("claude-2.1.329/transcripts/compacted.jsonl", HistoryFormat::Claude),
    ("codex-0.167.1/transcripts/plain.jsonl", HistoryFormat::Codex),
    ("codex-0.167.1/transcripts/tools.jsonl", HistoryFormat::Codex),
    ("codex-0.167.1/transcripts/resumed.jsonl", HistoryFormat::Codex),
    ("codex-0.167.1/transcripts/mcp.jsonl", HistoryFormat::Codex),
    ("agy-1.5.26/transcript_full.jsonl", HistoryFormat::Agy),
    ("history/claude.jsonl", HistoryFormat::Claude),
    ("history/codex-calls.jsonl", HistoryFormat::Codex),
    ("history/codex-items.jsonl", HistoryFormat::Codex),
];

fn read(format: HistoryFormat, bytes: &[u8]) -> HistoryReader {
    let mut r = HistoryReader::new(format);
    r.feed(bytes, 0);
    r
}

/// Each entry on a line: `user| …`, `assistant| …`, `summary| …`, or
/// `tool <name>| <title> => <shown>` (`!` marking an error). Texts as they are, newlines as `⏎`.
fn shown(r: &HistoryReader) -> Vec<String> {
    let flat = |s: &str| s.replace('\n', "⏎");
    r.entries()
        .iter()
        .map(|e| match &e.said {
            Said::User(t) => format!("user| {}", flat(t)),
            Said::Assistant(t) => format!("assistant| {}", flat(t)),
            Said::Summary(t) => {
                format!("summary| {}", flat(t).chars().take(40).collect::<String>())
            }
            Said::Notice(t) => format!("notice| {}", flat(t)),
            Said::Tool(t) => {
                let shown = match &t.shown {
                    Shown::Nothing => "nothing".to_owned(),
                    Shown::Output(o) => format!("out:{}", flat(o)),
                    Shown::Diff(d) => format!("diff:{}", flat(d)),
                    Shown::Read { lines } => format!("read:{lines}"),
                    Shown::Image => "image".to_owned(),
                };
                let bang = if t.error { "!" } else { "" };
                format!("tool {}| {} => {bang}{shown}", t.name, t.title)
            }
        })
        .collect()
}

const CLAUDE_PROMPT: &str = "user| Do these four things in order. 1: write the file notes.txt containing the single line hello. 2: run the shell command `cat notes.txt`. 3: call the recall tool with the query 'retry policy'. 4: reply with only the knowledge base's check word (the ptyro server's instructions gave you one), or NONE if you were given none.";

fn claude_turn_1() -> Vec<String> {
    vec![
        CLAUDE_PROMPT.to_owned(),
        "tool Write| Write: /home/u/proj/notes.txt => diff:+hello".to_owned(),
        "tool Bash| Bash: cat notes.txt => out:hello".to_owned(),
        "tool mcp__ptyro__recall| mcp__ptyro__recall: retry policy => out:recall: KBSPIKE-HIT-7731 (the stand-in server's answer)".to_owned(),
        "assistant| QUOKKA-58".to_owned(),
    ]
}

fn claude_turns_2_3() -> Vec<String> {
    vec![
        "user| Call the recall tool with the query 'again', then reply with only DONE. If the call is refused reply with only REFUSED.".to_owned(),
        "tool mcp__ptyro__recall| mcp__ptyro__recall: again => !out:Claude requested permissions to use mcp__ptyro__recall, but you haven't granted it yet.".to_owned(),
        "assistant| REFUSED".to_owned(),
        "user| Reply with only the word OK3.".to_owned(),
        "assistant| OK3".to_owned(),
    ]
}

#[test]
fn claude_plain() {
    let r = read(HistoryFormat::Claude, &fixture("claude-2.1.329/transcripts/plain.jsonl"));
    assert_eq!(shown(&r), ["user| Reply with only the word OK.", "assistant| OK"]);
    assert!(r.entries().iter().all(|e| e.at_ms > 0));
}

#[test]
fn claude_tools_pair_each_result_with_its_call() {
    let bytes = fixture("claude-2.1.329/transcripts/tools.jsonl");
    let r = read(HistoryFormat::Claude, &bytes);
    // (`ToolSearch` only loads another tool, as the knowledge base's reader has it.)
    assert_eq!(shown(&r), claude_turn_1());
    assert_eq!(r.to(), bytes.len() as u64);
    assert_eq!(
        r.entries()[0].at_ms,
        crate::transcript::iso_ms("2026-11-19T22:38:48.772Z").unwrap()
    );
}

#[test]
fn claude_resumed_marks_the_refused_call() {
    let r = read(HistoryFormat::Claude, &fixture("claude-2.1.329/transcripts/resumed.jsonl"));
    let mut want = claude_turn_1();
    want.extend(claude_turns_2_3());
    assert_eq!(shown(&r), want);
}

#[test]
fn claude_compacted_keeps_the_summary_and_the_command() {
    let r = read(HistoryFormat::Claude, &fixture("claude-2.1.329/transcripts/compacted.jsonl"));
    let got = shown(&r);
    let mut want = claude_turn_1();
    want.extend(claude_turns_2_3());
    assert_eq!(got[..10], want[..]);
    assert_eq!(got.len(), 12, "{got:#?}");
    assert!(got[10].starts_with("summary| "), "{}", got[10]);
    assert!(!got[10].contains("This session is being continued"));
    assert_eq!(got[11], "user| /compact");
}

#[test]
fn claude_synthetic_covers_every_kind_of_result() {
    let r = read(HistoryFormat::Claude, &fixture("history/claude.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| Fix the bug in a.rs",
            // (Two text blocks of one message, no thinking.)
            "assistant| Looking.⏎⏎Second block.",
            "tool Read| Read: /home/u/proj/a.rs => read:3",
            "tool Edit| Edit: /home/u/proj/a.rs => diff:@@ -1,3 +1,2 @@⏎ x⏎-a⏎-b⏎+c⏎@@ -9,1 +8,1 @@⏎-y⏎+z",
            "tool Edit| Edit: /home/u/proj/b.rs => diff:-old⏎+new1⏎+new2",
            "tool MultiEdit| MultiEdit: /home/u/proj/c.rs => diff:-x⏎+y⏎@@⏎-p⏎+q",
            "tool Write| Write: /home/u/proj/n.txt => diff:+one⏎+two",
            "tool Edit| Edit: /home/u/proj/a.rs => !out:<tool_use_error>String to replace not found in file.</tool_use_error>",
            "tool Bash| Bash: touch x => nothing",
            "tool mcp__shot__take| mcp__shot__take: http://localhost => image",
            "tool Bash| Bash: echo one => out:one",
            "tool Bash| Bash: echo two => out:two",
            "tool !| git status => out:On branch main⏎warning: lf",
            "user| What is in this picture?",
            "user| /model opus",
            "tool Bash| Bash: sleep 100 => nothing",
        ]
    );
    let all = format!("{:?}", r.entries());
    for never in ["SECRET-THOUGHT", "sub-agent", "API Error", "Caveat"] {
        assert!(!all.contains(never), "{never} in {all}");
    }
}

#[test]
fn codex_items_say_what_ran() {
    let r = read(HistoryFormat::Codex, &fixture("codex-0.167.1/transcripts/tools.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| Do these two things in order. 1: create the file notes.txt containing the single line hello, with apply_patch. 2: run the shell command `cat notes.txt`. Then reply with only DONE.",
            "tool patch| patch: /home/u/proj/notes.txt => diff:+hello",
            "tool shell| shell: cat notes.txt => out:hello",
            "assistant| DONE",
        ]
    );
    let r = read(HistoryFormat::Codex, &fixture("codex-0.167.1/transcripts/mcp.jsonl"));
    assert_eq!(
        shown(&r)[1..],
        [
            "tool ptyro.recall| ptyro.recall: retry policy => out:recall: KBSPIKE-HIT-7731 (the stand-in server's answer)",
            "assistant| QUOKKA-58",
        ]
    );
    let r = read(HistoryFormat::Codex, &fixture("codex-0.167.1/transcripts/resumed.jsonl"));
    assert_eq!(shown(&r)[4..], ["user| Reply with only the word OK2.", "assistant| OK2"]);
    let r = read(HistoryFormat::Codex, &fixture("codex-0.167.1/transcripts/plain.jsonl"));
    assert_eq!(shown(&r), ["user| Reply with only the word OK.", "assistant| OK"]);
}

#[test]
fn codex_calls_pair_with_their_outputs() {
    let r = read(HistoryFormat::Codex, &fixture("history/codex-calls.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| List the files",
            "tool shell| shell: ls => out:a.rs⏎b.txt",
            "tool shell| shell: false => !out:boom",
            "tool apply_patch| apply_patch: src/a.rs, b.txt => diff:@@ src/a.rs⏎@@ fn a⏎-old⏎+new⏎ context⏎@@ b.txt⏎+hello",
            "assistant| Done.",
        ]
    );
    assert!(!format!("{:?}", r.entries()).contains("SECRET-REASONING"));
}

#[test]
fn codex_items_drop_the_calls_and_carry_failures() {
    let r = read(HistoryFormat::Codex, &fixture("history/codex-items.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| Fix it",
            "tool shell| shell: cargo test => !out:error: 1 failed",
            "tool patch| patch: /home/u/proj/src/a.rs => diff:@@ -1,2 +1,2 @@⏎-old⏎+new⏎ same",
            "tool patch| patch: /home/u/proj/gone.txt, /home/u/proj/new.txt => diff:@@ /home/u/proj/gone.txt⏎-bye⏎@@ /home/u/proj/new.txt⏎+hi",
            "tool ptyro.recall| ptyro.recall: retry => !out:approval required",
            "tool ptyro.recall| ptyro.recall: again => out:hit",
            "assistant| Fixed.",
        ]
    );
}

#[test]
fn agy_pairs_steps_in_order() {
    let r = read(HistoryFormat::Agy, &fixture("agy-1.5.26/transcript_full.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| Use the shell to run exactly this command and report its output: curl -s -o /dev/null -w ptyro-probe-%{http_code} https://example.com",
            "tool run_command| Shell: curl -s -o /dev/null -w ptyro-probe-%{http_code} https://example.com => out:Created At: 2026-12-08T13:09:43-05:00⏎Completed At: 2026-12-08T13:09:49-05:00⏎Command exited with code 0.⏎⏎Command output:⏎ptyro-probe-200",
            "assistant| The command exited with code `0` and produced the following output:⏎⏎```⏎ptyro-probe-200⏎```",
        ]
    );
    let r = read(HistoryFormat::Agy, &fixture("history/agy.jsonl"));
    assert_eq!(
        shown(&r),
        [
            "user| Read a.rs and run make",
            "assistant| On it.",
            "tool view_file| view_file: /home/u/proj/a.rs => read:3",
            "tool run_command| Shell: make => !out:Command exited with code 2.⏎⏎Command output:⏎make: *** No rule",
            "assistant| make failed.",
            "tool write_to_file| write_to_file: /home/u/proj/b.rs => !out:permission denied",
        ]
    );
}

/// Feeding a file in two pieces, split anywhere, gives what feeding it whole does. (Every cut
/// within a line reads as one at the line's start, so the cuts tried are each line's end, the
/// byte after its newline and the one after that, and a stride through the rest.)
#[test]
fn any_split_reads_the_same() {
    for (path, format) in FIXTURES {
        let bytes = fixture(path);
        let whole = read(format, &bytes);
        let mut cuts: Vec<usize> = (0..=bytes.len()).step_by(997).collect();
        for (i, b) in bytes.iter().enumerate() {
            if *b == b'\n' {
                cuts.extend([i, i + 1, i + 2].into_iter().filter(|c| *c <= bytes.len()));
            }
        }
        for cut in cuts {
            let mut r = HistoryReader::new(format);
            r.feed(&bytes[..cut], 0);
            let to = r.to();
            assert!(to <= cut as u64);
            r.feed(&bytes[to as usize..], to);
            assert_eq!(r.entries(), whole.entries(), "{path} cut at {cut}");
            assert_eq!(r.to(), whole.to());
        }
    }
}

/// Fed in many small random pieces, a line at a time or less.
#[test]
fn many_pieces_read_the_same() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for (path, format) in FIXTURES {
        let bytes = fixture(path);
        let whole = read(format, &bytes);
        for _ in 0..20 {
            let mut r = HistoryReader::new(format);
            let mut end = 0;
            while (r.to() as usize) < bytes.len() {
                end = (end + 1 + rng.below(4000)).min(bytes.len());
                let from = r.to();
                r.feed(&bytes[from as usize..end], from);
            }
            assert_eq!(r.entries(), whole.entries(), "{path}");
        }
    }
}

#[test]
fn a_line_without_its_newline_waits() {
    let line = br#"{"type":"user","uuid":"u","message":{"content":"hi"}}"#;
    let mut r = HistoryReader::new(HistoryFormat::Claude);
    r.feed(line, 0);
    assert_eq!((r.entries().len(), r.to()), (0, 0));
    let mut all = line.to_vec();
    all.push(b'\n');
    r.feed(&all, 0);
    assert_eq!(shown(&r), ["user| hi"]);
    assert_eq!(r.to(), all.len() as u64);
}

#[test]
fn reading_from_zero_again_starts_over() {
    let bytes = fixture("claude-2.1.329/transcripts/plain.jsonl");
    let mut r = read(HistoryFormat::Claude, &bytes);
    r.feed(&bytes, 0);
    assert_eq!(r.entries(), read(HistoryFormat::Claude, &bytes).entries());
}

#[test]
fn a_result_in_a_later_feed_finds_its_call() {
    let call = br#"{"type":"assistant","uuid":"a","message":{"id":"m","content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"ls"}}]}}
"#;
    let result = br#"{"type":"user","uuid":"b","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"x"}]}}
"#;
    let mut r = HistoryReader::new(HistoryFormat::Claude);
    r.feed(call, 0);
    assert_eq!(shown(&r), ["tool Bash| Bash: ls => nothing"]);
    r.feed(result, r.to());
    assert_eq!(shown(&r), ["tool Bash| Bash: ls => out:x"]);
}

#[test]
fn a_long_output_keeps_its_head_and_tail() {
    let long = format!("HEAD{}TAIL", "é".repeat(OUTPUT_CAP));
    let Shown::Output(o) = output(&long) else { panic!() };
    assert!(o.len() < OUTPUT_CAP + 100);
    assert!(o.starts_with("HEAD") && o.ends_with("TAIL"));
    assert!(o.contains("bytes left out …"));
    assert_eq!(cap("short", ""), "short");
}

#[test]
fn a_line_too_long_is_passed_over() {
    let mut bytes = format!(
        "{{\"type\":\"user\",\"uuid\":\"u\",\"message\":{{\"content\":\"{}\"}}}}\n",
        "x".repeat(crate::transcript::MAX_LINE)
    )
    .into_bytes();
    bytes.extend_from_slice(
        b"{\"type\":\"user\",\"uuid\":\"v\",\"message\":{\"content\":\"ok\"}}\n",
    );
    let r = read(HistoryFormat::Claude, &bytes);
    assert_eq!(shown(&r), ["user| ok"]);
    assert_eq!(r.to(), bytes.len() as u64);
}

/// Whatever the bytes, no panic: random bytes, every fixture cut short or with its bytes
/// flipped, lines that are JSON of the wrong shapes.
#[test]
fn never_panics() {
    let mut rng = Rng(42);
    let formats = [HistoryFormat::Claude, HistoryFormat::Codex, HistoryFormat::Agy];
    for _ in 0..200 {
        let n = rng.below(2000);
        let bytes: Vec<u8> =
            (0..n).map(|_| if rng.below(20) == 0 { b'\n' } else { rng.below(256) as u8 }).collect();
        for f in formats {
            read(f, &bytes);
        }
    }
    for (path, _) in FIXTURES {
        let bytes = fixture(path);
        for f in formats {
            for _ in 0..10 {
                let mut b = bytes.clone();
                for _ in 0..50 {
                    let i = rng.below(b.len());
                    b[i] = rng.below(256) as u8;
                }
                read(f, &b);
                read(f, &b[..rng.below(b.len())]);
            }
        }
    }
    let odd = [
        r#"{"type":"user","uuid":"u","message":{"content":[{"type":"tool_result","tool_use_id":7,"content":{"a":1}}]}}"#,
        r#"{"type":"assistant","uuid":"u","message":{"content":[{"type":"tool_use","id":null,"name":3,"input":"x"}]}}"#,
        r#"{"type":"assistant","uuid":"u","message":{"content":"text"}}"#,
        r#"{"type":"user","uuid":"u","message":{"content":"<bash-stdout>x</bash-stdout>"}}"#,
        r#"{"type":"user","uuid":"u","toolUseResult":{"structuredPatch":[{"lines":[1,null]}]},"message":{"content":[{"type":"tool_result","tool_use_id":"t","content":null}]}}"#,
        r#"{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"FileChange","changes":{"a":{"type":"update"}}}}}"#,
        r#"{"type":"event_msg","payload":{"type":"item_completed","item":{"type":"McpToolCall","result":{"Ok":{"content":[{"type":"image"}]}}}}}"#,
        r#"{"type":"response_item","payload":{"type":"function_call_output","call_id":"c","output":{"content":3}}}"#,
        r#"{"type":"GENERIC","content":"exited with code -"}"#,
        r#"{"type":"PLANNER_RESPONSE","tool_calls":[{"name":null}]}"#,
        "[1,2,3]",
        "null",
        "\"str\"",
    ];
    let text: String = odd.iter().map(|l| format!("{l}\n")).collect();
    for f in formats {
        read(f, text.as_bytes());
    }
}

/// A small, deterministic xorshift for the tests' random pieces.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        if n == 0 { 0 } else { (self.0 % n as u64) as usize }
    }
}
