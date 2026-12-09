//! The one-line text editor of the prompts.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use unicode_width::UnicodeWidthChar;

/// A line of text with a cursor; the cursor counts characters, not bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LineEditor {
    text: String,
    cursor: usize,
}

impl LineEditor {
    /// An editor holding `text`, with the cursor at its end.
    pub fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            cursor: text.chars().count(),
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// Characters before the cursor.
    pub const fn cursor(&self) -> usize {
        self.cursor
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    fn byte_at(&self, chars: usize) -> usize {
        self.text
            .char_indices()
            .nth(chars)
            .map_or(self.text.len(), |(at, _)| at)
    }

    pub fn insert(&mut self, c: char) {
        let at = self.byte_at(self.cursor);
        self.text.insert(at, c);
        self.cursor += 1;
    }

    /// Inserts pasted text on the line: line breaks become spaces and other
    /// control characters are dropped.
    pub fn insert_str(&mut self, pasted: &str) {
        for c in pasted.chars() {
            if c == '\n' || c == '\r' || c == '\t' {
                self.insert(' ');
            } else if !c.is_control() {
                self.insert(c);
            }
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let at = self.byte_at(self.cursor);
        self.text.remove(at);
    }

    pub fn delete(&mut self) {
        if self.cursor < self.len() {
            let at = self.byte_at(self.cursor);
            self.text.remove(at);
        }
    }

    pub const fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.len());
    }

    pub const fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.len();
    }

    /// Ctrl+U: everything before the cursor.
    pub fn kill_to_start(&mut self) {
        let at = self.byte_at(self.cursor);
        self.text.drain(..at);
        self.cursor = 0;
    }

    /// Ctrl+W: the word before the cursor, with the spaces after it.
    pub fn delete_word_back(&mut self) {
        let chars: Vec<char> = self.text.chars().collect();
        let mut start = self.cursor;
        while start > 0 && chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        let from = self.byte_at(start);
        let to = self.byte_at(self.cursor);
        self.text.drain(from..to);
        self.cursor = start;
    }

    /// Applies an editing key. Returns whether the text changed; keys the
    /// editor does not use (Enter, Esc…) change nothing.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        let before = self.text.clone();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        match key.code {
            KeyCode::Char('a') if ctrl => self.home(),
            KeyCode::Char('e') if ctrl => self.end(),
            KeyCode::Char('u') if ctrl => self.kill_to_start(),
            KeyCode::Char('w') if ctrl => self.delete_word_back(),
            KeyCode::Char(c) if !ctrl && !alt => self.insert(c),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left => self.left(),
            KeyCode::Right => self.right(),
            KeyCode::Home => self.home(),
            KeyCode::End => self.end(),
            _ => return false,
        }
        self.text != before
    }
}

/// The most characters a note holds, as in the desktop app.
pub const MAX_NOTE_LENGTH: usize = 20_000;
/// How many edits `Ctrl+Z` can take back.
const UNDO_LIMIT: usize = 200;
/// What the Tab key inserts.
const TAB: &str = "  ";

/// What a word is made of, for the word moves.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A multi-line text with a cursor and an undo history; columns count
/// characters, not bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextEditor {
    lines: Vec<String>,
    row: usize,
    col: usize,
    /// Column up and down try to keep while crossing shorter lines.
    want: usize,
    undo: Vec<Snapshot>,
    /// The last edit typed a word character, so the next one joins its undo step.
    typing: bool,
}

type Snapshot = (Vec<String>, usize, usize);

impl TextEditor {
    /// An editor holding `text`, with the cursor at its end.
    pub fn new(text: &str) -> Self {
        let mut lines: Vec<String> = text
            .replace("\r\n", "\n")
            .split('\n')
            .map(str::to_owned)
            .collect();
        if lines.is_empty() {
            lines.push(String::new());
        }
        let row = lines.len() - 1;
        let col = lines[row].chars().count();
        Self {
            lines,
            row,
            col,
            want: col,
            undo: Vec::new(),
            typing: false,
        }
    }

    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// The cursor as (line, column).
    #[cfg(test)]
    pub const fn cursor(&self) -> (usize, usize) {
        (self.row, self.col)
    }

    fn count(&self) -> usize {
        self.lines
            .iter()
            .map(|line| line.chars().count() + 1)
            .sum::<usize>()
            - 1
    }

