//! The on-screen code editor: maps macroquad input to [`Buffer`] edits and
//! renders text, highlighting, selection, cursor and compiler diagnostics.
//!
//! `update` (input, scrolling, highlight cache) mutates; `draw` doesn't.
//!
//! Code assist (`analysis`): resting the mouse on a name shows a hover
//! card; Ctrl+click or F12 goes to its definition, Shift+F12 to its next
//! reference; the name under the cursor has its references highlighted;
//! Ctrl+Space (or typing a name, `.` or `::`) opens completion, limited
//! to what the puzzle's Book section has taught. `draw_overlay` draws the
//! card and popup above the rest of the screen.

use super::analysis::{Analysis, CompKind, Completion, HoverInfo, SymKind};
use super::buffer::{Buffer, Pos};
use super::highlight::{Kind, Span, highlight_all};
use super::repeat::Repeat;
use super::stdlib::{self, StdKind};
use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::compiler::{Diagnostic, Level};
use crate::settings::CodeAssist;
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

/// Default code size (Settings › Code size › Medium) and line height.
pub const FONT_SIZE: f32 = 17.0;
/// Height of the "main.rs" tab strip at the top of the rect.
const STRIP_H: f32 = 32.0;
/// Space between the strip and the first line (and below the last).
const PAD: f32 = 8.0;
const GUTTER_W: f32 = 52.0;
/// Gap between the gutter and the code.
const CODE_INSET: f32 = 14.0;

/// Keys that auto-repeat while held.
const REPEAT_KEYS: [KeyCode; 9] = [
    KeyCode::Left,
    KeyCode::Right,
    KeyCode::Up,
    KeyCode::Down,
    KeyCode::Backspace,
    KeyCode::Delete,
    KeyCode::Enter,
    KeyCode::PageUp,
    KeyCode::PageDown,
];

pub struct EditorView {
    pub buffer: Buffer,
    /// Screen rect in virtual pixels.
    pub rect: Rect,
    scroll_line: usize,
    scroll_col: usize,
    repeats: [Repeat; REPEAT_KEYS.len()],
    highlight: (u64, Vec<Vec<Span>>),
    blink: f32,
    dragging: bool,
    /// Code font size and line height (Settings › Code size).
    font: f32,
    line_h: f32,
    /// Code intelligence over the current text (rebuilt per revision).
    analysis: Analysis,
    assist: CodeAssist,
    /// The puzzle's Book section: completion offers nothing later.
    book: (u32, u32),
    /// Mouse position last frame and how long it has rested there.
    mouse_at: Vec2,
    mouse_still: f32,
    /// The hover card, and whether it was asked for with F12 (it then
    /// stays until a key or the mouse moves on).
    card: Option<HoverInfo>,
    pinned: bool,
    /// References of the name under the cursor: (line, start, end, is_def).
    refs: Vec<(usize, usize, usize, bool)>,
    /// A name under the mouse with Ctrl held: (line, start, end).
    link: Option<(usize, usize, usize)>,
    popup: Option<Popup>,
}

/// The completion list: replaces `[start, cursor)` on `line`.
struct Popup {
    line: usize,
    start: usize,
    items: Vec<Completion>,
    selected: usize,
    /// First visible row.
    top: usize,
}

const POPUP_ROWS: usize = 8;
const POPUP_ROW_H: f32 = 26.0;
const POPUP_W: f32 = 400.0;
/// Seconds the mouse must rest on a name before its card shows.
const HOVER_DELAY: f32 = 0.45;

fn syn_color(k: Kind) -> Color {
    match k {
        Kind::Text => SYN_TEXT,
        Kind::Keyword => SYN_KEYWORD,
        Kind::Type => SYN_TYPE,
        Kind::Function => SYN_FUNCTION,
        Kind::Macro => SYN_MACRO,
        Kind::String | Kind::Char => SYN_STRING,
        Kind::Lifetime => SYN_LIFETIME,
        Kind::Number => SYN_NUMBER,
        Kind::Comment => SYN_COMMENT,
        Kind::Attribute => SYN_ATTRIBUTE,
        Kind::Punct => SYN_PUNCT,
    }
}

/// Line height for a code size: ~1.53×, rounded to whole pixels.
fn line_height(size: f32) -> f32 {
    (size * 1.53).round()
}

/// Read-only syntax-highlighted code (Codex examples, quizzes): one mono
/// line per `line_h` from `top`. Returns the y below the last line.
pub fn draw_code(code: &str, x: f32, top: f32, size: f32, line_h: f32) -> f32 {
    let lines: Vec<String> = code.lines().map(String::from).collect();
    let adv = view::mono_advance(size);
    let baseline = (line_h + view::cap_height(size, Face::Mono)) / 2.0;
    let mut y = top;
    for (text, spans) in lines.iter().zip(highlight_all(&lines)) {
        let chars: Vec<char> = text.chars().collect();
        for sp in spans {
            let b = sp.end.min(chars.len());
            if b <= sp.start
                || sp.kind == Kind::Text && chars[sp.start..b].iter().all(|c| *c == ' ')
            {
                continue;
            }
            let s: String = chars[sp.start..b].iter().collect();
            view::mono(
                &s,
                x + sp.start as f32 * adv,
                y + baseline,
                size,
                syn_color(sp.kind),
            );
        }
        y += line_h;
    }
    y
}

