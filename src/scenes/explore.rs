use super::codex::CodexView;
use super::cuaderno::Notebook;
use super::floormap::{FloorMap, MapAction};
use super::leccion::{LessonEvent, LessonScreen};
use super::pause::{PauseAction, PauseMenu};
use super::quiz::{QuizOutcome, QuizView};
use super::study::StudyCard;
use super::terminal::{TerminalEvent, TerminalScreen};
use super::{GameState, Scene, TitleScene, Transition};
use crate::abilities::{self, Ability};
use crate::art::particles::Particles;
use crate::art::tiles::Theme;
use crate::art::{
    BossPose, DocPose, FerrisPose, LupitaPose, Mood, TildePose, draw_boss, draw_doc, draw_ferris,
    draw_lupita, draw_tilde, palette::*, tiles,
};
use crate::art::{BugPose, draw_bug};
use crate::audio::{self, Sfx};
use crate::boss::{self, Boss};
use crate::codex;
use crate::companion::{Follower, Speech};
use crate::fx;
use crate::rank::Rank;
use crate::ui;
use crate::view::{self, Face};
use crate::world::graph;
use crate::world::{FIRST_ROOM, Gates, Room, TILE, Tile};
use macroquad::prelude::*;

const SPEED: f32 = 250.0;
const RADIUS: f32 = 20.0;
const INTERACT_DIST: f32 = TILE * 1.25;

pub struct ExploreScene {
    room: Room,
    pos: Vec2,
    vel: Vec2,
    ferris: FerrisPose,
    time: f32,
    open: Option<TerminalScreen>,
    /// The open Spanish lesson (or Spanish boss round, or Spanish bug
    /// quiz: then with the bug's index).
    leccion: Option<LessonScreen>,
    leccion_bug: Option<usize>,
    /// Tilde's flashcards (Tab on the Spanish track).
    tarjetas: Option<Notebook>,
    /// On the Spanish track the player is Lupita (Ferris's position and
    /// physics, her look) and the companion is Tilde (Doc's follower).
    lupita_pose: LupitaPose,
    tilde_pose: TildePose,
    banner: Option<Banner>,
    /// The level last announced (`None` until the first frame).
    rank_seen: Option<u32>,
    /// Seconds since Ferris first moved (fades the controls hint), if ever.
    moved: Option<f32>,
    /// Doc, the companion: where it hovers, how it looks, what it's saying.
    doc: Follower,
    doc_pose: DocPose,
    speech: Option<Speech>,
    /// Doc's encyclopedia, open over the dungeon or the open terminal.
    codex: Option<CodexView>,
    /// The "Read first" card (Book links), if open.
    study: Option<StudyCard>,
    /// Checked this room for new Book sections yet?
    study_checked: bool,
    /// The pause menu (ESC), over the dungeon.
    pause: Option<PauseMenu>,
    /// The floor map (M).
    map: Option<FloorMap>,
    /// Doc has introduced itself this visit.
    intro_said: bool,
    /// Seconds Ferris has stood still (Doc offers a tip after a while).
    still: f32,
    /// Next tip: index into the unlocked pages.
    tip: usize,
    /// Screen fade: 1 = black. Fades in on entry; `leaving` fades out.
    fade: f32,
    /// Walking out through the door: seconds since, toward the next room.
    leaving: Option<f32>,
    /// Which way out `leaving` is heading.
    exit: Leave,
    /// The room's boss (if any): pose, and the fight's flow.
    boss_pose: BossPose,
    /// Seconds until the next boss stage loads (after one is beaten).
    next_stage: Option<f32>,
    /// The final stage fell: celebrate when the terminal closes.
    boss_beaten: bool,
    /// A rematch with the beaten boss is on, at this stage. It's just for
    /// fun: no XP, and the save's progress is untouched.
    rematch: Option<usize>,
    /// The boss pose has been set for the room (a boss beaten earlier
    /// starts fallen, rather than replaying its defeat on every visit).
    boss_settled: bool,
    /// The rematch was just won (the banner says so).
    rematch_won: bool,
    /// Ferris's clone (Clone ability), where it stands.
    clone: Option<Vec2>,
    clone_pose: FerrisPose,
    /// Ferris holds the pedestal's relic (Borrow ability).
    carrying: bool,
    /// Bars and seals, eased 0 (shut) .. 1 (open), for drawing.
    bars_t: f32,
    seal_t: f32,
    /// The puzzle just solved in the open terminal (ability announcements).
    just_solved: Option<String>,
    /// Codex pages mastered when the terminal opened (to spot new ones).
    mastered_before: std::collections::HashSet<String>,
    /// Doc's how-to hints for plates and seals, said once per room.
    hinted_plate: bool,
    hinted_seal: bool,
    /// The room's bugs, the quiz being asked (with the bug's index), and
    /// squash sparks (screen space).
    bugs: Vec<Bug>,
    quiz: Option<(QuizView, usize)>,
    particles: Particles,
    /// World-space dust and embers (drawn with the camera offset).
    world_fx: Particles,
    /// Seconds until Ferris's next footstep puff.
    step_t: f32,
    /// Was the exit open last frame? (None until the first frame.)
    door_was: Option<bool>,
    /// Seconds since an overlay (terminal, quiz, Codex, pause) opened.
    overlay_t: f32,
    hinted_bug: bool,
}

const FADE_TIME: f32 = 0.35;
/// Seconds for an overlay to settle in.
const OVERLAY_IN: f32 = 0.2;
/// Bosses loom: drawn bigger than their one-tile footprint.
const BOSS_SCALE: f32 = 1.3;
/// XP in a treasure chest.
const CHEST_XP: u32 = 25;
/// XP for squashing a bug (answering its quiz right).
const BUG_XP: u32 = 10;
const BUG_RADIUS: f32 = 12.0;

/// A roaming bug. Catch it (touch it) and it asks a quiz.
/// A way out of a room.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Leave {
    /// The exit door, to `next`.
    Next,
    /// The way back `<`, to the room this one is reached from.
    Back,
    /// A side passage, by index into `Room::exits`.
    Side(usize),
}

struct Bug {
    pos: Vec2,
    vel: Vec2,
    /// Wandering direction (zero = resting) and seconds until it changes.
    dir: Vec2,
    turn: f32,
    /// Seconds left running away from Ferris, and until it can be caught.
    flee: f32,
    cooldown: f32,
    pose: BugPose,
    /// Seconds since it was squashed (plays the squash, then it's gone).
    squashed: Option<f32>,
}

/// Big centred announcement (room entry, floor cleared). Fades out.
struct Banner {
    title: String,
    subtitle: String,
    t: f32,
}

impl ExploreScene {
    /// The room the player is in (`gs.room`), or the first one.
    pub fn resume(gs: &GameState) -> Self {
        let first = if gs.spanish() {
            crate::spanish::FIRST_ROOM
        } else {
            FIRST_ROOM
        };
        let id = if gs.room_id().is_empty() {
            first
        } else {
            gs.room_id()
        };
        let room = Room::load_id(id)
            .or_else(|_| Room::load_id(first))
            .expect("the first room should load");
        Self::new(room)
    }

    pub fn new(room: Room) -> Self {
        let pos = vec2(
            (room.spawn.0 as f32 + 0.5) * TILE,
            (room.spawn.1 as f32 + 0.5) * TILE,
        );
        let banner = Some(Banner {
            title: room.name.clone(),
            subtitle: if room.tiles_of(Tile::Door).next().is_none() {
                "A side room: optional, and worth it".into()
            } else if room.boss.is_some() {
                "Defeat the boss to unbar the door".into()
            } else if room.id.starts_with("es") {
                "Finish every lesson to unbar the door".into()
            } else {
                "Solve every terminal to unbar the door".into()
            },
            t: 3.0,
        });
        let room_ref_bugs = room.bugs.clone();
        Self {
            room,
            pos,
            vel: Vec2::ZERO,
            ferris: FerrisPose::default(),
            time: 0.0,
            open: None,
            leccion: None,
            leccion_bug: None,
            tarjetas: None,
            lupita_pose: LupitaPose::default(),
            tilde_pose: TildePose::default(),
            banner,
            rank_seen: None,
            moved: None,
            doc: Follower::new(pos),
            doc_pose: DocPose::default(),
            speech: None,
            codex: None,
            study: None,
            study_checked: false,
            pause: None,
            map: None,
            intro_said: false,
            still: 0.0,
            tip: 0,
            fade: 1.0,
            leaving: None,
            exit: Leave::Next,
            boss_pose: BossPose::default(),
            next_stage: None,
            boss_beaten: false,
            rematch: None,
            boss_settled: false,
            rematch_won: false,
            clone: None,
            clone_pose: FerrisPose::default(),
            carrying: false,
            bars_t: 0.0,
            seal_t: 0.0,
            just_solved: None,
            mastered_before: Default::default(),
            hinted_plate: false,
            hinted_seal: false,
            bugs: room_bugs(&room_ref_bugs),
            quiz: None,
            particles: Particles::default(),
            world_fx: Particles::default(),
            step_t: 0.0,
            door_was: None,
            overlay_t: 1.0,
            hinted_bug: false,
        }
    }

    /// `room`, standing at grid `at` instead of its spawn (walking back, or
    /// into a side room).
    pub fn arrive(room: Room, at: (i32, i32)) -> Self {
        let mut s = Self::new(room);
        s.pos = vec2(at.0 as f32 + 0.5, at.1 as f32 + 0.5) * TILE;
        s.doc = Follower::new(s.pos);
        s
    }

    /// The room `leave` leads to, and where to stand in it.
    fn destination(&self, leave: Leave) -> Option<(Room, Option<(i32, i32)>)> {
        match leave {
            Leave::Next => {
                let room = Room::load_id(self.room.next.as_deref()?).ok()?;
                Some((room, None))
            }
            Leave::Side(i) => {
                let room = Room::load_id(&self.room.exits.get(i)?.to).ok()?;
                let at = graph::arrival_side(&room);
                Some((room, Some(at)))
            }
            Leave::Back => {
                let rooms = graph::all_rooms();
                let (p, via) = graph::parent(&rooms, &self.room.id)?;
                let at = graph::arrival_back(p, via);
                Some((p.clone(), Some(at)))
            }
        }
    }

