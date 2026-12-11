//! The Spanish lesson screen, opened at a chalkboard (and for the Spanish
//! boss's rounds and bug quizzes). Three phases:
//!
//! 1. **Notes**: Tilde teaches the lesson's words and one idea.
//! 2. **Exercises**: choose, translate (typed), fill the gap, put in order.
//!    A miss goes back in the queue, so every exercise ends up right once.
//! 3. **Done**: a summary; first completion solves the lesson and pays XP.
//!
//! Typing: the accent key (`) cycles the letter before the cursor
//! (a → á, n → ñ, u → ú → ü, ? → ¿, ! → ¡). Grading forgives missing
//! accents and single typos, but says so. Pure rules live in `spanish`.

use super::GameState;
use super::quiz::QuizOutcome;
use crate::art::palette::*;
use crate::art::{BossPose, BugPose, Mood, TildePose, draw_boss, draw_bug, draw_tilde};
use crate::audio::{self, Sfx};
use crate::boss::{self, Boss};
use crate::spanish::{self, Exercise, Kind, LineInput, MAX_LEVEL, Response, Verdict, Word};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

pub enum LessonEvent {
    Close,
    /// The lesson (or boss round) was just completed for the first time.
    Solved,
    /// A bug's quiz ended.
    Quiz(QuizOutcome),
}

enum Mode {
    Lesson,
    Boss { boss: Box<Boss>, stage: usize },
    Bug,
}

#[derive(PartialEq, Eq)]
enum Phase {
    Notes,
    Exercise,
    Done,
}

const PANEL: Rect = Rect {
    x: 20.0,
    y: 20.0,
    w: 1240.0,
    h: 680.0,
};
/// The right column: where the lesson itself happens.
const COL_X: f32 = 452.0;
const COL_W: f32 = 768.0;
const ROW_H: f32 = 54.0;

const RIGHT: [&str; 6] = [
    "¡Muy bien!",
    "¡Excelente!",
    "¡Eso es!",
    "¡Perfecto, Lupita!",
    "¡Qué bien hablas!",
    "¡Bravo!",
];
const ACCENTS: [&str; 3] = [
    "¡Casi! Right words, but accents aren't decoration: they change the sound, sometimes the meaning.",
    "Correct... but where are my accents? Press ` after the letter.",
    "I'll count it. Next time, the accents too, ¿eh?",
];
const TYPO: [&str; 2] = [
    "A little typo. I'll let it pass... this time.",
    "One letter off! Close enough, but look at the spelling.",
];
const WRONG: [&str; 3] = [
    "No te preocupes: look at the answer. That one comes back later.",
    "Hmm, no. Read the answer, and we'll try it again in a moment.",
    "¡Ay! Not quite. Learning is mistakes, one after another!",
];

pub struct LessonScreen {
    /// The lesson's id (or the bug quiz's id).
    pub id: String,
    title: String,
    title_en: String,
    floor: u32,
    notes: String,
    words: Vec<Word>,
    xp: u32,
    mode: Mode,
    /// Position of this station in its room: (n, of).
    index: (usize, usize),
    phase: Phase,
    /// Exercises still to get right; the first is the current one.
    queue: Vec<Exercise>,
    total: usize,
    right: usize,
    mistakes: usize,
    /// Answer state for the current exercise.
    input: LineInput,
    /// Choose: display row -> choice index. Order: display tile -> word.
    order: Vec<usize>,
    selected: usize,
    /// Order: the tiles picked so far (indexes into the display order).
    picked: Vec<usize>,
    verdict: Option<Verdict>,
    /// What Tilde (or the boss, or the bug) is saying.
    bubble: String,
    /// Done for the first time this visit (pays XP once).
    newly_solved: bool,
    /// A rematch with a beaten boss: no XP, but a win still reports `Solved`.
    rematch: bool,
    time: f32,
    /// Tilde teaches the lessons.
    lupita: TildePose,
    boss_pose: BossPose,
    bug: BugPose,
    lines_i: usize,
    seed: u64,
}

impl LessonScreen {
    /// A lesson at a chalkboard. Meeting it adds its words to the deck.
    pub fn open(id: &str, index: (usize, usize), gs: &mut GameState) -> Option<Self> {
        let l = gs.lessons.get(id)?.clone();
        for w in &l.words {
            spanish::meet(&mut gs.vocab, &w.es);
        }
        gs.save.dirty = true;
        let solved = gs.solved.contains(id);
        let bubble = if solved {
            "You finished this one already. Practice is never wasted, ¡vamos!".to_string()
        } else if index.0 == 1 && l.floor == 1 && gs.xp_es == 0 {
            "¡Bienvenido a clase! First, my notes. Read them out loud: your mouth has to learn too."
                .to_string()
        } else {
            "Read my notes first, then show me what you've got.".to_string()
        };
        Some(Self::new(
            l.id.clone(),
            &l.title,
            &l.title_en,
            l.floor,
            &l.notes,
            l.words.clone(),
            l.xp,
            l.exercises.clone(),
            Mode::Lesson,
            index,
            bubble,
        ))
    }

