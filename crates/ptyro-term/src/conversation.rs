//! Drawing an agent's conversation as a scrollback document (SPEC §5.4a): copy mode, the web's
//! scrollback and `read --scrollback` show it above the live screen, so every copy-mode key
//! (motions, `/`, `y`, the prompt jumps) works on it unchanged.
//!
//! What you typed is a bold `❯` row flagged `prompt` (so `[`/`]` jump between your turns), the
//! agent's text a `●` paragraph with light Markdown, each tool call `● Name(title)` with its
//! result under `⎿`. Colours are palette indices, so the viewer's theme applies. Widths come from
//! `unicode-width`, as in the emulator, so a row never covers more than the wrap width.

use std::collections::HashMap;

use ptyro_core::TermSize;
use ptyro_core::cache::DEFAULT_STYLE;
use ptyro_core::conversation::{Entry, Said, Shown, Tool};
use ptyro_core::screen::{
    Color, RowUpdate, Run, ScrollbackDoc, ScrollbackSource, Style, StyleDef, StyleFlags,
};
use unicode_width::UnicodeWidthChar;

use crate::emulator::MAX_COMBINING;
use crate::frame::{DEF_COST, FRAME_BUDGET, StyleTable, runs_cost};

/// How to draw it.
#[derive(Debug, Clone)]
pub struct Look {
    /// The width to wrap at (the session's columns; 0 means the screen's).
    pub cols: u16,
    /// The local time's offset from UTC, in seconds (a prompt's time is shown local).
    pub utc_offset_s: i32,
    /// Every entry, ignoring the size budget (copy mode's `gg` at the top).
    pub deep: bool,
    /// `Conversation`, or `Stored` when the entries came from the knowledge base.
    pub source: ScrollbackSource,
}

const RED: Color = Color::Indexed { i: 1 };
const GREEN: Color = Color::Indexed { i: 2 };
const BLUE: Color = Color::Indexed { i: 4 };
const CYAN: Color = Color::Indexed { i: 6 };

const fn style(fg: Color, flags: u16) -> Style {
    Style { fg, bg: Color::Default, ul: None, flags: StyleFlags(flags) }
}

const PLAIN: Style = style(Color::Default, 0);
const BOLD: Style = style(Color::Default, StyleFlags::BOLD);
const DIM: Style = style(Color::Default, StyleFlags::DIM);
const DIM_ITALIC: Style = style(Color::Default, StyleFlags::DIM | StyleFlags::ITALIC);
/// What you typed.
const USER: Style = style(BLUE, StyleFlags::BOLD);
/// Inline code and code blocks in the agent's text.
const CODE: Style = style(CYAN, 0);
const ADDED: Style = style(GREEN, 0);
const REMOVED: Style = style(RED, 0);
const HUNK: Style = style(CYAN, StyleFlags::DIM);
const ERROR: Style = style(RED, 0);

/// A tool's output over this many lines shows its first [`HEAD`] and last [`TAIL`].
const MAX_OUTPUT_LINES: usize = 200;
const HEAD: usize = 150;
const TAIL: usize = 50;
/// A tool's output line longer than this many rows is cut, ending in `…`.
const LINE_ROWS: usize = 4;
/// Below this width the bullets, prefixes and indents are left out: the text needs the room.
const DECOR_COLS: usize = 8;
const TAB: usize = 4;