impl EditorView {
    pub fn new(text: &str, rect: Rect) -> Self {
        let buffer = Buffer::new(text);
        let highlight = (buffer.revision(), highlight_all(buffer.lines()));
        let analysis = Analysis::new(buffer.lines());
        Self {
            buffer,
            rect,
            scroll_line: 0,
            scroll_col: 0,
            repeats: Default::default(),
            highlight,
            blink: 0.0,
            dragging: false,
            font: FONT_SIZE,
            line_h: line_height(FONT_SIZE),
            analysis,
            assist: CodeAssist::On,
            book: (99, 0),
            mouse_at: Vec2::ZERO,
            mouse_still: 0.0,
            card: None,
            pinned: false,
            refs: Vec::new(),
            link: None,
            popup: None,
        }
    }

    /// Code assist level (Settings › Code assist).
    pub fn set_assist(&mut self, assist: CodeAssist) {
        self.assist = assist;
        self.close_popups();
    }

    /// The puzzle's Book section ("4.2"): completion stays within it.
    pub fn set_book(&mut self, book: &str) {
        self.book = stdlib::section(book);
    }

    /// True while a completion list or a pinned card is open: Esc closes
    /// it instead of the terminal.
    pub fn has_popup(&self) -> bool {
        self.popup.is_some() || (self.pinned && self.card.is_some())
    }

    pub fn close_popups(&mut self) {
        self.popup = None;
        self.card = None;
        self.pinned = false;
    }

    /// Change the code font size (line height follows).
    pub fn set_font_size(&mut self, size: f32) {
        self.font = size;
        self.line_h = line_height(size);
    }

    fn cell_w(&self) -> f32 {
        view::mono_advance(self.font)
    }

    fn visible_lines(&self) -> usize {
        ((self.rect.h - STRIP_H - PAD * 2.0) / self.line_h)
            .floor()
            .max(1.0) as usize
    }

    fn visible_cols(&self) -> usize {
        ((self.rect.w - GUTTER_W - CODE_INSET * 2.0) / self.cell_w())
            .floor()
            .max(1.0) as usize
    }

    fn text_origin(&self) -> Vec2 {
        vec2(
            self.rect.x + GUTTER_W + CODE_INSET,
            self.rect.y + STRIP_H + PAD,
        )
    }

    /// 1-based cursor line and column, for the status readout.
    pub fn cursor_line_col(&self) -> (usize, usize) {
        let c = self.buffer.cursor();
        (c.line + 1, c.col + 1)
    }

    /// Move the cursor to a 1-based (line, column), e.g. from a diagnostic.
    pub fn goto(&mut self, line: usize, col: usize) {
        self.buffer.move_to(
            Pos::new(line.saturating_sub(1), col.saturating_sub(1)),
            false,
        );
        self.blink = 0.0;
        self.ensure_cursor_visible();
    }

    fn pos_at(&self, p: Vec2) -> Pos {
        let o = self.text_origin();
        let line = ((p.y - o.y) / self.line_h).floor().max(0.0) as usize + self.scroll_line;
        let col = ((p.x - o.x) / self.cell_w()).round().max(0.0) as usize + self.scroll_col;
        Pos::new(line, col)
    }

    /// The character cell under a point (for hovering, unlike `pos_at`
    /// which picks the nearest caret position).
    fn cell_at(&self, p: Vec2) -> Option<Pos> {
        let o = self.text_origin();
        let r = self.rect;
        if p.x < o.x || p.y < o.y || p.x > r.x + r.w || p.y > r.y + r.h {
            return None;
        }
        let line = ((p.y - o.y) / self.line_h).floor() as usize + self.scroll_line;
        let col = ((p.x - o.x) / self.cell_w()).floor() as usize + self.scroll_col;
        Some(Pos::new(line, col))
    }

    fn ensure_cursor_visible(&mut self) {
        let c = self.buffer.cursor();
        let (vl, vc) = (self.visible_lines(), self.visible_cols());
        if c.line < self.scroll_line {
            self.scroll_line = c.line;
        } else if c.line >= self.scroll_line + vl {
            self.scroll_line = c.line + 1 - vl;
        }
        if c.col < self.scroll_col {
            self.scroll_col = c.col;
        } else if c.col >= self.scroll_col + vc {
            self.scroll_col = c.col + 1 - vc;
        }
    }

