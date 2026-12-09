//! The "Read first" card: a page from the Rust Book, offered when a room
//! brings Book sections the player hasn't seen yet (and on R any time).
//! Links open the real Book in the browser: each section the room uses,
//! its chapter's overview, and the whole Book.
//!
//! It looks like printed paper on purpose (parchment, dark ink, a
//! bookmark ribbon) so it never reads as Doc talking: Doc explains, the
//! Book teaches.

use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::codex;
use crate::platform;
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

const W: f32 = 720.0;
const ROW_H: f32 = 50.0;
const PAD: f32 = 44.0;

/// One link on the card.
struct Link {
    /// Left column: "§5.1", "Ch 5", "Book".
    tag: String,
    title: String,
    url: String,
    /// A section the player hasn't been shown before.
    new: bool,
}

pub struct StudyCard {
    /// Shown because the room brought new sections (vs. pressed R).
    auto: bool,
    room: String,
    chapters: Vec<u32>,
    links: Vec<Link>,
    /// Where the chapter/Book links start (a rule goes above them).
    split: usize,
    selected: usize,
    status: Option<String>,
    time: f32,
}

impl StudyCard {
    /// `sections` in Book order with whether each is new to the player.
    pub fn new(room: &str, sections: &[(String, bool)], auto: bool) -> Self {
        let mut links = Vec::new();
        let mut chapters = Vec::new();
        for (sec, new) in sections {
            let ch = codex::chapter(sec);
            if !chapters.contains(&ch) {
                chapters.push(ch);
            }
            if let Some(url) = codex::book_url(sec) {
                links.push(Link {
                    tag: format!("§{sec}"),
                    title: codex::section_title(sec).unwrap_or("").into(),
                    url,
                    new: *new,
                });
            }
        }
        let split = links.len();
        for &ch in &chapters {
            if let Some(url) = codex::chapter_url(ch) {
                links.push(Link {
                    tag: format!("Ch {ch}"),
                    title: format!("Chapter {ch} from the start: {}", codex::chapter_name(ch)),
                    url,
                    new: false,
                });
            }
        }
        links.push(Link {
            tag: "Book".into(),
            title: "The whole Rust Book, contents page".into(),
            url: codex::BOOK_URL.into(),
            new: false,
        });
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        Self {
            auto,
            room: room.into(),
            chapters,
            links,
            split,
            selected: 0,
            status: None,
            time: 0.0,
        }
    }

    fn height(&self) -> f32 {
        let status = if self.status.is_some() { 30.0 } else { 0.0 };
        176.0 + self.links.len() as f32 * ROW_H + 18.0 + status + 74.0
    }

    fn top(&self) -> f32 {
        ((view::H - self.height()) / 2.0).max(12.0)
    }

    fn row_rect(&self, i: usize) -> Rect {
        let extra = if i >= self.split { 18.0 } else { 0.0 };
        let x = (view::W - W) / 2.0;
        Rect::new(
            x + PAD - 12.0,
            self.top() + 176.0 + i as f32 * ROW_H + extra,
            W - 2.0 * PAD + 24.0,
            ROW_H - 6.0,
        )
    }

    fn open(&mut self, i: usize) {
        let Some(link) = self.links.get(i) else {
            return;
        };
        self.selected = i;
        audio::play(Sfx::Snap);
        self.status = Some(match platform::open_url(&link.url) {
            Ok(()) => format!(
                "Opened {} in your browser. Come back when you're ready!",
                link.tag
            ),
            Err(e) => format!("Hm, {e}. It's at {}", link.url),
        });
    }

