---
name: add-room
description: Use when creating or editing dungeon rooms and floors for The Learning of Rust (content/floors/*.toml): ASCII map legend, terminal wiring, layout and pacing guidelines.
---

# Add a room

Rooms are ASCII maps in `content/floors/fNN_slug.toml`, parsed by
`src/world/mod.rs` (`Room::parse`).

## Format

```toml
id = "f01-cell"                 # stable id
name = "Floor 1: The Cell"      # shown as a banner on entry
map = """
###^#####^###
#...........#
#.a.......b.#
#.....@.....#
######D######
"""

next = "f01-guard-room"         # room id the open door leads to (omit = end of floor)

[terminals]                     # map letter → puzzle id
a = "f01-001-wake-up"
b = "f01-002-rusted-lever"
```

Rooms chain through their doors: walking out of an open `D` fades to the
room named by `next`, and that room id is saved (`gs.room`), so Continue
resumes there. The first room of the game is `world::FIRST_ROOM`. Without
`next`, the door shows the "Floor cleared" banner. Every other room has a
way back `<` to its parent. Side rooms branch off `[exits]` passages.
`world/graph.rs` works out parents and arrival spots, and the floor map (M)
lays the main path out in a row with side rooms below. Content tests
check that the graph is a tree (one parent each) and that every room is
walkable from its spawn.

## Legend

| Char | Tile | Notes |
|---|---|---|
| `#` | Wall | Shows a front face when the tile below is walkable |
| `^` | Wall with torch | Warm light pool; place on top walls about every 4–6 tiles |
| `.` | Floor | |
| `@` | Spawn | Exactly one per room (required) |
| `D` | Door | Solid until **every** terminal in the room is solved (and the boss beaten) |
| `B` | Boss | Needs `boss = "<boss id>"` (content/bosses). One per room. Solid until the boss is beaten, then the boss steps aside. Put it in front of the door with 1 free row between, and leave room around it (it's drawn ~2.5 tiles tall) |
| `!` | Bug | Floor tile where a bug starts roaming. Bugs quiz what Ferris has learned so far; 1 or 2 per room, not in the first room or boss rooms |
| `_` | Pressure plate | Pressed while Ferris or his clone (Clone ability) stands on it |
| `=` | Bars | Open while **every** plate in the room is pressed. Needs a `_`. Put the plate 3+ tiles from the bars, or Ferris can hold it himself |
| `&` | Relic pedestal | One per room. E borrows the relic (Borrow ability) |
| `%` | Gold seal | Open while Ferris holds the relic. Needs a `&` |
| `$` | Chest | +25 XP, opened once (saved). Put chests behind bars/seals as the reward for optional areas |
| `a`–`z` | Terminal | Must have an entry in `[terminals]` (parse error otherwise) |
| `<` | Way back | Required in every room except a track's first (content test). Always open: leads to the room this one is reached from, arriving beside the passage you came through. Put it in an outer wall (usually the top wall, above `@`) |
| `A`–`Z` (not `D`, `B`) | Side exit | Must have an entry in `[exits]` (`T = "f05-roman-tunnel"`). Always open; put it in an outer wall. The side room has no `D` and no `next`, only its own `<` |
| space | Void | Outside the room |

Adding a new tile type means adding a variant to `world::Tile`, a match arm
in `Room::parse`, and drawing in `scenes/explore.rs` (tile pass, plus the
lights pass if it glows). Add it to this legend too.

## Layout guidelines

- Size: the screen is 1280x720 virtual pixels and `TILE` = 64, so
  **20x11 tiles fit without scrolling**. The camera follows Ferris in
  bigger rooms.
- Leave **at least one floor tile around each terminal** so Ferris can reach
  it (interaction radius is about 1.25 tiles from the terminal's center).
- Put terminals in **reading order of the curriculum** (top-left first), or
  make the order not matter.
- Put the door `D` on the bottom wall and the way back `<` on the top wall
  (above `@`), so the main path reads top to bottom. Side exits go in a
  side wall.
- Use 3 to 4 terminals per room; a floor is a chain of rooms.
- Floor 1's rooms are 19×10: they fit on screen with a margin. Put the spawn
  `@` at least 2 rows below the top wall, or the entry banner covers Ferris
  and Doc hovers over the wall.
- Break up big empty spaces with pillars (`#` islands). They're also
  collision practice for movement.

## Spanish rooms

A room whose id starts with `es` is on the Spanish track
(`content/floors/esNN_slug.toml`, first room `spanish::FIRST_ROOM`).
Same format and legend; terminal letters are drawn as **chalkboards** and
map to **lesson ids**, bugs ask Spanish quizzes, and Lupita has no
abilities (no plates, seals or relics). The lessons themselves: the
`add-lesson` skill.

## Verify

- `cargo test --test puzzles` parses **every** room file and checks every
  `[terminals]` id refers to a real puzzle (or lesson), that each track's
  rooms are reachable from its first room as a tree, that every room is
  walkable from its spawn to every terminal, chest, door and exit, and that **every puzzle is in
  exactly one terminal** (an unplaced puzzle is unplayable).
- For the look of a new room file,
  run the game with a screenshot:
  `TLOR_ROOM=<room id> TLOR_SCENE=explore TLOR_SCREENSHOT=...`. The
  `terminal*` scenes also open terminals of `TLOR_ROOM`.
- Walk every terminal in a real run (`cargo run`) to check that it's reachable.

## Abilities and optional areas

Abilities (`src/abilities.rs`) are learned by solving a puzzle; use them
only in rooms **after** that puzzle's room on the main path (the player
can walk back, but not before learning it). Clone is
taught by f02-002 (Vault Gate), Borrow by f02-005 (Lending Library). An
optional area is an alcove walled off by bars or a seal with a chest
inside: it must never hold anything the door needs. Check it with
`TLOR_SCENE=abilities TLOR_ROOM=<id>` (clone on the first plate, relic
borrowed, Ferris below the first chest).

