//! Save games: what the player has earned and typed, persisted through
//! `platform::storage_*` (a JSON file in the user data dir on desktop,
//! `localStorage` in the browser).
//!
//! The format is versioned JSON ([`SaveData`]). Rules:
//! - Puzzle ids are permanent (they're the keys here). Unknown ids are kept,
//!   not dropped, so an older build never deletes newer progress.
//! - Only add fields with `#[serde(default)]`; bump [`VERSION`] only for
//!   breaking changes, and migrate in [`SaveData::from_json`].
//! - A save that fails to parse is copied to `SAVE_KEY-corrupt` before
//!   anything can overwrite it.

use crate::platform;
use crate::scenes::GameState;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const SAVE_KEY: &str = "tlor-save";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub solved: BTreeSet<String>,
    pub xp: u32,
    /// Latest code per puzzle id.
    pub drafts: BTreeMap<String, String>,
    pub hints_revealed: BTreeMap<String, usize>,
    /// Codex page ids (concept tags) unlocked / read.
    pub codex_unlocked: BTreeSet<String>,
    pub codex_read: BTreeSet<String>,
    /// The room to continue in ("" = the first room).
    pub room: String,
    /// Opened treasure chests, as "room-id:gx:gy".
    pub chests: BTreeSet<String>,
    /// Puzzles solved without hints (Codex mastery).
    pub clean: BTreeSet<String>,
    /// Book sections already offered on a "Read first" card.
    pub book_seen: BTreeSet<String>,
    /// Quizzes answered right, and bugs squashed ("room-id:bugN").
    pub quizzes_done: BTreeSet<String>,
    pub bugs: BTreeSet<String>,
    /// The track last played, the Spanish track's room and XP, and the
    /// Spanish words met with their proficiency levels.
    pub track: crate::spanish::Track,
    pub room_es: String,
    pub xp_es: u32,
    pub vocab: BTreeMap<String, u8>,
    /// Rooms walked into, on either track (the floor map).
    pub visited: BTreeSet<String>,
}

impl Default for SaveData {
    fn default() -> Self {
        Self {
            version: VERSION,
            solved: BTreeSet::new(),
            xp: 0,
            drafts: BTreeMap::new(),
            hints_revealed: BTreeMap::new(),
            codex_unlocked: BTreeSet::new(),
            codex_read: BTreeSet::new(),
            room: String::new(),
            chests: BTreeSet::new(),
            clean: BTreeSet::new(),
            book_seen: BTreeSet::new(),
            quizzes_done: BTreeSet::new(),
            bugs: BTreeSet::new(),
            track: Default::default(),
            room_es: String::new(),
            xp_es: 0,
            vocab: BTreeMap::new(),
            visited: BTreeSet::new(),
        }
    }
}

impl SaveData {
    pub fn from_state(gs: &GameState) -> Self {
        Self {
            version: VERSION,
            solved: gs.solved.iter().cloned().collect(),
            xp: gs.xp,
            drafts: gs
                .drafts
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
            hints_revealed: gs
                .hints_revealed
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            codex_unlocked: gs.codex_unlocked.iter().cloned().collect(),
            codex_read: gs.codex_read.iter().cloned().collect(),
            room: gs.room.clone(),
            chests: gs.chests.iter().cloned().collect(),
            clean: gs.clean.iter().cloned().collect(),
            book_seen: gs.book_seen.iter().cloned().collect(),
            quizzes_done: gs.quizzes_done.iter().cloned().collect(),
            bugs: gs.bugs_squashed.iter().cloned().collect(),
            track: gs.track,
            room_es: gs.room_es.clone(),
            xp_es: gs.xp_es,
            vocab: gs.vocab.clone(),
            visited: gs.visited.iter().cloned().collect(),
        }
    }

