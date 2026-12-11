//! Tilde's notebook (Tab on the Spanish track, where Doc's Codex would be).
//! Two tabs:
//! - **Palabras**: every word met so far as a table (Spanish, English,
//!   topic, proficiency), filtered by topic (sidebar, W/S) and by
//!   proficiency band (chips, A/D).
//! - **Tarjetas**: flashcards (`tarjetas.rs`) drawn from the current filter
//!   (F), so the player can drill one topic or just their shaky words.
//!
//! Rows come from `spanish::word_table`: pure, and unit-tested there.

use super::GameState;
use super::tarjetas::{CardsAction, Flashcards};
use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::spanish::{self, Band, Entry, MAX_LEVEL};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

const SIDE: Rect = Rect {
    x: 44.0,
    y: 160.0,
    w: 270.0,
    h: 470.0,
};
const TABLE: Rect = Rect {
    x: 340.0,
    y: 160.0,
    w: 896.0,
    h: 470.0,
};
const SIDE_ROW: f32 = 28.0;
const ROW: f32 = 34.0;
/// Where rows start under the chips and column labels.
const ROWS_TOP: f32 = 226.0;
const VISIBLE: usize = ((TABLE.y + TABLE.h - ROWS_TOP) / ROW) as usize;
const TAB_TOP: f32 = 104.0;

/// A sidebar line: everything, a floor heading, or a topic.
#[derive(Debug, Clone, PartialEq)]
enum Side {
    All(usize),
    Floor(u32),
    Topic(u32, String, usize),
}

impl Side {
    fn selectable(&self) -> bool {
        !matches!(self, Side::Floor(_))
    }
}

pub struct Notebook {
    table: Vec<Entry>,
    side: Vec<Side>,
    /// Index into `side` (always a selectable line).
    at: usize,
    side_scroll: usize,
    band: Option<Band>,
    scroll: usize,
    cards: Option<Flashcards>,
    time: f32,
}

/// The floor's Spanish name, for the sidebar headings.
fn floor_name(floor: u32) -> String {
    crate::world::floor_intro_es(floor)
        .map(|(name, _)| name.split(" · ").next().unwrap_or(name).to_string())
        .unwrap_or_else(|| format!("Piso {floor}"))
}

fn band_color(b: Band) -> Color {
    match b {
        Band::New => TEXT_DIM,
        Band::Learning => WARN_GOLD,
        Band::Known => ES_GREEN_LIGHT,
        Band::Mastered => ES_GREEN,
    }
}

impl Notebook {
    pub fn open(gs: &GameState) -> Self {
        clear_input_queue();
        audio::play(Sfx::Strum);
        let table = spanish::word_table(gs.lessons.values(), &gs.vocab);
        let mut side = vec![Side::All(table.len())];
        let mut floor = 0;
        for (f, topic, n) in spanish::topics(&table) {
            if f != floor {
                side.push(Side::Floor(f));
                floor = f;
            }
            side.push(Side::Topic(f, topic, n));
        }
        Self {
            table,
            side,
            at: 0,
            side_scroll: 0,
            band: None,
            scroll: 0,
            cards: None,
            time: 0.0,
        }
    }

    /// Dev hook: switch to the flashcards, from the current filter.
    pub fn debug_cards(&mut self, gs: &GameState) {
        self.start_cards(gs);
    }

    /// Dev hooks: filter by topic and band; flip the open flashcard.
    pub fn debug_filter(&mut self, topic: Option<&str>, band: Option<&str>) {
        if let Some(t) = topic
            && let Some(i) = self
                .side
                .iter()
                .position(|s| matches!(s, Side::Topic(_, n, _) if n.eq_ignore_ascii_case(t)))
        {
            self.at = i;
        }
        if let Some(b) = band {
            self.band = Band::ALL
                .into_iter()
                .find(|x| x.label().1.eq_ignore_ascii_case(b));
        }
        self.follow();
    }