    /// Handle input for this frame. Call only while the editor has focus.
    pub fn update(&mut self, dt: f32) {
        self.blink += dt;
        let ctrl = is_key_down(KeyCode::LeftControl)
            || is_key_down(KeyCode::RightControl)
            || is_key_down(KeyCode::LeftSuper)
            || is_key_down(KeyCode::RightSuper);
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        let before = (self.buffer.revision(), self.buffer.cursor());
        let popup_open = self.popup.is_some();
        // Completion triggers this frame.
        let mut typed_word = false;
        let mut typed_member = false;
        let mut erased = false;
        let mut force_complete = false;

        // At most one keyboard sound per frame.
        let mut sound: Option<Sfx> = None;

        // Typed characters (includes OS key repeat).
        while let Some(c) = get_char_pressed() {
            if !ctrl && !c.is_control() {
                self.buffer.type_char(c);
                sound = Some(if c == ' ' { Sfx::KeySpace } else { Sfx::Key });
                if c.is_alphanumeric() || c == '_' {
                    typed_word = true;
                } else if c == '.' || c == ':' {
                    typed_word = false;
                    typed_member = true;
                } else {
                    typed_word = false;
                    typed_member = false;
                    self.popup = None;
                }
            }
        }
        if self.pinned && (sound.is_some() || get_last_key_pressed().is_some()) {
            self.card = None;
            self.pinned = false;
        }

        // Repeating navigation/editing keys.
        let page = self.visible_lines() as isize - 1;
        for (i, key) in REPEAT_KEYS.iter().enumerate() {
            let fires = self.repeats[i].tick(is_key_pressed(*key), is_key_down(*key), dt);
            // The completion list takes Up/Down/Enter while it's open.
            if popup_open && fires > 0 && !ctrl {
                match key {
                    KeyCode::Up | KeyCode::Down => {
                        let d = if *key == KeyCode::Up { -1 } else { 1 };
                        for _ in 0..fires {
                            self.move_selection(d);
                        }
                        continue;
                    }
                    KeyCode::Enter => {
                        self.accept();
                        sound = Some(Sfx::Key);
                        continue;
                    }
                    KeyCode::Backspace | KeyCode::Delete => erased = true,
                    _ => self.popup = None,
                }
            }
            if fires > 0 {
                sound = match key {
                    KeyCode::Backspace | KeyCode::Delete => Some(Sfx::KeyBack),
                    KeyCode::Enter if !ctrl => Some(Sfx::KeyEnter),
                    _ => sound,
                };
            }
            for _ in 0..fires {
                let b = &mut self.buffer;
                match key {
                    KeyCode::Left if ctrl => b.word_left(shift),
                    KeyCode::Left => b.left(shift),
                    KeyCode::Right if ctrl => b.word_right(shift),
                    KeyCode::Right => b.right(shift),
                    KeyCode::Up => b.up(shift),
                    KeyCode::Down => b.down(shift),
                    KeyCode::Backspace if ctrl => b.delete_word_back(),
                    KeyCode::Backspace => b.backspace(),
                    KeyCode::Delete => b.delete_forward(),
                    // Ctrl+Enter is "submit", handled by the terminal screen.
                    KeyCode::Enter if !ctrl => b.newline(),
                    KeyCode::PageUp => b.vertical(-page, shift),
                    KeyCode::PageDown => b.vertical(page, shift),
                    _ => {}
                }
            }
        }

        // One-shot keys.
        let b = &mut self.buffer;
        if is_key_pressed(KeyCode::Home) {
            if ctrl {
                b.doc_start(shift)
            } else {
                b.home(shift)
            }
        }
        if is_key_pressed(KeyCode::End) {
            if ctrl { b.doc_end(shift) } else { b.end(shift) }
        }
        if is_key_pressed(KeyCode::Tab) {
            if popup_open && !shift {
                self.accept();
            } else if shift {
                self.buffer.outdent()
            } else {
                self.buffer.indent()
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            self.close_popups();
        }
        if ctrl && is_key_pressed(KeyCode::Space) && self.assist.complete() {
            force_complete = true;
        }
        if is_key_pressed(KeyCode::F12) && self.assist.hover() {
            if shift {
                self.next_reference();
            } else {
                self.go_to_definition(self.buffer.cursor(), true);
            }
        }
        let b = &mut self.buffer;
        if ctrl {
            if is_key_pressed(KeyCode::A) {
                b.select_all();
            }
            if is_key_pressed(KeyCode::C)
                && let Some(t) = b.selected_text()
            {
                miniquad::window::clipboard_set(&t);
            }
            if is_key_pressed(KeyCode::X)
                && let Some(t) = b.selected_text()
            {
                miniquad::window::clipboard_set(&t);
                b.backspace();
            }
            if is_key_pressed(KeyCode::V)
                && let Some(t) = miniquad::window::clipboard_get()
            {
                b.insert_text(&t);
                sound = Some(Sfx::KeyEnter);
            }
            if is_key_pressed(KeyCode::Z) {
                if shift { b.redo() } else { b.undo() }
            }
            if is_key_pressed(KeyCode::Y) {
                b.redo();
            }
        }

        // Mouse: click to place, drag or shift-click to select, wheel to scroll.
        let m = view::mouse();
        let inside = self.rect.contains(m);
        if is_mouse_button_pressed(MouseButton::Left) && inside {
            self.popup = None;
            let p = self.pos_at(m);
            self.buffer.move_to(p, shift);
            if ctrl && self.assist.hover() {
                if let Some(cell) = self.cell_at(m) {
                    self.go_to_definition(cell, false);
                }
            } else {
                self.dragging = true;
            }
        } else if self.dragging && is_mouse_button_down(MouseButton::Left) {
            let p = self.pos_at(m);
            self.buffer.move_to(p, true);
        } else {
            self.dragging = false;
        }
        let wheel = mouse_wheel().1;
        if inside && wheel != 0.0 {
            let max = self.buffer.lines().len().saturating_sub(1);
            let step = if wheel > 0.0 { -3 } else { 3 };
            self.scroll_line = (self.scroll_line as isize + step).clamp(0, max as isize) as usize;
        }

        if (self.buffer.revision(), self.buffer.cursor()) != before {
            self.blink = 0.0;
            self.ensure_cursor_visible();
        }
        if let Some(sfx) = sound {
            audio::play(sfx);
        }
        if self.highlight.0 != self.buffer.revision() {
            self.highlight = (self.buffer.revision(), highlight_all(self.buffer.lines()));
            self.analysis = Analysis::new(self.buffer.lines());
        }
        let edited = self.buffer.revision() != before.0;
        let moved = self.buffer.cursor() != before.1;
        self.update_assist(dt, m, ctrl, edited || moved);

        // Completion: open on a typed name (2+ chars), `.` or `::`, or
        // Ctrl+Space; follow the typing while open.
        if self.assist.complete() {
            let c = self.buffer.cursor();
            let word = self.word_before(c);
            let after_member = {
                let line: Vec<char> = self.buffer.lines()[c.line].chars().collect();
                let s = c.col.min(line.len()) - word;
                (s >= 1 && line[s - 1] == '.' && !(s >= 2 && line[s - 2] == '.'))
                    || (s >= 2 && line[s - 1] == ':' && line[s - 2] == ':')
            };
            let open_now = force_complete
                || (typed_member && after_member)
                || (typed_word && (word >= 2 || after_member));
            if open_now || (self.popup.is_some() && (typed_word || erased)) {
                if erased && word == 0 && !after_member {
                    self.popup = None;
                } else {
                    self.refresh_popup();
                }
            } else if let Some(p) = &self.popup
                && (c.line != p.line || c.col < p.start || (moved && !edited))
            {
                self.popup = None;
            }
        }
    }

    /// Hover card timing, Ctrl+hover links, references under the cursor.
    fn update_assist(&mut self, dt: f32, m: Vec2, ctrl: bool, changed: bool) {
        if !self.assist.hover() {
            self.card = None;
            self.refs.clear();
            self.link = None;
            return;
        }
        if changed {
            if !self.pinned {
                self.card = None;
            }
            let c = self.buffer.cursor();
            self.refs = match self.analysis.definition(c, true) {
                Some(_) => self.analysis.references(c, true),
                None => Vec::new(),
            };
        }
        if m.distance(self.mouse_at) > 0.5 {
            self.mouse_at = m;
            self.mouse_still = 0.0;
            if !self.pinned {
                self.card = None;
            }
        } else {
            self.mouse_still += dt;
        }
        let cell = self.cell_at(m);
        self.link = None;
        if let Some(cell) = cell
            && ctrl
            && self.analysis.definition(cell, false).is_some()
            && let Some(t) = self.analysis.token_at(cell, false)
        {
            let t = &self.analysis.toks[t];
            self.link = Some((t.line, t.start, t.end));
        }
        if !self.pinned
            && self.card.is_none()
            && self.popup.is_none()
            && self.mouse_still >= HOVER_DELAY
            && let Some(cell) = cell
        {
            self.card = self.analysis.hover(cell, false, self.book);
        }
    }

    /// Jump to the definition of the name at `pos`. Std items have none:
    /// their card is pinned instead.
    fn go_to_definition(&mut self, pos: Pos, touch: bool) {
        self.popup = None;
        if let Some(def) = self.analysis.definition(pos, touch) {
            self.buffer.move_to(def, false);
            self.blink = 0.0;
            self.ensure_cursor_visible();
            self.card = None;
            self.pinned = false;
            audio::play(Sfx::Snap);
        } else if let Some(h) = self.analysis.hover(pos, touch, self.book) {
            self.card = Some(h);
            self.pinned = true;
        }
    }

    /// Move the cursor to the next reference of the name under it.
    fn next_reference(&mut self) {
        let c = self.buffer.cursor();
        let refs = self.analysis.references(c, true);
        if refs.len() < 2 {
            return;
        }
        let i = refs
            .iter()
            .position(|&(l, a, b, _)| l == c.line && a <= c.col && c.col <= b)
            .map_or(0, |i| (i + 1) % refs.len());
        self.buffer.move_to(Pos::new(refs[i].0, refs[i].1), false);
        self.blink = 0.0;
        self.ensure_cursor_visible();
    }

    /// Length of the identifier just before `c`.
    fn word_before(&self, c: Pos) -> usize {
        let line: Vec<char> = self.buffer.lines()[c.line].chars().collect();
        let col = c.col.min(line.len());
        line[..col]
            .iter()
            .rev()
            .take_while(|ch| ch.is_alphanumeric() || **ch == '_')
            .count()
    }

    fn refresh_popup(&mut self) {
        let c = self.buffer.cursor();
        let keep = self
            .popup
            .as_ref()
            .and_then(|p| p.items.get(p.selected))
            .map(|i| i.label.clone());
        self.popup = match self.analysis.completions(c, self.book) {
            Some((start, items)) if !items.is_empty() => {
                let selected = keep
                    .and_then(|k| items.iter().position(|i| i.label == k))
                    .unwrap_or(0);
                Some(Popup {
                    line: c.line,
                    start,
                    top: selected.saturating_sub(POPUP_ROWS - 1),
                    items,
                    selected,
                })
            }
            _ => None,
        };
        self.card = None;
    }

    fn move_selection(&mut self, d: isize) {
        if let Some(p) = &mut self.popup {
            let n = p.items.len() as isize;
            p.selected = (p.selected as isize + d).rem_euclid(n) as usize;
            if p.selected < p.top {
                p.top = p.selected;
            } else if p.selected >= p.top + POPUP_ROWS {
                p.top = p.selected + 1 - POPUP_ROWS;
            }
        }
    }

    /// Replace the word being typed with the selected completion.
    fn accept(&mut self) {
        let Some(p) = self.popup.take() else {
            return;
        };
        let Some(item) = p.items.get(p.selected) else {
            return;
        };
        let c = self.buffer.cursor();
        self.buffer.move_to(Pos::new(c.line, p.start), false);
        self.buffer.move_to(c, true);
        self.buffer.insert_text(&item.label);
        self.blink = 0.0;
        self.ensure_cursor_visible();
    }

    /// Dev hook: pin the hover card on the last occurrence of `word`.
    pub fn debug_hover(&mut self, word: &str) {
        let lines = self.buffer.lines().to_vec();
        let mut found = None;
        for (l, line) in lines.iter().enumerate() {
            let chars: Vec<char> = line.chars().collect();
            let w: Vec<char> = word.chars().collect();
            for c in 0..chars.len() {
                if chars[c..].starts_with(&w) {
                    found = Some(Pos::new(l, c));
                }
            }
        }
        if let Some(p) = found {
            self.buffer.move_to(p, false);
            self.ensure_cursor_visible();
            self.refs = self.analysis.references(p, true);
            self.card = self.analysis.hover(p, false, self.book);
            self.pinned = true;
        }
    }

    /// Dev hook: type `text` on a new line after the first line that
    /// opens a block in `fn main` (or line 1), then open completion.
    pub fn debug_complete(&mut self, text: &str) {
        let lines = self.buffer.lines().to_vec();
        let at = lines
            .iter()
            .position(|l| l.contains("fn main"))
            .or_else(|| lines.iter().position(|l| l.trim_end().ends_with('{')))
            .unwrap_or(0);
        self.buffer
            .move_to(Pos::new(at, lines[at].chars().count()), false);
        self.buffer.newline();
        self.buffer.insert_text(text);
        self.analysis = Analysis::new(self.buffer.lines());
        self.highlight = (self.buffer.revision(), highlight_all(self.buffer.lines()));
        self.ensure_cursor_visible();
        self.refresh_popup();
    }

    /// Draw the editor. `status` goes after "Ln, Col" in the tab strip.
    pub fn draw(&self, diagnostics: &[Diagnostic], border: Color, status: &str) {
        let r = self.rect;
        let cw = self.cell_w();
        let o = self.text_origin();
        let (vl, vc) = (self.visible_lines(), self.visible_cols());
        let cursor = self.buffer.cursor();
        let lines = self.buffer.lines();

        ui::rrect(r.x, r.y, r.w, r.h, 4.0, EDITOR_BG);
        self.draw_strip(status);
        let body_y = r.y + STRIP_H;
        draw_rectangle(
            r.x + 2.0,
            body_y,
            GUTTER_W - 2.0,
            r.h - STRIP_H - 2.0,
            with_alpha(UI_PANEL, 0.6),
        );

        let row_y = |line: usize| o.y + (line - self.scroll_line) as f32 * self.line_h;
        let col_x = |col: usize| o.x + (col.saturating_sub(self.scroll_col)) as f32 * cw;
        let last = (self.scroll_line + vl).min(lines.len());

        // Current line + selection backgrounds.
        if (self.scroll_line..last).contains(&cursor.line) {
            draw_rectangle(r.x, row_y(cursor.line), r.w, self.line_h, EDITOR_LINE);
        }
        if let Some((s, e)) = self.buffer.selection() {
            for line in s.line.max(self.scroll_line)..=e.line.min(last.saturating_sub(1)) {
                let a = if line == s.line { s.col } else { 0 };
                let b = if line == e.line {
                    e.col
                } else {
                    self.buffer.line_len(line) + 1
                };
                let (a, b) = (a.max(self.scroll_col), b.min(self.scroll_col + vc));
                if b > a {
                    draw_rectangle(
                        col_x(a),
                        row_y(line),
                        (b - a) as f32 * cw,
                        self.line_h,
                        EDITOR_SELECTION,
                    );
                }
            }
        }

        // References of the name under the cursor.
        for &(line, a, b, def) in &self.refs {
            if !(self.scroll_line..last).contains(&line) || b <= self.scroll_col {
                continue;
            }
            let (x0, x1) = (
                col_x(a.max(self.scroll_col)),
                col_x(b.min(self.scroll_col + vc)),
            );
            ui::rrect(
                x0 - 1.0,
                row_y(line) + 2.0,
                x1 - x0 + 2.0,
                self.line_h - 4.0,
                3.0,
                with_alpha(RUNE_GLOW, 0.12),
            );
            if def {
                ui::rrect_lines(
                    x0 - 1.0,
                    row_y(line) + 2.0,
                    x1 - x0 + 2.0,
                    self.line_h - 4.0,
                    3.0,
                    1.0,
                    with_alpha(RUNE_GLOW, 0.45),
                );
            }
        }

        // Lines: gutter number + highlighted tokens.
        let baseline = (self.line_h + view::cap_height(self.font, Face::Mono)) / 2.0;
        let num_size = 14.0;
        let num_base = (self.line_h + view::cap_height(num_size, Face::Mono)) / 2.0;
        for (line, text) in lines.iter().enumerate().take(last).skip(self.scroll_line) {
            let y = row_y(line);
            let num = (line + 1).to_string();
            let ncol = if line == cursor.line {
                TEXT
            } else {
                EDITOR_GUTTER
            };
            let nw = view::measure_face(&num, num_size, Face::Mono).width;
            view::text_face(
                &num,
                r.x + 36.0 - nw,
                y + num_base,
                num_size,
                ncol,
                Face::Mono,
            );
            let chars: Vec<char> = text.chars().collect();
            let spans = self.highlight.1.get(line).map(Vec::as_slice).unwrap_or(&[]);
            for sp in spans {
                let a = sp.start.max(self.scroll_col);
                let b = sp.end.min(self.scroll_col + vc).min(chars.len());
                if b <= a || sp.kind == Kind::Text && chars[a..b].iter().all(|c| *c == ' ') {
                    continue;
                }
                let s: String = chars[a..b].iter().collect();
                view::mono(&s, col_x(a), y + baseline, self.font, syn_color(sp.kind));
            }
        }

        // Ctrl over a name: underline it like a link.
        let hovered = self
            .link
            .or(self.card.as_ref().filter(|_| !self.pinned).map(|c| c.span));
        if let Some((line, a, b)) = hovered
            && (self.scroll_line..last).contains(&line)
            && b > self.scroll_col
        {
            let (x0, x1) = (
                col_x(a.max(self.scroll_col)),
                col_x(b.min(self.scroll_col + vc)),
            );
            let alpha = if self.link.is_some() { 0.9 } else { 0.5 };
            draw_rectangle(
                x0,
                row_y(line) + self.line_h - 5.0,
                x1 - x0,
                1.5,
                with_alpha(RUNE_GLOW, alpha),
            );
        }

        // Diagnostics: gutter markers + squiggles (errors drawn last, on top).
        let mut diags: Vec<&Diagnostic> = diagnostics
            .iter()
            .filter(|d| matches!(d.level, Level::Error | Level::Warning))
            .collect();
        diags.sort_by_key(|d| d.level == Level::Error);
        for d in diags {
            let (Some(l1), Some(c1)) = (d.line, d.column) else {
                continue;
            };
            let color = if d.level == Level::Error {
                ERROR_RED
            } else {
                WARN_GOLD
            };
            let l2 = d.end_line.unwrap_or(l1);
            for line1 in l1..=l2 {
                let line = line1 - 1;
                if line >= lines.len() || !(self.scroll_line..last).contains(&line) {
                    continue;
                }
                let len = self.buffer.line_len(line);
                let a = if line1 == l1 { c1 - 1 } else { 0 };
                let b = if line1 == l2 {
                    d.end_column.unwrap_or(c1 + 1).saturating_sub(1)
                } else {
                    len
                };
                let (a, b) = (
                    a.max(self.scroll_col),
                    b.max(a + 1).min(self.scroll_col + vc),
                );
                squiggle(col_x(a), col_x(b), row_y(line) + self.line_h - 3.0, color);
            }
            if (self.scroll_line..last).contains(&(l1 - 1)) {
                draw_circle(r.x + 10.0, row_y(l1 - 1) + self.line_h / 2.0, 3.5, color);
            }
        }

        // Cursor: blinks, solid while typing.
        if (self.scroll_line..last).contains(&cursor.line) && cursor.col >= self.scroll_col {
            let on = self.blink % 1.0 < 0.6;
            if on {
                let x = col_x(cursor.col);
                draw_rectangle(
                    x - 1.0,
                    row_y(cursor.line) + 3.0,
                    2.0,
                    self.line_h - 6.0,
                    FERRIS_LIGHT,
                );
            }
        }

        // Scrollbar.
        if lines.len() > vl {
            let body_h = r.h - STRIP_H;
            let frac = vl as f32 / lines.len() as f32;
            let top = self.scroll_line as f32 / lines.len() as f32;
            draw_rectangle(
                r.x + r.w - 6.0,
                body_y + body_h * top,
                3.0,
                body_h * frac,
                UI_BORDER,
            );
        }
        ui::rrect_lines(r.x, r.y, r.w, r.h, 4.0, 2.0, border);
    }

    /// Tab strip: a "main.rs" tab on the left, "Ln, Col · status" on the right.
    fn draw_strip(&self, status: &str) {
        let r = self.rect;
        ui::rrect(r.x, r.y, r.w, STRIP_H, 4.0, UI_PANEL_HI);
        draw_rectangle(r.x, r.y + STRIP_H - 1.0, r.w, 1.0, UI_BORDER);
        let name = "main.rs";
        let size = 13.0;
        let tab_w = 30.0 + view::measure_face(name, size, Face::Mono).width + 16.0;
        draw_rectangle(r.x + 2.0, r.y + 2.0, tab_w - 2.0, STRIP_H - 2.0, EDITOR_BG);
        draw_rectangle(r.x + tab_w, r.y + 2.0, 1.0, STRIP_H - 3.0, UI_BORDER);
        let mid = r.y + STRIP_H / 2.0;
        ui::rrect(r.x + 14.0, mid - 4.0, 8.0, 8.0, 2.0, FERRIS);
        let base = mid + view::cap_height(size, Face::Mono) / 2.0;
        view::text_face(name, r.x + 30.0, base, size, TEXT, Face::Mono);

        let (l, c) = self.cursor_line_col();
        let mut info = format!("Ln {l}, Col {c}");
        if !status.is_empty() {
            info.push_str(" · ");
            info.push_str(status);
        }
        let w = view::measure_face(&info, 12.0, Face::Mono).width;
        let base = mid + view::cap_height(12.0, Face::Mono) / 2.0;
        view::text_face(
            &info,
            r.x + r.w - 16.0 - w,
            base,
            12.0,
            TEXT_DIM,
            Face::Mono,
        );
    }
}

// ----- code assist overlays -------------------------------------------------------------

const CARD_PAD: f32 = 14.0;
const CARD_CODE: f32 = 14.0;
const CARD_CODE_H: f32 = 20.0;
const CARD_MAX_W: f32 = 540.0;
const CARD_MIN_W: f32 = 280.0;

impl EditorView {
    /// Screen position of a buffer cell, if it's scrolled into view.
    fn cell_xy(&self, line: usize, col: usize) -> Option<Vec2> {
        let vl = self.visible_lines();
        if line < self.scroll_line || line >= self.scroll_line + vl || col < self.scroll_col {
            return None;
        }
        let o = self.text_origin();
        Some(vec2(
            o.x + (col - self.scroll_col) as f32 * self.cell_w(),
            o.y + (line - self.scroll_line) as f32 * self.line_h,
        ))
    }

