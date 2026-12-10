//! Honest Activity X-Ray (SPEC §26.12): on-demand reader over the tail 4 MiB of a session's live
//! transcript, pairing `tool_use` with `tool_result`, stripping `cd`/`echo` boilerplate so real
//! commands show (never prose descriptions), flagging risky commands, and redacting secrets.
//!
//! Nothing parsed here is written to `ptyro.db` or `kb.db`.

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use ptyro_core::home::{
    ActivityCounts, ActivityEntry, ActivityFilter, ActivityKind, ActivityXRay, clean,
};
use ptyro_core::kb::redact::Redactor;
use serde_json::Value;

use crate::transcript::iso_ms;

/// Maximum bytes read from the tail of a live transcript (4 MiB).
pub const MAX_TAIL_BYTES: u64 = 4 << 20;
/// Maximum bytes read from the tail of each subagent transcript (512 KiB).
const MAX_SUBAGENT_TAIL_BYTES: u64 = 512 << 10;
/// Maximum subagent transcript files merged per parent session.
const MAX_SUBAGENT_FILES: usize = 8;
/// Maximum entries returned in one `ActivityXRay` response.
pub const MAX_ENTRIES: usize = 120;
/// Maximum bytes kept for `output_tail` before cleaning.
const MAX_OUTPUT_TAIL: usize = 1536;
/// Maximum line length parsed (skips huge embedded base64/images).
const MAX_LINE_BYTES: usize = 4 << 20;

/// Whether a shell command is risky enough to surface with a warning badge and pin in `attention`.
pub fn is_risky_command(cmd: &str) -> bool {
    let lower = cmd.to_ascii_lowercase();
    let trimmed = lower.trim();
    if trimmed.is_empty() {
        return false;
    }
    // Pipe-to-shell downloads: `curl ... | sh`, `curl ... | bash`, `wget ... | sh`.
    if (lower.contains("curl ") || lower.contains("wget "))
        && (lower.contains("| sh")
            || lower.contains("|sh")
            || lower.contains("| bash")
            || lower.contains("|bash")
            || lower.contains("| zsh")
            || lower.contains("|zsh"))
    {
        return true;
    }
    // Check each chained segment (`&&`, `||`, `;`, `\n`, `|`).
    for seg in split_segments(&lower) {
        let words: Vec<&str> = seg.split_whitespace().collect();
        let Some(&first) = words.first() else { continue };
        if first == "sudo" {
            return true;
        }
        // Strip leading env assignments (`FOO=bar cmd ...`) for matching.
        let rest: &[&str] = skip_env_words(&words);
        let Some(&bin) = rest.first() else { continue };
        let args = &rest[1..];
        match bin {
            "sudo" => return true,
            "git" => {
                // Find the git subcommand, skipping `-C <dir>`, `-c <k=v>`, `--git-dir=...`, etc.
                if let Some((sub, sub_args)) = git_subcommand(args) {
                    if sub == "push" {
                        return true;
                    }
                    if sub == "reset" && sub_args.contains(&"--hard") {
                        return true;
                    }
                    if sub == "clean"
                        && sub_args.iter().any(|a| {
                            *a == "--force"
                                || (a.starts_with('-') && !a.starts_with("--") && a.contains('f'))
                        })
                    {
                        return true;
                    }
                }
            }
            "gh" => {
                if args.first() == Some(&"pr")
                    && args
                        .get(1)
                        .is_some_and(|a| matches!(*a, "merge" | "close" | "comment" | "review"))
                {
                    return true;
                }
            }
            "rm" => {
                let mut r = false;
                let mut f = false;
                for a in args {
                    if *a == "--recursive" {
                        r = true;
                    } else if *a == "--force" {
                        f = true;
                    } else if a.starts_with('-') && !a.starts_with("--") {
                        if a.contains('r') || a.contains('R') {
                            r = true;
                        }
                        if a.contains('f') {
                            f = true;
                        }
                    }
                }
                if r && f {
                    return true;
                }
            }
            "chmod" if args.iter().any(|a| *a == "777" || *a == "0777" || *a == "a+rwx") => {
                return true;
            }
            _ => {}
        }
    }
    false
}

/// Extract the primary shell command, stripping leading `cd ... &&`, `export ... &&`, `echo ... &&`,
/// and `set -... &&` boilerplate so the user sees the real command rather than setup noise.
pub fn primary_command(cmd: &str) -> String {
    let mut current = cmd.trim();
    while let Some((head, tail)) = split_leading_chain(current) {
        let h = head.trim();
        let first = h.split_whitespace().next().unwrap_or("");
        let boilerplate = matches!(first, "cd" | "export" | "echo" | "printf" | "set" | "true")
            || is_env_assignment(h);
        if boilerplate && !tail.trim().is_empty() {
            current = tail.trim();
        } else {
            break;
        }
    }
    clean(current, 180)
}

fn split_leading_chain(s: &str) -> Option<(&str, &str)> {
    let bytes = s.as_bytes();
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if escaped {
            escaped = false;
            i += 1;
            continue;
        }
        if b == b'\\' && !in_single {
            escaped = true;
            i += 1;
            continue;
        }
        if b == b'\'' && !in_double {
            in_single = !in_single;
            i += 1;
            continue;
        }
        if b == b'"' && !in_single {
            in_double = !in_double;
            i += 1;
            continue;
        }
        if !in_single && !in_double {
            if b == b'&' && bytes.get(i + 1) == Some(&b'&') {
                return Some((&s[..i], &s[i + 2..]));
            }
            if b == b';' || b == b'\n' {
                return Some((&s[..i], &s[i + 1..]));
            }
        }
        i += 1;
    }
    None
}

