//! Measuring, cutting and wrapping text by terminal cells.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Cells a text takes.
pub fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// The text cut to `max` cells, with `…` when something was left out.
pub fn fit(text: &str, max: usize) -> String {
    if width(text) <= max {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > max {
            break;
        }
        out.push(c);
        used += w;
    }
    if max > 0 {
        out.push('…');
    }
    out
}

/// The text followed by spaces up to `cells`.
pub fn pad(text: &str, cells: usize) -> String {
    let missing = cells.saturating_sub(width(text));
    format!("{text}{}", " ".repeat(missing))
}

/// The text preceded by spaces up to `cells`.
pub fn pad_left(text: &str, cells: usize) -> String {
    let missing = cells.saturating_sub(width(text));
    format!("{}{text}", " ".repeat(missing))
}

/// Cells the spans of a line take.
pub fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(Span::width).sum()
}

/// A line of `cells` cells: the spans, then spaces in `fill`.
pub fn filled(mut spans: Vec<Span<'static>>, cells: usize, fill: Style) -> Line<'static> {
    let missing = cells.saturating_sub(spans_width(&spans));
    spans.push(Span::raw(" ".repeat(missing)));
    Line::from(spans).style(fill)
}

/// Wraps `text` at word boundaries to at most `cells` cells per line. Blank
/// lines and the indentation of each line are kept; a word longer than a
/// line is split.
pub fn wrap(text: &str, cells: usize) -> Vec<String> {
    let cells = cells.max(1);
    let mut lines = Vec::new();
    for source in text.lines() {
        let indent: String = source.chars().take_while(|c| *c == ' ').collect();
        let indent = if width(&indent) < cells {
            indent
        } else {
            String::new()
        };
        let mut current = indent.clone();
        let mut has_word = false;
        for word in source.split_whitespace() {
            let mut word = word.to_owned();
            loop {
                let gap = usize::from(has_word);
                if width(&current) + gap + width(&word) <= cells {
                    if has_word {
                        current.push(' ');
                    }
                    current.push_str(&word);
                    has_word = true;
                    break;
                }
                if has_word {
                    lines.push(std::mem::replace(&mut current, indent.clone()));
                    has_word = false;
                    continue;
                }
                let (head, tail) =
                    split_at_width(&word, cells.saturating_sub(width(&current)).max(1));
                current.push_str(&head);
                lines.push(std::mem::replace(&mut current, indent.clone()));
                word = tail;
                if word.is_empty() {
                    break;
                }
            }
        }
        lines.push(current);
    }
    lines
}

fn split_at_width(word: &str, cells: usize) -> (String, String) {
    let mut used = 0;
    let mut at = word.len();
    for (index, c) in word.char_indices() {
        let w = c.width().unwrap_or(0);
        if used + w > cells {
            at = index;
            break;
        }
        used += w;
    }
    if at == 0 {
        at = word.chars().next().map_or(0, char::len_utf8);
    }
    (word[..at].to_owned(), word[at..].to_owned())
}
