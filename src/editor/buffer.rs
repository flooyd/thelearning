//! The editor's text model. Pure logic: no macroquad, fully unit-tested.
//!
//! - Text is a `Vec<String>` of lines without `\n`; tabs are never stored
//!   (converted to 4 spaces) so columns map 1:1 to monospace cells.
//! - Columns are **char** indices (not bytes), matching rustc's diagnostic
//!   columns (1-based there, 0-based here).
//! - Undo stores whole-buffer snapshots (puzzle code is tiny). Consecutive
//!   typing is coalesced into one undo step per word.

pub const INDENT: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

impl Pos {
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}

#[derive(Debug, Clone)]
struct Snapshot {
    lines: Vec<String>,
    cursor: Pos,
    anchor: Option<Pos>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EditKind {
    None,
    Typing,
    Deleting,
}

#[derive(Debug, Clone)]
pub struct Buffer {
    lines: Vec<String>,
    cursor: Pos,
    /// Selection is `anchor..cursor` (either order) when `Some`.
    anchor: Option<Pos>,
    /// Column to aim for when moving up/down through short lines.
    preferred_col: Option<usize>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    last_edit: EditKind,
    /// Bumped on every text change; lets views cache derived data.
    revision: u64,
}

fn char_count(s: &str) -> usize {
    s.chars().count()
}

/// Byte index of char column `col` in `s` (clamped to the end).
fn byte_at(s: &str, col: usize) -> usize {
    s.char_indices().nth(col).map_or(s.len(), |(i, _)| i)
}

fn leading_ws(s: &str) -> usize {
    s.chars().take_while(|c| *c == ' ').count()
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn closer_for(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        _ => None,
    }
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\t', "    ")
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        let text = normalize(text);
        let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
        // Puzzle TOML strings start with a newline after `"""`; strip one
        // leading empty line and trailing empties, but keep one final line.
        if lines.len() > 1 && lines[0].is_empty() {
            lines.remove(0);
        }
        while lines.len() > 1 && lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        Self {
            lines,
            cursor: Pos::default(),
            anchor: None,
            preferred_col: None,
            undo: Vec::new(),
            redo: Vec::new(),
            last_edit: EditKind::None,
            revision: 0,
        }
    }

    // ----- queries ----------------------------------------------------------

