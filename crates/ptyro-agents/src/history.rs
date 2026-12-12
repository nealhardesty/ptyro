//! Reading an agent's transcript as the conversation copy mode shows (SPEC §5.4a): every
//! user turn, the agent's text, each tool call paired with its result. Unlike the knowledge
//! base's reader (`crate::transcript`), tool results are kept; thinking never is, nor the lines
//! that are not conversation. Nothing read here is stored.
//!
//! What counts as the user's words, a slash command, a compaction's summary and a tool's title
//! is the knowledge base reader's own helpers, so the two never disagree.
//!
//! A [`HistoryReader`] is fed the file from where it last stopped, so the daemon can keep one
//! per session and read only what was added. Pure, and it never panics, whatever the bytes.
//! Feeding a file in any number of pieces gives the same entries as feeding it whole.

use std::collections::{HashMap, VecDeque};

use ptyro_core::conversation::{Entry, Said, Shown, Tool};
use serde_json::Value;

use crate::transcript::{
    any_tag, between, claude_typed, codex_call, codex_item, compact_summary, lines, stamp, telling,
    tool_title,
};

/// The most of one tool's result kept: its head and its tail, with a line saying how much was
/// left out between them.
pub const OUTPUT_CAP: usize = 256 << 10;

/// Which agent wrote the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HistoryFormat {
    Claude,
    Codex,
    Agy,
}

/// A conversation read so far.
#[derive(Debug, Clone)]
pub struct HistoryReader {
    format: HistoryFormat,
    entries: Vec<Entry>,
    /// Where the complete lines end: the next `feed`'s `from`.
    to: u64,
    /// Tool calls waiting for their result, by the call's id (Claude's `tool_use.id`, Codex's
    /// `call_id`).
    pending: HashMap<String, Pending>,
    /// Antigravity's calls waiting for their result, in order: its results don't name them.
    queue: VecDeque<Pending>,
    /// Claude: the user's `!` command waiting for its output.
    bash: Option<usize>,
    /// Claude: the message the last entry's text came from, so that message's next text block
    /// joins it.
    message: Option<String>,
    /// Codex: the entries made from `response_item` calls, dropped once an `item_completed`
    /// event says what really ran (as the knowledge base's reader does).
    calls: Vec<usize>,
    /// Codex: an item said what ran; calls are no longer read.
    items: bool,
}

/// A tool call whose result has not been read yet.
#[derive(Debug, Clone)]
struct Pending {
    /// Its entry.
    at: usize,
    kind: Kind,
}

/// How a call's result is shown.
#[derive(Debug, Clone)]
enum Kind {
    /// Its text.
    Plain,
    /// A file read: how many lines.
    Read,
    /// A file change: the diff the call's input describes, for when the result has none.
    Diff(String),
}

impl HistoryReader {
    pub fn new(format: HistoryFormat) -> Self {
        Self {
            format,
            entries: Vec::new(),
            to: 0,
            pending: HashMap::new(),
            queue: VecDeque::new(),
            bash: None,
            message: None,
            calls: Vec::new(),
            items: false,
        }
    }

    pub fn format(&self) -> HistoryFormat {
        self.format
    }

    /// Read `bytes`, the file from offset `from` (the last `to()`; 0 at the start). A last line
    /// with no newline yet is left for the next feed; a line over
    /// [`MAX_LINE`](crate::transcript::MAX_LINE) is passed over.
    ///
    /// `from == 0` after something was read means the file was replaced: the reader starts over.
    /// Any other `from` is taken as where the file goes on (the daemon always passes `to()`, or
    /// starts a new reader).
    pub fn feed(&mut self, bytes: &[u8], from: u64) {
        if from == 0 && self.to != 0 {
            *self = Self::new(self.format);
        }
        let format = self.format;
        let to = lines(bytes, from, |line, _| match format {
            HistoryFormat::Claude => self.claude(line),
            HistoryFormat::Codex => self.codex(line),
            HistoryFormat::Agy => self.agy(line),
        });
        self.to = to;
    }

    /// Where the complete lines end.
    pub fn to(&self) -> u64 {
        self.to
    }

