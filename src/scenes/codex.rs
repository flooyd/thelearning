//! The Codex: Doc's encyclopedia, an overlay over the dungeon or a
//! terminal. Page list (grouped by Book chapter) on the left, the page on
//! the right, Doc in the corner with a remark about it.

use super::GameState;
use crate::art::{DocPose, draw_doc, palette::*};
use crate::audio::{self, Sfx};
use crate::codex::{self, Entry};
use crate::companion::Speech;
use crate::editor::draw_code;
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

const PANEL: Rect = Rect {
    x: 64.0,
    y: 36.0,
    w: 1152.0,
    h: 648.0,
};
const LIST: Rect = Rect {
    x: 92.0,
    y: 160.0,
    w: 300.0,
    h: 456.0,
};
const PAGE: Rect = Rect {
    x: 428.0,
    y: 160.0,
    w: 760.0,
    h: 456.0,
};
const HEADER_ROW_H: f32 = 34.0;
const ROW_H: f32 = 36.0;
const BODY_SIZE: f32 = 17.0;
const BODY_LH: f32 = 27.0;
const CODE_SIZE: f32 = 15.0;
const CODE_LH: f32 = 22.0;
const DOC_GROUND: Vec2 = Vec2 {
    x: 1160.0,
    y: 134.0,
};

enum Row {
    Chapter(u32),
    Page(usize),
}

/// List rows with their y offset from the list top, and the total height.
fn rows(gs: &GameState) -> (Vec<(f32, Row)>, f32) {
    let mut out = Vec::new();
    let mut y = 0.0;
    let mut last_ch = None;
    for (i, e) in gs.codex.iter().enumerate() {
        let ch = codex::chapter(&e.book);
        if last_ch != Some(ch) {
            if last_ch.is_some() {
                y += 8.0;
            }
            out.push((y, Row::Chapter(ch)));
            y += HEADER_ROW_H;
            last_ch = Some(ch);
        }
        out.push((y, Row::Page(i)));
        y += ROW_H;
    }
    (out, y)
}

pub struct CodexView {
    /// Index into `gs.codex`.
    selected: usize,
    list_scroll: f32,
    page_scroll: f32,
    time: f32,
    doc: DocPose,
    speech: Speech,
}

impl CodexView {
    /// Open on page `focus` if given (and unlocked), else the first unread
    /// page, else the first unlocked one.
    pub fn open(gs: &mut GameState, focus: Option<&str>) -> Self {
        let unlocked = |e: &Entry| gs.codex_unlocked.contains(&e.id);
        let selected = focus
            .and_then(|id| gs.codex.iter().position(|e| e.id == id && unlocked(e)))
            .or_else(|| {
                gs.codex
                    .iter()
                    .position(|e| unlocked(e) && !gs.codex_read.contains(&e.id))
            })
            .or_else(|| gs.codex.iter().position(unlocked))
            .unwrap_or(0);
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        let mut v = Self {
            selected,
            list_scroll: 0.0,
            page_scroll: 0.0,
            time: 0.0,
            doc: DocPose::default(),
            speech: Speech::new(""),
        };
        v.select(selected, gs);
        v
    }

    fn select(&mut self, i: usize, gs: &mut GameState) {
        self.selected = i;
        self.page_scroll = 0.0;
        let Some(e) = gs.codex.get(i) else {
            return;
        };
        let line = if gs.codex_unlocked.contains(&e.id) {
            if gs.codex_read.insert(e.id.clone()) {
                gs.save.dirty = true;
            }
            e.doc_says.clone()
        } else {
            "That page is still blank. We'll fill it in when we meet the idea!".into()
        };
        self.speech = Speech::new(line);
        // Keep the selected row in view.
        let (rows, _) = rows(gs);
        if let Some((y, _)) = rows
            .iter()
            .find(|(_, r)| matches!(r, Row::Page(j) if *j == i))
        {
            let y = *y;
            // Show the chapter header too when it's the first page of one.
            let top = y - HEADER_ROW_H;
            if top < self.list_scroll {
                self.list_scroll = top.max(0.0);
            } else if y + ROW_H > self.list_scroll + LIST.h {
                self.list_scroll = y + ROW_H - LIST.h;
            }
        }
    }

