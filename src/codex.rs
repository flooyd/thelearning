//! Doc's encyclopedia ("the Codex"): one page per curriculum concept, from
//! `content/codex/*.toml`. Pure data and rules; the screen is
//! `scenes::codex`, Doc's look is `art::doc`.
//!
//! A page is **unlocked** when the player opens a terminal whose puzzle
//! lists its concept (they've *met* the idea), and **read** once viewed.
//! Both sets are saved. `tests/puzzles.rs` checks that every puzzle concept
//! has a page, that pages respect curriculum order, and that every example
//! compiles.

use crate::scenes::GameState;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The concept tag puzzles use in `concepts = [...]`. Permanent: saves
    /// reference it.
    pub id: String,
    pub title: String,
    /// Rust Book section, like puzzles. Must not exceed the earliest puzzle
    /// that uses the concept.
    pub book: String,
    /// One line, shown under the title.
    pub summary: String,
    /// Rich text (`code`, **bold**, blank line = paragraph).
    pub body: String,
    /// A complete program (has `main`) that compiles.
    pub example: String,
    /// Doc's one-liner about this page.
    #[serde(default)]
    pub doc_says: String,
}

/// All pages embedded in the binary, in file-name order (`CCSS_slug.toml`,
/// so Book order).
pub fn load_embedded() -> Result<Vec<Entry>, String> {
    let mut files: Vec<_> = crate::content::files_under("content/codex/").collect();
    files.sort_by_key(|(path, _)| *path);
    files
        .into_iter()
        .map(|(path, text)| toml::from_str::<Entry>(text).map_err(|e| format!("{path}: {e}")))
        .collect()
}

/// `"3.12"` → `[3, 12]`, for ordering sections numerically.
pub fn book_key(book: &str) -> Vec<u32> {
    book.split('.').filter_map(|n| n.parse().ok()).collect()
}

/// The Rust Book online, start to finish.
pub const BOOK_URL: &str = "https://doc.rust-lang.org/book/";

/// Book sections the game uses: (section, page slug, the Book's title).
const SECTIONS: [(&str, &str, &str); 32] = [
    ("1.1", "ch01-01-installation", "Installation"),
    ("1.2", "ch01-02-hello-world", "Hello, World!"),
    ("1.3", "ch01-03-hello-cargo", "Hello, Cargo!"),
    (
        "2",
        "ch02-00-guessing-game-tutorial",
        "Programming a Guessing Game",
    ),
    (
        "3.1",
        "ch03-01-variables-and-mutability",
        "Variables and Mutability",
    ),
    ("3.2", "ch03-02-data-types", "Data Types"),
    ("3.3", "ch03-03-how-functions-work", "Functions"),
    ("3.4", "ch03-04-comments", "Comments"),
    ("3.5", "ch03-05-control-flow", "Control Flow"),
    ("4.1", "ch04-01-what-is-ownership", "What Is Ownership?"),
    (
        "4.2",
        "ch04-02-references-and-borrowing",
        "References and Borrowing",
    ),
    ("4.3", "ch04-03-slices", "The Slice Type"),
    (
        "5.1",
        "ch05-01-defining-structs",
        "Defining and Instantiating Structs",
    ),
    (
        "5.2",
        "ch05-02-example-structs",
        "An Example Program Using Structs",
    ),
    ("5.3", "ch05-03-method-syntax", "Methods"),
    ("6.1", "ch06-01-defining-an-enum", "Defining an Enum"),
    ("6.2", "ch06-02-match", "The match Control Flow Construct"),
    (
        "6.3",
        "ch06-03-if-let",
        "Concise Control Flow with if let and let...else",
    ),
    ("7.1", "ch07-01-packages-and-crates", "Packages and Crates"),
    (
        "7.2",
        "ch07-02-defining-modules-to-control-scope-and-privacy",
        "Defining Modules to Control Scope and Privacy",
    ),
    (
        "7.3",
        "ch07-03-paths-for-referring-to-an-item-in-the-module-tree",
        "Paths for Referring to an Item in the Module Tree",
    ),
    (
        "7.4",
        "ch07-04-bringing-paths-into-scope-with-the-use-keyword",
        "Bringing Paths into Scope with the use Keyword",
    ),
    (
        "7.5",
        "ch07-05-separating-modules-into-different-files",
        "Separating Modules into Different Files",
    ),
    (
        "8.1",
        "ch08-01-vectors",
        "Storing Lists of Values with Vectors",
    ),
    (
        "8.2",
        "ch08-02-strings",
        "Storing UTF-8 Encoded Text with Strings",
    ),
    (
        "8.3",
        "ch08-03-hash-maps",
        "Storing Keys with Associated Values in Hash Maps",
    ),
    (
        "9.1",
        "ch09-01-unrecoverable-errors-with-panic",
        "Unrecoverable Errors with panic!",
    ),
    (
        "9.2",
        "ch09-02-recoverable-errors-with-result",
        "Recoverable Errors with Result",
    ),
    (
        "9.3",
        "ch09-03-to-panic-or-not-to-panic",
        "To panic! or Not to panic!",
    ),
    ("10.1", "ch10-01-syntax", "Generic Data Types"),
    ("10.2", "ch10-02-traits", "Traits: Defining Shared Behavior"),
    (
        "10.3",
        "ch10-03-lifetime-syntax",
        "Validating References with Lifetimes",
    ),
];

/// Chapter overview pages (each chapter's `chNN-00` page).
const CHAPTERS: [&str; 10] = [
    "ch01-00-getting-started",
    "ch02-00-guessing-game-tutorial",
    "ch03-00-common-programming-concepts",
    "ch04-00-understanding-ownership",
    "ch05-00-structs",
    "ch06-00-enums",
    "ch07-00-managing-growing-projects-with-packages-crates-and-modules",
    "ch08-00-common-collections",
    "ch09-00-error-handling",
    "ch10-00-generics",
];