    /// What was said, in order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    fn push(&mut self, at_ms: u64, said: Said) -> usize {
        self.message = None;
        self.entries.push(Entry { at_ms, said });
        self.entries.len() - 1
    }

    /// Push text that says something (trimmed; nothing when it is empty).
    fn say(&mut self, at_ms: u64, text: &str, said: fn(String) -> Said) {
        let text = text.trim();
        if !text.is_empty() {
            self.push(at_ms, said(text.to_owned()));
        }
    }

    fn tool(&mut self, at_ms: u64, name: &str, title: String) -> usize {
        // The knowledge base's title names the tool (`Bash: cargo test`); the conversation
        // shows the name beside it (`● Bash(cargo test)`), so only the input is kept here.
        let title = match title.strip_prefix(name).and_then(|t| t.strip_prefix(": ")) {
            Some(input) => input.to_owned(),
            None if title == name => String::new(),
            None => title,
        };
        let tool = Tool { name: name.to_owned(), title, shown: Shown::Nothing, error: false };
        self.push(at_ms, Said::Tool(tool))
    }

    /// Give the call at `at` what its result showed.
    fn show(&mut self, at: usize, shown: Shown, error: bool) {
        if let Some(Entry { said: Said::Tool(tool), .. }) = self.entries.get_mut(at) {
            tool.shown = shown;
            tool.error = error;
        }
    }

    // ── Claude Code ─────────────────────────────────────────────────────────────────────────

    /// A line of a Claude Code transcript: only `user` and `assistant` lines, as the knowledge
    /// base's reader takes them (side chains, `isMeta` and API errors left out), and with them
    /// each `tool_result` for its call.
    fn claude(&mut self, line: &str) {
        #[derive(serde::Deserialize)]
        struct Head<'a> {
            #[serde(rename = "type", borrow)]
            kind: Option<std::borrow::Cow<'a, str>>,
        }
        let Ok(head) = serde_json::from_str::<Head<'_>>(line) else { return };
        let kind = head.kind.unwrap_or_default();
        if kind != "user" && kind != "assistant" {
            return;
        }
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        if !v["uuid"].as_str().is_some_and(|u| !u.is_empty())
            || v["isSidechain"] == true
            || v["isMeta"] == true
            || v["isApiErrorMessage"] == true
        {
            return;
        }
        let at = stamp(&v);
        let content = &v["message"]["content"];
        if kind == "user" {
            if v["isCompactSummary"] == true {
                let text = compact_summary(content.as_str().unwrap_or(""));
                return self.say(at, text, Said::Summary);
            }
            return match content {
                Value::String(s) => self.claude_string(at, s),
                Value::Array(blocks) => {
                    let results: Vec<&Value> =
                        blocks.iter().filter(|b| b["type"] == "tool_result").collect();
                    // (The line's `toolUseResult` is its one result's.)
                    let extra = (results.len() == 1).then_some(&v["toolUseResult"]);
                    for r in results {
                        self.claude_result(r, extra.unwrap_or(&Value::Null));
                    }
                    let typed: Vec<String> = blocks
                        .iter()
                        .filter(|b| b["type"] == "text")
                        .filter_map(|b| claude_typed(b["text"].as_str()?))
                        .collect();
                    self.say(at, &typed.join("\n"), Said::User);
                }
                _ => {}
            };
        }
        let message = v["message"]["id"].as_str().filter(|m| !m.is_empty());
        for b in content.as_array().into_iter().flatten() {
            match b["type"].as_str() {
                Some("text") => {
                    let text = b["text"].as_str().unwrap_or("").trim();
                    if text.is_empty() {
                        continue;
                    }
                    let same = message.is_some() && self.message.as_deref() == message;
                    if same
                        && let Some(Entry { said: Said::Assistant(prev), .. }) =
                            self.entries.last_mut()
                    {
                        prev.push_str("\n\n");
                        prev.push_str(text);
                        continue;
                    }
                    self.push(at, Said::Assistant(text.to_owned()));
                    self.message = message.map(str::to_owned);
                }
                Some("tool_use") => {
                    let name = b["name"].as_str().unwrap_or("tool");
                    // (It only loads another tool.)
                    if name == "ToolSearch" {
                        continue;
                    }
                    let input = &b["input"];
                    let kind = match name {
                        "Read" => Kind::Read,
                        "Edit" | "MultiEdit" | "Write" | "NotebookEdit" => {
                            Kind::Diff(claude_diff(name, input))
                        }
                        _ => Kind::Plain,
                    };
                    let at = self.tool(at, name, tool_title(name, input));
                    if let Some(id) = b["id"].as_str() {
                        self.pending.insert(id.to_owned(), Pending { at, kind });
                    }
                }
                _ => {}
            }
        }
    }

    /// A `user` line's string: the user's words, a slash command, or a `!` command and its
    /// output (`<bash-input>`, then `<bash-stdout>…<bash-stderr>…`).
    fn claude_string(&mut self, at: u64, s: &str) {
        let t = s.trim_start();
        if t.starts_with("<bash-input>") {
            let command = between(t, "<bash-input>", "</bash-input>").unwrap_or("");
            let i = self.tool(at, "!", telling(command));
            self.bash = Some(i);
        } else if t.starts_with("<bash-stdout>") || t.starts_with("<bash-stderr>") {
            let Some(i) = self.bash.take() else { return };
            let parts = [("<bash-stdout>", "</bash-stdout>"), ("<bash-stderr>", "</bash-stderr>")];
            let out: Vec<&str> = parts
                .iter()
                .filter_map(|(open, close)| between(t, open, close))
                .map(|s| s.trim_end())
                .filter(|s| !s.trim().is_empty())
                .collect();
            self.show(i, output(&out.join("\n")), false);
        } else if let Some(typed) = claude_typed(s) {
            self.say(at, &typed, Said::User);
        }
    }

    /// A `tool_result` block, with the line's `toolUseResult` when it is this result's.
    fn claude_result(&mut self, block: &Value, extra: &Value) {
        let Some(p) = block["tool_use_id"].as_str().and_then(|id| self.pending.remove(id)) else {
            return;
        };
        let (text, image) = result_text(&block["content"]);
        let error = block["is_error"] == true;
        let shown = match p.kind {
            _ if error => output(&text),
            _ if image => Shown::Image,
            Kind::Read => {
                let n = extra["file"]["numLines"].as_u64().and_then(|n| usize::try_from(n).ok());
                Shown::Read { lines: n.unwrap_or_else(|| text.lines().count()) }
            }
            Kind::Diff(planned) => match structured_patch(extra) {
                Some(diff) => Shown::Diff(cap(&diff, "@@ ")),
                None if !planned.is_empty() => Shown::Diff(planned),
                None => output(&text),
            },
            Kind::Plain => output(&text),
        };
        self.show(p.at, shown, error);
    }

    // ── Codex ───────────────────────────────────────────────────────────────────────────────

    /// A line of a Codex rollout. Tools as the knowledge base's reader takes them: the
    /// `item_completed` events, which carry their result; or, in a rollout with none, the
    /// `response_item` calls, each paired with its `*_output` by `call_id`.
    fn codex(&mut self, line: &str) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        let p = &v["payload"];
        let at = stamp(&v);
        match (v["type"].as_str().unwrap_or(""), p["type"].as_str().unwrap_or("")) {
            ("response_item", "message") => {
                let kinds = p["internal_chat_message_metadata_passthrough"]["content_item_kinds"]
                    .as_array();
                let texts: Vec<&str> = p["content"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|b| b["text"].as_str())
                    .filter(|s| !s.trim().is_empty())
                    .collect();
                let text = texts.join("\n");
                let typed = match kinds {
                    Some(k) => k.iter().any(|x| x == "user.text"),
                    None => !any_tag(&text) && !text.starts_with("# AGENTS.md"),
                };
                match p["role"].as_str() {
                    Some("user") if typed => self.say(at, &text, Said::User),
                    Some("assistant") => self.say(at, &text, Said::Assistant),
                    _ => {}
                }
            }
            ("event_msg", "item_completed") => {
                let item = &p["item"];
                let Some((name, title)) = codex_item(item) else { return };
                self.drop_calls();
                let (shown, error) = codex_item_shown(item);
                let i = self.tool(at, &name, title);
                self.show(i, shown, error);
            }
            (
                "response_item",
                kind @ ("function_call" | "custom_tool_call" | "local_shell_call"
                | "web_search_call"),
            ) => {
                if self.items {
                    return;
                }
                let Some(call) = codex_call(kind, p) else { return };
                let kind = match call.patch {
                    Some(patch) => Kind::Diff(cap(&patch_diff(patch), "@@ ")),
                    None => Kind::Plain,
                };
                let i = self.tool(at, call.name, call.title);
                self.calls.push(i);
                let id = p["call_id"].as_str().or(p["id"].as_str());
                if let Some(id) = id {
                    self.pending.insert(id.to_owned(), Pending { at: i, kind });
                }
            }
            ("response_item", kind) if kind.ends_with("_call_output") => {
                let Some(pending) = p["call_id"].as_str().and_then(|id| self.pending.remove(id))
                else {
                    return;
                };
                let (text, image, error) = codex_output(p);
                let shown = match pending.kind {
                    _ if error => output(&text),
                    _ if image => Shown::Image,
                    Kind::Diff(diff) if !diff.is_empty() => Shown::Diff(diff),
                    _ => output(&text),
                };
                self.show(pending.at, shown, error);
            }
            _ => {}
        }
    }

    /// The first item that says what ran: the calls read so far go (they are the same tools,
    /// less telling).
    fn drop_calls(&mut self) {
        if self.items {
            return;
        }
        self.items = true;
        self.pending.clear();
        let calls = std::mem::take(&mut self.calls);
        let mut i = 0;
        self.entries.retain(|_| {
            i += 1;
            !calls.contains(&(i - 1))
        });
    }

    // ── Antigravity ─────────────────────────────────────────────────────────────────────────

    /// A step of an Antigravity transcript: `USER_INPUT` and `PLANNER_RESPONSE` as the
    /// knowledge base's reader takes them; a `GENERIC` step is the result of the oldest call
    /// still waiting for one.
    fn agy(&mut self, line: &str) {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return };
        let at = v["created_at"].as_str().and_then(crate::transcript::iso_ms).unwrap_or(0);
        let content = v["content"].as_str().unwrap_or("");
        match v["type"].as_str() {
            Some("USER_INPUT") => {
                self.queue.clear();
                let typed = match between(content, "<USER_REQUEST>", "</USER_REQUEST>") {
                    Some(r) => r,
                    None if any_tag(content) => return,
                    None => content,
                };
                self.say(at, typed, Said::User);
            }
            Some("PLANNER_RESPONSE") => {
                self.queue.clear();
                self.say(at, content, Said::Assistant);
                for call in v["tool_calls"].as_array().into_iter().flatten() {
                    let name = call["name"].as_str().unwrap_or("tool");
                    let title = crate::agy::tool_title(name, &call["args"]);
                    let kind = match name {
                        "view_file" | "read_file" => Kind::Read,
                        _ => Kind::Plain,
                    };
                    let at = self.tool(at, name, title);
                    self.queue.push_back(Pending { at, kind });
                }
            }
            Some("GENERIC") => {
                let Some(p) = self.queue.pop_front() else { return };
                let error = v["status"] == "ERROR"
                    || v["error"].as_str().is_some_and(|e| !e.trim().is_empty())
                    || v["error"].as_object().is_some_and(|e| !e.is_empty())
                    || exit_code(content).is_some_and(|c| c != 0);
                let text = match v["error"].as_str() {
                    Some(e) if content.trim().is_empty() => e,
                    _ => content,
                };
                let shown = match p.kind {
                    Kind::Read if !error => Shown::Read { lines: text.lines().count() },
                    _ => output(text),
                };
                self.show(p.at, shown, error);
            }
            _ => {}
        }
    }
}

