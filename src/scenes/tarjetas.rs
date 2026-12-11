//! Tilde's flashcards (the notebook's second tab, `cuaderno.rs`): a session
//! of up to ten of the weakest words in the notebook's current filter. Space
//! flips a card; 1 = "otra vez" (again), 2 = "¡lo sé!" (I know it). Each
//! answer moves the word's proficiency (Leitner box) up or back.

use super::GameState;
use crate::art::palette::*;
use crate::art::{Mood, TildePose, draw_tilde};
use crate::audio::{self, Sfx};
use crate::spanish::{self, MAX_LEVEL, Word};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

const SESSION: usize = 10;
const CARD: Rect = Rect {
    x: 400.0,
    y: 170.0,
    w: 560.0,
    h: 330.0,
};

/// What the flashcards want after a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardsAction {
    /// Esc: back to the word table.
    Back,
    /// Tab: close the notebook.
    Close,
}

pub struct Flashcards {
    cards: Vec<Word>,
    /// The words to draw from (`None`: every word met).
    pool: Option<Vec<String>>,
    /// What the deck is ("Tastes · Learning"), shown in the header.
    pub label: String,
    at: usize,
    /// 0 = front (Spanish) .. 1 = back (English), animated.
    flip: f32,
    shown: bool,
    known: usize,
    again: usize,
    time: f32,
    lupita: TildePose,
}

impl Flashcards {
    /// A session from the words in `pool` (`None`: every word met).
    pub fn open(gs: &GameState, pool: Option<Vec<String>>, label: String) -> Self {
        clear_input_queue();
        audio::play(Sfx::Strum);
        let seed = macroquad::rand::gen_range(0, 1_000_000);
        let all: Vec<&Word> = gs.lessons.values().flat_map(|l| l.words.iter()).collect();
        let vocab: spanish::Vocab = match &pool {
            Some(p) => gs
                .vocab
                .iter()
                .filter(|(k, _)| p.contains(k))
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            None => gs.vocab.clone(),
        };
        let cards = spanish::deck(&vocab, SESSION, seed)
            .into_iter()
            .filter_map(|es| all.iter().find(|w| w.es == es).map(|w| (*w).clone()))
            .collect();
        Self {
            cards,
            pool,
            label,
            at: 0,
            flip: 0.0,
            shown: false,
            known: 0,
            again: 0,
            time: 0.0,
            lupita: TildePose {
                look: 1.0,
                ..Default::default()
            },
        }
    }

    /// Dev hook: show the back of the card.
    pub fn debug_flip(&mut self) {
        self.shown = true;
        self.flip = 1.0;
    }

