//! The Spanish track: lessons (the stations in Spanish rooms), bug quizzes,
//! answer grading, word proficiency and a one-line text input. Pure: no
//! macroquad, so it's all unit-tested.
//!
//! Content lives in `content/espanol/` (see `docs/SPANISH.md`):
//! `lessons/floorNN/NNN_slug.toml` and `quizzes/floorNN/NNN_slug.toml`.
//! Rooms and bosses are shared with the Rust track (`content/floors`,
//! `content/bosses`); Spanish ones have ids starting `es`.
//!
//! Grading is local and instant, so the Spanish track needs no server.
//! [`grade`] is the one seam where a future exercise kind (a conversation
//! with a local AI model, or spoken answers) would hand off to a server
//! instead: see "Future: a Spanish server" in `docs/SPANISH.md`.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Which subject the player is learning. Chosen on the title screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    #[default]
    Rust,
    Spanish,
}

/// The room a new Spanish game starts in.
pub const FIRST_ROOM: &str = "es01-vestibulo";

/// A word taught by a lesson: it joins the flashcards once met.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    pub es: String,
    pub en: String,
    /// A usage note ("formal", "after noon"...).
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// Pick one of `choices`; `answer` is the right index.
    Choose,
    /// Type a translation of `prompt`; any of `answers` is right.
    Translate,
    /// Type the word that fills the `___` in `sentence`.
    Fill,
    /// Put the shuffled `words` back in order (keys 1-9).
    Order,
}

/// One exercise. Which fields matter depends on `kind` (see [`Kind`]);
/// [`Exercise::problems`] checks they're there.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exercise {
    pub kind: Kind,
    /// The question, in English or Spanish ("How do you say *hello*?").
    pub prompt: String,
    #[serde(default)]
    pub choices: Vec<String>,
    #[serde(default)]
    pub answer: usize,
    /// Accepted typed answers (translate, fill). The first is shown when
    /// the player gets it wrong.
    #[serde(default)]
    pub answers: Vec<String>,
    /// For `fill`: the sentence with `___` for the gap.
    #[serde(default)]
    pub sentence: String,
    /// For `order`: the words of the sentence, in the right order.
    #[serde(default)]
    pub words: Vec<String>,
    /// Tilde's nudge (F1).
    #[serde(default)]
    pub hint: String,
    /// Shown after answering: why.
    #[serde(default)]
    pub explain: String,
}

impl Exercise {
    /// The right answer, written out (for "the answer was...").
    pub fn expected(&self) -> String {
        match self.kind {
            Kind::Choose => self.choices.get(self.answer).cloned().unwrap_or_default(),
            Kind::Translate | Kind::Fill => self.answers.first().cloned().unwrap_or_default(),
            Kind::Order => self.words.join(" "),
        }
    }

    /// Authoring mistakes (empty = fine).
    pub fn problems(&self) -> Vec<String> {
        let mut p = Vec::new();
        if self.prompt.trim().is_empty() {
            p.push("empty prompt".to_string());
        }
        match self.kind {
            Kind::Choose => {
                if self.choices.len() < 2 || self.choices.len() > 4 {
                    p.push("choose needs 2 to 4 choices".into());
                }
                if self.answer >= self.choices.len() {
                    p.push("answer is out of range".into());
                }
            }
            Kind::Translate => {
                if self.answers.is_empty() {
                    p.push("translate needs answers".into());
                }
            }
            Kind::Fill => {
                if self.answers.is_empty() {
                    p.push("fill needs answers".into());
                }
                if self.sentence.matches("___").count() != 1 {
                    p.push("fill's sentence needs exactly one ___".into());
                }
            }
            Kind::Order => {
                if self.words.len() < 2 || self.words.len() > 9 {
                    p.push("order needs 2 to 9 words".into());
                }
            }
        }
        p
    }
}

/// A lesson: the station in a Spanish room. Tilde's notes teach the
/// words, then the exercises practise them.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lesson {
    /// Permanent id, `esNN-NNN-slug` (saves use it).
    pub id: String,
    /// Spanish title ("¡Hola!") and its English gloss.
    pub title: String,
    pub title_en: String,
    pub floor: u32,
    /// Short topic label for the interact pill ("Saludos").
    pub topic: String,
    pub xp: u32,
    /// Tilde's teaching (rich text: **bold**, blank line = paragraph).
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub words: Vec<Word>,
    pub exercises: Vec<Exercise>,
}