    /// The boss round `stage` (its lesson's exercises, no notes).
    pub fn open_boss(b: &Boss, stage: usize, gs: &mut GameState) -> Option<Self> {
        let st = b.stages.get(stage)?;
        let l = gs.lessons.get(&st.puzzle)?.clone();
        for w in &l.words {
            spanish::meet(&mut gs.vocab, &w.es);
        }
        gs.save.dirty = true;
        let mut s = Self::new(
            l.id.clone(),
            &l.title,
            &l.title_en,
            l.floor,
            "",
            l.words.clone(),
            l.xp,
            l.exercises.clone(),
            Mode::Boss {
                boss: Box::new(b.clone()),
                stage,
            },
            (stage + 1, b.stages.len()),
            st.taunt.clone(),
        );
        s.start_exercises();
        Some(s)
    }

    /// A boss round again, for fun (no XP; progress is untouched).
    pub fn open_rematch(b: &Boss, stage: usize, gs: &mut GameState) -> Option<Self> {
        let mut s = Self::open_boss(b, stage, gs)?;
        s.rematch = true;
        s.xp = 0;
        Some(s)
    }

    /// A bug's quick question.
    pub fn open_bug(q: &spanish::Quiz, gs: &GameState) -> Self {
        // Practise any known words the answer uses.
        let words: Vec<Word> = gs
            .lessons
            .values()
            .flat_map(|l| l.words.iter())
            .filter(|w| gs.vocab.contains_key(&w.es))
            .cloned()
            .collect();
        let mut s = Self::new(
            q.id.clone(),
            "¡Un bicho!",
            "A bug!",
            q.floor,
            "",
            words,
            0,
            vec![q.exercise.clone()],
            Mode::Bug,
            (1, 1),
            "¡Bzzz! Answer me this, señorita!".into(),
        );
        s.start_exercises();
        s
    }

    #[allow(clippy::too_many_arguments)]
    fn new(
        id: String,
        title: &str,
        title_en: &str,
        floor: u32,
        notes: &str,
        words: Vec<Word>,
        xp: u32,
        exercises: Vec<Exercise>,
        mode: Mode,
        index: (usize, usize),
        bubble: String,
    ) -> Self {
        clear_input_queue();
        audio::play(Sfx::Strum);
        let total = exercises.len();
        Self {
            id,
            title: title.into(),
            title_en: title_en.into(),
            floor,
            notes: notes.into(),
            words,
            xp,
            mode,
            index,
            phase: Phase::Notes,
            queue: exercises,
            total,
            right: 0,
            mistakes: 0,
            input: LineInput::default(),
            order: Vec::new(),
            selected: 0,
            picked: Vec::new(),
            verdict: None,
            bubble,
            newly_solved: false,
            rematch: false,
            time: 0.0,
            lupita: TildePose {
                look: 1.0,
                ..Default::default()
            },
            boss_pose: BossPose::default(),
            bug: BugPose {
                facing: 1.0,
                ..Default::default()
            },
            lines_i: macroquad::rand::gen_range(0, 100),
            seed: macroquad::rand::gen_range(0, 1_000_000),
        }
    }

    pub fn boss_id(&self) -> Option<&str> {
        match &self.mode {
            Mode::Boss { boss, .. } => Some(&boss.id),
            _ => None,
        }
    }

    fn start_exercises(&mut self) {
        self.phase = Phase::Exercise;
        self.load_current();
    }

    /// Reset the answer state for the exercise at the front of the queue.
    fn load_current(&mut self) {
        self.input.clear();
        self.picked.clear();
        self.selected = 0;
        self.verdict = None;
        self.seed = self.seed.wrapping_add(7919);
        let n = match self.queue.first() {
            Some(ex) if ex.kind == Kind::Choose => ex.choices.len(),
            Some(ex) if ex.kind == Kind::Order => ex.words.len(),
            _ => 0,
        };
        self.order = if n >= 2 {
            spanish::shuffled(n, self.seed)
        } else {
            (0..n).collect()
        };
        clear_input_queue();
    }

    fn current(&self) -> Option<&Exercise> {
        self.queue.first()
    }

