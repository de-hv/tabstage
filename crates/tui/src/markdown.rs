//! The Markdown view of notes: `pulldown-cmark` events become wrapped,
//! styled lines that know which cells are links and task boxes.

use std::collections::HashMap;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use ratatui::style::{Modifier, Style};
use ratatui::text::Span;
use tabstage_core::{Ticket, TicketId, Workspace};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::theme::Theme;

/// Keys of known tickets (upper case) to their ids.
pub type Keys = HashMap<String, TicketId>;

/// Where a link goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Url(String),
    Ticket(TicketId),
}

/// What a run of cells of a line is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HitKind {
    Link(Link),
    /// A task box, by its place in reading order.
    Task(usize),
}

/// Cells `from..to` of a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub from: usize,
    pub to: usize,
    pub kind: HitKind,
}

/// One line of the view.
#[derive(Debug, Clone, Default)]
pub struct MdLine {
    pub spans: Vec<Span<'static>>,
    pub hits: Vec<Hit>,
}

impl MdLine {
    fn blank() -> Self {
        Self::default()
    }

    fn is_blank(&self) -> bool {
        self.spans.is_empty()
    }
}

/// Known tickets by key, to link the keys written in notes.
pub fn ticket_keys(workspace: &Workspace) -> Keys {
    fn walk(tickets: &[Ticket], keys: &mut Keys) {
        for ticket in tickets {
            if let Some(key) = &ticket.key {
                keys.entry(key.to_uppercase()).or_insert(ticket.id);
            }
            walk(&ticket.children, keys);
        }
    }
    let mut keys = Keys::new();
    for profile in workspace.profiles() {
        walk(&profile.tickets, &mut keys);
    }
    keys
}

/// The links of a view, each once, in reading order.
pub fn links_of(lines: &[MdLine]) -> Vec<Link> {
    let mut seen = Vec::new();
    for hit in lines.iter().flat_map(|line| &line.hits) {
        if let HitKind::Link(link) = &hit.kind
            && !seen.contains(link)
        {
            seen.push(link.clone());
        }
    }
    seen
}

// ---- task boxes -----------------------------------------------------------

/// The `- [ ]` marker of a task line: its text up to the box, the mark and
/// the rest.
fn task_marker(line: &str) -> Option<(usize, char)> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    let after_bullet = if let Some(rest) = rest.strip_prefix(['-', '*', '+']) {
        rest
    } else {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits == 0 {
            return None;
        }
        rest[digits..].strip_prefix(['.', ')'])?
    };
    let spaces = after_bullet.len() - after_bullet.trim_start().len();
    if spaces == 0 {
        return None;
    }
    let bracket = after_bullet[spaces..].strip_prefix('[')?;
    let mark = bracket
        .chars()
        .next()
        .filter(|c| matches!(c, ' ' | 'x' | 'X'))?;
    bracket[1..].strip_prefix(']')?;
    let at = line.len() - bracket.len();
    Some((at, mark))
}

fn is_fence(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with("```") || line.starts_with("~~~")
}

