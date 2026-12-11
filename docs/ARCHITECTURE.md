# Architecture

A Cargo workspace. The root crate is the game: a library (`src/lib.rs`,
testable game logic) and a binary (`src/main.rs`, window plus main loop),
macroquad 0.4, Rust 2024. It builds for desktop and for the browser
(`wasm32-unknown-unknown`, see `docs/WEB.md`). Two more crates:

- `crates/tlor_compiler`: request/outcome types and the rustc runner, no
  macroquad (feature `runner` = the process-spawning half, off on the web).
- `crates/tlor_server`: `tlor-server`, the HTTP compile server the web
  build uses (and a static host for it).

```
src/
  main.rs            window conf, save load, main loop, autosave, dev hooks
  lib.rs             module tree
  content.rs         content/**/*.toml embedded at build time (build.rs)
  platform/          desktop vs browser: config, storage, HTTP
    native.rs        env vars, save files in the user data dir
    web.rs           FFI to web/tlor.js: URL/TLOR_CONFIG, localStorage, fetch
  rank.rs            levels and titles from XP (pure): Rank::of(track, xp)
  save.rs            SaveData (versioned JSON), load, autosave
  codex.rs           Codex pages (content/codex), unlock/unread rules (pure)
  boss.rs            bosses (content/bosses): stages, lines, progress (pure)
  abilities.rs       Ferris's abilities (Clone, Borrow): what teaches them (pure)
  quiz.rs            bug quizzes (content/quizzes): kinds, picking one (pure)
  settings.rs        player settings: volumes, typing sounds, code size, code assist, screen shake (pure + storage)
  fx.rs              screen shake: trauma model (pure) + per-frame global offset
  companion.rs       Doc's follow spring + typewriter Speech (pure)
  view.rs            1280x720 virtual resolution, letterboxing, camera (shake,
                     overlay zoom; clips follow it), font faces
                     (Face enum), sharp/tracked/top-aligned text
  ui.rs              UI kit: rrect, plate, eyebrow, chip, keycap, diamond,
                     progress bar, rich text (`code`, **bold**) wrapping
  art/
    palette.rs       ALL colors (named consts), incl. syntax colors
    ferris.rs        procedural Ferris + FerrisPose animation state
    doc.rs           Doc, the companion computer + DocPose (moods, badge)
    boss.rs          BossPose (hit, laugh, defeat), outlined shapes, draw_boss(id)
    jailer.rs        the Jailer (floor 1 boss)
    borrow_checker.rs  the Borrow Checker (floor 2 boss)
    shape_golem.rs   the Shape Golem (floor 3 boss)
    grand_index.rs   the Grand Index (floor 4 boss): a floating open tome
    bug.rs           bugs, the roaming quiz enemies + BugPose
    lupita.rs        Lupita, the Spanish track's hero + LupitaPose
    tilde.rs         Tilde, her floating "~" sidekick (Doc's counterpart)
    pinata.rs        La Piñata Parlanchina (Spanish floor 1 boss)
    bascula.rs       La Báscula Regateadora (Spanish floor 2 boss)
    olla.rs          La Olla Gruñona (Spanish floor 3 boss): a grumpy clay pot
    veleta.rs        La Veleta Mareada (Spanish floor 4 boss): a dizzy weathervane
    despertador.rs   El Despertador Dormilón (Spanish floor 5 boss): a sleepy alarm clock
    unwrapper.rs     the Unwrapper (floor 5 boss): an unravelling mummy
    lich.rs          the Lifetime Lich (floor 6 boss): a hovering crowned skeleton
    tiles.rs         floor/wall/terminal/torch drawing + glow lights; a Theme
                     per floor (Cell, Vault, Forge, Archive, Fault, Forms; Hacienda,
                     Mercado, Cocina, Pueblo, Posada for Spanish), chalkboards
    particles.rs     sparks/confetti bursts, dust puffs, torch embers
  editor/
    buffer.rs        text model: cursor, selection, undo, indent, pairing (pure)
    highlight.rs     Rust syntax tokenizer with multi-line state (pure)
    analysis.rs      code assist: definitions + scopes, name resolution, light type
                     inference; hover cards, go to definition, references, completion (pure)
    stdlib.rs        keywords, primitives and the std API the curriculum uses, each
                     tagged with its Book section (completion never offers later ones)
    repeat.rs        key auto-repeat timing (pure)
    widget.rs        EditorView: input mapping + rendering + diagnostics squiggles,
                     hover card, completion popup, reference highlights
  audio/
    synth.rs         DSP: band-limited oscillators, SVF filter, envelopes, WAV encode (pure)
    music.rs         the two Songs (Explore, Boss), composed in code (pure;
                     Renderer renders bar by bar so the web build can spread it out)
    voices.rs        acoustic voices (pure): Karplus-Strong pluck, brass,
                     bowed strings, marimba, shaker, cajón
    fiesta.rs        the Spanish songs (3/4): arrangement tables + bar renderer,
                     sharing music.rs's Mix, delay and loop wrap
    sfx.rs           sound effects (pure)
    mod.rs           runtime: load, play(Sfx), music render jobs, set_song +
                     crossfade, F10 toggle
  compiler/mod.rs    CompileJob + CompilerStatus: thread + local rustc on
                     desktop, HTTP to tlor-server on the web
crates/tlor_compiler/src/
  lib.rs             RunRequest, RunOutcome, WireRequest, Health (serde)
  runner.rs          rustc invocation, temp dir, timeouts, libtest parsing
  diagnostics.rs     --error-format=json → Diagnostic
crates/tlor_server/src/main.rs   POST /api/run, GET /api/health, static files
web/                 index.html + tlor.js (miniquad plugin) for the web build
scripts/
  build-web.sh       → dist/ (wasm + macroquad JS bundle + web/*)
  webshot/           headless-Firefox canvas screenshots of the web build
build.rs             embeds content/ (see content.rs)
  puzzle/mod.rs      Puzzle schema (TOML), Check kinds (compiles, stdout,
                     tests, mutants), forbid lists, grading → Verdict
  spanish/mod.rs     Spanish track (pure): Track, Lesson/Exercise/Quiz schema,
                     grading (accents, typos), vocab levels, LineInput
  world/mod.rs       Room from ASCII map, Tile, collision; rooms chain by
                     `next` (FIRST_ROOM, Room::load_id); side `[exits]`, way back `<`
  world/graph.rs     pure room graph: parents, arrival spots, floor map layout
  scenes/
    mod.rs           Scene enum, Transition, GameState (shared across scenes)
    title.rs         title screen: pick a track (Ferris/Rust or Lupita/Spanish)
    leccion.rs       Spanish lesson screen (also boss rounds and bug quizzes)
    cuaderno.rs      Tilde's notebook (Tab on the Spanish track): word table
                     filtered by topic and proficiency; hosts the flashcards
    tarjetas.rs      Tilde's flashcards (the notebook's second tab)
    explore.rs       dungeon exploration; owns Doc, the open TerminalScreen
                     and the open CodexView (drawn on top of both)
    codex.rs         the Codex overlay: page list + page + Doc's remark
    pause.rs         the pause menu overlay (ESC): settings, Codex, title, quit
    floormap.rs      the map overlay (M): every floor, its rooms, room details
                     (puzzles/lessons, boss) and fast travel to visited rooms
    study.rs         the "Read first" card: links to the room's Book sections,
                     their chapters and the whole Book (auto on new sections, R)
    quiz.rs          the bug quiz overlay: code, shuffled choices, explanation
    terminal.rs      puzzle screen: prompt/hints, editor, output panel, mascot
content/
  puzzles/floorNN/NNN_slug.toml    one puzzle per file
  floors/fNN_slug.toml             one room per file
  codex/CCSS_slug.toml             one Codex page per concept tag (CC = chapter)
  bosses/fNN_name.toml             a boss: stage puzzle ids, taunts, reactions
  quizzes/floorNN/NNN_slug.toml    a bug quiz: predict the output / spot the error
  espanol/lessons|quizzes/floorNN/ Spanish lessons and bug quizzes (docs/SPANISH.md)
assets/fonts/        Grenze, Atkinson Hyperlegible Next, JetBrains Mono (Latin
                     subsets) + OFL licences, embedded with include_bytes!
docs/design/         UI design spec (DESIGN.md, SCREENS.md) + mockup PNGs
tests/
  puzzles.rs         validates ALL content against the real compiler
examples/
  export_audio.rs    render music + SFX to WAV and print a loudness/loop analysis
docs/                DESIGN, CURRICULUM, SPANISH, ARCHITECTURE, ROADMAP, WEB
.claude/skills/      workflows for Claude sessions
```

