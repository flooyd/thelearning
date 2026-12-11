---
name: procedural-art
description: Use when drawing anything for The Learning of Rust, such as Ferris, tiles, props, enemies, bosses, particles, UI chrome or effects. Defines the procedural-vector art style, palette rules, outline and lighting passes, animation conventions and how to check the result visually.
---

# Procedural art

UI chrome (panels, chips, keycaps, text, HUD layout) follows the
`design-system` skill. This skill covers the world and its characters.

There are **no textures**. Everything is built from macroquad primitives in
`src/art/`. The look: dark violet stone, warm torchlight, glowing teal
runes, and a chunky, expressive, ink-outlined Ferris. Think "cozy dungeon",
not "grim dungeon".

## Rules

1. **Colors come only from `src/art/palette.rs`.** Add a named `const` there
   (using `hex(0xRRGGBB)`). Use `with_alpha(c, a)` for transparency.
   Semantic colors are fixed: `RUNE_GLOW` teal = unsolved or interactive,
   `RUNE_SOLVED` green = done, `ERROR_RED` = compiler errors, `WARN_GOLD` =
   warnings and banners, `FERRIS` = the official Rust orange `#F74C00`.
2. **Every drawing function takes a position, a `scale`/`size` and its
   animation state.** No hardcoded pixel sizes inside: multiply by `s`.
   That way the same code draws the 4x title Ferris and the 1.15x dungeon
   Ferris.
3. **Characters get the two-pass ink outline** (see `ferris.rs`): draw every
   shape inflated by `grow` in the outline color first, then the fills.
   This outlines the silhouette, not each part. Shading and eyes go *after*
   both passes, with no outline.
4. **Shading recipe:** base fill, then a darker belly or underside ellipse
   (alpha about 0.55), then a light highlight ellipse at the top-left
   (light comes from the top-left), then a tiny `FERRIS_SHINE`-style
   specular dot.
5. **Lights pass:** anything that glows (torches, terminals, spells) is drawn
   in a separate loop **after all tiles** with `tiles::draw_glow`
   (a vertex-coloured radial mesh: smooth, one draw). If you draw glows inside the tile loop,
   later tiles clip them into squares. That bug happened in M0.
6. **Deterministic variety:** per-tile randomness comes from
   `tiles::hash01(gx, gy, salt)`, never `rand`. Otherwise tiles flicker.
7. **Grounding:** characters get a soft `SHADOW` ellipse under them that
   doesn't bob with the body.

## Effects

- Particle bursts: `art::particles::Particles` (`burst(pos, n, speed,
  &colors)`, then `update(dt)` and `draw()`). Use palette colors. The
  success burst uses RUNE_SOLVED, FERRIS, WARN_GOLD and RUNE_GLOW.
- Feedback through borders: the terminal's editor border is teal (idle), red
  (compile error), gold (wrong answer) or green (solved, with a flash).
  Reuse that language for other states.

## Animation conventions

- State lives in a `XxxPose` struct (see `FerrisPose`) with
  `update(dt, ...)` and `trigger_*()` impulses. Drawing reads the pose and
  never mutates it.
- Impulses (`snap`, `joy`, `squash`) jump to 1.0 (or ±k) and decay in
  `update`. Continuous values (`walk_amount`, `facing`) ease toward targets.
- Idle life is required. Everything alive breathes (a small sin scale),
  blinks or flickers. Static props get a slow pulse at most.
- Squash and stretch preserve volume: `w * (1 + sq)`, `h * (1 - sq)`.
- Use different frequencies per instance (`time * k + gx`) so torches don't
  flicker in sync.

## Doc (the companion), `src/art/doc.rs`

A small hovering beige CRT computer (`DOC_SHELL*`, outline `DOC_SHELL_DEEP`)
with a face drawn in `RUNE_GLOW` phosphor on a `DOC_SCREEN` glass,
scanlines, a Rust-orange antenna ball, floppy slot and green LED. It
hovers (sin bob, shadow on the floor, teal thruster glow) instead of
walking. `DocPose`: `talking` (mouth, antenna blink), `look`, `vx` (antenna
sway), `mood` (Neutral, Happy with ^^ eyes and raised arms, Alert with wide
eyes and an "o" mouth) and `badge` (gold diamond: unread Codex pages).
It's an original design: keep it a computer, never a paperclip or another
company's mascot. Body 40×34 px at scale 1 (Ferris is drawn at 1.15).

## Floor themes: `tiles::Theme`

Every tile function takes the floor's `&Theme` (`tiles::theme(floor)`):
stone colours, the wall-light colour and a `Style` for details. A new
floor adds palette consts, a `Theme` const and a `Style` arm in
`draw_floor`/`draw_wall`/`draw_torch`. Keep floors readable as the same
game: same tile grid, same outline weights, a different material. Ability
mechanisms (plates, bars, pedestal, relic, seal, chest) live in tiles.rs
too and take the theme for their stone parts. Themes so far:
- Rust: Cell (floor 1), Vault (2), Forge (3: riveted plate, rare ember
  seams; keep seams under ~6% of tiles or the floor gets busy), Archive
  (4: walnut boards that run on across tiles, with no grout frame or they
  read as brick; bookshelf wall faces, candle sconces), Fault (5: slate
  with crystal veins, strata walls, crystal lamps), Forms (6: violet
  marble with rare pale veins (keep them under ~20% of tiles and faint,
  or they read as cracks), fluted columns, niches with a sphere, cube or
  pyramid every 4 tiles, spectral braziers).