    fn bug_key(&self, i: usize) -> String {
        format!("{}:bug{i}", self.room.id)
    }

    /// Still roaming (not squashed, now or in an earlier visit).
    fn bug_roams(&self, i: usize, gs: &GameState) -> bool {
        self.bugs[i].squashed.is_none() && !gs.bugs_squashed.contains(&self.bug_key(i))
    }

    fn update_bugs(&mut self, dt: f32, gs: &mut GameState) {
        let roams: Vec<bool> = (0..self.bugs.len())
            .map(|i| self.bug_roams(i, gs))
            .collect();
        let ferris = self.pos;
        let room = &self.room;
        // Bugs stay out of doorways and ability alcoves.
        let shut = Gates::default();
        for (b, roams) in self.bugs.iter_mut().zip(&roams) {
            if let Some(t) = &mut b.squashed {
                *t += dt;
                b.pose.squash = (*t * 6.0).min(1.0);
                b.pose.update(dt, Vec2::ZERO);
                continue;
            }
            if !roams {
                continue;
            }
            b.flee -= dt;
            b.cooldown -= dt;
            b.turn -= dt;
            let target = if b.flee > 0.0 {
                (b.pos - ferris).normalize_or_zero() * 170.0
            } else {
                if b.turn <= 0.0 {
                    b.turn = rand::gen_range(0.7, 2.2);
                    b.dir = if rand::gen_range(0.0, 1.0) < 0.25 {
                        Vec2::ZERO
                    } else {
                        Vec2::from_angle(rand::gen_range(0.0, std::f32::consts::TAU))
                    };
                }
                b.dir * 65.0
            };
            b.vel += (target - b.vel) * (dt * 8.0).min(1.0);
            let nx = b.pos.x + b.vel.x * dt;
            if room.collides(nx, b.pos.y, BUG_RADIUS, shut) {
                b.vel.x = 0.0;
                b.turn = 0.0;
            } else {
                b.pos.x = nx;
            }
            let ny = b.pos.y + b.vel.y * dt;
            if room.collides(b.pos.x, ny, BUG_RADIUS, shut) {
                b.vel.y = 0.0;
                b.turn = 0.0;
            } else {
                b.pos.y = ny;
            }
            b.pose.update(dt, b.vel);
        }
        // Caught one?
        let caught = (0..self.bugs.len()).find(|&i| {
            let b = &self.bugs[i];
            roams[i]
                && b.cooldown <= 0.0
                && b.flee <= 0.0
                && b.pos.distance(self.pos) < RADIUS + 16.0
        });
        if let Some(i) = caught {
            self.open_quiz(i, gs, None);
        }
    }

    /// Bug `i` asks a quiz (`id`, or one that fits what Ferris has learned).
    pub fn open_quiz(&mut self, i: usize, gs: &GameState, id: Option<&str>) {
        let floor = room_floor(&self.room, gs);
        if gs.spanish() {
            let seed = rand::gen_range(0, 10_000);
            let q = match id {
                Some(id) => gs.es_quizzes.iter().find(|q| q.id == id),
                None => crate::spanish::pick_quiz(
                    &gs.es_quizzes,
                    floor,
                    &gs.solved,
                    &gs.quizzes_done,
                    seed,
                ),
            };
            let Some(q) = q else {
                self.bugs[i].cooldown = 5.0;
                return;
            };
            self.speech = None;
            self.vel = Vec2::ZERO;
            self.leccion = Some(LessonScreen::open_bug(q, gs));
            self.leccion_bug = Some(i);
            self.overlay_t = 0.0;
            return;
        }
        let upto = taught_upto(gs);
        let seed = rand::gen_range(0, 10_000);
        let q = match id {
            Some(id) => gs.quizzes.iter().find(|q| q.id == id),
            None => crate::quiz::pick(&gs.quizzes, floor, &upto, &gs.quizzes_done, seed),
        };
        let Some(q) = q else {
            self.bugs[i].cooldown = 5.0;
            return;
        };
        self.speech = None;
        self.vel = Vec2::ZERO;
        self.quiz = Some((QuizView::new(q.clone()), i));
        self.overlay_t = 0.0;
    }

    fn finish_quiz(&mut self, outcome: QuizOutcome, i: usize, quiz_id: String, gs: &mut GameState) {
        match outcome {
            QuizOutcome::Correct => {
                gs.quizzes_done.insert(quiz_id);
                gs.bugs_squashed.insert(self.bug_key(i));
                gs.add_xp(BUG_XP);
                self.bugs[i].squashed = Some(0.0);
                self.bugs[i].vel = Vec2::ZERO;
                let at = self.bugs[i].pos + self.camera_offset();
                self.particles.burst(
                    at,
                    26,
                    220.0,
                    &[BUG_SHELL_LIGHT, ERROR_RED, WARN_GOLD, BONE],
                );
                self.ferris.trigger_joy();
                fx::shake(0.3);
                self.say(if self.spanish() {
                    format!("¡Aplastado! Squashed! **+{BUG_XP} XP**.")
                } else {
                    format!("Squashed! **+{BUG_XP} XP**.")
                });
            }
            QuizOutcome::Wrong => {
                self.bugs[i].flee = 2.5;
                fx::shake(0.2);
                self.bugs[i].cooldown = 6.0;
                self.say(if self.spanish() {
                    "¡Se escapó! It got away. Bichos don't go far: catch it again when you're ready."
                } else {
                    "It got away! Bugs don't go far. Catch it again when you're ready."
                });
            }
            QuizOutcome::Fled => {
                self.bugs[i].flee = 2.0;
                self.bugs[i].cooldown = 4.0;
            }
        }
    }

    /// Dev hook: bug 0 asks quiz `id` (or a fitting one), maybe answered.
    pub fn debug_quiz(&mut self, gs: &GameState, id: Option<&str>, answer: Option<bool>) {
        if self.bugs.is_empty() {
            self.bugs.push(new_bug(self.pos + vec2(60.0, 0.0)));
        }
        self.banner = None;
        self.intro_said = true;
        self.open_quiz(0, gs, id);
        if let (Some(right), Some((q, _))) = (answer, &mut self.quiz) {
            q.debug_answer(right);
        }
    }

    /// Is world point `p` on tile (gx, gy)?
    fn on_tile(p: Vec2, (gx, gy): (i32, i32)) -> bool {
        (p.x / TILE).floor() as i32 == gx && (p.y / TILE).floor() as i32 == gy
    }

    fn plate_pressed(&self, t: (i32, i32)) -> bool {
        Self::on_tile(self.pos, t) || self.clone.is_some_and(|c| Self::on_tile(c, t))
    }

    /// Does Ferris's body overlap any tile of this kind? (A gate never
    /// closes on him.)
    fn overlaps(&self, kind: Tile) -> bool {
        let r = RADIUS;
        let (x0, x1) = (
            ((self.pos.x - r) / TILE).floor() as i32,
            ((self.pos.x + r) / TILE).floor() as i32,
        );
        let (y0, y1) = (
            ((self.pos.y - r) / TILE).floor() as i32,
            ((self.pos.y + r) / TILE).floor() as i32,
        );
        (y0..=y1).any(|gy| (x0..=x1).any(|gx| self.room.tile(gx, gy) == kind))
    }

    fn gates(&self, gs: &GameState) -> Gates {
        let plates = &self.room.plates;
        Gates {
            door: self.door_open(gs),
            bars: (!plates.is_empty() && plates.iter().all(|t| self.plate_pressed(*t)))
                || self.overlaps(Tile::Bars),
            seal: self.carrying || self.overlaps(Tile::Seal),
        }
    }

    fn near_tile(&self, (gx, gy): (i32, i32)) -> bool {
        vec2((gx as f32 + 0.5) * TILE, (gy as f32 + 0.5) * TILE).distance(self.pos) < INTERACT_DIST
    }

    fn chest_key(&self, (gx, gy): (i32, i32)) -> String {
        format!("{}:{gx}:{gy}", self.room.id)
    }

    /// An unopened chest within reach.
    fn near_chest(&self, gs: &GameState) -> Option<(i32, i32)> {
        self.room
            .chests
            .iter()
            .copied()
            .find(|c| self.near_tile(*c) && !gs.chests.contains(&self.chest_key(*c)))
    }

    fn near_pedestal(&self) -> Option<(i32, i32)> {
        self.room.pedestal.filter(|p| self.near_tile(*p))
    }

    /// C: place the clone where Ferris stands, move it, or (next to it)
    /// dismiss it.
    fn use_clone(&mut self, gs: &GameState) {
        if !abilities::has(&gs.solved, Ability::Clone) {
            audio::play(Sfx::Snap);
            return;
        }
        self.ferris.trigger_snap();
        if self
            .clone
            .is_some_and(|c| c.distance(self.pos) < RADIUS * 1.5)
        {
            self.clone = None;
            audio::play(Sfx::TerminalClose);
            return;
        }
        self.clone = Some(self.pos);
        self.clone_pose = FerrisPose {
            ghost: 1.0,
            facing: self.ferris.facing,
            ..Default::default()
        };
        audio::play(Sfx::Hint);
    }

    /// E at the pedestal: borrow the relic, or give it back.
    fn use_pedestal(&mut self, gs: &GameState) {
        if !abilities::has(&gs.solved, Ability::Borrow) {
            self.say("A relic, locked to its pedestal. We'll need to learn **borrowing** first.");
            audio::play(Sfx::Snap);
            return;
        }
        self.carrying = !self.carrying;
        if self.carrying {
            audio::play(Sfx::Hint);
            self.say("Borrowed! Seals open for us while we hold it. It goes back when we leave.");
        } else {
            audio::play(Sfx::TerminalClose);
        }
    }