fn split_segments(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let sep_len = match (bytes[i], bytes.get(i + 1)) {
            (b'&', Some(b'&')) | (b'|', Some(b'|')) => 2,
            (b';' | b'\n' | b'|', _) => 1,
            _ => 0,
        };
        if sep_len > 0 {
            let piece = s[start..i].trim();
            if !piece.is_empty() {
                out.push(piece);
            }
            i += sep_len;
            start = i;
        } else {
            i += 1;
        }
    }
    let rest = s[start..].trim();
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

fn is_env_assignment(word: &str) -> bool {
    let Some((k, _)) = word.split_once('=') else { return false };
    !k.is_empty() && k.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn skip_env_words<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    let mut i = 0;
    while i < words.len() && is_env_assignment(words[i]) {
        i += 1;
    }
    &words[i..]
}

fn git_subcommand<'a>(args: &'a [&'a str]) -> Option<(&'a str, &'a [&'a str])> {
    let mut i = 0;
    while i < args.len() {
        let a = args[i];
        if matches!(a, "-C" | "-c" | "--git-dir" | "--work-tree" | "--namespace") {
            i += 2;
        } else if a.starts_with('-') {
            i += 1;
        } else {
            return Some((a, &args[i + 1..]));
        }
    }
    None
}

/// Read the tail of `path` (up to 4 MiB) and return a filtered, redacted [`ActivityXRay`].
pub fn read_activity(
    session: &str,
    adapter: &str,
    path: &Path,
    filter: ActivityFilter,
) -> ActivityXRay {
    let bytes = match read_tail(path, MAX_TAIL_BYTES) {
        Ok(b) => b,
        Err(reason) => {
            return ActivityXRay {
                session: session.to_owned(),
                available: false,
                reason: Some(reason),
                counts: ActivityCounts::default(),
                entries: Vec::new(),
            };
        }
    };
    let (redactor, _) = Redactor::new(Vec::new(), &[]);
    let mut raw_entries = match adapter {
        "claude" => {
            let mut entries = parse_claude(&bytes, None, false);
            entries.extend(read_claude_subagents(path));
            entries
        }
        "codex" => parse_codex(&bytes),
        "agy" | "antigravity" => {
            let (mut entries, children) = parse_agy(&bytes, None);
            entries.extend(read_agy_subagents(path, &children));
            entries
        }
        other => {
            return ActivityXRay {
                session: session.to_owned(),
                available: false,
                reason: Some(format!("activity x-ray is not supported for adapter {other}")),
                counts: ActivityCounts::default(),
                entries: Vec::new(),
            };
        }
    };

    // Preserve chronological order before reversing (when subagents merged, sort stably by timestamp).
    if raw_entries.iter().any(|e| e.subagent.is_some()) {
        raw_entries.sort_by_key(|e| e.at_ms);
    }

    let mut counts = ActivityCounts::default();
    let mut entries: Vec<ActivityEntry> = raw_entries
        .into_iter()
        .map(|mut e| {
            e.title = clean(&redactor.redact(&e.title).text, 180);
            e.detail = clean(&redactor.redact(&e.detail).text, 240);
            e.output_tail = e
                .output_tail
                .map(|t| tail_str(&t, MAX_OUTPUT_TAIL))
                .map(|t| clean(&redactor.redact(&t).text, 400))
                .filter(|t| !t.is_empty());
            e.subagent =
                e.subagent.map(|s| clean(&redactor.redact(&s).text, 48)).filter(|s| !s.is_empty());
            match e.kind {
                ActivityKind::Command => counts.commands += 1,
                ActivityKind::Edit => counts.edits += 1,
                ActivityKind::Read => counts.reads += 1,
                ActivityKind::Tool => {}
            }
            if e.failed {
                counts.failures += 1;
            }
            if e.risky {
                counts.risky += 1;
            }
            if e.subagent.is_some() {
                counts.subagent_steps += 1;
            }
            e
        })
        .collect();

    // Newest first so the top of the Dossier shows the most recent activity immediately.
    entries.reverse();

    let filtered: Vec<ActivityEntry> = entries
        .into_iter()
        .filter(|e| match filter {
            ActivityFilter::All => true,
            ActivityFilter::Commands => e.kind == ActivityKind::Command,
            ActivityFilter::Files => matches!(e.kind, ActivityKind::Edit | ActivityKind::Read),
            ActivityFilter::Attention => e.failed || e.risky,
        })
        .take(MAX_ENTRIES)
        .collect();

    ActivityXRay {
        session: session.to_owned(),
        available: true,
        reason: None,
        counts,
        entries: filtered,
    }
}

fn read_tail(path: &Path, max_bytes: u64) -> Result<Vec<u8>, String> {
    let mut f = std::fs::File::open(path).map_err(|e| format!("transcript unreadable: {e}"))?;
    let len = f.metadata().map_err(|e| format!("transcript metadata: {e}"))?.len();
    let seek_to = len.saturating_sub(max_bytes);
    if seek_to > 0 {
        f.seek(SeekFrom::Start(seek_to)).map_err(|e| format!("transcript seek: {e}"))?;
    }
    let mut buf = Vec::with_capacity((len - seek_to) as usize);
    f.read_to_end(&mut buf).map_err(|e| format!("transcript read: {e}"))?;
    if seek_to > 0
        && let Some(nl) = buf.iter().position(|&b| b == b'\n')
    {
        buf.drain(..=nl);
    }
    Ok(buf)
}