    pub fn debug_flip(&mut self) {
        if let Some(c) = &mut self.cards {
            c.debug_flip();
        }
    }

    fn in_topic(&self, e: &Entry) -> bool {
        match &self.side[self.at] {
            Side::Topic(f, t, _) => e.floor == *f && &e.topic == t,
            _ => true,
        }
    }

    /// The rows the filters let through.
    fn rows(&self) -> Vec<&Entry> {
        self.table
            .iter()
            .filter(|e| self.in_topic(e))
            .filter(|e| self.band.is_none_or(|b| Band::of(e.level) == b))
            .collect()
    }

    /// "Tastes · Learning": what the filter shows.
    fn filter_label(&self) -> String {
        let topic = match &self.side[self.at] {
            Side::Topic(_, t, _) => t.clone(),
            _ => "All words".into(),
        };
        match self.band {
            Some(b) => format!("{topic} · {}", b.label().1),
            None => topic,
        }
    }

    fn start_cards(&mut self, gs: &GameState) {
        let pool: Vec<String> = self.rows().iter().map(|e| e.es.clone()).collect();
        let all = matches!(self.side[self.at], Side::All(_)) && self.band.is_none();
        self.cards = Some(Flashcards::open(
            gs,
            if all { None } else { Some(pool) },
            self.filter_label(),
        ));
    }

    /// Keep the selected topic in view; reset the table's scroll.
    fn follow(&mut self) {
        let visible = (SIDE.h / SIDE_ROW) as usize;
        if self.at < self.side_scroll + 1 {
            self.side_scroll = self.at.saturating_sub(1);
        } else if self.at >= self.side_scroll + visible {
            self.side_scroll = self.at + 1 - visible;
        }
        self.scroll = 0;
    }

    fn step_topic(&mut self, dir: i32) {
        let n = self.side.len() as i32;
        let mut i = self.at as i32;
        loop {
            i += dir;
            if i < 0 || i >= n {
                return;
            }
            if self.side[i as usize].selectable() {
                break;
            }
        }
        self.at = i as usize;
        audio::play(Sfx::Key);
        self.follow();
    }

    fn step_band(&mut self, dir: i32) {
        // None, New, Learning, Known, Mastered, as a ring.
        let i = self.band.map_or(0, |b| b as i32 + 1);
        let j = (i + dir).rem_euclid(Band::ALL.len() as i32 + 1);
        self.band = (j > 0).then(|| Band::ALL[j as usize - 1]);
        audio::play(Sfx::Key);
        self.scroll = 0;
    }

    /// The tab buttons: (rect, is the cards tab).
    fn tabs(&self) -> [(Rect, bool); 2] {
        let w1 = ui::chip_width("Palabras · Words", false) + 16.0;
        let w2 = ui::chip_width("Tarjetas · Flashcards", false) + 16.0;
        let right = view::W - 64.0;
        [
            (Rect::new(right - w2 - 8.0 - w1, TAB_TOP, w1, 30.0), false),
            (Rect::new(right - w2, TAB_TOP, w2, 30.0), true),
        ]
    }

    /// Chip rectangles for the band filter: (rect, band).
    fn chips(&self) -> Vec<(Rect, Option<Band>)> {
        let mut x = TABLE.x;
        let mut out = Vec::new();
        for b in std::iter::once(None).chain(Band::ALL.into_iter().map(Some)) {
            let label = self.chip_label(b);
            let w = ui::chip_width(&label, b.is_some());
            out.push((Rect::new(x, TABLE.y, w, 24.0), b));
            x += w + 8.0;
        }
        out
    }

    fn chip_label(&self, b: Option<Band>) -> String {
        let n = self
            .table
            .iter()
            .filter(|e| self.in_topic(e))
            .filter(|e| b.is_none_or(|b| Band::of(e.level) == b))
            .count();
        match b {
            None => format!("All {n}"),
            Some(b) => format!("{} {n}", b.label().1),
        }
    }