/// A result's text: itself, or nothing when it is empty.
fn output(text: &str) -> Shown {
    let text = text.trim_end();
    if text.trim().is_empty() { Shown::Nothing } else { Shown::Output(cap(text, "")) }
}

/// `s` at most [`OUTPUT_CAP`] long: its head and its tail, and between them a line
/// (`prefix` first) saying how much was left out.
fn cap(s: &str, prefix: &str) -> String {
    if s.len() <= OUTPUT_CAP {
        return s.to_owned();
    }
    let mut head = OUTPUT_CAP / 2;
    while !s.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = s.len() - OUTPUT_CAP / 2;
    while !s.is_char_boundary(tail) {
        tail += 1;
    }
    let (h, t) = (s[..head].trim_end_matches('\n'), s[tail..].trim_start_matches('\n'));
    format!("{h}\n{prefix}… {} bytes left out …\n{t}", tail - head)
}

/// A result's content (a string, or blocks) as text, and whether it holds an image.
fn result_text(content: &Value) -> (String, bool) {
    match content {
        Value::String(s) => (s.clone(), false),
        Value::Array(blocks) => {
            let texts: Vec<&str> = blocks
                .iter()
                .filter(|b| {
                    matches!(b["type"].as_str(), Some("text" | "input_text" | "output_text"))
                })
                .filter_map(|b| b["text"].as_str())
                .collect();
            let image =
                blocks.iter().any(|b| matches!(b["type"].as_str(), Some("image" | "input_image")));
            (texts.join("\n"), image)
        }
        _ => (String::new(), false),
    }
}

