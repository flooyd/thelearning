//! The puzzle terminal: task + hints on the left, the code editor, and an
//! output panel with PROBLEMS / TESTS / OUTPUT tabs. Owned by
//! `ExploreScene` while open. Layout spec: `design-system` skill.

use super::GameState;
use crate::art::particles::Particles;
use crate::art::{BossPose, FerrisPose, draw_boss, draw_ferris, palette::*};
use crate::audio::{self, Sfx};
use crate::boss::{self, Boss};
use crate::compiler::{CompileJob, Diagnostic, Level, RunOutcome};
use crate::editor::EditorView;
use crate::puzzle::{Check, Puzzle, Verdict};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

const PANEL: Rect = Rect {
    x: 20.0,
    y: 20.0,
    w: 1240.0,
    h: 680.0,
};
/// Inner content edges.
const LEFT_X: f32 = 48.0;
const LEFT_W: f32 = 328.0;
const RIGHT_X: f32 = 1236.0;
/// The left column must not run into the mascot's bubble below this y.
const LEFT_MAX_Y: f32 = 448.0;
const EDITOR: Rect = Rect {
    x: 400.0,
    y: 108.0,
    w: 840.0,
    h: 352.0,
};
const OUTPUT: Rect = Rect {
    x: 400.0,
    y: 472.0,
    w: 840.0,
    h: 176.0,
};
const OUT_TAB_H: f32 = 30.0;
const MASCOT: Vec2 = Vec2 { x: 110.0, y: 606.0 };
const MASCOT_SCALE: f32 = 1.15;

/// A boss fight in progress in this terminal.
struct BossFight {
    boss_id: String,
    name: String,
    pose: BossPose,
    /// Reaction lines said so far (to rotate through them).
    reactions: usize,
}

pub enum TerminalEvent {
    Close,
    /// Solved for the first time (XP already awarded).
    Solved,
    /// F3: ask Doc (open the Codex on this puzzle's concepts).
    OpenCodex,
}

/// The output panel's tabs. The active one is chosen from the result.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Problems,
    Tests,
    Output,
}

/// The run state shown in the header chip, the borders and the tabs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RunState {
    Idle,
    Compiling,
    CompileError,
    /// Compiled but the check failed (tests, output, panic, timeout).
    Wrong,
    Solved,
    Internal,
}

pub struct TerminalScreen {
    pub puzzle_id: String,
    /// 1-based position of this terminal in its room, and the room's count.
    ordinal: (usize, usize),
    editor: EditorView,
    job: Option<CompileJob>,
    /// The code the running (or last) job compiled.
    submitted: String,
    /// `get_time()` when the current job started.
    job_started: f64,
    /// Outcome, verdict and wall-clock seconds of the last run.
    result: Option<(RunOutcome, Verdict, f32)>,
    /// Index into `diag_list()` of the diagnostic shown in full.
    selected: usize,
    mascot: FerrisPose,
    particles: Particles,
    time: f32,
    /// 1.0 right after solving: green border flash, decays.
    flash: f32,
    /// Ferris's speech bubble text and remaining seconds.
    quip: Option<(String, f32)>,
    /// Set when this terminal is a boss fight: the boss replaces Ferris.
    boss: Option<BossFight>,
    /// A rematch with a beaten boss: start from the starter, keep the
    /// saved draft, no XP; a pass still reports `Solved`.
    rematch: bool,
    /// Passed since opening (rematch: the boss kneels, the bar drops).
    won: bool,
    /// Editor revision last copied into `gs.drafts` (and so autosaved).
    synced_rev: u64,
    /// Revision seen last frame, and seconds since it changed: drafts are
    /// synced after a short pause in typing, not on every keystroke.
    last_rev: u64,
    edit_idle: f32,
    /// Output panel scroll (virtual px) for long test failures / output.
    out_scroll: f32,
}

impl TerminalScreen {
    /// Open the terminal for `puzzle_id`, which is terminal `ordinal.0` of
    /// `ordinal.1` in its room.
    pub fn open(puzzle_id: &str, ordinal: (usize, usize), gs: &GameState) -> Self {
        let p = &gs.puzzles[puzzle_id];
        let code = gs.drafts.get(puzzle_id).unwrap_or(&p.starter);
        // The key that opened us (E) is also queued as a typed char: drop it.
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        let mut editor = EditorView::new(code, EDITOR);
        editor.set_font_size(gs.settings.code_size.font());
        editor.set_assist(gs.settings.code_assist);
        editor.set_book(&p.book);
        let rev = editor.buffer.revision();
        Self {
            puzzle_id: puzzle_id.to_string(),
            ordinal,
            editor,
            job: None,
            submitted: String::new(),
            job_started: 0.0,
            result: None,
            selected: 0,
            mascot: FerrisPose::default(),
            particles: Particles::default(),
            time: 0.0,
            flash: 0.0,
            quip: Some(("Let's crack this one!".into(), 2.5)),
            boss: None,
            rematch: false,
            won: false,
            synced_rev: rev,
            last_rev: rev,
            edit_idle: 0.0,
            out_scroll: 0.0,
        }
    }

    /// This boss stage again, for fun: from the starter code, and nothing
    /// it does touches the save (drafts, XP, progress).
    pub fn open_rematch(b: &Boss, stage: usize, gs: &GameState) -> Self {
        let mut t = Self::open_boss(b, stage, gs);
        t.rematch = true;
        let starter = gs.puzzles[&b.stages[stage].puzzle].starter.clone();
        t.editor.buffer.set_text(&starter);
        t.synced_rev = t.editor.buffer.revision();
        t.last_rev = t.synced_rev;
        t
    }

    /// Copy the editor's text into `gs.drafts` (and mark the save dirty).
    fn sync_draft(&mut self, gs: &mut GameState) {
        let rev = self.editor.buffer.revision();
        if rev != self.synced_rev && !self.rematch {
            gs.drafts
                .insert(self.puzzle_id.clone(), self.editor.buffer.text());
            gs.save.dirty = true;
            self.synced_rev = rev;
        }
    }