    fn pick_line<'a>(&mut self, lines: &[&'a str]) -> &'a str {
        self.lines_i += 1;
        lines[self.lines_i % lines.len()]
    }

    /// Grade the current answer.
    fn check(&mut self, gs: &mut GameState) {
        let Some(ex) = self.current().cloned() else {
            return;
        };
        let response = match ex.kind {
            Kind::Choose => Response::Choice(self.order[self.selected]),
            Kind::Translate | Kind::Fill => {
                if self.input.text.trim().is_empty() {
                    return;
                }
                Response::Text(self.input.text.clone())
            }
            Kind::Order => {
                if self.picked.len() < ex.words.len() {
                    return;
                }
                Response::Order(self.picked.iter().map(|&d| self.order[d]).collect())
            }
        };
        let v = spanish::grade(&ex, &response);
        let passed = v.passed();
        // Practise the words this exercise used.
        let used = format!("{} {} {}", ex.expected(), ex.prompt, ex.sentence);
        for w in spanish::words_in(&self.words, &used) {
            spanish::practise(&mut gs.vocab, &w.es, passed);
        }
        gs.save.dirty = true;
        let line = match (&v, &self.mode) {
            (Verdict::Wrong { .. }, Mode::Boss { boss, .. }) => {
                self.boss_pose.trigger_laugh();
                self.lines_i += 1;
                boss::pick(&boss.lines.wrong, self.lines_i).to_string()
            }
            (Verdict::Wrong { .. }, Mode::Bug) => "¡Ja! Wrong! Bzzz!".to_string(),
            (Verdict::Wrong { .. }, _) => self.pick_line(&WRONG).to_string(),
            (Verdict::Accents { .. }, _) => self.pick_line(&ACCENTS).to_string(),
            (Verdict::Typo { .. }, _) => self.pick_line(&TYPO).to_string(),
            (Verdict::Right, Mode::Boss { boss, .. }) => {
                self.lines_i += 1;
                boss::pick(&boss.lines.hit, self.lines_i).to_string()
            }
            (Verdict::Right, _) => self.pick_line(&RIGHT).to_string(),
        };
        self.bubble = line;
        audio::play(match (&v, &self.mode) {
            (Verdict::Right, Mode::Boss { boss, .. }) if boss.id == "es01-pinata" => Sfx::PinataHit,
            (Verdict::Right, Mode::Boss { boss, .. }) if boss.id == "es03-olla" => Sfx::Lid,
            (Verdict::Right, Mode::Boss { boss, .. }) if boss.id == "es04-veleta" => Sfx::Creak,
            (Verdict::Right, Mode::Boss { boss, .. }) if boss.id == "es05-despertador" => Sfx::Tick,
            (Verdict::Right, Mode::Boss { .. }) => Sfx::Clang,
            (Verdict::Right, _) => Sfx::Correcto,
            (Verdict::Accents { .. } | Verdict::Typo { .. }, _) => Sfx::Casi,
            (Verdict::Wrong { .. }, _) => Sfx::Incorrecto,
        });
        if passed {
            self.right += 1;
            self.lupita.mood = Mood::Happy;
        } else {
            self.mistakes += 1;
        }
        self.verdict = Some(v);
    }

    /// After the feedback: next exercise, or done.
    fn advance(&mut self, gs: &mut GameState) -> Option<LessonEvent> {
        let passed = self.verdict.as_ref().is_some_and(Verdict::passed);
        if matches!(self.mode, Mode::Bug) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return Some(LessonEvent::Quiz(if passed {
                QuizOutcome::Correct
            } else {
                QuizOutcome::Wrong
            }));
        }
        let ex = self.queue.remove(0);
        if !passed {
            self.queue.push(ex);
        }
        self.lupita.mood = Mood::Neutral;
        if self.queue.is_empty() {
            self.phase = Phase::Done;
            self.verdict = None;
            clear_input_queue();
            let first = !gs.solved.contains(&self.id);
            if first || self.rematch {
                if first {
                    gs.solved.insert(self.id.clone());
                    gs.add_xp(self.xp);
                }
                self.newly_solved = true;
                self.lupita.mood = Mood::Happy;
                self.bubble = match &self.mode {
                    Mode::Boss { boss, stage } if *stage + 1 == boss.stages.len() => {
                        self.boss_pose.trigger_hit();
                        boss.lines.defeat.clone()
                    }
                    Mode::Boss { boss, .. } => {
                        self.boss_pose.trigger_hit();
                        self.lines_i += 1;
                        boss::pick(&boss.lines.hit, self.lines_i).to_string()
                    }
                    _ => format!(
                        "¡Lección completa! **+{} XP**. Your words went into my flashcards: press `Tab` to practise them.",
                        self.xp
                    ),
                };
                audio::play(Sfx::Fanfare);
                return Some(LessonEvent::Solved);
            }
            self.bubble =
                "¡Muy bien! Practice makes perfect: **la práctica hace al maestro**.".into();
            return None;
        }
        self.load_current();
        None
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<LessonEvent> {
        self.time += dt;
        self.lupita.time += dt;
        self.lupita.talking = self.time % 6.0 < 1.6;
        self.lupita.mood = match (&self.verdict, self.lupita.mood) {
            (Some(Verdict::Wrong { .. }), _) => Mood::Alert,
            (_, m) => m,
        };
        self.boss_pose.update(dt, false);
        self.bug.time += dt;
        match self.phase {
            Phase::Notes => {
                if is_key_pressed(KeyCode::Escape) {
                    clear_input_queue();
                    audio::play(Sfx::TerminalClose);
                    return Some(LessonEvent::Close);
                }
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || is_mouse_button_pressed(MouseButton::Left)
                {
                    audio::play(Sfx::KeyEnter);
                    self.bubble = "¡Vamos! Take your time.".into();
                    self.start_exercises();
                }
                None
            }
            Phase::Done => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || is_mouse_button_pressed(MouseButton::Left)
                {
                    clear_input_queue();
                    audio::play(Sfx::TerminalClose);
                    return Some(LessonEvent::Close);
                }
                None
            }
            Phase::Exercise => self.update_exercise(gs),
        }
    }

    fn update_exercise(&mut self, gs: &mut GameState) -> Option<LessonEvent> {
        let click = is_mouse_button_pressed(MouseButton::Left);
        if self.verdict.is_some() {
            while get_char_pressed().is_some() {}
            if is_key_pressed(KeyCode::Enter) || click {
                return self.advance(gs);
            }
            if is_key_pressed(KeyCode::Escape) {
                return self.escape();
            }
            return None;
        }
        if is_key_pressed(KeyCode::Escape) {
            return self.escape();
        }
        let ex = self.current().cloned()?;
        if is_key_pressed(KeyCode::F1) && !ex.hint.is_empty() {
            audio::play(Sfx::Hint);
            self.bubble = ex.hint.clone();
        }
        let m = view::mouse();
        match ex.kind {
            Kind::Choose => {
                while get_char_pressed().is_some() {}
                let n = self.order.len();
                let keys = [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4];
                if let Some(i) = keys.iter().take(n).position(|k| is_key_pressed(*k)) {
                    self.selected = i;
                    self.check(gs);
                    return None;
                }
                if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
                    self.selected = (self.selected + 1) % n;
                    audio::play(Sfx::Key);
                } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
                    self.selected = (self.selected + n - 1) % n;
                    audio::play(Sfx::Key);
                }
                let hovered = (0..n).find(|i| self.choice_rect(*i).contains(m));
                if let Some(i) = hovered
                    && mouse_delta_position() != Vec2::ZERO
                {
                    self.selected = i;
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    self.check(gs);
                } else if click && let Some(i) = hovered {
                    self.selected = i;
                    self.check(gs);
                }
            }
            Kind::Translate | Kind::Fill => {
                while let Some(c) = get_char_pressed() {
                    match c {
                        '`' | '´' => {
                            if self.input.accent() {
                                audio::play(Sfx::Accent);
                            }
                        }
                        c if !c.is_control() => {
                            self.input.insert(c);
                            audio::play(if c == ' ' { Sfx::KeySpace } else { Sfx::Key });
                        }
                        _ => {}
                    }
                }
                if is_key_pressed(KeyCode::Backspace) {
                    self.input.backspace();
                    audio::play(Sfx::KeyBack);
                }
                if is_key_pressed(KeyCode::Delete) {
                    self.input.delete();
                }
                if is_key_pressed(KeyCode::Left) {
                    self.input.left();
                }
                if is_key_pressed(KeyCode::Right) {
                    self.input.right();
                }
                if is_key_pressed(KeyCode::Home) {
                    self.input.home();
                }
                if is_key_pressed(KeyCode::End) {
                    self.input.end();
                }
                if is_key_pressed(KeyCode::Enter) {
                    self.check(gs);
                }
            }
            Kind::Order => {
                while get_char_pressed().is_some() {}
                let keys = [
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
                let n = self.order.len();
                let mut take = keys.iter().take(n).position(|k| is_key_pressed(*k));
                if take.is_none() && click {
                    take = (0..n).find(|i| self.tile_rect(*i).contains(m));
                }
                if let Some(i) = take
                    && !self.picked.contains(&i)
                {
                    self.picked.push(i);
                    audio::play(Sfx::Key);
                }
                if is_key_pressed(KeyCode::Backspace) && self.picked.pop().is_some() {
                    audio::play(Sfx::KeyBack);
                }
                if self.picked.len() == n
                    && (is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space))
                {
                    self.check(gs);
                }
            }
        }
        None
    }

    fn escape(&mut self) -> Option<LessonEvent> {
        clear_input_queue();
        audio::play(Sfx::TerminalClose);
        Some(match self.mode {
            Mode::Bug if self.verdict.is_none() => LessonEvent::Quiz(QuizOutcome::Fled),
            Mode::Bug => LessonEvent::Quiz(if self.verdict.as_ref().is_some_and(Verdict::passed) {
                QuizOutcome::Correct
            } else {
                QuizOutcome::Wrong
            }),
            _ => LessonEvent::Close,
        })
    }

    /// Dev hook: answer the current exercise right (or wrong).
    pub fn debug_answer(&mut self, gs: &mut GameState, right: bool) {
        if self.phase == Phase::Notes {
            self.start_exercises();
        }
        let Some(ex) = self.current().cloned() else {
            return;
        };
        match ex.kind {
            Kind::Choose => {
                let want = if right {
                    ex.answer
                } else {
                    (ex.answer + 1) % ex.choices.len()
                };
                self.selected = self.order.iter().position(|&c| c == want).unwrap_or(0);
            }
            Kind::Translate | Kind::Fill => {
                self.input.clear();
                let text = if right {
                    spanish::fold_accents(&ex.answers[0])
                } else {
                    "no sé".to_string()
                };
                for c in text.chars() {
                    self.input.insert(c);
                }
            }
            Kind::Order => {
                self.picked = (0..ex.words.len())
                    .map(|w| self.order.iter().position(|&o| o == w).unwrap_or(0))
                    .collect();
                if !right {
                    self.picked.swap(0, 1);
                }
            }
        }
        self.check(gs);
    }

    /// Dev hook: type `text` into the current answer box.
    pub fn debug_type(&mut self, text: &str) {
        if self.phase == Phase::Notes {
            self.start_exercises();
        }
        for c in text.chars() {
            self.input.insert(c);
        }
    }

    /// Dev hook: skip to exercise `n` (0-based) of the queue.
    pub fn debug_skip(&mut self, n: usize) {
        if self.phase == Phase::Notes {
            self.start_exercises();
        }
        let n = n.min(self.queue.len().saturating_sub(1));
        self.queue.drain(..n);
        self.right += n;
        self.load_current();
    }

    // --- Layout ---------------------------------------------------------

    fn body_top() -> f32 {
        PANEL.y + 124.0
    }

    /// Where the exercise's answer widget starts (below the prompt).
    fn widget_top(&self) -> f32 {
        let prompt = self.current().map_or("", |e| e.prompt.as_str());
        Self::body_top() + 34.0 + ui::rich_height(prompt, 26.0, 36.0, COL_W) + 26.0
    }

    fn choice_rect(&self, i: usize) -> Rect {
        Rect::new(
            COL_X,
            self.widget_top() + i as f32 * (ROW_H + 10.0),
            COL_W,
            ROW_H,
        )
    }

    /// The order tiles' rects (display order), wrapping rows.
    fn tile_rects(&self) -> Vec<Rect> {
        let Some(ex) = self.current() else {
            return Vec::new();
        };
        let top = self.widget_top() + 110.0;
        let (mut x, mut y) = (COL_X, top);
        let mut out = Vec::new();
        for &w in &self.order {
            let tw = ui::keycap_width("9")
                + 10.0
                + view::measure_face(&ex.words[w], 22.0, Face::BodyBold).width
                + 28.0;
            if x + tw > COL_X + COL_W {
                x = COL_X;
                y += 64.0;
            }
            out.push(Rect::new(x, y, tw, 52.0));
            x += tw + 12.0;
        }
        out
    }

    fn tile_rect(&self, i: usize) -> Rect {
        self.tile_rects()
            .get(i)
            .copied()
            .unwrap_or(Rect::new(0.0, 0.0, 0.0, 0.0))
    }

    // --- Drawing --------------------------------------------------------

    pub fn draw(&self, gs: &GameState) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.78));
        let p = PANEL;
        ui::rrect(p.x, p.y, p.w, p.h, 10.0, UI_BG);
        ui::rrect_lines(p.x, p.y, p.w, p.h, 10.0, 2.0, ES_GREEN_DEEP);
        // A papel-picado strip along the top edge, the Spanish screens' mark.
        let colors = [
            THREAD_PINK,
            THREAD_ORANGE,
            ES_GREEN,
            THREAD_BLUE,
            THREAD_YELLOW,
        ];
        let n = 31;
        for i in 0..n {
            let fx = p.x + 24.0 + i as f32 * (p.w - 48.0) / n as f32;
            let c = colors[i % colors.len()];
            let w = (p.w - 48.0) / n as f32 - 6.0;
            draw_rectangle(fx, p.y + 2.0, w, 9.0, with_alpha(c, 0.75));
            draw_triangle(
                vec2(fx, p.y + 11.0),
                vec2(fx + w, p.y + 11.0),
                vec2(fx + w / 2.0, p.y + 16.0),
                with_alpha(c, 0.75),
            );
        }
        self.draw_header(gs);
        self.draw_stage();
        match self.phase {
            Phase::Notes => self.draw_notes(),
            Phase::Exercise => self.draw_exercise(),
            Phase::Done => self.draw_done(gs),
        }
        self.draw_footer();
    }

    fn draw_header(&self, gs: &GameState) {
        let x = PANEL.x + 32.0;
        let eyebrow = match &self.mode {
            Mode::Lesson => format!(
                "Floor {} · Lección {} of {}",
                self.floor, self.index.0, self.index.1
            ),
            Mode::Boss { boss, .. } => format!(
                "Boss · {} · Round {} of {}",
                boss.name, self.index.0, self.index.1
            ),
            Mode::Bug => "Bug · Quick quiz".to_string(),
        };
        let ec = if matches!(self.mode, Mode::Lesson) {
            ES_GREEN
        } else {
            ERROR_RED
        };
        ui::eyebrow(&eyebrow, x, PANEL.y + 32.0, ec);
        let tw = view::text_top(&self.title, x, PANEL.y + 50.0, 34.0, BONE, Face::Heading).width;
        view::text_top(
            &self.title_en,
            x + tw + 16.0,
            PANEL.y + 62.0,
            18.0,
            TEXT_DIM,
            Face::BodyItalic,
        );
        // Progress: one pip per exercise right so far.
        let right_x = PANEL.x + PANEL.w - 32.0;
        let mut cx = right_x;
        if self.xp > 0 {
            let label = if gs.solved.contains(&self.id) && !self.newly_solved {
                "Done".to_string()
            } else {
                format!("+{} XP", self.xp)
            };
            cx -= ui::chip_width(&label, false);
            ui::chip(&label, WARN_GOLD, cx, PANEL.y + 46.0, false);
            cx -= 20.0;
        }
        if self.total > 1 {
            let done = self.right.min(self.total);
            for i in (0..self.total).rev() {
                cx -= 9.0;
                ui::diamond(cx, PANEL.y + 58.0, 7.0, ES_GREEN, i < done);
                cx -= 11.0;
            }
        }
        draw_rectangle(
            PANEL.x + 24.0,
            PANEL.y + 100.0,
            PANEL.w - 48.0,
            1.0,
            UI_BORDER,
        );
    }

    /// The left column: Tilde (or the boss, or the bug) and their bubble.
    fn draw_stage(&self) {
        let floor_y = PANEL.y + PANEL.h - 88.0;
        let cx = PANEL.x + 210.0;
        // A striped serape under her feet.
        let rug = Rect::new(cx - 120.0, floor_y - 12.0, 240.0, 28.0);
        ui::rrect(
            rug.x,
            rug.y,
            rug.w,
            rug.h,
            6.0,
            with_alpha(ES_GREEN_DARK, 0.9),
        );
        let stripes = [
            THREAD_PINK,
            THREAD_ORANGE,
            THREAD_YELLOW,
            ES_GREEN,
            THREAD_BLUE,
        ];
        for (i, c) in stripes.iter().enumerate() {
            let y = rug.y + 4.0 + i as f32 * 4.4;
            draw_rectangle(rug.x + 6.0, y, rug.w - 12.0, 2.0, with_alpha(*c, 0.55));
        }
        let head_top = match &self.mode {
            Mode::Boss { boss, .. } => {
                draw_boss(&boss.id, vec2(cx, floor_y), 1.0, &self.boss_pose);
                floor_y - 250.0
            }
            Mode::Bug => {
                draw_bug(vec2(cx, floor_y - 20.0), 3.2, &self.bug);
                floor_y - 110.0
            }
            Mode::Lesson => {
                draw_tilde(vec2(cx, floor_y), 3.2, &self.lupita);
                floor_y - 3.2 * crate::art::tilde::HEAD_ROOM
            }
        };
        if self.bubble.is_empty() {
            return;
        }
        let edge = match self.mode {
            Mode::Lesson => ES_GREEN,
            _ => ERROR_RED,
        };
        let max_w = 330.0;
        let tw = ui::rich_width(&self.bubble, 17.0, max_w);
        let th = ui::rich_height(&self.bubble, 17.0, 24.0, max_w);
        let (bw, bh) = (tw + 32.0, th + 26.0);
        let bx = (cx - bw / 2.0).clamp(PANEL.x + 16.0, COL_X - 30.0 - bw);
        let by = (head_top - 14.0 - bh).max(Self::body_top() - 10.0);
        ui::rrect(bx, by, bw, bh, 8.0, UI_PANEL);
        ui::rrect_lines(bx, by, bw, bh, 8.0, 2.0, edge);
        let tip = vec2(cx, by + bh + 10.0);
        draw_triangle(
            vec2(tip.x - 9.0, by + bh - 1.0),
            vec2(tip.x + 9.0, by + bh - 1.0),
            tip,
            edge,
        );
        ui::rich_wrapped(&self.bubble, bx + 16.0, by + 13.0, 17.0, 24.0, max_w, TEXT);
    }

    fn draw_notes(&self) {
        let mut y = Self::body_top();
        ui::eyebrow("Tilde's notes", COL_X, y, ES_GREEN);
        y += 30.0;
        y = ui::rich_wrapped(&self.notes, COL_X, y, 19.0, 28.0, COL_W, TEXT) + 18.0;
        if !self.words.is_empty() {
            ui::eyebrow("Palabras nuevas · New words", COL_X, y, TEXT_DIM);
            y += 30.0;
            let col2 = COL_X + 260.0;
            // Rows shrink (down to 28 px) so long word lists stay above
            // the footer.
            let bottom = PANEL.y + PANEL.h - 66.0;
            let row = ((bottom - y) / self.words.len() as f32).clamp(28.0, 38.0);
            let k = row / 38.0;
            for (i, w) in self.words.iter().enumerate() {
                if i % 2 == 0 {
                    ui::rrect(COL_X - 12.0, y - 6.0 * k, COL_W + 24.0, row, 4.0, UI_PANEL);
                }
                let es = 21.0 * k.max(0.85);
                view::text_top(
                    &w.es,
                    COL_X,
                    y + 3.0 * k,
                    es,
                    ES_GREEN_LIGHT,
                    Face::BodyBold,
                );
                let en = 18.0 * k.max(0.85);
                let ew = view::text_top(&w.en, col2, y + 5.0 * k, en, BONE, Face::Body).width;
                if !w.note.is_empty() {
                    view::text_top(
                        format!("({})", w.note),
                        col2 + ew + 12.0,
                        y + 6.0 * k,
                        16.0 * k.max(0.85),
                        TEXT_DIM,
                        Face::BodyItalic,
                    );
                }
                y += row;
            }
        }
    }

    fn kind_label(k: Kind) -> &'static str {
        match k {
            Kind::Choose => "Elige · Choose",
            Kind::Translate => "Traduce · Translate",
            Kind::Fill => "Completa · Fill the gap",
            Kind::Order => "Ordena · Put in order",
        }
    }

    fn draw_exercise(&self) {
        let Some(ex) = self.current() else {
            return;
        };
        let mut y = Self::body_top();
        ui::eyebrow(Self::kind_label(ex.kind), COL_X, y, ES_GREEN);
        y += 34.0;
        ui::rich_wrapped(&ex.prompt, COL_X, y, 26.0, 36.0, COL_W, BONE);
        let top = self.widget_top();
        let answered = self.verdict.is_some();
        match ex.kind {
            Kind::Choose => {
                for (row, &ci) in self.order.iter().enumerate() {
                    let r = self.choice_rect(row);
                    let sel = row == self.selected;
                    let right_one = answered && ci == ex.answer;
                    let wrong_pick = answered && sel && ci != ex.answer;
                    let (bg, edge) = if right_one {
                        (with_alpha(ES_GREEN_DEEP, 0.45), ES_GREEN)
                    } else if wrong_pick {
                        (with_alpha(ERROR_RED, 0.18), ERROR_RED)
                    } else if sel {
                        (UI_PANEL, ES_GREEN)
                    } else {
                        (UI_PANEL, UI_BORDER)
                    };
                    ui::rrect(r.x, r.y, r.w, r.h, 6.0, bg);
                    ui::rrect_lines(r.x, r.y, r.w, r.h, 6.0, 1.5, edge);
                    ui::keycap(&(row + 1).to_string(), r.x + 16.0, r.y + 16.0, edge);
                    let base = r.y + (r.h + view::cap_height(21.0, Face::BodyBold)) / 2.0;
                    view::text_face(
                        &ex.choices[ci],
                        r.x + 60.0,
                        base,
                        21.0,
                        BONE,
                        Face::BodyBold,
                    );
                }
            }
            Kind::Translate | Kind::Fill => {
                let mut by = top;
                if ex.kind == Kind::Fill {
                    // The sentence with the gap, filled live as you type.
                    let (pre, post) = ex.sentence.split_once("___").unwrap_or((&ex.sentence, ""));
                    let size = 30.0;
                    let mut x = COL_X;
                    let base = by + view::cap_height(size, Face::BodyBold);
                    x += view::text_face(pre, x, base, size, BONE, Face::Body).width;
                    let fill = if self.input.is_empty() {
                        "____".to_string()
                    } else {
                        self.input.text.clone()
                    };
                    let fw =
                        view::text_face(&fill, x, base, size, ES_GREEN_LIGHT, Face::BodyBold).width;
                    draw_rectangle(x, base + 6.0, fw, 2.0, ES_GREEN);
                    x += fw;
                    view::text_face(post, x, base, size, BONE, Face::Body);
                    by += 64.0;
                }
                let r = Rect::new(COL_X, by, COL_W, 66.0);
                let edge = match &self.verdict {
                    None => ES_GREEN,
                    Some(v) if v.passed() => ES_GREEN,
                    Some(_) => ERROR_RED,
                };
                ui::rrect(r.x, r.y, r.w, r.h, 6.0, UI_PANEL);
                ui::rrect_lines(r.x, r.y, r.w, r.h, 6.0, 2.0, edge);
                let size = 26.0;
                let base = r.y + (r.h + view::cap_height(size, Face::Body)) / 2.0;
                if self.input.is_empty() && !answered {
                    view::text_face(
                        "Escribe aquí... (type here)",
                        r.x + 20.0,
                        base,
                        size,
                        TEXT_FAINT,
                        Face::BodyItalic,
                    );
                }
                view::text_face(&self.input.text, r.x + 20.0, base, size, BONE, Face::Body);
                if !answered && (self.time * 2.0) % 2.0 < 1.3 {
                    let cx = r.x
                        + 20.0
                        + view::measure_face(self.input.before_cursor(), size, Face::Body).width;
                    draw_rectangle(cx + 1.0, r.y + 16.0, 2.0, r.h - 32.0, ES_GREEN_LIGHT);
                }
                // The accent key, explained right where you type.
                if !answered {
                    let hy = r.y + r.h + 16.0;
                    let mut hx = COL_X;
                    hx += ui::keycap("`", hx, hy, ES_GREEN_DEEP) + 10.0;
                    let base = hy + (22.0 + view::cap_height(15.0, Face::Body)) / 2.0 - 1.0;
                    view::text_face(
                        "after a letter adds its accent:  a » á   n » ñ   u » ú » ü   ? » ¿   ! » ¡",
                        hx,
                        base,
                        15.0,
                        TEXT_DIM,
                        Face::Body,
                    );
                }
            }
            Kind::Order => {
                // The sentence so far, on a line.
                let line_y = top + 70.0;
                draw_rectangle(COL_X, line_y, COL_W, 2.0, UI_BORDER);
                let mut x = COL_X;
                for &d in &self.picked {
                    let w = &ex.words[self.order[d]];
                    let tw = view::measure_face(w, 24.0, Face::BodyBold).width + 24.0;
                    ui::rrect(
                        x,
                        line_y - 54.0,
                        tw,
                        46.0,
                        6.0,
                        with_alpha(ES_GREEN_DEEP, 0.5),
                    );
                    let base =
                        line_y - 54.0 + (46.0 + view::cap_height(24.0, Face::BodyBold)) / 2.0;
                    view::text_face(w, x + 12.0, base, 24.0, BONE, Face::BodyBold);
                    x += tw + 8.0;
                }
                for (i, r) in self.tile_rects().iter().enumerate() {
                    let used = self.picked.contains(&i);
                    let w = &ex.words[self.order[i]];
                    let (bg, fg, edge) = if used {
                        (with_alpha(UI_PANEL, 0.4), TEXT_FAINT, UI_BORDER)
                    } else {
                        (UI_PANEL, BONE, ES_GREEN)
                    };
                    ui::rrect(r.x, r.y, r.w, r.h, 6.0, bg);
                    ui::rrect_lines(r.x, r.y, r.w, r.h, 6.0, 1.5, edge);
                    let kx = r.x + 12.0;
                    ui::keycap(&(i + 1).to_string(), kx, r.y + 15.0, edge);
                    let base = r.y + (r.h + view::cap_height(22.0, Face::BodyBold)) / 2.0;
                    view::text_face(
                        w,
                        kx + ui::keycap_width("9") + 10.0,
                        base,
                        22.0,
                        fg,
                        Face::BodyBold,
                    );
                }
            }
        }
        if let Some(v) = &self.verdict {
            self.draw_feedback(v, ex);
        }
    }

    /// The result band at the bottom of the column.
    fn draw_feedback(&self, v: &Verdict, ex: &Exercise) {
        let (title, color, detail) = match v {
            Verdict::Right => ("¡Correcto!", ES_GREEN, String::new()),
            Verdict::Accents { expected } => (
                "¡Casi! Mind the accents",
                WARN_GOLD,
                format!("Spelled with accents: **{expected}**"),
            ),
            Verdict::Typo { expected } => (
                "Correct, with a typo",
                WARN_GOLD,
                format!("Spelled: **{expected}**"),
            ),
            Verdict::Wrong { expected } => (
                "No es correcto",
                ERROR_RED,
                format!("The answer: **{expected}**. It comes back later."),
            ),
        };
        let mut text = detail;
        if !ex.explain.is_empty() {
            if !text.is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(&ex.explain);
        }
        let h = 64.0
            + if text.is_empty() {
                0.0
            } else {
                ui::rich_height(&text, 17.0, 24.0, COL_W - 40.0) + 8.0
            };
        let y = PANEL.y + PANEL.h - 64.0 - h;
        ui::rrect(
            COL_X - 12.0,
            y,
            COL_W + 24.0,
            h,
            8.0,
            with_alpha(color, 0.14),
        );
        ui::rrect_lines(COL_X - 12.0, y, COL_W + 24.0, h, 8.0, 2.0, color);
        view::text_top(title, COL_X + 8.0, y + 16.0, 24.0, color, Face::Heading);
        if !text.is_empty() {
            ui::rich_wrapped(&text, COL_X + 8.0, y + 52.0, 17.0, 24.0, COL_W - 40.0, TEXT);
        }
    }

    fn draw_done(&self, gs: &GameState) {
        let mut y = Self::body_top() + 10.0;
        let (title, sub) = match &self.mode {
            Mode::Boss { boss, stage } if stage + 1 == boss.stages.len() => (
                "¡Ganaste!",
                "You won! The piñata is broken: candy for everyone.",
            ),
            Mode::Boss { .. } => ("¡Ronda ganada!", "Round won! The next one is coming..."),
            _ => ("¡Lección completa!", "Lesson complete!"),
        };
        view::text_top(title, COL_X, y, 48.0, ES_GREEN, Face::Display);
        y += 66.0;
        view::text_top(sub, COL_X, y, 20.0, TEXT_DIM, Face::BodyItalic);
        y += 48.0;
        let s = if self.mistakes == 1 { "" } else { "s" };
        let stats = format!(
            "**{}** exercises · **{}** mistake{s}{}",
            self.total,
            self.mistakes,
            if self.newly_solved && self.xp > 0 {
                format!(" · **+{} XP**", self.xp)
            } else {
                String::new()
            }
        );
        ui::rich_wrapped(&stats, COL_X, y, 20.0, 28.0, COL_W, TEXT);
        y += 50.0;
        if self.words.is_empty() {
            return;
        }
        ui::eyebrow("Your words · Proficiency", COL_X, y, TEXT_DIM);
        y += 32.0;
        let col_w = COL_W / 2.0;
        for (i, w) in self.words.iter().enumerate() {
            let x = COL_X + (i % 2) as f32 * col_w;
            let ry = y + (i / 2) as f32 * 36.0;
            let lvl = gs.vocab.get(&w.es).copied().unwrap_or(0);
            for k in 0..MAX_LEVEL {
                ui::diamond(x + 8.0 + k as f32 * 16.0, ry + 10.0, 5.5, ES_GREEN, k < lvl);
            }
            view::text_top(&w.es, x + 96.0, ry, 19.0, ES_GREEN_LIGHT, Face::BodyBold);
        }
    }

    fn draw_footer(&self) {
        let items: Vec<(&str, &str)> = match self.phase {
            Phase::Notes => vec![("ENTER", "¡Vamos! Start"), ("ESC", "later")],
            Phase::Done => vec![("ENTER", "back to the dungeon")],
            Phase::Exercise if self.verdict.is_some() => vec![("ENTER", "continue")],
            Phase::Exercise => {
                let hint = self.current().is_some_and(|e| !e.hint.is_empty());
                let mut v = match self.current().map(|e| e.kind) {
                    Some(Kind::Choose) => vec![("1-4", "answer"), ("W / S", "choose")],
                    Some(Kind::Order) => {
                        vec![("1-9", "pick a word"), ("BKSP", "undo"), ("ENTER", "check")]
                    }
                    _ => vec![("ENTER", "check"), ("`", "accent")],
                };
                if hint {
                    v.push(("F1", "hint"));
                }
                v.push((
                    "ESC",
                    if matches!(self.mode, Mode::Bug) {
                        "run"
                    } else {
                        "leave"
                    },
                ));
                v
            }
        };
        let y = PANEL.y + PANEL.h - 44.0;
        draw_rectangle(PANEL.x + 24.0, y - 14.0, PANEL.w - 48.0, 1.0, UI_BORDER);
        ui::key_hints(&items, COL_X, y, 15.0, 28.0, TEXT_DIM);
    }
}
