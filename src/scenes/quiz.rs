//! The quiz a bug asks when Ferris catches it: code on the left, the
//! question and shuffled choices on the right. Answer with 1-4, W/S +
//! Enter, or the mouse; then read why, and Enter to continue.

use crate::art::palette::*;
use crate::art::{BugPose, draw_bug};
use crate::audio::{self, Sfx};
use crate::editor;
use crate::quiz::{Quiz, QuizKind};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuizOutcome {
    Correct,
    Wrong,
    /// ESC before answering: the bug runs off.
    Fled,
}

const PANEL: Rect = Rect {
    x: 120.0,
    y: 90.0,
    w: 1040.0,
    h: 540.0,
};
const BODY_TOP: f32 = 132.0;
const CODE_W: f32 = 520.0;
const CODE_SIZE: f32 = 15.0;
const CODE_LINE: f32 = 23.0;
const GUTTER: f32 = 34.0;
const ROW_H: f32 = 52.0;
const ROW_GAP: f32 = 8.0;

pub struct QuizView {
    pub quiz: Quiz,
    /// Display row -> index into `quiz.choices`.
    order: Vec<usize>,
    selected: usize,
    /// The display row picked, once answered.
    answered: Option<usize>,
    time: f32,
    pose: BugPose,
}

impl QuizView {
    pub fn new(quiz: Quiz) -> Self {
        let mut order: Vec<usize> = (0..quiz.choices.len()).collect();
        for i in (1..order.len()).rev() {
            let j = macroquad::rand::gen_range(0, i + 1);
            order.swap(i, j);
        }
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        Self {
            quiz,
            order,
            selected: 0,
            answered: None,
            time: 0.0,
            pose: BugPose {
                facing: -1.0,
                ..Default::default()
            },
        }
    }

    fn correct(&self) -> bool {
        self.answered
            .is_some_and(|row| self.quiz.is_correct(self.order[row]))
    }

    /// Pick display row `row` (also a dev hook).
    pub fn answer(&mut self, row: usize) {
        if self.answered.is_some() || row >= self.order.len() {
            return;
        }
        self.answered = Some(row);
        self.selected = row;
        audio::play(if self.correct() {
            Sfx::Success
        } else {
            Sfx::Fail
        });
    }

    /// Dev hook: answer right (or wrong).
    pub fn debug_answer(&mut self, right: bool) {
        if let Some(row) =
            (0..self.order.len()).find(|r| self.quiz.is_correct(self.order[*r]) == right)
        {
            self.answer(row);
        }
    }

    fn row_rect(&self, i: usize) -> Rect {
        let (x, w) = Self::right_col();
        Rect::new(
            x,
            PANEL.y + BODY_TOP + i as f32 * (ROW_H + ROW_GAP),
            w,
            ROW_H,
        )
    }

    fn right_col() -> (f32, f32) {
        let x = PANEL.x + 32.0 + CODE_W + 28.0;
        (x, PANEL.x + PANEL.w - 32.0 - x)
    }

    pub fn update(&mut self, dt: f32) -> Option<QuizOutcome> {
        self.time += dt;
        self.pose.time += dt;
        if self.correct() {
            self.pose.squash = (self.pose.squash + dt * 4.0).min(1.0);
        }
        let n = self.order.len();
        let m = view::mouse();
        let hovered = (0..n).find(|i| self.row_rect(*i).contains(m));
        let click = is_mouse_button_pressed(MouseButton::Left);
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space);