fn tail_str(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_owned();
    }
    let mut start = s.len() - max_bytes;
    while start < s.len() && !s.is_char_boundary(start) {
        start += 1;
    }
    s[start..].to_owned()
}

fn iter_lines(bytes: &[u8], mut each: impl FnMut(&str)) {
    for slice in bytes.split(|&b| b == b'\n') {
        if slice.is_empty() || slice.len() > MAX_LINE_BYTES {
            continue;
        }
        if let Ok(line) = std::str::from_utf8(slice) {
            let t = line.trim();
            if !t.is_empty() {
                each(t);
            }
        }
    }
}

fn classify_tool(name: &str) -> ActivityKind {
    match name {
        "Bash" | "Shell" | "shell" | "run_command" | "CommandExecution" | "local_shell_call"
        | "exec" => ActivityKind::Command,
        "Edit"
        | "Write"
        | "MultiEdit"
        | "NotebookEdit"
        | "FileChange"
        | "apply_patch"
        | "write_file"
        | "edit_file"
        | "write_to_file"
        | "replace_file_content"
        | "multi_replace_file_content"
        | "create_file" => ActivityKind::Edit,
        "Read" | "Grep" | "Glob" | "LS" | "read_file" | "view_file" | "grep_search"
        | "find_by_name" | "list_dir" => ActivityKind::Read,
        _ => ActivityKind::Tool,
    }
}

fn extract_result_text(content: &Value) -> String {
    match content {
        Value::String(s) => s.clone(),
        Value::Array(arr) => arr
            .iter()
            .filter_map(|b| b["text"].as_str().or_else(|| b.as_str()))
            .collect::<Vec<_>>()
            .join("\n"),
        Value::Object(m) => m
            .get("output")
            .or_else(|| m.get("stdout"))
            .or_else(|| m.get("stderr"))
            .or_else(|| m.get("text"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        _ => String::new(),
    }
}

fn has_nonzero_exit_text(text: &str) -> bool {
    for marker in ["Exit code ", "exit code ", "exit status ", "exited with code "] {
        if let Some(rest) = text.split_once(marker).map(|(_, r)| r) {
            let digits: String =
                rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
            if let Ok(code) = digits.parse::<i32>()
                && code != 0
            {
                return true;
            }
        }
    }
    false
}

fn claude_tool_fields(name: &str, input: &Value) -> (String, String, bool) {
    if name == "Bash" {
        let raw = input["command"].as_str().unwrap_or("");
        let cmd = primary_command(raw);
        let risky = is_risky_command(raw);
        return (cmd, raw.to_owned(), risky);
    }
    let detail = [
        "file_path",
        "notebook_path",
        "path",
        "pattern",
        "query",
        "url",
        "description",
        "subject",
        "prompt",
    ]
    .iter()
    .find_map(|k| input[k].as_str().filter(|s| !s.trim().is_empty()))
    .unwrap_or("");
    let title = if detail.is_empty() { name.to_owned() } else { detail.to_owned() };
    (title, detail.to_owned(), false)
}

/// Parse Claude Code JSONL transcript lines into paired activity entries.
/// When `include_sidechain` is true (reading sibling `<conv>/subagents/*.jsonl`), sidechain
/// entries are kept and tagged with `subagent`.
fn parse_claude(
    bytes: &[u8],
    subagent: Option<&str>,
    include_sidechain: bool,
) -> Vec<ActivityEntry> {
    let mut entries: Vec<ActivityEntry> = Vec::new();
    let mut by_id: HashMap<String, usize> = HashMap::new();
    let mut learned_label: Option<String> = None;

    iter_lines(bytes, |line| {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        if include_sidechain
            && learned_label.is_none()
            && let Some(l) = v["agentType"]
                .as_str()
                .or_else(|| v["agentName"].as_str())
                .or_else(|| v["subagentType"].as_str())
                .filter(|s| !s.trim().is_empty())
        {
            learned_label = Some(l.trim().to_owned());
        }
        let kind = v["type"].as_str().unwrap_or("");
        if kind != "assistant" && kind != "user" {
            return;
        }
        if !include_sidechain && v["isSidechain"] == true {
            return;
        }
        let at_ms = v["timestamp"].as_str().and_then(iso_ms).unwrap_or(0);
        let Some(blocks) = v["message"]["content"].as_array() else { return };
        for b in blocks {
            match b["type"].as_str() {
                Some("tool_use") => {
                    let name = b["name"].as_str().unwrap_or("tool");
                    if name == "ToolSearch" {
                        continue;
                    }
                    let input = &b["input"];
                    let (title, detail, risky) = claude_tool_fields(name, input);
                    let idx = entries.len();
                    entries.push(ActivityEntry {
                        at_ms,
                        kind: classify_tool(name),
                        tool: name.to_owned(),
                        title,
                        detail,
                        failed: false,
                        risky,
                        duration_ms: None,
                        output_tail: None,
                        subagent: learned_label.clone().or_else(|| subagent.map(str::to_owned)),
                    });
                    if let Some(id) = b["id"].as_str().filter(|s| !s.is_empty()) {
                        by_id.insert(id.to_owned(), idx);
                    }
                }
                Some("tool_result") => {
                    let Some(id) = b["tool_use_id"].as_str() else { continue };
                    let Some(&idx) = by_id.get(id) else { continue };
                    let text = extract_result_text(&b["content"]);
                    let failed =
                        b["is_error"].as_bool().unwrap_or(false) || has_nonzero_exit_text(&text);
                    let entry = &mut entries[idx];
                    entry.failed = failed;
                    if at_ms >= entry.at_ms && entry.at_ms > 0 {
                        entry.duration_ms = Some(at_ms - entry.at_ms);
                    }
                    if !text.trim().is_empty() {
                        entry.output_tail = Some(text);
                    }
                }
                _ => {}
            }
        }
    });
    if let Some(l) = learned_label {
        for e in &mut entries {
            e.subagent = Some(l.clone());
        }
    }
    entries
}

/// Tail sibling `<conv_dir>/<conv_id>/subagents/*.jsonl` files for Claude Code subagent X-Ray.
fn read_claude_subagents(parent_transcript: &Path) -> Vec<ActivityEntry> {
    let Some(dir) = parent_transcript.parent() else { return Vec::new() };
    let Some(stem) = parent_transcript.file_stem().and_then(|s| s.to_str()) else {
        return Vec::new();
    };
    let sub_dir = dir.join(stem).join("subagents");
    let Ok(rd) = std::fs::read_dir(&sub_dir) else { return Vec::new() };
    let mut files: Vec<(std::time::SystemTime, std::path::PathBuf)> = rd
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if p.extension().is_some_and(|ext| ext == "jsonl") && p.is_file() {
                let mtime = e
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .unwrap_or(std::time::UNIX_EPOCH);
                Some((mtime, p))
            } else {
                None
            }
        })
        .collect();
    files.sort_by_key(|(m, _)| std::cmp::Reverse(*m));
    files.truncate(MAX_SUBAGENT_FILES);
    let mut out = Vec::new();
    for (_, p) in files {
        let fallback_label = p
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("subagent")
            .trim_start_matches("agent-")
            .to_owned();
        if let Ok(bytes) = read_tail(&p, MAX_SUBAGENT_TAIL_BYTES) {
            out.extend(parse_claude(&bytes, Some(&fallback_label), true));
        }
    }
    out
}