    fn finished(&self) -> bool {
        self.at >= self.cards.len()
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<CardsAction> {
        self.time += dt;
        self.lupita.time += dt;
        self.lupita.talking = self.time < 1.5;
        let target = if self.shown { 1.0 } else { 0.0 };
        self.flip += (target - self.flip) * (dt * 12.0).min(1.0);
        while get_char_pressed().is_some() {}
        if is_key_pressed(KeyCode::Tab) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return Some(CardsAction::Close);
        }
        if is_key_pressed(KeyCode::Escape) {
            clear_input_queue();
            audio::play(Sfx::Key);
            return Some(CardsAction::Back);
        }
        if self.finished() {
            if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                // Another round, from the same words.
                *self = Self::open(gs, self.pool.take(), std::mem::take(&mut self.label));
            }
            return None;
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        if !self.shown {
            if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) || click {
                self.shown = true;
                audio::play(Sfx::CardFlip);
            }
            return None;
        }
        let answer = if is_key_pressed(KeyCode::Key1) {
            Some(false)
        } else if is_key_pressed(KeyCode::Key2)
            || is_key_pressed(KeyCode::Enter)
            || is_key_pressed(KeyCode::Space)
        {
            Some(true)
        } else {
            None
        };
        if let Some(knew) = answer {
            let w = &self.cards[self.at];
            spanish::practise(&mut gs.vocab, &w.es, knew);
            gs.save.dirty = true;
            if knew {
                self.known += 1;
                audio::play(Sfx::Correcto);
                self.lupita.mood = Mood::Happy;
            } else {
                self.again += 1;
                audio::play(Sfx::Casi);
                self.lupita.mood = Mood::Alert;
            }
            self.at += 1;
            self.shown = false;
            self.flip = 0.0;
        }
        None
    }

    /// The cards (the notebook draws the frame and header around them).
    pub fn draw(&self, gs: &GameState) {
        // Which words this deck is drawn from.
        let deck = format!("Deck: {}", self.label);
        let (deck, size) = ui::fit(&deck, 300.0, 16.0, 12.0, Face::Body);
        view::text_top(&deck, 64.0, 170.0, size, TEXT_DIM, Face::Body);

        // Tilde, bottom left, cheering on.
        draw_tilde(vec2(190.0, 600.0), 3.0, &self.lupita);

        if self.cards.is_empty() {
            let msg = "No words here yet! Do a lesson at a chalkboard and its words land in the notebook.";
            ui::rich_wrapped(msg, CARD.x, CARD.y + 120.0, 22.0, 30.0, CARD.w, TEXT);
            self.footer(&[("ESC", "word list"), ("TAB", "close")]);
            return;
        }
        if self.finished() {
            view::text_top(
                "¡Buen trabajo!",
                CARD.x,
                CARD.y + 40.0,
                48.0,
                ES_GREEN,
                Face::Display,
            );
            let s = format!(
                "**{}** known, **{}** to see again. Words you missed come first next round.",
                self.known, self.again
            );
            ui::rich_wrapped(&s, CARD.x, CARD.y + 120.0, 21.0, 30.0, CARD.w, TEXT);
            self.footer(&[
                ("ENTER", "another round"),
                ("ESC", "word list"),
                ("TAB", "close"),
            ]);
            return;
        }

        // The card: it squashes horizontally through the flip.
        let w = &self.cards[self.at];
        let k = (self.flip * std::f32::consts::PI).cos().abs().max(0.02);
        let back = self.flip > 0.5;
        let cw = CARD.w * k;
        let cx = CARD.x + (CARD.w - cw) / 2.0;
        // A shadow and a second card peeking behind (the deck).
        ui::rrect(
            CARD.x + 10.0,
            CARD.y + 12.0,
            CARD.w,
            CARD.h,
            14.0,
            with_alpha(VOID, 0.6),
        );
        if self.at + 1 < self.cards.len() {
            ui::rrect(
                CARD.x + 6.0,
                CARD.y - 8.0,
                CARD.w,
                CARD.h,
                14.0,
                PARCHMENT_SHADE,
            );
        }
        let (bg, edge) = if back {
            (BONE, ES_GREEN_DEEP)
        } else {
            (PARCHMENT, ES_GREEN)
        };
        ui::rrect(cx, CARD.y, cw, CARD.h, 14.0, bg);
        ui::rrect_lines(cx, CARD.y, cw, CARD.h, 14.0, 3.0, edge);
        if k > 0.35 {
            let a = ((k - 0.35) / 0.3).clamp(0.0, 1.0);
            let center = |s: &str, size: f32, face: Face, y: f32, c: Color| {
                let w = view::measure_face(s, size, face).width;
                view::text_top(
                    s,
                    CARD.x + (CARD.w - w) / 2.0,
                    y,
                    size,
                    with_alpha(c, a),
                    face,
                );
            };
            let n = format!("{} / {}", self.at + 1, self.cards.len());
            view::text_top(
                &n,
                cx + 22.0,
                CARD.y + 20.0,
                14.0,
                with_alpha(INK_SOFT, a),
                Face::Mono,
            );
            if back {
                center(&w.es, 30.0, Face::BodyBold, CARD.y + 70.0, ES_GREEN_DEEP);
                center(&w.en, 44.0, Face::Heading, CARD.y + 130.0, INK);
                if !w.note.is_empty() {
                    center(
                        &format!("({})", w.note),
                        19.0,
                        Face::BodyItalic,
                        CARD.y + 196.0,
                        INK_SOFT,
                    );
                }
            } else {
                center(&w.es, 60.0, Face::Display, CARD.y + 110.0, ES_GREEN_DEEP);
                center(
                    "What does it mean?",
                    18.0,
                    Face::BodyItalic,
                    CARD.y + 210.0,
                    INK_SOFT,
                );
            }
            // The word's level, as diamonds along the bottom.
            let lvl = gs.vocab.get(&w.es).copied().unwrap_or(0);
            let total = MAX_LEVEL as f32 * 20.0;
            let lx = CARD.x + (CARD.w - total) / 2.0;
            for i in 0..MAX_LEVEL {
                ui::diamond(
                    lx + 10.0 + i as f32 * 20.0,
                    CARD.y + CARD.h - 34.0,
                    6.0,
                    with_alpha(ES_GREEN_DEEP, a),
                    i < lvl,
                );
            }
        }
        if self.shown {
            self.footer(&[
                ("1", "otra vez · again"),
                ("2", "¡lo sé! · I know it"),
                ("ESC", "word list"),
            ]);
        } else {
            self.footer(&[("SPACE", "flip"), ("ESC", "word list"), ("TAB", "close")]);
        }
    }

    fn footer(&self, items: &[(&str, &str)]) {
        let w = ui::key_hints_width(items, 16.0, 30.0);
        ui::key_hints(
            items,
            CARD.x + (CARD.w - w) / 2.0,
            CARD.y + CARD.h + 40.0,
            16.0,
            30.0,
            TEXT_DIM,
        );
    }
}
