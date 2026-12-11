//! Scene state machine. Each scene owns its own state and implements
//! `update` (input + simulation, returns an optional transition) and `draw`
//! (pure rendering, no mutation). See `.claude/skills/macroquad-patterns`.

mod codex;
mod cuaderno;
mod explore;
mod floormap;
mod leccion;
mod pause;
mod quiz;
mod study;
mod tarjetas;
pub mod terminal;
mod title;

pub use explore::ExploreScene;
pub use title::TitleScene;

use crate::compiler::CompilerStatus;
use crate::puzzle::Puzzle;
use crate::save::SaveState;
pub use crate::spanish::Track;
use std::collections::{HashMap, HashSet};

/// State shared across scenes. The player's progress (solved, xp, drafts,
/// hints) is persisted by `save`; set `save.dirty` after changing it.
pub struct GameState {
    pub puzzles: HashMap<String, Puzzle>,
    pub solved: HashSet<String>,
    pub xp: u32,
    pub compiler: CompilerStatus,
    /// The player's latest code per puzzle id (kept when leaving a terminal).
    pub drafts: HashMap<String, String>,
    /// How many hints the player has revealed per puzzle id.
    pub hints_revealed: HashMap<String, usize>,
    /// Doc's encyclopedia pages (content) and which the player has
    /// unlocked / read (progress). See `codex`.
    pub codex: Vec<crate::codex::Entry>,
    /// Boss definitions (content). Progress is just which stages are solved.
    pub bosses: Vec<crate::boss::Boss>,
    pub codex_unlocked: HashSet<String>,
    pub codex_read: HashSet<String>,
    /// Book sections whose "Read first" card has been shown. Saved.
    pub book_seen: HashSet<String>,
    /// Puzzles solved without revealing a hint (Codex mastery). Saved.
    pub clean: HashSet<String>,
    /// Opened treasure chests ("room-id:gx:gy"). Saved.
    pub chests: HashSet<String>,
    /// Bug quizzes (content/quizzes), those answered right, and the bugs
    /// squashed ("room-id:bugN"). The last two are saved.
    pub quizzes: Vec<crate::quiz::Quiz>,
    pub quizzes_done: HashSet<String>,
    pub bugs_squashed: HashSet<String>,
    /// Id of the room Ferris is in ("" = not started: the first room).
    pub room: String,
    pub save: SaveState,
    /// Player settings (pause menu). Persisted on change if `save.enabled`.
    pub settings: crate::settings::Settings,
    /// Rust or Spanish (title screen). Saved.
    pub track: Track,
    /// Spanish lessons (content) by id, and the bugs' Spanish quizzes.
    /// Solved lessons go in `solved` like puzzles (their ids differ).
    pub lessons: HashMap<String, crate::spanish::Lesson>,
    pub es_quizzes: Vec<crate::spanish::Quiz>,
    /// The Spanish track's room ("" = its first room) and XP. Saved.
    pub room_es: String,
    pub xp_es: u32,
    /// Spanish words met and how well they're known. Saved.
    pub vocab: crate::spanish::Vocab,
    /// Rooms walked into, on either track (the floor map). Saved.
    pub visited: HashSet<String>,
}

/// What the dungeon shows for a station (a Rust terminal or a Spanish
/// lesson).
pub struct Station<'a> {
    pub title: &'a str,
    /// The pill's tag: "§4.2" or the lesson's topic.
    pub tag: String,
    pub xp: u32,
    pub floor: u32,
}

impl GameState {
    pub fn spanish(&self) -> bool {
        self.track == Track::Spanish
    }

    /// The puzzle or lesson `id`, as the dungeon shows it.
    pub fn station(&self, id: &str) -> Option<Station<'_>> {
        if let Some(p) = self.puzzles.get(id) {
            return Some(Station {
                title: &p.title,
                tag: format!("§{}", p.book),
                xp: p.xp,
                floor: p.floor,
            });
        }
        self.lessons.get(id).map(|l| Station {
            title: &l.title,
            tag: l.topic.clone(),
            xp: l.xp,
            floor: l.floor,
        })
    }

    /// The current track's room id ("" = its first room).
    pub fn room_id(&self) -> &str {
        match self.track {
            Track::Rust => &self.room,
            Track::Spanish => &self.room_es,
        }
    }

    pub fn set_room(&mut self, id: String) {
        match self.track {
            Track::Rust => self.room = id.clone(),
            Track::Spanish => self.room_es = id.clone(),
        }
        self.visited.insert(id);
        self.save.dirty = true;
    }

    /// The current track's XP.
    pub fn track_xp(&self) -> u32 {
        match self.track {
            Track::Rust => self.xp,
            Track::Spanish => self.xp_es,
        }
    }

    pub fn add_xp(&mut self, n: u32) {
        match self.track {
            Track::Rust => self.xp += n,
            Track::Spanish => self.xp_es += n,
        }
        self.save.dirty = true;
    }
}

pub enum Transition {
    To(Scene),
    Quit,
}

pub enum Scene {
    Title(TitleScene),
    Explore(Box<ExploreScene>),
}

impl Scene {
    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<Transition> {
        match self {
            Scene::Title(s) => s.update(dt, gs),
            Scene::Explore(s) => s.update(dt, gs),
        }
    }

    /// The music this scene wants right now.
    pub fn song(&self, gs: &GameState) -> crate::audio::Song {
        match self {
            Scene::Title(s) => s.song(gs),
            Scene::Explore(s) => s.song(gs),
        }
    }

    /// Waiting on background work (e.g. the compiler)?
    pub fn busy(&self) -> bool {
        match self {
            Scene::Title(_) => false,
            Scene::Explore(s) => s.busy(),
        }
    }

    pub fn draw(&self, gs: &GameState) {
        match self {
            Scene::Title(s) => s.draw(gs),
            Scene::Explore(s) => s.draw(gs),
        }
    }
}