/// Flips the `index`-th task box of a note, counting in reading order and
/// skipping code blocks; the note is returned as it was when there is none.
pub fn toggle_task(note: &str, index: usize) -> String {
    let mut in_fence = false;
    let mut seen = 0;
    let mut lines: Vec<String> = note.split('\n').map(str::to_owned).collect();
    for line in &mut lines {
        if is_fence(line) {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        let Some((at, mark)) = task_marker(line) else {
            continue;
        };
        if seen == index {
            let next = if mark == ' ' { 'x' } else { ' ' };
            line.replace_range(at..at + 1, &next.to_string());
            return lines.join("\n");
        }
        seen += 1;
    }
    note.to_owned()
}

// ---- finding links in plain text --------------------------------------------

/// A ticket key (`CAR-6210`) at the start of `text`: its length in bytes.
fn key_at(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    if !bytes.first()?.is_ascii_alphabetic() {
        return None;
    }
    let head = bytes
        .iter()
        .take_while(|byte| byte.is_ascii_alphanumeric())
        .count();
    // The head may swallow digits that belong to the number; the dash decides.
    if head < 2 || bytes.get(head) != Some(&b'-') {
        return None;
    }
    let digits = bytes[head + 1..]
        .iter()
        .take_while(|byte| byte.is_ascii_digit())
        .count();
    let end = head + 1 + digits;
    let boundary = bytes
        .get(end)
        .is_none_or(|byte| !byte.is_ascii_alphanumeric());
    (digits > 0 && boundary).then_some(end)
}

/// The length in bytes of the web address at the start of `text`.
fn url_at(text: &str) -> Option<usize> {
    if !(text.starts_with("http://") || text.starts_with("https://")) {
        return None;
    }
    let end = text.find(char::is_whitespace).unwrap_or(text.len());
    let trimmed = text[..end].trim_end_matches(['.', ',', ';', ':', '!', '?', ')', ']', '>', '"']);
    let scheme = text.find("//").map_or(0, |at| at + 2);
    (trimmed.len() > scheme).then_some(trimmed.len())
}

/// A text cut into plain parts and the addresses and known ticket keys in it.
fn split_links(text: &str, keys: &Keys) -> Vec<(String, Option<Link>)> {
    let mut out = Vec::new();
    let mut plain_from = 0;
    let mut at = 0;
    let mut previous: Option<char> = None;
    while at < text.len() {
        let rest = &text[at..];
        let Some(c) = rest.chars().next() else {
            break;
        };
        let boundary = previous.is_none_or(|p| !p.is_alphanumeric());
        let found = if boundary {
            url_at(rest)
                .map(|len| (len, Link::Url(rest[..len].to_owned())))
                .or_else(|| {
                    key_at(rest).and_then(|len| {
                        keys.get(&rest[..len].to_uppercase())
                            .map(|id| (len, Link::Ticket(*id)))
                    })
                })
        } else {
            None
        };
        if let Some((len, link)) = found {
            if plain_from < at {
                out.push((text[plain_from..at].to_owned(), None));
            }
            out.push((rest[..len].to_owned(), Some(link)));
            at += len;
            plain_from = at;
            previous = rest[..len].chars().last();
        } else {
            at += c.len_utf8();
            previous = Some(c);
        }
    }
    if plain_from < text.len() {
        out.push((text[plain_from..].to_owned(), None));
    }
    out
}

// ---- wrapping ---------------------------------------------------------------

#[derive(Debug, Clone)]
struct Piece {
    text: String,
    style: Style,
    link: Option<Link>,
}

#[derive(Debug, Clone)]
struct Seg {
    text: String,
    style: Style,
    link: Option<Link>,
}

/// A run of characters with no space in it, and whether a space follows.
#[derive(Debug, Clone)]
struct Word {
    segs: Vec<Seg>,
    space_after: bool,
}

impl Word {
    fn width(&self) -> usize {
        self.segs.iter().map(|seg| seg.text.width()).sum()
    }
}

enum Token {
    Word(Word),
    Break,
}

fn tokenize(pieces: &[Piece]) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut current: Vec<Seg> = Vec::new();
    for piece in pieces {
        if piece.text == "\n" {
            if !current.is_empty() {
                tokens.push(Token::Word(Word {
                    segs: std::mem::take(&mut current),
                    space_after: false,
                }));
            }
            tokens.push(Token::Break);
            continue;
        }
        for c in piece.text.chars() {
            if c.is_whitespace() {
                if !current.is_empty() {
                    tokens.push(Token::Word(Word {
                        segs: std::mem::take(&mut current),
                        space_after: true,
                    }));
                } else if let Some(Token::Word(last)) = tokens.last_mut() {
                    last.space_after = true;
                }
                continue;
            }
            match current.last_mut() {
                Some(seg) if seg.style == piece.style && seg.link == piece.link => {
                    seg.text.push(c);
                }
                _ => current.push(Seg {
                    text: c.to_string(),
                    style: piece.style,
                    link: piece.link.clone(),
                }),
            }
        }
    }
    if !current.is_empty() {
        tokens.push(Token::Word(Word {
            segs: current,
            space_after: false,
        }));
    }
    tokens
}

/// Cuts a word wider than a line into words that fit.
fn split_word(word: Word, room: usize) -> Vec<Word> {
    if word.width() <= room {
        return vec![word];
    }
    let space_after = word.space_after;
    let mut out: Vec<Word> = Vec::new();
    let mut segs: Vec<Seg> = Vec::new();
    let mut used = 0;
    for seg in word.segs {
        let mut text = String::new();
        for c in seg.text.chars() {
            let w = c.width().unwrap_or(0);
            if used + w > room && used > 0 {
                if !text.is_empty() {
                    segs.push(Seg {
                        text: std::mem::take(&mut text),
                        ..seg.clone()
                    });
                }
                out.push(Word {
                    segs: std::mem::take(&mut segs),
                    space_after: false,
                });
                used = 0;
            }
            text.push(c);
            used += w;
        }
        if !text.is_empty() {
            segs.push(Seg { text, ..seg });
        }
    }
    out.push(Word { segs, space_after });
    out
}