    /// Returns true when the Codex should close.
    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> bool {
        self.time += dt;
        self.speech.update(dt);
        self.doc.time = self.time;
        self.doc.talking = self.speech.typing();
        self.doc.look = -0.6;

        if is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::Tab)
            || is_key_pressed(KeyCode::F3)
        {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return true;
        }
        let n = gs.codex.len();
        if n == 0 {
            return false;
        }
        if is_key_pressed(KeyCode::B) {
            self.open_book(gs);
        }
        let mut next = None;
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            next = Some((self.selected + 1) % n);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            next = Some((self.selected + n - 1) % n);
        }
        let m = view::mouse();
        if is_mouse_button_pressed(MouseButton::Left) && LIST.contains(m) {
            let y = m.y - LIST.y + self.list_scroll;
            next = rows(gs).0.into_iter().find_map(|(ry, r)| match r {
                Row::Page(i) if y >= ry && y < ry + ROW_H => Some(i),
                _ => None,
            });
        }
        if let Some(i) = next
            && i != self.selected
        {
            audio::play(Sfx::Key);
            self.select(i, gs);
        }

        // Scrolling: wheel over either column, PageUp/PageDown for the page.
        let wheel = mouse_wheel().1;
        let step = if wheel > 0.0 { -48.0 } else { 48.0 };
        let page_max = (self.page_height(gs) - PAGE.h).max(0.0);
        if wheel != 0.0 && PAGE.contains(m) {
            self.page_scroll = (self.page_scroll + step).clamp(0.0, page_max);
        }
        if wheel != 0.0 && LIST.contains(m) {
            let list_max = (rows(gs).1 - LIST.h).max(0.0);
            self.list_scroll = (self.list_scroll + step).clamp(0.0, list_max);
        }
        if is_key_pressed(KeyCode::PageDown) {
            self.page_scroll = (self.page_scroll + PAGE.h * 0.8).min(page_max);
        }
        if is_key_pressed(KeyCode::PageUp) {
            self.page_scroll = (self.page_scroll - PAGE.h * 0.8).max(0.0);
        }
        false
    }

    /// B: the Rust Book online, at this page's section.
    fn open_book(&mut self, gs: &GameState) {
        let Some(e) = gs.codex.get(self.selected) else {
            return;
        };
        let Some(url) = codex::book_url(&e.book) else {
            return;
        };
        audio::play(Sfx::Snap);
        self.speech = Speech::new(match crate::platform::open_url(&url) {
            Ok(()) => format!("Opening **The Rust Book**, §{}, in your browser.", e.book),
            Err(err) => format!("Hm, {err}. It's at `{url}`"),
        });
    }

    fn page_height(&self, gs: &GameState) -> f32 {
        match gs.codex.get(self.selected) {
            Some(e) if gs.codex_unlocked.contains(&e.id) => draw_page(e, gs, PAGE.x, 0.0, false),
            _ => 0.0,
        }
    }

    pub fn draw(&self, gs: &GameState) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.72));
        ui::plate(PANEL.x, PANEL.y, PANEL.w, PANEL.h, 8.0, true);

        // Header.
        let x = PANEL.x + 32.0;
        ui::eyebrow("Doc's memory banks", x, 62.0, RUNE_GLOW);
        let t = view::text_top("The Codex", x, 80.0, 38.0, BONE, Face::Heading);
        let total = gs.codex.len();
        let have = gs
            .codex
            .iter()
            .filter(|e| gs.codex_unlocked.contains(&e.id))
            .count();
        let label = format!("{have} of {total} pages");
        let cx = x + t.width + 18.0;
        let cw = ui::chip(&label, TEXT_DIM, cx, 92.0, false);
        let m = codex::mastered(gs).len();
        ui::chip(
            &format!("{m} mastered"),
            WARN_GOLD,
            cx + cw + 10.0,
            92.0,
            true,
        );
        draw_rectangle(PANEL.x + 2.0, 142.0, PANEL.w - 4.0, 1.0, UI_BORDER);
        draw_rectangle(PAGE.x - 18.0, 150.0, 1.0, LIST.h + 20.0, UI_BORDER);

        self.draw_doc_corner();
        self.draw_list(gs);

        // The page.
        view::push_clip(PAGE);
        match gs.codex.get(self.selected) {
            Some(e) if gs.codex_unlocked.contains(&e.id) => {
                draw_page(e, gs, PAGE.x, PAGE.y - self.page_scroll, true);
            }
            Some(e) => draw_locked(e),
            None => {}
        }
        view::pop_clip();
        let h = self.page_height(gs);
        if h > PAGE.h {
            let top = PAGE.y + PAGE.h * self.page_scroll / h;
            let x = PAGE.x + PAGE.w - 4.0;
            ui::rrect(x, top, 3.0, PAGE.h * PAGE.h / h, 1.5, UI_BORDER);
        }

        let book = gs
            .codex
            .get(self.selected)
            .filter(|e| codex::book_url(&e.book).is_some());
        let mut items = vec![("W / S", "browse"), ("PgDn", "scroll")];
        if book.is_some() {
            items.push(("B", "read it in the Book"));
        }
        items.push(("TAB", "close"));
        ui::key_hints(&items, x, 640.0, 15.0, 22.0, TEXT_DIM);
    }

    fn draw_doc_corner(&self) {
        draw_doc(DOC_GROUND, 1.0, &self.doc);
        let text = self.speech.visible();
        if self.speech.text.is_empty() {
            return;
        }
        // Size the bubble for the whole line so it doesn't grow as it types.
        let (size, line_h, pad_x, pad_y) = (15.0, 21.0, 14.0, 10.0);
        let inner = ui::rich_width(&self.speech.text, size, 400.0);
        let w = inner + pad_x * 2.0;
        let h = ui::rich_height(&self.speech.text, size, line_h, inner + 1.0) + pad_y * 2.0;
        let right = DOC_GROUND.x - 36.0;
        let (bx, by) = (right - w, 84.0 - h / 2.0);
        ui::rrect(bx, by, w, h, 6.0, UI_BG);
        ui::rrect_lines(bx, by, w, h, 6.0, 1.5, RUNE_GLOW);
        let ty = 84.0;
        draw_triangle(
            vec2(right - 1.0, ty - 7.0),
            vec2(right - 1.0, ty + 7.0),
            vec2(right + 8.0, ty),
            RUNE_GLOW,
        );
        ui::rich_wrapped(
            &text,
            bx + pad_x,
            by + pad_y,
            size,
            line_h,
            inner + 1.0,
            TEXT,
        );
    }

    fn draw_list(&self, gs: &GameState) {
        let (rows, total_h) = rows(gs);
        view::push_clip(Rect::new(LIST.x - 8.0, LIST.y, LIST.w + 16.0, LIST.h));
        for (ry, row) in rows {
            let y = LIST.y + ry - self.list_scroll;
            if y + ROW_H < LIST.y || y > LIST.y + LIST.h {
                continue;
            }
            match row {
                Row::Chapter(ch) => {
                    let label = format!("Ch {ch} · {}", codex::chapter_name(ch));
                    ui::eyebrow(&label, LIST.x, y + 12.0, TEXT_DIM);
                }
                Row::Page(i) => self.draw_row(gs, i, y),
            }
        }
        view::pop_clip();
        if total_h > LIST.h {
            let top = LIST.y + LIST.h * self.list_scroll / total_h;
            ui::rrect(
                LIST.x + LIST.w + 4.0,
                top,
                3.0,
                LIST.h * LIST.h / total_h,
                1.5,
                UI_BORDER,
            );
        }
    }

    fn draw_row(&self, gs: &GameState, i: usize, y: f32) {
        let e = &gs.codex[i];
        let unlocked = gs.codex_unlocked.contains(&e.id);
        let selected = i == self.selected;
        let h = ROW_H - 4.0;
        if selected {
            ui::rrect(LIST.x - 6.0, y, LIST.w + 6.0, h, 4.0, UI_PANEL_HI);
            draw_rectangle(LIST.x - 6.0, y + 6.0, 3.0, h - 12.0, RUNE_GLOW);
        }
        let mid = y + h / 2.0;
        let (title, color, face) = if unlocked {
            (
                e.title.as_str(),
                if selected { BONE } else { TEXT },
                Face::BodyBold,
            )
        } else {
            ("???", TEXT_FAINT, Face::Body)
        };
        // Gold for a mastered page, teal for one you have, grey if blank.
        let mastered = unlocked && codex::mastered_by(gs, &e.id).is_some();
        let dc = if mastered {
            WARN_GOLD
        } else if unlocked {
            RUNE_GLOW
        } else {
            TEXT_FAINT
        };
        ui::diamond(
            LIST.x + 12.0,
            mid,
            if mastered { 6.0 } else { 5.0 },
            dc,
            unlocked,
        );
        let right = LIST.x + LIST.w - 8.0;
        let tag_w = if unlocked && !gs.codex_read.contains(&e.id) {
            let w = ui::chip_width("New", false);
            ui::chip("New", WARN_GOLD, right - w, mid - 12.0, false);
            w
        } else {
            let s = format!("§{}", e.book);
            let w = view::measure_face(&s, 12.0, Face::Mono).width;
            let base = mid + view::cap_height(12.0, Face::Mono) / 2.0;
            view::text_face(&s, right - w, base, 12.0, TEXT_FAINT, Face::Mono);
            w
        };
        // Long titles shrink, then truncate, rather than run into the tag.
        let avail = right - tag_w - 10.0 - (LIST.x + 28.0);
        let (title, size) = ui::fit(title, avail, 16.0, 13.0, face);
        let base = mid + view::cap_height(size, face) / 2.0;
        view::text_face(&title, LIST.x + 28.0, base, size, color, face);
    }
}