/// The conversation's rows, then a rule, then `screen` (the session's live screen as
/// `frame::scrollback_doc(emu, 0)` gives it; any history rows it has are left out). `history`
/// counts every row above the screen; the cursor and the size stay the screen's. The text wraps
/// at `look.cols`, which is normally the screen's width.
///
/// Unless `look.deep`, the oldest entries (whole ones) are left out to keep the document within
/// a frame, and a row at the top says how many.
pub fn conversation_doc(entries: &[Entry], screen: &ScrollbackDoc, look: &Look) -> ScrollbackDoc {
    let cols = if look.cols == 0 { screen.size.cols } else { look.cols };
    let cols = usize::from(cols.clamp(TermSize::MIN.cols, TermSize::MAX.cols));
    let mut table = StyleTable::default();
    let mut styles = Vec::new();

    // The screen always goes in.
    let ids: HashMap<u32, u32> =
        screen.styles.iter().map(|d| (d.id, table.id(d.style, &mut styles))).collect();
    let from = (screen.history as usize).min(screen.rows.len());
    let screen_rows: Vec<RowUpdate> = screen.rows[from..]
        .iter()
        .map(|r| RowUpdate {
            y: r.y,
            runs: r
                .runs
                .iter()
                .map(|run| Run {
                    style: ids.get(&run.style).copied().unwrap_or(DEFAULT_STYLE),
                    ..run.clone()
                })
                .collect(),
            wrapped: r.wrapped,
            prompt: r.prompt,
        })
        .collect();
    let rule = Row::plain(rule(cols)).update(&mut table, &mut styles);
    let mut cost: usize = screen_rows.iter().map(|r| runs_cost(&r.runs)).sum::<usize>()
        + runs_cost(&rule.runs)
        + styles.len() * DEF_COST;

    // Newest first, so the budget drops the oldest entries.
    let mut kept: Vec<Vec<RowUpdate>> = Vec::new();
    for e in entries.iter().rev() {
        let mut rows = Rows::new(cols);
        rows.entry(e, look.utc_offset_s);
        let defs = styles.len();
        let rows: Vec<RowUpdate> =
            rows.rows.into_iter().map(|r| r.update(&mut table, &mut styles)).collect();
        cost += rows.iter().map(|r| runs_cost(&r.runs)).sum::<usize>()
            + (styles.len() - defs) * DEF_COST;
        if !look.deep && cost > FRAME_BUDGET {
            break;
        }
        kept.push(rows);
    }

    let mut top = Rows::new(cols);
    let dropped = entries.len() - kept.len();
    if dropped > 0 {
        let what = if dropped == 1 { "entry" } else { "entries" };
        top.notice(&format!("… {dropped} earlier {what} — gg at the top shows them all"));
    } else if entries.is_empty() {
        top.notice("No conversation yet");
    }
    let mut rows: Vec<RowUpdate> =
        top.rows.into_iter().map(|r| r.update(&mut table, &mut styles)).collect();
    rows.extend(kept.into_iter().rev().flatten());
    rows.push(RowUpdate { y: 0, runs: Vec::new(), wrapped: false, prompt: false });
    rows.push(rule);
    let history = rows.len() as u32;
    rows.extend(screen_rows);
    ScrollbackDoc {
        size: screen.size,
        history,
        rows,
        styles,
        cursor: screen.cursor,
        source: look.source,
    }
}

/// One cell: a character with the zero-width ones combined with it.
#[derive(Debug, Clone)]
struct Glyph {
    c: char,
    marks: Vec<char>,
    wide: bool,
    style: Style,
}

impl Glyph {
    fn new(c: char, style: Style) -> Self {
        Self { c, marks: Vec::new(), wide: false, style }
    }

    fn width(&self) -> usize {
        if self.wide { 2 } else { 1 }
    }
}

type Line = Vec<Glyph>;

fn width(line: &[Glyph]) -> usize {
    line.iter().map(Glyph::width).sum()
}

/// Appends `text` to `line` as one line: control characters dropped (a newline becomes a
/// space), tabs expanded, zero-width characters combined with the cell before them.
fn push(line: &mut Line, text: &str, style: Style) {
    // Only tabs need the column; measuring every time would be quadratic over a line's spans.
    let mut col = if text.contains('\t') { width(line) } else { 0 };
    for c in text.chars() {
        match c {
            '\t' => {
                let n = TAB - col % TAB;
                line.extend(std::iter::repeat_n(Glyph::new(' ', style), n));
                col += n;
            }
            '\n' => {
                line.push(Glyph::new(' ', style));
                col += 1;
            }
            c if c.is_control() => {}
            c => match c.width() {
                Some(w @ 1..) => {
                    line.push(Glyph { wide: w > 1, ..Glyph::new(c, style) });
                    col += w.min(2);
                }
                _ => {
                    if let Some(g) = line.last_mut()
                        && g.marks.len() < MAX_COMBINING
                    {
                        g.marks.push(c);
                    }
                }
            },
        }
    }
}

fn glyphs(text: &str, style: Style) -> Line {
    let mut line = Vec::new();
    push(&mut line, text, style);
    line
}

/// `text`'s lines, trailing blank ones dropped.
fn lines(text: &str, style: Style) -> Vec<Line> {
    text.trim_end().split('\n').map(|l| glyphs(l, style)).collect()
}