    /// Returns true when the card should close.
    pub fn update(&mut self, dt: f32) -> bool {
        self.time += dt;
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Space) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return true;
        }
        let n = self.links.len();
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.selected = (self.selected + 1) % n;
            audio::play(Sfx::Key);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.selected = (self.selected + n - 1) % n;
            audio::play(Sfx::Key);
        }
        const DIGITS: [KeyCode; 9] = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
            KeyCode::Key6,
            KeyCode::Key7,
            KeyCode::Key8,
            KeyCode::Key9,
        ];
        for (i, k) in DIGITS.iter().enumerate().take(n) {
            if is_key_pressed(*k) {
                self.open(i);
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            self.open(self.selected);
        }
        let m = view::mouse();
        if let Some(i) = (0..n).find(|&i| self.row_rect(i).contains(m)) {
            if mouse_delta_position() != Vec2::ZERO {
                self.selected = i;
            }
            if is_mouse_button_pressed(MouseButton::Left) {
                self.open(i);
            }
        }
        false
    }

    pub fn draw(&self) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.72));
        let x = (view::W - W) / 2.0;
        let y = self.top();
        let h = self.height();

        // The page: a drop shadow, a darker edge, paper, a binding stripe.
        ui::rrect(x + 6.0, y + 10.0, W, h, 6.0, with_alpha(VOID, 0.55));
        ui::rrect(x, y, W, h, 6.0, PARCHMENT_EDGE);
        ui::rrect(x + 3.0, y + 3.0, W - 6.0, h - 6.0, 4.0, PARCHMENT);
        draw_rectangle(x + 3.0, y + 3.0, 10.0, h - 6.0, PARCHMENT_SHADE);
        draw_line(
            x + 13.0,
            y + 3.0,
            x + 13.0,
            y + h - 3.0,
            1.0,
            PARCHMENT_EDGE,
        );

        // A bookmark ribbon hanging from the top edge, swaying a little.
        let rx = x + W - 92.0;
        let sway = (self.time * 1.7).sin() * 1.5;
        let (rw, rh) = (28.0, 78.0);
        draw_rectangle(rx, y - 6.0, rw, rh, FERRIS_DEEP);
        draw_rectangle(rx + 3.0, y - 6.0, rw - 6.0, rh, FERRIS);
        draw_triangle(
            vec2(rx, y - 6.0 + rh),
            vec2(rx + rw / 2.0 + sway, y - 6.0 + rh - 12.0),
            vec2(rx, y - 6.0 + rh + 14.0),
            FERRIS,
        );
        draw_triangle(
            vec2(rx + rw, y - 6.0 + rh),
            vec2(rx + rw / 2.0 + sway, y - 6.0 + rh - 12.0),
            vec2(rx + rw, y - 6.0 + rh + 14.0),
            FERRIS,
        );

        // Header: an open-book mark, the chapter, the title, why.
        let lx = x + PAD;
        draw_open_book(vec2(lx + 18.0, y + 58.0));
        let chapters = match self.chapters.as_slice() {
            [] => "The Rust Programming Language".to_string(),
            [c] => format!("The Rust Book · Chapter {c}: {}", codex::chapter_name(*c)),
            [a, .., b] => format!("The Rust Book · Chapters {a} to {b}"),
        };
        ui::eyebrow(&chapters, lx + 52.0, y + 36.0, INK_SOFT);
        let title = if self.auto {
            "Read first"
        } else {
            "Read the Book"
        };
        view::text_top(title, lx + 52.0, y + 56.0, 40.0, INK, Face::Heading);
        let intro = if self.auto {
            format!(
                "{} uses these sections of the Book. Read them first: the puzzles get much easier. Press R any time to come back here.",
                self.room
            )
        } else {
            format!(
                "The Book sections behind {}. Reread any time: press R in the dungeon, F4 in a terminal.",
                self.room
            )
        };
        // Plain text only: rich text's bold and code styles are made for
        // dark panels and vanish on paper.
        ui::rich_wrapped(&intro, lx, y + 112.0, 17.0, 25.0, W - 2.0 * PAD, INK);

        // The links.
        for (i, link) in self.links.iter().enumerate() {
            let r = self.row_rect(i);
            if i == self.split {
                draw_line(lx, r.y - 12.0, x + W - PAD, r.y - 12.0, 1.0, PARCHMENT_EDGE);
            }
            if i == self.selected {
                ui::rrect(r.x, r.y, r.w, r.h, 4.0, PARCHMENT_SHADE);
                draw_rectangle(r.x, r.y + 8.0, 3.0, r.h - 16.0, FERRIS);
            }
            let mid = r.y + r.h / 2.0;
            ui::keycap(&(i + 1).to_string(), r.x + 14.0, mid - 11.0, PARCHMENT_EDGE);
            let tag_base = mid + view::cap_height(15.0, Face::Mono) / 2.0;
            view::text_face(&link.tag, r.x + 52.0, tag_base, 15.0, INK_SOFT, Face::Mono);
            let right = r.x + r.w - 14.0;
            let mut tag_w = 0.0;
            if link.new {
                tag_w = ui::chip_width("New", false);
                ui::chip("New", FERRIS_DEEP, right - tag_w, mid - 12.0, false);
            } else if i == self.selected {
                let s = "Enter to open";
                tag_w = view::measure_face(s, 14.0, Face::Body).width;
                let base = mid + view::cap_height(14.0, Face::Body) / 2.0;
                view::text_face(s, right - tag_w, base, 14.0, INK_SOFT, Face::Body);
            }
            let tx = r.x + 112.0;
            let (t, size) = ui::fit(
                &link.title,
                right - tag_w - 12.0 - tx,
                18.0,
                14.0,
                Face::BodyBold,
            );
            let base = mid + view::cap_height(size, Face::BodyBold) / 2.0;
            view::text_face(&t, tx, base, size, INK, Face::BodyBold);
        }

        let mut fy = self.row_rect(self.links.len() - 1).bottom() + 16.0;
        if let Some(s) = &self.status {
            ui::rich_wrapped(s, lx, fy, 15.0, 22.0, W - 2.0 * PAD, INK_SOFT);
            fy += 30.0;
        }
        let close = if self.auto {
            "start exploring"
        } else {
            "close"
        };
        let items = [("1-9", "open a link"), ("W / S", "choose"), ("ESC", close)];
        ui::key_hints(&items, lx, fy + 14.0, 15.0, 22.0, INK_SOFT);
    }
}

/// A small open book in ink: two pages and a spine.
fn draw_open_book(c: Vec2) {
    let (w, h) = (17.0, 22.0);
    for side in [-1.0, 1.0] {
        let outer = c.x + side * w;
        let quad = [
            vec2(c.x, c.y - h / 2.0 + 3.0),
            vec2(outer, c.y - h / 2.0),
            vec2(outer, c.y + h / 2.0 - 2.0),
            vec2(c.x, c.y + h / 2.0),
        ];
        draw_triangle(quad[0], quad[1], quad[2], PARCHMENT_SHADE);
        draw_triangle(quad[0], quad[2], quad[3], PARCHMENT_SHADE);
        for k in 0..4 {
            draw_line(
                quad[k].x,
                quad[k].y,
                quad[(k + 1) % 4].x,
                quad[(k + 1) % 4].y,
                2.0,
                INK,
            );
        }
        for l in 0..3 {
            let ly = c.y - 4.0 + l as f32 * 5.0;
            draw_line(
                c.x + side * 4.0,
                ly,
                c.x + side * (w - 4.0),
                ly - 1.0,
                1.2,
                INK_SOFT,
            );
        }
    }
}
