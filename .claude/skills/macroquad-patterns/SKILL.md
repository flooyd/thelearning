---
name: macroquad-patterns
description: Use when writing or changing engine-level code in The Learning of Rust with macroquad 0.4, such as scenes, input, text, cameras, the main loop, the editor widget or UI layout. Lists project conventions and verified macroquad gotchas (HiDPI, ellipse radii, degrees, key repeat, clipboard).
---

# macroquad patterns (0.4.16)

Read the macroquad source when unsure. It's small and readable:
`~/.cargo/registry/src/*/macroquad-0.4.*/src/` (shapes.rs, text.rs,
input.rs, camera.rs). Don't guess APIs from memory; verify them with grep.

## Project conventions

- **Scenes:** each scene is a struct in `src/scenes/` with
  `update(&mut self, dt, &mut GameState) -> Option<Transition>` and
  `draw(&self, &GameState)`. Add it to the `Scene` enum (box it if it's
  large). Shared progress goes in `GameState`, never in globals.
- **Overlays** (terminal, pause, dialogue) are `Option<...>` fields on the
  scene. While an overlay is open, `update` routes input only to it.
- **Pure logic stays out of macroquad.** Text buffers, tokenizers, graders
  and collision go in modules with no `macroquad::` imports, with
  `#[cfg(test)]` unit tests. `cargo test` doesn't open a window.
- **Long work goes off the frame loop**, and the game also runs in a browser
  (wasm32: **no threads, processes, files or `Instant`**). Desktop: spawn a
  `std::thread` and poll an `mpsc` receiver each frame. Web: split the work
  into steps with a per-frame time budget (`music::Renderer`) or use
  `platform::HttpRequest`. See `compiler::CompileJob` for both. Never
  `.join()` or `recv()` in `update`. Target differences belong in
  `platform/` (config, storage, HTTP), not in scenes. After touching engine
  code, check `cargo build --target wasm32-unknown-unknown` too.
- **Logging:** `eprintln!` is invisible on the web; use
  `macroquad::logging::info!` when it should show in the browser console.
- **dt is clamped** to 1/20 s in main. Use `dt` for all motion, and use
  exponential smoothing `x += (target - x) * (dt * k).min(1.0)` for
  easing.

## Coordinates and HiDPI (verified on this machine)

- On a DPI-2 display macroquad reports `screen_width()` = **640** for a
  1280-wide framebuffer, **even with `high_dpi: false`**. Never lay out with
  `screen_width()`/`screen_height()`.
- Everything draws in **virtual 1280x720** (`view::W`, `view::H`).
  `view::begin_frame()` sets a letterboxed `Camera2D` every frame; main
  calls it before `scene.draw`. `view::mouse()` converts the mouse position.
- `Camera2D::from_display_rect` is **y-up**: `view.rs` flips `zoom.y`. If
  you make another camera (a render target, a minimap), remember that
  render targets flip again.
- **Text:** use `view::text_face(s, x, y, size, color, Face::…)` (baseline
  `y`) or `view::text_top` (top-of-caps `y`, how design specs give it),
  plus `view::measure_face` / `cap_height`. They rasterize at physical size
  and scale back, so text stays sharp. Plain `draw_text` under the camera
  is blurry. Wrapped and styled text goes through `ui::rich_wrapped`.
  Which face and size to use is in the `design-system` skill.
- `clear_background` clears the whole window, letterbox bars included.

## Shape API facts (degrees, radii)

- `draw_ellipse(x, y, w, h, rotation_deg, color)`: `w` and `h` are
  **radii** (semi-axes), not width and height. The rotation is in
  **degrees**.
- `draw_poly`, `draw_arc` and `draw_ellipse_lines` take rotation in
  **degrees**. `draw_arc(x, y, sides, radius, start_deg, thickness, arc_deg,
  color)`: 0° points right and 90° points down (screen y is down).
- `Vec2::from_angle(rad)` and `.to_angle()` use **radians**. Convert with
  `.to_degrees()` when you pass them to shape functions.
- Rectangles use their top-left corner. Circles and ellipses use their
  center.
- Alpha blending is on. The framebuffer stores blended alpha, which is why
  the screenshot hook forces alpha to 255.

## Input facts

- `is_key_pressed` fires **once per physical press**: OS key-repeat events
  are excluded (`repeat == false` check in lib.rs). The editor must
  implement its own repeat for arrows and backspace: track the hold time
  with `is_key_down`, wait about 0.45 s, then repeat about every 0.035 s.
- `get_char_pressed()` drains typed characters (it includes OS repeats).
  Call it in a `while let` loop every frame, and filter out control chars
  (`c.is_control()`) because Enter, Tab and Backspace are handled as keys.
- Modifiers: `is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)`.
- Clipboard: `miniquad::window::clipboard_get() -> Option<String>` and
  `miniquad::window::clipboard_set(&str)` (`miniquad` comes from the
  macroquad prelude).
- Mouse wheel: `mouse_wheel().1`.

## Resources must outlive the context (verified: segfault)

`Font` and `Sound` values that get dropped during process exit (in a
`thread_local`, a static, or `main`'s locals after the loop ends) segfault,
because macroquad's GL and audio contexts are already gone. Load them once
and **leak** them: `Box::leak(Box::new(font))` into a
`thread_local! Cell<Option<&'static T>>` (see `view::load_fonts` and
`audio::init`). Symptom: the screenshot gets written, then the process exits
with code 139.

## Text input

- When an overlay that accepts typing opens because of a key press (E opens
  a terminal), that key is **also queued as a char**. Call
  `clear_input_queue()` on open (and on close), or an `e` appears in the
  editor.
- Code assist (`editor::analysis`, pure) is rebuilt on every revision; it
  must never panic on half-typed code (a test feeds it broken snippets).
  The editor owns Esc while a popup is open: check `has_popup()` before
  treating Esc as "close" in the screen around it.
- Code text uses `Face::Mono` (JetBrains Mono, bundled; `view::mono` /
  `view::mono_advance`). The editor assumes monospace cells, and the buffer
  never stores tabs.

## Gotchas

- `#[macroquad::main(window_conf)]` needs `fn window_conf() -> Conf`.
  `sample_count: 4` gives MSAA, so edges look smooth.
- Assets: the only asset files are fonts, embedded with `include_bytes!`
  (`load_ttf_font_from_bytes`), so the binary is self-contained. Audio is
  synthesized (`audio` skill). Content TOML is read from `content/` relative to the
  working directory, so run from the repo root.
- `next_frame().await` must be reached every loop iteration, or the window
  freezes.
- There's no headless mode. Visual checks go through `TLOR_SCREENSHOT`
  (`verify-game` skill).