/// A tool's output lines, each styled by `style_of`, at most [`MAX_OUTPUT_LINES`] of them.
fn capped(text: &str, style_of: impl Fn(&str) -> Style) -> Vec<Line> {
    let src: Vec<&str> = text.trim_end().split('\n').collect();
    let line = |l: &&str| glyphs(l, style_of(l));
    if src.len() <= MAX_OUTPUT_LINES {
        return src.iter().map(line).collect();
    }
    let left = src.len() - HEAD - TAIL;
    let mut out: Vec<Line> = src[..HEAD].iter().map(line).collect();
    out.push(glyphs(&format!("… {left} lines left out …"), DIM));
    out.extend(src[src.len() - TAIL..].iter().map(line));
    out
}

/// The agent's text with light Markdown: headings and `**bold**` bold, `` `code` `` and fenced
/// blocks in the code colour, markers dropped. A marker that isn't closed prints as it is.
fn markdown(text: &str) -> Vec<Line> {
    let fence = |l: &str| l.trim_start().starts_with("```");
    let src: Vec<&str> = text.trim_end().split('\n').collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        if fence(src[i])
            && let Some(close) = (i + 1..src.len()).find(|&j| fence(src[j]))
        {
            for code in &src[i + 1..close] {
                let mut line = glyphs("  ", PLAIN);
                push(&mut line, code, CODE);
                out.push(line);
            }
            i = close + 1;
            continue;
        }
        out.push(markdown_line(src[i]));
        i += 1;
    }
    out
}

fn markdown_line(l: &str) -> Line {
    let t = l.trim_start();
    let hashes = t.bytes().take_while(|&b| b == b'#').count();
    if (1..=6).contains(&hashes) && t[hashes..].starts_with(' ') {
        return glyphs(t[hashes..].trim(), BOLD);
    }
    let mut line = Vec::new();
    let mut rest = l;
    loop {
        let code = rest.find('`');
        let bold = rest.find("**");
        let (at, marker, style) = match (code, bold) {
            (Some(c), Some(b)) if b < c => (b, "**", BOLD),
            (Some(c), _) => (c, "`", CODE),
            (None, Some(b)) => (b, "**", BOLD),
            (None, None) => break,
        };
        push(&mut line, &rest[..at], PLAIN);
        let after = &rest[at + marker.len()..];
        match after.find(marker) {
            Some(end) if end > 0 => {
                push(&mut line, &after[..end], style);
                rest = &after[end + marker.len()..];
            }
            _ => {
                push(&mut line, marker, PLAIN);
                rest = after;
            }
        }
    }
    push(&mut line, rest, PLAIN);
    line
}

/// `── live screen ───…`, exactly `cols` wide.
fn rule(cols: usize) -> Line {
    let mut line = glyphs("── live screen ", DIM);
    line.truncate(cols);
    let fill = cols - line.len();
    line.extend(std::iter::repeat_n(Glyph::new('─', DIM), fill));
    line
}

/// `HH:MM` of `at_ms`, `offset_s` from UTC.
fn clock(at_ms: u64, offset_s: i32) -> String {
    let secs = (at_ms / 1000) as i64 + i64::from(offset_s);
    let day = secs.rem_euclid(86_400);
    format!("{:02}:{:02}", day / 3600, day % 3600 / 60)
}

struct Row {
    glyphs: Line,
    wrapped: bool,
    prompt: bool,
}

impl Row {
    fn plain(glyphs: Line) -> Self {
        Self { glyphs, wrapped: false, prompt: false }
    }

