# Screen specs

All coordinates are virtual px in 1280×720. **Text y values are the top of the text box.** macroquad draws text at its baseline, so add `view::measure_face(..).offset_y` (or use `view::text_top`). If a number here disagrees with the PNG, the PNG wins; `mockups/mockups.html` has the exact CSS.

---

## 1. Title (`scenes/title.rs`) → `mockups/title.png`

| Element | Spec |
|---|---|
| Background | `VOID`, plus a soft orange glow behind Ferris: concentric circles at (640, 400), `with_alpha(FERRIS, …)` fading from 0.16 at the centre to 0 at r=520 (8–10 rings of decreasing alpha is enough). Embers as before. |
| "THE LEARNING OF" | Grenze 600, 34, `BONE`, tracking +0.32em, centred, top y=64 |
| "RUST" | Grenze 800, 168, `FERRIS`, centred, top y≈104. Drop shadow: same text in `FERRIS_DEEP` offset +5 y, drawn first. |
| Subtitle | Atkinson Italic 19, `TEXT_DIM`, "a dungeon crawl through The Rust Book", centred at y≈275. 72×2 `UI_BORDER` rules 14px either side. |
| Pedestal | Ellipse (640, 480) r 130×18, `UI_PANEL` fill, 2px `UI_BORDER` outline |
| Ferris | `draw_ferris((640, 418), 2.6, pose)`. Use the joy pose on a loop (claws up). |
| CTA | Box centred, top y=536, ~284×52, `with_alpha(UI_BG,.85)` fill, 2px `FERRIS` border, radius 6. Inside: keycap "ENTER" (border `FERRIS_DARK`) + "Begin your escape" Atkinson 700 20 `BONE`. Pulse the border alpha (0.6↔1.0) instead of blinking the text. |
| Secondary keys | y=600 centred: [F10] music · [ESC] quit (keycaps + Atkinson 14 `TEXT_DIM`) |
| Compiler status | bottom-left (24, 690 baseline): 8px dot (`RUNE_SOLVED` if found, `ERROR_RED` if not) + JBM 13 `TEXT_DIM` "rustc 1.83.0 (…)". If missing: "rustc not found · install from rustup.rs" in `ERROR_RED`. |
| Version | bottom-right, JBM 13 `TEXT_FAINT` (optional) |

---

## 2. Explore HUD (`scenes/explore.rs`) → `mockups/explore.png`

The room rendering does not change.

| Element | Spec |
|---|---|
| HUD plate | (16, 16, 300, 76), radius 4, no rivets |
| Eyebrow | "FLOOR 1" at (32, 30). Floor number = `floor` of the room's first terminal's puzzle (or add `floor` to the room file). |
| Floor name | `room.name`, Grenze 600 26 `BONE`, top (32, 46) |
| XP bar | (32, 78, 184, 6). Fill fraction = `xp_in_floor / xp_available_in_floor` (sum of the room's puzzles' `xp`). Label "25 XP" JBM 700 12 `WARN_GOLD` at (224, 74). |
| Terminal pips | top-right of the plate, starting x≈248, y=24, 14px apart: one diamond per terminal, filled `RUNE_SOLVED` if solved, else 2px `RUNE_GLOW` outline. |
| Controls | top-right, right-aligned to x=1260, y=24: [WASD] move · [E] use · [ESC] menu (keycaps + Atkinson 13 `TEXT_DIM`). Fade it out after the player first moves (optional). |
| Interact prompt | Replaces "[E] title". Pill centred over the terminal, bottom 10px above the tile: `with_alpha(UI_BG,.94)` fill, 1.5px `RUNE_GLOW` border, radius 5, pad 8/12. Contents: keycap "E" (teal border) + puzzle title Atkinson 700 15 `BONE` + "§4.2" JBM 12 `TEXT_DIM`. 7px triangle under it pointing down, `RUNE_GLOW`. |
| Target highlight | Dashed 2px `RUNE_GLOW` square inset 6px on the nearest terminal tile (dash 6, gap 5). |
| Objective toast | Bottom-centre, top y=648: `with_alpha(UI_BG,.88)` fill, 1px `UI_BORDER`, radius 4, pad 9/16. Gold diamond + "Solve **N more terminals** to unbar the door" (Atkinson 15, the count in 700 `BONE`). When the door opens: green diamond + "The door is open. Head south." |
| Room banner | (on entry, existing `banner`) Grenze 800 44 `WARN_GOLD`, centred y≈96, with 2px `WARN_GOLD`@0.5 rules 96px wide either side, and an Atkinson 15 `TEXT_DIM` subtitle "Solve every terminal to unbar the door" below. Same fade. |