    fn open_chest(&mut self, c: (i32, i32), gs: &mut GameState) {
        gs.chests.insert(self.chest_key(c));
        gs.xp += CHEST_XP;
        gs.save.dirty = true;
        self.ferris.trigger_joy();
        audio::play(Sfx::Success);
        fx::shake(0.2);
        let at = vec2(c.0 as f32 + 0.5, c.1 as f32 + 0.4) * TILE + self.camera_offset();
        self.particles
            .burst(at, 32, 300.0, &[WARN_GOLD, FERRIS_LIGHT, BONE, WARN_GOLD]);
        self.say(format!("Treasure! **+{CHEST_XP} XP**. Worth the detour."));
    }

    /// Dev hook: both abilities in use, Ferris by the first chest.
    pub fn debug_abilities(&mut self) {
        if let Some(p) = self.room.plates.first() {
            self.clone = Some(vec2((p.0 as f32 + 0.5) * TILE, (p.1 as f32 + 0.5) * TILE));
            self.clone_pose.ghost = 1.0;
        }
        self.carrying = self.room.pedestal.is_some();
        if let Some(&(cx, cy)) = self.room.chests.first() {
            let (gx, gy) = [(0, 1), (1, 0), (-1, 0), (0, -1)]
                .iter()
                .map(|(dx, dy)| (cx + dx, cy + dy))
                .find(|(x, y)| !self.room.tile(*x, *y).solid(Gates::OPEN))
                .unwrap_or((cx, cy + 1));
            self.pos = vec2((gx as f32 + 0.5) * TILE, (gy as f32 + 0.5) * TILE);
            self.doc.pos = self.pos + vec2(-50.0, 10.0);
        }
        self.banner = None;
        self.intro_said = true;
    }

