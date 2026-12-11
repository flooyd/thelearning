# Roadmap

Milestones are vertical slices: each one ends with a playable build. Check
items off (`[x]`) as they land, and add notes under **Log** at the bottom. The
`next-milestone` skill reads this file to decide what to work on.

## M0: Foundations ✅ (2026-12-08)
- [x] Cargo project: macroquad 0.4, Rust 2024
- [x] Procedural Ferris with walk / blink / snap / joy / squash animation
- [x] Procedural dungeon tiles: floor, wall, torch, terminal, door, plus a lights pass
- [x] Virtual 1280x720 resolution with HiDPI-safe sharp text
- [x] Room loading from ASCII TOML, collision, camera
- [x] Compiler runner: rustc in temp dir, JSON diagnostics, timeouts, hidden tests
- [x] Puzzle schema (TOML) + grading + `tests/puzzles.rs` content validator
- [x] Floor 1 room with 3 puzzles; terminal overlay runs code (read-only, F9 dev solution)
- [x] Dev hooks: `TLOR_SCENE`, `TLOR_SCREENSHOT`
- [x] Docs + Claude skills

## M1: The Editor ✅ (2026-12-08)
- [x] Bundle a monospace font: Hack (MIT + Bitstream Vera license, `assets/fonts/`) via `include_bytes!`; `view::mono`
- [x] `editor::Buffer`: lines, cursor, selection, insert/delete, undo/redo with per-word coalescing (unit-tested, no macroquad)
- [x] Input: `get_char_pressed` for text; arrows, Home/End (smart home), PgUp/PgDn, Ctrl+arrows by word, own key repeat (`editor::repeat`)
- [x] Clipboard (Ctrl+C/X/V via `miniquad::window::clipboard_*`), Ctrl+A, Ctrl+Z/Y/Shift+Z
- [x] Auto-indent on Enter (splits `{|}`), Tab/Shift+Tab (multi-line indent), bracket/quote pairing + step-over, `}` auto-dedent
- [x] Syntax highlighter (`editor::highlight`): keywords/types/fns/macros/strings/chars/lifetimes/comments (nested, multi-line)/numbers/attributes
- [x] Scrolling (wheel + follow cursor) + line-number gutter + mouse click/drag selection
- [x] Inline diagnostics: squiggles under exact spans, gutter dots, output panel with rendered error (F8 cycles + jumps)
- [x] Terminal screen (`scenes/terminal.rs`) replaces the M0 overlay; drafts kept per puzzle in `GameState`
- [x] Hints panel (F1, progressive), "why it works" lesson on success, F2 reset to starter (undoable)
- [x] Success celebration: mascot Ferris joy + speech bubbles, particle burst, green border flash
- [x] **Audio (pulled forward from M4 at the user's request):** synthesized looping track (2:24) + SFX for terminal, typing, compile, success, error, hint

## M2: A Real Floor 1
- [x] Multi-room floors, first cut: rooms chain through their doors (`next`), with a fade; the current room is saved
- [x] Multi-room floors, full: walk back to earlier rooms (`<`), branching room graph (side rooms via `[exits]`), a floor map (M) with travel to visited rooms
- [x] Save/load (solved ids, code drafts, XP): data dir on desktop, localStorage on the web
- [x] Web build (wasm) + `tlor-server` compile server (docs/WEB.md)
- [x] Tutor companion **Doc** (a little hovering computer) that follows
      Ferris and talks in typewriter bubbles, and opens as the **Codex**, an
      encyclopedia of Rust concepts (Tab in the dungeon, F3 in a terminal)
- [x] Floor 1 content: 15 puzzles in 4 rooms covering Ch 1–3 + first DSA (FizzBuzz, sum/max, Fibonacci, primes, GCD), 25 Codex pages
- [x] Floor 1 boss: The Jailer, built on a data-driven boss framework (`content/bosses/`, stages in one terminal, boss reactions, health bar)
- [x] Pause menu, settings (music/SFX volume, typing sounds on/off, code size)
- [x] Output panel scrolling (long test failures are cut off)
- [x] Compiler features: `stdin`/`args` in checks, `support` code (`forbid` list: done in M4)

## M3: Bugs, Codex, Abilities
- [x] Quiz format + roaming bug enemies (predict output / spot the error)
- [x] Codex screen: pages per concept with Book sections (done in M2 as Doc)
- [x] Codex: "mastered" state (solved without hints), links out to the Book on the web
- [x] Ability system + first abilities (Borrow, Clone) gating optional areas
- [x] Floor 2 (Ch 4) content + The Borrow Checker boss (abilities it unlocks: see the ability item)

## M4: Content Engine at Scale
- [x] Floors 3–5 content (the Armory, the Archives, the Fault Lines)
- [x] `forbid` lists (e.g. no `clone()` for the Borrow Checker)
- [x] `mutants` check kind (player-written tests; first used on floor 7)
- [x] Synthesized SFX + music (done in M1)
- [x] More music: a second track for later floors / boss fights
- [x] Polish pass: particles, screen shake, transitions
- [x] Code assist in the editor: hover cards, go to definition (F12 / Ctrl+click), references, completion gated by Book section; a pause-menu setting (On / Hover only / Off)

## Spanish track (docs/SPANISH.md)
- [x] Title screen track picker; Lupita (hero) and Tilde (sidekick)
- [x] Lessons (choose, translate, fill, order), accent-tolerant grading, flashcards, vocab levels
- [x] Floor 1: 12 lessons, 12 bug quizzes, La Piñata Parlanchina
- [x] Floor 2, el mercado: 12 lessons, 12 bug quizzes, La Báscula Regateadora, market tiles
- [x] Floor 3, la cocina: 12 lessons, 12 bug quizzes, La Olla Gruñona, kitchen tiles
- [x] Automated check that lessons only use words already taught
- [x] Floor 4, el pueblo: 12 lessons, 12 bug quizzes, La Veleta Mareada, town tiles
- [x] Floor 5, la posada: 12 lessons, 12 bug quizzes, El Despertador Dormilón, inn tiles
- [ ] Floor 6 and beyond (imperfect, commands, comparisons, future)
- [x] Sounds/music for the Spanish track (two 3/4 songs, nine acoustic SFX)
- [x] Boss rematches; the map covers every floor, with room details and fast travel
- [x] Ranks: an XP level bar in the HUD and titles per track (Rust / Spanish)
- [x] Tilde's notebook (Tab): word table with proficiency, filtered by topic and band; flashcards drill the filter
- [ ] Optional server: local-model conversations, voice input

## M5+: Floors 6–13
- [x] Floor 6: The Hall of Forms (Ch 10): 16 puzzles, 12 quizzes, 11 Codex pages, the Lifetime Lich, Forms tiles
- [ ] Floors 7–13, one per milestone following CURRICULUM.md
- [ ] Async support code (mini executor) for Ch 17
- [ ] Finale + credits

## Log
- 2026-12-11: Floor 6, the Hall of Forms (Book ch. 10). Generics (largest,
  two-parameter structs, `impl<T>` vs `impl Point<f64>`, Stack<T>),
  traits (Summary, default methods, Display, `+` bounds), lifetimes
  (longest, a borrowing struct, E0515, tying the output to one input),
  generic DSA (two-stack queue with a million-op test, insertion sort,
  binary search with 200k lookups, Matrix + Add) and the Lifetime Lich:
  a tokenizer whose elided `&mut self` lifetime locks every token
  (E0499), `split_pair`, and a grimoire whose answer must outlive its
  list. Fix-it errors are put in the player's `main`, not the hidden
  tests, so they show in the editor. Traps: `forbid = ["sort("]` also
  matched the player's own `insertion_sort(` (forbid `.sort(`); match
  guards and `while let` are ch. 19, so they're out of ch. 10 hidden
  tests and solutions. Forms theme: violet marble, fluted columns,
  niches with the pure forms, spectral braziers. Book URLs for 10.1-10.3.
- 2026-12-11: Compiler features: `stdin` and `args` on the `stdout` check,
  puzzle-level `support` code, through `RunRequest`, the wire JSON (all
  `#[serde(default)]`, so old clients and servers still talk) and the
  runner (stdin from a file, never a pipe; args only for non-test runs;
  support between the player's code and the tests). The server refuses
  more than 32 args or a NUL in one. First user: f01-016 The Guessing
  Game (Book 2's full game: three guesses and a typo on stdin, a stand-in
  `mod rand` with a fixed secret as support). Hidden code's warnings
  ("function `rng` is never used") used to show as the player's: warnings
  past the player's last line, and rustc's "N warnings emitted", are now
  dropped. `TLOR_STATION` now picks the terminal for every `terminal*`
  dev scene. Content tests enforce stdin at book >= 2, args at >= 12.
- 2026-12-11: Spanish floors 4 and 5, so the Spanish track matches the
  Rust track's five floors. El Pueblo (ir and al/del, places, directions,
  ir a + infinitive, el camión, question words, days, weather, tener que,
  nosotros; boss La Veleta Mareada, a dizzy copper-rooster weathervane)
  and La Posada (reflexives, routine, the first preterites, fui, hice/
  tuve/estuve, lo/la, me/te/le with dar, ¿qué pasó?, dormir; boss El
  Despertador Dormilón, a sleeping alarm clock who wakes up ringing).
  Mexican usage throughout: el camión, el carro, la cuadra, derecho,
  ¡que descanses! Verb forms are taught one by one (the taught-words
  test doesn't derive them), so the preterite lessons list cociné/
  cocinaste/cocinó etc. explicitly. New themes Pueblo and Posada; SFX
  Creak/Bell and Tick/Alarm (Creak and Tick render ~5 dB quieter than
  Clang, so they play at 0.75). Found while checking notes: `*emphasis*`
  was drawn with its asterisks on floors 2-3 too; `ui::parse_rich` now
  drops single-asterisk markers (there's no italic face).
- 2026-12-08: M0 done. Found that macroquad reports a 640x360 logical screen
  at DPI scale 2 even with `high_dpi: false`. Fixed with a virtual-resolution
  camera (`view.rs`).
- 2026-12-08: M1 done. Gotchas: (1) macroquad `Font`/`Sound` values dropped at
  process exit segfault (GL/audio context already gone), so they're leaked into
  `&'static`; (2) `is_key_pressed` skips OS key repeat, hence `editor::repeat`;
  (3) the E that opens a terminal is also queued as a typed char, so call
  `clear_input_queue()` when opening text input; (4) TOML `"""` strips the first
  newline; prompts are reflowed (`ui::reflow`) so authors can hard-wrap.
- 2026-12-08: Audio is synthesized at startup: SFX synchronously (fast), music
  on a background thread (~1.5 s with dev opt-level 1). `[profile.dev]
  opt-level = 1` was added for this. Screenshot runs play at volume 0.
- 2026-12-08: UI redesign ("Illuminated terminal", from the design handoff).
  Three faces: Grenze for titles, Atkinson Hyperlegible Next for reading and
  JetBrains Mono (replacing Hack) for code. There is now a `ui::` component
  kit, and the title, explore HUD and terminal have been restyled.
  The terminal output panel has PROBLEMS / TESTS / OUTPUT tabs, picked
  automatically. Spec and mockups: `docs/design/`; skill: `design-system`.
  Gotchas:
  (1) Stacking many faint circles for glows rounds away below about
  1/255 alpha per layer, so `tiles::draw_glow` is now a vertex-coloured mesh.
  (2) Specs give text y as the top of the caps; use `view::text_top`.
- 2026-12-08: Save/load, output scrolling, web build. The compiler moved into
  `crates/tlor_compiler` (shared with the new `crates/tlor_server`), and
  content is embedded by `build.rs`. Target differences live in `platform/`.
  Gotchas (details in docs/WEB.md):
  (1) The wasm link needs `--allow-undefined` (`.cargo/config.toml`).
  (2) WebGL composites with framebuffer alpha, so `view::end_frame` forces
  alpha to 1. Use blend factors, not a colour mask: `glClear` honours the
  mask, and frames then pile up.
  (3) Firefox `--screenshot` can't see WebGL; use `scripts/webshot/shot.sh`
  (the canvas POSTs itself).
  (4) `pkill -f` patterns can match your own shell.
- 2026-12-08: Doc + Codex. Pages live in `content/codex/CCSS_slug.toml`, one
  per puzzle concept tag (the tag is the page id, so permanent). A page
  unlocks when its terminal is *opened*, so Doc can help with the puzzle in
  front of you. `tests/puzzles.rs` requires a page for every concept, no page
  later in the Book than its first puzzle, and examples that compile with no
  warnings. Doc is drawn as an original small CRT computer, deliberately not
  a paperclip.
- 2026-12-08: Floor 1 content. 12 new puzzles (004–015) and 16 Codex pages;
  003 moved to the Guard Room (prompt reworded, id unchanged). Each fix-it
  starter was compiled by hand to check that its error teaches the point
  (007 reveals its 2nd bug, the array index, only after the 1st is fixed:
  rustc's const lints run after type checking). Speed-gated tests (013–015)
  were timed with naive solutions under `rustc --test`. Single huge inputs
  weren't enough (naive prime 2.6 s, naive GCD 1.2 s), so they use several.
  Fonts are Latin subsets: "√" rendered as a box, so a test now rejects
  content characters outside Latin-1 + General Punctuation. Rooms are
  19×10 so they fit the 20×11 screen.
- 2026-12-08: The Jailer. A boss is `content/bosses/<id>.toml`: stage puzzle
  ids, a taunt per stage, and reaction lines (compile error, wrong, hit,
  defeat). A room places it with map char `B` and `boss = "<id>"`; the door
  also needs the boss beaten. In a boss terminal the boss replaces Ferris as
  the mascot. The next stage loads 2.6 s after a stage falls. Progress is
  only the stage puzzles in `solved`: no new save fields. Stage puzzles are
  ordinary puzzles (ids `fNN-1NN-...`), so validation, the Codex and drafts
  all just work. `TLOR_SCENE=boss|boss-hit|boss-room` + `TLOR_STAGE=n`.
- 2026-12-08: Pause menu. ESC in the dungeon opens it (it used to quit):
  Resume, Music, Sound effects, Typing sounds, Code size, Codex, Title,
  Quit (desktop only). Settings (`src/settings.rs`) live under their own
  storage key `tlor-settings`, apart from the save, so "start over" keeps
  them; stored on every change, applied live via `audio::apply` and
  `EditorView::set_font_size` (15/17/20 px; line height = round(1.53 x)).
  Medium is the old fixed size. Dev hooks: `TLOR_SCENE=pause`,
  `TLOR_CODE_SIZE=small|medium|large`.
- 2026-12-08: Floor 2, the Ownership Vaults: 16 puzzles in 4 rooms (Vault
  Gate 4.1, Lending Library 4.2, Slice Gallery 4.3, Mirror Hall DSA) plus
  the Borrow Checker (3 stages) in the Checker's Archive; 12 new Codex
  pages (0401-0412). The Jailer's Hall now leads on to it; a room on a new
  floor gets a "Floor N" banner and a Doc line (`world::floor_intro`).
  Bosses are drawn by id through `art::draw_boss` (shared `BossPose` and
  outlined shapes in `art/boss.rs`); a boss file has `doc_victory`. Puzzle
  code can't forbid `clone()` yet (needs forbid lists, M4): the boss
  prompts just ask. Floors share one tileset for now.
- 2026-12-08: Floor looks and abilities. `tiles::Theme` per floor
  (`tiles::theme(floor)`): colours, light colour and a detail style. Floor 2
  is `VAULT`: slate stone, brass inlays and coins, round vault doors in the
  walls, brass lanterns with steady pale light. Abilities
  (`src/abilities.rs`) are learned by solving the puzzle that teaches them
  (Clone: f02-002, Borrow: f02-005), so no save field. Clone (C) leaves a
  teal ghost of Ferris that holds pressure plates `_`, which drop bars `=`;
  Borrow (E at the pedestal `&`) carries the relic, which opens gold seals
  `%`; it is returned at the pedestal or on leaving the room. Gates never
  close on Ferris. Optional alcoves hold chests `$` (+25 XP, saved as
  `chests` "room:gx:gy"): Lending Library (Clone), Slice Gallery (Borrow),
  Mirror Hall (both). Hook: `TLOR_SCENE=abilities` (+ `TLOR_ROOM`).
- 2026-12-08: Bugs and quizzes. A quiz (`content/quizzes/floorNN/`,
  `src/quiz.rs`) is `predict` (the code's stdout is the answer) or `spot`
  (the code fails at `error_line`; choices explain why); `tests/puzzles.rs`
  checks every one against rustc. Bugs (map `!`) wander, flee and can't be
  caught for a few seconds after a miss. Touching one opens the quiz
  overlay (`scenes/quiz.rs`, choices shuffled each time). A bug only asks
  quizzes from its floor or earlier, up to the furthest Book section
  solved, preferring unanswered ones. Right: squashed, +10 XP, saved
  (`bugs`, `quizzes_done`). Wrong: the explanation, and it runs. 25
  quizzes (13 floor 1, 12 floor 2), 8 bugs in 7 rooms. Hooks:
  `TLOR_SCENE=quiz|quiz-right|quiz-wrong`, `TLOR_QUIZ=<id>`.
- 2026-12-08: Codex mastery and Book links. A page is mastered once a
  puzzle tagged with it is solved with no hint revealed (`gs.clean`, saved
  as `clean`; older saves count solved puzzles with 0 hints). Mastered
  pages get a gold diamond, a "Mastered" chip and the puzzle that earned it;
  the header counts them; Doc announces new ones when the terminal closes.
  B in the Codex opens the page's Book section (`codex::book_url`, checked
  by a test for every page) via `platform::open_url`: desktop spawns
  xdg-open/open/start, the web calls `tlor_open_url` (window.open, Book
  URLs only). M3 is done.
- 2026-12-09: Checks, polish, Floor 3. **`forbid`** (puzzle field): code
  patterns rejected after a successful compile, comments/strings/spaces
  ignored; the Borrow Checker stages and 005 now really forbid `clone(`,
  and f03-012 forbids `match`. **`mutants`** (check kind): the player's
  source is compiled as `mod __real` plus one `mod __mN` per mutant (the
  `subject` function with `find` replaced); their tests must pass on the
  real one and fail on every mutant; `Puzzle::present` hides the copies
  from the player (diagnostics past their last line, other modules' test
  results and panics). Grading now takes the source (`grade(src, o)`).
  **Music:** `music::Song` (Explore, Boss); "Borrowed Time" is 138 BPM in
  D minor, 32 bars; `audio::set_song` each frame, `poll` crossfades (new
  track from its start). Boss rooms play it until the boss falls.
  **Polish:** `fx.rs` trauma shake (setting "Screen shake"), applied to the
  whole camera in `view::begin_frame`; clips follow the camera (`CAM`).
  Overlays open with a 0.2 s settle (`view::zoom`). World-space dust (Ferris's
  steps, gates/doors opening) and torch embers; bursts for chests, boss
  falls, new abilities. **Floor 3** (Armory, Ch 5–6): 16 puzzles in 4 rooms,
  the Shape Golem (3 stages, a vending machine), 13 Codex pages, 12 quizzes,
  Forge theme (riveted plate, ember seams). The Match ability is deferred.
- 2026-12-09: "Read first" card (player request: read the Book before
  the puzzles). Entering a room whose puzzles use Book sections not shown
  before opens a parchment page (deliberately unlike Doc's dark bubbles)
  linking each section, its chapter overview and the whole Book; seen
  sections are saved (`book_seen`). R reopens it in the dungeon, F4 opens
  the puzzle's section from a terminal, and a setting turns the automatic
  card off. Section titles and URLs live in one table (`codex::SECTIONS`);
  a test requires every puzzle's section to be in it.
- 2026-12-09: Floor 4, the Archives (Book ch 7–8): 20 puzzles plus the
  Grand Index's 3 stages (words, inverted index, two-pointer
  intersection), 12 Codex pages, 12 quizzes, 6 rooms. The theme is
  `Style::Archive`: walnut boards that run on across tiles (no grout
  frame, or the joints read as brick), bookshelf wall faces, candle
  sconces. All puzzles stay inside ch ≤ 8: no closures, no `?`, `&Vec`
  parameters (slices of `Vec` are fine, but the Book's 8.x examples
  use `&Vec`). Codex files in a chapter must sort by section, so DSA
  pages tagged 8.1 come before 8.2's `String` pages. The first git
  commit was made this day (author set repo-locally).
- 2026-12-09: Spanish track. The game is now "The Learning of Rust &
  Spanish". Rooms with ids starting `es` switch ExploreScene to Spanish
  mode: chalkboards open lessons, Tab opens flashcards, the hero is Lupita
  and the companion is Tilde. Lessons share `gs.solved`. Each track keeps
  its own room and XP in the save. Fonts are Latin-1 only, so "→" renders
  as tofu: the accent hint uses "»" instead.
- 2026-12-09: Spanish floor 2 and Spanish audio. Songs can now be 3/4
  (`Song::beats_per_bar`); Spanish songs render through `fiesta.rs` with
  no sidechain. A Karplus-Strong loop averaged with the *next-newer*
  sample is n - 0.5 samples long, not n + 0.5. Getting that wrong left
  every string a semitone-fraction sharp (the test measures the pitch by
  autocorrelation). Acoustic mixes are peaky, so normalizing leaves them
  around -13 dBFS. Lowering the loudest voice (guitarrón) helped more
  than compression; `Song::level` makes up the rest at playback.
- 2026-12-09: Floor map and walking back (M2's last room item). Every
  room but a track's first has a way back `<` (a content test enforces
  it); side rooms hang off uppercase `[exits]` letters, have no `D`, and
  show "optional" wording. `world/graph.rs` is pure: parents, arrival
  spots (next to the passage you came through), and the map layout (main
  path in a row, side rooms below). Saves gain `visited`; older saves
  count the main path behind you as visited. A second content test walks
  every room from its spawn and checks every terminal, chest, door,
  passage and boss can be reached.
- 2026-12-09: Floor 5, the Fault Lines (Book ch 9): 17 puzzles (2 in the
  optional Roman Tunnel side room) and the Unwrapper's 3 stages, all with
  `forbid = ["unwrap(", "expect(", "panic!"]`. There are 7 Codex pages
  and 12 quizzes. `Style::Fault` is slate with crystal veins, strata
  walls and crystal lamps. The puzzles stay inside ch 9: no closures, no
  `collect`, no `map_err`, and no `#[should_panic]` in hidden tests; a
  hidden test can't use closures either. Errors are compared with `match`
  in tests unless the starter derives `PartialEq`.
- 2026-12-09: Spanish floor 3, la cocina: tener, -ar/-er verbs, hacer,
  tastes, meals, quantities, the time (it introduces **son** and **a
  las**), family, table phrases, and La Olla Gruñona, with new `Lid` and
  `LidOff` SFX. `spanish::untaught_words` (a test) checks that each
  lesson's first answer, filled sentence and order words only use
  words already taught, accepting regular plural and feminine forms;
  alternative answers aren't checked. It found one real gap (*bicho*),
  now taught in *Ser*.
- 2026-12-09: Tilde's notebook. Tab on the Spanish track opens a word
  table (`scenes/cuaderno.rs`) instead of going straight to flashcards.
  Words are filed under the topic of the first *regular* lesson that
  teaches them; boss rounds only review. Proficiency is shown in four
  bands over the Leitner levels (`spanish::Band`: 0 / 1-2 / 3-4 / 5).
  F starts flashcards from the filtered words; Esc goes back to the
  table, which is rebuilt so new levels show at once.
- 2026-12-10: Ranks. The HUD bar used to show the room's XP (earned of
  available), so it reset in every room and looked stuck. It now shows
  progress to the next level (`rank.rs`: level L→L+1 costs 50 + 25(L-1);
  Rust floors 1-5 reach level 14). Every few levels comes a title: Rust
  ones from the Rust world (Hatchling … Fearless Rustacean), Spanish ones
  in Spanish with the English (Principiante … Bilingüe). A level-up shows
  a banner once nothing else is on screen; the title screen shows each
  track's level and title. Derived from XP, so nothing new in the save.
- 2026-12-10: Boss rematches. A beaten boss used to replay its defeat
  every time you walked in (the pose eased from 0 each visit); it now
  starts down. Walking up to it offers a rematch (E): every stage again
  from the starter code, the boss on its feet, boss music. Rematches never
  touch the save (no XP, drafts kept); walking away ends one.
- 2026-12-10: The map shows every floor of the track (list on the left,
  Q/E to switch): what each teaches (Book chapters or Spanish topics),
  progress and boss, and its intro line. The room under the mouse gets a
  detail panel listing its puzzles or lessons (solved, section or
  English, XP) and boss; its card grows a Travel button for any room
  you've been to, on any floor.
- 2026-12-10: Code assist. The editor understands the player's code
  without rustc: `editor::analysis` reads the highlighter's tokens, finds
  definitions and their scopes (fns, methods, params, `let`/`for`/`match`/
  `if let`/closure bindings, structs, fields, enums, variants, traits,
  consts), resolves every name (shadowing, `recv.method`, `Type::item`,
  struct-literal fields) and infers obvious types (`String::from`,
  `vec![..]`, literals, calls with known return types, `Option` unwraps).
  Resting the mouse on a name shows a card (signature, `///` docs, type,
  uses); F12 or Ctrl+click jumps to the definition (std items pin their
  card instead), Shift+F12 to the next reference; the name under the
  cursor has its references highlighted. Completion opens on a typed name
  (2+ chars), `.`, `::` or Ctrl+Space; Tab/Enter insert, Esc closes (and
  no longer closes the terminal while a popup is open). Std knowledge is a
  hand-written table (`editor::stdlib`) with the Book section of each
  item, so completion never offers what the puzzle's section hasn't
  taught; hover still explains it ("later in the Book"). Setting: Code
  assist On / Hover only / Off. The settings menu's Enter-wrap for cyclic
  rows only stepped back one value; it now wraps to the first. In the
  browser F12 may open the developer tools: use Ctrl+click there. Hooks:
  `TLOR_SCENE=terminal-hover|terminal-complete` with `TLOR_TEXT`,
  `TLOR_STATION`.
