//! The on-screen code editor: maps macroquad input to [`Buffer`] edits and
//! renders text, highlighting, selection, cursor and compiler diagnostics.
//!
//! `update` (input, scrolling, highlight cache) mutates; `draw` doesn't.

use super::buffer::{Buffer, Pos};
use super::highlight::{Kind, Span, highlight_all};
use super::repeat::Repeat;
use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::compiler::{Diagnostic, Level};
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
}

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
        }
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

        // At most one keyboard sound per frame.
        let mut sound: Option<Sfx> = None;

        // Typed characters (includes OS key repeat).
        while let Some(c) = get_char_pressed() {
            if !ctrl && !c.is_control() {
                self.buffer.type_char(c);
                sound = Some(if c == ' ' { Sfx::KeySpace } else { Sfx::Key });
            }
        }

        // Repeating navigation/editing keys.
        let page = self.visible_lines() as isize - 1;
        for (i, key) in REPEAT_KEYS.iter().enumerate() {
            let fires = self.repeats[i].tick(is_key_pressed(*key), is_key_down(*key), dt);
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
            if shift { b.outdent() } else { b.indent() }
        }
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
            let p = self.pos_at(m);
            self.buffer.move_to(p, shift);
            self.dragging = true;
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
        }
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