    fn boss<'a>(&self, gs: &'a GameState) -> Option<&'a Boss> {
        self.room
            .boss
            .as_ref()
            .and_then(|b| boss::find(gs, &b.boss_id))
    }

    /// The boss track while an undefeated boss is in the room; each track
    /// (Rust, Spanish) has its own pair.
    pub fn song(&self, gs: &GameState) -> audio::Song {
        let boss = self.room.boss.is_some() && (!self.boss_defeated(gs) || self.rematch.is_some());
        match (self.spanish(), boss) {
            (false, false) => audio::Song::Explore,
            (false, true) => audio::Song::Boss,
            (true, false) => audio::Song::Fiesta,
            (true, true) => audio::Song::Pinata,
        }
    }

    fn boss_defeated(&self, gs: &GameState) -> bool {
        self.boss(gs).is_none_or(|b| b.defeated(gs))
    }

    /// Where the boss stands (world space, at its feet). Once beaten it
    /// steps aside, off its tile.
    fn boss_feet(&self) -> Option<Vec2> {
        let b = self.room.boss.as_ref()?;
        Some(vec2(
            (b.gx as f32 + 0.5 - 1.6 * self.boss_pose.defeat) * TILE,
            (b.gy as f32 + 1.0) * TILE - 6.0,
        ))
    }

    /// Close enough to the boss to challenge it (or, beaten, to a rematch)?
    fn near_boss(&self) -> bool {
        let Some(b) = &self.room.boss else {
            return false;
        };
        let c = vec2((b.gx as f32 + 0.5) * TILE, (b.gy as f32 + 0.5) * TILE);
        c.distance(self.pos) < INTERACT_DIST * 1.35
    }

    /// Open the boss fight at its current stage; a beaten boss starts a
    /// rematch from the first stage.
    pub fn open_boss(&mut self, gs: &mut GameState) {
        let Some(b) = self.boss(gs).cloned() else {
            return;
        };
        if b.defeated(gs) && self.rematch.is_none() {
            self.rematch = Some(0);
        }
        let stage = self.rematch.unwrap_or_else(|| b.current(gs));
        if gs.lessons.contains_key(&b.stages[stage].puzzle) {
            self.speech = None;
            let l = if self.rematch.is_some() {
                LessonScreen::open_rematch(&b, stage, gs)
            } else {
                LessonScreen::open_boss(&b, stage, gs)
            };
            if let Some(l) = l {
                self.leccion = Some(l);
                self.leccion_bug = None;
                self.overlay_t = 0.0;
            }
            return;
        }
        codex::unlock_for_puzzle(gs, &b.stages[stage].puzzle);
        if self.open.is_none() {
            self.mastered_before = codex::mastered(gs);
        }
        self.speech = None;
        self.open = Some(if self.rematch.is_some() {
            TerminalScreen::open_rematch(&b, stage, gs)
        } else {
            TerminalScreen::open_boss(&b, stage, gs)
        });
        self.overlay_t = 0.0;
    }

    /// Doc says `text` (replacing whatever it was saying).
    fn say(&mut self, text: impl Into<String>) {
        self.speech = Some(Speech::new(text));
    }

    /// Doc's line for Codex pages mastered since the terminal opened.
    fn newly_mastered(&self, gs: &GameState) -> Option<String> {
        let names: Vec<String> = gs
            .codex
            .iter()
            .filter(|e| {
                codex::mastered_by(gs, &e.id).is_some() && !self.mastered_before.contains(&e.id)
            })
            .map(|e| format!("**{}**", e.title))
            .collect();
        if names.is_empty() {
            return None;
        }
        let s = if names.len() == 1 { "" } else { "s" };
        Some(format!(
            "No hints needed! Page{s} mastered: {}. They shine gold in the Codex now.",
            codex::join_and(&names)
        ))
    }

    /// Dust puffs at Ferris's feet while walking, alternating sides.
    fn footsteps(&mut self, dt: f32, gs: &GameState) {
        if self.vel.length() < SPEED * 0.3 {
            self.step_t = 0.0;
            return;
        }
        self.step_t -= dt;
        if self.step_t <= 0.0 {
            self.step_t = 0.27;
            let side = if (self.time * 3.7) as i32 % 2 == 0 {
                -9.0
            } else {
                9.0
            };
            let dust = tiles::theme_for(self.spanish(), room_floor(&self.room, gs)).grout;
            self.world_fx.puff(self.pos + vec2(side, 24.0), 3, dust);
        }
    }

    /// Embers drifting up from the room's torches (or the vault's lanterns).
    fn embers(&mut self, dt: f32, gs: &GameState) {
        let light = tiles::theme_for(self.spanish(), room_floor(&self.room, gs)).light;
        for (gx, gy) in self.room.tiles_of(Tile::Torch) {
            if macroquad::rand::gen_range(0.0, 1.0) < dt * 1.4 {
                let c = vec2(gx as f32 + 0.5, gy as f32 + 0.45) * TILE;
                self.world_fx.ember(c, light);
            }
        }
    }

    /// The "Read first" card for this room's Book sections. `auto` (on
    /// entry) only opens when some section is new; R always opens it.
    pub fn open_study(&mut self, gs: &mut GameState, auto: bool) {
        let mut ids: Vec<String> = self
            .room
            .terminals
            .iter()
            .map(|t| t.puzzle_id.clone())
            .collect();
        if let Some(b) = self.boss(gs) {
            ids.extend(b.stages.iter().map(|s| s.puzzle.clone()));
        }
        let sections: Vec<(String, bool)> = codex::sections_of(gs, ids.iter().map(String::as_str))
            .into_iter()
            .map(|s| {
                let new = !gs.book_seen.contains(&s);
                (s, new)
            })
            .collect();
        if auto && !sections.iter().any(|s| s.1) {
            return;
        }
        for (s, new) in &sections {
            if *new {
                gs.book_seen.insert(s.clone());
                gs.save.dirty = true;
            }
        }
        self.study = Some(StudyCard::new(&self.room.name, &sections, auto));
        self.overlay_t = 0.0;
    }

    /// Open the pause menu.
    pub fn room(&self) -> &Room {
        &self.room
    }

    pub fn open_map(&mut self, gs: &GameState) {
        self.vel = Vec2::ZERO;
        self.map = Some(FloorMap::new(&self.room, gs));
    }

    /// Dev hook: the open map shows floor `floor` (1-based), card `card` picked.
    pub fn debug_map(&mut self, floor: Option<usize>, card: Option<usize>) {
        if let Some(m) = &mut self.map {
            m.debug_show(floor, card);
        }
    }

    pub fn open_pause(&mut self) {
        self.vel = Vec2::ZERO;
        self.pause = Some(PauseMenu::new());
        self.overlay_t = 0.0;
    }

    /// Open Doc's encyclopedia, on page `focus` if given.
    pub fn open_codex(&mut self, gs: &mut GameState, focus: Option<&str>) {
        self.speech = None;
        if self.spanish() {
            self.tarjetas = Some(Notebook::open(gs));
            self.overlay_t = 0.0;
            return;
        }
        self.codex = Some(CodexView::open(gs, focus));
        self.overlay_t = 0.0;
    }

    /// Doc's behaviour each frame: follow, talk, react.
    fn update_doc(&mut self, dt: f32, gs: &GameState) {
        self.doc.update(dt, self.pos, self.ferris.facing);
        if let Some(s) = &mut self.speech {
            s.update(dt);
            if s.done() {
                self.speech = None;
            }
        }
        let unread = !codex::unread(gs).is_empty();
        // A boss room: Doc warns Ferris (instead of the intro).
        let warning = self
            .boss(gs)
            .filter(|b| !b.defeated(gs) && !b.doc_warning.is_empty())
            .map(|b| b.doc_warning.clone());
        if !self.intro_said && self.time > 1.6 && self.open.is_none() && warning.is_some() {
            self.intro_said = true;
            self.say(warning.unwrap_or_default());
        }
        if !self.intro_said && self.time > 3.2 && self.open.is_none() {
            self.intro_said = true;
            if self.spanish() {
                if gs.xp_es == 0 {
                    self.say("¡Hola, Lupita! I'm **Tilde**, the little wave on the ñ. The Piñata Parlanchina gobbled up every word in this hacienda! Each **chalkboard** wins some back: walk up and press `E`. `Tab` opens my flashcards.");
                }
            } else if gs.codex_read.is_empty() {
                self.say("Hi Ferris! I'm **Doc**, your pocket encyclopedia. Press `Tab` to open me any time.");
            }
        }
        // Standing around: offer a tip from a page the player has.
        self.still = if self.vel.length() < 5.0 {
            self.still + dt
        } else {
            0.0
        };
        if self.still > 14.0 && self.speech.is_none() && self.open.is_none() && self.spanish() {
            self.still = 0.0;
            // Tilde quizzes you on a word you've met (the weakest first).
            let seed = self.tip as u64;
            self.tip += 1;
            if let Some(es) = crate::spanish::deck(&gs.vocab, 3, seed).get(self.tip % 3) {
                let en = gs
                    .lessons
                    .values()
                    .flat_map(|l| l.words.iter())
                    .find(|w| &w.es == es)
                    .map(|w| w.en.clone());
                if let Some(en) = en {
                    self.say(format!(
                        "¿Te acuerdas? Remember **{es}**? It means \"{en}\". Say it out loud!"
                    ));
                }
            }
        }
        if self.still > 14.0 && self.speech.is_none() && self.open.is_none() {
            self.still = 0.0;
            let pages: Vec<_> = gs
                .codex
                .iter()
                .filter(|e| gs.codex_unlocked.contains(&e.id) && !e.doc_says.is_empty())
                .collect();
            if !pages.is_empty() {
                let e = pages[self.tip % pages.len()];
                self.tip += 1;
                self.say(format!("About **{}**: {}", e.title, e.doc_says));
            }
        }
        let talking = self.speech.as_ref().is_some_and(Speech::typing);
        let lp = &mut self.lupita_pose;
        lp.time += dt;
        lp.vx = self.vel.x;
        lp.speed = self.vel.length();
        if self.vel.x.abs() > 5.0 {
            lp.look = self.vel.x.signum();
        }
        lp.mood = if self.ferris.joy > 0.3 {
            Mood::Happy
        } else {
            Mood::Neutral
        };
        let tp = &mut self.tilde_pose;
        tp.time += dt;
        tp.talking = talking;
        tp.vx = self.doc.vel.x;
        tp.look = self.doc.facing(self.pos);
        tp.mood = if self.ferris.joy > 0.3 {
            Mood::Happy
        } else if self.still > 10.0 {
            Mood::Alert
        } else {
            Mood::Neutral
        };
        let p = &mut self.doc_pose;
        p.time += dt;
        p.talking = self.speech.as_ref().is_some_and(Speech::typing);
        p.vx = self.doc.vel.x;
        let look = self.doc.facing(self.pos);
        p.look += (look - p.look) * (dt * 6.0).min(1.0);
        p.badge = unread;
        p.mood = if self.ferris.joy > 0.3 {
            Mood::Happy
        } else if unread && !p.talking {
            Mood::Alert
        } else {
            Mood::Neutral
        };
    }

    /// Doc's remark after a terminal closes: new pages to read?
    fn announce_pages(&mut self, gs: &GameState) {
        let titles: Vec<String> = codex::unread(gs)
            .iter()
            .map(|e| format!("**{}**", e.title))
            .collect();
        match titles.len() {
            0 => {}
            1 => self.say(format!(
                "I saved a new page: {}. `Tab` to read it!",
                titles[0]
            )),
            n if n <= 3 => self.say(format!(
                "New pages: {}. `Tab` to read them!",
                codex::join_and(&titles)
            )),
            n => self.say(format!(
                "I've got {n} new pages for you. `Tab` to read them!"
            )),
        }
    }

    fn door_open(&self, gs: &GameState) -> bool {
        self.room
            .terminals
            .iter()
            .all(|t| gs.solved.contains(&t.puzzle_id))
            && self.boss_defeated(gs)
    }

    fn nearest_terminal(&self) -> Option<usize> {
        self.room
            .terminals
            .iter()
            .enumerate()
            .map(|(i, t)| {
                (
                    i,
                    vec2((t.gx as f32 + 0.5) * TILE, (t.gy as f32 + 0.5) * TILE).distance(self.pos),
                )
            })
            .filter(|(_, d)| *d < INTERACT_DIST)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<Transition> {
        self.time += dt;
        if let Some(b) = &mut self.banner {
            b.t -= dt;
            if b.t <= 0.0 {
                self.banner = None;
            }
        }
        if let Some(m) = &mut self.moved {
            *m += dt;
        }
        self.announce_rank(gs);
        // Fading out toward the next room: nothing else happens meanwhile.
        if let Some(t) = &mut self.leaving {
            *t += dt;
            self.fade = (*t / FADE_TIME).min(1.0);
            self.ferris.update(dt, self.vel, SPEED);
            self.pos += self.vel * dt;
            if *t >= FADE_TIME
                && let Some((room, at)) = self.destination(self.exit)
            {
                gs.set_room(room.id.clone());
                let mut scene = match at {
                    Some(at) => ExploreScene::arrive(room, at),
                    None => ExploreScene::new(room),
                };
                scene.intro_said = true; // Doc already said hello
                scene.moved = self.moved;
                // A new floor: announce it.
                let floor = room_floor(&scene.room, gs);
                if self.exit == Leave::Next
                    && floor != room_floor(&self.room, gs)
                    && let Some((name, line)) = if gs.spanish() {
                        crate::world::floor_intro_es(floor)
                    } else {
                        crate::world::floor_intro(floor)
                    }
                {
                    scene.banner = Some(Banner {
                        title: format!("Floor {floor}"),
                        subtitle: name.into(),
                        t: 4.0,
                    });
                    scene.say(line);
                }
                return Some(Transition::To(Scene::Explore(Box::new(scene))));
            }
            return None;
        }
        self.fade = (self.fade - dt / FADE_TIME).max(0.0);
        let g = self.gates(gs);
        let ease = |v: &mut f32, on: bool| {
            *v += ((on as i32 as f32) - *v) * (dt * 8.0).min(1.0);
        };
        // Bars and seals grind open with a rumble and a puff of dust.
        for (t, on, kind) in [
            (self.bars_t, g.bars, Tile::Bars),
            (self.seal_t, g.seal, Tile::Seal),
        ] {
            if on && t < 0.02 {
                fx::shake(0.25);
                for (gx, gy) in self.room.tiles_of(kind) {
                    let c = vec2(gx as f32 + 0.5, gy as f32 + 0.9) * TILE;
                    self.world_fx.puff(c, 6, BONE);
                }
            }
        }
        ease(&mut self.bars_t, g.bars);
        ease(&mut self.seal_t, g.seal);
        self.overlay_t += dt;
        self.world_fx.update(dt);
        self.embers(dt, gs);
        self.clone_pose.update(dt, Vec2::ZERO, SPEED);
        let beaten = self.room.boss.is_some() && self.boss_defeated(gs);
        if !self.boss_settled {
            // Beaten on an earlier visit: already down, no replayed defeat.
            self.boss_settled = true;
            if beaten {
                self.boss_pose.defeat = 1.0;
            }
        }
        // In a rematch it gets back up, until the last stage falls again.
        let down = beaten && self.rematch.is_none() && self.open.is_none();
        self.boss_pose.update(dt, down && self.leccion.is_none());
        self.particles.update(dt);
        if let Some((q, i)) = &mut self.quiz {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            if let Some(outcome) = q.update(dt) {
                let (i, id) = (*i, q.quiz.id.clone());
                self.quiz = None;
                self.finish_quiz(outcome, i, id, gs);
            }
            return None;
        }
        if let Some(c) = &mut self.study {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            if c.update(dt) {
                self.study = None;
            }
            return None;
        }
        // Entering a room with Book sections the player hasn't seen yet:
        // offer them before the puzzles (once the fade-in has settled).
        if !self.study_checked
            && self.time > 0.9
            && self.open.is_none()
            && self.codex.is_none()
            && self.pause.is_none()
            && self.map.is_none()
        {
            self.study_checked = true;
            if gs.settings.read_first && !self.spanish() {
                self.open_study(gs, true);
            }
        }
        if let Some(m) = &mut self.map {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            match m.update(dt) {
                Some(MapAction::Close) => self.map = None,
                Some(MapAction::Travel(id)) => {
                    self.map = None;
                    if let Ok(room) = Room::load_id(&id) {
                        gs.set_room(id);
                        let mut scene = ExploreScene::new(room);
                        scene.intro_said = true;
                        scene.moved = self.moved;
                        return Some(Transition::To(Scene::Explore(Box::new(scene))));
                    }
                }
                None => {}
            }
            return None;
        }
        if let Some(p) = &mut self.pause {
            match p.update(dt, gs) {
                Some(PauseAction::Resume) => self.pause = None,
                Some(PauseAction::Codex) => {
                    self.pause = None;
                    self.open_codex(gs, None);
                }
                Some(PauseAction::Title) => {
                    return Some(Transition::To(Scene::Title(TitleScene::new())));
                }
                Some(PauseAction::Quit) => return Some(Transition::Quit),
                None => {}
            }
            return None;
        }
        self.update_doc(dt, gs);
        if let Some(c) = &mut self.codex {
            if self.open.is_none() {
                self.ferris.update(dt, Vec2::ZERO, SPEED);
            }
            if c.update(dt, gs) {
                self.codex = None;
            }
            return None;
        }
        // A boss stage just fell: after a beat, the next one loads.
        if let Some(t) = &mut self.next_stage {
            *t -= dt;
            if *t <= 0.0 {
                self.next_stage = None;
                if self.open.is_some() || self.leccion.is_some() {
                    self.open_boss(gs);
                    clear_input_queue();
                }
            }
        }
        if let Some(l) = &mut self.leccion {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            match l.update(dt, gs) {
                Some(LessonEvent::Close) => {
                    self.leccion = None;
                    self.on_closed(gs);
                }
                Some(LessonEvent::Solved) => {
                    let (id, boss_round) = (l.id.clone(), l.boss_id().is_some());
                    self.on_solved(id, boss_round, gs);
                }
                Some(LessonEvent::Quiz(outcome)) => {
                    let id = l.id.clone();
                    self.leccion = None;
                    if let Some(i) = self.leccion_bug.take() {
                        self.finish_quiz(outcome, i, id, gs);
                    }
                }
                None => {}
            }
            return None;
        }
        if let Some(t) = &mut self.tarjetas {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            if t.update(dt, gs) {
                self.tarjetas = None;
            }
            return None;
        }
        if let Some(term) = &mut self.open {
            self.ferris.update(dt, Vec2::ZERO, SPEED);
            match term.update(dt, gs) {
                Some(TerminalEvent::Close) => {
                    self.open = None;
                    self.on_closed(gs);
                }
                Some(TerminalEvent::Solved) => {
                    let (id, boss_round) = (term.puzzle_id.clone(), term.boss_id().is_some());
                    self.on_solved(id, boss_round, gs);
                }
                Some(TerminalEvent::OpenCodex) => {
                    let id = term.puzzle_id.clone();
                    let focus = gs.puzzles[&id]
                        .concepts
                        .iter()
                        .find(|c| codex::entry(gs, c).is_some())
                        .cloned();
                    self.open_codex(gs, focus.as_deref());
                }
                None => {}
            }
            return None;
        }
        if is_key_pressed(KeyCode::Tab) {
            self.open_codex(gs, None);
            return None;
        }
        if is_key_pressed(KeyCode::Escape) {
            self.open_pause();
            return None;
        }
        if is_key_pressed(KeyCode::M) {
            self.open_map(gs);
            return None;
        }
        if is_key_pressed(KeyCode::C) {
            self.use_clone(gs);
        }
        if is_key_pressed(KeyCode::R) && !self.spanish() {
            self.open_study(gs, false);
            return None;
        }
        self.hint_mechanisms(gs);

        // Movement with smoothing; axis-separated collision so Ferris slides along walls.
        let mut input = Vec2::ZERO;
        if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
            input.y -= 1.0;
        }
        if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
            input.y += 1.0;
        }
        if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
            input.x -= 1.0;
        }
        if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
            input.x += 1.0;
        }
        if input != Vec2::ZERO && self.moved.is_none() {
            self.moved = Some(0.0);
        }
        let target = input.normalize_or_zero() * SPEED;
        self.vel += (target - self.vel) * (dt * 14.0).min(1.0);
        let gates = self.gates(gs);
        let open = gates.door;
        let next_x = self.pos.x + self.vel.x * dt;
        if !self.room.collides(next_x, self.pos.y, RADIUS, gates) {
            self.pos.x = next_x;
        } else {
            self.vel.x = 0.0;
        }
        let next_y = self.pos.y + self.vel.y * dt;
        if !self.room.collides(self.pos.x, next_y, RADIUS, gates) {
            self.pos.y = next_y;
        } else {
            self.vel.y = 0.0;
        }
        self.ferris.update(dt, self.vel, SPEED);

        self.update_bugs(dt, gs);
        self.footsteps(dt, gs);

        // The exit opening: a rumble the moment it happens (not on entry).
        let open_now = self.door_open(gs);
        if self.door_was == Some(false) && open_now {
            fx::shake(0.3);
            for (gx, gy) in self.room.tiles_of(Tile::Door) {
                let c = vec2(gx as f32 + 0.5, gy as f32 + 0.5) * TILE;
                self.world_fx.puff(c, 10, BONE);
            }
        }
        self.door_was = Some(open_now);

        // Leaving through the door, a side passage or the way back.
        let here = (
            (self.pos.x / TILE).floor() as i32,
            (self.pos.y / TILE).floor() as i32,
        );
        let way = match self.room.tile(here.0, here.1) {
            Tile::Back => Some(Leave::Back),
            Tile::Exit(i) => Some(Leave::Side(i)),
            _ => None,
        };
        let out = self.pos.y > self.room.height as f32 * TILE - TILE * 0.5 && open;
        if let Some(way) = way.filter(|&w| self.destination(w).is_some()) {
            let (dx, dy) = graph::outward(&self.room, here);
            self.exit = way;
            self.leaving = Some(0.0);
            self.vel = vec2(dx as f32, dy as f32) * SPEED * 0.6;
            audio::play(Sfx::TerminalClose);
        } else if out && self.room.next.is_some() {
            self.exit = Leave::Next;
            self.leaving = Some(0.0);
            self.vel = vec2(0.0, SPEED * 0.6);
            audio::play(Sfx::TerminalClose);
        } else if out && self.banner.is_none() {
            self.banner = Some(Banner {
                title: "Floor cleared".into(),
                subtitle: "The next floor arrives in a later milestone".into(),
                t: 4.0,
            });
            self.say("Fresh air! Well... fresh-ish dungeon air.");
            self.ferris.trigger_joy();
            audio::play(Sfx::Success);
        }

        if is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Space) {
            self.ferris.trigger_snap();
            if let Some(i) = self.nearest_terminal() {
                self.open_terminal(i, gs);
            } else if self.near_pedestal().is_some() {
                self.use_pedestal(gs);
            } else if let Some(c) = self.near_chest(gs) {
                self.open_chest(c, gs);
            } else if self.near_boss() {
                self.open_boss(gs);
            } else {
                audio::play(Sfx::Snap);
            }
        }
        None
    }

    /// A new level since the last one announced: a banner, once nothing
    /// else is on screen (it waits out terminals, lessons and banners).
    fn announce_rank(&mut self, gs: &GameState) {
        let rank = Rank::of(gs.track, gs.track_xp());
        let Some(seen) = self.rank_seen else {
            self.rank_seen = Some(rank.level);
            return;
        };
        let busy = self.banner.is_some()
            || self.open.is_some()
            || self.leccion.is_some()
            || self.leaving.is_some()
            || self.boss_beaten;
        if rank.level <= seen || busy {
            return;
        }
        self.rank_seen = Some(rank.level);
        let es = self.spanish();
        let title = if es {
            format!("¡Nivel {}!", rank.level)
        } else {
            format!("Level {}!", rank.level)
        };
        let subtitle = match (rank.new_title(gs.track), es) {
            (true, true) => format!("Nuevo título: {} · {}", rank.title, rank.title_en),
            (true, false) => format!("New title: {}", rank.title),
            (false, _) => format!("{} · {} XP to the next level", rank.title, rank.need),
        };
        self.banner = Some(Banner {
            title,
            subtitle,
            t: 4.0,
        });
        audio::play(Sfx::Success);
        let at = self.pos + self.camera_offset() - vec2(0.0, 20.0);
        let colors = if es {
            [WARN_GOLD, BONE, ES_GREEN_LIGHT]
        } else {
            [WARN_GOLD, BONE, FERRIS_LIGHT]
        };
        self.particles.burst(at, 40, 380.0, &colors);
    }

    /// A terminal or lesson just closed: celebrate what happened in it.
    fn on_closed(&mut self, gs: &GameState) {
        self.next_stage = None;
        // Walking away mid-rematch ends it: the boss falls back down.
        self.rematch = None;
        clear_input_queue();
        if self.boss_beaten {
            self.boss_beaten = false;
            let (name, line) = self.boss(gs).map_or_else(Default::default, |b| {
                (b.name.clone(), b.doc_victory.clone())
            });
            let again = std::mem::take(&mut self.rematch_won);
            self.banner = Some(Banner {
                title: if again {
                    format!("{name} is beaten again")
                } else {
                    format!("{name} is beaten")
                },
                subtitle: if again {
                    "Just for fun: the rematch is yours".into()
                } else {
                    "The way out is open".into()
                },
                t: 4.0,
            });
            self.ferris.trigger_joy();
            audio::play(Sfx::Success);
            fx::shake(0.75);
            if let Some(f) = self.boss_feet() {
                let at = f + self.camera_offset() - vec2(0.0, TILE);
                self.particles
                    .burst(at, 60, 520.0, &[WARN_GOLD, BONE, RUNE_GLOW, FERRIS_LIGHT]);
            }
            if !line.is_empty() {
                self.say(line);
            }
        } else if let Some(info) = self
            .just_solved
            .take()
            .and_then(|id| abilities::taught_by(&id))
        {
            self.banner = Some(Banner {
                title: format!("New ability: {}", info.name),
                subtitle: info.how.into(),
                t: 4.5,
            });
            self.ferris.trigger_joy();
            audio::play(Sfx::Success);
            let at = self.pos + self.camera_offset() - vec2(0.0, 20.0);
            self.particles
                .burst(at, 36, 340.0, &[RUNE_GLOW, BONE, FERRIS_LIGHT]);
            self.say(info.doc);
        } else if self.spanish() {
            // Tilde's notes stay in the lesson; nothing to announce.
        } else if let Some(line) = self.newly_mastered(gs) {
            audio::play(Sfx::Hint);
            self.say(line);
        } else {
            self.announce_pages(gs);
        }
        self.just_solved = None;
    }

    /// A terminal's puzzle or a lesson was just solved (`boss_round`: one
    /// of the room boss's stages).
    fn on_solved(&mut self, id: String, boss_round: bool, gs: &GameState) {
        self.ferris.trigger_joy();
        self.just_solved = Some(id);
        if boss_round {
            self.boss_pose.trigger_hit();
            fx::shake(0.45);
            let last = match self.rematch {
                Some(s) => {
                    let len = self.boss(gs).map_or(0, |b| b.stages.len());
                    self.rematch = (s + 1 < len).then_some(s + 1);
                    self.rematch_won = s + 1 >= len;
                    self.rematch_won
                }
                None => self.room.boss.is_some() && self.boss_defeated(gs),
            };
            if last {
                self.boss_beaten = true;
                if self.spanish() {
                    // The piñata bursts; the scale spills its coins; the
                    // pot's lid spins off; the church bell tolls; the
                    // alarm clock goes off.
                    let id = self.room.boss.as_ref().map_or("", |b| b.boss_id.as_str());
                    audio::play(match id {
                        "es01-pinata" => Sfx::Candy,
                        "es03-olla" => Sfx::LidOff,
                        "es04-veleta" => Sfx::Bell,
                        "es05-despertador" => Sfx::Alarm,
                        _ => Sfx::Coins,
                    });
                }
            } else {
                self.next_stage = Some(2.6);
            }
        }
    }

    /// Open terminal `i` (index into the room's terminals). Meeting its
    /// puzzle unlocks the Codex pages for its concepts.
    pub fn open_terminal(&mut self, i: usize, gs: &mut GameState) {
        let id = self.room.terminals[i].puzzle_id.clone();
        if gs.lessons.contains_key(&id) {
            self.speech = None;
            self.leccion = LessonScreen::open(&id, (i + 1, self.room.terminals.len()), gs);
            self.leccion_bug = None;
            self.overlay_t = 0.0;
            return;
        }
        let fresh = codex::unlock_for_puzzle(gs, &id);
        self.mastered_before = codex::mastered(gs);
        let mut term = TerminalScreen::open(&id, (i + 1, self.room.terminals.len()), gs);
        if !fresh.is_empty() {
            term.point_to_codex();
        }
        self.speech = None;
        self.open = Some(term);
        self.overlay_t = 0.0;
    }

    /// A Spanish room? (Spanish rooms' ids start with "es".)
    fn spanish(&self) -> bool {
        self.room.id.starts_with("es")
    }

    /// Dev hook: announce the current level as if just reached.
    pub fn debug_rank_up(&mut self, gs: &GameState) {
        self.banner = None;
        self.rank_seen = Some(Rank::of(gs.track, gs.track_xp()).level - 1);
    }

    /// Dev hook: flip the open flashcard.
    pub fn debug_flip(&mut self) {
        if let Some(t) = &mut self.tarjetas {
            t.debug_flip();
        }
    }

    /// Dev hook: open the notebook, on the flashcards or filtered.
    pub fn debug_notebook(
        &mut self,
        gs: &GameState,
        cards: bool,
        topic: Option<&str>,
        band: Option<&str>,
    ) {
        let mut n = Notebook::open(gs);
        n.debug_filter(topic, band);
        if cards {
            n.debug_cards(gs);
        }
        self.tarjetas = Some(n);
        self.overlay_t = 0.0;
    }

    /// The open lesson, if any (dev hooks).
    pub fn lesson_mut(&mut self) -> Option<&mut LessonScreen> {
        self.leccion.as_mut()
    }

    pub fn busy(&self) -> bool {
        self.open.as_ref().is_some_and(TerminalScreen::busy)
    }

    /// The open terminal, if any (dev hooks).
    pub fn terminal_mut(&mut self) -> Option<&mut TerminalScreen> {
        self.open.as_mut()
    }

    fn camera_offset(&self) -> Vec2 {
        let room_px = vec2(self.room.width as f32, self.room.height as f32) * TILE;
        let screen = vec2(view::W, view::H);
        let axis = |room: f32, scr: f32, p: f32| {
            if room <= scr {
                (scr - room) / 2.0
            } else {
                (scr / 2.0 - p).clamp(scr - room, 0.0)
            }
        };
        vec2(
            axis(room_px.x, screen.x, self.pos.x),
            axis(room_px.y, screen.y, self.pos.y),
        )
        .round()
    }

    pub fn draw(&self, gs: &GameState) {
        clear_background(VOID);
        let off = self.camera_offset();
        let open = self.door_open(gs);
        let near = if self.open.is_none() {
            self.nearest_terminal()
        } else {
            None
        };

        let th = tiles::theme_for(self.spanish(), room_floor(&self.room, gs));
        self.draw_tiles(off, open, near, gs, th);
        self.world_fx.draw_at(off);

        // Characters, back to front by where they stand.
        let mut actors: Vec<(f32, usize)> = vec![(self.pos.y, 0), (self.doc.pos.y, 1)];
        for (i, b) in self.bugs.iter().enumerate() {
            let squashing = b.squashed.is_some_and(|t| t < 0.9);
            if squashing || self.bug_roams(i, gs) {
                actors.push((b.pos.y, 10 + i));
            }
        }
        if let Some(f) = self.boss_feet() {
            actors.push((f.y - TILE * 0.5, 2));
        }
        if let Some(c) = self.clone {
            actors.push((c.y, 3));
        }
        actors.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, who) in actors {
            match who {
                0 if self.spanish() => {
                    draw_lupita(self.pos + off + vec2(0.0, RADIUS), 0.8, &self.lupita_pose);
                }
                0 => {
                    draw_ferris(self.pos + off, 1.15, &self.ferris);
                    if self.carrying {
                        let bob = (self.time * 3.0).sin() * 3.0;
                        let c = self.pos + off + vec2(0.0, -52.0 + bob);
                        tiles::draw_relic_light(c, TILE, self.time);
                        tiles::draw_relic(c, 10.0);
                    }
                }
                1 if self.spanish() => draw_tilde(self.doc.pos + off, 1.0, &self.tilde_pose),
                1 => draw_doc(self.doc.pos + off, 1.0, &self.doc_pose),
                i if i >= 10 => {
                    let b = &self.bugs[i - 10];
                    let p = b.pos + off;
                    if b.squashed.is_none() {
                        let pulse = 0.8 + 0.2 * (self.time * 3.0 + i as f32).sin();
                        tiles::draw_glow(p + vec2(0.0, 6.0), 34.0, ERROR_RED, 0.18 * pulse);
                    }
                    draw_bug(p, 1.3, &b.pose);
                }
                3 => {
                    if let Some(c) = self.clone {
                        let p = c + off;
                        let shimmer = 0.8 + 0.2 * (self.time * 4.0).sin();
                        tiles::draw_glow(p + vec2(0.0, 18.0), 46.0, RUNE_GLOW, 0.25 * shimmer);
                        draw_ferris(p, 1.15, &self.clone_pose);
                    }
                }
                _ => {
                    if let (Some(f), Some(spot)) = (self.boss_feet(), &self.room.boss) {
                        draw_boss(&spot.boss_id, f + off, BOSS_SCALE, &self.boss_pose);
                    }
                }
            }
        }
        self.particles.draw();
        // The boss's pill floats above its head.
        let boss_pill = (self.open.is_none() && near.is_none() && self.near_boss())
            .then_some(self.room.boss.as_ref())
            .flatten()
            .and_then(|spot| {
                let b = self.boss(gs)?;
                let tile = off + vec2(spot.gx as f32, spot.gy as f32 - 2.1) * TILE;
                let label = if b.defeated(gs) {
                    format!("Rematch: {}", b.name)
                } else {
                    b.challenge.clone()
                };
                Some((label, tile))
            });
        // Pedestal and chest pills.
        let thing_pill = (self.open.is_none() && near.is_none())
            .then(|| self.thing_pill(gs))
            .flatten()
            .map(|(title, tag, edge, t)| {
                (title, tag, edge, off + vec2(t.0 as f32, t.1 as f32) * TILE)
            });
        let pill = near
            .and_then(|i| {
                let t = &self.room.terminals[i];
                let p = gs.station(&t.puzzle_id)?;
                let tile = off + vec2(t.gx as f32, t.gy as f32) * TILE;
                Some(pill_rect(p.title, &p.tag, tile))
            })
            .or_else(|| {
                thing_pill
                    .as_ref()
                    .map(|(t, tag, _, tile)| pill_rect(t, tag, *tile))
            })
            .or_else(|| {
                boss_pill
                    .as_ref()
                    .map(|(t, tile)| pill_rect(t, "Boss", *tile))
            });
        self.draw_speech(off, pill);

        if let Some(i) = near {
            self.draw_interact(i, off, gs);
        }
        if let Some((title, tag, edge, tile)) = &thing_pill {
            draw_pill(title, tag, *edge, *tile);
        } else if let Some((title, tile)) = &boss_pill {
            draw_pill(title, "Boss", ERROR_RED, *tile);
        }
        self.draw_hud(gs, open);
        if let Some(b) = &self.banner {
            draw_banner(b);
        }

        // Overlays open with a quick settle: from 96% scale and dark.
        let e = 1.0 - (1.0 - (self.overlay_t / OVERLAY_IN).min(1.0)).powi(3);
        view::zoom(0.96 + 0.04 * e);
        if let Some(term) = &self.open {
            term.draw(gs);
        }
        if let Some(l) = &self.leccion {
            l.draw(gs);
        }
        if let Some(t) = &self.tarjetas {
            t.draw(gs);
        }
        if let Some(c) = &self.codex {
            c.draw(gs);
        }
        if let Some((q, _)) = &self.quiz {
            q.draw();
        }
        if let Some(c) = &self.study {
            c.draw();
        }
        if let Some(p) = &self.pause {
            p.draw(gs);
        }
        if let Some(m) = &self.map {
            m.draw();
        }
        view::zoom(1.0);
        let any = self.open.is_some()
            || self.leccion.is_some()
            || self.tarjetas.is_some()
            || self.codex.is_some()
            || self.quiz.is_some()
            || self.pause.is_some()
            || self.map.is_some()
            || self.study.is_some();
        if any && e < 1.0 {
            draw_rectangle(
                0.0,
                0.0,
                view::W,
                view::H,
                with_alpha(VOID, 0.6 * (1.0 - e)),
            );
        }
        if self.fade > 0.0 {
            draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, self.fade));
        }
    }

    /// The tiles and their lights, in the floor's theme.
    fn draw_tiles(&self, off: Vec2, open: bool, near: Option<usize>, gs: &GameState, th: &Theme) {
        for gy in 0..self.room.height {
            for gx in 0..self.room.width {
                let (x, y) = (off.x + gx as f32 * TILE, off.y + gy as f32 * TILE);
                let below_open = !self.room.tile(gx, gy + 1).solid(Gates::OPEN);
                let tile = self.room.tile(gx, gy);
                if !matches!(tile, Tile::Void | Tile::Wall | Tile::Torch) {
                    tiles::draw_floor(x, y, TILE, gx, gy, th);
                }
                match tile {
                    Tile::Void | Tile::Floor | Tile::Boss => {}
                    Tile::Wall => tiles::draw_wall(x, y, TILE, gx, gy, below_open, th),
                    Tile::Torch => {
                        tiles::draw_wall(x, y, TILE, gx, gy, below_open, th);
                        tiles::draw_torch(x, y, TILE, self.time, gx, th);
                    }
                    Tile::Back | Tile::Exit(_) => {
                        let dir = graph::outward(&self.room, (gx, gy));
                        tiles::draw_passage(x, y, TILE, dir, self.time, th);
                    }
                    Tile::Door => {
                        if !open {
                            draw_rectangle(x + 4.0, y, TILE - 8.0, TILE, RUST_STAIN);
                            for i in 0..4 {
                                let bx = x + 8.0 + i as f32 * (TILE - 16.0) / 3.0;
                                draw_line(bx, y, bx, y + TILE, 3.0, FERRIS_DEEP);
                            }
                        }
                    }
                    Tile::Terminal(i) => {
                        let solved = gs.solved.contains(&self.room.terminals[i].puzzle_id);
                        if self.spanish() {
                            tiles::draw_chalkboard(x, y, TILE, self.time, solved);
                        } else {
                            tiles::draw_terminal(x, y, TILE, self.time, solved);
                        }
                    }
                    Tile::Plate => {
                        let down = if self.plate_pressed((gx, gy)) {
                            1.0
                        } else {
                            0.0
                        };
                        tiles::draw_plate(x, y, TILE, down, th);
                    }
                    Tile::Bars => tiles::draw_bars(x, y, TILE, self.bars_t, th),
                    Tile::Seal => tiles::draw_seal(x, y, TILE, self.time, self.seal_t),
                    Tile::Pedestal => {
                        tiles::draw_pedestal(x, y, TILE, self.time, !self.carrying, th);
                    }
                    Tile::Chest => {
                        let opened = gs.chests.contains(&self.chest_key((gx, gy)));
                        tiles::draw_chest(x, y, TILE, self.time, opened);
                    }
                }
            }
        }

        // Lights pass: after every tile so glows aren't clipped by neighbours.
        for gy in 0..self.room.height {
            for gx in 0..self.room.width {
                let (x, y) = (off.x + gx as f32 * TILE, off.y + gy as f32 * TILE);
                match self.room.tile(gx, gy) {
                    Tile::Torch => tiles::draw_torch_light(x, y, TILE, self.time, gx, th),
                    Tile::Terminal(i) => {
                        let solved = gs.solved.contains(&self.room.terminals[i].puzzle_id);
                        if self.spanish() {
                            tiles::draw_chalkboard_glow(
                                x,
                                y,
                                TILE,
                                self.time,
                                solved,
                                near == Some(i),
                            );
                        } else {
                            tiles::draw_terminal_glow(
                                x,
                                y,
                                TILE,
                                self.time,
                                solved,
                                near == Some(i),
                            );
                        }
                    }
                    Tile::Pedestal if !self.carrying => {
                        let c = vec2(x + TILE / 2.0, y + TILE * 0.12);
                        tiles::draw_relic_light(c, TILE, self.time);
                    }
                    _ => {}
                }
            }
        }
    }

    /// The pill for a pedestal or chest within reach: (title, tag, edge, tile).
    fn thing_pill(&self, gs: &GameState) -> Option<(String, String, Color, (i32, i32))> {
        if let Some(p) = self.near_pedestal() {
            let title = if self.carrying {
                "Return the relic"
            } else {
                "Borrow the relic"
            };
            return Some((title.into(), "&".into(), BC_GOLD, p));
        }
        let c = self.near_chest(gs)?;
        Some((
            "Open the chest".into(),
            format!("+{CHEST_XP} XP"),
            WARN_GOLD,
            c,
        ))
    }

    /// Doc explains plates and seals the first time Ferris comes near.
    fn hint_mechanisms(&mut self, gs: &GameState) {
        if self.speech.is_some() || self.banner.is_some() {
            return;
        }
        let near = |kind: Tile| {
            let (gx, gy) = (
                (self.pos.x / TILE).floor() as i32,
                (self.pos.y / TILE).floor() as i32,
            );
            (gy - 1..=gy + 1).any(|y| (gx - 1..=gx + 1).any(|x| self.room.tile(x, y) == kind))
        };
        let bug_near = (0..self.bugs.len())
            .any(|i| self.bug_roams(i, gs) && self.bugs[i].pos.distance(self.pos) < TILE * 3.5);
        if !self.hinted_bug && bug_near && gs.quizzes_done.is_empty() {
            self.hinted_bug = true;
            self.say("A **bug**! Catch it and it'll quiz you. Answer right to squash it!");
        } else if !self.hinted_plate
            && self.clone.is_none()
            && abilities::has(&gs.solved, Ability::Clone)
            && (near(Tile::Plate) || near(Tile::Bars))
        {
            self.hinted_plate = true;
            self.say("The bars drop only while the plate is pressed. Stand on it, press **C**, walk away: your clone holds it!");
        } else if !self.hinted_seal && !self.carrying && near(Tile::Seal) {
            self.hinted_seal = true;
            if abilities::has(&gs.solved, Ability::Borrow) {
                self.say("A golden seal. It opens for whoever holds the **borrowed** relic. Where's its pedestal?");
            } else {
                self.say(
                    "A golden seal... it wants a borrowed relic. We'll learn **borrowing** soon.",
                );
            }
        }
    }

    /// Doc's speech bubble, above its head.
    /// `avoid`: the interact pill, which the bubble steps aside from.
    fn draw_speech(&self, off: Vec2, avoid: Option<Rect>) {
        let Some(s) = &self.speech else {
            return;
        };
        let a = s.alpha();
        let (size, line_h, pad_x, pad_y) = (15.0, 21.0, 12.0, 9.0);
        // Sized for the whole line so the bubble doesn't grow as it types.
        let inner = ui::rich_width(&s.text, size, 300.0);
        let w = inner + pad_x * 2.0;
        let h = ui::rich_height(&s.text, size, line_h, inner + 1.0) + pad_y * 2.0;
        let head = self.doc.pos + off - vec2(0.0, 96.0);
        let mut x = (head.x - w / 2.0).clamp(8.0, view::W - 8.0 - w);
        let y = (head.y - h).max(8.0);
        if let Some(r) = avoid
            && r.overlaps(&Rect::new(x, y, w, h + 8.0))
        {
            // Step to whichever side of the pill Doc is on (or has room).
            let left = r.x - 12.0 - w;
            let right = r.x + r.w + 12.0;
            x = if (head.x < r.center().x && left >= 8.0) || right + w > view::W - 8.0 {
                left.max(8.0)
            } else {
                right
            };
        }
        ui::rrect(x, y, w, h, 6.0, with_alpha(UI_BG, 0.96 * a));
        ui::rrect_lines(x, y, w, h, 6.0, 1.5, with_alpha(RUNE_GLOW, a));
        let tip = head.x.clamp(x + 12.0, x + w - 12.0);
        draw_triangle(
            vec2(tip - 7.0, y + h),
            vec2(tip + 7.0, y + h),
            vec2(tip, y + h + 8.0),
            with_alpha(RUNE_GLOW, a),
        );
        ui::rich_wrapped(
            &s.visible(),
            x + pad_x,
            y + pad_y,
            size,
            line_h,
            inner + 1.0,
            with_alpha(TEXT, a),
        );
    }

    /// Floor number for the HUD: the floor of the room's first puzzle.
    fn floor(&self, gs: &GameState) -> u32 {
        room_floor(&self.room, gs)
    }

    fn draw_hud(&self, gs: &GameState, open: bool) {
        // Plate: floor, room name, XP bar, terminal pips.
        let (x, y, w, h) = (16.0, 16.0, 300.0, 104.0);
        ui::plate(x, y, w, h, 6.0, false);
        ui::eyebrow(&format!("Floor {}", self.floor(gs)), 32.0, 30.0, TEXT_DIM);
        view::text_top(&self.room.name, 32.0, 46.0, 26.0, BONE, Face::Heading);

        // Rank: level and title, and a bar that fills toward the next level.
        let rank = Rank::of(gs.track, gs.track_xp());
        let row = 80.0 + view::cap_height(13.0, Face::MonoBold);
        let lv = format!("LV {}", rank.level);
        let lw = view::measure_face(&lv, 13.0, Face::MonoBold).width;
        view::text_face(&lv, 32.0, row, 13.0, WARN_GOLD, Face::MonoBold);
        let xp = format!("{} / {} XP", rank.into, rank.need);
        let xw = view::measure_face(&xp, 11.0, Face::Mono).width;
        view::text_face(&xp, x + w - 16.0 - xw, row, 11.0, TEXT_DIM, Face::Mono);
        let room_for = x + w - 16.0 - xw - 12.0 - (32.0 + lw + 10.0);
        let (title, size) = ui::fit(rank.title, room_for, 14.0, 11.0, Face::BodyBold);
        view::text_face(&title, 32.0 + lw + 10.0, row, size, BONE, Face::BodyBold);
        ui::progress_bar(32.0, 100.0, w - 32.0, 6.0, rank.frac(), WARN_GOLD);

        let n = self.room.terminals.len();
        for (i, t) in self.room.terminals.iter().enumerate() {
            let cx = x + w - 20.0 - (n - 1 - i) as f32 * 18.0;
            let (done, todo) = if self.spanish() {
                (WARN_GOLD, ES_GREEN)
            } else {
                (RUNE_SOLVED, RUNE_GLOW)
            };
            if gs.solved.contains(&t.puzzle_id) {
                ui::diamond(cx, 30.0, 7.0, done, true);
            } else {
                ui::diamond(cx, 30.0, 7.0, todo, false);
            }
        }

        // Controls, top right; fade out a while after the first move.
        let a = self
            .moved
            .map_or(1.0, |m| (1.0 - (m - 6.0) / 1.5).clamp(0.0, 1.0));
        if a > 0.0 {
            let mut items = vec![("WASD", "move"), ("E", "use")];
            if abilities::has(&gs.solved, Ability::Clone) {
                items.push(("C", "clone"));
            }
            if self.spanish() {
                items.extend([("TAB", "words"), ("M", "map"), ("ESC", "menu")]);
            } else {
                items.extend([("R", "read"), ("TAB", "Doc"), ("M", "map"), ("ESC", "menu")]);
            }
            let cw = ui::key_hints_width(&items, 13.0, 16.0);
            if a < 1.0 {
                // Keycaps are opaque; cover them with the backdrop as they fade.
                ui::key_hints(&items, 1260.0 - cw, 24.0, 13.0, 16.0, TEXT_DIM);
                draw_rectangle(
                    1260.0 - cw - 2.0,
                    22.0,
                    cw + 4.0,
                    28.0,
                    with_alpha(VOID, 1.0 - a),
                );
            } else {
                ui::key_hints(&items, 1260.0 - cw, 24.0, 13.0, 16.0, TEXT_DIM);
            }
        }

        // Objective toast, bottom centre.
        let remaining = self
            .room
            .terminals
            .iter()
            .filter(|t| !gs.solved.contains(&t.puzzle_id))
            .count();
        let fight = self.boss(gs).filter(|b| !b.defeated(gs));
        let side_room = self.room.tiles_of(Tile::Door).next().is_none();
        let (msg, dc) = if side_room && remaining == 0 {
            (
                "Side room cleared. The way back is open.".to_string(),
                RUNE_SOLVED,
            )
        } else if side_room {
            let s = if remaining == 1 { "" } else { "s" };
            (
                format!("Optional: **{remaining} bonus puzzle{s}** here"),
                WARN_GOLD,
            )
        } else if open {
            ("The door is open. Head south.".to_string(), RUNE_SOLVED)
        } else if let Some(b) = fight.filter(|_| remaining == 0) {
            let left = b.stages.len() - b.progress(gs);
            let s = if left == 1 { "" } else { "s" };
            (
                format!("Beat **{}**: **{left} lock{s}** left", b.name),
                ERROR_RED,
            )
        } else {
            let s = if remaining == 1 { "" } else { "s" };
            let what = if self.spanish() { "lesson" } else { "terminal" };
            (
                format!("Finish **{remaining} more {what}{s}** to unbar the door"),
                WARN_GOLD,
            )
        };
        let tw = ui::rich_width(&msg, 15.0, 800.0);
        let (pw, ph) = (16.0 + 14.0 + 10.0 + tw + 16.0, 34.0);
        let (tx, ty) = ((view::W - pw) / 2.0, 648.0);
        ui::rrect(tx, ty, pw, ph, 4.0, with_alpha(UI_BG, 0.88));
        ui::rrect_lines(tx, ty, pw, ph, 4.0, 1.0, UI_BORDER);
        ui::diamond(tx + 16.0 + 6.0, ty + ph / 2.0, 6.0, dc, true);
        ui::rich_wrapped(
            &msg,
            tx + 16.0 + 14.0 + 10.0,
            ty + 5.0,
            15.0,
            24.0,
            800.0,
            TEXT,
        );
    }

    /// Pill above the nearest terminal + dashed target square on its tile.
    /// Interact pill + dashed target square for terminal `i`.
    fn draw_interact(&self, i: usize, off: Vec2, gs: &GameState) {
        let t = &self.room.terminals[i];
        let Some(p) = gs.station(&t.puzzle_id) else {
            return;
        };
        let tile = off + vec2(t.gx as f32, t.gy as f32) * TILE;
        let pulse = 0.75 + 0.25 * (self.time * 4.0).sin();
        let edge = if self.spanish() { ES_GREEN } else { RUNE_GLOW };
        ui::dashed_rect(
            tile.x + 6.0,
            tile.y + 6.0,
            TILE - 12.0,
            TILE - 12.0,
            2.0,
            6.0,
            5.0,
            with_alpha(edge, pulse),
        );
        draw_pill(p.title, &p.tag, edge, tile);
    }

    /// Dev hook: put the hero just below the boss (its pill shows).
    pub fn debug_place_near_boss(&mut self) {
        if let Some(b) = &self.room.boss {
            self.pos = vec2((b.gx as f32 + 0.5) * TILE, (b.gy as f32 + 1.6) * TILE);
        }
    }

    /// Dev hook: put Ferris just below terminal `i`.
    pub fn debug_place_near(&mut self, i: usize) {
        let t = &self.room.terminals[i];
        self.pos = vec2((t.gx as f32 + 0.5) * TILE, (t.gy as f32 + 1.5) * TILE);
    }
}