    /// The hover card and completion list. Call after everything else
    /// on screen so they sit on top.
    pub fn draw_overlay(&self) {
        if let Some(card) = &self.card
            && let Some(at) = self.cell_xy(card.span.0, card.span.1)
        {
            draw_card(card, at, self.line_h);
        }
        if let Some(p) = &self.popup
            && let Some(at) = self.cell_xy(p.line, p.start)
        {
            draw_popup(p, at, self.line_h);
        }
    }
}

/// Cut code lines that would overflow `cols` characters.
fn clip_code(code: &str, cols: usize) -> String {
    code.lines()
        .map(|l| {
            if l.chars().count() > cols {
                l.chars().take(cols.saturating_sub(3)).collect::<String>() + "..."
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn card_layout(card: &HoverInfo) -> (f32, String, f32) {
    let adv = view::mono_advance(CARD_CODE);
    let longest = card
        .code
        .lines()
        .map(|l| l.chars().count())
        .max()
        .unwrap_or(0) as f32;
    let label_w = ui::eyebrow_width(&card.label);
    let w = (longest * adv + 2.0 * CARD_PAD + 20.0)
        .max(label_w + 2.0 * CARD_PAD)
        .clamp(
            if card.doc.is_empty() {
                CARD_MIN_W
            } else {
                CARD_MIN_W + 100.0
            },
            CARD_MAX_W,
        );
    let cols = ((w - 2.0 * CARD_PAD - 20.0) / adv).floor() as usize;
    let code = clip_code(&card.code, cols);
    let inner = w - 2.0 * CARD_PAD;
    let mut h = CARD_PAD + 12.0 + 10.0; // eyebrow
    h += code.lines().count() as f32 * CARD_CODE_H + 12.0 + 10.0;
    if card.ty.is_some() {
        h += 22.0;
    }
    if !card.doc.is_empty() {
        h += ui::rich_height(&card.doc, 15.0, 21.0, inner) + 8.0;
    }
    h += 18.0 + CARD_PAD;
    (w, code, h)
}

fn draw_card(card: &HoverInfo, at: Vec2, line_h: f32) {
    let (w, code, h) = card_layout(card);
    let x = at.x.clamp(8.0, view::W - w - 8.0);
    let below = at.y + line_h + 4.0;
    let y = if below + h <= view::H - 8.0 {
        below
    } else {
        (at.y - h - 4.0).max(8.0)
    };
    ui::plate(x, y, w, h, 6.0, false);
    let inner = w - 2.0 * CARD_PAD;
    let mut top = y + CARD_PAD;
    ui::eyebrow(&card.label, x + CARD_PAD, top, RUNE_GLOW);
    top += 12.0 + 10.0;
    let code_h = code.lines().count() as f32 * CARD_CODE_H + 12.0;
    ui::rrect(x + CARD_PAD, top, inner, code_h, 4.0, EDITOR_BG);
    draw_code(
        &code,
        x + CARD_PAD + 10.0,
        top + 6.0,
        CARD_CODE,
        CARD_CODE_H,
    );
    top += code_h + 10.0;
    if let Some(ty) = &card.ty {
        let base = top + view::cap_height(13.0, Face::Mono);
        view::text_face(ty, x + CARD_PAD, base, 13.0, SYN_TYPE, Face::Mono);
        top += 22.0;
    }
    if !card.doc.is_empty() {
        top = ui::rich_wrapped(&card.doc, x + CARD_PAD, top, 15.0, 21.0, inner, TEXT) + 8.0;
    }
    let base = top + view::cap_height(12.0, Face::Mono);
    view::text_face(&card.footer, x + CARD_PAD, base, 12.0, TEXT_DIM, Face::Mono);
}

/// The letter and colour that mark a completion's kind.
fn kind_badge(k: CompKind) -> (&'static str, Color) {
    match k {
        CompKind::Sym(s) => match s {
            SymKind::Function | SymKind::AssocFn => ("f", SYN_FUNCTION),
            SymKind::Method => ("m", SYN_FUNCTION),
            SymKind::Field => ("p", SYN_ATTRIBUTE),
            SymKind::Struct | SymKind::TypeAlias => ("S", SYN_TYPE),
            SymKind::Enum => ("E", SYN_TYPE),
            SymKind::Variant => ("e", SYN_TYPE),
            SymKind::Trait => ("T", SYN_TYPE),
            SymKind::Const => ("c", SYN_NUMBER),
            SymKind::Module => (":", SYN_PUNCT),
            _ => ("v", TEXT),
        },
        CompKind::Std(s) => match s {
            StdKind::Keyword => ("k", SYN_KEYWORD),
            StdKind::Primitive | StdKind::Type | StdKind::Trait => ("T", SYN_TYPE),
            StdKind::Variant => ("e", SYN_TYPE),
            StdKind::Method => ("m", SYN_FUNCTION),
            StdKind::AssocFn | StdKind::Function => ("f", SYN_FUNCTION),
            StdKind::Macro => ("!", SYN_MACRO),
            StdKind::Module => (":", SYN_PUNCT),
        },
    }
}

/// First sentence of a doc as plain text, for the popup's footer.
fn first_sentence(doc: &str) -> String {
    let doc = doc.trim();
    let first = match doc.find(". ") {
        Some(i) => &doc[..=i],
        None => doc,
    };
    first.replace("**", "").replace('`', "")
}

/// Footer height: the keys, plus a line of doc when there is one.
fn popup_foot_h(p: &Popup) -> f32 {
    let doc = p
        .items
        .get(p.selected)
        .is_some_and(|i| !i.doc.trim().is_empty());
    if doc { 64.0 } else { 38.0 }
}

fn draw_popup(p: &Popup, at: Vec2, line_h: f32) {
    let rows = p.items.len().min(POPUP_ROWS);
    let foot_h = popup_foot_h(p);
    let h = rows as f32 * POPUP_ROW_H + 8.0 + foot_h;
    let x = (at.x - 34.0).clamp(8.0, view::W - POPUP_W - 8.0);
    let below = at.y + line_h + 2.0;
    let y = if below + h <= view::H - 8.0 {
        below
    } else {
        at.y - h - 2.0
    };
    ui::plate(x, y, POPUP_W, h, 6.0, false);
    for (row, i) in (p.top..p.items.len()).take(rows).enumerate() {
        let item = &p.items[i];
        let ry = y + 4.0 + row as f32 * POPUP_ROW_H;
        let sel = i == p.selected;
        if sel {
            draw_rectangle(
                x + 2.0,
                ry,
                POPUP_W - 4.0,
                POPUP_ROW_H,
                with_alpha(RUNE_GLOW, 0.12),
            );
            draw_rectangle(x + 2.0, ry, 2.0, POPUP_ROW_H, RUNE_GLOW);
        }
        let (letter, color) = kind_badge(item.kind);
        ui::rrect(x + 10.0, ry + 4.0, 18.0, 18.0, 3.0, with_alpha(color, 0.16));
        let lw = view::measure_face(letter, 12.0, Face::MonoBold).width;
        let base = ry + 4.0 + (18.0 + view::cap_height(12.0, Face::MonoBold)) / 2.0;
        view::text_face(
            letter,
            x + 19.0 - lw / 2.0,
            base,
            12.0,
            color,
            Face::MonoBold,
        );
        let base = ry + (POPUP_ROW_H + view::cap_height(14.0, Face::Mono)) / 2.0;
        let label_x = x + 36.0;
        let (label, _) = ui::fit(&item.label, 190.0, 14.0, 14.0, Face::Mono);
        view::text_face(
            &label,
            label_x,
            base,
            14.0,
            if sel { BONE } else { TEXT },
            Face::Mono,
        );
        let used = view::measure_face(&label, 14.0, Face::Mono).width;
        let room = POPUP_W - 36.0 - used - 28.0;
        if room > 40.0 && !item.detail.is_empty() {
            let (detail, sz) = ui::fit(&item.detail, room, 12.0, 12.0, Face::Mono);
            let dw = view::measure_face(&detail, sz, Face::Mono).width;
            let base = ry + (POPUP_ROW_H + view::cap_height(sz, Face::Mono)) / 2.0;
            view::text_face(
                &detail,
                x + POPUP_W - 14.0 - dw,
                base,
                sz,
                TEXT_DIM,
                Face::Mono,
            );
        }
    }
    // Scroll hint.
    if p.items.len() > POPUP_ROWS {
        let frac = POPUP_ROWS as f32 / p.items.len() as f32;
        let track = rows as f32 * POPUP_ROW_H;
        let top = p.top as f32 / p.items.len() as f32 * track;
        draw_rectangle(
            x + POPUP_W - 5.0,
            y + 4.0 + top,
            2.0,
            track * frac,
            UI_BORDER,
        );
    }
    // Footer: the selected item's first sentence, then the keys.
    let fy = y + 4.0 + rows as f32 * POPUP_ROW_H + 4.0;
    draw_rectangle(x + 2.0, fy, POPUP_W - 4.0, 1.0, UI_BORDER);
    let mut keys_top = fy + 8.0;
    if let Some(item) = p.items.get(p.selected)
        && !item.doc.trim().is_empty()
    {
        let doc = first_sentence(&item.doc);
        let (doc, sz) = ui::fit(&doc, POPUP_W - 28.0, 13.0, 12.0, Face::Body);
        let base = fy + 8.0 + view::cap_height(sz, Face::Body);
        view::text_face(&doc, x + 14.0, base, sz, TEXT_DIM, Face::Body);
        keys_top = fy + 32.0;
    }
    ui::key_hints(
        &[("TAB", "insert"), ("ESC", "close")],
        x + 14.0,
        keys_top,
        12.0,
        16.0,
        TEXT_FAINT,
    );
}

/// Wavy underline from x0 to x1.
fn squiggle(x0: f32, x1: f32, y: f32, color: Color) {
    let step = 3.0;
    let mut x = x0;
    let mut up = true;
    while x < x1 {
        let nx = (x + step).min(x1);
        let (y0, y1) = if up {
            (y + 1.5, y - 1.5)
        } else {
            (y - 1.5, y + 1.5)
        };
        draw_line(x, y0, nx, y1, 1.5, color);
        x = nx;
        up = !up;
    }
}
