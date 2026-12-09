# The Learning of Rust: Game Design

## Pitch

Ferris wakes up at the bottom of a dungeon. The only way out is up, one
floor at a time, and every door is sealed by a puzzle that has to be solved in
real Rust, compiled by a real `rustc`. The floors follow **The Rust Book**
chapter by chapter, and the data structures and algorithms each chapter makes
possible are introduced alongside it. By the time Ferris reaches the surface,
the player has worked through the whole Book and a solid DSA foundation.

## Pillars

1. **Real Rust, real compiler.** Players never type pseudo-code. Every answer
   is compiled by the player's own `rustc`, and compiler errors are shown in
   full. Reading compiler errors is a skill the game teaches deliberately.
2. **Follow the Book.** The curriculum mirrors The Rust Book's order
   (docs/CURRICULUM.md). Every puzzle cites its Book section, so a player can
   read along and a stuck player always knows where to look.
3. **DSA when the tools exist.** A DSA problem appears only once the player
   has learned the language features it needs. For example, linked lists come
   with `Box` in Ch 15, and hash-map problems come with Ch 8.
4. **Learning is power.** Concepts the player masters become Ferris's
   abilities in the world. The world opens up because the player learned
   something, not because they ground XP.
5. **Charming, readable, calm.** Procedural vector art, a warm dungeon palette
   and an expressive Ferris. Failing never costs anything: there are no lives
   and no timers on learning puzzles.

## Core loop

```
explore floor ─▶ find terminal / bug / gate ─▶ open editor ─▶ write Rust
      ▲                                                          │
      │                                           compile + hidden tests
      │                                                          │
 new ability / door opens / XP ◀──── solved ◀─────────────────── ┤
                                                                 ▼
                                    compiler errors, hints, retry (free)
```

## The world

- **Top-down, room-based dungeon.** Each *floor* is a Book chapter or group of
  chapters, made of several *rooms* (ASCII maps in `content/floors/`).
- **Floor structure:** an entrance hall with an NPC tutor, 3 to 6 puzzle rooms,
  optional side rooms (bonus DSA and lore), and a **boss gate**.
- **Exits:** a room's door opens when its required terminals are solved.
  Optional terminals give XP and cosmetics.

### Encounters

| Encounter | What it is | Check type |
|---|---|---|
| **Rune terminal** | The standard puzzle: a prompt, starter code and hidden tests. | `stdout` / `tests` / `compiles` |
| **Broken mechanism** | Code that doesn't compile; fix it with the smallest change. Teaches reading errors. | `compiles` (+ tests) |
| **Bug swarm** (roaming enemies) | Quick-fire challenges: predict the output, spot the error, pick the type. Multiple choice, under 30 s. | quiz (M3) |
| **Boss gate** | A multi-stage puzzle that combines the whole floor. Each stage hits the boss and the stages build on each other. | `tests` × N stages |
| **Archive tome** | Optional reading: a short Book excerpt or summary with a link to the real section. | none |

### Bosses (one per floor)

Each boss personifies the floor's hardest idea. Examples: **The Borrow
Checker** (Ch 4: a stern but fair warden who explains each rejection), **The
Unwrapper** (Ch 9: panics everywhere until you handle errors), **The Lifetime
Lich** (Ch 10), **The Deadlock Twins** (Ch 16).

## Ferris's abilities (learning = traversal)

Abilities unlock on floor completion and gate optional areas on earlier
floors, so backtracking with new knowledge is rewarded (metroidvania-lite).

