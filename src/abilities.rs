//! Ferris's abilities. Each is learned by solving the puzzle that teaches
//! its Rust idea, so it needs no save data: it's derived from `solved`.
//! Abilities open optional areas (bars and seals) holding treasure.

use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ability {
    /// Press C: leave a clone of Ferris that holds pressure plates.
    Clone,
    /// E at a pedestal: borrow its relic, which opens golden seals. The
    /// borrow ends when it's returned, or when Ferris leaves the room.
    Borrow,
}

pub struct Info {
    pub ability: Ability,
    pub name: &'static str,
    /// Solving this puzzle teaches the ability.
    pub puzzle: &'static str,
    /// Banner subtitle: how to use it.
    pub how: &'static str,
    /// What Doc says when Ferris learns it.
    pub doc: &'static str,
}

pub const ALL: [Info; 2] = [
    Info {
        ability: Ability::Clone,
        name: "Clone",
        puzzle: "f02-002-twin-keys",
        how: "Press C to leave a clone of yourself. It holds pressure plates.",
        doc: "New ability: **Clone**! Press **C** and a copy of you stays put. Copies can stand on plates...",
    },
    Info {
        ability: Ability::Borrow,
        name: "Borrow",
        puzzle: "f02-005-borrowed-lantern",
        how: "Borrow a relic from its pedestal: golden seals open for it.",
        doc: "New ability: **Borrow**! You can borrow relics from pedestals. Just remember: a borrow has to end.",
    },
];

pub fn info(a: Ability) -> &'static Info {
    ALL.iter()
        .find(|i| i.ability == a)
        .expect("every ability has info")
}

pub fn has(solved: &HashSet<String>, a: Ability) -> bool {
    solved.contains(info(a).puzzle)
}

/// The ability that solving `puzzle` teaches, if any.
pub fn taught_by(puzzle: &str) -> Option<&'static Info> {
    ALL.iter().find(|i| i.puzzle == puzzle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learned_by_solving_their_puzzle() {
        let mut solved = HashSet::new();
        assert!(!has(&solved, Ability::Clone));
        solved.insert("f02-002-twin-keys".to_string());
        assert!(has(&solved, Ability::Clone));
        assert!(!has(&solved, Ability::Borrow));
        assert_eq!(
            taught_by("f02-005-borrowed-lantern").map(|i| i.ability),
            Some(Ability::Borrow)
        );
        assert!(taught_by("f02-001-moved-key").is_none());
    }
}
