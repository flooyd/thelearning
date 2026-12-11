//! Bosses: a chain of stage puzzles fought in one terminal, with lines for
//! the boss to say. Data in `content/bosses/*.toml`; rules here (pure).
//! A room places a boss with map char `B` and `boss = "<id>"`; its door
//! opens once every stage is solved. Art: `art::jailer`.

use crate::scenes::GameState;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Boss {
    /// Permanent id, `fNN-name`.
    pub id: String,
    pub name: String,
    pub floor: u32,
    /// The interact pill's label in the dungeon.
    pub challenge: String,
    /// What Doc says when Ferris enters the boss room.
    #[serde(default)]
    pub doc_warning: String,
    /// What Doc says once the boss is beaten.
    #[serde(default)]
    pub doc_victory: String,
    pub stages: Vec<Stage>,
    pub lines: Lines,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub puzzle: String,
    /// The boss's opening line for this stage.
    pub taunt: String,
}

/// Reactions, picked in rotation.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lines {
    pub compile_error: Vec<String>,
    pub wrong: Vec<String>,
    /// A stage solved (not the last).
    pub hit: Vec<String>,
    /// The last stage solved.
    pub defeat: String,
}

impl Boss {
    /// Stages solved so far, counting from the first (a later stage solved
    /// out of order doesn't count until the ones before it are).
    pub fn progress(&self, gs: &GameState) -> usize {
        self.stages
            .iter()
            .take_while(|s| gs.solved.contains(&s.puzzle))
            .count()
    }

    pub fn defeated(&self, gs: &GameState) -> bool {
        self.progress(gs) == self.stages.len()
    }

    /// The stage to fight now (the first unsolved), or the last one when
    /// defeated, so the terminal can be reopened to look at it.
    pub fn current(&self, gs: &GameState) -> usize {
        self.progress(gs).min(self.stages.len().saturating_sub(1))
    }

    /// Which stage a puzzle is, if it's one of this boss's.
    pub fn stage_of(&self, puzzle_id: &str) -> Option<usize> {
        self.stages.iter().position(|s| s.puzzle == puzzle_id)
    }

    /// Health left, 0..1.
    pub fn health(&self, gs: &GameState) -> f32 {
        1.0 - self.progress(gs) as f32 / self.stages.len().max(1) as f32
    }
}

/// `lines[i % len]`, or "" for an empty list.
pub fn pick(lines: &[String], i: usize) -> &str {
    if lines.is_empty() {
        ""
    } else {
        &lines[i % lines.len()]
    }
}

pub fn load_embedded() -> Result<Vec<Boss>, String> {
    let mut files: Vec<_> = crate::content::files_under("content/bosses/").collect();
    files.sort_by_key(|(path, _)| *path);
    files
        .into_iter()
        .map(|(path, text)| toml::from_str::<Boss>(text).map_err(|e| format!("{path}: {e}")))
        .collect()
}

pub fn find<'a>(gs: &'a GameState, id: &str) -> Option<&'a Boss> {
    gs.bosses.iter().find(|b| b.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_bosses_parse_and_have_stages() {
        let bosses = load_embedded().unwrap();
        assert!(!bosses.is_empty());
        for b in &bosses {
            assert!(!b.stages.is_empty(), "{} has no stages", b.id);
            assert!(
                b.id.starts_with(&format!("f{:02}-", b.floor))
                    || b.id.starts_with(&format!("es{:02}-", b.floor)),
                "{}",
                b.id
            );
        }
    }

    #[test]
    fn pick_rotates() {
        let l = vec!["a".to_string(), "b".to_string()];
        assert_eq!(pick(&l, 3), "b");
        assert_eq!(pick(&[], 3), "");
    }
}
