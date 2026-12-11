---
name: verify-game
description: Use before declaring any change to The Learning of Rust done, and whenever asked to test, check, screenshot or verify the game. Runs format, lint, unit and content tests, then captures and inspects screenshots of each affected scene.
---

# Verify the game

A change is done only when **all** of these pass and you have **looked at**
the screenshots for anything visual. Report failures honestly, with output.

## 1. Static checks and tests

```sh
export PATH=$HOME/.cargo/bin:$PATH
cd <repo root>
cargo fmt --all
cargo clippy --workspace --all-targets 2>&1 | grep -E "^(warning|error)" -A6   # must print nothing
cargo test --workspace 2>&1 | grep -E "test result|FAILED|panicked"             # all ok
cargo build --release --target wasm32-unknown-unknown 2>&1 | grep -E "^(warning|error)" -A6  # web still builds
```

`cargo test` includes `tests/puzzles.rs`, which compiles every puzzle's
solution and starter with the real `rustc`. It needs `rustc` and takes a few
seconds per puzzle.

## 2. Screenshots (for any change that affects rendering or a scene)

The game has dev hooks: `TLOR_SCENE` picks the start scene, and
`TLOR_SCREENSHOT` saves a PNG once at least 60 frames have passed **and**
no compile is running, then exits. Audio plays at volume 0 in these runs.

```sh
cargo build -q
OUT=<scratchpad dir>          # use the session scratchpad, not the repo
for s in title explore explore-near terminal terminal-error terminal-tests terminal-solved codex terminal-codex; do
  TLOR_SCENE=$s TLOR_SCREENSHOT=$OUT/$s.png timeout 20 ./target/debug/the_learning_of_rust
done
```

| `TLOR_SCENE` | Shows |
|---|---|
| (unset) | Title screen |
| `explore` | Floor 1, Ferris at spawn, room banner, HUD |
| `explore-near` | Ferris next to terminal 2: interact pill and target square |
| `terminal` | Floor 1 with puzzle terminal 0 open (fresh editor) |
| `terminal-error` | Terminal 1, starter compiled: compile error, squiggles, rendered diagnostic |
| `terminal-tests` | Terminal 2, starter compiled: failing hidden tests + panic details |
| `terminal-solved` | Terminal 0, solution compiled: success state, lesson, particles |
| `codex` | Doc's Codex over the dungeon, every page unlocked, 3 read (NEW chips); `TLOR_CODEX=<page id>` picks the page |
| `boss` | The Jailer's Hall with the boss terminal open; `TLOR_STAGE=n` picks the stage (earlier ones count as solved) |
| `boss-hit` | ... with the stage's solution compiled: the hit reaction; on the last stage, the defeat. With a late `TLOR_SHOT_FRAMES` you see the next stage load |
| `boss-room` | The Jailer in his hall; `TLOR_STAGE=4` shows him beaten, stepped aside, door open |
| `abilities` | Floor 2's Mirror Hall (or `TLOR_ROOM`) with the clone on a plate, the relic borrowed and Ferris below a chest: bars, seal, relic and the chest pill |
| `quiz` | A bug's quiz in the Guard Room (or `TLOR_ROOM`); `TLOR_QUIZ=<id>` picks it. `quiz-right` / `quiz-wrong`: answered (squash, or the explanation and the error line marked) |
| `pause` | Floor 1 with the pause menu open. `TLOR_CODE_SIZE=small\|medium\|large` (any scene) overrides the code-size setting; check terminals at Large |
| `terminal-codex` | Terminal 1 open, then F3: Codex with only that puzzle's pages unlocked (locked rows) |
| `terminal-hover` | Terminal `TLOR_STATION` (default 0; `TLOR_STATION` also picks the terminal for `terminal`, `terminal-error`, `terminal-tests` and `terminal-solved`) with the code-assist card pinned on the last occurrence of `TLOR_TEXT` (default `main`), references highlighted |
| `terminal-complete` | ... with `TLOR_TEXT` typed on a new line in `main` and completion open (e.g. `let n = Pl`, or `s.` after a `let s = String::from("a");` line) |
| `boss-beaten` / `boss-rematch` | The boss room with every stage won, hero by the boss (its Rematch pill); ... and the rematch's first stage open |
| `study` | The "Read first" Book card for `TLOR_ROOM` (every other dev scene skips the card) |
| `map` | The floor map over `TLOR_ROOM` (rooms before it cleared); `TLOR_MAP_FLOOR=n` shows floor n, `TLOR_MAP_CARD=i` hovers a room (detail panel, Travel) |
| `rank-up` | The level-up banner; `TLOR_XP=N` sets the track's XP (also changes the HUD bar in any scene) |