    pub fn text(&self) -> String {
        let mut s = self.lines.join("\n");
        s.push('\n');
        s
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    pub fn line_len(&self, line: usize) -> usize {
        self.lines.get(line).map_or(0, |l| char_count(l))
    }

    pub fn cursor(&self) -> Pos {
        self.cursor
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Ordered `(start, end)` of the selection, if non-empty.
    pub fn selection(&self) -> Option<(Pos, Pos)> {
        let a = self.anchor?;
        if a == self.cursor {
            return None;
        }
        Some((a.min(self.cursor), a.max(self.cursor)))
    }

    pub fn selected_text(&self) -> Option<String> {
        let (s, e) = self.selection()?;
        Some(self.slice(s, e))
    }

    fn slice(&self, s: Pos, e: Pos) -> String {
        if s.line == e.line {
            let l = &self.lines[s.line];
            return l[byte_at(l, s.col)..byte_at(l, e.col)].to_string();
        }
        let mut out = String::new();
        let first = &self.lines[s.line];
        out.push_str(&first[byte_at(first, s.col)..]);
        for l in &self.lines[s.line + 1..e.line] {
            out.push('\n');
            out.push_str(l);
        }
        out.push('\n');
        let last = &self.lines[e.line];
        out.push_str(&last[..byte_at(last, e.col)]);
        out
    }

    fn clamp(&self, p: Pos) -> Pos {
        let line = p.line.min(self.lines.len() - 1);
        Pos::new(line, p.col.min(self.line_len(line)))
    }

    fn char_before(&self) -> Option<char> {
        let l = &self.lines[self.cursor.line];
        self.cursor
            .col
            .checked_sub(1)
            .and_then(|c| l.chars().nth(c))
    }

    fn char_after(&self) -> Option<char> {
        self.lines[self.cursor.line].chars().nth(self.cursor.col)
    }

    // ----- cursor movement -----------------------------------------------------

    /// Move the cursor; `select` extends the selection (Shift held).
    pub fn move_to(&mut self, p: Pos, select: bool) {
        if select {
            if self.anchor.is_none() {
                self.anchor = Some(self.cursor);
            }
        } else {
            self.anchor = None;
        }
        self.cursor = self.clamp(p);
        self.last_edit = EditKind::None;
    }

    pub fn left(&mut self, select: bool) {
        self.preferred_col = None;
        if let (Some((s, _)), false) = (self.selection(), select) {
            return self.move_to(s, false);
        }
        let c = self.cursor;
        let p = if c.col > 0 {
            Pos::new(c.line, c.col - 1)
        } else if c.line > 0 {
            Pos::new(c.line - 1, self.line_len(c.line - 1))
        } else {
            c
        };
        self.move_to(p, select);
    }

    pub fn right(&mut self, select: bool) {
        self.preferred_col = None;
        if let (Some((_, e)), false) = (self.selection(), select) {
            return self.move_to(e, false);
        }
        let c = self.cursor;
        let p = if c.col < self.line_len(c.line) {
            Pos::new(c.line, c.col + 1)
        } else if c.line + 1 < self.lines.len() {
            Pos::new(c.line + 1, 0)
        } else {
            c
        };
        self.move_to(p, select);
    }

    pub fn vertical(&mut self, delta: isize, select: bool) {
        let want = *self.preferred_col.get_or_insert(self.cursor.col);
        let line =
            (self.cursor.line as isize + delta).clamp(0, self.lines.len() as isize - 1) as usize;
        let p = if line == self.cursor.line && delta < 0 {
            Pos::new(0, 0)
        } else if line == self.cursor.line && delta > 0 {
            Pos::new(line, self.line_len(line))
        } else {
            Pos::new(line, want)
        };
        self.move_to(p, select);
        self.preferred_col = Some(want);
    }

    pub fn up(&mut self, select: bool) {
        self.vertical(-1, select);
    }

    pub fn down(&mut self, select: bool) {
        self.vertical(1, select);
    }

    /// Smart Home: first non-space char, or column 0 if already there.
    pub fn home(&mut self, select: bool) {
        self.preferred_col = None;
        let ws = leading_ws(&self.lines[self.cursor.line]);
        let col = if self.cursor.col == ws { 0 } else { ws };
        self.move_to(Pos::new(self.cursor.line, col), select);
    }

    pub fn end(&mut self, select: bool) {
        self.preferred_col = None;
        let l = self.cursor.line;
        self.move_to(Pos::new(l, self.line_len(l)), select);
    }

    pub fn doc_start(&mut self, select: bool) {
        self.preferred_col = None;
        self.move_to(Pos::new(0, 0), select);
    }

    pub fn doc_end(&mut self, select: bool) {
        self.preferred_col = None;
        let l = self.lines.len() - 1;
        self.move_to(Pos::new(l, self.line_len(l)), select);
    }

    pub fn word_left(&mut self, select: bool) {
        self.preferred_col = None;
        let c = self.cursor;
        if c.col == 0 {
            return self.left(select);
        }
        let chars: Vec<char> = self.lines[c.line].chars().collect();
        let mut i = c.col;
        while i > 0 && chars[i - 1] == ' ' {
            i -= 1;
        }
        if i > 0 && is_word(chars[i - 1]) {
            while i > 0 && is_word(chars[i - 1]) {
                i -= 1;
            }
        } else {
            i = i.saturating_sub(1);
        }
        self.move_to(Pos::new(c.line, i), select);
    }

    pub fn word_right(&mut self, select: bool) {
        self.preferred_col = None;
        let c = self.cursor;
        let chars: Vec<char> = self.lines[c.line].chars().collect();
        if c.col >= chars.len() {
            return self.right(select);
        }
        let mut i = c.col;
        if is_word(chars[i]) {
            while i < chars.len() && is_word(chars[i]) {
                i += 1;
            }
        } else {
            i += 1;
        }
        while i < chars.len() && chars[i] == ' ' {
            i += 1;
        }
        self.move_to(Pos::new(c.line, i), select);
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(Pos::new(0, 0));
        let l = self.lines.len() - 1;
        self.cursor = Pos::new(l, self.line_len(l));
        self.last_edit = EditKind::None;
    }

    // ----- editing ---------------------------------------------------------------

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            lines: self.lines.clone(),
            cursor: self.cursor,
            anchor: self.anchor,
        }
    }