    fn puzzle<'a>(&self, gs: &'a GameState) -> &'a Puzzle {
        &gs.puzzles[&self.puzzle_id]
    }

    /// Diagnostics worth listing: errors first, then warnings.
    fn diag_list(&self) -> Vec<&Diagnostic> {
        let Some((o, _, _)) = &self.result else {
            return Vec::new();
        };
        let mut v: Vec<&Diagnostic> = o
            .diagnostics
            .iter()
            .filter(|d| matches!(d.level, Level::Error | Level::Warning))
            .collect();
        v.sort_by_key(|d| d.level != Level::Error);
        v
    }

    fn state(&self) -> RunState {
        if self.job.is_some() {
            return RunState::Compiling;
        }
        match &self.result {
            None => RunState::Idle,
            Some((_, Verdict::Pass, _)) => RunState::Solved,
            Some((_, Verdict::Internal(_), _)) => RunState::Internal,
            Some((o, Verdict::Fail(_), _)) if !o.compiled => RunState::CompileError,
            Some(_) => RunState::Wrong,
        }
    }

    fn tab(&self) -> Tab {
        match &self.result {
            Some((o, _, _)) if !o.compiled => Tab::Problems,
            Some((o, Verdict::Fail(_), _)) if o.tests.iter().any(|t| !t.1) => Tab::Tests,
            _ => Tab::Output,
        }
    }

    /// Ferris says `text` (not in boss fights: the boss has the stage).
    fn say(&mut self, text: &str) {
        if self.boss.is_none() {
            self.quip = Some((text.to_string(), 3.0));
        }
    }

    /// The boss reacts with the next line of a kind.
    fn boss_says(&mut self, gs: &GameState, pick: fn(&Boss, usize) -> String) {
        let Some(f) = &mut self.boss else {
            return;
        };
        let Some(b) = boss::find(gs, &f.boss_id) else {
            return;
        };
        let line = pick(b, f.reactions);
        f.reactions += 1;
        self.quip = Some((line, 4.0));
    }

    /// Open stage `stage` of `boss` as a boss fight.
    pub fn open_boss(b: &Boss, stage: usize, gs: &GameState) -> Self {
        let mut t = Self::open(&b.stages[stage].puzzle, (stage + 1, b.stages.len()), gs);
        t.boss = Some(BossFight {
            boss_id: b.id.clone(),
            name: b.name.clone(),
            pose: BossPose::default(),
            reactions: 0,
        });
        t.quip = Some((b.stages[stage].taunt.clone(), 6.0));
        t
    }

    /// Which boss stage this terminal is, if it's a boss fight.
    pub fn boss_id(&self) -> Option<&str> {
        self.boss.as_ref().map(|f| f.boss_id.as_str())
    }

    fn compile(&mut self, gs: &GameState) {
        self.submitted = self.editor.buffer.text();
        let req = self.puzzle(gs).request(&self.submitted);
        self.job = Some(CompileJob::spawn(req));
        self.job_started = get_time();
        self.mascot.trigger_snap();
        audio::play(Sfx::Compile);
        self.say("Summoning the compiler...");
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<TerminalEvent> {
        self.time += dt;
        self.flash = (self.flash - dt * 0.8).max(0.0);
        self.mascot.update(dt, Vec2::ZERO, 1.0);
        if let Some(f) = &mut self.boss {
            // Kneels once the final stage (this one) is solved.
            let won = !self.rematch || self.won;
            let beaten = boss::find(gs, &f.boss_id).is_some_and(|b| {
                won && b.defeated(gs) && b.stages.last().is_some_and(|s| s.puzzle == self.puzzle_id)
            });
            f.pose.update(dt, beaten);
        }
        self.particles.update(dt);
        if let Some((_, t)) = &mut self.quip {
            *t -= dt;
            if *t <= 0.0 {
                self.quip = None;
            }
        }

        let mut event = None;
        if let Some(job) = &self.job
            && let Some(outcome) = job.poll()
        {
            self.job = None;
            let elapsed = (get_time() - self.job_started) as f32;
            let p = self.puzzle(gs);
            let verdict = p.grade(&self.submitted, &outcome);
            let outcome = p.present(outcome, &self.submitted);
            let xp = p.xp;
            match &verdict {
                Verdict::Pass => {
                    audio::play(Sfx::Success);
                    self.mascot.trigger_joy();
                    self.flash = 1.0;
                    let c = vec2(EDITOR.x + EDITOR.w / 2.0, EDITOR.y + EDITOR.h / 2.0);
                    self.particles.burst(
                        c,
                        40,
                        650.0,
                        &[RUNE_SOLVED, FERRIS, WARN_GOLD, RUNE_GLOW],
                    );
                    self.particles
                        .burst(MASCOT, 30, 380.0, &[FERRIS_LIGHT, WARN_GOLD]);
                    if self.rematch {
                        if !self.won {
                            event = Some(TerminalEvent::Solved);
                        }
                        self.won = true;
                    } else if gs.solved.insert(self.puzzle_id.clone()) {
                        // No hints revealed: this counts toward Codex mastery.
                        if gs.hints_revealed.get(&self.puzzle_id).copied().unwrap_or(0) == 0 {
                            gs.clean.insert(self.puzzle_id.clone());
                        }
                        gs.xp += xp;
                        gs.save.dirty = true;
                        event = Some(TerminalEvent::Solved);
                    }
                    self.say("We did it! The runes glow green!");
                    if let Some(f) = &mut self.boss {
                        f.pose.trigger_hit();
                        let last = boss::find(gs, &f.boss_id).is_some_and(|b| b.defeated(gs));
                        if last {
                            self.boss_says(gs, |b, _| b.lines.defeat.clone());
                        } else {
                            self.boss_says(gs, |b, i| boss::pick(&b.lines.hit, i).to_string());
                        }
                    }
                }
                Verdict::Fail(_) if !outcome.compiled => {
                    audio::play(Sfx::Error);
                    self.mascot.squash = 0.25;
                    self.say("The compiler left us a note. Read it!");
                    if let Some(f) = &mut self.boss {
                        f.pose.trigger_laugh();
                    }
                    self.boss_says(gs, |b, i| boss::pick(&b.lines.compile_error, i).to_string());
                }
                Verdict::Fail(_) => {
                    audio::play(Sfx::Fail);
                    self.mascot.squash = 0.25;
                    self.say("It compiles... but it's not right yet.");
                    if let Some(f) = &mut self.boss {
                        f.pose.trigger_laugh();
                    }
                    self.boss_says(gs, |b, i| boss::pick(&b.lines.wrong, i).to_string());
                }
                Verdict::Internal(_) => {
                    audio::play(Sfx::Fail);
                    self.say("Hmm, that's not your fault.");
                }
            }
            self.result = Some((outcome, verdict, elapsed));
            self.selected = 0;
            self.out_scroll = 0.0;
            // Jump to the first error so the squiggle is in view.
            if let Some(d) = self.diag_list().first()
                && d.level == Level::Error
                && let (Some(l), Some(c)) = (d.line, d.column)
            {
                self.editor.goto(l, c);
            }
        }

        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        // Esc first closes the editor's completion list or pinned card.
        if is_key_pressed(KeyCode::Escape) && !self.editor.has_popup() {
            self.sync_draft(gs);
            return Some(TerminalEvent::Close);
        }
        let submit = is_key_pressed(KeyCode::F5) || (ctrl && is_key_pressed(KeyCode::Enter));
        if submit && self.job.is_none() {
            self.editor.close_popups();
            self.compile(gs);
        }
        if is_key_pressed(KeyCode::F1) {
            let total = self.puzzle(gs).hints.len();
            let n = gs.hints_revealed.entry(self.puzzle_id.clone()).or_default();
            if *n < total {
                *n += 1;
                gs.save.dirty = true;
                audio::play(Sfx::Hint);
                self.say("Here's a nudge.");
            } else {
                self.say("That's every hint I've got!");
            }
        }
        if is_key_pressed(KeyCode::F4) {
            let book = self.puzzle(gs).book.clone();
            if let Some(url) = crate::codex::book_url(&book) {
                audio::play(Sfx::Snap);
                match crate::platform::open_url(&url) {
                    Ok(()) => self.say(&format!("Opened Book §{book} in your browser.")),
                    Err(e) => self.say(&format!("{e}: {url}")),
                }
            }
        }
        if is_key_pressed(KeyCode::F3) {
            self.sync_draft(gs);
            return Some(TerminalEvent::OpenCodex);
        }
        if is_key_pressed(KeyCode::F2) {
            let starter = self.puzzle(gs).starter.clone();
            self.editor.buffer.set_text(&starter);
            audio::play(Sfx::Snap);
            self.say("Fresh start. (Ctrl+Z undoes it)");
        }
        if is_key_pressed(KeyCode::F8) {
            let n = self.diag_list().len();
            if n > 0 {
                self.selected = (self.selected + 1) % n;
                let d = self.diag_list()[self.selected];
                if let (Some(l), Some(c)) = (d.line, d.column) {
                    self.editor.goto(l, c);
                }
            }
        }
        if cfg!(debug_assertions) && is_key_pressed(KeyCode::F9) {
            let sol = self.puzzle(gs).solution.clone();
            self.editor.buffer.set_text(&sol);
        }

        // Mouse wheel over the output panel scrolls it.
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && OUTPUT.contains(view::mouse()) {
            let max = (self.output_content_h(gs) - (OUTPUT.h - OUT_TAB_H)).max(0.0);
            let step = if wheel > 0.0 { -40.0 } else { 40.0 };
            self.out_scroll = (self.out_scroll + step).clamp(0.0, max);
        }

        self.editor.update(dt);
        let rev = self.editor.buffer.revision();
        if rev != self.last_rev {
            self.last_rev = rev;
            self.edit_idle = 0.0;
        } else {
            self.edit_idle += dt;
        }
        // Save drafts on compile too, so "what I ran" is never lost.
        if self.edit_idle > 1.0 || self.job.is_some() {
            self.sync_draft(gs);
        }
        event
    }

    /// This puzzle brings new ideas: point the player at Doc's pages.
    pub fn point_to_codex(&mut self) {
        if self.boss.is_none() {
            self.quip = Some(("New ideas here! **F3** asks Doc about them.".into(), 4.0));
        }
    }

    /// Dev/screenshot hook: replace the code and compile right away.
    pub fn debug_load_and_compile(&mut self, code: &str, gs: &GameState) {
        self.editor.buffer.set_text(code);
        self.compile(gs);
    }

    /// Dev/screenshot hook: the hover card on `word` (its last occurrence).
    pub fn debug_hover(&mut self, word: &str) {
        self.editor.debug_hover(word);
    }

    /// Dev/screenshot hook: type `text` in `main` and open completion.
    pub fn debug_complete(&mut self, text: &str) {
        self.editor.debug_complete(text);
    }

    /// True while waiting on the compiler (used by the screenshot hook).
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Height of the active output tab's content (for scrolling). The
    /// PROBLEMS tab fits itself to the panel instead, so it reports 0.
    fn output_content_h(&self, gs: &GameState) -> f32 {
        let Some((o, verdict, _)) = &self.result else {
            return 0.0;
        };
        match self.tab() {
            Tab::Problems => 0.0,
            Tab::Tests => tests_layout(o).1,
            Tab::Output => output_view(self.puzzle(gs), o, verdict).content_h(OUTPUT.h - OUT_TAB_H),
        }
    }

    // ----- drawing ------------------------------------------------------------------

    pub fn draw(&self, gs: &GameState) {
        let p = self.puzzle(gs);
        let solved = if self.rematch {
            self.won
        } else {
            gs.solved.contains(&self.puzzle_id)
        };
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.82));
        ui::plate(PANEL.x, PANEL.y, PANEL.w, PANEL.h, 6.0, true);

        self.draw_header(p, gs);
        self.draw_left(p, gs, solved);
        self.draw_mascot();

        let state = self.state();
        let border = if self.flash > 0.0 {
            with_alpha(RUNE_SOLVED, 0.4 + 0.6 * self.flash)
        } else {
            match state {
                RunState::Solved => RUNE_SOLVED,
                RunState::CompileError => ERROR_RED,
                RunState::Wrong | RunState::Internal => WARN_GOLD,
                _ => with_alpha(RUNE_GLOW, 0.5),
            }
        };
        let diags: &[Diagnostic] = self.result.as_ref().map_or(&[], |(o, _, _)| &o.diagnostics);
        self.editor.draw(diags, border, &self.editor_status());

        self.draw_output(p);
        self.draw_footer(gs);
        self.particles.draw();
        self.editor.draw_overlay();
    }

    fn editor_status(&self) -> String {
        let Some((o, _, _)) = &self.result else {
            return String::new();
        };
        let plural = |n: usize, w: &str| format!("{n} {w}{}", if n == 1 { "" } else { "s" });
        let errors = o.errors().count();
        let warnings = o
            .diagnostics
            .iter()
            .filter(|d| d.level == Level::Warning)
            .count();
        if errors > 0 {
            plural(errors, "error")
        } else if warnings > 0 {
            plural(warnings, "warning")
        } else if o.compiled {
            "compiled".into()
        } else {
            String::new()
        }
    }

    fn draw_header(&self, p: &Puzzle, gs: &GameState) {
        let (n, total) = self.ordinal;
        let title = view::text_top(&p.title, LEFT_X, 52.0, 32.0, BONE, Face::Heading);
        if let Some(f) = &self.boss {
            ui::eyebrow(
                &format!("Boss · {} · Stage {n} of {total}", f.name),
                LEFT_X,
                36.0,
                ERROR_RED,
            );
            // Health bar after the title.
            let health = if self.rematch {
                1.0 - (n - 1 + usize::from(self.won)) as f32 / total as f32
            } else {
                boss::find(gs, &f.boss_id).map_or(1.0, |b| b.health(gs))
            };
            let x = LEFT_X + title.width + 24.0;
            let y = 52.0 + view::cap_height(32.0, Face::Heading) / 2.0;
            ui::progress_bar(x, y - 4.0, 180.0, 8.0, health, ERROR_RED);
            let label = format!(
                "{} of {total} locks",
                total - (total as f32 * (1.0 - health)).round() as usize
            );
            view::text_face(
                &label,
                x + 192.0,
                y + view::cap_height(12.0, Face::Mono) / 2.0,
                12.0,
                TEXT_DIM,
                Face::Mono,
            );
        } else {
            ui::eyebrow(
                &format!("Floor {} · Terminal {n} of {total}", p.floor),
                LEFT_X,
                36.0,
                TEXT_DIM,
            );
        }

        // Right side, laid out right to left, centred on y=58.
        let cy = 58.0;
        let mut x = RIGHT_X;
        let xp = if self.rematch {
            "Rematch · no XP".to_string()
        } else {
            format!("+{} XP", p.xp)
        };
        x -= ui::chip_width(&xp, false);
        ui::chip(&xp, WARN_GOLD, x, cy - 12.0, false);
        x -= 16.0;
        for i in (0..5).rev() {
            let c = if i < p.difficulty as usize {
                WARN_GOLD
            } else {
                UI_BORDER
            };
            ui::diamond(x - 6.0, cy, 6.0, c, true);
            x -= 14.0;
        }
        x -= 8.0;
        let book = format!("Book §{}", p.book);
        let bw = view::measure_face(&book, 13.0, Face::Mono).width;
        x -= bw;
        let cap = view::cap_height(13.0, Face::Mono);
        view::text_face(&book, x, cy + cap / 2.0, 13.0, TEXT_DIM, Face::Mono);

        let chip = match self.state() {
            RunState::Idle => None,
            RunState::Compiling => Some(("Compiling", WARN_GOLD)),
            RunState::CompileError => Some(("Compile error", ERROR_RED)),
            RunState::Wrong => Some(match &self.result {
                Some((o, _, _)) if !o.tests.is_empty() => ("Tests failing", WARN_GOLD),
                _ => ("Wrong output", WARN_GOLD),
            }),
            RunState::Solved => Some(("Solved", RUNE_SOLVED)),
            RunState::Internal => Some(("Internal error", WARN_GOLD)),
        };
        if let Some((label, color)) = chip {
            x -= 16.0;
            draw_rectangle(x, cy - 10.0, 1.0, 20.0, UI_BORDER);
            x -= 16.0;
            let label = if self.job.is_some() {
                format!("{label}{}", ".".repeat(1 + (self.time * 3.0) as usize % 3))
            } else {
                label.to_string()
            };
            // Size compiling chip for "..." so the dots don't jiggle it.
            let w = ui::chip_width(&label, true).max(if self.job.is_some() {
                ui::chip_width("Compiling...", true)
            } else {
                0.0
            });
            ui::chip(&label, color, x - w, cy - 12.0, true);
        }

        draw_rectangle(40.0, 92.0, 1200.0, 1.0, UI_BORDER);
        draw_rectangle(40.0, 658.0, 1200.0, 1.0, UI_BORDER);
    }

    fn draw_left(&self, p: &Puzzle, gs: &GameState, solved: bool) {
        let label_c = if solved { TEXT_DIM } else { RUNE_GLOW };
        let text_c = if solved { TEXT_DIM } else { TEXT };
        ui::eyebrow("The task", LEFT_X, 112.0, label_c);
        let mut y = ui::rich_wrapped(
            &ui::reflow(&p.prompt),
            LEFT_X,
            130.0,
            17.0,
            25.0,
            LEFT_W,
            text_c,
        );

        if solved && !p.lesson.is_empty() {
            y += 16.0;
            lesson_card(&ui::reflow(&p.lesson), LEFT_X, y, LEFT_W);
            return;
        }
        if p.hints.is_empty() {
            return;
        }

        let total = p.hints.len();
        let revealed = gs
            .hints_revealed
            .get(&self.puzzle_id)
            .copied()
            .unwrap_or(0)
            .min(total);
        y += 22.0;
        ui::eyebrow(
            &format!("Hints · {revealed} of {total}"),
            LEFT_X,
            y,
            WARN_GOLD,
        );
        if revealed < total {
            let label = "reveal next";
            let lw = view::measure_face(label, 12.0, Face::Body).width;
            let kx = LEFT_X + LEFT_W - lw - 8.0 - ui::keycap_width("F1");
            ui::keycap("F1", kx, y - 6.0, UI_BORDER);
            view::text_face(
                label,
                LEFT_X + LEFT_W - lw,
                y + 9.0,
                12.0,
                TEXT_DIM,
                Face::Body,
            );
        }
        y += 24.0;

        // Fit as many of the newest hints as the column allows.
        let hints: Vec<String> = p.hints[..revealed].iter().map(|h| ui::reflow(h)).collect();
        let heights: Vec<f32> = hints.iter().map(|h| hint_card_height(h, LEFT_W)).collect();
        let locked_h = if revealed < total {
            LOCKED_H + 8.0
        } else {
            0.0
        };
        let mut first = 0;
        let fits = |from: usize| {
            y + heights[from..].iter().map(|h| h + 8.0).sum::<f32>() + locked_h <= LEFT_MAX_Y
        };
        while first + 1 < hints.len() && !fits(first) {
            first += 1;
        }
        if first > 0 {
            view::text_top(
                format!(
                    "{first} earlier hint{} hidden",
                    if first == 1 { "" } else { "s" }
                ),
                LEFT_X,
                y,
                13.0,
                TEXT_FAINT,
                Face::BodyItalic,
            );
            y += 22.0;
        }
        for (h, height) in hints.iter().zip(&heights).skip(first) {
            hint_card(h, LEFT_X, y, LEFT_W);
            y += height + 8.0;
        }
        if revealed < total {
            ui::dashed_rect(LEFT_X, y, LEFT_W, LOCKED_H, 1.0, 4.0, 3.0, UI_BORDER);
            view::text_top(
                format!("Hint {} · locked", revealed + 1),
                LEFT_X + 13.0,
                y + (LOCKED_H - view::cap_height(14.0, Face::Body)) / 2.0,
                14.0,
                TEXT_FAINT,
                Face::Body,
            );
        }
    }

    fn draw_mascot(&self) {
        let edge = if let Some(f) = &self.boss {
            draw_boss(&f.boss_id, vec2(104.0, 648.0), 0.9, &f.pose);
            ERROR_RED
        } else {
            draw_ferris(MASCOT, MASCOT_SCALE, &self.mascot);
            FERRIS_LIGHT
        };
        let Some((q, t)) = &self.quip else {
            return;
        };
        let a = t.clamp(0.0, 1.0);
        let (size, line_h, pad_x, pad_y) = (15.0, 20.0, 12.0, 10.0);
        let max_w = if self.boss.is_some() { 236.0 } else { 220.0 };
        let w = ui::rich_width(q, size, max_w - pad_x * 2.0) + pad_x * 2.0;
        let h = ui::rich_height(q, size, line_h, w - pad_x * 2.0) + pad_y * 2.0;
        let (bx, bottom) = (150.0, 560.0);
        let by = bottom - h;
        ui::rrect(bx, by, w, h, 5.0, with_alpha(UI_BG, 0.96 * a));
        ui::rrect_lines(bx, by, w, h, 5.0, 1.5, with_alpha(edge, a));
        // Tail pointing down-left at Ferris's head.
        let ty = bottom - 18.0;
        draw_triangle(
            vec2(bx + 1.0, ty - 7.0),
            vec2(bx + 1.0, ty + 7.0),
            vec2(bx - 8.0, ty),
            with_alpha(edge, a),
        );
        ui::rich_wrapped(
            q,
            bx + pad_x,
            by + pad_y,
            size,
            line_h,
            w - pad_x * 2.0,
            with_alpha(TEXT, a),
        );
    }

    fn draw_footer(&self, gs: &GameState) {
        // Right: save status.
        let (msg, c) = match &gs.save.error {
            Some(_) => ("save failed", ERROR_RED),
            None if !gs.save.enabled => ("", TEXT_FAINT),
            None if self.synced_rev == self.editor.buffer.revision() && !gs.save.dirty => {
                ("autosaved", TEXT_FAINT)
            }
            // Typing: the draft syncs after a short pause.
            None => ("", TEXT_FAINT),
        };
        if !msg.is_empty() {
            let w = view::measure_face(msg, 12.0, Face::Mono).width;
            let base = 668.0 + (19.0 + view::cap_height(12.0, Face::Mono)) / 2.0;
            view::text_face(msg, RIGHT_X - w, base, 12.0, c, Face::Mono);
        }

        let mut items = vec![
            ("F5", "Run"),
            ("F1", "Hint"),
            ("F8", "Next error"),
            ("F3", "Doc"),
            ("F4", "Book"),
            ("F2", "Reset"),
            ("ESC", "Back to dungeon"),
        ];
        if gs.settings.code_assist.hover() {
            items.insert(6, ("F12", "Definition"));
        }
        let w = ui::key_hints(&items, LEFT_X, 668.0, 15.0, 22.0, TEXT_DIM);
        if cfg!(debug_assertions) {
            items.clear();
            ui::key_hints(
                &[("F9", "solution (dev)")],
                LEFT_X + w + 22.0,
                668.0,
                15.0,
                22.0,
                TEXT_FAINT,
            );
        }
    }

    // ----- output panel ---------------------------------------------------------------

    fn draw_output(&self, p: &Puzzle) {
        let r = OUTPUT;
        ui::rrect(r.x, r.y, r.w, r.h, 4.0, EDITOR_BG);
        let state = self.state();
        let tab = self.tab();

        // Tab strip.
        ui::rrect(r.x, r.y, r.w, OUT_TAB_H, 4.0, UI_PANEL_HI);
        draw_rectangle(r.x, r.y + OUT_TAB_H - 1.0, r.w, 1.0, UI_BORDER);
        let diags = self.diag_list();
        let state_c = match state {
            RunState::CompileError => ERROR_RED,
            RunState::Solved => RUNE_SOLVED,
            RunState::Idle | RunState::Compiling => RUNE_GLOW,
            _ => WARN_GOLD,
        };
        let has_result = self.result.is_some() && self.job.is_none();
        let tests = self
            .result
            .as_ref()
            .map_or(&[][..], |(o, _, _)| &o.tests[..]);
        let mut tx = r.x + 15.0;
        let label_top = r.y + 10.0;
        for t in [Tab::Problems, Tab::Tests, Tab::Output] {
            let active = has_result && t == tab;
            let c = if active { TEXT } else { TEXT_FAINT };
            let (name, count, count_c) = match t {
                Tab::Problems => (
                    "Problems",
                    (!diags.is_empty()).then(|| diags.len().to_string()),
                    if diags.iter().any(|d| d.level == Level::Error) {
                        ERROR_RED
                    } else {
                        WARN_GOLD
                    },
                ),
                Tab::Tests => (
                    "Tests",
                    (!tests.is_empty()).then(|| {
                        format!("{}/{}", tests.iter().filter(|t| t.1).count(), tests.len())
                    }),
                    if tests.iter().all(|t| t.1) {
                        RUNE_SOLVED
                    } else {
                        WARN_GOLD
                    },
                ),
                Tab::Output => ("Output", None, TEXT),
            };
            let start = tx;
            tx += ui::eyebrow(name, tx, label_top, c);
            if let Some(n) = count {
                tx += 6.0;
                tx += ui::eyebrow(
                    &n,
                    tx,
                    label_top,
                    if active {
                        count_c
                    } else {
                        with_alpha(count_c, 0.6)
                    },
                );
            }
            if active {
                draw_rectangle(
                    start - 2.0,
                    r.y + OUT_TAB_H - 2.0,
                    tx - start + 4.0,
                    2.0,
                    state_c,
                );
            }
            tx += 22.0;
        }
        if let Some((_, _, secs)) = &self.result
            && self.job.is_none()
        {
            let s = format!("{secs:.2} s");
            let w = view::measure_face(&s, 12.0, Face::Mono).width;
            let base = r.y + (OUT_TAB_H + view::cap_height(12.0, Face::Mono)) / 2.0;
            view::text_face(&s, r.x + r.w - 16.0 - w, base, 12.0, TEXT_DIM, Face::Mono);
        }

        let body = Rect::new(r.x, r.y + OUT_TAB_H, r.w, r.h - OUT_TAB_H);
        if self.job.is_some() {
            // Indeterminate bar + "Compiling…".
            let seg = 160.0;
            let t = (self.time * 0.9).fract();
            let x0 = body.x + (body.w + seg) * t - seg;
            let (a, b) = (x0.max(body.x), (x0 + seg).min(body.x + body.w));
            if b > a {
                draw_rectangle(a, body.y, b - a, 2.0, WARN_GOLD);
            }
            let dots = ".".repeat(1 + (self.time * 3.0) as usize % 3);
            view::text_top(
                format!("Compiling{dots}"),
                body.x + 18.0,
                body.y + 22.0,
                17.0,
                WARN_GOLD,
                Face::BodyBold,
            );
        } else if let Some((o, verdict, _)) = &self.result {
            let scroll = self.out_scroll;
            match tab {
                Tab::Problems => self.draw_problems(body, &diags),
                Tab::Tests => scrolled(body, scroll, tests_layout(o).1, |y| draw_tests(body, y, o)),
                Tab::Output => {
                    let mut v = output_view(p, o, verdict);
                    if let (true, OutputView::Solved { xp, .. }) = (self.rematch, &mut v) {
                        *xp = 0;
                    }
                    scrolled(body, scroll, v.content_h(body.h), |y| v.draw(body, y));
                }
            }
        } else {
            let lines = [
                "Press `F5` to compile and run.",
                "Errors show up here and under your code.",
            ];
            let mut y = body.y + body.h / 2.0 - 22.0;
            for l in lines {
                let w = ui::rich_width(l, 15.0, body.w);
                ui::rich_wrapped(
                    l,
                    body.x + (body.w - w) / 2.0,
                    y,
                    15.0,
                    22.0,
                    body.w,
                    TEXT_DIM,
                );
                y += 24.0;
            }
        }
        ui::rrect_lines(r.x, r.y, r.w, r.h, 4.0, 1.0, UI_BORDER);
    }

    fn draw_problems(&self, body: Rect, diags: &[&Diagnostic]) {
        const ROW_H: f32 = 28.0;
        let mut y = body.y;
        let first = self.selected.saturating_sub(2);
        for (i, d) in diags.iter().enumerate().skip(first).take(3) {
            let c = if d.level == Level::Error {
                ERROR_RED
            } else {
                WARN_GOLD
            };
            let selected = i == self.selected;
            if selected {
                draw_rectangle(body.x + 1.0, y, body.w - 2.0, ROW_H, with_alpha(c, 0.10));
                draw_rectangle(body.x + 1.0, y, 3.0, ROW_H, c);
            }
            let mid = y + ROW_H / 2.0;
            ui::diamond(
                body.x + 22.0,
                mid,
                5.5,
                if selected { c } else { with_alpha(c, 0.6) },
                true,
            );
            let mono_base = mid + view::cap_height(14.0, Face::Mono) / 2.0;
            let loc = match (d.line, d.column) {
                (Some(l), Some(c)) => format!("{l}:{c}"),
                _ => "-".into(),
            };
            let mut x = body.x + 38.0;
            x += view::text_face(&loc, x, mono_base, 14.0, TEXT_DIM, Face::Mono)
                .width
                .max(34.0)
                + 10.0;
            if let Some(code) = &d.code {
                x += view::text_face(code, x, mono_base, 14.0, c, Face::MonoBold).width + 12.0;
            }
            ui::rich_wrapped(
                &d.message,
                x,
                y + 1.0,
                15.0,
                ROW_H,
                body.x + body.w - 16.0 - x,
                TEXT,
            );
            y += ROW_H;
        }
        if diags.len() > 3 {
            let more = format!("{} of {} · F8 cycles", self.selected + 1, diags.len());
            let w = view::measure_face(&more, 12.0, Face::Mono).width;
            view::text_face(
                &more,
                body.x + body.w - 16.0 - w,
                body.y + ROW_H - 9.0,
                12.0,
                TEXT_FAINT,
                Face::Mono,
            );
        }

        let Some(d) = diags.get(self.selected) else {
            return;
        };
        let (snippet, help) = snippet_lines(&d.rendered);
        let help_h = if help.is_some() { 26.0 } else { 0.0 };
        let line_h = 20.0;
        let cap = ((body.y + body.h - 6.0 - help_h - y - 6.0) / line_h)
            .floor()
            .max(0.0) as usize;
        let adv = view::mono_advance(14.0);
        let base_off = (line_h + view::cap_height(14.0, Face::Mono)) / 2.0;
        y += 6.0;
        let max_chars = ((body.w - 80.0) / adv) as usize;
        for l in focus_window(&snippet, cap) {
            let base = y + base_off;
            let x0 = body.x + 61.0;
            let (prefix, rest) = match l.find('|') {
                Some(i) => l.split_at(i + 1),
                None => (l.as_str(), ""),
            };
            let pc = prefix.chars().count();
            view::text_face(prefix, x0, base, 14.0, TEXT_FAINT, Face::Mono);
            let marker = rest.trim_start().chars().next();
            let rc = match marker {
                Some('^') => ERROR_RED,
                Some('-') if !rest.trim_start().starts_with("->") => WARN_GOLD,
                _ => TEXT_DIM,
            };
            let rest: String = rest.chars().take(max_chars.saturating_sub(pc)).collect();
            view::text_face(rest, x0 + pc as f32 * adv, base, 14.0, rc, Face::Mono);
            y += line_h;
        }
        if let Some(h) = help {
            let top = body.y + body.h - 10.0 - 20.0;
            let w = view::text_top(
                "help",
                body.x + 14.0,
                top + 3.0,
                15.0,
                SYN_TYPE,
                Face::BodyBold,
            )
            .width;
            ui::rich_wrapped(
                &format!("· {h}"),
                body.x + 14.0 + w + 6.0,
                top - 1.0,
                15.0,
                22.0,
                body.w - w - 40.0,
                TEXT_DIM,
            );
        }
    }
}

