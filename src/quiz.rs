//! Quizzes: the short questions a bug asks when Ferris catches it. Two
//! kinds: predict a program's output, or spot why it doesn't compile.
//! Content lives in `content/quizzes/floorNN/*.toml`; `tests/puzzles.rs`
//! checks every answer against real rustc. Pure: no macroquad.

use crate::codex::book_key;
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuizKind {
    /// The code compiles and runs; `choices[answer]` is its stdout.
    Predict,
    /// The code fails to compile at `error_line`; the choices explain why.
    Spot,
}

impl QuizKind {
    pub fn label(self) -> &'static str {
        match self {
            QuizKind::Predict => "Predict the output",
            QuizKind::Spot => "Spot the error",
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quiz {
    /// Permanent id, `qNN-NNN-slug` (saves reference it).
    pub id: String,
    pub floor: u32,
    /// Rust Book section: the quiz only uses ideas up to here.
    pub book: String,
    #[serde(default)]
    pub concepts: Vec<String>,
    pub kind: QuizKind,
    pub question: String,
    pub code: String,
    /// 2 to 4 one-line answers.
    pub choices: Vec<String>,
    /// Index of the right choice.
    pub answer: usize,
    /// Shown after answering, right or wrong.
    pub explanation: String,
    /// Spot quizzes: the 1-based line rustc reports.
    #[serde(default)]
    pub error_line: Option<usize>,
}

impl Quiz {
    pub fn is_correct(&self, choice: usize) -> bool {
        choice == self.answer
    }
}

pub fn load_embedded() -> Result<Vec<Quiz>, String> {
    let mut files: Vec<_> = crate::content::files_under("content/quizzes/").collect();
    files.sort_by_key(|(path, _)| *path);
    files
        .into_iter()
        .map(|(path, text)| toml::from_str::<Quiz>(text).map_err(|e| format!("{path}: {e}")))
        .collect()
}

/// A quiz for a bug on `floor`, using only ideas up to Book section
/// `upto`, preferring ones not yet answered right. `seed` varies the pick.
pub fn pick<'a>(
    quizzes: &'a [Quiz],
    floor: u32,
    upto: &str,
    done: &HashSet<String>,
    seed: usize,
) -> Option<&'a Quiz> {
    let limit = book_key(upto);
    let fits: Vec<&Quiz> = quizzes
        .iter()
        .filter(|q| q.floor <= floor && book_key(&q.book) <= limit)
        .collect();
    let fresh: Vec<&Quiz> = fits
        .iter()
        .copied()
        .filter(|q| !done.contains(&q.id))
        .collect();
    let pool = if fresh.is_empty() { fits } else { fresh };
    if pool.is_empty() {
        return None;
    }
    Some(pool[seed % pool.len()])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiz(id: &str, floor: u32, book: &str) -> Quiz {
        Quiz {
            id: id.into(),
            floor,
            book: book.into(),
            concepts: vec![],
            kind: QuizKind::Predict,
            question: String::new(),
            code: String::new(),
            choices: vec!["a".into(), "b".into()],
            answer: 1,
            explanation: String::new(),
            error_line: None,
        }
    }

    #[test]
    fn picks_only_what_has_been_taught() {
        let qs = [
            quiz("a", 1, "3.1"),
            quiz("b", 1, "3.5"),
            quiz("c", 2, "4.1"),
        ];
        let done = HashSet::new();
        for seed in 0..5 {
            assert_eq!(pick(&qs, 1, "3.2", &done, seed).unwrap().id, "a");
        }
        assert!(pick(&qs, 1, "2", &done, 0).is_none());
        // Floor 2 bugs can ask floor 1 questions too.
        let ids: HashSet<_> = (0..6)
            .map(|s| pick(&qs, 2, "4.3", &done, s).unwrap().id.clone())
            .collect();
        assert_eq!(ids.len(), 3);
    }

    #[test]
    fn prefers_unanswered_quizzes() {
        let qs = [quiz("a", 1, "3.1"), quiz("b", 1, "3.1")];
        let done: HashSet<String> = ["a".to_string()].into();
        for seed in 0..4 {
            assert_eq!(pick(&qs, 1, "3.1", &done, seed).unwrap().id, "b");
        }
        let all: HashSet<String> = ["a".to_string(), "b".to_string()].into();
        assert!(
            pick(&qs, 1, "3.1", &all, 0).is_some(),
            "repeats once all are done"
        );
        assert!(qs[0].is_correct(1) && !qs[0].is_correct(0));
    }
}