- Spanish: Hacienda (floor 1), Mercado (2: cobbles, awnings, fruit
  crates), Cocina (3: checkered tiles, talavera, copper pots), Pueblo (4:
  cantera flagstones, house fronts painted rosa/ochre/teal changing every
  3 tiles, iron-grilled windows with geraniums, papel picado), Posada (5:
  woven petate floor with the odd sarape rug, añil walls under wooden
  vigas, room doors). Spanish
  rooms draw terminals as chalkboards (`draw_chalkboard`, plus its glow in
  the lights pass).

## Effects: `fx` and particles

Screen shake: `fx::shake(amount)` (0.2 bump, 0.45 boss hit, 0.75 boss
falls). It moves the whole camera, so draw code needs nothing. Particles:
`burst` (sparks, screen space), `puff` (dust) and `ember` in a world-space
`Particles` drawn with `draw_at(camera offset)`.

## Bosses: `src/art/boss.rs`

Every boss shares `BossPose` (`hit`, `laugh`, `defeat`, driven by the
fight) and is drawn through `draw_boss(id, feet, scale, pose)`: add a match
arm there for a new boss. Build it from `Shape`s and `draw_outlined`.
Bosses are ~2 tiles tall at scale 1 (1.3x in rooms, 0.9x as the terminal
mascot at (104, 648)), so check both screenshots.

Bosses so far: `jailer.rs`, `borrow_checker.rs`, `shape_golem.rs`,
`grand_index.rs`, `unwrapper.rs`, `lich.rs` (Rust floors 1-6) and `pinata.rs`,
`bascula.rs`, `olla.rs`, `veleta.rs`, `despertador.rs` (Spanish floors
1-5). `veleta.rs` shows a trick for a flat thing turning in 3D: scale x
by `cos(heading)`, but pushed toward ±1 (`|c|^0.25`, min 0.3) so it stays
readable and only squeezes briefly as it flips. Read the nearest one before
drawing a new boss; two are described below as worked examples.

## The Spanish cast

**Lupita** (`art/lupita.rs`, `LUPITA_*`) is the Spanish hero, drawn where
Ferris would be; **Tilde** (`art/tilde.rs`) is Doc's counterpart, the
wave from the ñ, hovering after her. The track's accent colour is
`ES_GREEN` (+ `_LIGHT`, `_DEEP`, `_DARK`), used where the Rust track uses
`FERRIS` orange. Portray Mexican culture warmly and specifically
(embroidery, papel picado, talavera), never as a caricature. See
`docs/SPANISH.md` "Who's who".

## The Borrow Checker (floor 2 boss), `src/art/borrow_checker.rs`

A hovering hooded archivist in violet (`BC_*`) with gold eyes and a glowing
`&` sigil (Grenze), a ledger scroll in one hand and a DENIED stamp in the
other. `laugh` slams the stamp; `defeat` lands it, dims eyes and sigil,
unrolls the scroll on the floor and drops the stamp.

## The Jailer (floor 1 boss), `src/art/jailer.rs`

Blued iron armour (`JAILER_*`), red visor glow (`ERROR_RED` + `draw_glow`),
brass key ring. Drawn at 1.3× in the room (~2.5 tiles tall) and 0.9× as
the terminal mascot. `BossPose`: `hit` (shake and flailing arms when a
stage falls), `laugh` (bounce and brighter eyes when the player fails),
`defeat` (kneels, eyes go dark, the keys drop to the floor, and in the room
he steps 1.6 tiles aside). Technique worth reusing for big characters:
build a `Vec<Shape>` (quads, rounded rects, circles, round-capped lines)
once, then draw it inflated in the ink colour and again filled. Convex quads
inflate by pushing corners away from the centroid.

## New character checklist (enemies, NPCs, bosses)

- A readable silhouette at 48 to 64 px, with one strong shape language
  (bugs: round and many-legged; bosses: tall, angular, 2 to 3 tiles big).
- Use one dominant palette color plus a darker shade and a highlight. Add
  palette consts for it.
- The pose has an idle animation, a reaction (hit/solved) and an
  attention state (Ferris nearby).
- Put it in a `src/art/<name>.rs` with a `draw_<name>(pos, scale, &pose)`.

## Check it visually (required)

Screenshots are the only way to see the art. Use the `verify-game` skill's
screenshot step, then **Read the PNG** and critique it. Is the silhouette
readable? Does it clip? Do the colors match the palette mood? Is the outline
consistent? Iterate until it looks good. For a new character, temporarily
draw it on the title screen at 3 to 4x to inspect details, then revert.