    /// Returns true to close the notebook.
    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> bool {
        self.time += dt;
        let m = view::mouse();
        let click = is_mouse_button_pressed(MouseButton::Left);
        if let Some((r, _)) = self.tabs().into_iter().find(|(r, _)| r.contains(m))
            && click
        {
            let cards = r.x > self.tabs()[0].0.x;
            if cards && self.cards.is_none() {
                self.start_cards(gs);
                return false;
            }
            if !cards && self.cards.is_some() {
                self.back_to_list(gs);
                return false;
            }
        }
        if let Some(c) = &mut self.cards {
            match c.update(dt, gs) {
                Some(CardsAction::Close) => return true,
                Some(CardsAction::Back) => self.back_to_list(gs),
                None => {}
            }
            return false;
        }
        while get_char_pressed().is_some() {}
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Tab) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return true;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.step_topic(1);
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.step_topic(-1);
        }
        if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            self.step_band(1);
        }
        if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            self.step_band(-1);
        }
        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::Enter) {
            self.start_cards(gs);
            return false;
        }
        // Scrolling the table: wheel, PageUp/PageDown.
        let max = self.rows().len().saturating_sub(VISIBLE);
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && TABLE.contains(m) {
            self.scroll = if wheel > 0.0 {
                self.scroll.saturating_sub(2)
            } else {
                (self.scroll + 2).min(max)
            };
        }
        if wheel != 0.0 && SIDE.contains(m) {
            let visible = (SIDE.h / SIDE_ROW) as usize;
            let side_max = self.side.len().saturating_sub(visible);
            self.side_scroll = if wheel > 0.0 {
                self.side_scroll.saturating_sub(2)
            } else {
                (self.side_scroll + 2).min(side_max)
            };
        }
        if is_key_pressed(KeyCode::PageDown) {
            self.scroll = (self.scroll + VISIBLE - 1).min(max);
        }
        if is_key_pressed(KeyCode::PageUp) {
            self.scroll = self.scroll.saturating_sub(VISIBLE - 1);
        }
        if click {
            if let Some(i) = self.side_hit(m) {
                self.at = i;
                audio::play(Sfx::Key);
                self.follow();
            }
            if let Some((_, b)) = self.chips().into_iter().find(|(r, _)| r.contains(m)) {
                self.band = b;
                self.scroll = 0;
                audio::play(Sfx::Key);
            }
        }
        false
    }

    fn back_to_list(&mut self, gs: &GameState) {
        // Levels changed while drilling: rebuild, keeping the filters.
        let (at, band, side_scroll) = (self.at, self.band, self.side_scroll);
        *self = Self::open(gs);
        self.at = at.min(self.side.len() - 1);
        self.band = band;
        self.side_scroll = side_scroll;
    }

    fn side_hit(&self, m: Vec2) -> Option<usize> {
        if !SIDE.contains(m) {
            return None;
        }
        let i = self.side_scroll + ((m.y - SIDE.y) / SIDE_ROW) as usize;
        self.side.get(i).filter(|s| s.selectable()).map(|_| i)
    }

    pub fn draw(&self, gs: &GameState) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.93));
        let frame = Rect::new(20.0, 20.0, view::W - 40.0, view::H - 40.0);
        ui::rrect(frame.x, frame.y, frame.w, frame.h, 10.0, UI_BG);
        ui::rrect_lines(frame.x, frame.y, frame.w, frame.h, 10.0, 2.0, ES_GREEN_DEEP);

        // Header: the notebook, overall proficiency, the two tabs.
        let x = 64.0;
        ui::eyebrow("Tilde's notebook · Cuaderno", x, 40.0, ES_GREEN);
        view::text_top("Vocabulario", x, 58.0, 40.0, BONE, Face::Heading);
        let prof = spanish::proficiency(&gs.vocab);
        let stats = format!(
            "**{}** words met · **{}** mastered · proficiency **{:.0}%**",
            gs.vocab.len(),
            spanish::mastered(&gs.vocab),
            prof * 100.0
        );
        ui::rich_wrapped(&stats, x, 112.0, 17.0, 24.0, 600.0, TEXT);
        ui::progress_bar(view::W - 64.0 - 300.0, 72.0, 300.0, 10.0, prof, ES_GREEN);
        let on_cards = self.cards.is_some();
        for (r, cards) in self.tabs() {
            let active = cards == on_cards;
            let label = if cards {
                "Tarjetas · Flashcards"
            } else {
                "Palabras · Words"
            };
            if active {
                ui::rrect(r.x, r.y, r.w, r.h, 5.0, with_alpha(ES_GREEN, 0.16));
                ui::rrect_lines(r.x, r.y, r.w, r.h, 5.0, 1.5, ES_GREEN);
            } else {
                ui::rrect_lines(r.x, r.y, r.w, r.h, 5.0, 1.0, UI_BORDER);
            }
            let c = if active { ES_GREEN_LIGHT } else { TEXT_DIM };
            let lw = ui::eyebrow_width(label);
            ui::eyebrow(label, r.x + (r.w - lw) / 2.0, r.y + 10.0, c);
        }
        draw_rectangle(frame.x + 2.0, 148.0, frame.w - 4.0, 1.0, UI_BORDER);

        if let Some(c) = &self.cards {
            c.draw(gs);
            return;
        }
        self.draw_side();
        self.draw_table();
        let items = [
            ("W / S", "topic"),
            ("A / D", "proficiency"),
            ("PGDN", "scroll"),
            ("F", "flashcards of these"),
            ("TAB", "close"),
        ];
        let w = ui::key_hints_width(&items, 15.0, 24.0);
        ui::key_hints(&items, (view::W - w) / 2.0, 652.0, 15.0, 24.0, TEXT_DIM);
    }

    fn draw_side(&self) {
        let visible = (SIDE.h / SIDE_ROW) as usize;
        for (k, item) in self
            .side
            .iter()
            .enumerate()
            .skip(self.side_scroll)
            .take(visible)
        {
            let y = SIDE.y + (k - self.side_scroll) as f32 * SIDE_ROW;
            let selected = k == self.at;
            if selected {
                ui::rrect(SIDE.x, y, SIDE.w, SIDE_ROW - 2.0, 4.0, UI_PANEL_HI);
                draw_rectangle(SIDE.x, y + 6.0, 3.0, SIDE_ROW - 14.0, ES_GREEN);
            }
            let base = y + (SIDE_ROW - 2.0 + view::cap_height(16.0, Face::Body)) / 2.0;
            let (label, n) = match item {
                Side::All(n) => ("All words".to_string(), Some(*n)),
                Side::Topic(_, t, n) => (t.clone(), Some(*n)),
                Side::Floor(f) => {
                    ui::eyebrow(&floor_name(*f), SIDE.x + 12.0, y + 10.0, ES_GREEN_DEEP);
                    continue;
                }
            };
            let face = if selected { Face::BodyBold } else { Face::Body };
            let c = if selected { BONE } else { TEXT };
            let (label, size) = ui::fit(&label, SIDE.w - 70.0, 16.0, 13.0, face);
            view::text_face(&label, SIDE.x + 14.0, base, size, c, face);
            if let Some(n) = n {
                let s = n.to_string();
                let w = view::measure_face(&s, 14.0, Face::Mono).width;
                view::text_face(
                    &s,
                    SIDE.x + SIDE.w - 12.0 - w,
                    base,
                    14.0,
                    TEXT_DIM,
                    Face::Mono,
                );
            }
        }
        // A scroll hint when the list runs on.
        if self.side.len() > visible {
            let frac = visible as f32 / self.side.len() as f32;
            let h = SIDE.h * frac;
            let top = SIDE.y + SIDE.h * self.side_scroll as f32 / self.side.len() as f32;
            ui::rrect(SIDE.x + SIDE.w + 6.0, top, 3.0, h, 1.5, UI_BORDER);
        }
    }

    fn draw_table(&self) {
        // Band chips: the selected one bright, the others dimmed.
        for (r, b) in self.chips() {
            let color = b.map_or(TEXT, band_color);
            let a = if b == self.band { 1.0 } else { 0.7 };
            ui::chip(
                &self.chip_label(b),
                with_alpha(color, a),
                r.x,
                r.y,
                b.is_some(),
            );
            if b == self.band {
                ui::rrect_lines(r.x, r.y, r.w, r.h, 4.0, 1.0, color);
            }
        }
        // Column labels.
        let cols = [16.0, 260.0, 520.0, 680.0];
        for (c, label) in cols
            .iter()
            .zip(["Español", "English", "Topic", "Proficiency"])
        {
            ui::eyebrow(label, TABLE.x + c, TABLE.y + 44.0, TEXT_FAINT);
        }
        draw_rectangle(TABLE.x, ROWS_TOP - 4.0, TABLE.w, 1.0, UI_BORDER);

        let rows = self.rows();
        if rows.is_empty() {
            let msg = if self.table.is_empty() {
                "No words yet! Do a lesson at a chalkboard and its words land here."
            } else {
                "No words here. Try another topic or proficiency (A / D)."
            };
            ui::rich_wrapped(
                msg,
                TABLE.x + 16.0,
                ROWS_TOP + 30.0,
                18.0,
                26.0,
                700.0,
                TEXT_DIM,
            );
            return;
        }
        for (k, e) in rows.iter().enumerate().skip(self.scroll).take(VISIBLE) {
            let y = ROWS_TOP + (k - self.scroll) as f32 * ROW;
            if k % 2 == 0 {
                ui::rrect(TABLE.x, y, TABLE.w, ROW - 2.0, 3.0, UI_PANEL);
            }
            let base = y + (ROW - 2.0 + view::cap_height(17.0, Face::Body)) / 2.0;
            let (es, s1) = ui::fit(&e.es, 236.0, 18.0, 13.0, Face::BodyBold);
            view::text_face(
                &es,
                TABLE.x + cols[0],
                base,
                s1,
                ES_GREEN_LIGHT,
                Face::BodyBold,
            );
            let en = if e.note.is_empty() {
                e.en.clone()
            } else {
                format!("{} ({})", e.en, e.note)
            };
            let (en, s2) = ui::fit(&en, 250.0, 16.0, 12.0, Face::Body);
            view::text_face(&en, TABLE.x + cols[1], base, s2, TEXT, Face::Body);
            let (topic, s3) = ui::fit(&e.topic, 150.0, 14.0, 11.0, Face::Body);
            view::text_face(&topic, TABLE.x + cols[2], base, s3, TEXT_DIM, Face::Body);
            let band = Band::of(e.level);
            let c = band_color(band);
            for i in 0..MAX_LEVEL {
                let dx = TABLE.x + cols[3] + 6.0 + i as f32 * 15.0;
                ui::diamond(dx, y + (ROW - 2.0) / 2.0, 5.0, c, i < e.level);
            }
            view::text_face(
                band.label().0,
                TABLE.x + cols[3] + 90.0,
                base,
                14.0,
                c,
                Face::BodyBold,
            );
        }
        // Scrollbar, and how many rows there are.
        if rows.len() > VISIBLE {
            let h = TABLE.y + TABLE.h - ROWS_TOP;
            let frac = VISIBLE as f32 / rows.len() as f32;
            let top = ROWS_TOP + h * self.scroll as f32 / rows.len() as f32;
            ui::rrect(TABLE.x + TABLE.w + 6.0, top, 3.0, h * frac, 1.5, UI_BORDER);
        }
        let count = format!("{} words", rows.len());
        let w = view::measure_face(&count, 13.0, Face::Mono).width;
        view::text_top(
            &count,
            TABLE.x + TABLE.w - w,
            TABLE.y + 5.0,
            13.0,
            TEXT_DIM,
            Face::Mono,
        );
    }
}
