//! A transcript, read only: what the Library's reader shows of an item (SPEC §25.10), its
//! stored pieces as what was said, tool calls and notes. Wrapped once per width, theme and
//! colour depth; scrolled from the bottom; `/` finds and highlights.

use std::cell::{Cell, RefCell};

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use unicode_width::UnicodeWidthChar;

use crate::theme::{Depth, Theme};

/// One piece of a transcript.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// What `focus_on` and `find` name it by.
    pub id: String,
    pub said: Said,
}

/// What a piece is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// What you typed.
    User(String),
    /// What the agent answered (and a document's text).
    Assistant(String),
    /// A tool the agent ran: its name and what it was given.
    Tool { name: String, title: String },
    /// A note about the item (its card, a summary).
    Notice(String),
}

impl Said {
    /// Its text, for finding and for a line in a list.
    pub fn text(&self) -> &str {
        match self {
            Self::User(t) | Self::Assistant(t) | Self::Notice(t) => t,
            Self::Tool { title, .. } => title,
        }
    }
}

#[derive(Debug, Default)]
pub struct Transcript {
    pub entries: Vec<Entry>,
    /// Lines scrolled up from the bottom.
    pub scroll: usize,
    /// How far up it could scroll when last drawn (Page Up stops there).
    pub max_scroll: Cell<usize>,
    /// This text is shown highlighted (what `/` found).
    pub highlight: Option<String>,
    /// How many rows it showed when last drawn (a page key uses it).
    pub body_rows: Cell<usize>,
    /// The entries wrapped for the last width, theme and colour depth; `set` drops it.
    wrapped: RefCell<Option<Wrapped>>,
    /// An entry to bring into view at the next draw (wrapping needs the width).
    focus: RefCell<Option<String>>,
    /// The scroll that draw worked out for `focus`, kept until a key settles it.
    forced: Cell<Option<usize>>,
}

#[derive(Debug)]
struct Wrapped {
    width: usize,
    theme: Theme,
    depth: Depth,
    rows: Vec<Vec<(char, Style)>>,
    /// Each entry's first row.
    starts: Vec<(String, usize)>,
}

impl Transcript {
    pub fn set(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
        self.wrapped.take();
    }

    /// Scroll up (positive) or down, from a focused entry's scroll if one is shown.
    pub fn scroll_by(&mut self, up: isize) {
        self.settle_focus();
        self.scroll = match up {
            u if u >= 0 => (self.scroll + u as usize).min(self.max_scroll.get()),
            d => self.scroll.saturating_sub(d.unsigned_abs()),
        };
    }

    /// Bring `entry` into view at the next draw.
    pub fn focus_on(&self, entry: &str) {
        *self.focus.borrow_mut() = Some(entry.to_owned());
    }

    /// A scroll worked out for a focused entry becomes the scroll (on the next key).
    pub fn settle_focus(&mut self) {
        if let Some(s) = self.forced.take() {
            self.scroll = s;
        }
    }

    /// The entries that contain `text` (case-insensitively), in order.
    pub fn find(&self, text: &str) -> Vec<String> {
        let t = text.to_lowercase();
        self.entries
            .iter()
            .filter(|e| !t.is_empty() && e.said.text().to_lowercase().contains(&t))
            .map(|e| e.id.clone())
            .collect()
    }
}

/// A styled run of text before wrapping.
struct Seg {
    text: String,
    style: Style,
}

fn seg(t: &str, style: Style) -> Seg {
    Seg { text: t.to_owned(), style }
}

/// Wrap a line of segments to `width` columns.
fn wrap(line: &[Seg], width: usize) -> Vec<Vec<(char, Style)>> {
    let mut out = vec![Vec::new()];
    let mut col = 0;
    for s in line {
        for c in s.text.chars() {
            let w = c.width().unwrap_or(0);
            if col + w > width && col > 0 {
                out.push(Vec::new());
                col = 0;
            }
            out.last_mut().expect("line").push((c, s.style));
            col += w;
        }
    }
    out
}

/// Each entry as lines of segments, and each entry's first line.
fn build(view: &Transcript, t: &Theme, depth: Depth) -> (Vec<Vec<Seg>>, Vec<(String, usize)>) {
    let c = |c| Style::new().fg(depth.fit(c));
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    let mut starts = Vec::new();
    let text = |lines: &mut Vec<Vec<Seg>>, prefix: &str, ps: Style, text: &str, st: Style| {
        for (i, l) in text.split('\n').enumerate() {
            let p = if i == 0 { prefix.to_owned() } else { " ".repeat(prefix.chars().count()) };
            lines.push(vec![seg(&p, ps), seg(l, st)]);
        }
    };
    for e in &view.entries {
        starts.push((e.id.clone(), lines.len()));
        match &e.said {
            Said::User(s) => {
                lines.push(Vec::new());
                let bold = Modifier::BOLD;
                text(
                    &mut lines,
                    "› ",
                    c(t.accent).add_modifier(bold),
                    s,
                    c(t.text).add_modifier(bold),
                );
            }
            Said::Assistant(s) => {
                text(&mut lines, "", Style::new(), s.trim_end_matches('\n'), c(t.text));
            }
            Said::Tool { name, title } => lines.push(vec![
                seg("✓ ", c(t.done)),
                seg(&format!("{name} "), c(t.accent).add_modifier(Modifier::BOLD)),
                seg(title, c(t.text)),
            ]),
            Said::Notice(s) => text(&mut lines, "! ", c(t.dim), s, c(t.dim)),
        }
    }
    (lines, starts)
}

