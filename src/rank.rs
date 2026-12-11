//! Levels and titles from XP (pure; no macroquad).
//!
//! XP is per track (`gs.xp`, `gs.xp_es`). Going from level `L` to `L + 1`
//! costs `50 + 25 * (L - 1)` XP, so early levels come about once a room and
//! later ones stretch out: Rust floors 1-5 (2650 XP) reach level 14.
//! Every few levels comes a new title: Rust ones from the Rust world,
//! Spanish ones in Spanish (with the English underneath).

use crate::scenes::Track;

/// XP to go from level `level` to the next.
pub fn step(level: u32) -> u32 {
    50 + 25 * level.saturating_sub(1)
}

/// Total XP needed to reach `level` (level 1 is free).
pub fn xp_for(level: u32) -> u32 {
    (1..level.max(1)).map(step).sum()
}

/// The level `xp` has reached.
pub fn level_of(xp: u32) -> u32 {
    let mut level = 1;
    let mut need = step(1);
    let mut left = xp;
    while left >= need {
        left -= need;
        level += 1;
        need = step(level);
    }
    level
}

/// (from level, title, English): Rust titles, from the Rust world.
const RUST: &[(u32, &str, &str)] = &[
    (1, "Hatchling", ""),
    (3, "Cargo Runner", ""),
    (5, "Borrower", ""),
    (7, "Pattern Matcher", ""),
    (10, "Crate Keeper", ""),
    (13, "Error Handler", ""),
    (16, "Trait Smith", ""),
    (20, "Lifetime Warden", ""),
    (25, "Thread Weaver", ""),
    (30, "Fearless Rustacean", ""),
];

/// Spanish titles, for Lupita (with the English).
const SPANISH: &[(u32, &str, &str)] = &[
    (1, "Principiante", "Beginner"),
    (3, "Aprendiz", "Apprentice"),
    (5, "Estudiante", "Student"),
    (7, "Exploradora", "Explorer"),
    (10, "Conversadora", "Conversationalist"),
    (13, "Viajera", "Traveller"),
    (16, "Lectora", "Reader"),
    (20, "Poeta", "Poet"),
    (25, "Maestra", "Master"),
    (30, "Bilingüe", "Bilingual"),
];

fn titles(track: Track) -> &'static [(u32, &'static str, &'static str)] {
    match track {
        Track::Rust => RUST,
        Track::Spanish => SPANISH,
    }
}

/// Where a track's XP stands: the level, its title, and progress to the next.
#[derive(Debug, Clone, PartialEq)]
pub struct Rank {
    pub level: u32,
    pub title: &'static str,
    /// The title in English ("" when the title already is).
    pub title_en: &'static str,
    /// XP earned within this level, and needed for the next.
    pub into: u32,
    pub need: u32,
}

impl Rank {
    pub fn of(track: Track, xp: u32) -> Rank {
        let level = level_of(xp);
        let &(_, title, title_en) = titles(track)
            .iter()
            .rev()
            .find(|t| t.0 <= level)
            .unwrap_or(&titles(track)[0]);
        Rank {
            level,
            title,
            title_en,
            into: xp - xp_for(level),
            need: step(level),
        }
    }

    /// 0..1 toward the next level.
    pub fn frac(&self) -> f32 {
        self.into as f32 / self.need as f32
    }

    /// True if reaching this level earns a new title.
    pub fn new_title(&self, track: Track) -> bool {
        titles(track).iter().any(|t| t.0 == self.level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_thresholds_agree() {
        assert_eq!(level_of(0), 1);
        assert_eq!(level_of(49), 1);
        assert_eq!(level_of(50), 2);
        assert_eq!(level_of(124), 2);
        assert_eq!(level_of(125), 3);
        for l in 1..40 {
            assert_eq!(level_of(xp_for(l)), l);
            assert_eq!(level_of(xp_for(l + 1) - 1), l);
        }
    }

    #[test]
    fn rank_progress_and_titles() {
        let r = Rank::of(Track::Rust, 60);
        assert_eq!((r.level, r.into, r.need, r.title), (2, 10, 75, "Hatchling"));
        let r = Rank::of(Track::Spanish, xp_for(5));
        assert_eq!((r.title, r.title_en, r.into), ("Estudiante", "Student", 0));
        assert!(r.new_title(Track::Spanish));
        assert!(!Rank::of(Track::Rust, xp_for(6)).new_title(Track::Rust));
        // Way past the last title: it sticks.
        assert_eq!(Rank::of(Track::Rust, 1_000_000).title, "Fearless Rustacean");
    }

    #[test]
    fn titles_are_ordered() {
        for t in [RUST, SPANISH] {
            assert_eq!(t[0].0, 1);
            assert!(t.windows(2).all(|w| w[0].0 < w[1].0));
        }
    }
}