/// Lay out (and, if `draw`, render) an unlocked page with its top at `top`.
/// Returns the height used.
fn draw_page(e: &Entry, gs: &GameState, x: f32, top: f32, draw: bool) -> f32 {
    let w = PAGE.w - 24.0;
    let mut y = top + 4.0;
    let ch = codex::chapter(&e.book);
    if draw {
        let label = format!("Book §{} · {}", e.book, codex::chapter_name(ch));
        let ew = ui::eyebrow(&label, x, y, RUNE_GLOW);
        if codex::mastered_by(gs, &e.id).is_some() {
            ui::chip("Mastered", WARN_GOLD, x + ew + 14.0, y - 5.0, true);
        }
    }
    y += 22.0;
    if draw {
        view::text_top(&e.title, x, y, 40.0, BONE, Face::Heading);
    }
    y += view::cap_height(40.0, Face::Heading) + 18.0;
    if draw {
        view::text_top(&e.summary, x, y, 18.0, TEXT_DIM, Face::BodyItalic);
    }
    y += view::cap_height(18.0, Face::BodyItalic) + 20.0;
    y = if draw {
        ui::rich_wrapped(&e.body, x, y, BODY_SIZE, BODY_LH, w, TEXT)
    } else {
        y + ui::rich_height(&e.body, BODY_SIZE, BODY_LH, w)
    };

    // Example.
    y += 14.0;
    if draw {
        ui::eyebrow("Example", x, y, TEXT_DIM);
    }
    y += 22.0;
    let code = e.example.trim_end();
    let box_h = code.lines().count() as f32 * CODE_LH + 24.0;
    if draw {
        ui::rrect(x, y, w, box_h, 5.0, EDITOR_BG);
        ui::rrect_lines(x, y, w, box_h, 5.0, 1.0, UI_BORDER);
        draw_code(code, x + 18.0, y + 12.0, CODE_SIZE, CODE_LH);
    }
    y += box_h + 16.0;

    // Where the player met it.
    let mut met: Vec<&crate::puzzle::Puzzle> = gs
        .puzzles
        .values()
        .filter(|p| p.concepts.contains(&e.id))
        .collect();
    met.sort_by(|a, b| a.id.cmp(&b.id));
    if !met.is_empty() {
        let names: Vec<String> = met.iter().map(|p| format!("**{}**", p.title)).collect();
        let line = format!("Found in: {}", codex::join_and(&names));
        y = if draw {
            ui::rich_wrapped(&line, x, y, 15.0, 22.0, w, TEXT_DIM)
        } else {
            y + ui::rich_height(&line, 15.0, 22.0, w)
        };
        // Mastery: how it was earned, or how to earn it.
        let (line, color) = match codex::mastered_by(gs, &e.id) {
            Some(t) => (
                format!("**Mastered**: you solved **{t}** without a hint."),
                WARN_GOLD,
            ),
            None => (
                "To master this page, solve one of those without revealing a hint.".to_string(),
                TEXT_FAINT,
            ),
        };
        y += 6.0;
        y = if draw {
            ui::rich_wrapped(&line, x, y, 15.0, 22.0, w, color)
        } else {
            y + ui::rich_height(&line, 15.0, 22.0, w)
        };
    }
    y + 8.0 - top
}

fn draw_locked(e: &Entry) {
    let (x, y) = (PAGE.x, PAGE.y + 4.0);
    let ch = codex::chapter(&e.book);
    ui::eyebrow(
        &format!("Book §{} · {}", e.book, codex::chapter_name(ch)),
        x,
        y,
        TEXT_FAINT,
    );
    view::text_top("A blank page", x, y + 22.0, 40.0, TEXT_FAINT, Face::Heading);
    let r = Rect::new(x, y + 90.0, PAGE.w - 24.0, 120.0);
    ui::dashed_rect(r.x, r.y, r.w, r.h, 1.5, 8.0, 6.0, UI_BORDER);
    ui::rich_wrapped(
        "Doc hasn't seen this idea yet. Open a terminal that uses it and the page fills itself in.",
        r.x + 24.0,
        r.y + 28.0,
        BODY_SIZE,
        BODY_LH,
        r.w - 48.0,
        TEXT_DIM,
    );
}