/// What goes before the lines of a block.
#[derive(Debug, Clone, Default)]
struct Prefix {
    spans: Vec<Span<'static>>,
    hits: Vec<Hit>,
}

impl Prefix {
    fn width(&self) -> usize {
        self.spans.iter().map(Span::width).sum()
    }

    fn text(text: String, style: Style) -> Self {
        Self {
            spans: if text.is_empty() {
                Vec::new()
            } else {
                vec![Span::styled(text, style)]
            },
            hits: Vec::new(),
        }
    }
}

/// Lays the pieces out in lines of `cells` cells, each after its prefix.
fn wrap_pieces(pieces: &[Piece], first: &Prefix, rest: &Prefix, cells: usize) -> Vec<MdLine> {
    let mut lines: Vec<MdLine> = Vec::new();
    let mut line = MdLine {
        spans: first.spans.clone(),
        hits: first.hits.clone(),
    };
    let mut used = first.width();
    let mut fresh = true;
    let mut previous: Option<Word> = None;
    let start_line =
        |lines: &mut Vec<MdLine>, line: &mut MdLine, used: &mut usize, fresh: &mut bool| {
            lines.push(std::mem::replace(
                line,
                MdLine {
                    spans: rest.spans.clone(),
                    hits: rest.hits.clone(),
                },
            ));
            *used = rest.width();
            *fresh = true;
        };

    for token in tokenize(pieces) {
        let Token::Word(word) = token else {
            start_line(&mut lines, &mut line, &mut used, &mut fresh);
            previous = None;
            continue;
        };
        let room = cells.saturating_sub(rest.width()).max(1);
        for word in split_word(word, room) {
            let width = word.width();
            let gap = usize::from(!fresh && previous.is_some());
            if !fresh && used + gap + width > cells {
                start_line(&mut lines, &mut line, &mut used, &mut fresh);
                previous = None;
            }
            if let Some(before) = &previous
                && !fresh
            {
                let joined = before
                    .segs
                    .last()
                    .zip(word.segs.first())
                    .filter(|(a, b)| a.link.is_some() && a.link == b.link);
                let style = joined.map_or_else(Style::new, |(a, _)| a.style);
                let from = used;
                line.spans.push(Span::styled(" ", style));
                used += 1;
                if let Some((a, _)) = joined
                    && let Some(link) = &a.link
                {
                    extend_hit(&mut line, link, from, used);
                }
            }
            for seg in &word.segs {
                let from = used;
                let cells_of = seg.text.width();
                line.spans.push(Span::styled(seg.text.clone(), seg.style));
                used += cells_of;
                if let Some(link) = &seg.link {
                    extend_hit(&mut line, link, from, used);
                }
            }
            fresh = false;
            previous = Some(word);
        }
    }
    if !fresh || lines.is_empty() {
        lines.push(line);
    }
    lines
}

fn extend_hit(line: &mut MdLine, link: &Link, from: usize, to: usize) {
    if let Some(last) = line.hits.last_mut()
        && last.to == from
        && last.kind == HitKind::Link(link.clone())
    {
        last.to = to;
        return;
    }
    line.hits.push(Hit {
        from,
        to,
        kind: HitKind::Link(link.clone()),
    });
}

// ---- rendering ----------------------------------------------------------------

struct Marker {
    text: String,
    task: Option<(usize, bool)>,
}

struct Renderer<'a> {
    theme: &'a Theme,
    keys: &'a Keys,
    cells: usize,
    out: Vec<MdLine>,
    pieces: Vec<Piece>,
    styles: Vec<Style>,
    link: Option<Link>,
    /// Counter of each open list: `Some` for an ordered one.
    lists: Vec<Option<u64>>,
    /// Cells each open item indents what is inside it.
    items: Vec<usize>,
    marker: Option<Marker>,
    quotes: usize,
    code: Option<String>,
    tasks: usize,
}

impl<'a> Renderer<'a> {
    fn new(theme: &'a Theme, keys: &'a Keys, cells: usize) -> Self {
        Self {
            theme,
            keys,
            cells,
            out: Vec::new(),
            pieces: Vec::new(),
            styles: vec![Style::new()],
            link: None,
            lists: Vec::new(),
            items: Vec::new(),
            marker: None,
            quotes: 0,
            code: None,
            tasks: 0,
        }
    }

