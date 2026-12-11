---
name: add-puzzle
description: Use when creating, editing, reviewing or auditing puzzles for The Learning of Rust (content/puzzles/**/*.toml), including Rust Book lessons, DSA problems, boss stages, hints and hidden tests. Covers the TOML schema, curriculum-order rules, pedagogy guidelines and validation.
---

# Add a puzzle

Puzzles are the game. A good one teaches **one idea** from **one Rust Book
section**, uses the real compiler as the teacher, and feels like part of the
dungeon.

## 1. Place it in the curriculum

1. Open `docs/CURRICULUM.md` and find the floor and Book section. Note the
   puzzle ideas listed there.
2. List existing puzzles for that floor: `ls content/puzzles/floorNN/`.
   Read 1 or 2 of them so you match tone and difficulty.
3. **Concept ceiling:** the starter, solution and hidden tests may only use
   features from Book sections ≤ `book`. Examples of violations:
   - `Vec`, `String` methods beyond `from`/`len`/`push_str` before 8.x
   - `.iter().map()` before 13.2
   - `impl Trait`/generics before 10.x
   - `?` before 9.2
   - closures before 13.1
   - `Option`/`match` before 6.x
   Hidden tests count too: use plain `assert_eq!` on simple values.
   If a puzzle needs a later feature, either rewrite it or move it later.
   Traps that bit earlier floors (see ROADMAP Log):
   - ch ≤ 8: no closures anywhere, including hidden tests. Take `&Vec<T>`
     parameters as the Book's 8.x examples do.
   - ch 9: no `collect`, no `map_err`; compare errors with `match` in
     tests unless the starter derives `PartialEq`.
   - before 11.x: no `#[should_panic]` in hidden tests.
   - Floor-wide rules go in every puzzle's `forbid` (floor 5 forbids
     `unwrap(`, `expect(` and `panic!`).

## 2. Write the TOML

File: `content/puzzles/floorNN/NNN_slug.toml`, where NNN is the order within
the floor. Schema (`src/puzzle/mod.rs` is the source of truth; unknown fields
are rejected):

```toml
id = "f02-004-borrowed-lantern"  # fNN-NNN-slug. PERMANENT: save files use it
title = "The Borrowed Lantern"   # short, in-world
floor = 2
book = "4.2"                     # Rust Book section taught (chapter 1..=21)
concepts = ["references", "borrowing"]   # kebab-case tags = Codex page ids
difficulty = 2                   # 1..=5 (5 = boss stage)
xp = 20                          # 10 trivial, 15-25 normal, 30-50 hard, 100 boss
prompt = """
In-world framing in 1-2 sentences.

What to do, precisely. Name the function/output required.
"""
starter = """..."""   # MUST fail the check (validated)
solution = """..."""  # MUST pass the check (validated)
hints = ["nudge", "stronger nudge", "near-answer"]   # cheapest first
lesson = """Why the answer works: 2-4 lines, links the idea to the Book."""

[check]
kind = "stdout"        # run main, compare trimmed stdout
expected = "..."
stdin = "50\nfifty\n"   # optional: what the player "types" (book >= 2)
args = ["needle", "haystack.txt"]   # optional: command-line args (book >= 12.1)
# or
kind = "tests"         # hidden #[test] fns, appended in `mod __hidden_tests { use super::*; ... }`
code = """
    #[test]
    fn descriptive_name() { assert_eq!(f(2), 4); }
"""
# or
kind = "compiles"      # "fix the compiler error" puzzles
# or (Book 11.1+): the PLAYER writes the tests
kind = "mutants"
subject = """fn is_even(n: u32) -> bool { n % 2 == 0 }"""   # exactly as in the starter
[[check.mutants]]
find = "== 0"            # replaced once inside `subject`
replace = "!= 0"
desc = "says odd numbers are even"   # shown if the player's tests miss it
```

Optional, any kind but `mutants`: `support = """mod rand { ... }"""` (top
level): hidden code compiled after the player's, e.g. a stand-in crate
(`f01-016` fakes `rand` with a fixed secret) or a tiny executor. Its
warnings are hidden; its errors are not, so keep it clean.

Optional, any kind: `forbid = ["clone("]` (top level, before `[check]`).
Rejects a solution containing the pattern, ignoring comments, strings and
whitespace. Use it when the lesson is "do it **without** X", and say so in
the prompt. Mind substrings: `forbid = ["match"]` also bans `rematch`.

## 3. Pedagogy rules

- **One new idea per puzzle.** Everything else in the starter should already
  be familiar to the player.
- **The compiler is the teacher.** For fix-it puzzles, the starter's error
  message should point at the lesson (E0382, E0502...). Run the starter and
  read the actual error before you ship it.
- **Starter code compiles, except in fix-it puzzles.** For implement-it
  puzzles use `todo!()` bodies, so the player starts from a "fails tests"
  state rather than a wall of errors.
- **Prefer `tests` over `stdout`** once functions exist (Book 3.3+). Hidden
  tests catch hard-coded answers. Include edge cases (0, empty, max, single
  element), and name tests so a failure tells the player what's wrong:
  `empty_vec_returns_none`, not `test3`.
- **Hints escalate:** (1) which concept or Book section, (2) which line or
  approach, (3) nearly the answer. Never paste the full solution.
