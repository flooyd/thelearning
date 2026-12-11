---
name: add-lesson
description: Use when creating, editing, reviewing or auditing Spanish-track content for The Learning of Rust (& Spanish), such as lessons (content/espanol/lessons/**), bug quizzes (content/espanol/quizzes/**), Spanish boss rounds and bosses, Spanish rooms, or a new Spanish floor. Covers the lesson/exercise schema, the taught-words rule, tone (Lupita and Tilde), validation and screenshots.
---

# Add a Spanish lesson

The Spanish track is the Rust track's sibling: **chalkboards** instead of
terminals, **lessons** instead of puzzles, Tilde instead of Doc. A good
lesson teaches **one small topic** (a verb, a set of nouns, one pattern),
shows the words in Tilde's notes, then practises them several ways. Read
`docs/SPANISH.md` first: it has the curriculum table, the grading rules and
the cast.

## 1. Place it in the curriculum

1. Find the floor in the `docs/SPANISH.md` curriculum table. Each floor has
   about 12 lessons, 12 bug quizzes and a 3-round boss.
2. Read 2 or 3 lessons of that floor (`content/espanol/lessons/floorNN/`)
   to match tone and length.
3. **The taught-words rule (enforced by a test).** Every Spanish word in an
   exercise's *first* answer, its `fill` sentence and its `order` words
   must come from this lesson's `words` or an **earlier** lesson's (all
   floors, in id order). Regular plurals and feminines are derived
   (*gatos*, *limones*, *cansada*); **verb forms are not**. If you use
   *cocina*, teach *cocina*. Names are in `spanish::NAMES`. `choose`
   exercises and alternative answers aren't checked, but keep them in
   bounds anyway.
4. Watch the known gaps: floor 1 never taught **los/las** or **son** (floor 2
   introduces los/las, floor 3 teaches son with the time). Grep before
   assuming a word is known: `grep -rn 'es = "palabra"' content/espanol`.

## 2. Write the lesson

File: `content/espanol/lessons/floorNN/NNN_slug.toml`, NNN = order on the
floor (boss rounds are 101+). Schema: `src/spanish/mod.rs` (`Lesson`,
`Exercise`, `Word`; unknown fields are rejected).

```toml
id = "es03-003-cocino"      # esNN-NNN-slug. PERMANENT: saves use it
title = "Cocino"             # Spanish
title_en = "I cook"
floor = 3
topic = "Verbs in -ar"       # English; groups words in Tilde's notebook
xp = 25                      # ~20-25 lessons, 40 boss rounds
notes = """
Tilde teaches: **bold** the Spanish, blank line = paragraph. 2-4 short
paragraphs. Explain the pattern, not just the list.
"""
words = [
    { es = "cocinar", en = "to cook" },
    { es = "cocina", en = "he cooks, she cooks", note = "also: the kitchen" },
]

[[exercises]]
kind = "choose"              # 2-4 choices, `answer` = index
prompt = "**Cocino hoy.** means..."
choices = ["I cook today.", "The kitchen today.", "You cook today."]
answer = 0

[[exercises]]
kind = "translate"           # typed; FIRST answer is shown when wrong
prompt = "Type in Spanish: **I cook in the kitchen.**"
answers = ["Cocino en la cocina.", "Yo cocino en la cocina."]
hint = "Optional: Tilde's F1 nudge."
explain = "Optional: shown after answering. Why."

[[exercises]]
kind = "fill"                # exactly one ___ in `sentence`
prompt = "She cooks."
sentence = "Ella ___."
answers = ["cocina"]

[[exercises]]
kind = "order"               # 2-9 words, in the right order
prompt = "Put it in order: **Today I prepare the coffee.**"
words = ["Hoy", "preparo", "el", "café."]
```

## 3. Pedagogy and tone

- **5-7 exercises**, starting with recognition (`choose`), then production
  (`fill`, `translate`), with an `order` near the end. Every new word
  should appear in at least one exercise.
- **Accept every natural answer.** Subject pronouns are optional (*Cocino*
  / *Yo cocino*); word order often varies (*¿Hoy cocinas?*). Grading
  already ignores case, punctuation and missing accents (Tilde points the
  accent out), and forgives one typo in words of 6+ letters, so don't list
  those variants. Do list real alternatives.
- **Wrong `choose` options are real learner mistakes** (the wrong person,
  a false friend, ser vs estar), not jokes.
- **Mexican Spanish** (Lupita is Mexican): *ustedes*, not *vosotros*, and
  Mexican vocabulary where it differs.
- **Respect.** The humour comes from Lupita's personality and the bosses'
  theatrics. No broken English, no mocking accents, no stereotypes.
- **Glyphs:** the fonts are Latin-1, so á é í ó ú ñ ü ¿ ¡ « » are fine, but
  "→" and emoji render as tofu (a content test rejects them).

## 4. Bug quizzes

`content/espanol/quizzes/floorNN/NNN_slug.toml`, ids `qesNN-NNN-slug`
(permanent). One `[exercise]` (any kind, same schema). `after` names the
lesson that teaches it; a bug only asks it once that lesson is solved.
Aim for one quiz per lesson, checking its key word or pattern.

```toml
id = "qes03-001-cuchara"
floor = 3
after = "es03-001-la-cocina"

[exercise]
kind = "choose"
prompt = "**¿Dónde está la cuchara?** The bug asks about..."
choices = ["the spoon", "the knife", "the cup"]
answer = 0
```

## 5. Bosses

A boss round is a lesson (ids `esNN-101-…`, `topic = "Boss"`, **no
`notes`**: just sentences to type, mostly `translate`). `words` re-lists
words the round reviews; they don't count as new for the notebook. Each
round needs most of the floor; the last combines it all.

The boss file `content/bosses/esNN_name.toml` (schema `src/boss.rs`) is
the same as a Rust boss: `name`, `challenge`, `doc_warning` (Tilde
speaks), `doc_victory`, a `taunt` per `[[stages]]`, and `[lines]`
(`compile_error` = a garbled answer, `wrong`, `hit`, `defeat`). Lines are
short (236 px bubble), Spanish-flavoured, playful. New boss art goes
through the `procedural-art` skill (`art::draw_boss` match arm), with hit
and defeat SFX through the `audio` skill.

## 6. Wire it into the world

Spanish rooms are `content/floors/esNN_slug.toml` (the `add-room` skill;
any room id starting `es` is Spanish). `[terminals]` maps a letter to a
**lesson id** and is drawn as a chalkboard. The track starts at
`spanish::FIRST_ROOM` (`es01-vestibulo`). A new floor also needs:
- a `floor_intro_es` line in `src/world/mod.rs`;
- a theme (`tiles::theme`; `procedural-art`);
- a row in the `docs/SPANISH.md` curriculum table and a ROADMAP item.

## 7. Validate (required)

```sh
export PATH=$HOME/.cargo/bin:$PATH
cargo test spanish                       # schema + exercise problems (embedded_spanish_content_parses)
cargo test --test puzzles spanish        # spanish_uses_only_taught_words
cargo test --test puzzles                # glyphs, rooms chain, each lesson in one station
```

`untaught_words` failures name the lesson and the word: teach it here or
earlier, or rephrase. Never weaken the check.

Look at it (the `verify-game` skill has the full table):

```sh
TLOR_TRACK=spanish TLOR_ROOM=es03-cocina TLOR_SCENE=leccion TLOR_STATION=0 TLOR_SCREENSHOT=$OUT/notes.png ./target/debug/the_learning_of_rust
TLOR_TRACK=spanish TLOR_ROOM=es03-cocina TLOR_SCENE=leccion-wrong TLOR_STATION=0 TLOR_EXERCISE=2 TLOR_SCREENSHOT=$OUT/wrong.png ./target/debug/the_learning_of_rust
```

Read the PNGs: long notes and prompts must fit their panels; check the
`explain` text on the wrong-answer screen.

## Auditing

Per lesson id, check: taught-words violations (including in `choose`
options), missing natural alternatives in `answers`, new words never
exercised, `choose` distractors that are silly, notes that list words
without explaining the pattern, and tone.