    pub fn apply(self, gs: &mut GameState) {
        gs.solved = self.solved.into_iter().collect();
        gs.xp = self.xp;
        gs.drafts = self.drafts.into_iter().collect();
        gs.hints_revealed = self.hints_revealed.into_iter().collect();
        gs.codex_unlocked = self.codex_unlocked.into_iter().collect();
        gs.codex_read = self.codex_read.into_iter().collect();
        gs.chests = self.chests.into_iter().collect();
        gs.clean = self.clean.into_iter().collect();
        gs.book_seen = self.book_seen.into_iter().collect();
        // Saves from before mastery existed: a puzzle solved with no hints
        // revealed counts as clean.
        let clean: Vec<String> = gs
            .solved
            .iter()
            .filter(|id| gs.hints_revealed.get(*id).copied().unwrap_or(0) == 0)
            .cloned()
            .collect();
        gs.clean.extend(clean);
        gs.quizzes_done = self.quizzes_done.into_iter().collect();
        gs.bugs_squashed = self.bugs.into_iter().collect();
        gs.room = self.room;
        gs.track = self.track;
        gs.room_es = self.room_es;
        gs.xp_es = self.xp_es;
        gs.vocab = self.vocab;
        gs.visited = self.visited.into_iter().collect();
        // Saves from before the Codex: puzzles already solved were met.
        let solved: Vec<String> = gs.solved.iter().cloned().collect();
        for id in solved {
            crate::codex::unlock_for_puzzle(gs, &id);
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("save data always serializes")
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        let data: SaveData = serde_json::from_str(s).map_err(|e| e.to_string())?;
        if data.version > VERSION {
            return Err(format!(
                "save is from a newer version of the game (format {} > {VERSION})",
                data.version
            ));
        }
        Ok(data)
    }
}

/// Persistence status, kept in `GameState`.
#[derive(Debug, Default)]
pub struct SaveState {
    /// Load/store at all? Off for dev-hook runs so screenshots never depend
    /// on (or overwrite) the developer's own save.
    pub enabled: bool,
    /// Something changed since the last store.
    pub dirty: bool,
    /// The last store failed (shown to the player).
    pub error: Option<String>,
}

/// Read the save, if there is one. A corrupt save is backed up and ignored.
pub fn load() -> Option<SaveData> {
    let text = platform::storage_get(SAVE_KEY)?;
    match SaveData::from_json(&text) {
        Ok(d) => Some(d),
        Err(e) => {
            eprintln!("save: ignoring unreadable save ({e}); backed up as {SAVE_KEY}-corrupt");
            let _ = platform::storage_set(&format!("{SAVE_KEY}-corrupt"), &text);
            None
        }
    }
}

/// Store if enabled and dirty. Call once per frame; it's cheap when clean.
pub fn autosave(gs: &mut GameState) {
    if !gs.save.enabled || !gs.save.dirty {
        return;
    }
    gs.save.dirty = false;
    gs.save.error = platform::storage_set(SAVE_KEY, &SaveData::from_state(gs).to_json()).err();
    if let Some(e) = &gs.save.error {
        eprintln!("save: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let mut d = SaveData::default();
        d.solved.insert("f01-001-wake-up".into());
        d.xp = 25;
        d.drafts.insert(
            "f01-002-rusted-lever".into(),
            "fn main() {\n    \"quotes\"\n}".into(),
        );
        d.hints_revealed.insert("f01-002-rusted-lever".into(), 2);
        d.codex_unlocked.insert("mut".into());
        d.codex_read.insert("mut".into());
        d.room = "f01-guard-room".into();
        d.track = crate::spanish::Track::Spanish;
        d.room_es = "es01-almacen".into();
        d.vocab.insert("adiós".into(), 3);
        assert_eq!(SaveData::from_json(&d.to_json()).unwrap(), d);
    }

    #[test]
    fn missing_fields_default_and_unknown_fields_are_ignored() {
        let d = SaveData::from_json(r#"{"version":1,"xp":7,"future_field":[1,2]}"#).unwrap();
        assert_eq!(d.xp, 7);
        assert!(d.solved.is_empty() && d.drafts.is_empty());
    }

    #[test]
    fn rejects_newer_versions_and_garbage() {
        assert!(SaveData::from_json(r#"{"version":99}"#).is_err());
        assert!(SaveData::from_json("not json").is_err());
    }
}