// ----- free-standing pieces ----------------------------------------------------------

const LOCKED_H: f32 = 32.0;
const CARD_PAD_X: f32 = 15.0;
const CARD_PAD_Y: f32 = 11.0;

fn hint_card_height(text: &str, w: f32) -> f32 {
    ui::rich_height(text, 15.0, 21.0, w - CARD_PAD_X * 2.0) + CARD_PAD_Y * 2.0
}

/// A revealed hint: warm tint, 3px gold bar on the left.
fn hint_card(text: &str, x: f32, y: f32, w: f32) {
    let h = hint_card_height(text, w);
    draw_rectangle(x, y, w, h, with_alpha(WARN_GOLD, 0.07));
    draw_rectangle(x, y, 3.0, h, WARN_GOLD);
    ui::rich_wrapped(
        text,
        x + CARD_PAD_X,
        y + CARD_PAD_Y,
        15.0,
        21.0,
        w - CARD_PAD_X * 2.0,
        TEXT,
    );
}

/// "WHY IT WORKS" card shown once the puzzle is solved.
fn lesson_card(text: &str, x: f32, y: f32, w: f32) {
    let body_h = ui::rich_height(text, 15.0, 21.0, w - CARD_PAD_X * 2.0);
    let h = 14.0 + 12.0 + 10.0 + body_h + 14.0;
    ui::rrect(x, y, w, h, 4.0, with_alpha(RUNE_SOLVED, 0.06));
    ui::rrect_lines(x, y, w, h, 4.0, 1.0, with_alpha(RUNE_SOLVED, 0.45));
    ui::eyebrow("Why it works", x + CARD_PAD_X, y + 16.0, RUNE_SOLVED);
    ui::rich_wrapped(
        text,
        x + CARD_PAD_X,
        y + 36.0,
        15.0,
        21.0,
        w - CARD_PAD_X * 2.0,
        TEXT,
    );
}