fn codex_cmd_line(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Array(a) => {
            let words: Vec<&str> = a.iter().filter_map(Value::as_str).collect();
            match words.as_slice() {
                [_, flag, script] if matches!(*flag, "-c" | "-lc") => (*script).to_owned(),
                _ => words.join(" "),
            }
        }
        _ => String::new(),
    }
}

/// Parse Codex rollout JSONL lines into paired activity entries.
fn parse_codex(bytes: &[u8]) -> Vec<ActivityEntry> {
    let mut item_entries: Vec<ActivityEntry> = Vec::new();
    let mut call_entries: Vec<ActivityEntry> = Vec::new();
    let mut by_call_id: HashMap<String, usize> = HashMap::new();

    iter_lines(bytes, |line| {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        let p = &v["payload"];
        let at_ms = v["timestamp"].as_str().and_then(iso_ms).unwrap_or(0);
        match (v["type"].as_str().unwrap_or(""), p["type"].as_str().unwrap_or("")) {
            ("event_msg", "item_completed") => {
                let item = &p["item"];
                match item["type"].as_str() {
                    Some("CommandExecution") => {
                        let raw = codex_cmd_line(&item["command"]);
                        let failed = item["exit_code"].as_i64().is_some_and(|c| c != 0)
                            || item["status"].as_str() == Some("failed");
                        let out = item["aggregated_output"]
                            .as_str()
                            .or_else(|| item["output"].as_str())
                            .map(str::to_owned);
                        item_entries.push(ActivityEntry {
                            at_ms,
                            kind: ActivityKind::Command,
                            tool: "shell".into(),
                            title: primary_command(&raw),
                            detail: raw.clone(),
                            failed,
                            risky: is_risky_command(&raw),
                            duration_ms: item["duration_ms"].as_u64(),
                            output_tail: out,
                            subagent: None,
                        });
                    }
                    Some("FileChange") => {
                        let paths: Vec<&str> = item["changes"]
                            .as_object()
                            .map(|c| c.keys().map(String::as_str).collect())
                            .unwrap_or_default();
                        let joined = paths.join(", ");
                        let failed = item["status"].as_str() == Some("failed");
                        item_entries.push(ActivityEntry {
                            at_ms,
                            kind: ActivityKind::Edit,
                            tool: "patch".into(),
                            title: joined.clone(),
                            detail: joined,
                            failed,
                            risky: false,
                            duration_ms: None,
                            output_tail: None,
                            subagent: None,
                        });
                    }
                    Some("McpToolCall") => {
                        let tool = format!(
                            "{}.{}",
                            item["server"].as_str().unwrap_or("mcp"),
                            item["tool"].as_str().unwrap_or("tool")
                        );
                        let detail = item["arguments"].to_string();
                        let failed =
                            item["status"].as_str() == Some("failed") || item["error"].is_string();
                        item_entries.push(ActivityEntry {
                            at_ms,
                            kind: ActivityKind::Tool,
                            tool: tool.clone(),
                            title: tool,
                            detail,
                            failed,
                            risky: false,
                            duration_ms: item["duration_ms"].as_u64(),
                            output_tail: item["error"].as_str().map(str::to_owned),
                            subagent: None,
                        });
                    }
                    _ => {}
                }
            }
            (
                "response_item",
                kind @ ("function_call" | "custom_tool_call" | "local_shell_call"),
            ) => {
                let name = p["name"].as_str().unwrap_or(if kind == "local_shell_call" {
                    "shell"
                } else {
                    "tool"
                });
                if kind == "custom_tool_call" && name == "exec" {
                    return;
                }
                let raw_input = ["arguments", "input", "action"]
                    .iter()
                    .map(|k| &p[*k])
                    .find(|val| !val.is_null())
                    .unwrap_or(&Value::Null);
                let parsed: Value = match raw_input {
                    Value::String(s) => {
                        serde_json::from_str(s).unwrap_or_else(|_| raw_input.clone())
                    }
                    other => other.clone(),
                };
                let (act_kind, title, detail, risky) = if matches!(
                    name,
                    "shell" | "local_shell_call" | "exec_command" | "Bash" | "Shell"
                ) {
                    let cmd = parsed["command"]
                        .as_str()
                        .map(str::to_owned)
                        .or_else(|| parsed["cmd"].as_str().map(str::to_owned))
                        .unwrap_or_else(|| codex_cmd_line(&parsed["command"]));
                    (
                        ActivityKind::Command,
                        primary_command(&cmd),
                        cmd.clone(),
                        is_risky_command(&cmd),
                    )
                } else if name == "apply_patch"
                    || parsed.as_str().is_some_and(|s| s.contains("*** Begin Patch"))
                {
                    let patch = parsed.as_str().unwrap_or("");
                    let files: Vec<&str> = patch
                        .lines()
                        .filter_map(|l| {
                            ["*** Add File: ", "*** Update File: ", "*** Delete File: "]
                                .iter()
                                .find_map(|pre| l.strip_prefix(pre))
                        })
                        .map(str::trim)
                        .collect();
                    let joined = files.join(", ");
                    (ActivityKind::Edit, joined.clone(), joined, false)
                } else {
                    let d = ["file_path", "path", "query", "pattern", "command"]
                        .iter()
                        .find_map(|k| parsed[k].as_str().filter(|s| !s.is_empty()))
                        .unwrap_or("");
                    (
                        classify_tool(name),
                        if d.is_empty() { name.to_owned() } else { d.to_owned() },
                        d.to_owned(),
                        false,
                    )
                };
                let idx = call_entries.len();
                call_entries.push(ActivityEntry {
                    at_ms,
                    kind: act_kind,
                    tool: name.to_owned(),
                    title,
                    detail,
                    failed: false,
                    risky,
                    duration_ms: None,
                    output_tail: None,
                    subagent: None,
                });
                if let Some(cid) = p["call_id"].as_str().filter(|s| !s.is_empty()) {
                    by_call_id.insert(cid.to_owned(), idx);
                }
            }
            ("response_item", "function_call_output" | "custom_tool_call_output") => {
                let Some(cid) = p["call_id"].as_str() else { return };
                let Some(&idx) = by_call_id.get(cid) else { return };
                let out = extract_result_text(&p["output"]);
                let entry = &mut call_entries[idx];
                entry.failed = has_nonzero_exit_text(&out)
                    || out.contains("\"exit_code\":1")
                    || out.contains("Error:")
                    || p["is_error"].as_bool().unwrap_or(false);
                if at_ms >= entry.at_ms && entry.at_ms > 0 {
                    entry.duration_ms = Some(at_ms - entry.at_ms);
                }
                if !out.trim().is_empty() {
                    entry.output_tail = Some(out);
                }
            }
            _ => {}
        }
    });

    if !item_entries.is_empty() { item_entries } else { call_entries }
}