/// A roaming bug's quick question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Quiz {
    /// Permanent id, `qesNN-NNN-slug`.
    pub id: String,
    pub floor: u32,
    /// The lesson that teaches what it asks: the bug only asks once that
    /// lesson is done.
    pub after: String,
    pub exercise: Exercise,
}

/// A quiz for a bug on `floor`: taught already (its `after` lesson is in
/// `solved`), preferring ones not yet answered right. Seeded.
pub fn pick_quiz<'a>(
    quizzes: &'a [Quiz],
    floor: u32,
    solved: &std::collections::HashSet<String>,
    done: &std::collections::HashSet<String>,
    seed: usize,
) -> Option<&'a Quiz> {
    let ready: Vec<&Quiz> = quizzes
        .iter()
        .filter(|q| q.floor <= floor && solved.contains(&q.after))
        .collect();
    let fresh: Vec<&Quiz> = ready
        .iter()
        .copied()
        .filter(|q| !done.contains(&q.id))
        .collect();
    let pool = if fresh.is_empty() { &ready } else { &fresh };
    if pool.is_empty() {
        None
    } else {
        Some(pool[seed % pool.len()])
    }
}

/// Every embedded file under `prefix`, parsed, in path order.
fn load_all<T: for<'de> Deserialize<'de>>(prefix: &str) -> Result<Vec<T>, String> {
    let mut files: Vec<_> = crate::content::files_under(prefix).collect();
    files.sort_by_key(|(path, _)| *path);
    files
        .into_iter()
        .map(|(path, text)| toml::from_str::<T>(text).map_err(|e| format!("{path}: {e}")))
        .collect()
}

pub fn load_lessons() -> Result<Vec<Lesson>, String> {
    load_all("content/espanol/lessons/")
}

pub fn load_quizzes() -> Result<Vec<Quiz>, String> {
    load_all("content/espanol/quizzes/")
}

// --- Vocabulary order ------------------------------------------------------------

/// Words any lesson may use without teaching them: names.
pub const NAMES: [&str; 6] = ["lupita", "tilde", "ferris", "doc", "méxico", "piñata"];

/// The Spanish an exercise shows the player: the answer it teaches (the
/// first; the others only accept what a learner may know from elsewhere),
/// the filled-in sentence, the words to order. (`choose` is left out: its
/// prompt and choices mix in English.)
pub fn exercise_spanish(ex: &Exercise) -> Vec<String> {
    let first = ex.answers.first().cloned().unwrap_or_default();
    match ex.kind {
        Kind::Choose => Vec::new(),
        Kind::Translate => vec![first],
        Kind::Fill => vec![ex.sentence.replace("___", &first)],
        Kind::Order => vec![ex.words.join(" ")],
    }
}

/// Is `w` a taught word, or a regular form of one: plural (`gatos`,
/// `flores`, `limones` from `limón`), feminine (`cansada`, `rojas`), or the
/// singular of a taught plural (`día` from `días`)?
pub fn is_known_form(w: &str, known: &std::collections::BTreeSet<String>) -> bool {
    let fold = |s: &str| -> String {
        s.chars()
            .map(|c| match c {
                'á' => 'a',
                'é' => 'e',
                'í' => 'i',
                'ó' => 'o',
                'ú' => 'u',
                c => c,
            })
            .collect()
    };
    let mut forms = vec![w.to_string(), format!("{w}s")];
    if let Some(stem) = w.strip_suffix("as") {
        forms.push(format!("{stem}os"));
    } else if let Some(stem) = w.strip_suffix('a') {
        forms.push(format!("{stem}o"));
    }
    for f in forms.clone() {
        if let Some(stem) = f.strip_suffix('s') {
            forms.push(stem.to_string());
        }
    }
    if forms.iter().any(|f| known.contains(f)) {
        return true;
    }
    // Plurals in -es can drop an accent: limón -> limones.
    w.strip_suffix("es")
        .is_some_and(|stem| known.iter().any(|k| fold(k) == fold(stem)))
}

