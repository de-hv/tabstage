//! The one-line text editor of the prompts.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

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
}