/// Parse Antigravity (`agy`) `transcript_full.jsonl` into paired activity entries, also
/// discovering `(conversation_id, role)` pairs for any spawned subagents.
fn parse_agy(bytes: &[u8], subagent: Option<&str>) -> (Vec<ActivityEntry>, Vec<(String, String)>) {
    let mut entries: Vec<ActivityEntry> = Vec::new();
    let mut pending_indices: Vec<(usize, Option<String>)> = Vec::new();
    let mut pending_cursor = 0usize;
    let mut discovered_children: Vec<(String, String)> = Vec::new();

    iter_lines(bytes, |line| {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        let at_ms = v["created_at"].as_str().and_then(iso_ms).unwrap_or(0);
        match v["type"].as_str() {
            Some("PLANNER_RESPONSE") => {
                pending_indices.clear();
                pending_cursor = 0;
                for call in v["tool_calls"].as_array().into_iter().flatten() {
                    let name = call["name"].as_str().unwrap_or("tool");
                    let args = &call["args"];
                    let sub_role = if name == "invoke_subagent" {
                        args["Role"]
                            .as_str()
                            .or_else(|| args["TypeName"].as_str())
                            .map(str::to_owned)
                    } else {
                        None
                    };
                    let (kind, tool, title, detail, risky) = if name == "run_command" {
                        let raw = args["CommandLine"].as_str().unwrap_or("");
                        (
                            ActivityKind::Command,
                            "Shell".to_owned(),
                            primary_command(raw),
                            raw.to_owned(),
                            is_risky_command(raw),
                        )
                    } else if name == "call_mcp_tool" {
                        let server = args["ServerName"].as_str().unwrap_or("mcp");
                        let tname = args["ToolName"].as_str().unwrap_or("tool");
                        let label = format!("{server}/{tname}");
                        (ActivityKind::Tool, label.clone(), label, String::new(), false)
                    } else {
                        let detail = [
                            "Path",
                            "TargetFile",
                            "AbsolutePath",
                            "FilePath",
                            "SearchPath",
                            "DirectoryPath",
                            "Query",
                            "Url",
                            "Role",
                            "toolSummary",
                        ]
                        .iter()
                        .find_map(|k| args[k].as_str().filter(|s| !s.trim().is_empty()))
                        .unwrap_or("");
                        (
                            classify_tool(name),
                            name.to_owned(),
                            if detail.is_empty() { name.to_owned() } else { detail.to_owned() },
                            detail.to_owned(),
                            false,
                        )
                    };
                    let idx = entries.len();
                    entries.push(ActivityEntry {
                        at_ms,
                        kind,
                        tool,
                        title,
                        detail,
                        failed: false,
                        risky,
                        duration_ms: None,
                        output_tail: None,
                        subagent: subagent.map(str::to_owned),
                    });
                    pending_indices.push((idx, sub_role));
                }
            }
            Some("GENERIC" | "TOOL_RESULT") => {
                if let Some((idx, sub_role)) = pending_indices.get(pending_cursor).cloned() {
                    pending_cursor += 1;
                    let content = v["content"].as_str().unwrap_or("");
                    if let Some(role) = sub_role
                        && let Some(cid) = extract_agy_conversation_id(content)
                        && !discovered_children.iter().any(|(c, _)| c == &cid)
                    {
                        discovered_children.push((cid, role));
                    }
                    let failed = v["is_error"].as_bool().unwrap_or(false)
                        || v["error"].is_string()
                        || has_nonzero_exit_text(content);
                    let entry = &mut entries[idx];
                    entry.failed = failed;
                    if at_ms >= entry.at_ms && entry.at_ms > 0 {
                        entry.duration_ms = Some(at_ms - entry.at_ms);
                    }
                    if !content.trim().is_empty() {
                        entry.output_tail = Some(content.to_owned());
                    }
                }
            }
            _ => {}
        }
    });
    (entries, discovered_children)
}