---

## 3. Puzzle terminal (`scenes/terminal.rs`) → `mockups/terminal-error.png`, `mockups/terminal-solved.png`

### Frame

| Element | Rect / spec |
|---|---|
| Backdrop | full screen `with_alpha(VOID, 0.82)` |
| Plate | (20, 20, 1240, 680), radius 6, rivets at (33,33) (1247,33) (33,687) (1247,687) |
| Eyebrow | "FLOOR 1 · TERMINAL 2 OF 3" at (48, 36) |
| Title | `p.title`, Grenze 600 32 `BONE` (always BONE; state moves to the chip), top (48, 52) |
| Header right | right-aligned to x=1236, centred on y=58, gap 8: **state chip** · 1×20 `UI_BORDER` divider · "Book §{book}" JBM 13 `TEXT_DIM` · 5 difficulty diamonds · "+{xp} XP" chip (`WARN_GOLD`). |
| State chip | none before first run · "COMPILING" `WARN_GOLD` (animated dots) · "COMPILE ERROR" `ERROR_RED` · "TESTS FAILING" / "WRONG OUTPUT" `WARN_GOLD` · "SOLVED" `RUNE_SOLVED` |
| Header rule | (40, 92) → (1240, 92), 1px `UI_BORDER` |
| Footer rule | (40, 658) → (1240, 658) |
| Footer | inside the plate, y=668: keycaps [F5] Run · [F1] Hint · [F8] Next error · [F2] Reset · [ESC] Back to dungeon, gap 22. Right-aligned "autosaved" JBM 12 `TEXT_FAINT` (only if drafts are saved; otherwise drop it). Dev-only [F9] solution goes at the end in `TEXT_FAINT`. |

### Left column, x=48, w=328, starts y=112

1. Label **THE TASK** (`RUNE_GLOW`; `TEXT_DIM` once solved).
2. Prompt: Atkinson 17/25 `TEXT` (`TEXT_DIM` once solved). Backticks → inline code chips; `**bold**` → Atkinson 700 `BONE`.
3. 22px gap, then label **HINTS · {revealed} OF {total}** (`WARN_GOLD`) with "[F1] reveal next" right-aligned (Atkinson 12 `TEXT_DIM`). Hide when all are revealed.
4. One hint card per revealed hint (8px apart), then **one** locked placeholder for the next hint if any remain.
5. When solved: replace the hints block with the **WHY IT WORKS** lesson card.
6. If the column would overflow into the mascot (y > 448), clip, or shrink hints to the newest one plus "N earlier".

### Mascot

`draw_ferris((110, 606), 1.15, pose)`. Bubble left edge at x=150, bottom-anchored so its tail sits at Ferris's head height (≈ y 560); max-w 220. Fade as today.

### Editor (`editor/widget.rs`)

| | |
|---|---|
| Rect | (400, 108, 840, 352), radius 4, 2px state border (as today: teal@0.5 idle, red, gold, green; flash on solve). |
| Tab strip | top 32px: `UI_PANEL_HI`, 1px bottom border. Left tab "main.rs" (JBM 13, 8px `FERRIS` rounded square before it) on `EDITOR_BG` with a 1px right border. Right: "Ln {l}, Col {c} · {status}" JBM 12 `TEXT_DIM`, status = "1 error" / "2 warnings" / "compiled" / "". |
| Code area | starts y=148 (strip + 8 pad). `FONT_SIZE` 17, `LINE_H` 26. |
| Gutter | 52 wide, `with_alpha(UI_PANEL, .6)`, numbers JBM 14 right-aligned at x+36, current line `TEXT`, others `EDITOR_GUTTER`. Code starts 14px after the gutter. |
| Squiggles | keep the existing implementation; amplitude 2px, step 3, width 1.5. Keep the gutter dot. |

### Output panel (rect 400, 472, 840, 176)

