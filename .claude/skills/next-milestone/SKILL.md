---
name: next-milestone
description: Use at the start of a work session on The Learning of Rust, or when the user says "continue", "keep going", "what's next", or asks to work on the roadmap. Picks the next roadmap item, plans it, builds it as a vertical slice, verifies it, and updates docs/ROADMAP.md.
---

# Next milestone

The project is large and built over many sessions. This skill keeps every
session pointed at the roadmap and leaves the repo in a state the next
session can pick up.

## 1. Orient (read, don't skim)

1. `docs/ROADMAP.md`: find the **first milestone with unchecked items**.
   Read its Log entries; they record gotchas from earlier sessions. There
   are two tracks: the Rust milestones and the "Spanish track" section.
   If the user didn't name one, ask which track to advance, or pick the
   one that's further behind and say so.
2. `git log --oneline -15` and `git status`: see what's in flight. Uncommitted
   work may be a half-finished item from last session. Ask the user before
   discarding anything.
3. Skim `docs/ARCHITECTURE.md` for the modules you'll touch.

## 2. Choose a slice

- Prefer the **next unchecked item(s)** in order: items are ordered by
  dependency.
- Pick an amount you can **finish and verify** this session. A done item is
  worth more than three half-done ones.
- If the user named a goal, do that instead, but still follow steps 3 to 5.
- If an item is ambiguous and it changes how the game *feels* (controls,
  difficulty, art direction), ask the user. Otherwise pick a sensible default
  and note it in the Log.

## 3. Plan briefly

State in a few lines: which files you'll touch, which new types you'll add,
and how you'll verify. Put pure logic (buffers, parsers, graders, state
machines) in modules that **don't call macroquad**, so you can unit-test them.

## 4. Build

Follow the relevant skills:
- engine, input and text → `macroquad-patterns`
- anything drawn → `procedural-art`
- compiler or check kinds → `compiler-sandbox`
- content → `add-puzzle`, `add-room` (Spanish track: `add-lesson`)
- UI → `design-system`; music and SFX → `audio`

## 5. Verify, then record

1. Run the `verify-game` skill in full: fmt, clippy, tests, and screenshots
   that you look at.
2. In `docs/ROADMAP.md`: check off the items you finished (`- [x]`). If you
   learned something non-obvious (an engine quirk, a design decision), add a
   dated line under **Log**.
3. If you changed the module layout or a key decision, update
   `docs/ARCHITECTURE.md`. If you added or changed content scope, update
   `docs/CURRICULUM.md` (and the "(in progress: N puzzles)" counts).
4. Suggest a commit message to the user. Only commit if they've asked you to.
5. Tell the user what's playable now and what the next item is.