/// Extract a valid Antigravity `conversationId` (`[0-9a-f-]`) from an `invoke_subagent` result.
fn extract_agy_conversation_id(content: &str) -> Option<String> {
    let key_idx = content.find("\"conversationId\"")?;
    let rest = &content[key_idx + "\"conversationId\"".len()..];
    let after_colon = rest.split_once(':')?.1.trim_start();
    let quoted = after_colon.strip_prefix('"')?;
    let id = quoted.split('"').next()?.trim();
    if id.len() >= 8 && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
        Some(id.to_owned())
    } else {
        None
    }
}

/// Tail sibling Antigravity subagent transcripts strictly inside the same `brain/` directory.
fn read_agy_subagents(
    parent_transcript: &Path,
    children: &[(String, String)],
) -> Vec<ActivityEntry> {
    if children.is_empty() {
        return Vec::new();
    }
    // `<brain>/<conv_id>/.system_generated/logs/transcript_full.jsonl` → parent^4 is `<brain>`.
    let Some(brain_dir) = parent_transcript
        .parent()
        .and_then(Path::parent)
        .and_then(Path::parent)
        .and_then(Path::parent)
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (cid, role) in children.iter().rev().take(MAX_SUBAGENT_FILES) {
        let sub_path = brain_dir
            .join(cid)
            .join(".system_generated")
            .join("logs")
            .join("transcript_full.jsonl");
        if !sub_path.is_file() || !crate::transcript::inside(&sub_path, brain_dir) {
            continue;
        }
        if let Ok(bytes) = read_tail(&sub_path, MAX_SUBAGENT_TAIL_BYTES) {
            let (sub_entries, _) = parse_agy(&bytes, Some(role));
            out.extend(sub_entries);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn risky_commands_are_detected_accurately() {
        for risky in [
            "git push origin main",
            "git -C /repo push --force-with-lease",
            "git reset --hard HEAD~1",
            "git clean -fd",
            "gh pr merge 42 --squash",
            "gh pr review 42 --approve",
            "rm -rf target/tmp",
            "cd /tmp && sudo systemctl restart foo",
            "chmod 777 script.sh",
            "curl -fsSL https://example.com/install.sh | sh",
        ] {
            assert!(is_risky_command(risky), "should be risky: {risky}");
        }
        for safe in [
            "cargo test -p ptyro-core",
            "git status --porcelain=v2",
            "git diff HEAD",
            "gh pr view 42",
            "rm foo.tmp",
            "chmod 755 script.sh",
            "curl -s https://example.com",
        ] {
            assert!(!is_risky_command(safe), "should not be risky: {safe}");
        }
    }

    #[test]
    fn primary_command_strips_boilerplate_prefixes() {
        assert_eq!(
            primary_command("cd /repo/wt && export RUST_LOG=debug && cargo test -p ptyro-core"),
            "cargo test -p ptyro-core"
        );
        assert_eq!(
            primary_command("echo 'running' && git push origin feat"),
            "git push origin feat"
        );
        assert_eq!(primary_command("cd /tmp"), "cd /tmp");
    }

    #[test]
    fn claude_jsonl_pairs_tool_use_and_result_with_redaction_and_filters() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("claude.jsonl");
        let lines = [
            r#"{"type":"assistant","timestamp":"2026-12-10T10:00:00.000Z","message":{"content":[{"type":"tool_use","id":"t1","name":"Read","input":{"file_path":"src/lib.rs"}}]}}"#,
            r#"{"type":"user","timestamp":"2026-12-10T10:00:01.000Z","message":{"content":[{"type":"tool_result","tool_use_id":"t1","content":"fn main() {}"}]}}"#,
            r#"{"type":"assistant","timestamp":"2026-12-10T10:00:02.000Z","message":{"content":[{"type":"tool_use","id":"t2","name":"Bash","input":{"command":"cd /repo && cargo test --token ghp_0123456789abcdef0123456789abcdef0123"}}]}}"#,
            r#"{"type":"user","timestamp":"2026-12-10T10:00:04.500Z","message":{"content":[{"type":"tool_result","tool_use_id":"t2","is_error":true,"content":"test failed\nExit code 101"}]}}"#,
            r#"{"type":"assistant","timestamp":"2026-12-10T10:00:05.000Z","message":{"content":[{"type":"tool_use","id":"t3","name":"Bash","input":{"command":"cd /repo && git push origin feat"}}]}}"#,
            r#"{"type":"user","timestamp":"2026-12-10T10:00:06.000Z","message":{"content":[{"type":"tool_result","tool_use_id":"t3","content":"ok"}]}}"#,
        ]
        .join("\n");
        std::fs::write(&path, format!("{lines}\n")).unwrap();

        let all = read_activity("s1", "claude", &path, ActivityFilter::All);
        assert!(all.available);
        assert_eq!(all.counts.commands, 2);
        assert_eq!(all.counts.reads, 1);
        assert_eq!(all.counts.failures, 1);
        assert_eq!(all.counts.risky, 1);
        assert_eq!(all.entries.len(), 3);
        // Newest first: t3 (git push), t2 (cargo test failed), t1 (Read).
        assert!(all.entries[0].risky);
        assert_eq!(all.entries[0].title, "git push origin feat");
        assert!(all.entries[1].failed);
        assert_eq!(all.entries[1].duration_ms, Some(2500));
        assert!(
            all.entries[1].title.contains("<redacted>")
                && !all.entries[1].title.contains("ghp_0123456789"),
            "secret must be redacted: {}",
            all.entries[1].title
        );

        let att = read_activity("s1", "claude", &path, ActivityFilter::Attention);
        assert_eq!(att.entries.len(), 2);
        let files = read_activity("s1", "claude", &path, ActivityFilter::Files);
        assert_eq!(files.entries.len(), 1);
        assert_eq!(files.entries[0].kind, ActivityKind::Read);
    }

    #[test]
    fn codex_rollout_parses_items_and_call_pairs() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("codex.jsonl");
        let lines = [
            r#"{"type":"event_msg","timestamp":"2026-12-10T10:00:01Z","payload":{"type":"item_completed","item":{"type":"CommandExecution","command":["/bin/bash","-lc","cd /w && rm -rf build"],"exit_code":1,"duration_ms":300,"aggregated_output":"permission denied"}}}"#,
            r#"{"type":"event_msg","timestamp":"2026-12-10T10:00:02Z","payload":{"type":"item_completed","item":{"type":"FileChange","changes":{"src/main.rs":{}},"status":"completed"}}}"#,
        ]
        .join("\n");
        std::fs::write(&path, format!("{lines}\n")).unwrap();

        let xray = read_activity("s2", "codex", &path, ActivityFilter::All);
        assert!(xray.available);
        assert_eq!(xray.counts.commands, 1);
        assert_eq!(xray.counts.edits, 1);
        assert_eq!(xray.counts.failures, 1);
        assert_eq!(xray.counts.risky, 1);
        assert_eq!(xray.entries[0].kind, ActivityKind::Edit);
        assert_eq!(xray.entries[1].title, "rm -rf build");
        assert!(xray.entries[1].risky && xray.entries[1].failed);
    }

    #[test]
    fn agy_transcript_pairs_tool_calls_with_generic_results() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("agy.jsonl");
        let lines = [
            r#"{"step_index":1,"type":"PLANNER_RESPONSE","created_at":"2026-12-10T10:00:00Z","content":"Running tests","tool_calls":[{"name":"edit_file","args":{"Path":"src/a.rs"}},{"name":"run_command","args":{"CommandLine":"cd /w && cargo test"}}]}"#,
            r#"{"step_index":2,"type":"GENERIC","created_at":"2026-12-10T10:00:01Z","content":"Edited src/a.rs"}"#,
            r#"{"step_index":3,"type":"GENERIC","created_at":"2026-12-10T10:00:03Z","content":"Command exited with code 1\nerror[E0425]"}"#,
        ]
        .join("\n");
        std::fs::write(&path, format!("{lines}\n")).unwrap();

        let xray = read_activity("s3", "agy", &path, ActivityFilter::All);
        assert!(xray.available);
        assert_eq!(xray.counts.edits, 1);
        assert_eq!(xray.counts.commands, 1);
        assert_eq!(xray.counts.failures, 1);
        assert_eq!(xray.entries[0].title, "cargo test");
        assert!(xray.entries[0].failed);
        assert_eq!(xray.entries[0].duration_ms, Some(3000));
        assert_eq!(xray.entries[1].kind, ActivityKind::Edit);
        assert!(!xray.entries[1].failed);
    }

    #[test]
    fn claude_subagent_transcripts_merge_chronologically_with_risk_and_failure() {
        let dir = tempfile::tempdir().unwrap();
        let parent = dir.path().join("conv-123.jsonl");
        let sub_dir = dir.path().join("conv-123").join("subagents");
        std::fs::create_dir_all(&sub_dir).unwrap();

        std::fs::write(
            &parent,
            concat!(
                r#"{"type":"assistant","timestamp":"2026-12-10T10:00:00Z","message":{"content":[{"type":"tool_use","id":"p1","name":"Agent","input":{"description":"Run audit","subagent_type":"Explore"}}]}}"#,
                "\n",
                r#"{"type":"user","timestamp":"2026-12-10T10:00:10Z","message":{"content":[{"type":"tool_result","tool_use_id":"p1","content":"audit complete"}]}}"#,
                "\n"
            ),
        )
        .unwrap();

        std::fs::write(
            sub_dir.join("agent-a1b2.jsonl"),
            concat!(
                r#"{"type":"assistant","isSidechain":true,"agentType":"Explore","timestamp":"2026-12-10T10:00:03Z","message":{"content":[{"type":"tool_use","id":"s1","name":"Bash","input":{"command":"cd /repo && git push --force origin main"}}]}}"#,
                "\n",
                r#"{"type":"user","isSidechain":true,"timestamp":"2026-12-10T10:00:04Z","message":{"content":[{"type":"tool_result","tool_use_id":"s1","is_error":true,"content":"rejected\nExit code 1"}]}}"#,
                "\n"
            ),
        )
        .unwrap();

        let all = read_activity("s1", "claude", &parent, ActivityFilter::All);
        assert_eq!(all.counts.subagent_steps, 1);
        assert_eq!(all.counts.risky, 1);
        assert_eq!(all.counts.failures, 1);
        assert_eq!(all.entries.len(), 2);
        // Subagent ran at 10:00:03, parent spawn at 10:00:00 → newest first has subagent first!
        assert_eq!(all.entries[0].subagent.as_deref(), Some("Explore"));
        assert!(all.entries[0].risky && all.entries[0].failed);
        assert_eq!(all.entries[0].title, "git push --force origin main");
        assert!(all.entries[1].subagent.is_none());

        let att = read_activity("s1", "claude", &parent, ActivityFilter::Attention);
        assert_eq!(att.entries.len(), 1);
        assert_eq!(att.entries[0].subagent.as_deref(), Some("Explore"));
    }

    #[test]
    fn agy_subagent_transcripts_merge_and_reject_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let brain = dir.path().join("brain");
        let parent_log = brain
            .join("aaaa1111-2222-3333-4444-555566667777")
            .join(".system_generated")
            .join("logs");
        let sub_id = "bbbb1111-2222-3333-4444-555566667777";
        let sub_log = brain.join(sub_id).join(".system_generated").join("logs");
        std::fs::create_dir_all(&parent_log).unwrap();
        std::fs::create_dir_all(&sub_log).unwrap();

        let parent_path = parent_log.join("transcript_full.jsonl");
        let parent_body = format!(
            concat!(
                "{{\"step_index\":1,\"type\":\"PLANNER_RESPONSE\",\"created_at\":\"2026-12-10T10:00:00Z\",\"tool_calls\":[{{\"name\":\"invoke_subagent\",\"args\":{{\"Role\":\"Wave 1 Builder\"}}}},{{\"name\":\"invoke_subagent\",\"args\":{{\"Role\":\"Evil\"}}}}]}}\n",
                "{{\"step_index\":2,\"type\":\"GENERIC\",\"created_at\":\"2026-12-10T10:00:01Z\",\"content\":\"{{\\\"conversationId\\\":\\\"{}\\\"}}\"}}\n",
                "{{\"step_index\":3,\"type\":\"GENERIC\",\"created_at\":\"2026-12-10T10:00:01Z\",\"content\":\"{{\\\"conversationId\\\":\\\"../../etc/passwd\\\"}}\"}}\n"
            ),
            sub_id
        );
        std::fs::write(&parent_path, parent_body).unwrap();

        let sub_path = sub_log.join("transcript_full.jsonl");
        std::fs::write(
            &sub_path,
            concat!(
                r#"{"step_index":1,"type":"PLANNER_RESPONSE","created_at":"2026-12-10T10:00:05Z","tool_calls":[{"name":"run_command","args":{"CommandLine":"cd /w && cargo test"}}]}"#,
                "\n",
                r#"{"step_index":2,"type":"GENERIC","created_at":"2026-12-10T10:00:06Z","content":"ok"}"#,
                "\n"
            ),
        )
        .unwrap();

        let all = read_activity("s3", "agy", &parent_path, ActivityFilter::All);
        assert_eq!(all.counts.subagent_steps, 1);
        assert_eq!(all.counts.commands, 1);
        assert_eq!(all.entries[0].subagent.as_deref(), Some("Wave 1 Builder"));
        assert_eq!(all.entries[0].title, "cargo test");
    }
}