/// Every line of `s`, each starting with `mark`.
fn marked(out: &mut String, s: &str, mark: char) {
    for line in s.lines() {
        out.push(mark);
        out.push_str(line);
        out.push('\n');
    }
}

/// What a Claude Code edit's input says it changes, as diff lines.
fn claude_diff(name: &str, input: &Value) -> String {
    let text = |k: &str| input[k].as_str().unwrap_or("");
    let mut out = String::new();
    match name {
        "Edit" => {
            marked(&mut out, text("old_string"), '-');
            marked(&mut out, text("new_string"), '+');
        }
        "MultiEdit" => {
            for (n, e) in input["edits"].as_array().into_iter().flatten().enumerate() {
                if n > 0 {
                    out.push_str("@@\n");
                }
                marked(&mut out, e["old_string"].as_str().unwrap_or(""), '-');
                marked(&mut out, e["new_string"].as_str().unwrap_or(""), '+');
            }
        }
        "Write" => marked(&mut out, text("content"), '+'),
        "NotebookEdit" => marked(&mut out, text("new_source"), '+'),
        _ => {}
    }
    cap(out.trim_end_matches('\n'), "@@ ")
}

/// Claude Code's own diff of an edit (`toolUseResult.structuredPatch`: hunks of lines already
/// marked `+`, `-` or ` `), each hunk under its `@@ -a,b +c,d @@` line.
fn structured_patch(extra: &Value) -> Option<String> {
    let hunks = extra["structuredPatch"].as_array().filter(|h| !h.is_empty())?;
    let n = |h: &Value, k: &str| h[k].as_u64().unwrap_or(0);
    let mut out = String::new();
    for h in hunks {
        out.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            n(h, "oldStart"),
            n(h, "oldLines"),
            n(h, "newStart"),
            n(h, "newLines")
        ));
        for line in h["lines"].as_array().into_iter().flatten().filter_map(Value::as_str) {
            out.push_str(line);
            out.push('\n');
        }
    }
    Some(out.trim_end_matches('\n').to_owned())
}