/// Words used before they're taught: `(lesson or quiz id, word)`, in
/// order. A lesson may use the words it teaches and every earlier
/// lesson's (path order); a bug's quiz, those known after its `after`
/// lesson. Words are compared after [`normalize`], one by one, so a
/// taught phrase ("por favor") teaches each of its words.
pub fn untaught_words(lessons: &[Lesson], quizzes: &[Quiz]) -> Vec<(String, String)> {
    use std::collections::{BTreeSet, HashMap};
    let mut known: BTreeSet<String> = NAMES.iter().map(|n| n.to_string()).collect();
    let mut known_after: HashMap<&str, BTreeSet<String>> = HashMap::new();
    let mut out = Vec::new();
    let check =
        |known: &BTreeSet<String>, id: &str, ex: &Exercise, out: &mut Vec<(String, String)>| {
            for text in exercise_spanish(ex) {
                for w in normalize(&text).split_whitespace() {
                    if !is_known_form(w, known) && !out.iter().any(|(i, x)| i == id && x == w) {
                        out.push((id.to_string(), w.to_string()));
                    }
                }
            }
        };
    for l in lessons {
        for w in &l.words {
            known.extend(normalize(&w.es).split_whitespace().map(str::to_string));
        }
        for ex in &l.exercises {
            check(&known, &l.id, ex, &mut out);
        }
        known_after.insert(&l.id, known.clone());
    }
    for q in quizzes {
        match known_after.get(q.after.as_str()) {
            Some(k) => check(k, &q.id, &q.exercise, &mut out),
            None => out.push((q.id.clone(), format!("(no lesson {:?})", q.after))),
        }
    }
    out
}

// --- Grading -----------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Right,
    /// Right letters, missing or wrong accents (á, ñ...). Counts as right;
    /// `expected` shows the proper spelling.
    Accents {
        expected: String,
    },
    /// One letter off in a longer answer: a typo. Counts as right.
    Typo {
        expected: String,
    },
    Wrong {
        expected: String,
    },
}

impl Verdict {
    pub fn passed(&self) -> bool {
        !matches!(self, Verdict::Wrong { .. })
    }
}

/// Lowercase, punctuation (including ¿ ¡) to spaces, whitespace collapsed.
/// Apostrophes stay (English answers like "I'm").
pub fn normalize(s: &str) -> String {
    let cleaned: String = s
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| {
            if c.is_alphanumeric() || c == '\'' {
                c
            } else {
                ' '
            }
        })
        .collect();
    cleaned.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Accents removed: á → a, ñ → n, ü → u.
pub fn fold_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' | 'Ü' => 'U',
            'Ñ' => 'N',
            c => c,
        })
        .collect()
}

/// Edit distance (insert, delete, substitute), by characters.
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// Grade a typed answer against the accepted `answers`.
pub fn grade_text(input: &str, answers: &[String]) -> Verdict {
    let got = normalize(input);
    let expected = answers.first().cloned().unwrap_or_default();
    if got.is_empty() {
        return Verdict::Wrong { expected };
    }
    if answers.iter().any(|a| normalize(a) == got) {
        return Verdict::Right;
    }
    if let Some(a) = answers
        .iter()
        .find(|a| fold_accents(&normalize(a)) == fold_accents(&got))
    {
        return Verdict::Accents {
            expected: a.clone(),
        };
    }
    // One slip in an answer of 6+ letters is a typo, not a wrong word
    // (short words like "gato"/"gata" differ by one letter and mean
    // different things).
    if let Some(a) = answers.iter().find(|a| {
        let n = fold_accents(&normalize(a));
        n.chars().count() >= 6 && distance(&n, &fold_accents(&got)) == 1
    }) {
        return Verdict::Typo {
            expected: a.clone(),
        };
    }
    Verdict::Wrong { expected }
}

/// What the player gave for an exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Response {
    Choice(usize),
    Text(String),
    /// For `order`: indexes into `words`, in the order picked.
    Order(Vec<usize>),
}

/// Grade one response. Every check goes through here: a future
/// server-graded kind (conversation, speech) would branch off here.
pub fn grade(ex: &Exercise, r: &Response) -> Verdict {
    let expected = ex.expected();
    match (ex.kind, r) {
        (Kind::Choose, Response::Choice(i)) if *i == ex.answer => Verdict::Right,
        (Kind::Translate | Kind::Fill, Response::Text(t)) => grade_text(t, &ex.answers),
        (Kind::Order, Response::Order(picked)) => {
            // Compare words, not indexes: a word that appears twice may be
            // picked either way round.
            let got: Vec<&str> = picked
                .iter()
                .filter_map(|&i| ex.words.get(i).map(String::as_str))
                .collect();
            if got.len() == ex.words.len() && got.iter().zip(&ex.words).all(|(a, b)| a == b) {
                Verdict::Right
            } else {
                Verdict::Wrong { expected }
            }
        }
        _ => Verdict::Wrong { expected },
    }
}