    fn style(&self) -> Style {
        self.styles.last().copied().unwrap_or_default()
    }

    fn push_style(&mut self, patch: Style) {
        let next = self.style().patch(patch);
        self.styles.push(next);
    }

    fn pop_style(&mut self) {
        if self.styles.len() > 1 {
            self.styles.pop();
        }
    }

    fn dim(&self) -> Style {
        Style::new().fg(self.theme.dim)
    }

    fn quote_prefix(&self) -> String {
        "▎ ".repeat(self.quotes)
    }

    /// Cells the open items indent their content.
    fn indent(&self) -> usize {
        self.items.iter().sum()
    }

    fn blank(&mut self) {
        if self.out.last().is_some_and(|line| !line.is_blank()) {
            self.out.push(MdLine::blank());
        }
    }

    fn text(&mut self, text: &str) {
        let style = self.style();
        if self.link.is_some() {
            self.pieces.push(Piece {
                text: text.to_owned(),
                style,
                link: self.link.clone(),
            });
            return;
        }
        for (part, link) in split_links(text, self.keys) {
            let style = match &link {
                Some(Link::Ticket(_)) => {
                    style.fg(self.theme.acc).add_modifier(Modifier::UNDERLINED)
                }
                Some(Link::Url(_)) => style.fg(self.theme.main).add_modifier(Modifier::UNDERLINED),
                None => style,
            };
            self.pieces.push(Piece {
                text: part,
                style,
                link,
            });
        }
    }

