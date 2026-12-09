//! Content files embedded at build time (see `build.rs`). The game reads
//! puzzles and rooms from here, never from disk, so it runs the same on the
//! web and from any working directory. Content tests (`tests/puzzles.rs`)
//! check these match the files on disk.

include!(concat!(env!("OUT_DIR"), "/content.rs"));

/// The text of an embedded file, by its repo-relative path.
pub fn file(path: &str) -> Option<&'static str> {
    FILES.iter().find(|(p, _)| *p == path).map(|(_, t)| *t)
}

/// Embedded files whose path starts with `prefix`, in path order.
pub fn files_under(prefix: &str) -> impl Iterator<Item = (&'static str, &'static str)> {
    FILES
        .iter()
        .copied()
        .filter(move |(p, _)| p.starts_with(prefix))
}