/// Draw `content` (which starts at the y it's given) scrolled by `scroll`
/// and clipped to `body`, plus a scrollbar when it overflows.
fn scrolled(body: Rect, scroll: f32, content_h: f32, content: impl FnOnce(f32)) {
    let scroll = scroll.clamp(0.0, (content_h - body.h).max(0.0));
    view::push_clip(body);
    content(body.y - scroll);
    view::pop_clip();
    if content_h > body.h {
        let frac = body.h / content_h;
        let top = body.y + body.h * scroll / content_h;
        ui::rrect(
            body.x + body.w - 7.0,
            top + 2.0,
            3.0,
            body.h * frac - 4.0,
            1.5,
            UI_BORDER,
        );
    }
}

const TEST_ROW_H: f32 = 28.0;
const DETAIL_H: f32 = 18.0;

/// One TESTS tab row: name, passed, failure detail lines.
type TestRow<'a> = (&'a str, bool, Vec<String>);

/// TESTS tab rows and their total height.
fn tests_layout(o: &RunOutcome) -> (Vec<TestRow<'_>>, f32) {
    let details = failure_details(&o.stdout);
    let mut rows = Vec::new();
    let mut h = 8.0;
    for (name, ok) in &o.tests {
        // This test's block: "<name> panicked:" + its indented lines.
        let block: Vec<String> = if *ok || o.run_success {
            Vec::new()
        } else {
            details
                .iter()
                .skip_while(|l| *l != &format!("{name} panicked:"))
                .skip(1)
                .take_while(|l| l.starts_with("  "))
                .map(|l| l.trim().to_string())
                .collect()
        };
        h += TEST_ROW_H + block.len() as f32 * DETAIL_H + if block.is_empty() { 0.0 } else { 6.0 };
        rows.push((name.as_str(), *ok, block));
    }
    (rows, h + 4.0)
}