fn section(book: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let book = if book == "2.0" { "2" } else { book };
    SECTIONS.iter().find(|s| s.0 == book)
}

/// The Rust Book online, at section `book` ("4.2"). `None` for sections
/// not mapped yet (`tests/puzzles.rs` checks every Codex page and puzzle
/// has one).
pub fn book_url(book: &str) -> Option<String> {
    section(book).map(|s| format!("{BOOK_URL}{}.html", s.1))
}

/// The Book's own title for section `book`, e.g. "References and Borrowing".
pub fn section_title(book: &str) -> Option<&'static str> {
    section(book).map(|s| s.2)
}

/// The overview page of Book chapter `ch` (1-based).
pub fn chapter_url(ch: u32) -> Option<String> {
    let slug = CHAPTERS.get((ch as usize).checked_sub(1)?)?;
    Some(format!("{BOOK_URL}{slug}.html"))
}

/// The Book sections the given puzzles teach, in Book order, no repeats.
pub fn sections_of<'a>(gs: &GameState, puzzles: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for id in puzzles {
        if let Some(p) = gs.puzzles.get(id)
            && !out.contains(&p.book)
        {
            out.push(p.book.clone());
        }
    }
    out.sort_by_key(|b| book_key(b));
    out
}

/// A page is **mastered** once a puzzle using its idea was solved without
/// revealing any hints. Returns that puzzle's title.
pub fn mastered_by<'a>(gs: &'a GameState, id: &str) -> Option<&'a str> {
    let mut by: Vec<_> = gs
        .puzzles
        .values()
        .filter(|p| p.concepts.iter().any(|c| c == id) && gs.clean.contains(&p.id))
        .collect();
    by.sort_by(|a, b| a.id.cmp(&b.id));
    by.first().map(|p| p.title.as_str())
}

/// Ids of every mastered page.
pub fn mastered(gs: &GameState) -> std::collections::HashSet<String> {
    gs.codex
        .iter()
        .filter(|e| mastered_by(gs, &e.id).is_some())
        .map(|e| e.id.clone())
        .collect()
}

pub fn chapter(book: &str) -> u32 {
    book_key(book).first().copied().unwrap_or(0)
}

/// Short Rust Book chapter titles (2024 edition), for headings.
pub fn chapter_name(ch: u32) -> &'static str {
    const NAMES: [&str; 21] = [
        "Getting Started",
        "Guessing Game",
        "Common Concepts",
        "Ownership",
        "Structs",
        "Enums & Matching",
        "Packages & Modules",
        "Collections",
        "Error Handling",
        "Generics & Traits",
        "Testing",
        "An I/O Project",
        "Iterators & Closures",
        "Cargo",
        "Smart Pointers",
        "Concurrency",
        "Async",
        "OOP Features",
        "Patterns",
        "Advanced Features",
        "Web Server",
    ];
    NAMES
        .get(ch.wrapping_sub(1) as usize)
        .copied()
        .unwrap_or("Other")
}

/// Unlock the pages for `puzzle_id`'s concepts. Returns the newly unlocked
/// page ids (and marks the save dirty if there are any).
pub fn unlock_for_puzzle(gs: &mut GameState, puzzle_id: &str) -> Vec<String> {
    let Some(p) = gs.puzzles.get(puzzle_id) else {
        return Vec::new();
    };
    let fresh: Vec<String> = p
        .concepts
        .iter()
        .filter(|c| gs.codex.iter().any(|e| &e.id == *c) && !gs.codex_unlocked.contains(*c))
        .cloned()
        .collect();
    if !fresh.is_empty() {
        gs.codex_unlocked.extend(fresh.iter().cloned());
        gs.save.dirty = true;
    }
    fresh
}

/// Pages unlocked but not yet read, in Codex order.
pub fn unread(gs: &GameState) -> Vec<&Entry> {
    gs.codex
        .iter()
        .filter(|e| gs.codex_unlocked.contains(&e.id) && !gs.codex_read.contains(&e.id))
        .collect()
}

pub fn entry<'a>(gs: &'a GameState, id: &str) -> Option<&'a Entry> {
    gs.codex.iter().find(|e| e.id == id)
}

/// `["a", "b", "c"]` → `"a, b and c"`.
pub fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_pages_parse_in_book_order() {
        let pages = load_embedded().unwrap();
        assert!(!pages.is_empty());
        for w in pages.windows(2) {
            assert!(
                book_key(&w[0].book) <= book_key(&w[1].book),
                "{} (§{}) is filed after {} (§{})",
                w[1].id,
                w[1].book,
                w[0].id,
                w[0].book
            );
        }
    }

    #[test]
    fn helpers() {
        assert_eq!(book_key("3.12"), vec![3, 12]);
        assert!(book_key("3.2") < book_key("3.12"));
        assert_eq!(chapter_name(1), "Getting Started");
        assert_eq!(chapter_name(0), "Other");
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(join_and(&s(&["a"])), "a");
        assert_eq!(join_and(&s(&["a", "b", "c"])), "a, b and c");
    }

    #[test]
    fn book_links() {
        assert_eq!(
            book_url("4.2").as_deref(),
            Some("https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html")
        );
        assert_eq!(book_url("2.0"), book_url("2"));
        assert_eq!(book_url("99.1"), None);
        assert_eq!(
            section_title("6.2"),
            Some("The match Control Flow Construct")
        );
        assert_eq!(
            chapter_url(5).as_deref(),
            Some("https://doc.rust-lang.org/book/ch05-00-structs.html")
        );
        assert_eq!(chapter_url(0), None);
        assert_eq!(chapter_url(11), None);
    }
}
