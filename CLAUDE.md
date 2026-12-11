# The Learning of Rust and Spanish

A 2D top-down dungeon crawler (Rust + macroquad 0.4) in which Ferris escapes
by solving Rust puzzles compiled by the player's real `rustc`. The curriculum
follows **The Rust Book** chapter by chapter, with DSA introduced as soon as
each chapter makes it possible. A second track, picked on the title screen,
teaches **Spanish**: Lupita and her sidekick Tilde clear lessons, flashcards
and quizzes (`docs/SPANISH.md`; green, `ES_GREEN`).

Read first: `docs/DESIGN.md` (what and why), `docs/CURRICULUM.md` (Book →
floors → DSA), `docs/ARCHITECTURE.md` (code map, decisions) and
`docs/ROADMAP.md` (milestones; what's next). Spanish: `docs/SPANISH.md`.

## Commands

```sh
cargo run                                   # play
cargo test                                  # unit tests + content validation (needs rustc)
cargo test --test puzzles -- --nocapture    # validate all puzzles
TLOR_PUZZLE=f01-003 cargo test --test puzzles -- --nocapture   # one puzzle
cargo clippy --all-targets && cargo fmt
TLOR_SCENE=explore TLOR_SCREENSHOT=/abs/path.png cargo run     # screenshot, then exit
cargo run --example export_audio -- /abs/out_dir               # render + analyze audio
cargo build --target wasm32-unknown-unknown                    # web build must compile too
scripts/build-web.sh && cargo run -p tlor_server -- --web dist # play on the web: http://127.0.0.1:8787
scripts/webshot/shot.sh /abs/out.png "scene=terminal-error" 8  # web screenshot (server running)
```

It's a workspace: the game (root), `crates/tlor_compiler` (rustc runner,
shared) and `crates/tlor_server` (web compile server). Use `--workspace`
with clippy/test. Web details: `docs/WEB.md`.

`cargo` lives in `~/.cargo/bin`, which may not be on PATH in Claude's shell:
prefix commands with `export PATH=$HOME/.cargo/bin:$PATH;`.

## Skills (use them)

| Task | Skill |
|---|---|
| Starting a session / "continue" / "what's next" | `next-milestone` |
| Writing or reviewing puzzles | `add-puzzle` |
| Spanish lessons, quizzes, bosses | `add-lesson` |
| Building rooms and floors | `add-room` |
| UI: HUD, menus, terminal, text, layout | `design-system` |
| World art: Ferris, tiles, effects | `procedural-art` |
| Engine code, input, text, cameras | `macroquad-patterns` |
| Compiling/running player code, `tlor-server`, check kinds | `compiler-sandbox` |
| Music, sound effects, anything in `src/audio/` | `audio` |
| Before saying a change is done | `verify-game` |

## Hard rules

- **Curriculum order is sacred.** A puzzle with `book = "X.Y"` may only need
  concepts from sections ≤ X.Y. See CURRICULUM.md.
- **Never block the frame loop.** Compiling goes through `CompileJob`.
- **It must also run in a browser.** No threads/processes/files/`Instant`
  outside `#[cfg(not(target_arch = "wasm32"))]`; target differences go in
  `platform/`. Progress changes set `gs.save.dirty`.
- **Lay out in virtual coordinates.** Use `view::W`/`view::H` and
  `view::text_face`/`ui::*`; never use `screen_width()` or `draw_text` directly.
- **Three faces, one job each** (Grenze titles, Atkinson reading, JetBrains
  Mono code); UI is built from the `ui::` kit. See `docs/design/`.
- **Colors only from `art/palette.rs`.**
- **No asset files except fonts.** Art and audio are generated in code.
- **`update` mutates, `draw` doesn't** (`&self` in draw).
- **Puzzle ids are permanent** (save files reference them).
- Finish every change with zero clippy warnings, `cargo fmt`, a passing
  `cargo test --workspace`, a clean `cargo build --target
  wasm32-unknown-unknown`, and, for visual changes, a screenshot you've
  actually looked at.
- Update `docs/ROADMAP.md` checkboxes and its Log when a milestone item lands.
