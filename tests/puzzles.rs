//! Content validation: every puzzle must load, have a unique id, a solution
//! that passes and a starter that fails. Needs `rustc` installed.
//!
//! Run just this: `cargo test --test puzzles -- --nocapture`
//! Run one puzzle: `TLOR_PUZZLE=f01-002 cargo test --test puzzles -- --nocapture`

use std::collections::HashSet;
use std::path::Path;
use the_learning_of_rust::compiler::{run_blocking, rustc_version};
use the_learning_of_rust::puzzle::{Check, Verdict, load_dir};

#[test]
fn all_puzzles_are_valid() {
    assert!(
        rustc_version().is_some(),
        "rustc not found; puzzle validation needs a Rust toolchain"
    );
    let puzzles = load_dir(Path::new("content/puzzles")).expect("puzzles should parse");
    assert!(!puzzles.is_empty());

    let filter = std::env::var("TLOR_PUZZLE").ok();
    let mut ids = HashSet::new();
    let mut failures = Vec::new();

    for p in &puzzles {
        assert!(ids.insert(p.id.clone()), "duplicate puzzle id {}", p.id);
        let prefix = format!("f{:02}-", p.floor);
        if !p.id.starts_with(&prefix) {
            failures.push(format!("{}: id must start with {prefix}", p.id));
        }
        if !(1..=5).contains(&p.difficulty) {
            failures.push(format!("{}: difficulty must be 1..=5", p.id));
        }
        // `book` = Rust Book section, e.g. "4" or "4.2". Chapters 1..=21.
        let chapter = p.book.split('.').next().and_then(|c| c.parse::<u32>().ok());
        let well_formed = p.book.split('.').all(|n| n.parse::<u32>().is_ok());
        if !well_formed || !chapter.is_some_and(|c| (1..=21).contains(&c)) {
            failures.push(format!(
                "{}: book = {:?} is not a Rust Book section like \"4.2\"",
                p.id, p.book
            ));
        }
        // Curriculum order for run inputs: reading stdin is Book 2,
        // command-line args are Book 12.1.
        if let Check::Stdout { stdin, args, .. } = &p.check {
            if stdin.is_some() && chapter.is_some_and(|c| c < 2) {
                failures.push(format!("{}: stdin needs book >= 2", p.id));
            }
            if !args.is_empty() && chapter.is_some_and(|c| c < 12) {
                failures.push(format!("{}: args need book >= 12.1", p.id));
            }
        }
        if p.support.is_some() && matches!(p.check, Check::Mutants { .. }) {
            failures.push(format!("{}: support code can't be used with mutants", p.id));
        }
        if filter.as_deref().is_some_and(|f| !p.id.starts_with(f)) {
            continue;
        }

        let sol = p.grade(&p.solution, &run_blocking(&p.request(&p.solution)));
        if sol != Verdict::Pass {
            failures.push(format!("{}: solution does not pass: {sol:?}", p.id));
        }
        let start = p.grade(&p.starter, &run_blocking(&p.request(&p.starter)));
        if start == Verdict::Pass {
            failures.push(format!("{}: starter already passes", p.id));
        }
        println!("checked {}", p.id);
    }
    assert!(
        failures.is_empty(),
        "puzzle problems:\n{}",
        failures.join("\n")
    );
}