## Key design decisions

| Decision | Why |
|---|---|
| **Local `rustc`, not an embedded interpreter** | Real errors and real semantics, at zero cost. Learners of Rust will have it installed. Located via `$TLOR_RUSTC`, then `PATH`, then `~/.cargo/bin/rustc`. |
| **Single-file `rustc`, not `cargo`** | ~5x faster, no `Cargo.toml` needed, no network. The cost is no external crates; puzzles use `support` code instead (planned). |
| **Compile off the frame loop** (`CompileJob`) | The render loop must never block. Desktop: a worker thread; web: an HTTP request to `tlor-server`. Either way the scene polls each frame and shows "compiling...". |
| **Same runner everywhere** (`tlor_compiler`) | Desktop and the web server produce identical `RunOutcome`s (JSON on the wire), so grading and the UI don't care where code ran. |
| **Content embedded at build time** | No file I/O at runtime: required on the web, and the desktop binary runs from any directory. `tests/puzzles.rs` checks embedded == disk. |
| **`platform` module for target differences** | Config, storage and HTTP have one API; `#[cfg(target_arch = "wasm32")]` lives there and in a few backends (`compiler`, `audio`), not in scenes. |
| **Saves: dirty flag + per-frame autosave** | Code sets `gs.save.dirty`; `save::autosave` writes once per frame at most. Drafts sync after 1 s without typing (and on run/close). Dev-hook runs never touch the real save. |
| **Hidden tests appended after player code** | Diagnostic line numbers match the editor exactly. Spans pointing into hidden code get `line: None`. |
| **Data-driven content (TOML)** | Content can be authored without touching code, and it's validated by `tests/puzzles.rs`. |
| **Scene enum + `update`/`draw` split** | `update(&mut self, dt, &mut GameState) -> Option<Transition>` does input and simulation. `draw(&self, &GameState)` renders and never mutates. |
| **Virtual resolution** (`view.rs`) | On HiDPI displays macroquad reports a logical screen size, and layout code would otherwise break. Everything is laid out in 1280x720 and scaled. |
| **Procedural art, no textures** | Crisp at any scale, animatable per part, no asset pipeline. |
| **Synthesized audio, no audio files** | Same philosophy as the art: music and SFX are code, rendered to WAV in memory at startup and loaded with `load_sound_from_bytes`. |
| **Custom editor, not egui** | Full control over look (rune slab), inline diagnostics and game feel. Pure buffer logic is unit-tested. |
| **Fonts and sounds are leaked (`&'static`)** | Dropping them at process exit, after macroquad's contexts are gone, segfaults. |