    fn line_len(&self, row: usize) -> usize {
        self.lines[row].chars().count()
    }

    fn byte_at(&self, row: usize, chars: usize) -> usize {
        let line = &self.lines[row];
        line.char_indices()
            .nth(chars)
            .map_or(line.len(), |(at, _)| at)
    }

    fn remember(&mut self) {
        self.undo.push((self.lines.clone(), self.row, self.col));
        let extra = self.undo.len().saturating_sub(UNDO_LIMIT);
        self.undo.drain(..extra);
    }

    /// Starts an undo step, unless the edit continues the word being typed.
    fn edit(&mut self, typing: bool) {
        if !(typing && self.typing) {
            self.remember();
        }
        self.typing = typing;
    }

    fn settle(&mut self) {
        self.want = self.col;
    }

    pub fn undo(&mut self) -> bool {
        let Some((lines, row, col)) = self.undo.pop() else {
            return false;
        };
        self.lines = lines;
        self.row = row;
        self.col = col;
        self.typing = false;
        self.settle();
        true
    }

    pub fn insert(&mut self, c: char) {
        if c == '\n' {
            self.newline();
        } else if !c.is_control() && self.count() < MAX_NOTE_LENGTH {
            self.edit(!c.is_whitespace());
            let at = self.byte_at(self.row, self.col);
            self.lines[self.row].insert(at, c);
            self.col += 1;
            self.settle();
        }
    }

    pub fn newline(&mut self) {
        if self.count() >= MAX_NOTE_LENGTH {
            return;
        }
        self.edit(false);
        let at = self.byte_at(self.row, self.col);
        let rest = self.lines[self.row].split_off(at);
        self.row += 1;
        self.lines.insert(self.row, rest);
        self.col = 0;
        self.settle();
    }

    /// Inserts pasted text, keeping its line breaks; other control
    /// characters are dropped and what does not fit in a note is cut.
    pub fn insert_str(&mut self, pasted: &str) {
        self.edit(false);
        self.typing = false;
        let pasted = pasted.replace("\r\n", "\n").replace('\r', "\n");
        for c in pasted.chars() {
            if self.count() >= MAX_NOTE_LENGTH {
                break;
            }
            match c {
                '\n' => {
                    let at = self.byte_at(self.row, self.col);
                    let rest = self.lines[self.row].split_off(at);
                    self.row += 1;
                    self.lines.insert(self.row, rest);
                    self.col = 0;
                }
                '\t' => {
                    for space in TAB.chars() {
                        let at = self.byte_at(self.row, self.col);
                        self.lines[self.row].insert(at, space);
                        self.col += 1;
                    }
                }
                c if !c.is_control() => {
                    let at = self.byte_at(self.row, self.col);
                    self.lines[self.row].insert(at, c);
                    self.col += 1;
                }
                _ => {}
            }
        }
        self.settle();
    }

    pub fn backspace(&mut self) {
        if self.col == 0 && self.row == 0 {
            return;
        }
        self.edit(false);
        if self.col == 0 {
            let line = self.lines.remove(self.row);
            self.row -= 1;
            self.col = self.line_len(self.row);
            self.lines[self.row].push_str(&line);
        } else {
            self.col -= 1;
            let at = self.byte_at(self.row, self.col);
            self.lines[self.row].remove(at);
        }
        self.settle();
    }

    pub fn delete(&mut self) {
        let len = self.line_len(self.row);
        if self.col >= len && self.row + 1 == self.lines.len() {
            return;
        }
        self.edit(false);
        if self.col >= len {
            let next = self.lines.remove(self.row + 1);
            self.lines[self.row].push_str(&next);
        } else {
            let at = self.byte_at(self.row, self.col);
            self.lines[self.row].remove(at);
        }
        self.settle();
    }

    pub fn left(&mut self) {
        if self.col > 0 {
            self.col -= 1;
        } else if self.row > 0 {
            self.row -= 1;
            self.col = self.line_len(self.row);
        }
        self.settle();
    }

    pub fn right(&mut self) {
        if self.col < self.line_len(self.row) {
            self.col += 1;
        } else if self.row + 1 < self.lines.len() {
            self.row += 1;
            self.col = 0;
        }
        self.settle();
    }