- `EDITOR_BG`, 1px `UI_BORDER`, radius 4.
- **Tab strip** (h30): PROBLEMS {n} · TESTS {passed}/{total} · OUTPUT, plus right-aligned compile time JBM 12 (if `RunOutcome` has timing; else omit). The active tab is **chosen automatically**: compile error → PROBLEMS, failing tests → TESTS, otherwise OUTPUT. No new key needed. Active: `TEXT` + 2px underline in the state colour; inactive `TEXT_FAINT`. The count after PROBLEMS is in `ERROR_RED`.
- **Before the first run:** centred two lines, Atkinson 15 `TEXT_DIM`: "Press [F5] to compile and run." / "Errors show up here and under your code."
- **Compiling:** "Compiling…" Atkinson 700 17 `WARN_GOLD` with animated dots, plus a 2px indeterminate bar along the top of the panel.
- **PROBLEMS:** one row per diagnostic (h28, up to 3 visible): 8px diamond (red/gold) · "L:C" JBM 14 `TEXT_DIM` (w 34) · code "E0382" JBM 700 14 in the level colour · message Atkinson 15 `TEXT` (backticks → inline code). The selected row gets `with_alpha(ERROR_RED,.10)` fill + 3px left bar. Under the rows: the selected diagnostic's `rendered` snippet minus the first line **and minus `help:` lines**, JBM 14/20 `TEXT_DIM`, indented to x=461; colour `^^^` runs with `ERROR_RED` and `---` runs with `WARN_GOLD` (simple per-line char scan). Pinned at the panel bottom (x=414, 10px from the bottom): **help** line, "help" in Atkinson 700 `SYN_TYPE`, then the text in `TEXT_DIM`, backticks → inline code.
- **TESTS:** one row per test: "PASS"/"FAIL" chip + test name JBM 14; failure details (existing `failure_details`) under the first failing test.
- **OUTPUT (solved):** "Solved" Grenze 800 40 `RUNE_SOLVED` at (418, 516) · "The terminal accepts your code." Atkinson 15 `TEXT_DIM` · "+{xp} XP" Grenze 800 30 `WARN_GOLD` right-aligned. Below, a console box (418, 574, 804, ~56): `VOID` fill, 1px border, "$ cargo run" in `TEXT_FAINT`/`TEXT_DIM` then stdout JBM 14 `TEXT`.
- **OUTPUT (wrong stdout):** "Expected" / "Got" as two console boxes side by side, with the first differing line tinted.

### Celebration

Keep the particle bursts. Reduce the editor burst to ~40 particles so the code stays readable, and keep the green border flash.

### The Codex (Doc's encyclopedia), overlay

Opened with Tab (dungeon) or F3 (terminal, on the puzzle's first concept).
Closes with Tab / F3 / ESC.

| Element | Spec |
|---|---|
| Backdrop | full screen `with_alpha(VOID, .72)` over whatever is under it |
| Panel | `plate` (64, 36, 1152, 648), radius 8, rivets |
| Header | eyebrow "Doc's memory banks" `RUNE_GLOW` at (96, 62); "The Codex" Grenze 38 `BONE`; chip "{n} of {total} pages" `WARN_GOLD`; 1px `UI_BORDER` rule at y=142 |
| Doc | `draw_doc` scale 1 at ground (1160, 134), looking left; remark bubble to its left (`UI_BG`, 1.5px `RUNE_GLOW`, Atkinson 15/21, max 400 wide, sized for the full line, typewriter text) |
| List | (92, 160, 300, 456), clipped + wheel scroll, keeps the selection in view. Chapter eyebrows "Ch {n} · {name}" `TEXT_DIM` (row 34). Page rows 36: diamond (filled `RUNE_GLOW` = unlocked, hollow `TEXT_FAINT` = locked) · title Atkinson 700 16 (locked: "???" `TEXT_FAINT`) · right: "New" chip (`WARN_GOLD`) if unread, else "§x.y" JBM 12 `TEXT_FAINT`. Selected: `UI_PANEL_HI` row + 3px `RUNE_GLOW` bar |
| Divider | 1px `UI_BORDER` at x=410 |
| Page | (428, 160, 760, 456), clipped + scroll (wheel, PgUp/PgDn), scrollbar if taller. Eyebrow "Book §x.y · {chapter}" `RUNE_GLOW` · title Grenze 40 `BONE` · summary Atkinson italic 18 `TEXT_DIM` · body rich 17/27 `TEXT` · "Example" eyebrow + `EDITOR_BG` box, highlighted JBM 15/22 · "Found in: **puzzle titles**" Atkinson 15 `TEXT_DIM` |
| Locked page | eyebrow in `TEXT_FAINT`, "A blank page" Grenze 40 `TEXT_FAINT`, dashed box explaining how to unlock |
| Footer | key hints W / S browse · PgDn scroll · TAB close, at y=640 |

### Doc in the dungeon

Follows Ferris on a spring, beside and a little behind him (switches sides
when he turns); depth-sorted with him by ground y. Speech bubble above its
head (`UI_BG`, `RUNE_GLOW` border, tail down, max 300 wide), typewriter at
48 chars/s, fades out after ~3 s plus 0.03 s per character. It talks on
these events: its intro (until a page is read), new pages after a terminal
closes, a tip after 14 s standing still, and the floor being cleared.

### Boss terminal (variant of the terminal)

Same layout. Differences: the eyebrow reads "Boss · {name} · Stage {n} of
{total}" in `ERROR_RED`; after the title, a health bar (180×8,
`ERROR_RED`) + "{left} of {total} locks" JBM 12 `TEXT_DIM`; the mascot is
the boss (`draw_jailer` at (104, 648), scale 0.9) and its bubble has an
`ERROR_RED` edge and max width 236. Ferris's own quips are muted. After a
stage is solved the next one replaces the terminal 2.6 s later.

