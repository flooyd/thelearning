---
name: design-system
description: Use when designing, laying out or restyling any UI in The Learning of Rust, such as HUDs, menus, the puzzle terminal, dialogs, toasts, banners, new screens or text styling. Covers the three typefaces and type scale, design tokens, the `ui::` component kit (plate, eyebrow, chip, keycap, diamond, cards, rich text), layout rules, and checking screenshots against the mockups.
---

# Design system: "Illuminated terminal"

The dungeon is an old library and the terminals are its scribes. **Headers**
are set like a bound tome, **code** looks like a modern editor, and
**anything the player reads to learn** is set for legibility first.

Sources of truth, in order:

1. `docs/design/mockups/*.png`: what it should look like. If a number and a
   PNG disagree, the PNG wins.
2. `docs/design/SCREENS.md`: exact coordinates for the title, explore HUD
   and terminal.
3. `docs/design/DESIGN.md`: the rationale, tokens and component specs.
4. `src/ui.rs` and `src/view.rs`: the implementation. Reuse it; don't
   re-derive it.

`docs/design/mockups/mockups.html` is the HTML/CSS the PNGs were rendered
from. Open it to read exact CSS values for a component.

## 1. Typefaces: three voices, one job each

| Face (`view::Face`) | Font | Use for |
|---|---|---|
| `Display` | Grenze 800 | "RUST" wordmark (168), banners (44), "Solved" (40), "+XP" (30) |
| `Heading` | Grenze 600 | Puzzle title (32), HUD room name (26), tracked kicker (34) |
| `Body` / `BodyBold` / `BodyItalic` | Atkinson Hyperlegible Next | Prompts (17/25), hints, lessons, bubbles, toasts (15/21), meta (13–14), labels (700, 12) |
| `Mono` / `MonoBold` | JetBrains Mono | Editor (17/26), output (14/20), keycaps, XP numbers, `§4.2`, timings (700/400, 12–13) |

Rules:

- **Grenze is for titles only.** Never set a sentence in Grenze.
- **Anything you read to learn uses Atkinson**: prompts, hints, lessons,
  errors' messages and Ferris's lines.
- **Mono for anything that is code or a number the player compares**, such
  as line:col, XP values, timings, `§` refs and keys.
- **LABEL** = Atkinson 700, 12 px, UPPERCASE, +0.14em tracking
  (`ui::eyebrow`). Chips use +0.10em.
- Fonts are a Latin subset. Characters outside Latin-1 and common
  punctuation (box drawing, emoji, CJK) render as nothing. Keep UI strings
  ASCII plus `· § × — …` (Spanish text may use all of Latin-1: á ñ ¿ ¡ « »;
  "→" is tofu, so use "»"). If you need more glyphs, swap in the full TTFs
  from Google Fonts under the same file names.

## 2. Drawing text

All under `view` (virtual 1280×720 coordinates; never `draw_text`):

| Call | `y` means |
|---|---|
| `text_face(s, x, y, size, color, face)` | **baseline** |
| `text_top(s, x, top, size, color, face)` | **top of caps** (how specs give y) |
| `text_tracked(s, x, y, size, tracking_em, color, face)` | baseline. Returns the width. |
| `measure_face`, `measure_tracked`, `cap_height(size, face)` | for laying out |

- To **vertically centre** text in a box of height `h` at `top`, use
  `base = top + (h + cap_height(size, face)) / 2.0`. Keycaps, chips, tabs
  and pills all do this.
- **Right-aligned rows** (header chips, controls): walk from the right edge
  with `x -= width` and measure first. `ui::chip_width`,
  `ui::keycap_width` and `ui::key_hints_width` exist for this.
- `view::text`/`measure`/`mono` are thin wrappers (Body / Mono) kept for
  convenience.

### Rich text (authored strings)

`ui::rich_wrapped(text, x, top, size, line_h, max_w, color)` returns the y
below the block. It understands:

- `` `code` `` becomes an inline code chip: JBM size−2, `SYN_TYPE` on
  `EDITOR_BG` with an `INLINE_CODE_BORDER` hairline.
- `**bold**` becomes Atkinson 700 in `BONE`.
- A blank line is a paragraph gap. A line indented 4 spaces is verbatim
  mono code.

Run TOML prose through `ui::reflow` first; it joins hard-wrapped lines. Use
`rich_height` / `rich_width` to size containers (bubbles, cards, toasts)
**before** drawing them. Puzzle authors should write `` `identifiers` ``
in backticks; it's part of the visual language.

## 3. Colour tokens (`art/palette.rs` only)

State colours mean the same thing everywhere. Don't reuse them decoratively:

| Token | Meaning |
|---|---|
| `RUNE_GLOW` teal | interactive / unsolved / "you can act here" |
| `RUNE_SOLVED` green | solved / passing / open |
| `ERROR_RED` | doesn't compile / test failed |
| `WARN_GOLD` | compiles but wrong, warnings, hints, XP |
| `FERRIS` orange | brand: the wordmark, the primary call to action, Ferris's bubble |
| `ES_GREEN` | the Spanish track's brand: used where the Rust track uses `FERRIS` (title accent, Spanish screens, Tilde) |

Neutrals:

