# Design direction

**"Illuminated terminal."** The dungeon is an old library and the terminals are its scribes. Headers have the weight of a bound tome; code looks like a modern editor; everything you read to learn is set for legibility first.

What was wrong before:

- **One typeface for everything except code** (macroquad's default font). Titles, prompts, HUD and footer all had the same voice, so nothing led the eye.
- **Status by text colour alone.** The puzzle title turned teal or green; errors were coloured lines in a list.
- **The terminal footer sat outside the panel** (y≈714) at 14px, the only place keys were taught.
- **Output panel was a log.** Diagnostics, tests and stdout were all in one stream with no structure.
- **The HUD was one line** of dim text: `XP 25   terminals 1/3`.

What changes:

1. Three fonts, each with one job (below).
2. Hierarchy everywhere: **eyebrow** (small caps label) → **title** (Grenze) → **body** (Atkinson).
3. **Chips** for status (COMPILE ERROR / TESTS FAILING / SOLVED), **diamonds** for difficulty and progress, **keycaps** for controls.
4. Panels become **plates**: the existing panel + 1px top highlight + four rivets. Cheap to draw and fits the dungeon.
5. The palette stays as it is. Four tokens are added.

---

## Typography

| Role | Font | Weights shipped | File |
|---|---|---|---|
| Headers / display | **Grenze** | 600, 800 | `Grenze-SemiBold.ttf`, `Grenze-ExtraBold.ttf` |
| Code (editor, output, keycaps, numbers in HUD) | **JetBrains Mono** | 400, 700 | `JetBrainsMono-Regular.ttf`, `JetBrainsMono-Bold.ttf` |
| Everything else (prompts, hints, HUD, buttons, labels) | **Atkinson Hyperlegible Next** | 400, 400 italic, 700 | `AtkinsonHyperlegibleNext-{Regular,Italic,Bold}.ttf` |

Why these:

- **Grenze**: a condensed serif derived from blackletter. It has the old-tome flavour of a dungeon game while staying readable at 22–32px, and it's narrow, so long puzzle titles fit the header. (Cinzel is the obvious fantasy pick and reads as generic; real blackletter is unreadable at HUD sizes.)
- **JetBrains Mono** replaces Hack: taller x-height, clearer `0/O`, `l/I/1`, and `{}` / `&` / `::` that hold up at 14px. **Ligatures must stay off.** fontdue draws glyph by glyph, so they're off by default. Keep it that way.
- **Atkinson Hyperlegible Next**: made by the Braille Institute for low-vision legibility. This is a teaching game, so prompt and hint text gets the most legible face available.

All three are SIL OFL 1.1. The TTFs here are the **Latin subset** (Basic Latin + Latin-1 + common punctuation), converted from the official Fontsource builds. If you need wider coverage (e.g. box-drawing chars in rustc output), download the full TTFs from Google Fonts and drop them in with the same file names.

### Type scale (virtual px)

| Token | Face | Size / line height | Used for |
|---|---|---|---|
| `DISPLAY_XL` | Grenze 800 | 168 | Title "RUST" |
| `DISPLAY` | Grenze 800 | 40–44 | Floor banner, "Solved" |
| `H1` | Grenze 600 | 32 | Puzzle title in terminal header |
| `H2` | Grenze 600 | 26 | HUD floor name |
| `H_TRACKED` | Grenze 600 | 34, +0.32em tracking | "THE LEARNING OF" |
| `BODY_L` | Atkinson 400 | 17 / 25 | Puzzle prompt |
| `BODY` | Atkinson 400 | 15 / 21 | Hints, lesson, bubble, toasts |
| `BODY_S` | Atkinson 400 | 13–14 | Footer labels, meta |
| `LABEL` | Atkinson 700 | 12, UPPERCASE, +0.14em tracking | Eyebrows, section labels, chips, tabs |
| `CODE` | JBM 400 | 17 / 26 | Editor |
| `CODE_S` | JBM 400 | 14 / 20 | Output panel, gutter numbers |
| `CODE_XS` | JBM 700 | 12 | Keycaps, XP numbers |
| `INLINE_CODE` | JBM 400 | 15 (body −2) | `code` inside prompts/hints, on a chip |

macroquad has no letter-spacing. Tracked text is drawn glyph by glyph with extra advance. See `view::text_tracked` in `src/view.rs`.

---

## Colour

The palette in `src/art/palette.rs` stays. Add:

| Token | Hex | Use |
|---|---|---|
| `BONE` | `#F2E8DA` | Headings and emphasis (warm off-white; replaces teal/green titles) |
| `UI_PANEL_HI` | `#272330` | Tab strips, keycap faces, raised surfaces |
| `RIVET` | `#5A5270` | Plate rivets |
| `TEXT_FAINT` | `#5F5873` | Disabled/locked text, gutter separators, "autosaved" |

State colours keep their meaning across the whole game:

- `RUNE_GLOW` teal = **interactive / unsolved**
- `RUNE_SOLVED` green = **solved / passing**
- `ERROR_RED` = **doesn't compile / test failed**
- `WARN_GOLD` = **compiles but wrong**, XP, hints, warnings
- `FERRIS` orange = **brand** (title, primary call to action, Ferris's bubble)

Tints (chip backgrounds, hint card fill, selected diagnostic row) are the state colour with alpha: `with_alpha(C, 0.14)` for chips, `0.07–0.10` for cards and rows.

---

## Component vocabulary

All live in `src/ui.rs`.

| Component | Spec |
|---|---|
| **Plate** | `UI_PANEL` fill, 2px `UI_BORDER`, 6px offset `SHADOW`, 1px `WALL_TOP`@0.8 line along the top inside edge, radius 6 (4 for small plates), rivets: 6px circles `RIVET` 10px in from each corner (large plates only). |
| **Eyebrow / label** | `LABEL` style, `TEXT_DIM` by default; a section label takes its section's state colour (THE TASK teal, HINTS gold, WHY IT WORKS green). |
| **Chip** | h24, pad-x 9, radius 4, fill `with_alpha(c, 0.14)`, `LABEL` text in `c`. Optional 7px diamond before the text. |
| **Keycap** | h22, min-w 24, pad-x 6, radius 4, `UI_PANEL_HI` face, 1px `UI_BORDER`, **3px bottom edge** (draw a darker rect under it), `CODE_XS` text in `TEXT`. Label sits 8px to the right in `BODY_S` `TEXT_DIM`. |
| **Diamond** | Square rotated 45° (`draw_poly(x, y, 4, r, 45°, c)`). Filled = done, outlined (2px) = pending. Difficulty: 5 diamonds, r≈6.5, 14px apart. |
| **Progress bar** | h6, radius 3, track `EDITOR_BG`, fill `WARN_GOLD`. |
| **Hint card** | `with_alpha(WARN_GOLD, .07)` fill, 3px `WARN_GOLD` left bar, pad 12/9, `BODY` text. Locked hint: 1px dashed `UI_BORDER` outline, "Hint N · locked" in `TEXT_FAINT`. |
| **Lesson card** | `with_alpha(RUNE_SOLVED, .07)` fill, 1px `with_alpha(RUNE_SOLVED, .35)` border, radius 4, pad 14. |
| **Inline code** | JBM 15 in `SYN_TYPE` on `EDITOR_BG`, 1px `#2A2536`-ish border (add as `INLINE_CODE_BORDER`), pad 2/5, radius 3. Parsed from backticks in prompt/hint/lesson text. |
| **Speech bubble** | `UI_BG` fill, 1.5px `FERRIS_LIGHT` border, radius 6, pad 12/9, max-w 220, `BODY` text, tail on the left pointing at Ferris. |
| **Tab strip** | h30–32, `UI_PANEL_HI`, 1px `UI_BORDER` bottom; active tab `TEXT` + 2px underline in the state colour; inactive `TEXT_FAINT`. |

Rounded rects: macroquad has none built in. Draw two rects plus four quarter circles; use `ui::rrect` / `ui::rrect_lines`.