/// An `apply_patch` patch's hunks as diff lines; with more than one file, an `@@ <path>` line
/// opens each.
fn patch_diff(patch: &str) -> String {
    const FILE: [&str; 3] = ["*** Add File: ", "*** Update File: ", "*** Delete File: "];
    let several = crate::transcript::patch_files(patch).len() > 1;
    let mut out = String::new();
    for line in patch.lines() {
        if let Some(path) = FILE.iter().find_map(|p| line.strip_prefix(p)) {
            if several {
                out.push_str("@@ ");
                out.push_str(path.trim());
                out.push('\n');
            }
        } else if line.starts_with(['+', '-', ' ']) || line.starts_with("@@") {
            out.push_str(line);
            out.push('\n');
        }
    }
    out.trim_end_matches('\n').to_owned()
}

/// A finished Codex item's result, and whether it failed.
fn codex_item_shown(item: &Value) -> (Shown, bool) {
    let failed = matches!(item["status"].as_str(), Some("failed" | "declined"));
    match item["type"].as_str() {
        Some("CommandExecution") => {
            let code = item["exit_code"].as_i64();
            let error = failed || code.is_some_and(|c| c != 0);
            (output(item["aggregated_output"].as_str().unwrap_or("")), error)
        }
        Some("FileChange") => {
            if failed {
                let err = item["stderr"].as_str().filter(|s| !s.trim().is_empty());
                return (output(err.or(item["stdout"].as_str()).unwrap_or("")), true);
            }
            let diff = file_change_diff(item);
            if diff.is_empty() {
                (output(item["stdout"].as_str().unwrap_or("")), false)
            } else {
                (Shown::Diff(cap(&diff, "@@ ")), false)
            }
        }
        Some("McpToolCall") => {
            let result = &item["result"];
            let result = if result["Ok"].is_object() { &result["Ok"] } else { result };
            let err = item["error"]["message"]
                .as_str()
                .or(item["error"].as_str())
                .or(result["Err"].as_str());
            let error = failed || err.is_some() || result["isError"] == true;
            if let Some(err) = err {
                return (output(err), true);
            }
            let (text, image) = result_text(&result["content"]);
            (if image && !error { Shown::Image } else { output(&text) }, error)
        }
        _ => (Shown::Nothing, failed),
    }
}