### Pause menu (ESC in the dungeon)

Centered `ui::plate` 520 wide over a `VOID` 0.72 scrim. Header: eyebrow
"Paused" (`RUNE_GLOW`), Grenze 34 "Catch your breath", then a 1 px
`UI_BORDER` rule. Rows 42 tall, Atkinson Bold 17; the selected row gets
`UI_PANEL_HI` and a 3 px `RUNE_GLOW` bar on the left. Section eyebrows
"Settings" and "Game" (`TEXT_DIM`). Setting rows end in `< value >` (JBM
14); volumes also show a 120x6 `progress_bar` in a fixed slot. Key hints
centred at the bottom. W/S or arrows choose, A/D or arrows change,
Enter/click selects (or steps a setting forward, wrapping), ESC resumes.
Settings rows: Music, Sound effects, Typing sounds, Code size, Screen shake.

Every overlay (terminal, quiz, Codex, pause) opens with a 0.2 s settle:
scaled from 96% (`view::zoom`) under a `VOID` veil fading from 0.6.

### Bug quiz (overlay, when Ferris catches a bug)

`ui::plate` 1040x540 at (120, 90) over a `VOID` 0.72 scrim. Header:
eyebrow "Bug · Predict the output|Spot the error" (`ERROR_RED`), Grenze 32
question, "Book §x.y" JBM 12 `TEXT_DIM`, the bug at 2x top right; rule at
y+110. Left: code box 520 wide (`EDITOR_BG`, line numbers JBM 12
`TEXT_FAINT`, code JBM 15 / 23). Right (428 wide): choice rows 52 tall, 8
apart, keycap 1-4, text rich Atkinson 15 (predicted outputs in JBM 16);
selected row `UI_PANEL_HI` + `RUNE_GLOW` edge. Answered: the right row
`RUNE_SOLVED`, a wrong pick `ERROR_RED`, others dimmed; below them Grenze 24
"Squashed!" / "Not quite... it got away" and the explanation; spot quizzes
mark the error line in the code (`ERROR_RED` 0.14 + 3 px bar).

### Codex mastery (additions to the Codex)

Header: after the page-count chip (`TEXT_DIM`), a `WARN_GOLD` chip with a
diamond, "{n} mastered". List: a mastered page's diamond is `WARN_GOLD`,
r 6 (teal r 5 otherwise). Page: a "Mastered" gold chip after the eyebrow;
under "Found in", Atkinson 15 either "**Mastered**: you solved **X**
without a hint." (`WARN_GOLD`) or how to master it (`TEXT_FAINT`). Footer
adds [B] "read it in the Book" when the section has a URL.

### "Read first" card (overlay; auto on new Book sections, R any time)

A printed page, not a UI panel: 720 wide, centred, `PARCHMENT` with a
3 px `PARCHMENT_EDGE` border, a 10 px `PARCHMENT_SHADE` binding stripe on
the left, a drop shadow, and a `FERRIS` bookmark ribbon hanging from the
top edge (sways gently). Header: an ink open-book mark; eyebrow "The Rust
Book · Chapter N: name" `INK_SOFT`; Grenze 40 "Read first" (or "Read the
Book" on R) `INK`; Atkinson 17 intro in plain ink (no rich bold or code:
those are styled for dark panels). Rows 50 tall: keycap 1-9, the tag
("§5.1", "Ch 5", "Book") JBM 15 `INK_SOFT`, the Book's own title Atkinson
Bold 18 `INK`, a `FERRIS_DEEP` "New" chip for unseen sections; the
selected row gets `PARCHMENT_SHADE` and a 3 px `FERRIS` bar. A rule
separates sections from the chapter/Book links. After opening a link, a
status line; key hints at the bottom in `INK_SOFT`.
