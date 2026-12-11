<div align="center">

<img src="docs/screenshots/title.png" alt="The Learning of Rust: title screen with Ferris, Doc, Lupita and Tilde" width="820">

# The Learning of Rust <sub><sup>(& Spanish)</sup></sub>

**A cozy dungeon crawler where every locked door is a real Rust puzzle,<br>compiled by your own `rustc`, in the order of The Rust Book.**

[![Rust 2024](https://img.shields.io/badge/Rust-2024_edition-F74C00?logo=rust&logoColor=white)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![macroquad](https://img.shields.io/badge/engine-macroquad_0.4-4FD1C5)](https://github.com/not-fl3/macroquad)
[![WebAssembly](https://img.shields.io/badge/plays_in-the_browser-654FF0?logo=webassembly&logoColor=white)](docs/WEB.md)
[![MIT license](https://img.shields.io/badge/license-MIT-F2E8DA)](LICENSE)
[![Art & audio](https://img.shields.io/badge/art_%26_audio-100%25_procedural-7CE38B)](#how-its-made)

[Play](#play) · [What's inside](#whats-inside) · [The curriculum](#the-curriculum) · [Controls](#controls) · [How it's made](#how-its-made) · [Contributing](#contributing) · [License](#license)

</div>

---

Ferris wakes up at the bottom of a dungeon. The only way out is up, one floor at
a time, and every door is sealed by a terminal that only opens for working
Rust. No pseudo-code, no multiple choice: you write real programs, your real
compiler judges them, and hidden tests make sure they actually work.

The floors follow **[The Rust Book](https://doc.rust-lang.org/book/)** chapter
by chapter. Each puzzle cites its section, never needs anything the Book
hasn't taught yet, and brings in the **data structures and algorithms** that
chapter makes possible. Reach the surface and you've worked through the Book
*and* a solid DSA foundation.

Pick **Español** on the title screen instead and you play as **Lupita**, with
her sidekick **Tilde**, through a second campaign of Spanish lessons,
flashcards and talking bosses.

<table>
  <tr>
    <td><img src="docs/screenshots/explore.png" alt="Ferris and Doc in the Archives, a library-themed floor with bookshelves, candles, terminals and a roaming bug"></td>
    <td><img src="docs/screenshots/code-assist.png" alt="The puzzle terminal: Rust code with a hover card showing a variable's inferred type"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Explore.</b> Every glowing terminal is a puzzle; bugs ask quick quizzes.</sub></td>
    <td align="center"><sub><b>Write real Rust.</b> A proper editor with hover cards and go to definition.</sub></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/solved.png" alt="A solved puzzle: green border, passing tests and a 'why it works' card"></td>
    <td><img src="docs/screenshots/boss.png" alt="The Borrow Checker, a hooded archivist boss, blocking the door"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Learn why.</b> Every solve ends with the idea behind it and a link to the Book.</sub></td>
    <td align="center"><sub><b>Beat the boss.</b> Each floor ends in a multi-stage fight that combines everything.</sub></td>
  </tr>
</table>

## Highlights

- 🦀 **Your compiler is the teacher.** Code is compiled by the `rustc` on your
  machine (or by a small compile server on the web). Errors show up as
  squiggles under the exact span, with rustc's full message, and many puzzles
  are built so that the error itself teaches the lesson.
- 📖 **The Book, in order.** Puzzles, quizzes and Codex pages are tagged with
  a Book section. An automated check rejects anything that leans on a later
  chapter, and a "Read first" card links the sections a room is about to use.
- 🧠 **DSA when the tools exist.** FizzBuzz and primes on floor 1, in-place
  reversal once you have slices, two-sum and sliding windows once you have
  `Vec` and `HashMap`, error-safe parsers once you have `Result`, linked
  lists once you have `Box`.
- ⌨️ **An editor that helps without cheating.** Undo, smart indent, bracket
  pairing, syntax highlighting and live diagnostics, plus **code assist**:
  hover a name to see its definition and type, F12 or Ctrl+click to jump to
  it, references highlighted. Autocomplete only suggests what the puzzle's
  Book section has taught, and the pause menu can turn it down
  (*Hover only*) or off.
- 🎯 **Hidden tests, honest grading.** Hard-coded answers fail. Some puzzles
  forbid shortcuts (no `clone()` against the Borrow Checker, no `unwrap()` in
  the Fault Lines), and later ones flip it around: *you* write the tests,
  and they have to catch deliberately broken code.
- 💾 **Doc, the pocket encyclopedia.** A little hovering computer follows
  Ferris, comments on what you're doing and opens the **Codex**: a page
  for every concept, with a runnable example, the Book link and a mastery
  diamond when you solve its puzzle without hints.
- 🔓 **Learning is power.** Concepts become abilities: **Clone** leaves a
  ghost of Ferris that holds pressure plates, **Borrow** lets you carry a
  relic through gold seals. Optional alcoves hide chests for those who use them.
- 🇲🇽 **A whole Spanish campaign.** Lessons (choose, translate, fill the
  gap, put words in order), accent-tolerant grading, a Leitner flashcard deck,
  Tilde's notebook of every word you've met, and bosses you defeat by
  *talking* to them: a gossiping piñata, a haggling market scale, a grumpy
  clay pot.
- 🎨 **No asset files.** Every tile, character, boss, particle, song and
  sound effect is generated in code. The only files shipped are fonts.
- 🌐 **Runs in the browser.** The same game compiles to WebAssembly; a tiny
  server compiles player code and serves the page.

## What's inside

| | Rust track | Spanish track |
|---|---|---|
| Floors playable | **5** (Book ch. 1–9) | **3** (la hacienda, el mercado, la cocina) |
| Puzzles / lessons | **84** puzzles + **15** boss stages | **36** lessons + **9** boss rounds |
| Bosses | The Jailer · The Borrow Checker · The Shape Golem · The Grand Index · The Unwrapper | La Piñata Parlanchina · La Báscula Regateadora · La Olla Gruñona |
| Quick quizzes (bugs) | **61** (predict the output, spot the error) | **36** |
| Reference | **70** Codex pages | Tilde's notebook (every word, by topic and proficiency) |
| Music | *Borrowed Time* + a boss theme (synth) | *La Hacienda* waltz + a huapango fight (acoustic, 3/4) |

<table>
  <tr>
    <td><img src="docs/screenshots/bossfight.png" alt="Boss stage against the Unwrapper: parse orders without unwrap, expect or panic"></td>
    <td><img src="docs/screenshots/map.png" alt="The floor map: floors on the left, rooms in a row, the selected room's puzzles below"></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/spanish.png" alt="Lupita and Tilde face la Báscula Regateadora in the market"></td>
    <td><img src="docs/screenshots/leccion.png" alt="A Spanish lesson: Tilde accepts an answer typed without accents and shows the accented spelling"></td>
  </tr>
</table>

## Play

### Desktop

You need a Rust toolchain (the game uses your `rustc` to compile puzzles):
install it from [rustup.rs](https://rustup.rs). On Linux, macroquad also
needs the usual system libraries, for example on Debian/Ubuntu:

```sh
sudo apt install libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev
```

Then, from the repo root:

```sh
cargo run --release
```

Progress saves automatically (`~/.local/share/the-learning-of-rust/` on Linux).

### In the browser

```sh
scripts/build-web.sh                       # builds dist/ (wasm + JS)
cargo run -p tlor_server -- --web dist     # serves the game and the compile API
# open http://127.0.0.1:8787
```

Or run both in a locked-down container:

```sh
docker build -t tlor .
docker run --rm -p 8787:8787 --read-only --tmpfs /tmp:rw,exec,size=512m \
  --memory 1g --pids-limit 256 --cpus 2 \
  --cap-drop ALL --security-opt no-new-privileges tlor
```

The server compiles code people send it, so read the security notes in
[docs/WEB.md](docs/WEB.md) before exposing it to the internet.

## Controls

<table>
<tr><th>In the dungeon</th><th>In a terminal</th></tr>
<tr valign="top"><td>

| Key | Action |
|---|---|
| <kbd>W</kbd><kbd>A</kbd><kbd>S</kbd><kbd>D</kbd> | Move |
| <kbd>E</kbd> | Use a terminal, pedestal or boss |
| <kbd>C</kbd> | Clone (once learned) |
| <kbd>Tab</kbd> | Doc's Codex / Tilde's notebook |
| <kbd>R</kbd> | Reread the "Read first" card |
| <kbd>M</kbd> | Map and fast travel |
| <kbd>Esc</kbd> | Pause menu and settings |

</td><td>

| Key | Action |
|---|---|
| <kbd>F5</kbd> / <kbd>Ctrl</kbd>+<kbd>Enter</kbd> | Compile and run |
| <kbd>F1</kbd> | Reveal the next hint |
| <kbd>F8</kbd> | Jump to the next error |
| <kbd>F3</kbd> / <kbd>F4</kbd> | Ask Doc / open the Book section |
| <kbd>F12</kbd> / <kbd>Ctrl</kbd>+click | Go to definition (<kbd>Shift</kbd>+<kbd>F12</kbd>: next reference) |
| <kbd>Ctrl</kbd>+<kbd>Space</kbd> | Autocomplete (<kbd>Tab</kbd> inserts) |
| <kbd>F2</kbd> | Reset to the starter code (undoable) |

</td></tr>
</table>

<img src="docs/screenshots/completion.png" alt="Autocomplete after `s.` on a String: only the methods taught by Book section 5.3" width="100%">

<sub>Autocomplete on a <code>String</code> in a §5.3 puzzle offers only what the Book has covered by then: <code>len</code>, <code>trim</code>, <code>push_str</code>… but not <code>chars</code> (§8.2) or <code>map</code> (§13.2).</sub>

## The curriculum

| Floor | Theme | Book | DSA | Status |
|---|---|---|---|---|
| 1 | The Cell | 1–3: basics, types, functions, control flow | FizzBuzz, sum/max, Fibonacci, primes, GCD | ✅ |
| 2 | The Ownership Vaults | 4: ownership, borrowing, slices | in-place reversal, palindromes, rotation | ✅ |
| 3 | The Armory | 5–6: structs, enums, `match` | bounding boxes, state machines, binary search | ✅ |
| 4 | The Archives | 7–8: modules, `Vec`, `String`, `HashMap` | hashing, stacks, two pointers, sliding windows, sorting | ✅ |
| 5 | The Fault Lines | 9: `panic!`, `Result`, `?` | tokenizers, validation, parsing | ✅ |
| 6 | The Hall of Forms | 10: generics, traits, lifetimes | generic stacks and queues, generic search and sort | 🚧 next |
| 7 | The Proving Grounds | 11–12: tests, minigrep | string searching (you write the tests) | planned |
| 8 | The Iterator Mines | 13–14: closures, iterators | prefix sums, merge intervals, Kadane | planned |
| 9 | The Pointer Labyrinth | 15: smart pointers | linked lists, BSTs, BFS / DFS | planned |
| 10 | The Concurrent Forge | 16–17: threads, async | parallel merge sort, map-reduce | planned |
| 11 | The Shapeshifter's Court | 18–19: trait objects, patterns | expression evaluator, stack VM | planned |
| 12 | The Deep Arcana | 20: advanced features | heaps, Dijkstra, DP, union-find, tries | planned |
| 13 | The Surface | 21: the final project | the finale | planned |

The full plan, with a puzzle list per section, is in
[docs/CURRICULUM.md](docs/CURRICULUM.md); the Spanish one is in
[docs/SPANISH.md](docs/SPANISH.md).

## How it's made

- **Engine:** [macroquad](https://github.com/not-fl3/macroquad) 0.4, Rust
  2024. Everything is laid out on a virtual 1280×720 canvas, so it's sharp on
  HiDPI screens and identical in the browser.
- **Content is data.** Puzzles, quizzes, Codex pages, rooms (ASCII maps),
  bosses and Spanish lessons are TOML files in [`content/`](content), embedded
  into the binary at build time.
- **Compiling never blocks a frame.** On desktop a worker thread runs `rustc`
  in a fresh temp dir with timeouts; on the web the same runner
  ([`crates/tlor_compiler`](crates/tlor_compiler)) sits behind
  [`crates/tlor_server`](crates/tlor_server). Diagnostics come from rustc's
  JSON output.
- **Procedural everything.** Characters are vector shapes with a two-pass ink
  outline; floors get their own tile themes; music and sound effects are
  synthesized at startup (polyBLEP oscillators, filters, Karplus-Strong
  strings), with an offline analyzer to check levels and loops.
- **Three typefaces, one job each:** Grenze for titles, Atkinson Hyperlegible
  Next for anything you read to learn, JetBrains Mono for code.

```
src/            the game (scenes, editor, art, audio, world, puzzles, Spanish)
crates/         tlor_compiler (shared rustc runner), tlor_server (web compile server)
content/        puzzles, quizzes, codex, floors, bosses, espanol
docs/           design, curriculum, architecture, roadmap, web
tests/          content validation: every solution passes, every starter fails
```

Start with [docs/DESIGN.md](docs/DESIGN.md), then
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Contributing

Puzzles are the heart of the game, and the test suite keeps them honest:

```sh
cargo test --workspace                                    # unit tests + every puzzle against real rustc
TLOR_PUZZLE=f03-006 cargo test --test puzzles -- --nocapture   # just one puzzle
cargo clippy --workspace --all-targets && cargo fmt --all
cargo build --target wasm32-unknown-unknown               # the web build must compile too
```

`tests/puzzles.rs` compiles every solution (it must pass) and every starter
(it must fail), checks quizzes against rustc, checks that every concept has a
Codex page that comes no later in the Book than its first puzzle, walks every
room to make sure it can be finished, and checks that Spanish lessons only
use words already taught.

The rules for writing content (one idea per puzzle, the curriculum ceiling,
hints that escalate, tone) live in [`.claude/skills/`](.claude/skills),
starting with `add-puzzle`, `add-room` and `add-lesson`. For screenshots of
any screen without playing to it, see the `TLOR_SCENE` hooks in
[`verify-game`](.claude/skills/verify-game/SKILL.md).

What's next is always in [docs/ROADMAP.md](docs/ROADMAP.md).

## Credits

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)** by
  Steve Klabnik, Carol Nichols and the Rust community: the curriculum this
  game follows. Go read it; the game links you there constantly.
- **Ferris** is the unofficial Rust mascot, created by Karen Rustad Tölva and
  dedicated to the public domain. The game draws its own procedural Ferris.
- Fonts, all under the [SIL Open Font License](assets/fonts):
  [Grenze](https://fonts.google.com/specimen/Grenze),
  [Atkinson Hyperlegible Next](https://www.brailleinstitute.org/freefont/),
  [JetBrains Mono](https://www.jetbrains.com/lp/mono/).
- Built with [macroquad](https://github.com/not-fl3/macroquad).

Not affiliated with or endorsed by the Rust Foundation or the Rust Project.

## License

The code and content are under the [MIT License](LICENSE). The bundled fonts
in [`assets/fonts`](assets/fonts) keep their own SIL Open Font License.