/// Which floor a room is on: its terminals' puzzles', or its boss's.
fn room_floor(room: &Room, gs: &GameState) -> u32 {
    room.terminals
        .first()
        .and_then(|t| gs.station(&t.puzzle_id))
        .map(|p| p.floor)
        .or_else(|| {
            let b = room.boss.as_ref()?;
            boss::find(gs, &b.boss_id).map(|b| b.floor)
        })
        .unwrap_or(1)
}

/// The interact pill above a tile at `tile` (screen space): [E] title tag.
fn pill_rect(title: &str, tag: &str, tile: Vec2) -> Rect {
    let kw = ui::keycap_width("E");
    let title_w = view::measure_face(title, 15.0, Face::BodyBold).width;
    let tag_w = view::measure_face(tag, 12.0, Face::Mono).width;
    let (pad_x, h) = (8.0, 38.0);
    let w = pad_x + kw + 10.0 + title_w + 10.0 + tag_w + 12.0;
    let x = (tile.x + TILE / 2.0 - w / 2.0).clamp(8.0, view::W - 8.0 - w);
    Rect::new(x, tile.y - 10.0 - h, w, h)
}

fn draw_pill(title: &str, tag: &str, edge: Color, tile: Vec2) {
    let kw = ui::keycap_width("E");
    let title_w = view::measure_face(title, 15.0, Face::BodyBold).width;
    let pad_x = 8.0;
    let Rect { x, y, w, h } = pill_rect(title, tag, tile);
    ui::rrect(x, y, w, h, 5.0, with_alpha(UI_BG, 0.94));
    ui::rrect_lines(x, y, w, h, 5.0, 1.5, edge);
    let tip = tile.x + TILE / 2.0;
    draw_triangle(
        vec2(tip - 7.0, y + h),
        vec2(tip + 7.0, y + h),
        vec2(tip, y + h + 7.0),
        edge,
    );
    ui::keycap("E", x + pad_x, y + (h - 22.0) / 2.0, edge);
    let mid = y + h / 2.0;
    let cx = x + pad_x + kw + 10.0;
    let base = mid + view::cap_height(15.0, Face::BodyBold) / 2.0;
    view::text_face(title, cx, base, 15.0, BONE, Face::BodyBold);
    let base = mid + view::cap_height(12.0, Face::Mono) / 2.0;
    let tag_c = if edge == RUNE_GLOW { TEXT_DIM } else { edge };
    view::text_face(tag, cx + title_w + 10.0, base, 12.0, tag_c, Face::Mono);
}