/// Draw the transcript into `area`.
pub fn draw(view: &Transcript, buf: &mut Buffer, area: Rect, t: &Theme, depth: Depth) {
    if area.width < 4 || area.height < 2 {
        return;
    }
    let width = area.width as usize;
    let mut cache = view.wrapped.borrow_mut();
    if !cache.as_ref().is_some_and(|c| c.width == width && c.theme == *t && c.depth == depth) {
        let (lines, line_starts) = build(view, t, depth);
        let mut rows = Vec::new();
        let mut first_row = Vec::with_capacity(lines.len());
        for l in &lines {
            first_row.push(rows.len());
            rows.extend(wrap(l, width));
        }
        let starts = line_starts
            .into_iter()
            .map(|(id, line)| (id, first_row.get(line).copied().unwrap_or(rows.len())))
            .collect();
        *cache = Some(Wrapped { width, theme: *t, depth, rows, starts });
    }
    let wrapped = cache.as_ref().expect("wrapped");
    let rows = &wrapped.rows;
    let body_h = area.height as usize;
    view.body_rows.set(body_h);
    let max_scroll = rows.len().saturating_sub(body_h);
    view.max_scroll.set(max_scroll);
    // An entry asked for (a search hit, a find): its first row at the top.
    if let Some(f) = view.focus.borrow_mut().take() {
        match wrapped.starts.iter().find(|(id, _)| *id == f) {
            Some((_, row)) => view.forced.set(Some(rows.len().saturating_sub(row + body_h))),
            None => *view.focus.borrow_mut() = Some(f),
        }
    }
    let scroll = view.forced.get().unwrap_or(view.scroll).min(max_scroll);
    let end = rows.len() - scroll;
    let start = end.saturating_sub(body_h);
    // What `/` found: the matches in a row reversed.
    let needle: Vec<char> =
        view.highlight.as_deref().unwrap_or("").to_lowercase().chars().collect();
    let lit = |row: &[(char, Style)]| -> Vec<bool> {
        let mut on = vec![false; row.len()];
        if needle.is_empty() || row.len() < needle.len() {
            return on;
        }
        let low: Vec<char> =
            row.iter().map(|(c, _)| c.to_lowercase().next().unwrap_or(*c)).collect();
        for i in 0..=low.len() - needle.len() {
            if low[i..i + needle.len()] == needle[..] {
                on[i..i + needle.len()].iter_mut().for_each(|b| *b = true);
            }
        }
        on
    };
    for (i, row) in rows[start..end].iter().enumerate() {
        let y = area.y + i as u16;
        let on = lit(row);
        let mut x = area.x;
        for (j, (ch, st)) in row.iter().enumerate() {
            let st = if on[j] { st.add_modifier(Modifier::REVERSED) } else { *st };
            let w = ch.width().unwrap_or(0) as u16;
            if w == 0 || x + w > area.right() {
                continue;
            }
            if let Some(cell) = buf.cell_mut(Position::new(x, y)) {
                cell.set_char(*ch).set_style(st);
            }
            x += w;
        }
    }
    if scroll > 0 {
        let note = format!(" ↓ {scroll} more ");
        let x = area.right().saturating_sub(note.len() as u16);
        let y = area.y + body_h.saturating_sub(1) as u16;
        for (i, ch) in note.chars().enumerate() {
            if let Some(cell) = buf.cell_mut(Position::new(x + i as u16, y)) {
                cell.set_char(ch)
                    .set_style(Style::new().fg(depth.fit(t.bar_fg)).bg(depth.fit(t.bar_bg)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(buf: &Buffer) -> String {
        let a = buf.area;
        (a.y..a.bottom())
            .map(|y| {
                (a.x..a.right())
                    .map(|x| buf.cell(Position::new(x, y)).map_or(" ", |c| c.symbol()))
                    .collect::<String>()
                    .trim_end()
                    .to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn draws_what_was_said_and_finds_and_scrolls_to_a_piece() {
        let mut v = Transcript::default();
        let e = |id: &str, said| Entry { id: id.into(), said };
        v.set(vec![
            e("0", Said::Notice("task: fix the hopper".into())),
            e("1", Said::User("why does it jam".into())),
            e("2", Said::Tool { name: "Bash".into(), title: "cargo test".into() }),
            e("3", Said::Assistant("the belt slips\nso it jams".into())),
        ]);
        let area = Rect::new(0, 0, 30, 8);
        let mut buf = Buffer::empty(area);
        draw(&v, &mut buf, area, &Theme::dark(), Depth::True);
        let shown = text(&buf);
        for want in
            ["! task: fix the hopper", "› why does it jam", "✓ Bash cargo test", "so it jams"]
        {
            assert!(shown.contains(want), "{want}: {shown}");
        }
        assert_eq!(v.find("JAM"), ["1", "3"]);
        // Three rows: the first piece is above them, until it is asked for.
        let small = Rect::new(0, 0, 30, 3);
        let mut buf = Buffer::empty(small);
        draw(&v, &mut buf, small, &Theme::dark(), Depth::True);
        assert!(!text(&buf).contains("task"));
        v.focus_on("0");
        let mut buf = Buffer::empty(small);
        draw(&v, &mut buf, small, &Theme::dark(), Depth::True);
        assert!(text(&buf).starts_with("! task"), "{}", text(&buf));
        v.settle_focus();
        assert_eq!(v.scroll, v.max_scroll.get());
    }
}
