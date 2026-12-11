# The Spanish track

The second path through the game. On the title screen, **A / D** (or Tab,
the arrows, or a click) picks **Rust**, where you play as Ferris with Doc,
or **Spanish**, where you play as **Lupita** with **Tilde**. Each track has
its own room, XP and progress. Lessons solved share `gs.solved` with puzzles,
since their ids can't collide.

## Who's who

- **Lupita** (`art/lupita.rs`): the hero. She's a Mexican adventurer in a
  woven straw sombrero with pom-poms, an embroidered blouse, a braid and a
  green skirt. The humour comes from her personality (theatrical, sharp,
  confident). There is no broken English and no mocking of accents.
- **Tilde** (`art/tilde.rs`): her sidekick (Doc's counterpart), the little
  wave from the ñ, come to life. It floats after her, teaches the lessons,
  runs the flashcards and quizzes her on words when she stands still.
- **La Piñata Parlanchina** (`art/pinata.rs`): floor 1's boss. She
  swallowed every word in the hacienda and gives them back only for whole
  sentences.
- **La Báscula Regateadora** (`art/bascula.rs`): floor 2's boss, a brass
  market scale that haggles. She has fake weights, a price-tag hat, fruit in
  one pan and coins in the other.
- **La Olla Gruñona** (`art/olla.rs`): floor 3's boss, a grumpy clay pot
  who only feeds people who ask in Spanish.
- **La Veleta Mareada** (`art/veleta.rs`): floor 4's boss, the bell
  tower's copper-rooster weathervane, spun dizzy by the wind; she sends
  everyone the wrong way until Lupita gives her directions.
- **El Despertador Dormilón** (`art/despertador.rs`): floor 5's boss, the
  inn's twin-bell alarm clock, fast asleep. He wakes up (ringing) once
  Lupita tells him her morning and her yesterday.

## How a floor works

The track reuses `ExploreScene`. Any room whose id starts with `es` is
Spanish:

| Rust track | Spanish track |
|---|---|
| terminal → puzzle (rustc) | chalkboard → lesson (`scenes/leccion.rs`) |
| Codex (Tab) | Tilde's notebook (`scenes/cuaderno.rs`): a table of every word met (Spanish, English, topic, proficiency), filtered by topic (W/S) and proficiency band (A/D: Nueva, Aprendiendo, La sé, Dominada). F drills the filtered words as flashcards (`scenes/tarjetas.rs`, a Leitner deck). A word's topic is the topic of the first regular lesson that teaches it (`spanish::word_table`) |
| bug → quiz | bug → one exercise from `content/espanol/quizzes` |
| boss stages = puzzles | boss stages = lessons with no notes (sentences to type) |

A **lesson** starts with notes and new words, then runs its exercises:

- **choose** (1–9);
- **translate** (type it);
- **fill** the gap;
- **order** the words.

A wrong answer goes back to the end of the queue. Grading (`spanish::grade`)
works like this:

- it ignores case and punctuation;
- a missing accent still counts, but Tilde points it out (`Verdict::Accents`);
- one typo in a word of 6 or more letters passes (`Verdict::Typo`).

To type an accent, press the backtick key after a letter (a » á, n » ñ,
u » ú » ü, ? » ¿, ! » ¡).

**Proficiency.** Every word has a level from 0 to 5 in `gs.vocab`
(saved). Lessons introduce words at level 0. Flashcards and quizzes move a
word up one level when you get it right; a miss drops it back to 1. A word
at 5 is mastered.

## Curriculum

| Floor | Theme | Lessons | Boss |
|---|---|---|---|
| 1 La Entrada | the hacienda | greetings, por favor/gracias, ¿cómo estás?, me llamo; numbers 1–10, ¿cuántos?, sí/no; el/la, un/una, colours, ser | La Piñata Parlanchina: introduce yourself, describe things, say goodbye, all as full sentences |
| 2 El Mercado | the market (cobbles, awnings, fruit crates) | estar and places, ser vs estar, question words; fruit (los/las), food, quiero/necesito, gustar; 11–20, tens to 100, ¿cuánto cuesta?, shopping phrases | La Báscula Regateadora: ask where things are, say what you like and want, haggle over a price |
| 3 La Cocina | the kitchen (checkered tiles, talavera backsplash, copper pots, chile ristras) | kitchen things, tener (hambre/sed), -ar verbs (cocinar), ingredients, tastes with estar, hacer, -er verbs (comer/beber), meals, quantities, the time (son las, a las), family (mi/tu), table phrases | La Olla Gruñona: ask for a place setting when hungry, describe a recipe, say when dinner is and who makes it |
| 4 El Pueblo | the town (cantera flagstones, painted houses, iron grilles, papel picado) | ir (voy, al), places in town, directions (izquierda/derecha/derecho, cerca/lejos, del), al lado de/enfrente de/detrás de/entre, ir a + infinitive, getting around (el camión), ¿adónde?/¿de dónde?/¿cuál?, days of the week, weather (hace calor, llueve), tener que, nosotros | La Veleta Mareada: ask for and give directions, say the weather and your plans, where you're going and how |
| 5 La Posada | the inn (petate floor, añil walls, wooden vigas, sarapes) | reflexives (me levanto, me baño, me acuesto), the inn, routine (primero, luego), preterite -ar and -er (cociné, comí), fui, hice/tuve/estuve, lo/la (direct objects), me/te/le + dar, ¿qué pasó? (nadie, alguien), dormir and ¡que descanses! | El Despertador Dormilón: tell your morning routine, what you did yesterday, and find the lost key |
| 6+ (planned) | | imperfect, commands, comparisons, future | |

Difficulty follows the Rust floors: each floor is about 12 stations plus a
boss whose rounds need everything the floor taught.

Each lesson may only use words from earlier lessons (both floors) and its
own word list. `*emphasis*` in notes and prompts has no italic face: the markers are
dropped and the words read as plain text. Spanish always goes in
**bold**.

Floor 1 never taught **los/las** or **son**, so floor 2
introduces los/las in *Frutas* and avoids **son**; floor 3 teaches **son**
with the time. A test checks this (`spanish::untaught_words`): each
exercise's first answer, the filled-in sentence and the words to order may
only contain taught words (after `normalize`), or their regular plural or
feminine forms (*gatos*, *limones*, *cansada*). Names are in
`spanish::NAMES`. `choose` exercises and alternative answers aren't
checked. Verb forms aren't derived: teach **cocina** as well as
**cocino**.

## Sound

- **Music** (`audio/fiesta.rs`, voices in `audio/voices.rs`). Both songs
  are in 3/4 time:
  - *La Hacienda* plays in the rooms and on the title screen when Spanish
    is picked. It's a ranchera waltz in G major: guitarrón, strummed
    guitar, two trumpets in thirds, violins and marimba.
  - *¡Dale, Piñata!* plays in boss rooms. It's a huapango-style fight in E
    minor, with the accents switching between 3/4 and 6/8 (sesquiáltera)
    and a cajón underneath.

  Strings are Karplus-Strong plucks, tuned to within a cent (there's a
  test). The acoustic mix is spiky, so these songs render about 3 dB
  quieter and `Song::level` turns them up at playback.
- **Effects:**
  - `Strum`: a lesson or the flashcards open.
  - `Correcto`, `Casi`, `Incorrecto`: answer feedback, in marimba.
  - `CardFlip`: a flashcard turns over.
  - `Accent`: the accent key changes a letter.
  - `Fanfare`: a lesson is finished.
  - `PinataHit` and `Candy`: the piñata is hit, then bursts.
  - `Clang` and `Coins`: the scale is hit, then beaten.
  - `Lid` and `LidOff`: the pot is hit (a clay knock and a rattle), then won over (her lid spins down).
  - `Creak` and `Bell`: the weathervane is hit (a rusty pivot squeak and an iron tap), then points true (the church bell tolls twice).
  - `Tick` and `Alarm`: the alarm clock is hit (tick, tock, one ding), then wakes up (the hammer rattling between his bells).

## Content

- `content/espanol/lessons/floorNN/NNN_slug.toml`: ids look like
  `esNN-NNN-slug` and are **permanent**. Boss stages are numbered 101 and up.
- `content/espanol/quizzes/floorNN/`: ids look like `qesNN-NNN-slug`. The
  `after` field names the lesson that unlocks the quiz.
- `content/floors/esNN_*.toml`: the rooms. `[terminals]` lists lesson ids.
- `content/bosses/esNN_*.toml`: the bosses.
- `tests/puzzles.rs` checks that both tracks' rooms chain from their first
  room and that every lesson has exactly one station.
  `spanish::tests::embedded_spanish_content_parses` checks every exercise.

## Future: a Spanish server

The Spanish track needs no server, so the web build is fully static. A
server could still add things a static page can't do:

- **Conversations.** A local model (llama.cpp or Ollama behind
  `tlor-server`) could play a shopkeeper or the boss, with free-form
  replies graded by the model against a rubric. It would be a new exercise
  kind, `Kind::Talk`. `spanish::grade` is the one place that would branch:
  instead of grading in place it starts a job (like `CompileJob`, so the
  frame never blocks) and returns the verdict when the job finishes.
- **Speaking.** In the browser, the Web Speech API
  (`SpeechRecognition`, `lang = "es-MX"`) can turn speech into text with
  no server, through a small miniquad JS plugin like `web/tlor.js`. On
  desktop, a local Whisper model behind the same server would do it. The
  transcript then goes through the existing text grading.
- **Generated practice.** The model could write extra sentences using only
  the words in `gs.vocab`, so practice stays inside what you've learned.

Keep the curriculum rule: generated content may only use words the player
has already met.