/// TESTS tab: a PASS/FAIL chip per test, each failure's details under it.
fn draw_tests(body: Rect, mut y: f32, o: &RunOutcome) {
    y += 8.0;
    for (name, ok, block) in tests_layout(o).0 {
        let (tag, c) = if ok {
            ("Pass", RUNE_SOLVED)
        } else {
            ("Fail", ERROR_RED)
        };
        let w = ui::chip(tag, c, body.x + 16.0, y, false);
        let base = y + (24.0 + view::cap_height(14.0, Face::Mono)) / 2.0;
        let name_c = if ok { TEXT_DIM } else { TEXT };
        view::text_face(
            name,
            body.x + 16.0 + w.max(52.0) + 10.0,
            base,
            14.0,
            name_c,
            Face::Mono,
        );
        y += TEST_ROW_H;
        for l in &block {
            view::text_top(l, body.x + 90.0, y + 2.0, 13.0, TEXT_DIM, Face::Mono);
            y += DETAIL_H;
        }
        if !block.is_empty() {
            y += 6.0;
        }
    }
}

const CONSOLE_LINE_H: f32 = 20.0;

fn console_h(lines: usize) -> f32 {
    16.0 + CONSOLE_LINE_H * lines.max(1) as f32
}

/// A `VOID` console box with mono lines; `tint` highlights one line.
fn console_box(r: Rect, lines: &[(String, Color)], tint: Option<usize>) {
    ui::rrect(r.x, r.y, r.w, r.h, 4.0, VOID);
    ui::rrect_lines(r.x, r.y, r.w, r.h, 4.0, 1.0, UI_BORDER);
    let adv = view::mono_advance(14.0);
    let max_chars = ((r.w - 28.0) / adv) as usize;
    let mut y = r.y + 8.0;
    for (i, (l, c)) in lines.iter().enumerate() {
        if tint == Some(i) {
            draw_rectangle(
                r.x + 1.0,
                y,
                r.w - 2.0,
                CONSOLE_LINE_H,
                with_alpha(ERROR_RED, 0.12),
            );
        }
        let s: String = l.chars().take(max_chars).collect();
        view::text_face(s, r.x + 14.0, y + 15.0, 14.0, *c, Face::Mono);
        y += CONSOLE_LINE_H;
    }
}