| Floor / Ch | Ability | World effect |
|---|---|---|
| 1 (Ch 1–3) | **Snap** | Interact with terminals and levers (default). |
| 2 (Ch 4) | **Borrow** | Look at or read an item without picking it up: peek into sealed chests. |
| 2 (Ch 4) | **Clone** | Duplicate a key, at an XP cost (cloning isn't free!). |
| 3 (Ch 5–6) | **Match** | Open pattern locks: doors that accept one of several shapes. |
| 5 (Ch 9) | **`?` Dash** | Short dash that "propagates" through hazard tiles. |
| 9 (Ch 15) | **Box** | Carry a heavy block (a heap allocation!) to press switches. |
| 10 (Ch 16) | **Spawn** | Summon a helper crab to hold a switch while Ferris moves (threads). |

## Progression and stats

- **XP** from puzzles, with a bonus for a first try with no hints. XP raises
  **Level**, which is cosmetic and adds hint tokens.
- **Hint tokens**: each puzzle has 2 to 3 progressive hints. Hints are always
  available; tokens only affect the "no hints" bonus.
- **Doc and the Codex**: Doc, a small hovering computer, follows Ferris,
  comments in typewriter bubbles and *is* the encyclopedia. Each puzzle tags
  concepts; each concept has a Codex page (explanation, example, Book
  section) that unlocks when the player first meets it in a terminal.
  Later: a "mastered" state per concept.
- **Save file**: solved puzzle ids, the player's last code per puzzle, XP and
  abilities. Stored as TOML in the platform data dir (M2).

## The editor (the heart of the game)

A custom in-game code editor (not egui) styled like a glowing rune slab:

- Monospace font, line numbers, syntax highlighting (keywords, types,
  strings, comments, macros, lifetimes).
- Caret, selection, copy/paste (system clipboard), undo/redo, auto-indent,
  bracket pairing, Tab = 4 spaces.
- Compiler errors shown **inline**: red underline on the span, a gutter
  marker, and the full `rendered` diagnostic in a bottom panel. The error code
  (E0382...) links to an explanation from `rustc --explain`.
- Panels: **Prompt** (left), **Code** (center), **Output / Tests / Errors**
  (bottom), and **Hints** (toggle).
- F5 / Ctrl+Enter = compile & run, F1 = next hint, F8 = next error,
  F2 = reset to starter (undoable), Esc = back to dungeon (code is kept).

## The compiler

The game shells out to the player's local `rustc` (decision made at kickoff:
offline, real errors, no network). See the `compiler-sandbox` skill.

- Code is compiled in a fresh temp dir with `--edition 2024
  --error-format=json`. Hidden tests are appended in a `#[cfg(test)]` module
  *after* the player's code, so error line numbers match the editor.
- There are hard timeouts on compile (30 s) and run (5 s). Output is captured
  to files, capped at 64 KiB.
- If `rustc` is missing, the title screen says so and links to rustup.rs.
- **Trust model:** the code the player runs is their own code on their own
  machine, with the same trust as `cargo run`. Puzzle content ships with the
  game and is trusted.

## Art direction

- **Procedural vector art only**: no textures. Everything is drawn from
  macroquad primitives (`src/art/`) and is crisp at any resolution.
- Ferris has a two-pass ink outline, highlight and shine, blinking eyes, a
  walk cycle, claw snaps, a joy hop, and squash and stretch.
- The palette lives in `src/art/palette.rs`: dark violet stone, warm torch
  orange, teal rune glow (unsolved) and green (solved), red errors, gold
  warnings.
- Lighting is additive-looking glow circles drawn in a separate *lights pass*.
- Fixed 1280×720 virtual resolution, letterboxed (`src/view.rs`).

## Audio

Everything is synthesized in code (`src/audio/`); there are no audio files.

- **Music: "Rust Never Sleeps"**: 120 BPM, A minor, 2:24, seamless loop.
  Techy synthwave: punchy kick, clap, hats, sidechained saw bass, a 16th
  pulse arpeggio through a ping-pong delay, a detuned-saw pad and a lead.
  Structure: intro → groove → theme (lead) → breakdown (new chords, clap
  roll, riser) → drop → outro that strips back into the intro. It plays on
  the title screen and in the dungeon; F10 toggles it.
- **SFX:** terminal open/close (rising/falling blips + whoosh), mechanical
  keyboard clicks while typing (5 random variants; separate space, enter and
  backspace sounds), compile charge-up, success chime with sparkle, error
  buzz, softer "wrong answer" tone, hint bell, claw snap.
- Later: a second track for later floors and boss fights; volume settings.

## Out of scope (for now)

Multiplayer, user-made puzzle sharing, web/WASM build (no `rustc` in the
browser; might use the Playground API there later), and mobile.