    /// As runs, the way `frame` groups an emulator's cells: trailing default blanks dropped.
    fn update(self, table: &mut StyleTable, defs: &mut Vec<StyleDef>) -> RowUpdate {
        let end = self
            .glyphs
            .iter()
            .rposition(|g| g.c != ' ' || !g.marks.is_empty() || g.style != PLAIN)
            .map_or(0, |i| i + 1);
        let mut runs: Vec<Run> = Vec::new();
        let mut lens: Vec<u8> = Vec::new();
        let mut clustered = false;
        let flush = |runs: &mut Vec<Run>, lens: &mut Vec<u8>, clustered: &mut bool| {
            if let Some(r) = runs.last_mut()
                && *clustered
            {
                r.clusters = Some(std::mem::take(lens));
            }
            lens.clear();
            *clustered = false;
        };
        for g in &self.glyphs[..end] {
            let id = table.id(g.style, defs);
            let run = match runs.last_mut() {
                Some(r) if r.style == id && r.wide == g.wide => r,
                _ => {
                    flush(&mut runs, &mut lens, &mut clustered);
                    runs.push(Run { style: id, text: String::new(), wide: g.wide, clusters: None });
                    let at = runs.len() - 1;
                    &mut runs[at]
                }
            };
            run.text.push(g.c);
            run.text.extend(&g.marks);
            lens.push(1 + g.marks.len() as u8);
            clustered |= !g.marks.is_empty();
        }
        flush(&mut runs, &mut lens, &mut clustered);
        // Never `wrapped` on the wire: a yank joins wrapped rows as one line, and these rows
        // are word-wrapped (short of the width, the next one indented), so joining them would
        // copy the padding and the indent. Each row is a line, as on the agent's own screen.
        RowUpdate { y: 0, runs, wrapped: false, prompt: self.prompt }
    }
}

/// One entry's rows, wrapped at `cols`.
struct Rows {
    cols: usize,
    rows: Vec<Row>,
}

impl Rows {
    fn new(cols: usize) -> Self {
        Self { cols, rows: Vec::new() }
    }

    fn blank(&mut self) {
        self.rows.push(Row::plain(Vec::new()));
    }

    fn notice(&mut self, text: &str) {
        self.block(Vec::new(), 0, &lines(text, DIM_ITALIC), false);
    }

    fn entry(&mut self, e: &Entry, utc_offset_s: i32) {
        match &e.said {
            Said::User(text) => {
                self.blank();
                let first = self.rows.len();
                self.block(glyphs("❯ ", USER), 2, &lines(text, USER), false);
                let row = &mut self.rows[first];
                row.prompt = true;
                if e.at_ms != 0 && !row.wrapped {
                    let stamp = clock(e.at_ms, utc_offset_s);
                    let w = width(&row.glyphs);
                    if w + 1 + stamp.len() <= self.cols {
                        let pad = self.cols - stamp.len() - w;
                        row.glyphs.extend(std::iter::repeat_n(Glyph::new(' ', PLAIN), pad));
                        push(&mut row.glyphs, &stamp, DIM);
                    }
                }
            }
            Said::Assistant(text) => {
                self.blank();
                self.block(glyphs("● ", PLAIN), 2, &markdown(text), false);
            }
            Said::Tool(tool) => {
                self.blank();
                self.tool(tool);
            }
            Said::Summary(text) => {
                self.blank();
                self.block(Vec::new(), 0, &lines("※ Conversation compacted", DIM), false);
                self.block(glyphs("  ", PLAIN), 2, &lines(text, DIM_ITALIC), false);
            }
            Said::Notice(text) => self.notice(text),
        }
    }

    fn tool(&mut self, tool: &Tool) {
        let bullet = if tool.error {
            ERROR
        } else if tool.shown == Shown::Nothing {
            DIM
        } else {
            ADDED
        };
        let mut head = glyphs(&tool.name, BOLD);
        if !tool.title.is_empty() {
            push(&mut head, "(", PLAIN);
            push(&mut head, &tool.title, PLAIN);
            push(&mut head, ")", PLAIN);
        }
        self.block(glyphs("● ", bullet), 2, &[head], false);
        let text_style = if tool.error { ERROR } else { DIM };
        let body = match &tool.shown {
            Shown::Nothing => return,
            Shown::Output(text) if text.trim().is_empty() => return,
            Shown::Diff(text) if text.trim().is_empty() => return,
            Shown::Output(text) => capped(text, |_| text_style),
            Shown::Diff(text) => capped(text, |l| {
                if tool.error {
                    ERROR
                } else if l.starts_with("@@") {
                    HUNK
                } else if l.starts_with('+') {
                    ADDED
                } else if l.starts_with('-') {
                    REMOVED
                } else {
                    DIM
                }
            }),
            Shown::Read { lines } => {
                let s = if *lines == 1 { "" } else { "s" };
                vec![glyphs(&format!("Read {lines} line{s}"), DIM)]
            }
            Shown::Image => vec![glyphs("[image]", DIM)],
        };
        self.block(glyphs("  ⎿  ", DIM), 5, &body, true);
    }