**Spanish track:** add `TLOR_TRACK=spanish` and a Spanish `TLOR_ROOM`
(`es01-vestibulo`, `es02-mercado`, `es03-cocina`...). `explore`, `quiz*`,
`map`, `boss*` and `rank-up` then show Lupita, Tilde and the Spanish room.

| `TLOR_SCENE` | Shows |
|---|---|
| `leccion` | Lesson `TLOR_STATION` (0-based station in the room): its notes, or exercise `TLOR_EXERCISE` (0-based) |
| `leccion-right` / `leccion-wrong` | ... that exercise answered right / wrong (the answer and `explain`) |
| `leccion-type` | ... with `TLOR_TEXT` typed in (accents, long answers) |
| `cuaderno` | Tilde's notebook (word table); `TLOR_TOPIC=Food`, `TLOR_BAND=learning` filter it |
| `tarjetas` | Flashcards (every word met; same filters); `TLOR_FLIP=1` shows the back |

Doc's speech bubbles are timed: add `TLOR_SHOT_FRAMES=n` to shoot later
(the game runs well above 60 fps here; on this machine Doc's intro line in
`explore` is mid-sentence around 420 to 520 frames).

Add `TLOR_ROOM=<room id>` (e.g. `f01-counting-house`) to start any of these
in another room (`TLOR_STAGE=n` with a boss room for that boss); `terminal*` scenes then open that room's terminals.
Add `TLOR_HINTS=n` to any `terminal*` scene to reveal n hints (hint cards).
For UI, compare each screenshot with its mockup in `docs/design/mockups/`
(see the `design-system` skill).

Then **Read each PNG** and critique it. Is the layout inside 1280x720? Is
text overflowing or clipped? Is the art clean (outlines, no square-clipped
glows)? Is the palette consistent? Is anything missing? Fix what you see
and re-shoot.

If a new scene or state matters (the editor with errors, a boss), **add a
`TLOR_SCENE` value for it** in `main.rs` and in this table. Cheap hooks
make every later session faster.

Needs a display (`DISPLAY` or `WAYLAND_DISPLAY`). If there's none, say that
screenshots were skipped; don't claim they passed.

## 2b. The web build (when engine, platform, save, compiler or UI code changed)

```sh
scripts/build-web.sh
cargo build -p tlor_server && (./target/debug/tlor-server --web dist > $OUT/server.log 2>&1 &)
scripts/webshot/shot.sh $OUT/web-title.png "" 5
scripts/webshot/shot.sh $OUT/web-error.png "scene=terminal-error&hints=1" 8   # compiles via the server
```

The same dev hooks work as URL query keys (`scene`, `hints`, `save`,
`mute`). `shot.sh` needs headless Firefox. It can't use Firefox's own
`--screenshot` (that can't see WebGL), so the page POSTs its canvas instead.
**Read the PNGs**, as for desktop, and check `server.log` for the runs.
Stop the server afterwards (find its PID with `pgrep -x tlor-server`; never
use `pkill -f` with a pattern that also appears in your own command line).

Dev scenes don't load or write the save unless `TLOR_SAVE=1`
(`TLOR_NO_SAVE=1` forces that off for a normal start). Save paths: desktop `TLOR_DATA_DIR=$OUT/data TLOR_SAVE=1
TLOR_SCENE=terminal-solved TLOR_SCREENSHOT=…` writes `$OUT/data/tlor-save.json`.
On the web, `?save=1` does the same in `localStorage`.

## 3. Audio (when `src/audio/` or sound hooks changed)

```sh
TLOR_WAIT_MUSIC=1 TLOR_SCREENSHOT=$OUT/t.png timeout 60 ./target/debug/the_learning_of_rust; echo $?
cargo run -q --example export_audio -- $OUT/audio     # numbers: see the `audio` skill
```

Exit code 0 means the music rendered, loaded, played and the process shut
down cleanly. Exit code 139 is a segfault, usually a dropped `Sound`/`Font`.

## 4. Interactive behavior

Screenshots don't test input. For input changes (movement, editor keys),
prefer unit tests on the pure logic (the editor buffer and the like). If
something can only be checked by playing, tell the user exactly what to try
in `cargo run`.

## 5. Report

Summarize what you ran and the results: test counts, clippy clean, and
which screenshots you checked and what they showed.