## Main loop

```rust
loop {
    let dt = get_frame_time().min(1.0 / 20.0);   // clamp: no tunneling after stalls
    if let Some(t) = scene.update(dt, &mut gs) { /* switch scene / quit */ }
    save::autosave(&mut gs);                     // if dirty
    view::begin_frame();                         // sets the virtual camera
    scene.draw(&gs);
    view::end_frame();                           // framebuffer alpha → 1 (web compositing)
    next_frame().await;
}
```

## Dev hooks (env vars; on the web the same keys as URL query `?scene=…`)

| Var | Effect |
|---|---|
| `TLOR_SCENE=study` (+ `TLOR_ROOM`) | The "Read first" card for that room, every section new. Other dev scenes mark all sections seen so the card stays away |
| `TLOR_SCENE=explore\|explore-near\|terminal\|terminal-error\|terminal-tests\|terminal-solved` | Start in floor 1; `terminal*` opens a terminal, the suffixed ones also compile starter/solution |
| `TLOR_SCENE=boss-beaten` (+ `TLOR_ROOM`) | The boss room with every round won (defeat pose) |
| `TLOR_TRACK=spanish` | Play the Spanish track (`TLOR_ROOM` then names an `es…` room) |
| `TLOR_SCENE=leccion\|leccion-right\|leccion-wrong\|leccion-type` | Spanish: open station `TLOR_STATION` at exercise `TLOR_EXERCISE` (notes if unset), answered or with `TLOR_TEXT` typed |
| `TLOR_SCENE=rank-up` (+ `TLOR_XP=350`) | the level-up banner; `TLOR_XP` alone sets the track's XP in any scene |
| `TLOR_SCENE=tarjetas` (+ `TLOR_FLIP=1`) | Spanish: flashcards with every word met |
| `TLOR_SCENE=cuaderno` (+ `TLOR_TOPIC=Food`, `TLOR_BAND=learning`) | Spanish: the notebook's word table, filtered (the filters also pick the `tarjetas` deck) |
| `TLOR_HINTS=n` | Reveal n hints in the opened terminal |
| `TLOR_SAVE=1` / `TLOR_NO_SAVE=1` | Force saving on (even in dev scenes) / off |
| `TLOR_DATA_DIR=dir` | Where the desktop save lives |
| `TLOR_SCREENSHOT=path.png` | Save a PNG once ≥60 frames have passed and nothing is compiling, then exit. Audio plays at volume 0 |
| `TLOR_WAIT_MUSIC=1` | Screenshot also waits until the music has rendered and started (tests the audio path) |
| `TLOR_MUTE=1` | No audio at all |
| `TLOR_RUSTC=/path/to/rustc` | Override the compiler |
| `TLOR_PUZZLE=f01-002` | `tests/puzzles.rs`: validate only puzzles with this id prefix |

## Planned modules (see ROADMAP)

- `quiz/`: multiple-choice "bug" encounters.
- `floor.rs`: a multi-room floor graph with room transitions.
