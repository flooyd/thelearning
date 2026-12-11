<div align="center">

<img src="docs/screenshots/title.png" alt="The Learning of Rust and Spanish: title screen with Ferris, Doc, Lupita and Tilde" width="820">

# The Learning of Rust and Spanish

**A cozy dungeon crawler with two campaigns.<br>Escape as Ferris by writing real Rust, compiled by your own `rustc` in the order of The Rust Book,<br>or as Lupita by reading and writing real Spanish, one word at a time.**

[![Rust 2024](https://img.shields.io/badge/Rust-2024_edition-F74C00?logo=rust&logoColor=white)](https://doc.rust-lang.org/edition-guide/rust-2024/)
[![macroquad](https://img.shields.io/badge/engine-macroquad_0.4-4FD1C5)](https://github.com/not-fl3/macroquad)
[![WebAssembly](https://img.shields.io/badge/plays_in-the_browser-654FF0?logo=webassembly&logoColor=white)](docs/WEB.md)
[![MIT license](https://img.shields.io/badge/license-MIT-F2E8DA)](LICENSE)
[![Art & audio](https://img.shields.io/badge/art_%26_audio-100%25_procedural-7CE38B)](#how-its-made)

[Play](#play) · [What's inside](#whats-inside) · [The curricula](#the-curricula) · [Controls](#controls) · [How it's made](#how-its-made) · [Contributing](#contributing) · [License](#license)

</div>

---

Two languages, two heroes, one dungeon. Pick a campaign on the title screen;
each has its own floors, bosses, music, XP and progress, and they're built
the same way: one small idea at a time, never anything you haven't been
taught, and a boss at the end of every floor that makes you use it all.

**Rust.** Ferris wakes up at the bottom of a dungeon. The only way out is up,
one floor at a time, and every door is sealed by a terminal that only opens
for working Rust. No pseudo-code, no multiple choice: you write real
programs, your real compiler judges them, and hidden tests make sure they
actually work. The floors follow **[The Rust Book](https://doc.rust-lang.org/book/)**
chapter by chapter and bring in the **data structures and algorithms** each
chapter makes possible. Reach the surface and you've worked through the Book
*and* a solid DSA foundation. Your guide is **Doc**, a hovering pocket
computer.

**Spanish.** **Lupita** wanders a Mexican hacienda, then the market, the
kitchen, the town and the inn, with her sidekick **Tilde**, the little
wave from the ñ, come to life. Every chalkboard is a lesson: Tilde explains one
pattern, then you recognise it, fill it in, put it in order and type it
yourself. Bosses are beaten by *talking* to them in full sentences. The
Spanish is Mexican, and every lesson uses only words you've already learned.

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
  <tr>
    <td><img src="docs/screenshots/spanish.png" alt="Lupita and Tilde face la Báscula Regateadora in the market"></td>
    <td><img src="docs/screenshots/leccion.png" alt="A Spanish lesson: Tilde accepts an answer typed without accents and shows the accented spelling"></td>
  </tr>
  <tr>
    <td align="center"><sub><b>Or play in Spanish.</b> Lupita and Tilde haggle with la Báscula Regateadora in the market.</sub></td>
    <td align="center"><sub><b>Type real Spanish.</b> Forgot an accent? Tilde accepts it and shows you where it goes.</sub></td>
  </tr>
</table>

## Highlights

### The Rust campaign

- 🦀 **Your compiler is the teacher.** Code is compiled by the `rustc` on your
  machine (or by a small compile server on the web). Errors show up as
  squiggles under the exact span, with rustc's full message, and many puzzles
  are built so that the error itself teaches the lesson.
- 📖 **The Book, in order.** Puzzles, quizzes and Codex pages are tagged with
  a Book section. An automated check rejects anything that leans on a later
  chapter, and a "Read first" card links the sections a room is about to use.
- 🧠 **DSA when the tools exist.** FizzBuzz and primes on floor 1, in-place
  reversal once you have slices, two-sum and sliding windows once you have
  `Vec` and `HashMap`, error-safe parsers once you have `Result`, generic
  stacks and queues once you have traits.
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
- 💾 **Doc's Codex.** Doc follows Ferris, comments on what you're doing and
  opens the **Codex**: a page for every concept, with a runnable example,
  the Book link and a mastery diamond when you solve its puzzle without hints.

### The Spanish campaign

- 🇲🇽 **Lessons that build on each other.** Each chalkboard teaches one
  topic (a verb, a set of nouns, one pattern) in Tilde's notes, then drills
  it five ways: choose the meaning, fill the gap, put the words in order,
  translate it yourself. From *hola* on floor 1 to the past tense on floor 5.
- 📝 **Only words you've been taught.** The same rule as the Rust Book order:
  an automated check rejects any lesson that expects a word no earlier lesson
  taught.
- ✍️ **Grading that's fair to learners.** Answers ignore case and
  punctuation, forgive a typo in long words and accept every natural
  phrasing (*Cocino* or *Yo cocino*). A missing accent still counts, and
  Tilde shows you where it goes; type `` ` `` after a letter to add one
  (*a » á*, *n » ñ*, *? » ¿*).
- 📒 **Tilde's notebook and flashcards.** Every word you've met, by topic,
  with how well you know it. Filter it, then drill exactly those words in a
  Leitner flashcard deck that brings back the ones you miss.
- 🗣️ **Bosses you beat by talking.** A gossiping piñata, a haggling market
  scale, a grumpy clay pot, a dizzy weathervane and a sleepy alarm clock,
  each fought in full Spanish sentences.

### Both

- 🐞 **Bugs that quiz you.** Bugs roam every floor; catch one and it asks a
  quick question: predict the output or spot the error in Rust, a word or
  sentence in Spanish.
- 🔓 **Learning is power.** In the Rust campaign, concepts become abilities:
  **Clone** leaves a ghost of Ferris that holds pressure plates, **Borrow**
  lets you carry a relic through gold seals. Optional alcoves hide chests
  for those who use them.
- 🗺️ **A map, ranks and rematches.** Fast travel to any room you've
  reached, an XP bar and titles per campaign, and every boss can be fought
  again.
- 🎨 **No asset files.** Every tile, character, boss, particle, song and
  sound effect is generated in code, from the Rust dungeon's synth score to
  the Spanish campaign's acoustic waltz. The only files shipped are fonts.
- 🌐 **Runs in the browser.** The same game compiles to WebAssembly; a tiny
  server compiles player code and serves the page.

## What's inside

| | Rust campaign | Spanish campaign |
|---|---|---|
| Floors playable | **6** (Book ch. 1–10) | **5** (la hacienda, el mercado, la cocina, el pueblo, la posada) |
| Puzzles / lessons | **101** puzzles + **18** boss stages | **60** lessons + **15** boss rounds |
| Bosses | The Jailer · The Borrow Checker · The Shape Golem · The Grand Index · The Unwrapper · The Lifetime Lich | La Piñata Parlanchina · La Báscula Regateadora · La Olla Gruñona · La Veleta Mareada · El Despertador Dormilón |
| Quick quizzes (bugs) | **73** (predict the output, spot the error) | **60** |
| Reference | **82** Codex pages | Tilde's notebook (every word, by topic and proficiency) |
| Music | *Borrowed Time* + a boss theme (synth) | *La Hacienda* waltz + a huapango fight (acoustic, 3/4) |

<table>
  <tr>
    <td><img src="docs/screenshots/bossfight.png" alt="Boss stage against the Unwrapper: parse orders without unwrap, expect or panic"></td>
    <td><img src="docs/screenshots/map.png" alt="The floor map: floors on the left, rooms in a row, the selected room's puzzles below"></td>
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
<tr><th>In a Spanish lesson</th><th>In Tilde's notebook</th></tr>
<tr valign="top"><td>

| Key | Action |
|---|---|
| <kbd>1</kbd>–<kbd>4</kbd> | Pick an answer |
| <kbd>1</kbd>–<kbd>9</kbd> | Pick the next word (word order) |
| <kbd>`</kbd> | Add an accent to the letter before it |
| <kbd>Enter</kbd> | Check / continue |
| <kbd>F1</kbd> | Ask Tilde for a hint |
| <kbd>Esc</kbd> | Leave the lesson |

</td><td>

| Key | Action |
|---|---|
| <kbd>W</kbd> / <kbd>S</kbd> | Filter by topic |
| <kbd>A</kbd> / <kbd>D</kbd> | Filter by how well you know a word |
| <kbd>F</kbd> | Drill the filtered words as flashcards |
| <kbd>Space</kbd> | Flip a card |
| <kbd>1</kbd> / <kbd>2</kbd> | *Otra vez* (again) / *¡Lo sé!* (I know it) |

</td></tr>
</table>

<img src="docs/screenshots/completion.png" alt="Autocomplete after `s.` on a String: only the methods taught by Book section 5.3" width="100%">

<sub>Autocomplete on a <code>String</code> in a §5.3 puzzle offers only what the Book has covered by then: <code>len</code>, <code>trim</code>, <code>push_str</code>… but not <code>chars</code> (§8.2) or <code>map</code> (§13.2).</sub>

## The curricula

The Rust campaign follows the Book; the Spanish one keeps pace with it,
floor for floor.

### Rust

| Floor | Theme | Book | DSA | Status |
|---|---|---|---|---|
| 1 | The Cell | 1–3: basics, types, functions, control flow | FizzBuzz, sum/max, Fibonacci, primes, GCD | ✅ |
| 2 | The Ownership Vaults | 4: ownership, borrowing, slices | in-place reversal, palindromes, rotation | ✅ |
| 3 | The Armory | 5–6: structs, enums, `match` | bounding boxes, state machines, binary search | ✅ |
| 4 | The Archives | 7–8: modules, `Vec`, `String`, `HashMap` | hashing, stacks, two pointers, sliding windows, sorting | ✅ |
| 5 | The Fault Lines | 9: `panic!`, `Result`, `?` | tokenizers, validation, parsing | ✅ |
| 6 | The Hall of Forms | 10: generics, traits, lifetimes | generic stacks and queues, generic search and sort | ✅ |
| 7 | The Proving Grounds | 11–12: tests, minigrep | string searching (you write the tests) | 🚧 next |
| 8 | The Iterator Mines | 13–14: closures, iterators | prefix sums, merge intervals, Kadane | planned |
| 9 | The Pointer Labyrinth | 15: smart pointers | linked lists, BSTs, BFS / DFS | planned |
| 10 | The Concurrent Forge | 16–17: threads, async | parallel merge sort, map-reduce | planned |
| 11 | The Shapeshifter's Court | 18–19: trait objects, patterns | expression evaluator, stack VM | planned |
| 12 | The Deep Arcana | 20: advanced features | heaps, Dijkstra, DP, union-find, tries | planned |
| 13 | The Surface | 21: the final project | the finale | planned |

The full plan, with a puzzle list per section, is in
[docs/CURRICULUM.md](docs/CURRICULUM.md).

### Spanish

| Floor | Theme | You learn to… | Boss | Status |
|---|---|---|---|---|
| 1 | La Entrada (the hacienda) | greet, introduce yourself, count to 10, describe things (el/la, colours, ser) | La Piñata Parlanchina | ✅ |
| 2 | El Mercado (the market) | say where things are (estar), ser vs estar, food, quiero/necesito, gustar, prices to 100 | La Báscula Regateadora | ✅ |
| 3 | La Cocina (the kitchen) | tener hambre, -ar and -er verbs, ingredients and tastes, meals, telling the time, family | La Olla Gruñona | ✅ |
| 4 | El Pueblo (the town) | ir, places in town, directions, ir a + infinitive, days of the week, weather, tener que, nosotros | La Veleta Mareada | ✅ |
| 5 | La Posada (the inn) | your daily routine (reflexives), the past tense (cociné, comí, fui, hice), lo/la, me/te/le | El Despertador Dormilón | ✅ |
| 6+ | | the imperfect, commands, comparisons, the future | | planned |

The full plan, with the topic of every lesson, is in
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

Puzzles and lessons are the heart of the game, and the test suite keeps them honest:

```sh
cargo test --workspace                                    # unit tests + every puzzle against real rustc
TLOR_PUZZLE=f03-006 cargo test --test puzzles -- --nocapture   # just one puzzle
cargo test --test puzzles spanish                         # Spanish lessons only use taught words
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