    /// Lays out the inline text gathered so far as a block.
    fn flush(&mut self) {
        if self.pieces.is_empty() && self.marker.is_none() {
            return;
        }
        let pieces = std::mem::take(&mut self.pieces);
        let quote = self.quote_prefix();
        let dim = self.dim();
        let indent = self.indent();
        let rest_text = format!("{quote}{}", " ".repeat(indent));
        let mut first = Prefix::text(quote.clone(), dim);
        match self.marker.take() {
            Some(marker) => {
                let outer = indent.saturating_sub(self.items.last().copied().unwrap_or(0));
                if outer > 0 {
                    first.spans.push(Span::raw(" ".repeat(outer)));
                }
                let from = first.width();
                let width = marker.text.width();
                let style = if marker.task.is_some() {
                    Style::new().fg(self.theme.main)
                } else {
                    dim
                };
                first.spans.push(Span::styled(marker.text, style));
                if let Some((index, _)) = marker.task {
                    first.hits.push(Hit {
                        from,
                        to: from + width,
                        kind: HitKind::Task(index),
                    });
                }
            }
            None if indent > 0 => first.spans.push(Span::raw(" ".repeat(indent))),
            None => {}
        }
        let rest = Prefix::text(rest_text, dim);
        let lines = wrap_pieces(&pieces, &first, &rest, self.cells);
        self.out.extend(lines);
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Paragraph | Tag::TableRow => {}
            Tag::Heading { .. } => {
                self.flush();
                self.blank();
                self.push_style(
                    Style::new()
                        .fg(self.theme.main)
                        .add_modifier(Modifier::BOLD),
                );
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.quotes += 1;
            }
            Tag::CodeBlock(_) => {
                self.flush();
                self.code = Some(String::new());
            }
            Tag::List(start) => {
                self.flush();
                self.lists.push(start);
            }
            Tag::Item => {
                self.flush();
                let bullet = match self.lists.last_mut() {
                    Some(Some(number)) => {
                        let text = format!("{number}. ");
                        *number += 1;
                        text
                    }
                    _ => "• ".to_owned(),
                };
                self.items.push(bullet.width());
                self.marker = Some(Marker {
                    text: bullet,
                    task: None,
                });
            }
            Tag::Emphasis => self.push_style(Style::new().add_modifier(Modifier::ITALIC)),
            Tag::Strong => self.push_style(Style::new().add_modifier(Modifier::BOLD)),
            Tag::Strikethrough => {
                self.push_style(Style::new().add_modifier(Modifier::CROSSED_OUT));
            }
            Tag::Link { dest_url, .. } | Tag::Image { dest_url, .. } => {
                let url = dest_url.to_string();
                self.link = Some(Link::Url(url));
                self.push_style(
                    Style::new()
                        .fg(self.theme.main)
                        .add_modifier(Modifier::UNDERLINED),
                );
            }
            Tag::TableHead => self.push_style(Style::new().add_modifier(Modifier::BOLD)),
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                self.flush();
                if self.items.is_empty() {
                    self.blank();
                }
            }
            TagEnd::Heading(_) => {
                self.flush();
                self.pop_style();
            }
            TagEnd::BlockQuote(_) => {
                self.flush();
                self.quotes = self.quotes.saturating_sub(1);
                self.blank();
            }
            TagEnd::CodeBlock => {
                if let Some(code) = self.code.take() {
                    self.code_block(&code);
                }
                self.blank();
            }
            TagEnd::List(_) => {
                self.flush();
                self.lists.pop();
                if self.lists.is_empty() {
                    self.blank();
                }
            }
            TagEnd::Item => {
                self.flush();
                self.items.pop();
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough => self.pop_style(),
            TagEnd::Link | TagEnd::Image => {
                self.link = None;
                self.pop_style();
            }
            TagEnd::TableCell => {
                let style = self.dim();
                self.pieces.push(Piece {
                    text: " │ ".to_owned(),
                    style,
                    link: None,
                });
            }
            TagEnd::TableHead => {
                self.pieces.pop();
                self.flush();
                self.pop_style();
            }
            TagEnd::TableRow => {
                self.pieces.pop();
                self.flush();
            }
            TagEnd::Table => self.blank(),
            _ => {}
        }
    }

    fn code_block(&mut self, code: &str) {
        let style = Style::new().fg(self.theme.fg).bg(self.theme.sel);
        let quote = self.quote_prefix();
        let lead = format!("{quote}{}", " ".repeat(self.indent()));
        let room = self.cells.saturating_sub(lead.width() + 2).max(1);
        for source in code.trim_end_matches('\n').split('\n') {
            let mut rows: Vec<String> = Vec::new();
            let mut row = String::new();
            let mut used = 0;
            for c in source.chars().map(|c| if c == '\t' { ' ' } else { c }) {
                let w = c.width().unwrap_or(0);
                if used + w > room {
                    rows.push(std::mem::take(&mut row));
                    used = 0;
                }
                row.push(c);
                used += w;
            }
            rows.push(row);
            for row in rows {
                let body = format!(" {row}");
                let fill = (room + 2).saturating_sub(body.width());
                self.out.push(MdLine {
                    spans: vec![
                        Span::raw(lead.clone()),
                        Span::styled(format!("{body}{}", " ".repeat(fill)), style),
                    ],
                    hits: Vec::new(),
                });
            }
        }
    }

    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) => {
                if let Some(code) = &mut self.code {
                    code.push_str(&text);
                } else {
                    self.text(&text);
                }
            }
            Event::Code(text) => {
                let style = self.style().fg(self.theme.acc).bg(self.theme.sel);
                self.pieces.push(Piece {
                    text: format!(" {text} "),
                    style,
                    link: self.link.clone(),
                });
            }
            Event::SoftBreak | Event::HardBreak => self.pieces.push(Piece {
                text: "\n".to_owned(),
                style: Style::new(),
                link: None,
            }),
            Event::Rule => {
                self.flush();
                self.out.push(MdLine {
                    spans: vec![Span::styled("─".repeat(self.cells.min(40)), self.dim())],
                    hits: Vec::new(),
                });
                self.blank();
            }
            Event::TaskListMarker(done) => {
                let index = self.tasks;
                self.tasks += 1;
                if let Some(marker) = &mut self.marker {
                    marker.text = if done { "☑ " } else { "☐ " }.to_owned();
                    marker.task = Some((index, done));
                }
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                let style = self.dim();
                self.pieces.push(Piece {
                    text: text.trim_end().to_owned(),
                    style,
                    link: None,
                });
            }
            _ => {}
        }
    }
}

/// The lines of a note in Markdown, wrapped to `cells`. The keys in `keys`
/// and web addresses in the text become links.
pub fn render(text: &str, theme: &Theme, keys: &Keys, cells: usize) -> Vec<MdLine> {
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut renderer = Renderer::new(theme, keys, cells.max(1));
    for event in Parser::new_ext(text, options) {
        renderer.event(event);
    }
    renderer.flush();
    while renderer.out.last().is_some_and(MdLine::is_blank) {
        renderer.out.pop();
    }
    renderer.out
}