/// What the OUTPUT tab shows. Built once per frame and used for both the
/// scroll extent and drawing, so the two can't disagree.
enum OutputView {
    /// "Solved" headline + console transcript.
    Solved {
        xp: u32,
        lines: Vec<(String, Color)>,
    },
    /// A headline (failure or infrastructure message) + console.
    Message {
        head: String,
        lines: Vec<(String, Color)>,
    },
    /// Wrong stdout: expected vs got, first differing line tinted.
    Diff {
        exp: Vec<String>,
        got: Vec<String>,
        diff: Option<usize>,
    },
}

/// Top of the console box / diff boxes, relative to the panel body.
const SOLVED_TOP: f32 = 72.0;
const MESSAGE_TOP: f32 = 44.0;
const DIFF_TOP: f32 = 34.0;

fn output_view(p: &Puzzle, o: &RunOutcome, verdict: &Verdict) -> OutputView {
    let plain = |s: &str, c: Color| -> Vec<(String, Color)> {
        s.lines().map(|l| (l.to_string(), c)).collect()
    };
    match verdict {
        Verdict::Pass => {
            let (cmd, out): (&str, Vec<(String, Color)>) = if !o.tests.is_empty() {
                (
                    "$ cargo test",
                    vec![(
                        format!("test result: ok. {} passed; 0 failed", o.tests.len()),
                        TEXT,
                    )],
                )
            } else if o.stdout.trim().is_empty() {
                (
                    "$ cargo build",
                    vec![("Finished: no warnings worth a rune.".into(), TEXT)],
                )
            } else {
                ("$ cargo run", plain(o.stdout.trim_end(), TEXT))
            };
            let cmd = match &p.check {
                Check::Stdout { args, .. } if !args.is_empty() && cmd == "$ cargo run" => {
                    format!("{cmd} -- {}", args.join(" "))
                }
                _ => cmd.to_string(),
            };
            let mut lines = vec![(cmd, TEXT_FAINT)];
            lines.extend(out);
            OutputView::Solved { xp: p.xp, lines }
        }
        Verdict::Internal(m) => OutputView::Message {
            head: "Something went wrong outside your code.".into(),
            lines: plain(m, TEXT_DIM),
        },
        Verdict::Fail(m) => {
            if let Check::Stdout { expected, .. } = &p.check
                && o.run_success
                && !o.timed_out
                && !crate::puzzle::output_matches(expected, &o.stdout)
            {
                let exp: Vec<String> = expected.trim().lines().map(String::from).collect();
                let got: Vec<String> = o.stdout.trim().lines().map(String::from).collect();
                let diff = (0..exp.len().max(got.len())).find(|&i| {
                    exp.get(i).map(|s| s.trim_end()) != got.get(i).map(|s| s.trim_end())
                });
                return OutputView::Diff { exp, got, diff };
            }
            let mut msg = m.lines();
            let head = msg.next().unwrap_or("").to_string();
            let mut lines: Vec<(String, Color)> = msg.map(|l| (l.to_string(), TEXT)).collect();
            lines.extend(
                o.stderr
                    .lines()
                    .filter(|l| !l.starts_with("note: run with"))
                    .map(|l| (l.to_string(), TEXT_DIM)),
            );
            if !o.stdout.trim().is_empty() && o.tests.is_empty() {
                lines.extend(plain(&o.stdout, TEXT));
            }
            OutputView::Message { head, lines }
        }
    }
}