#[test]
fn every_room_terminal_references_a_real_puzzle() {
    let puzzles = load_dir(Path::new("content/puzzles")).expect("puzzles should parse");
    let mut ids: HashSet<_> = puzzles.iter().map(|p| p.id.clone()).collect();
    // Spanish rooms' stations are lessons.
    ids.extend(
        the_learning_of_rust::spanish::load_lessons()
            .unwrap()
            .into_iter()
            .map(|l| l.id),
    );
    let mut problems = Vec::new();
    for entry in std::fs::read_dir("content/floors").expect("content/floors exists") {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        match the_learning_of_rust::world::Room::parse(&text) {
            Err(e) => problems.push(e),
            Ok(room) => {
                for t in &room.terminals {
                    if !ids.contains(&t.puzzle_id) {
                        problems.push(format!(
                            "{}: unknown puzzle id {}",
                            path.display(),
                            t.puzzle_id
                        ));
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "room problems:\n{}",
        problems.join("\n")
    );
}

/// The game reads content embedded at build time (`build.rs`); it must be
/// exactly what's on disk.
#[test]
fn embedded_content_matches_disk() {
    use the_learning_of_rust::content::FILES;
    let mut on_disk = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, out);
            } else if p.extension().is_some_and(|x| x == "toml") {
                out.push(p.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    walk(Path::new("content"), &mut on_disk);
    on_disk.sort();
    let embedded: Vec<String> = FILES.iter().map(|(p, _)| p.to_string()).collect();
    assert_eq!(embedded, on_disk, "content files embedded != on disk");
    for (path, text) in FILES {
        assert_eq!(
            *text,
            std::fs::read_to_string(path).unwrap(),
            "{path} is stale"
        );
    }
}

/// Doc's Codex: every puzzle concept has a page, no page comes later in the
/// Book than the first puzzle that uses it, and every example compiles and
/// runs without warnings.
#[test]
fn codex_covers_every_concept_and_examples_compile() {
    use the_learning_of_rust::codex::{self, book_key};
    use the_learning_of_rust::compiler::{Level, RunRequest};
    let pages = codex::load_embedded().expect("codex pages should parse");
    let puzzles = load_dir(Path::new("content/puzzles")).expect("puzzles should parse");
    let mut problems = Vec::new();
    let mut ids = HashSet::new();
    for e in &pages {
        if !ids.insert(e.id.as_str()) {
            problems.push(format!("duplicate codex page {}", e.id));
        }
        let first_use = puzzles
            .iter()
            .filter(|p| p.concepts.contains(&e.id))
            .map(|p| book_key(&p.book))
            .min();
        if let Some(first) = first_use
            && book_key(&e.book) > first
        {
            problems.push(format!(
                "codex {} is §{} but a puzzle uses it earlier (§{:?})",
                e.id, e.book, first
            ));
        }
        let out = run_blocking(&RunRequest::new(e.example.clone()));
        let noisy: Vec<_> = out
            .diagnostics
            .iter()
            .filter(|d| matches!(d.level, Level::Error | Level::Warning))
            .map(|d| d.message.clone())
            .collect();
        if !out.compiled || !out.run_success || !noisy.is_empty() {
            problems.push(format!(
                "codex {}: example must compile and run cleanly: {noisy:?} {}",
                e.id, out.stderr
            ));
        }
    }
    for p in &puzzles {
        for c in &p.concepts {
            if !ids.contains(c.as_str()) {
                problems.push(format!(
                    "{}: concept {c:?} has no codex page (content/codex/)",
                    p.id
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "codex problems:\n{}",
        problems.join("\n")
    );
}

/// Rooms chain through their doors (`next`) from the first room of each
/// track, every room is reachable, and every puzzle and lesson has exactly
/// one station (boss stages count as the boss's).
#[test]
fn rooms_chain_and_every_puzzle_is_placed() {
    use std::collections::HashMap;
    use the_learning_of_rust::world::{FIRST_ROOM, Room};
    let mut rooms = HashMap::new();
    for entry in std::fs::read_dir("content/floors").unwrap() {
        let path = entry.unwrap().path();
        let room = Room::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let id = room.id.clone();
        assert!(
            rooms.insert(id.clone(), room).is_none(),
            "duplicate room id {id}"
        );
    }
    let mut seen = HashSet::new();
    for first in [FIRST_ROOM, the_learning_of_rust::spanish::FIRST_ROOM] {
        // The main path through `next`, and side rooms through `[exits]`.
        let mut todo = vec![first.to_string()];
        while let Some(id) = todo.pop() {
            let room = rooms
                .get(&id)
                .unwrap_or_else(|| panic!("`next` or an exit points at missing room {id:?}"));
            assert!(
                seen.insert(id.clone()),
                "room {id} is reached twice (loop, or two parents)"
            );
            assert_eq!(
                id.starts_with("es"),
                first.starts_with("es"),
                "room {id} is on the wrong track"
            );
            assert_eq!(
                room.back.is_some(),
                id != first,
                "room {id}: every room but a track's first needs one way back '<'"
            );
            todo.extend(room.next.clone());
            todo.extend(room.exits.iter().map(|e| e.to.clone()));
        }
    }
    let unreachable: Vec<_> = rooms.keys().filter(|id| !seen.contains(*id)).collect();
    assert!(
        unreachable.is_empty(),
        "rooms not reachable from either track's first room: {unreachable:?}"
    );

    let bosses = the_learning_of_rust::boss::load_embedded().expect("bosses should parse");
    let mut placed: HashMap<String, usize> = HashMap::new();
    let mut bosses_placed = HashSet::new();
    for room in rooms.values() {
        for t in &room.terminals {
            *placed.entry(t.puzzle_id.clone()).or_default() += 1;
        }
        if let Some(spot) = &room.boss {
            let b = bosses
                .iter()
                .find(|b| b.id == spot.boss_id)
                .unwrap_or_else(|| panic!("room {} has unknown boss {}", room.id, spot.boss_id));
            assert!(
                bosses_placed.insert(b.id.clone()),
                "boss {} placed twice",
                b.id
            );
            // A boss's stages are played at the boss: they count as placed.
            for st in &b.stages {
                *placed.entry(st.puzzle.clone()).or_default() += 1;
            }
        }
    }
    for b in &bosses {
        assert!(
            bosses_placed.contains(&b.id),
            "boss {} isn't in any room",
            b.id
        );
    }
    let puzzles = load_dir(Path::new("content/puzzles")).unwrap();
    let lessons = the_learning_of_rust::spanish::load_lessons().unwrap();
    let all = puzzles
        .iter()
        .map(|p| &p.id)
        .chain(lessons.iter().map(|l| &l.id));
    let mut known = HashSet::new();
    for id in all {
        known.insert(id.clone());
        assert_eq!(
            placed.get(id),
            Some(&1),
            "{id} must be in exactly one station"
        );
    }
    for id in placed.keys() {
        assert!(
            known.contains(id),
            "station or boss stage {id} doesn't exist"
        );
    }
}

/// Every room can be walked: from the spawn (all gates open) you reach a
/// tile beside every terminal, chest and the boss, and every door and passage.
#[test]
fn rooms_are_walkable() {
    use the_learning_of_rust::world::{Gates, Room, Tile};
    for entry in std::fs::read_dir("content/floors").unwrap() {
        let path = entry.unwrap().path();
        let room = Room::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
        let walk = |t: Tile| !t.solid(Gates::OPEN);
        let mut seen = HashSet::from([room.spawn]);
        let mut todo = vec![room.spawn];
        while let Some((x, y)) = todo.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (x + dx, y + dy);
                if walk(room.tile(n.0, n.1)) && seen.insert(n) {
                    todo.push(n);
                }
            }
        }
        let near = |(x, y): (i32, i32)| {
            [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(dx, dy)| seen.contains(&(x + dx, y + dy)))
        };
        let mut things: Vec<(&str, (i32, i32))> = Vec::new();
        things.extend(room.terminals.iter().map(|t| ("terminal", (t.gx, t.gy))));
        things.extend(room.chests.iter().map(|&c| ("chest", c)));
        things.extend(room.exits.iter().map(|e| ("exit", (e.gx, e.gy))));
        things.extend(room.back.map(|b| ("way back", b)));
        things.extend(room.tiles_of(Tile::Door).map(|d| ("door", d)));
        things.extend(room.boss.as_ref().map(|b| ("boss", (b.gx, b.gy))));
        for (what, at) in things {
            assert!(
                near(at),
                "{}: the {what} at {at:?} can't be reached",
                room.id
            );
        }
    }
}

/// Spanish lessons and quizzes only use words taught by then (docs/SPANISH.md).
#[test]
fn spanish_uses_only_taught_words() {
    use the_learning_of_rust::spanish;
    let lessons = spanish::load_lessons().unwrap();
    let quizzes = spanish::load_quizzes().unwrap();
    let bad = spanish::untaught_words(&lessons, &quizzes);
    let list: Vec<String> = bad.iter().map(|(id, w)| format!("{id}: {w}")).collect();
    assert!(
        bad.is_empty(),
        "used before they're taught (teach them in `words`, or earlier):\n{}",
        list.join("\n")
    );
}

/// The fonts are Latin subsets: text outside Latin-1 (plus General
/// Punctuation: dashes, quotes, ellipsis) renders as empty boxes.
#[test]
fn content_only_uses_characters_the_fonts_have() {
    use the_learning_of_rust::content::FILES;
    let mut bad = Vec::new();
    for (path, text) in FILES {
        for (n, line) in text.lines().enumerate() {
            if line.trim_start().starts_with('#') {
                continue; // TOML comments aren't shown
            }
            for c in line.chars() {
                let ok = (c as u32) <= 0xFF || (0x2000..=0x206F).contains(&(c as u32));
                if !ok {
                    bad.push(format!("{path}:{}: {c:?}", n + 1));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "characters the fonts can't draw:\n{}",
        bad.join("\n")
    );
}

/// Every quiz is right: a "predict" quiz's code runs and prints exactly its
/// answer; a "spot" quiz's code fails with its first error on `error_line`.
/// Concepts have Codex pages, and ids are unique and well formed.
#[test]
fn quizzes_are_correct() {
    use the_learning_of_rust::codex;
    use the_learning_of_rust::compiler::{Level, RunRequest};
    use the_learning_of_rust::quiz::{self, QuizKind};
    let quizzes = quiz::load_embedded().expect("quizzes should parse");
    let pages: HashSet<String> = codex::load_embedded()
        .expect("codex should parse")
        .into_iter()
        .map(|e| e.id)
        .collect();
    assert!(!quizzes.is_empty());
    let mut ids = HashSet::new();
    let mut problems = Vec::new();
    for q in &quizzes {
        let mut bad = |m: String| problems.push(format!("{}: {m}", q.id));
        if !ids.insert(q.id.clone()) {
            bad("duplicate id".into());
        }
        if !q.id.starts_with(&format!("q{:02}-", q.floor)) {
            bad(format!("id must start with q{:02}-", q.floor));
        }
        if !(2..=4).contains(&q.choices.len()) || q.answer >= q.choices.len() {
            bad("needs 2 to 4 choices and `answer` among them".into());
        }
        if q.choices.iter().any(|c| c.contains('\n')) {
            bad("choices must be one line".into());
        }
        for c in &q.concepts {
            if !pages.contains(c) {
                bad(format!("concept {c:?} has no codex page"));
            }
        }
        let out = run_blocking(&RunRequest::new(q.code.clone()));
        match q.kind {
            QuizKind::Predict => {
                let printed = out.stdout.trim();
                let expected = q.choices.get(q.answer).map_or("", |c| c.trim());
                if !out.compiled || !out.run_success {
                    bad(format!("code must compile and run: {}", out.stderr));
                } else if printed != expected {
                    bad(format!("prints {printed:?}, answer says {expected:?}"));
                }
                if q.error_line.is_some() {
                    bad("`error_line` is only for spot quizzes".into());
                }
            }
            QuizKind::Spot => {
                let first = out.diagnostics.iter().find(|d| d.level == Level::Error);
                let line = first.and_then(|d| d.line);
                if out.compiled {
                    bad("code must fail to compile".into());
                } else if q.error_line.is_none() || line != q.error_line {
                    bad(format!(
                        "first error is on line {line:?} ({:?}), `error_line` says {:?}",
                        first.map(|d| &d.message),
                        q.error_line
                    ));
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "quiz problems:\n{}",
        problems.join("\n")
    );
}

/// Every Codex page and puzzle links to its section of the Rust Book
/// online (the Codex's B key, the "Read first" card, F4 in a terminal).
#[test]
fn codex_pages_link_to_the_book() {
    use the_learning_of_rust::codex;
    let mut missing: Vec<String> = codex::load_embedded()
        .expect("codex should parse")
        .iter()
        .filter(|e| codex::book_url(&e.book).is_none() || codex::section_title(&e.book).is_none())
        .map(|e| format!("{} (§{})", e.id, e.book))
        .collect();
    for p in load_dir(Path::new("content/puzzles")).expect("puzzles should parse") {
        let ch = codex::chapter(&p.book);
        if codex::book_url(&p.book).is_none() || codex::chapter_url(ch).is_none() {
            missing.push(format!("{} (§{})", p.id, p.book));
        }
    }
    assert!(
        missing.is_empty(),
        "add these Book sections to codex::book_url: {}",
        missing.join(", ")
    );
}

/// The `mutants` check end to end with the real rustc: weak tests let a
/// mutant survive, strong tests kill them all, and the player's own test
/// names and line numbers come through untouched.
#[test]
fn mutants_check_runs_for_real() {
    let p: the_learning_of_rust::puzzle::Puzzle = toml::from_str(
        r#"
id = "t-mutants"
title = "t"
floor = 1
book = "11.1"
concepts = []
difficulty = 1
prompt = ""
starter = ""
solution = ""
[check]
kind = "mutants"
subject = "fn is_even(n: u32) -> bool {\n    n % 2 == 0\n}"
[[check.mutants]]
find = "== 0"
replace = "!= 0"
desc = "says odd numbers are even"
[[check.mutants]]
find = "n % 2 == 0"
replace = "n < 100"
desc = "says every small number is even"
"#,
    )
    .unwrap();
    let subject = "fn is_even(n: u32) -> bool {\n    n % 2 == 0\n}\n";
    let weak = format!(
        "{subject}\n#[cfg(test)]\nmod tests {{\n    use super::*;\n    #[test]\n    fn four() {{ assert!(is_even(4)); }}\n}}\n"
    );
    let strong = format!(
        "{subject}\n#[cfg(test)]\nmod tests {{\n    use super::*;\n    #[test]\n    fn four() {{ assert!(is_even(4)); }}\n    #[test]\n    fn three() {{ assert!(!is_even(3)); }}\n}}\n"
    );
    let broken = format!("{subject}\nfn oops() -> u32 {{ \"x\" }}\n");

    let run = |src: &str| {
        let o = run_blocking(&p.request(src));
        (p.grade(src, &o), p.present(o, src))
    };
    let (v, o) = run(&weak);
    assert!(
        matches!(&v, Verdict::Fail(m) if m.contains("every small number") && !m.contains("odd numbers")),
        "{v:?} {o:?}"
    );
    assert_eq!(o.tests, vec![("tests::four".to_string(), true)]);
    assert!(
        !o.stderr.contains("__m"),
        "mutant noise leaked: {}",
        o.stderr
    );
    let (v, o) = run(&strong);
    assert_eq!(v, Verdict::Pass, "{o:?}");
    assert_eq!(o.tests.len(), 2);
    let (v, o) = run(&broken);
    assert!(matches!(v, Verdict::Fail(_)));
    let lines: Vec<_> = o.errors().filter_map(|d| d.line).collect();
    assert_eq!(lines, vec![5], "errors point at the player's line: {o:?}");
}