    /// Moves `delta` lines, keeping the column the cursor wanted.
    pub fn vertical(&mut self, delta: isize) {
        let last = self.lines.len() - 1;
        self.row = self.row.saturating_add_signed(delta).min(last);
        self.col = self.want.min(self.line_len(self.row));
        self.typing = false;
    }

    pub fn home(&mut self) {
        self.col = 0;
        self.settle();
    }

    pub fn end(&mut self) {
        self.col = self.line_len(self.row);
        self.settle();
    }

    pub fn doc_start(&mut self) {
        self.row = 0;
        self.home();
    }

    pub fn doc_end(&mut self) {
        self.row = self.lines.len() - 1;
        self.end();
    }

    pub fn word_left(&mut self) {
        if self.col == 0 {
            self.left();
            return;
        }
        let chars: Vec<char> = self.lines[self.row].chars().collect();
        while self.col > 0 && !is_word(chars[self.col - 1]) {
            self.col -= 1;
        }
        while self.col > 0 && is_word(chars[self.col - 1]) {
            self.col -= 1;
        }
        self.settle();
    }

    pub fn word_right(&mut self) {
        let chars: Vec<char> = self.lines[self.row].chars().collect();
        if self.col >= chars.len() {
            self.right();
            return;
        }
        while self.col < chars.len() && !is_word(chars[self.col]) {
            self.col += 1;
        }
        while self.col < chars.len() && is_word(chars[self.col]) {
            self.col += 1;
        }
        self.settle();
    }

    /// Ctrl+W: the word before the cursor, with the spaces after it.
    pub fn delete_word_back(&mut self) {
        if self.col == 0 {
            self.backspace();
            return;
        }
        self.edit(false);
        let chars: Vec<char> = self.lines[self.row].chars().collect();
        let mut start = self.col;
        while start > 0 && chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        let from = self.byte_at(self.row, start);
        let to = self.byte_at(self.row, self.col);
        self.lines[self.row].drain(from..to);
        self.col = start;
        self.settle();
    }

    /// Ctrl+U: the line before the cursor.
    pub fn kill_to_start(&mut self) {
        self.edit(false);
        let to = self.byte_at(self.row, self.col);
        self.lines[self.row].drain(..to);
        self.col = 0;
        self.settle();
    }

    /// Ctrl+K: the line after the cursor.
    pub fn kill_to_end(&mut self) {
        self.edit(false);
        let from = self.byte_at(self.row, self.col);
        self.lines[self.row].truncate(from);
    }

    /// Applies an editing key; `page` is how many lines PageUp and PageDown
    /// move. Returns whether the text changed. Keys the editor does not use
    /// (Esc, Ctrl+S…) change nothing.
    pub fn handle_key(&mut self, key: KeyEvent, page: usize) -> bool {
        let before = self.lines.clone();
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let page = isize::try_from(page.max(1)).unwrap_or(1);
        match key.code {
            KeyCode::Char('z') if ctrl => {
                self.undo();
            }
            KeyCode::Char('a') if ctrl => self.home(),
            KeyCode::Char('e') if ctrl => self.end(),
            KeyCode::Char('u') if ctrl => self.kill_to_start(),
            KeyCode::Char('k') if ctrl => self.kill_to_end(),
            KeyCode::Char('w') if ctrl => self.delete_word_back(),
            KeyCode::Char('b') if alt => self.word_left(),
            KeyCode::Char('f') if alt => self.word_right(),
            KeyCode::Char(c) if !ctrl && !alt => self.insert(c),
            KeyCode::Enter if !ctrl && !alt => self.newline(),
            KeyCode::Tab => self.insert_str("\t"),
            KeyCode::Backspace if alt => self.delete_word_back(),
            KeyCode::Backspace => self.backspace(),
            KeyCode::Delete => self.delete(),
            KeyCode::Left if ctrl || alt => self.word_left(),
            KeyCode::Right if ctrl || alt => self.word_right(),
            KeyCode::Left => self.left(),
            KeyCode::Right => self.right(),
            KeyCode::Up => self.vertical(-1),
            KeyCode::Down => self.vertical(1),
            KeyCode::PageUp => self.vertical(-page),
            KeyCode::PageDown => self.vertical(page),
            KeyCode::Home if ctrl => self.doc_start(),
            KeyCode::End if ctrl => self.doc_end(),
            KeyCode::Home => self.home(),
            KeyCode::End => self.end(),
            _ => return false,
        }
        self.lines != before
    }