impl OutputView {
    /// Console box height: fits the lines, but at least fills the panel.
    fn box_h(&self, top: f32, lines: usize, body_h: f32) -> f32 {
        console_h(lines).max(body_h - top - 12.0)
    }

    fn content_h(&self, body_h: f32) -> f32 {
        match self {
            OutputView::Solved { lines, .. } => {
                SOLVED_TOP + self.box_h(SOLVED_TOP, lines.len(), body_h) + 12.0
            }
            OutputView::Message { lines, .. } if lines.is_empty() => MESSAGE_TOP,
            OutputView::Message { lines, .. } => {
                MESSAGE_TOP + self.box_h(MESSAGE_TOP, lines.len(), body_h) + 12.0
            }
            OutputView::Diff { exp, got, .. } => {
                DIFF_TOP + self.box_h(DIFF_TOP, exp.len().max(got.len()), body_h) + 12.0
            }
        }
    }

    /// Draw with the content's top at `y` (already scrolled).
    fn draw(&self, body: Rect, y: f32) {
        let x = body.x + 18.0;
        let w = body.w - 36.0;
        match self {
            OutputView::Solved { xp, lines } => {
                let d = view::text_top("Solved", x, y + 18.0, 40.0, RUNE_SOLVED, Face::Display);
                let base = y + 18.0 + view::cap_height(40.0, Face::Display);
                view::text_face(
                    "The terminal accepts your code.",
                    x + d.width + 16.0,
                    base - 4.0,
                    15.0,
                    TEXT_DIM,
                    Face::Body,
                );
                let xp = if *xp == 0 {
                    "Rematch won".to_string()
                } else {
                    format!("+{xp} XP")
                };
                let xw = view::measure_face(&xp, 30.0, Face::Display).width;
                view::text_face(&xp, x + w - xw, base, 30.0, WARN_GOLD, Face::Display);
                let h = self.box_h(SOLVED_TOP, lines.len(), body.h);
                console_box(Rect::new(x, y + SOLVED_TOP, w, h), lines, None);
            }
            OutputView::Message { head, lines } => {
                view::text_top(head, x, y + 16.0, 17.0, WARN_GOLD, Face::BodyBold);
                if !lines.is_empty() {
                    let h = self.box_h(MESSAGE_TOP, lines.len(), body.h);
                    console_box(Rect::new(x, y + MESSAGE_TOP, w, h), lines, None);
                }
            }
            OutputView::Diff { exp, got, diff } => {
                let half = (w - 12.0) / 2.0;
                ui::eyebrow("Expected", x, y + 14.0, TEXT_DIM);
                ui::eyebrow("Got", x + half + 12.0, y + 14.0, WARN_GOLD);
                let h = self.box_h(DIFF_TOP, exp.len().max(got.len()), body.h);
                let to = |v: &[String], c: Color| -> Vec<(String, Color)> {
                    v.iter().map(|l| (l.clone(), c)).collect()
                };
                console_box(
                    Rect::new(x, y + DIFF_TOP, half, h),
                    &to(exp, TEXT_DIM),
                    None,
                );
                let got_lines = if got.is_empty() {
                    vec![("(no output)".to_string(), TEXT_FAINT)]
                } else {
                    to(got, TEXT)
                };
                console_box(
                    Rect::new(x + half + 12.0, y + DIFF_TOP, half, h),
                    &got_lines,
                    *diff,
                );
            }
        }
    }
}