/// A shuffled order of `0..n` that is never the identity (for n >= 2):
/// the "put in order" tiles must actually need sorting. Deterministic in
/// `seed`.
pub fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).collect();
    let mut s = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    for i in (1..n).rev() {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = ((s >> 33) as usize) % (i + 1);
        v.swap(i, j);
    }
    if n >= 2 && v.iter().enumerate().all(|(i, &x)| i == x) {
        v.rotate_left(1);
    }
    v
}

// --- Proficiency -----------------------------------------------------------

/// The highest proficiency level a word reaches (Leitner boxes 0..=MAX).
pub const MAX_LEVEL: u8 = 5;

/// Words the player has met and how well they know each (0..=MAX_LEVEL),
/// keyed by the Spanish word. Saved.
pub type Vocab = BTreeMap<String, u8>;

/// Meeting a word adds it at level 0 (keeps its level if known).
pub fn meet(v: &mut Vocab, word: &str) {
    v.entry(word.to_string()).or_insert(0);
}

/// Right: one box up. Wrong: back to box 1 (it was seen, just not kept).
pub fn practise(v: &mut Vocab, word: &str, right: bool) {
    let l = v.entry(word.to_string()).or_insert(0);
    *l = if right {
        (*l + 1).min(MAX_LEVEL)
    } else {
        (*l).min(1)
    };
}

/// Overall proficiency 0..1: the average level over the words met.
pub fn proficiency(v: &Vocab) -> f32 {
    if v.is_empty() {
        return 0.0;
    }
    let sum: u32 = v.values().map(|&l| l as u32).sum();
    sum as f32 / (v.len() as f32 * MAX_LEVEL as f32)
}

/// Words at the top level.
pub fn mastered(v: &Vocab) -> usize {
    v.values().filter(|&&l| l >= MAX_LEVEL).count()
}

/// The lesson words an answer uses (to practise them when it's right):
/// those whose Spanish appears as a whole phrase in `text`.
pub fn words_in<'a>(words: &'a [Word], text: &str) -> Vec<&'a Word> {
    let hay = format!(" {} ", fold_accents(&normalize(text)));
    words
        .iter()
        .filter(|w| {
            let needle = fold_accents(&normalize(&w.es));
            !needle.is_empty() && hay.contains(&format!(" {needle} "))
        })
        .collect()
}

/// A flashcard session: the `n` weakest words first (lowest level; ties
/// broken by a seeded shuffle so it isn't always alphabetical).
pub fn deck(v: &Vocab, n: usize, seed: u64) -> Vec<String> {
    let keys: Vec<&String> = v.keys().collect();
    let order = shuffled(keys.len(), seed);
    let mut words: Vec<(u8, usize, &String)> = keys
        .iter()
        .enumerate()
        .map(|(i, k)| (v[*k], order[i], *k))
        .collect();
    words.sort();
    words
        .into_iter()
        .take(n)
        .map(|(_, _, k)| k.clone())
        .collect()
}

// --- The notebook (word table) ------------------------------------------------

/// How well a word is known, in four bands over the Leitner levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Band {
    /// Level 0: met in a lesson, never practised.
    New,
    /// Levels 1-2.
    Learning,
    /// Levels 3-4.
    Known,
    /// The top level.
    Mastered,
}

impl Band {
    pub const ALL: [Band; 4] = [Band::New, Band::Learning, Band::Known, Band::Mastered];

    pub fn of(level: u8) -> Band {
        match level {
            0 => Band::New,
            1 | 2 => Band::Learning,
            l if l < MAX_LEVEL => Band::Known,
            _ => Band::Mastered,
        }
    }

    /// Spanish label, then English.
    pub fn label(self) -> (&'static str, &'static str) {
        match self {
            Band::New => ("Nueva", "New"),
            Band::Learning => ("Aprendiendo", "Learning"),
            Band::Known => ("La sé", "Known"),
            Band::Mastered => ("Dominada", "Mastered"),
        }
    }
}