fn draw_banner(b: &Banner) {
    let a = b.t.clamp(0.0, 1.0);
    let size = 44.0;
    let tw = view::measure_face(&b.title, size, Face::Display).width;
    let cx = view::W / 2.0;
    let top = 96.0;
    // A soft backing so it reads over the tiles.
    draw_rectangle(0.0, top - 18.0, view::W, 96.0, with_alpha(VOID, 0.45 * a));
    view::text_top(
        &b.title,
        cx - tw / 2.0,
        top,
        size,
        with_alpha(WARN_GOLD, a),
        Face::Display,
    );
    let mid = top + view::cap_height(size, Face::Display) / 2.0;
    let rule = with_alpha(WARN_GOLD, 0.5 * a);
    draw_rectangle(cx - tw / 2.0 - 24.0 - 96.0, mid - 1.0, 96.0, 2.0, rule);
    draw_rectangle(cx + tw / 2.0 + 24.0, mid - 1.0, 96.0, 2.0, rule);
    let sw = view::measure_face(&b.subtitle, 15.0, Face::Body).width;
    view::text_top(
        &b.subtitle,
        cx - sw / 2.0,
        top + 50.0,
        15.0,
        with_alpha(TEXT_DIM, a),
        Face::Body,
    );
}

fn new_bug(pos: Vec2) -> Bug {
    Bug {
        pos,
        vel: Vec2::ZERO,
        dir: Vec2::ZERO,
        turn: 0.0,
        flee: 0.0,
        cooldown: 1.5,
        pose: BugPose {
            facing: 1.0,
            ..Default::default()
        },
        squashed: None,
    }
}

fn room_bugs(spawns: &[(i32, i32)]) -> Vec<Bug> {
    spawns
        .iter()
        .map(|(gx, gy)| new_bug(vec2((*gx as f32 + 0.5) * TILE, (*gy as f32 + 0.5) * TILE)))
        .collect()
}

/// The furthest Book section Ferris has solved a puzzle from: bugs only
/// quiz what he's been taught.
fn taught_upto(gs: &GameState) -> String {
    gs.solved
        .iter()
        .filter_map(|id| gs.puzzles.get(id))
        .max_by_key(|p| codex::book_key(&p.book))
        .map_or_else(|| "1.2".to_string(), |p| p.book.clone())
}