/// Split rustc's rendered diagnostic into the code snippet to show (no
/// headline, no `-->` path, no bare `|` spacers, no help/note sections)
/// and the first `help:` message, if any.
fn snippet_lines(rendered: &str) -> (Vec<String>, Option<String>) {
    let mut out = Vec::new();
    let mut help = None;
    let mut in_note = false;
    for l in rendered.lines().skip(1) {
        let t = l.trim_start();
        if let Some(h) = t
            .strip_prefix("help: ")
            .or_else(|| t.strip_prefix("= help: "))
        {
            help.get_or_insert_with(|| h.trim().to_string());
            in_note = true;
            continue;
        }
        if t.starts_with("note:")
            || t.starts_with("= note")
            || t.starts_with("For more information")
        {
            in_note = true;
            continue;
        }
        // A note's own `-->` path stays inside the note.
        if t.starts_with("-->") || t.starts_with("::: ") {
            continue;
        }
        if in_note || t.is_empty() || t == "|" || t == "..." {
            continue;
        }
        out.push(l.trim_end().to_string());
    }
    (out, help)
}

/// At most `cap` lines, keeping the primary `^^^` marker (and the lines
/// leading up to it) in view.
fn focus_window(lines: &[String], cap: usize) -> &[String] {
    if lines.len() <= cap {
        return lines;
    }
    let caret = lines.iter().position(|l| l.contains('^')).unwrap_or(0);
    let end = (caret + 1).max(cap).min(lines.len());
    &lines[end - cap..end]
}

/// Pull the interesting part of libtest's failure report: panic messages
/// and assertion left/right values, without the noise.
fn failure_details(stdout: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut in_failures = false;
    for l in stdout.lines() {
        if l.trim() == "failures:" {
            if in_failures {
                break;
            }
            in_failures = true;
            continue;
        }
        if !in_failures || l.trim().is_empty() || l.starts_with("note: run with") {
            continue;
        }
        if l.starts_with("---- ") {
            continue;
        }
        let l = l.replace("__hidden_tests::", "");
        out.push(if l.starts_with("thread '") {
            // "thread 'x' panicked at main.rs:8:5:" -> "x panicked:"
            let name = l.split('\'').nth(1).unwrap_or("test").to_string();
            format!("{name} panicked:")
        } else {
            format!("  {}", l.trim_end())
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{failure_details, focus_window, snippet_lines};

    const E0382: &str = "error[E0382]: borrow of moved value: `lantern`\n --> main.rs:6:34\n  |\n2 |     let lantern = String::from(\"x\");\n  |         ------- move occurs because `lantern` has type `String`\n3 |     let len = measure(lantern);\n  |                       ------- value moved here\n...\n6 |     println!(\"{}\", lantern, len);\n  |                     ^^^^^^^ value borrowed here after move\n  |\nnote: consider changing this parameter type\n --> main.rs:9:15\n  |\n9 | fn measure(s: String) -> usize {\n  |    -------    ^^^^^^ this parameter takes ownership\nhelp: consider borrowing here\n  |\n3 |     let len = measure(&lantern);\n  |                       +\n";

    #[test]
    fn snippet_drops_noise_and_finds_help() {
        let (lines, help) = snippet_lines(E0382);
        assert_eq!(help.as_deref(), Some("consider borrowing here"));
        assert_eq!(lines.len(), 6, "{lines:#?}");
        assert!(lines[0].starts_with("2 |"));
        assert!(lines[5].contains("^^^^^^^ value borrowed"));
        assert!(
            !lines
                .iter()
                .any(|l| l.contains("-->") || l.contains("fn measure"))
        );
    }

    #[test]
    fn focus_window_keeps_the_caret() {
        let (lines, _) = snippet_lines(E0382);
        let w = focus_window(&lines, 4);
        assert_eq!(w.len(), 4);
        assert!(w.last().unwrap().contains('^'));
        assert_eq!(focus_window(&lines, 10).len(), 6);
    }

    #[test]
    fn extracts_assertion_details() {
        let out = "running 1 test\ntest __hidden_tests::a ... FAILED\n\nfailures:\n\n---- __hidden_tests::a stdout ----\n\nthread '__hidden_tests::a' panicked at main.rs:9:5:\nassertion `left == right` failed\n  left: 0\n right: 14\nnote: run with `RUST_BACKTRACE=1`\n\n\nfailures:\n    __hidden_tests::a\n";
        let d = failure_details(out);
        assert_eq!(d[0], "a panicked:");
        assert!(d.iter().any(|l| l.contains("right: 14")));
        assert!(!d.iter().any(|l| l.contains("__hidden_tests")));
    }
}