/// A row of the word table: a word met, where it was taught, how well
/// it's known.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    pub es: String,
    pub en: String,
    pub note: String,
    /// The topic of the lesson that taught it ("Food"), and its floor.
    pub topic: String,
    pub floor: u32,
    pub level: u8,
}

/// Every word in `vocab`, in teaching order: by the first lesson (by id)
/// that lists it, preferring regular lessons over boss rounds (which only
/// review). Words no lesson lists are left out.
pub fn word_table<'a>(lessons: impl IntoIterator<Item = &'a Lesson>, vocab: &Vocab) -> Vec<Entry> {
    let mut ls: Vec<&Lesson> = lessons.into_iter().collect();
    // Boss rounds last, then by id: a word's category is where it's taught.
    ls.sort_by_key(|l| (l.topic == "Boss", l.id.clone()));
    let mut out: Vec<Entry> = Vec::new();
    for l in ls {
        for w in &l.words {
            let Some(&level) = vocab.get(&w.es) else {
                continue;
            };
            if out.iter().any(|e| e.es == w.es) {
                continue;
            }
            out.push(Entry {
                es: w.es.clone(),
                en: w.en.clone(),
                note: w.note.clone(),
                topic: l.topic.clone(),
                floor: l.floor,
                level,
            });
        }
    }
    out.sort_by_key(|e| e.floor);
    out
}

/// The topics in a word table, in order, with their floor and word count.
pub fn topics(table: &[Entry]) -> Vec<(u32, String, usize)> {
    let mut out: Vec<(u32, String, usize)> = Vec::new();
    for e in table {
        match out.iter_mut().find(|t| t.0 == e.floor && t.1 == e.topic) {
            Some(t) => t.2 += 1,
            None => out.push((e.floor, e.topic.clone(), 1)),
        }
    }
    out
}

// --- Typing ------------------------------------------------------------------

/// The accent key's cycle for a letter: a → á → a, u → ú → ü → u,
/// n → ñ → n, ? → ¿, ! → ¡ (and capitals).
pub fn accent_cycle(c: char) -> Option<char> {
    Some(match c {
        'a' => 'á',
        'á' => 'a',
        'e' => 'é',
        'é' => 'e',
        'i' => 'í',
        'í' => 'i',
        'o' => 'ó',
        'ó' => 'o',
        'u' => 'ú',
        'ú' => 'ü',
        'ü' => 'u',
        'n' => 'ñ',
        'ñ' => 'n',
        'A' => 'Á',
        'Á' => 'A',
        'E' => 'É',
        'É' => 'E',
        'I' => 'Í',
        'Í' => 'I',
        'O' => 'Ó',
        'Ó' => 'O',
        'U' => 'Ú',
        'Ú' => 'Ü',
        'Ü' => 'U',
        'N' => 'Ñ',
        'Ñ' => 'N',
        '?' => '¿',
        '¿' => '?',
        '!' => '¡',
        '¡' => '!',
        _ => return None,
    })
}

/// A one-line text field: the cursor is a char index.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LineInput {
    pub text: String,
    pub cursor: usize,
}

/// The longest answer anyone needs to type.
pub const MAX_INPUT: usize = 120;

impl LineInput {
    fn byte(&self, ci: usize) -> usize {
        self.text
            .char_indices()
            .nth(ci)
            .map_or(self.text.len(), |(b, _)| b)
    }

    pub fn len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn insert(&mut self, c: char) {
        if c.is_control() || self.len() >= MAX_INPUT {
            return;
        }
        let b = self.byte(self.cursor);
        self.text.insert(b, c);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.cursor -= 1;
        let b = self.byte(self.cursor);
        self.text.remove(b);
    }