- **Lesson = the "why".** Link the idea to the real-world reason Rust works
  this way.
- **Keep the prompt within 8 lines.** It's displayed in a side panel. If you
  need more, the puzzle is doing too much.
- **Flavor:** each floor has a theme (CURRICULUM.md). Name variables and
  framing after dungeon things (torches, keys, runes, levers), but keep
  identifiers clear.
- **DSA puzzles** state input constraints and expected complexity
  ("O(n) please: the vault has a million coins"). Include one large-input test
  when complexity matters; it will time out (5 s) if the solution is
  quadratic.
- **Single file, std only.** There are no external crates. For `rand`-like
  needs, use fixed values (or `support` code once it exists; see ROADMAP).
- **Latin-1 text only** in prompts, hints and lessons: "√", "→" and emoji
  render as boxes (a content test rejects them). Use `sqrt`, `->`, `»`.

## 4. Validate (required)

```sh
export PATH=$HOME/.cargo/bin:$PATH
TLOR_PUZZLE=f02-004 cargo test --test puzzles -- --nocapture   # just yours
cargo test --test puzzles                                       # everything
```

This checks that the TOML parses, ids are unique, the id prefix matches the
floor, difficulty is 1..=5 and `book` is well formed, that the **solution
passes**, and that the **starter fails**.

Also run the starter by hand and read the error the player will see:

```sh
mkdir -p /tmp/p && cat > /tmp/p/main.rs <<'EOF'
<starter here>
EOF
rustc --edition 2024 /tmp/p/main.rs -o /tmp/p/out
```

(Use the scratchpad dir rather than /tmp if your session gives you one.)

## 4b. Codex pages for new concepts

Every concept tag needs a page in `content/codex/` (Doc's encyclopedia), or
`tests/puzzles.rs` fails. Reuse an existing tag when the idea is the same.
For a new one, add `content/codex/CCSS_slug.toml` (CC = Book chapter, SS =
a running number, so files sort in Book order; within a chapter they must
sort by section, so an 8.1 DSA page comes before 8.2's pages):

```toml
id = "references"            # = the concept tag; permanent (saves use it)
title = "References"
book = "4.2"                 # ≤ the earliest puzzle using it
summary = "Borrow a value without taking it."   # one line
body = """
Rich text: `code`, **bold**, blank line = new paragraph. 3 short
paragraphs. Same curriculum rule as puzzles: nothing past `book`.
"""
example = """
fn main() {
    // a complete program; must compile and run with NO warnings
}
"""
doc_says = "Doc's one-liner: a tip or a warning, friendly, < 90 chars."
```

Check it on screen: `TLOR_SCENE=codex TLOR_CODEX=<id>` (verify-game). The
page must fit or scroll cleanly; the example box shouldn't need scrolling
on its own.

## 4c. Boss stages

A boss (`content/bosses/fNN_name.toml`, schema in `src/boss.rs`) is a list
of ordinary puzzles fought in one terminal, in order. Stage puzzles:
- ids `fNN-1NN-slug` (101, 102...), files in the floor's folder, with
  difficulty 4 to 5 and the usual validation. They are **not** put in
  `[terminals]`: the boss places them (the room test knows).
- Each stage adds one twist to the floor's ideas; the last combines them.
  Give the final stage the helpers from earlier stages already written in
  its starter, so it's about composing, not retyping.
- The boss file has a `taunt` per stage plus `[lines]` (compile_error,
  wrong, hit lists; one defeat line). Keep lines short (they're in a 236px
  bubble) and in character; mock the attempt, never the player's ability to
  learn.
Check with `TLOR_SCENE=boss TLOR_STAGE=n` and `boss-hit` (verify-game).

## 4d. Bug quizzes

Quick checks, asked by roaming bugs: `content/quizzes/floorNN/NNN_slug.toml`
(schema: `src/quiz.rs`). Ids `qNN-NNN-slug`, permanent.
- `kind = "predict"`: "What does this print?". The code must compile and
  run, and its trimmed stdout must equal `choices[answer]` exactly. Keep the
  output on **one line** (use `print!` then `println!`).
- `kind = "spot"`: "Why won't this compile?". The code must fail, with
  rustc's first error on `error_line` (1-based). Choices explain the cause;
  the right one names the real rule.
- 2 to 4 one-line choices (the overlay shuffles them). Wrong choices are
  the mistakes learners actually make, not jokes. `explanation` is 1-2
  sentences of *why*, and names the error code for spot quizzes.
- Same curriculum ceiling as puzzles (`book`); concepts need Codex pages.
`cargo test --test puzzles quizzes` checks all of this with real rustc.
Look at it: `TLOR_SCENE=quiz TLOR_QUIZ=<id>` (and `quiz-wrong`).

## 5. Wire it into the world

A puzzle only appears in-game if a room's `[terminals]` table references
it (see the `add-room` skill). Then update the "(in progress: N puzzles)"
count in CURRICULUM.md.

## Auditing existing puzzles

When asked to review content, check every puzzle for: concept-ceiling
violations (section 1), whether the starter error message actually teaches,
hard-codable tests, missing edge cases, hints that give the answer away, and
prompts over 8 lines. Report the problems per puzzle id.