    /// Record an undo point unless this edit continues the previous one.
    fn begin_edit(&mut self, kind: EditKind, boundary: bool) {
        if kind == EditKind::None || kind != self.last_edit || boundary {
            self.undo.push(self.snapshot());
            if self.undo.len() > 500 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
        self.last_edit = kind;
        self.preferred_col = None;
        self.revision += 1;
    }

    /// Remove the selected text (if any), leaving the cursor at its start.
    fn delete_selection_raw(&mut self) -> bool {
        let Some((s, e)) = self.selection() else {
            self.anchor = None;
            return false;
        };
        let tail = {
            let last = &self.lines[e.line];
            last[byte_at(last, e.col)..].to_string()
        };
        let first = &mut self.lines[s.line];
        first.truncate(byte_at(first, s.col));
        first.push_str(&tail);
        self.lines.drain(s.line + 1..=e.line);
        self.cursor = s;
        self.anchor = None;
        true
    }

    fn insert_raw(&mut self, text: &str) {
        let c = self.cursor;
        let line = &self.lines[c.line];
        let at = byte_at(line, c.col);
        let (before, after) = (line[..at].to_string(), line[at..].to_string());
        let mut parts = text.split('\n');
        let first = parts.next().unwrap_or("");
        let rest: Vec<&str> = parts.collect();
        if rest.is_empty() {
            self.lines[c.line] = format!("{before}{first}{after}");
            self.cursor = Pos::new(c.line, c.col + char_count(first));
            return;
        }
        self.lines[c.line] = format!("{before}{first}");
        let last = rest[rest.len() - 1];
        let mut new_lines: Vec<String> = rest[..rest.len() - 1]
            .iter()
            .map(|s| s.to_string())
            .collect();
        new_lines.push(format!("{last}{after}"));
        let n = new_lines.len();
        for (i, l) in new_lines.into_iter().enumerate() {
            self.lines.insert(c.line + 1 + i, l);
        }
        self.cursor = Pos::new(c.line + n, char_count(last));
    }

    /// Paste or programmatic insert: replaces the selection, one undo step.
    pub fn insert_text(&mut self, text: &str) {
        self.begin_edit(EditKind::None, true);
        self.delete_selection_raw();
        self.insert_raw(&normalize(text));
    }

    /// A typed character, with bracket/quote pairing and `}` auto-dedent.
    pub fn type_char(&mut self, ch: char) {
        if ch == '\n' {
            return self.newline();
        }
        if ch == '\t' {
            return self.indent();
        }
        let boundary = ch == ' ' && self.char_before().is_some_and(|c| c != ' ');
        self.begin_edit(EditKind::Typing, boundary);
        let had_selection = self.delete_selection_raw();

        // Typing a closer that's already next: just step over it.
        if !had_selection && matches!(ch, ')' | ']' | '}' | '"') && self.char_after() == Some(ch) {
            self.cursor.col += 1;
            return;
        }
        // `}` on a whitespace-only line: dedent one level first.
        if ch == '}' {
            let line = &self.lines[self.cursor.line];
            if line.chars().all(|c| c == ' ') && self.cursor.col >= INDENT {
                let new_len = (leading_ws(line) - INDENT) / INDENT * INDENT;
                self.lines[self.cursor.line] = " ".repeat(new_len);
                self.cursor.col = new_len;
            }
        }
        // Auto-pair, but not for a quote right after a word char (e.g. lifetimes,
        // or closing a string the player is typing) or before a word char.
        if let Some(close) = closer_for(ch) {
            let after_ok = self.char_after().is_none_or(|c| !is_word(c));
            let quote_ok = ch != '"' || self.char_before().is_none_or(|c| !is_word(c) && c != '"');
            if after_ok && quote_ok {
                self.insert_raw(&format!("{ch}{close}"));
                self.cursor.col -= 1;
                return;
            }
        }
        self.insert_raw(&ch.to_string());
    }

    /// Enter: keep indentation, indent after an opener, and split `{|}` onto
    /// three lines.
    pub fn newline(&mut self) {
        self.begin_edit(EditKind::None, true);
        self.delete_selection_raw();
        let indent = leading_ws(&self.lines[self.cursor.line]).min(self.cursor.col);
        let before = self.char_before();
        let after = self.char_after();
        let opens = matches!(before, Some('{' | '(' | '['));
        let inner = indent + if opens { INDENT } else { 0 };
        // Drop spaces that would trail the cursor onto the new line.
        let line = &mut self.lines[self.cursor.line];
        let at = byte_at(line, self.cursor.col);
        let rest_trimmed = line[at..].trim_start().to_string();
        line.truncate(at);
        line.push_str(&rest_trimmed);
        let closes = opens
            && matches!(
                (before, after),
                (Some('{'), Some('}')) | (Some('('), Some(')')) | (Some('['), Some(']'))
            );
        if closes {
            self.insert_raw(&format!("\n{}\n{}", " ".repeat(inner), " ".repeat(indent)));
            self.cursor = Pos::new(self.cursor.line - 1, inner);
        } else {
            self.insert_raw(&format!("\n{}", " ".repeat(inner)));
        }
    }

    pub fn backspace(&mut self) {
        if self.selection().is_some() {
            self.begin_edit(EditKind::None, true);
            self.delete_selection_raw();
            return;
        }
        let c = self.cursor;
        if c.col == 0 && c.line == 0 {
            return;
        }
        self.begin_edit(EditKind::Deleting, false);
        if c.col == 0 {
            let line = self.lines.remove(c.line);
            let prev_len = self.line_len(c.line - 1);
            self.lines[c.line - 1].push_str(&line);
            self.cursor = Pos::new(c.line - 1, prev_len);
            return;
        }
        let line = &self.lines[c.line];
        // In leading whitespace: delete back to the previous indent stop.
        let n = if c.col <= leading_ws(line) && c.col > 0 {
            (c.col - 1) % INDENT + 1
        } else {
            1
        };
        // Deleting an opener of an empty pair deletes the closer too.
        let pair = n == 1
            && closer_for(self.char_before().unwrap_or(' '))
                .is_some_and(|cl| self.char_after() == Some(cl));
        let start = byte_at(line, c.col - n);
        let end = byte_at(line, c.col + usize::from(pair));
        self.lines[c.line].replace_range(start..end, "");
        self.cursor.col -= n;
    }

    pub fn delete_forward(&mut self) {
        if self.selection().is_some() {
            self.begin_edit(EditKind::None, true);
            self.delete_selection_raw();
            return;
        }
        let c = self.cursor;
        if c.col < self.line_len(c.line) {
            self.begin_edit(EditKind::Deleting, false);
            let line = &mut self.lines[c.line];
            let (s, e) = (byte_at(line, c.col), byte_at(line, c.col + 1));
            line.replace_range(s..e, "");
        } else if c.line + 1 < self.lines.len() {
            self.begin_edit(EditKind::Deleting, false);
            let next = self.lines.remove(c.line + 1);
            self.lines[c.line].push_str(&next);
        }
    }

    /// Ctrl+Backspace.
    pub fn delete_word_back(&mut self) {
        if self.selection().is_none() {
            let end = self.cursor;
            self.word_left(false);
            self.anchor = Some(end);
        }
        self.backspace();
    }

    fn selected_lines(&self) -> (usize, usize) {
        match self.selection() {
            Some((s, e)) => (
                s.line,
                if e.col == 0 && e.line > s.line {
                    e.line - 1
                } else {
                    e.line
                },
            ),
            None => (self.cursor.line, self.cursor.line),
        }
    }

    /// Tab: indent selected lines, or insert spaces to the next tab stop.
    pub fn indent(&mut self) {
        self.begin_edit(EditKind::None, true);
        if self.selection().is_some_and(|(s, e)| s.line != e.line) {
            let (a, b) = self.selected_lines();
            for l in &mut self.lines[a..=b] {
                l.insert_str(0, &" ".repeat(INDENT));
            }
            if let Some(anc) = &mut self.anchor {
                anc.col += INDENT;
            }
            self.cursor.col += INDENT;
            return;
        }
        self.delete_selection_raw();
        let n = INDENT - self.cursor.col % INDENT;
        self.insert_raw(&" ".repeat(n));
    }

    /// Shift+Tab: dedent the current or selected lines.
    pub fn outdent(&mut self) {
        self.begin_edit(EditKind::None, true);
        let (a, b) = self.selected_lines();
        for l in a..=b {
            let n = leading_ws(&self.lines[l]).min(INDENT);
            self.lines[l].replace_range(..n, "");
            if l == self.cursor.line {
                self.cursor.col = self.cursor.col.saturating_sub(n);
            }
            if let Some(anc) = &mut self.anchor
                && anc.line == l
            {
                anc.col = anc.col.saturating_sub(n);
            }
        }
    }

    pub fn undo(&mut self) {
        if let Some(s) = self.undo.pop() {
            self.redo.push(self.snapshot());
            self.restore(s);
        }
    }

    pub fn redo(&mut self) {
        if let Some(s) = self.redo.pop() {
            self.undo.push(self.snapshot());
            self.restore(s);
        }
    }

    fn restore(&mut self, s: Snapshot) {
        self.lines = s.lines;
        self.cursor = s.cursor;
        self.anchor = s.anchor;
        self.last_edit = EditKind::None;
        self.preferred_col = None;
        self.revision += 1;
    }

    /// Replace everything (e.g. "reset to starter"); undoable.
    pub fn set_text(&mut self, text: &str) {
        self.begin_edit(EditKind::None, true);
        let fresh = Buffer::new(text);
        self.lines = fresh.lines;
        self.cursor = Pos::default();
        self.anchor = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(text: &str, line: usize, col: usize) -> Buffer {
        let mut b = Buffer::new(text);
        b.move_to(Pos::new(line, col), false);
        b
    }

    #[test]
    fn new_strips_toml_leading_newline_and_tabs() {
        let b = Buffer::new("\nfn main() {\n\tx\n}\n");
        assert_eq!(b.lines(), ["fn main() {", "    x", "}"]);
        assert_eq!(b.text(), "fn main() {\n    x\n}\n");
    }

    #[test]
    fn typing_and_undo_coalesce_by_word() {
        let mut b = Buffer::new("");
        for c in "let x".chars() {
            b.type_char(c);
        }
        assert_eq!(b.lines()[0], "let x");
        b.undo();
        assert_eq!(b.lines()[0], "let");
        b.undo();
        assert_eq!(b.lines()[0], "");
        b.redo();
        b.redo();
        assert_eq!(b.lines()[0], "let x");
    }

    #[test]
    fn brackets_pair_and_step_over() {
        let mut b = Buffer::new("");
        b.type_char('(');
        assert_eq!(b.lines()[0], "()");
        assert_eq!(b.cursor().col, 1);
        b.type_char(')');
        assert_eq!(b.lines()[0], "()");
        assert_eq!(b.cursor().col, 2);
    }

    #[test]
    fn no_pairing_before_word_or_for_lifetime_quote() {
        let mut b = buf("x", 0, 0);
        b.type_char('(');
        assert_eq!(b.lines()[0], "(x");
        let mut b = buf("&a", 0, 2);
        b.type_char('"');
        assert_eq!(b.lines()[0], "&a\"");
    }

    #[test]
    fn backspace_removes_empty_pair() {
        let mut b = Buffer::new("");
        b.type_char('[');
        b.backspace();
        assert_eq!(b.lines()[0], "");
    }

    #[test]
    fn enter_between_braces_splits_and_indents() {
        let mut b = buf("fn main() {}", 0, 11);
        b.newline();
        assert_eq!(b.lines(), ["fn main() {", "    ", "}"]);
        assert_eq!(b.cursor(), Pos::new(1, 4));
    }

    #[test]
    fn enter_keeps_indent() {
        let mut b = buf("    let x = 1;", 0, 14);
        b.newline();
        assert_eq!(b.lines()[1], "    ");
        assert_eq!(b.cursor(), Pos::new(1, 4));
    }

    #[test]
    fn closing_brace_dedents() {
        let mut b = buf("        ", 0, 8);
        b.type_char('}');
        assert_eq!(b.lines()[0], "    }");
    }

    #[test]
    fn backspace_in_indent_removes_to_tab_stop() {
        let mut b = buf("        x", 0, 8);
        b.backspace();
        assert_eq!(b.lines()[0], "    x");
    }

    #[test]
    fn backspace_at_line_start_joins() {
        let mut b = buf("ab\ncd", 1, 0);
        b.backspace();
        assert_eq!(b.lines(), ["abcd"]);
        assert_eq!(b.cursor(), Pos::new(0, 2));
    }

    #[test]
    fn selection_replace_and_multiline_delete() {
        let mut b = buf("hello\nworld", 0, 2);
        b.move_to(Pos::new(1, 3), true);
        assert_eq!(b.selected_text().unwrap(), "llo\nwor");
        b.type_char('X');
        assert_eq!(b.lines(), ["heXld"]);
    }

    #[test]
    fn paste_multiline() {
        let mut b = buf("ab", 0, 1);
        b.insert_text("1\n2\r\n3");
        assert_eq!(b.lines(), ["a1", "2", "3b"]);
        assert_eq!(b.cursor(), Pos::new(2, 1));
    }

    #[test]
    fn vertical_movement_remembers_column() {
        let mut b = buf("abcdef\nab\nabcdef", 0, 5);
        b.down(false);
        assert_eq!(b.cursor(), Pos::new(1, 2));
        b.down(false);
        assert_eq!(b.cursor(), Pos::new(2, 5));
    }

    #[test]
    fn smart_home_toggles() {
        let mut b = buf("    x", 0, 5);
        b.home(false);
        assert_eq!(b.cursor().col, 4);
        b.home(false);
        assert_eq!(b.cursor().col, 0);
    }

    #[test]
    fn word_motion() {
        let mut b = buf("let foo_bar = 1;", 0, 0);
        b.word_right(false);
        assert_eq!(b.cursor().col, 4);
        b.word_right(false);
        assert_eq!(b.cursor().col, 12);
        b.word_left(false);
        assert_eq!(b.cursor().col, 4);
    }

    #[test]
    fn indent_and_outdent_selected_lines() {
        let mut b = buf("a\nb", 0, 0);
        b.move_to(Pos::new(1, 1), true);
        b.indent();
        assert_eq!(b.lines(), ["    a", "    b"]);
        b.outdent();
        assert_eq!(b.lines(), ["a", "b"]);
    }

    #[test]
    fn tab_inserts_to_next_stop() {
        let mut b = buf("ab", 0, 2);
        b.indent();
        assert_eq!(b.lines()[0], "ab  ");
    }

    #[test]
    fn unicode_columns_are_chars() {
        let mut b = buf("é=1", 0, 1);
        b.type_char('x');
        assert_eq!(b.lines()[0], "éx=1");
    }

    #[test]
    fn ctrl_backspace_deletes_word() {
        let mut b = buf("let value", 0, 9);
        b.delete_word_back();
        assert_eq!(b.lines()[0], "let ");
    }
}