    /// `lines` under `prefix` on the first row and `indent` blanks on every other, each line
    /// word-wrapped at `cols` (rows that continue a line are `Row::wrapped`, which only places the time). With `cut`, a line
    /// longer than [`LINE_ROWS`] rows ends in `…` there.
    fn block(&mut self, prefix: Line, indent: usize, lines: &[Line], cut: bool) {
        let (prefix, indent) =
            if self.cols < DECOR_COLS { (Vec::new(), 0) } else { (prefix, indent) };
        let mut first = true;
        for line in lines {
            let mut start = 0;
            let mut n = 0;
            loop {
                let mut row =
                    if first { prefix.clone() } else { vec![Glyph::new(' ', PLAIN); indent] };
                first = false;
                // At least 2 (a wide character): `cols` is, and decoration needs DECOR_COLS.
                let avail = self.cols.saturating_sub(width(&row)).max(2);
                let (stop, next) = brk(line, start, avail);
                row.extend_from_slice(&line[start..stop]);
                n += 1;
                let more = next < line.len();
                if more && cut && n == LINE_ROWS {
                    while width(&row) + 1 > self.cols {
                        row.pop();
                    }
                    let style = row.last().map_or(DIM, |g| g.style);
                    row.push(Glyph::new('…', style));
                    self.rows.push(Row::plain(row));
                    break;
                }
                self.rows.push(Row { glyphs: row, wrapped: more, prompt: false });
                if !more {
                    break;
                }
                start = next;
            }
        }
    }
}