/// A `FileChange` item's `changes` (path → `{type: add|delete|update, content | unified_diff}`)
/// as diff lines; with more than one file, an `@@ <path>` line opens each.
fn file_change_diff(item: &Value) -> String {
    let Some(changes) = item["changes"].as_object() else { return String::new() };
    let mut out = String::new();
    for (path, change) in changes {
        if changes.len() > 1 {
            out.push_str("@@ ");
            out.push_str(path);
            out.push('\n');
        }
        let content = change["content"].as_str().unwrap_or("");
        match change["type"].as_str() {
            Some("add") => marked(&mut out, content, '+'),
            Some("delete") => marked(&mut out, content, '-'),
            _ => {
                let diff = change["unified_diff"].as_str().unwrap_or("");
                for line in diff.lines() {
                    if line.starts_with("--- ") || line.starts_with("+++ ") {
                        continue;
                    }
                    if line.starts_with(['+', '-', ' ']) || line.starts_with("@@") {
                        out.push_str(line);
                        out.push('\n');
                    }
                }
            }
        }
    }
    out.trim_end_matches('\n').to_owned()
}

/// A Codex `*_call_output`'s text, whether it holds an image, and whether it says it failed.
/// A function's output may be a string, a JSON string `{output, metadata: {exit_code}}`
/// (older Codex), or content blocks.
fn codex_output(p: &Value) -> (String, bool, bool) {
    let out = &p["output"];
    let failed = |v: &Value| {
        v["success"] == false
            || v["metadata"]["exit_code"].as_i64().is_some_and(|c| c != 0)
            || v["exit_code"].as_i64().is_some_and(|c| c != 0)
    };
    match out {
        Value::String(s) => match serde_json::from_str::<Value>(s) {
            Ok(v @ Value::Object(_)) if v["output"].is_string() => {
                (v["output"].as_str().unwrap_or("").to_owned(), false, failed(&v))
            }
            _ => (s.clone(), false, p["success"] == false),
        },
        Value::Array(_) => {
            let (text, image) = result_text(out);
            (text, image, p["success"] == false)
        }
        Value::Object(_) => {
            let (text, image) = match &out["content"] {
                c @ (Value::Array(_) | Value::String(_)) => result_text(c),
                _ => (out["output"].as_str().unwrap_or("").to_owned(), false),
            };
            (text, image, failed(out) || p["success"] == false)
        }
        _ => (String::new(), false, p["success"] == false),
    }
}

/// The code in Antigravity's "Command exited with code N." line.
fn exit_code(content: &str) -> Option<i64> {
    let rest = content.split_once("exited with code ")?.1;
    let rest = rest.trim_start_matches('`');
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit() || *c == '-').collect();
    digits.parse().ok()
}

#[cfg(test)]
mod tests;