    pub fn delete(&mut self) {
        if self.cursor < self.len() {
            let b = self.byte(self.cursor);
            self.text.remove(b);
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.len();
    }

    /// The accent key: cycle the letter just before the cursor.
    pub fn accent(&mut self) -> bool {
        if self.cursor == 0 {
            return false;
        }
        let b = self.byte(self.cursor - 1);
        let c = self.text[b..].chars().next().unwrap_or(' ');
        let Some(n) = accent_cycle(c) else {
            return false;
        };
        self.text.replace_range(b..b + c.len_utf8(), &n.to_string());
        true
    }

    pub fn clear(&mut self) {
        self.text.clear();
        self.cursor = 0;
    }

    /// The text before the cursor (to place the caret).
    pub fn before_cursor(&self) -> &str {
        &self.text[..self.byte(self.cursor)]
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bands_cover_every_level() {
        let bands: Vec<Band> = (0..=MAX_LEVEL).map(Band::of).collect();
        assert_eq!(
            bands,
            [
                Band::New,
                Band::Learning,
                Band::Learning,
                Band::Known,
                Band::Known,
                Band::Mastered
            ]
        );
    }

    #[test]
    fn word_table_orders_by_teaching_and_skips_boss_topics() {
        let lesson = |id: &str, floor: u32, topic: &str, words: &[&str]| Lesson {
            id: id.into(),
            title: String::new(),
            title_en: String::new(),
            floor,
            topic: topic.into(),
            xp: 0,
            notes: String::new(),
            words: words
                .iter()
                .map(|w| Word {
                    es: w.to_string(),
                    en: format!("({w})"),
                    note: String::new(),
                })
                .collect(),
            exercises: Vec::new(),
        };
        let ls = [
            lesson("es02-001-x", 2, "Food", &["pan", "queso"]),
            lesson("es01-101-boss", 1, "Boss", &["hola", "pan"]),
            lesson("es01-001-hola", 1, "Saludos", &["hola", "adiós"]),
        ];
        let mut v = Vocab::new();
        for (w, l) in [("hola", 5), ("pan", 2), ("queso", 0)] {
            v.insert(w.into(), l);
        }
        let t = word_table(&ls, &v);
        let rows: Vec<(&str, &str, u8)> = t
            .iter()
            .map(|e| (e.es.as_str(), e.topic.as_str(), e.level))
            .collect();
        assert_eq!(
            rows,
            [
                ("hola", "Saludos", 5),
                ("pan", "Food", 2),
                ("queso", "Food", 0)
            ]
        );
        assert_eq!(
            topics(&t),
            [(1, "Saludos".to_string(), 1), (2, "Food".to_string(), 2)]
        );
    }

    #[test]
    fn known_forms_cover_regular_inflection() {
        let known: std::collections::BTreeSet<String> =
            ["gato", "flor", "limón", "cansado", "días", "rojo"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        for w in [
            "gato", "gatos", "flores", "limones", "cansada", "rojas", "día",
        ] {
            assert!(is_known_form(w, &known), "{w}");
        }
        for w in ["perro", "gata_", "come", "limonada"] {
            assert!(!is_known_form(w, &known), "{w}");
        }
    }

    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn normalizing_ignores_case_punctuation_and_spaces() {
        assert_eq!(normalize("  ¡Hola,   Ferris!  "), "hola ferris");
        assert_eq!(normalize("¿Cómo estás?"), "cómo estás");
        assert_eq!(normalize("I'm fine."), "i'm fine");
    }

    #[test]
    fn grading_text() {
        let a = s(&["¿Cómo estás?", "¿Qué tal?"]);
        assert_eq!(
            grade_text("como estas", &a),
            Verdict::Accents {
                expected: "¿Cómo estás?".into()
            }
        );
        assert_eq!(grade_text("¿cómo estás", &a), Verdict::Right);
        assert_eq!(
            grade_text("que tal", &a),
            Verdict::Accents {
                expected: "¿Qué tal?".into()
            }
        );
        assert!(!grade_text("", &a).passed());
        assert!(!grade_text("hola", &a).passed());
    }

    #[test]
    fn typos_only_on_long_answers() {
        let long = s(&["Buenos días"]);
        assert!(matches!(
            grade_text("buenos diaz", &long),
            Verdict::Typo { .. }
        ));
        assert!(!grade_text("buenas diaz", &long).passed());
        let short = s(&["gato"]);
        assert!(!grade_text("gata", &short).passed());
    }

    #[test]
    fn grading_kinds() {
        let ex = Exercise {
            kind: Kind::Order,
            prompt: "Order".into(),
            choices: vec![],
            answer: 0,
            answers: vec![],
            sentence: String::new(),
            words: s(&["me", "llamo", "Ferris"]),
            hint: String::new(),
            explain: String::new(),
        };
        assert_eq!(grade(&ex, &Response::Order(vec![0, 1, 2])), Verdict::Right);
        assert!(!grade(&ex, &Response::Order(vec![1, 0, 2])).passed());
        assert!(!grade(&ex, &Response::Order(vec![0, 1])).passed());
        assert!(!grade(&ex, &Response::Choice(0)).passed());
        let ex = Exercise {
            kind: Kind::Choose,
            choices: s(&["a", "b"]),
            answer: 1,
            ..ex
        };
        assert_eq!(grade(&ex, &Response::Choice(1)), Verdict::Right);
        assert!(!grade(&ex, &Response::Choice(0)).passed());
        assert_eq!(ex.expected(), "b");
    }

    #[test]
    fn distance_counts_edits() {
        assert_eq!(distance("gato", "gato"), 0);
        assert_eq!(distance("gato", "gatos"), 1);
        assert_eq!(distance("hola", "ola"), 1);
        assert_eq!(distance("dias", "diaz"), 1);
        assert_eq!(distance("abc", ""), 3);
    }

    #[test]
    fn shuffles_are_never_already_sorted() {
        for seed in 0..200 {
            for n in 2..8 {
                let v = shuffled(n, seed);
                let mut sorted = v.clone();
                sorted.sort();
                assert_eq!(sorted, (0..n).collect::<Vec<_>>());
                assert_ne!(v, sorted, "n={n} seed={seed}");
            }
        }
        assert_eq!(shuffled(1, 3), vec![0]);
    }

    #[test]
    fn proficiency_moves_with_practice() {
        let mut v = Vocab::new();
        meet(&mut v, "hola");
        meet(&mut v, "adiós");
        assert_eq!(proficiency(&v), 0.0);
        for _ in 0..7 {
            practise(&mut v, "hola", true);
        }
        assert_eq!(v["hola"], MAX_LEVEL);
        assert_eq!(mastered(&v), 1);
        assert!((proficiency(&v) - 0.5).abs() < 1e-6);
        practise(&mut v, "hola", false);
        assert_eq!(v["hola"], 1);
        meet(&mut v, "hola");
        assert_eq!(v["hola"], 1, "meeting again keeps the level");
        let d = deck(&v, 1, 9);
        assert_eq!(d, vec!["adiós".to_string()], "weakest first");
    }

    #[test]
    fn finds_lesson_words_in_answers() {
        let words = vec![
            Word {
                es: "buenos días".into(),
                en: "good morning".into(),
                note: String::new(),
            },
            Word {
                es: "días".into(),
                en: "days".into(),
                note: String::new(),
            },
            Word {
                es: "sí".into(),
                en: "yes".into(),
                note: String::new(),
            },
        ];
        let hit: Vec<&str> = words_in(&words, "¡Buenos dias, Ferris!")
            .iter()
            .map(|w| w.es.as_str())
            .collect();
        assert_eq!(hit, vec!["buenos días", "días"]);
        assert!(words_in(&words, "sin").is_empty(), "whole words only");
    }

    #[test]
    fn line_input_edits_by_character() {
        let mut l = LineInput::default();
        for c in "nino".chars() {
            l.insert(c);
        }
        l.left();
        assert!(l.accent(), "n -> ñ");
        assert_eq!(l.text, "niño");
        l.end();
        l.backspace();
        l.insert('a');
        assert_eq!(l.text, "niña");
        l.home();
        l.insert('?');
        assert!(l.accent());
        assert_eq!(l.text, "¿niña");
        assert_eq!(l.before_cursor(), "¿");
        l.delete();
        assert_eq!(l.text, "¿iña");
        l.clear();
        assert!(!l.accent());
        assert!(l.is_empty());
    }

    #[test]
    fn accent_cycles_round() {
        let mut c = 'u';
        let mut seen = vec![c];
        for _ in 0..3 {
            c = accent_cycle(c).unwrap();
            seen.push(c);
        }
        assert_eq!(seen, vec!['u', 'ú', 'ü', 'u']);
        assert_eq!(accent_cycle('x'), None);
    }

    #[test]
    fn embedded_spanish_content_parses() {
        let lessons = load_lessons().unwrap();
        assert!(!lessons.is_empty());
        for l in &lessons {
            assert!(l.id.starts_with(&format!("es{:02}-", l.floor)), "{}", l.id);
            for (i, e) in l.exercises.iter().enumerate() {
                assert!(e.problems().is_empty(), "{} #{i}: {:?}", l.id, e.problems());
            }
        }
        for q in load_quizzes().unwrap() {
            assert!(q.id.starts_with(&format!("qes{:02}-", q.floor)), "{}", q.id);
            assert!(q.exercise.problems().is_empty(), "{}", q.id);
        }
    }
}