/// Where the row starting at `start` ends (`stop`) and the next one starts (`next`), within
/// `avail` columns: after the last space that fits, or where the width runs out when a word
/// fills the row. Spaces where it breaks are dropped.
fn brk(line: &[Glyph], start: usize, avail: usize) -> (usize, usize) {
    let mut w = 0;
    let mut end = start;
    while end < line.len() && w + line[end].width() <= avail {
        w += line[end].width();
        end += 1;
    }
    if end == line.len() {
        return (end, end);
    }
    if end == start {
        // Can't happen (`avail` ≥ 2); never loop forever regardless.
        return (start + 1, start + 1);
    }
    let space = |i: usize| line[i].c == ' ' && line[i].marks.is_empty();
    if space(end) {
        let mut next = end;
        while next < line.len() && space(next) {
            next += 1;
        }
        return (end, next);
    }
    let words = (start..end).any(|i| !space(i));
    match (start + 1..end).rev().find(|&i| space(i)) {
        Some(s) if words && (start..s).any(|i| !space(i)) => (s + 1, s + 1),
        _ => (end, end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ptyro_core::cache::{doc_rows, doc_styles};
    use ptyro_core::conversation::Tool;
    use ptyro_core::screen::CursorState;

    fn screen(cols: u16) -> ScrollbackDoc {
        let mut styles = Vec::new();
        let mut table = StyleTable::default();
        let red = table.id(style(Color::Rgb { r: 255, g: 0, b: 0 }, 0), &mut styles);
        let rows = vec![
            RowUpdate {
                y: 0,
                runs: vec![Run { style: red, text: "live".into(), wide: false, clusters: None }],
                wrapped: false,
                prompt: false,
            },
            RowUpdate {
                y: 1,
                runs: vec![Run { style: 0, text: "> ".into(), wide: false, clusters: None }],
                wrapped: false,
                prompt: true,
            },
        ];
        ScrollbackDoc {
            size: TermSize::new(cols, 2),
            history: 0,
            rows,
            styles,
            cursor: CursorState { x: 2, y: 1, visible: true, ..CursorState::default() },
            source: ScrollbackSource::Terminal,
        }
    }

    fn look(cols: u16) -> Look {
        Look { cols, utc_offset_s: 0, deep: false, source: ScrollbackSource::Conversation }
    }

    fn e(said: Said) -> Entry {
        Entry { at_ms: 0, said }
    }

    fn tool(name: &str, title: &str, shown: Shown, error: bool) -> Entry {
        e(Said::Tool(Tool { name: name.into(), title: title.into(), shown, error }))
    }

    fn texts(doc: &ScrollbackDoc) -> Vec<String> {
        doc_rows(doc)
            .iter()
            .map(|r| r.iter().map(|c| c.text.as_str()).collect::<String>().trim_end().to_owned())
            .collect()
    }

    fn history(doc: &ScrollbackDoc) -> Vec<String> {
        texts(doc)[..doc.history as usize].to_vec()
    }

    /// The style of the cell where `needle` starts in row `r`.
    fn style_at(doc: &ScrollbackDoc, r: usize, needle: &str) -> Style {
        let row = &doc_rows(doc)[r];
        let text: Vec<&str> = row.iter().map(|c| c.text.as_str()).collect();
        let first = needle.chars().next().unwrap().to_string();
        let at = (0..text.len())
            .find(|&i| text[i] == first && text[i..].concat().starts_with(needle))
            .unwrap_or_else(|| panic!("{needle:?} not in row {r}"));
        doc_styles(doc).get(&row[at].style).copied().unwrap_or_default()
    }

    fn assert_fits(doc: &ScrollbackDoc, cols: usize) {
        for (i, r) in doc.rows[..doc.history as usize].iter().enumerate() {
            let w: usize = r.runs.iter().map(Run::width).sum();
            assert!(w <= cols, "row {i} is {w} wide, over {cols}");
            for run in &r.runs {
                if let Some(c) = &run.clusters {
                    let chars: usize = c.iter().map(|&n| n as usize).sum();
                    assert_eq!(chars, run.text.chars().count());
                }
            }
        }
    }

    #[test]
    fn a_small_conversation() {
        let entries = vec![
            Entry { at_ms: 3_600_000 + 5 * 60_000, said: Said::User("fix the bug".into()) },
            e(Said::Assistant("Looking.".into())),
            tool("Bash", "cargo test", Shown::Output("ok\nall passed\n".into()), false),
            e(Said::User("thanks".into())),
        ];
        let scr = screen(40);
        let doc = conversation_doc(&entries, &scr, &Look { utc_offset_s: 3600, ..look(40) });
        let t = texts(&doc);
        assert_eq!(
            history(&doc),
            vec![
                "",
                format!("❯ fix the bug{}02:05", " ".repeat(40 - 13 - 5)).as_str(),
                "",
                "● Looking.",
                "",
                "● Bash(cargo test)",
                "  ⎿  ok",
                "     all passed",
                "",
                "❯ thanks",
                "",
                format!("── live screen {}", "─".repeat(25)).as_str(),
            ]
        );
        assert_eq!(doc.history, 12);
        assert_eq!(&t[12..], ["live", ">"]);
        let prompts: Vec<usize> = (0..doc.rows.len()).filter(|&i| doc.rows[i].prompt).collect();
        assert_eq!(prompts, [1, 9, 13]);
        assert_eq!(doc.cursor, scr.cursor);
        assert_eq!(doc.size, scr.size);
        assert_eq!(doc.source, ScrollbackSource::Conversation);
        let rule: usize = doc.rows[11].runs.iter().map(Run::width).sum();
        assert_eq!(rule, 40);
        // Styles: yours bold blue, the screen's own red kept through re-interning.
        assert_eq!(style_at(&doc, 1, "fix"), USER);
        assert_eq!(style_at(&doc, 1, "02:05"), DIM);
        assert_eq!(style_at(&doc, 5, "●").fg, GREEN);
        assert_eq!(style_at(&doc, 5, "Bash"), BOLD);
        assert_eq!(style_at(&doc, 6, "ok"), DIM);
        assert_eq!(style_at(&doc, 12, "live").fg, Color::Rgb { r: 255, g: 0, b: 0 });
    }

    #[test]
    fn empty_is_a_valid_doc() {
        let scr = screen(30);
        let doc = conversation_doc(&[], &scr, &look(30));
        assert_eq!(history(&doc)[..2], ["No conversation yet", ""]);
        assert_eq!(doc.history, 3);
        assert_eq!(doc.rows.len(), 5);
        assert_eq!(style_at(&doc, 0, "No"), DIM_ITALIC);
    }

    #[test]
    fn wraps_with_a_hanging_indent() {
        let entries = vec![e(Said::User("aaa bbb ccc ddd eee fff".into()))];
        let doc = conversation_doc(&entries, &screen(12), &look(12));
        let h = history(&doc);
        assert_eq!(h[1..4], ["❯ aaa bbb", "  ccc ddd", "  eee fff"]);
        assert!(doc.rows.iter().all(|r| !r.wrapped), "each row is a line for a yank");
        assert!(doc.rows[1].prompt && !doc.rows[2].prompt);
        // A word longer than the row is cut where the row ends.
        let entries = vec![e(Said::Assistant("abcdefghijklmnop".into()))];
        let doc = conversation_doc(&entries, &screen(10), &look(10));
        assert_eq!(history(&doc)[1..3], ["● abcdefgh", "  ijklmnop"]);
    }

    #[test]
    fn wide_characters_never_overflow() {
        let entries = vec![
            e(Said::User("漢字漢字漢字漢字漢字漢字漢字".into())),
            e(Said::Assistant("🦀🦀🦀🦀🦀 e\u{301}e\u{301} 🦀🦀🦀🦀🦀🦀".into())),
        ];
        for cols in [2u16, 3, 5, 7, 8, 9, 10, 11] {
            let doc = conversation_doc(&entries, &screen(cols), &look(cols));
            assert_fits(&doc, cols.max(2) as usize);
        }
        let doc = conversation_doc(&entries, &screen(9), &look(9));
        // 9 columns: "❯ " then 3 wide characters (6 columns), not 3.5.
        assert_eq!(history(&doc)[1], "❯ 漢字漢");
        assert!(doc.rows[1].runs.iter().any(|r| r.wide));
        let text = history(&doc).concat();
        assert!(text.contains("e\u{301}e\u{301}"), "{text}");
    }

    #[test]
    fn output_is_capped() {
        let out: String = (1..=300).map(|i| format!("line {i}\n")).collect();
        let entries = vec![tool("Bash", "seq", Shown::Output(out), false)];
        let doc = conversation_doc(&entries, &screen(40), &look(40));
        let h = history(&doc);
        assert_eq!(h[2], "  ⎿  line 1");
        assert_eq!(h[3], "     line 2");
        assert_eq!(h[151], "     line 150");
        assert_eq!(h[152], "     … 100 lines left out …");
        assert_eq!(h[153], "     line 251");
        assert_eq!(h[202], "     line 300");
        assert_eq!(h.len(), 203 + 2);
    }

    #[test]
    fn a_long_output_line_is_cut_at_four_rows() {
        let entries = vec![tool("Bash", "x", Shown::Output("y".repeat(1000)), false)];
        let doc = conversation_doc(&entries, &screen(20), &look(20));
        let h = history(&doc);
        assert_eq!(h[2], format!("  ⎿  {}", "y".repeat(15)));
        assert_eq!(h[5], format!("     {}…", "y".repeat(14)));
        assert_eq!(h[6], "", "nothing after the cut but the blank and the rule");
    }

    #[test]
    fn diff_colours() {
        let diff = "@@ -1,2 +1,2 @@\n context\n-old\n+new\n";
        let entries = vec![tool("Edit", "src/a.rs", Shown::Diff(diff.into()), false)];
        let doc = conversation_doc(&entries, &screen(40), &look(40));
        assert_eq!(
            history(&doc)[2..6],
            ["  ⎿  @@ -1,2 +1,2 @@", "      context", "     -old", "     +new"]
        );
        assert_eq!(style_at(&doc, 2, "@@"), HUNK);
        assert_eq!(style_at(&doc, 3, "context"), DIM);
        assert_eq!(style_at(&doc, 4, "-old"), REMOVED);
        assert_eq!(style_at(&doc, 5, "+new"), ADDED);
        assert_ne!(REMOVED, ADDED);
    }

    #[test]
    fn tool_bullets_and_other_results() {
        let entries = vec![
            tool("Read", "a.rs", Shown::Read { lines: 12 }, false),
            tool("Shot", "", Shown::Image, false),
            tool("Bash", "false", Shown::Output("boom".into()), true),
            tool("Task", "plan", Shown::Nothing, false),
        ];
        let doc = conversation_doc(&entries, &screen(40), &look(40));
        let h = history(&doc);
        assert_eq!(
            h[..11],
            [
                "",
                "● Read(a.rs)",
                "  ⎿  Read 12 lines",
                "",
                "● Shot",
                "  ⎿  [image]",
                "",
                "● Bash(false)",
                "  ⎿  boom",
                "",
                "● Task(plan)"
            ]
        );
        assert_eq!(style_at(&doc, 1, "●").fg, GREEN);
        assert_eq!(style_at(&doc, 7, "●").fg, RED);
        assert_eq!(style_at(&doc, 8, "boom"), ERROR);
        assert_eq!(style_at(&doc, 10, "●"), DIM);
    }

    #[test]
    fn markdown_markers_are_stripped() {
        let text = "# Plan\nUse **bold** and `code` here.\n- item\n```rust\nfn main() {}\n```\nan `unclosed marker and **one more";
        let entries = vec![e(Said::Assistant(text.into()))];
        let doc = conversation_doc(&entries, &screen(60), &look(60));
        let h = history(&doc);
        assert_eq!(
            h[1..7],
            [
                "● Plan",
                "  Use bold and code here.",
                "  - item",
                "    fn main() {}",
                "  an `unclosed marker and **one more",
                ""
            ]
        );
        assert_eq!(style_at(&doc, 1, "Plan"), BOLD);
        assert_eq!(style_at(&doc, 2, "bold"), BOLD);
        assert_eq!(style_at(&doc, 2, "code"), CODE);
        assert_eq!(style_at(&doc, 2, "here"), PLAIN);
        assert_eq!(style_at(&doc, 4, "fn"), CODE);
    }

    #[test]
    fn summary_and_notice() {
        let entries = vec![
            e(Said::Notice("from the knowledge base".into())),
            e(Said::Summary("we did x".into())),
        ];
        let doc = conversation_doc(&entries, &screen(40), &look(40));
        assert_eq!(
            history(&doc)[..4],
            ["from the knowledge base", "", "※ Conversation compacted", "  we did x"]
        );
        assert_eq!(style_at(&doc, 0, "from"), DIM_ITALIC);
        assert_eq!(style_at(&doc, 3, "we"), DIM_ITALIC);
    }

    #[test]
    fn controls_are_stripped_and_tabs_expanded() {
        let entries = vec![e(Said::User("a\x1b[31mb\x07c\u{9b}d\r\te\u{0}".into()))];
        let doc = conversation_doc(&entries, &screen(40), &look(40));
        // "a[31mbcd" is 8 columns after "❯ "; the tab goes to the next multiple of 4 (12).
        assert_eq!(history(&doc)[1], "❯ a[31mbcd    e");
    }

    #[test]
    fn the_budget_drops_the_oldest_and_deep_keeps_all() {
        // ~800 KB of runs each (every `x` is a run of its own): about 10 fit.
        let big = "`x` ".repeat(10_000);
        let entries: Vec<Entry> =
            (0..20).map(|i| e(Said::Assistant(format!("entry {i} {big}")))).collect();
        let doc = conversation_doc(&entries, &screen(200), &look(200));
        let h = history(&doc);
        let dropped = 20 - h.iter().filter(|l| l.starts_with("● entry")).count();
        assert!(dropped > 0 && dropped < 20, "{dropped}");
        assert_eq!(h[0], format!("… {dropped} earlier entries — gg at the top shows them all"));
        assert!(h.iter().any(|l| l.starts_with("● entry 19 ")), "the newest is kept");
        assert!(!h.iter().any(|l| l.starts_with("● entry 0 ")), "the oldest is dropped");
        let cost: usize = doc.rows.iter().map(|r| runs_cost(&r.runs)).sum();
        assert!(cost <= FRAME_BUDGET, "{cost}");
        assert_eq!(&texts(&doc)[doc.history as usize..], ["live", ">"]);

        let deep = conversation_doc(&entries, &screen(200), &Look { deep: true, ..look(200) });
        let h = history(&deep);
        assert_eq!(h.iter().filter(|l| l.starts_with("● entry")).count(), 20);
        assert!(h[0].is_empty());
    }

    #[test]
    fn never_panics_on_odd_widths() {
        let entries = vec![
            e(Said::User(String::new())),
            e(Said::Assistant("```".into())),
            e(Said::Assistant("**".into())),
            tool("", "", Shown::Output("\n\n".into()), true),
            tool("X", "t", Shown::Diff("+".repeat(5000)), false),
            Entry { at_ms: u64::MAX, said: Said::User("late".into()) },
        ];
        for cols in [0u16, 1, 2, 3, 5, 6, 7, 8, 13, 1000, u16::MAX] {
            let doc = conversation_doc(&entries, &screen(30), &look(cols));
            let wrap = if cols == 0 { 30 } else { cols.clamp(2, 1000) } as usize;
            assert_fits(&doc, wrap);
            let rule: usize = doc.rows[doc.history as usize - 1].runs.iter().map(Run::width).sum();
            assert_eq!(rule, wrap);
        }
    }
}