        if self.answered.is_some() {
            if enter || click || is_key_pressed(KeyCode::Escape) {
                clear_input_queue();
                audio::play(Sfx::TerminalClose);
                return Some(if self.correct() {
                    QuizOutcome::Correct
                } else {
                    QuizOutcome::Wrong
                });
            }
            return None;
        }
        if is_key_pressed(KeyCode::Escape) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return Some(QuizOutcome::Fled);
        }
        let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
        if let Some(i) = keys.iter().take(n).position(|k| is_key_pressed(*k)) {
            self.answer(i);
            return None;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.selected = (self.selected + 1) % n;
            audio::play(Sfx::Key);
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.selected = (self.selected + n - 1) % n;
            audio::play(Sfx::Key);
        } else if let Some(i) = hovered
            && mouse_delta_position() != Vec2::ZERO
        {
            self.selected = i;
        }
        if enter {
            self.answer(self.selected);
        } else if click && let Some(i) = hovered {
            self.answer(i);
        }
        None
    }

    pub fn draw(&self) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.72));
        let p = PANEL;
        ui::plate(p.x, p.y, p.w, p.h, 8.0, true);
        let x = p.x + 32.0;
        let label = format!("Bug · {}", self.quiz.kind.label());
        ui::eyebrow(&label, x, p.y + 28.0, ERROR_RED);
        view::text_top(
            &self.quiz.question,
            x,
            p.y + 48.0,
            32.0,
            BONE,
            Face::Heading,
        );
        let book = format!("Book §{}", self.quiz.book);
        let bw = view::measure_face(&book, 12.0, Face::Mono).width;
        let base = p.y + 34.0 + view::cap_height(12.0, Face::Mono) / 2.0;
        view::text_face(
            &book,
            p.x + p.w - 150.0 - bw,
            base,
            12.0,
            TEXT_DIM,
            Face::Mono,
        );
        draw_bug(vec2(p.x + p.w - 78.0, p.y + 56.0), 2.0, &self.pose);
        draw_rectangle(p.x + 2.0, p.y + BODY_TOP - 22.0, p.w - 4.0, 1.0, UI_BORDER);

        self.draw_code();
        for i in 0..self.order.len() {
            self.draw_choice(i);
        }
        self.draw_result();

        let items: Vec<(&str, &str)> = if self.answered.is_some() {
            vec![("ENTER", "continue")]
        } else {
            vec![
                ("1-4", "answer"),
                ("W / S", "choose"),
                ("ENTER", "pick"),
                ("ESC", "let it go"),
            ]
        };
        let w = ui::key_hints_width(&items, 14.0, 18.0);
        ui::key_hints(
            &items,
            p.x + (p.w - w) / 2.0,
            p.y + p.h - 46.0,
            14.0,
            18.0,
            TEXT_DIM,
        );
    }

    fn draw_code(&self) {
        let p = PANEL;
        let (x, top) = (p.x + 32.0, p.y + BODY_TOP);
        let lines = self.quiz.code.lines().count();
        let h = lines as f32 * CODE_LINE + 24.0;
        ui::rrect(x, top, CODE_W, h, 6.0, EDITOR_BG);
        ui::rrect_lines(x, top, CODE_W, h, 6.0, 1.0, UI_BORDER);
        let first = top + 12.0;
        // After a spot quiz is answered, mark the line rustc complains about.
        if self.answered.is_some()
            && self.quiz.kind == QuizKind::Spot
            && let Some(l) = self.quiz.error_line
        {
            let y = first + (l as f32 - 1.0) * CODE_LINE;
            draw_rectangle(
                x + 1.0,
                y,
                CODE_W - 2.0,
                CODE_LINE,
                with_alpha(ERROR_RED, 0.14),
            );
            draw_rectangle(x + 1.0, y + 3.0, 3.0, CODE_LINE - 6.0, ERROR_RED);
        }
        for i in 0..lines {
            let n = format!("{}", i + 1);
            let nw = view::measure_face(&n, 12.0, Face::Mono).width;
            let base = first
                + i as f32 * CODE_LINE
                + (CODE_LINE + view::cap_height(12.0, Face::Mono)) / 2.0;
            view::text_face(
                &n,
                x + GUTTER - 10.0 - nw,
                base,
                12.0,
                TEXT_FAINT,
                Face::Mono,
            );
        }
        editor::draw_code(
            &self.quiz.code,
            x + GUTTER + 6.0,
            first,
            CODE_SIZE,
            CODE_LINE,
        );
    }

    fn draw_choice(&self, i: usize) {
        let r = self.row_rect(i);
        let choice = self.order[i];
        let right = self.quiz.is_correct(choice);
        let (fill, edge) = match self.answered {
            Some(_) if right => (with_alpha(RUNE_SOLVED, 0.12), RUNE_SOLVED),
            Some(a) if a == i => (with_alpha(ERROR_RED, 0.12), ERROR_RED),
            Some(_) => (UI_PANEL, UI_BORDER),
            None if i == self.selected => (UI_PANEL_HI, RUNE_GLOW),
            None => (UI_PANEL, UI_BORDER),
        };
        ui::rrect(r.x, r.y, r.w, r.h, 5.0, fill);
        ui::rrect_lines(r.x, r.y, r.w, r.h, 5.0, 1.5, edge);
        let key = format!("{}", i + 1);
        ui::keycap(&key, r.x + 12.0, r.y + (r.h - 22.0) / 2.0, edge);
        let text = &self.quiz.choices[choice];
        let tx = r.x + 48.0;
        let tw = r.w - 60.0;
        let color = if self.answered.is_some() && !right && self.answered != Some(i) {
            TEXT_DIM
        } else {
            TEXT
        };
        // A predicted output is program text: show it in the code face.
        if self.quiz.kind == QuizKind::Predict && !text.contains('`') {
            let base = r.y + (r.h + view::cap_height(16.0, Face::Mono)) / 2.0;
            view::text_face(text, tx, base, 16.0, color, Face::Mono);
            return;
        }
        let th = ui::rich_height(text, 15.0, 20.0, tw);
        ui::rich_wrapped(text, tx, r.y + (r.h - th) / 2.0, 15.0, 20.0, tw, color);
    }

    fn draw_result(&self) {
        let Some(_) = self.answered else {
            return;
        };
        let (x, w) = Self::right_col();
        let top = self.row_rect(self.order.len()).y + 6.0;
        let (title, c) = if self.correct() {
            ("Squashed!", RUNE_SOLVED)
        } else {
            ("Not quite... it got away", ERROR_RED)
        };
        view::text_top(title, x, top, 24.0, c, Face::Heading);
        ui::rich_wrapped(&self.quiz.explanation, x, top + 36.0, 15.0, 21.0, w, TEXT);
    }
}