| Token | Use |
|---|---|
| `BONE` | titles and emphasis (titles are **always** BONE; state goes in a chip) |
| `TEXT` | body |
| `TEXT_DIM` | secondary |
| `TEXT_FAINT` | locked / disabled / tertiary |

Surfaces:

| Token | Use |
|---|---|
| `VOID` | backdrops, consoles |
| `UI_BG` | bubbles, pills |
| `UI_PANEL` | plates |
| `UI_PANEL_HI` | tab strips, keycap faces |
| `EDITOR_BG` | code, tracks |

Lines are `UI_BORDER` and `INLINE_CODE_BORDER`; rivets are `RIVET`.

Tint recipe: chip fill is `with_alpha(c, 0.14)`. Cards and selected rows
are `0.06–0.10`. Card borders are `0.35–0.45`.

## 4. Component kit (`src/ui.rs`)

| Need | Call | Notes |
|---|---|---|
| Rounded rect | `rrect`, `rrect_lines` | Seam-free with translucent colours. The outline sits inside the rect. |
| Dashed outline | `dashed_rect` | Locked hints, target highlight |
| Panel | `plate(x,y,w,h,radius,rivets)` | Shadow + fill + 2px border + top highlight. Rivets only on big plates. |
| Section label | `eyebrow(s, x, top, color)` | The section's state colour, or `TEXT_DIM` |
| Status | `chip(label, color, x, top, diamond)` | h24. Uppercase is applied for you. |
| Key | `keycap(key, x, top, edge)` | h22 with a 3px lip. Pass a state colour as `edge` when the key belongs to a coloured element (E in the teal pill, ENTER in the orange CTA). |
| Key + label rows | `key_hints(&[(key, label)], x, top, label_size, gap, color)` | Footers, controls |
| Progress / rating | `diamond(cx, cy, r, color, filled)` | Filled = done, outline = pending. Difficulty is 5 diamonds, r 6, 14 apart. |
| Bar | `progress_bar(x,y,w,h,frac,fill)` | XP |
| Inline code | `inline_code(code, x, baseline, size, alpha)` | Usually via `rich_wrapped` |

Composite patterns live with their screen (`hint_card`, `lesson_card` and
`console_box` in `scenes/terminal.rs`; `draw_interact` and `draw_banner` in
`scenes/explore.rs`). If a second screen needs one, **move it into
`ui.rs`** rather than copy it.

Soft lights and glows: `tiles::draw_glow` (a vertex-coloured mesh). Don't
stack many faint circles. Below about 1/255 alpha per layer they round away
in the 8-bit framebuffer, and above that they band.

## 5. Layout rules

- **Hierarchy on every surface:** eyebrow → title (Grenze) → body
  (Atkinson). If a panel has no eyebrow, ask whether it needs one.
- **Keys are always keycaps**, never "[F5]" or "press F5" in prose. In
  rich text, `` `F5` `` gives a code chip, which is fine inline.
- **State is shown in three places at once:** a chip, a border colour and
  the active tab. Never by title colour alone.
- **Spacing:** use a 4 px grid. Common gaps: 8 (between cards), 16 (chip
  row), 22 (section gap, footer key gap), 24 (inside plates). Plates' inner
  padding is 16–28.
- Keep **everything inside its plate.** The old footer below the panel was
  a bug. Text must not cross a rule or plate edge. Clip or summarise ("2
  earlier hints hidden") instead.
- **The output panel picks its tab automatically** from the result. Don't
  add modes the player must switch.
- Dynamic text (titles, messages) must survive 2× length. Measure, then
  wrap, truncate or shrink. Don't assume the mockup's string.
- Motion is small and purposeful: pulse (borders, target squares), fade
  (bubbles, banners, controls hint) and bursts on success. Nothing blinks.

## 6. Adding a new screen or element

1. **Sketch the spec first.** Write a table like `docs/design/SCREENS.md`
   (rects, faces, sizes, colours, states) and add it to that file.
2. Build from the kit. New primitives go in `ui.rs` with a doc comment and,
   if they hold logic (parsing, wrapping), a unit test. Pure logic helpers
   like `parse_rich`, `snippet_lines` and `focus_window` are unit-tested.
   Keep it that way.
3. Add a `TLOR_SCENE` hook (and `TLOR_HINTS`-style knobs) that puts the
   screen in each interesting state, and list it in the `verify-game` skill.
4. Screenshot every state (`verify-game`) and **compare it side by side with
   the mockup**: read the mockup PNG, then yours. The mockups are 2×
   (2560×1440), so halve their pixel positions to get virtual coordinates.
   Check alignment, sizes, colour and what's missing. Iterate.
5. If you add a token, add it to `palette.rs` with a doc comment and to
   the table above.

## 7. Gotchas

- `draw_poly(…, rotation=0°)` with 4 sides is already a diamond (a vertex
  at the top). 45° gives a square.
- Opaque elements (keycaps) can't fade by alpha because the face and lip
  overlap. Draw them, then cover them with a `VOID` rect whose alpha goes
  up (see the controls hint in `explore.rs`).
- Tracked text is drawn per glyph, so kerning is lost. Use it only for
  caps labels.
- `chip` multiplies its fill alpha by the colour's alpha, so
  `with_alpha(c, a)` fades the whole chip.
- Translucent fills over each other compound. Draw the backdrop once.