    /// The text cut into rows of at most `cells` cells, and where the cursor
    /// is among them as (row, cell). One cell is left free for the cursor.
    pub fn visual_rows(&self, cells: usize) -> (Vec<String>, usize, usize) {
        let room = cells.saturating_sub(1).max(1);
        let mut rows = Vec::new();
        let mut cursor = (0, 0);
        for (at, line) in self.lines.iter().enumerate() {
            let mut current = String::new();
            let mut used = 0;
            let mut found = false;
            for (index, c) in line.chars().enumerate() {
                let w = c.width().unwrap_or(0);
                if used + w > room {
                    rows.push(std::mem::take(&mut current));
                    used = 0;
                }
                if at == self.row && index == self.col {
                    cursor = (rows.len(), used);
                    found = true;
                }
                current.push(c);
                used += w;
            }
            if at == self.row && !found {
                cursor = (rows.len(), used);
            }
            rows.push(current);
        }
        (rows, cursor.0, cursor.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn typing_inserts_at_the_cursor_and_moves_it() {
        let mut editor = LineEditor::new("ac");
        editor.left();
        editor.insert('b');
        assert_eq!(editor.text(), "abc");
        assert_eq!(editor.cursor(), 2);
    }

    #[test]
    fn backspace_delete_and_the_edges_do_nothing_past_the_ends() {
        let mut editor = LineEditor::new("añb");
        editor.home();
        editor.backspace();
        editor.right();
        editor.delete();
        assert_eq!(editor.text(), "ab");
        editor.end();
        editor.delete();
        editor.backspace();
        assert_eq!(editor.text(), "a");
    }

    #[test]
    fn ctrl_keys_jump_and_kill() {
        let ctrl = |c| key(KeyCode::Char(c), KeyModifiers::CONTROL);
        let mut editor = LineEditor::new("one two three");
        assert!(editor.handle_key(ctrl('w')));
        assert_eq!(editor.text(), "one two ");
        assert!(editor.handle_key(ctrl('w')));
        assert_eq!(editor.text(), "one ");
        editor.handle_key(ctrl('a'));
        assert_eq!(editor.cursor(), 0);
        editor.handle_key(ctrl('e'));
        assert_eq!(editor.cursor(), 4);
        editor.left();
        assert!(editor.handle_key(ctrl('u')));
        assert_eq!(editor.text(), " ");
        assert_eq!(editor.cursor(), 0);
    }

    #[test]
    fn paste_flattens_line_breaks_and_drops_control_characters() {
        let mut editor = LineEditor::new("x");
        editor.insert_str("a\nb\r\n\u{1b}c");
        assert_eq!(editor.text(), "xa b  c");
    }

    fn text_key(editor: &mut TextEditor, code: KeyCode, modifiers: KeyModifiers) -> bool {
        editor.handle_key(key(code, modifiers), 3)
    }

    fn press(editor: &mut TextEditor, code: KeyCode) -> bool {
        text_key(editor, code, KeyModifiers::NONE)
    }

    #[test]
    fn the_text_editor_starts_at_the_end_and_enter_splits_lines() {
        let mut editor = TextEditor::new("one\ntwo");
        assert_eq!(editor.cursor(), (1, 3));
        press(&mut editor, KeyCode::Left);
        press(&mut editor, KeyCode::Enter);
        assert_eq!(editor.text(), "one\ntw\no");
        assert_eq!(editor.cursor(), (2, 0));
    }

    #[test]
    fn backspace_and_delete_join_lines() {
        let mut editor = TextEditor::new("ab\ncd");
        editor.doc_start();
        editor.vertical(1);
        press(&mut editor, KeyCode::Backspace);
        assert_eq!(editor.text(), "abcd");
        assert_eq!(editor.cursor(), (0, 2));
        press(&mut editor, KeyCode::Enter);
        press(&mut editor, KeyCode::Up);
        editor.end();
        press(&mut editor, KeyCode::Delete);
        assert_eq!(editor.text(), "abcd");
    }

    #[test]
    fn up_and_down_keep_the_wanted_column_across_short_lines() {
        let mut editor = TextEditor::new("long line\nx\nanother one");
        editor.doc_start();
        for _ in 0..5 {
            editor.right();
        }
        press(&mut editor, KeyCode::Down);
        assert_eq!(editor.cursor(), (1, 1));
        press(&mut editor, KeyCode::Down);
        assert_eq!(editor.cursor(), (2, 5));
        press(&mut editor, KeyCode::Down);
        assert_eq!(editor.cursor(), (2, 5), "no line below");
    }

    #[test]
    fn home_end_word_moves_and_page_keys() {
        let mut editor = TextEditor::new("alpha beta_gamma delta\n2\n3\n4\n5");
        editor.doc_start();
        text_key(&mut editor, KeyCode::Right, KeyModifiers::CONTROL);
        assert_eq!(editor.cursor(), (0, 5));
        text_key(&mut editor, KeyCode::Right, KeyModifiers::ALT);
        assert_eq!(editor.cursor(), (0, 16));
        text_key(&mut editor, KeyCode::Left, KeyModifiers::CONTROL);
        assert_eq!(editor.cursor(), (0, 6));
        press(&mut editor, KeyCode::End);
        assert_eq!(editor.cursor(), (0, 22));
        press(&mut editor, KeyCode::Home);
        assert_eq!(editor.cursor(), (0, 0));
        press(&mut editor, KeyCode::PageDown);
        assert_eq!(editor.cursor().0, 3);
        press(&mut editor, KeyCode::PageUp);
        assert_eq!(editor.cursor().0, 0);
        text_key(&mut editor, KeyCode::End, KeyModifiers::CONTROL);
        assert_eq!(editor.cursor(), (4, 1));
        text_key(&mut editor, KeyCode::Home, KeyModifiers::CONTROL);
        assert_eq!(editor.cursor(), (0, 0));
    }

    #[test]
    fn paste_keeps_lines_and_tabs_become_spaces() {
        let mut editor = TextEditor::new("x");
        editor.insert_str("a\r\nb\tc\u{1b}");
        assert_eq!(editor.text(), "xa\nb  c");
        assert_eq!(editor.cursor(), (1, 4));
    }

    #[test]
    fn undo_takes_back_typing_by_words_and_other_edits_one_by_one() {
        let mut editor = TextEditor::new("");
        for c in "hello world".chars() {
            editor.insert(c);
        }
        text_key(&mut editor, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "hello ");
        text_key(&mut editor, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "hello");
        editor.insert_str("\nfoo");
        press(&mut editor, KeyCode::Backspace);
        text_key(&mut editor, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "hello\nfoo");
        text_key(&mut editor, KeyCode::Char('z'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "hello");
    }

    #[test]
    fn kills_and_word_delete_work_on_the_current_line() {
        let mut editor = TextEditor::new("one two\nthree four");
        text_key(&mut editor, KeyCode::Char('w'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "one two\nthree ");
        text_key(&mut editor, KeyCode::Char('u'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "one two\n");
        editor.vertical(-1);
        editor.home();
        editor.right();
        text_key(&mut editor, KeyCode::Char('k'), KeyModifiers::CONTROL);
        assert_eq!(editor.text(), "o\n");
    }

    #[test]
    fn a_note_holds_at_most_twenty_thousand_characters() {
        let mut editor = TextEditor::new(&"a".repeat(MAX_NOTE_LENGTH));
        editor.insert('b');
        editor.insert('\n');
        editor.insert_str("more");
        assert_eq!(editor.text().chars().count(), MAX_NOTE_LENGTH);
    }

    #[test]
    fn visual_rows_wrap_by_cells_and_place_the_cursor() {
        let mut editor = TextEditor::new("abcdefghij\nk");
        let (rows, row, cell) = editor.visual_rows(6);
        assert_eq!(rows, ["abcde", "fghij", "k"]);
        assert_eq!((row, cell), (2, 1));
        editor.vertical(-1);
        editor.end();
        let (_, row, cell) = editor.visual_rows(6);
        assert_eq!((row, cell), (1, 5), "a free cell is kept for the cursor");
        let wide = TextEditor::new("ñ漢字");
        assert_eq!(wide.visual_rows(5).0, ["ñ漢", "字"]);
    }

    #[test]
    fn keys_the_editor_does_not_use_change_nothing() {
        let mut editor = TextEditor::new("a");
        assert!(!press(&mut editor, KeyCode::Esc));
        assert!(!text_key(
            &mut editor,
            KeyCode::Char('s'),
            KeyModifiers::CONTROL
        ));
        assert_eq!(editor.text(), "a");
    }
}
