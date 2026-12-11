//! Puzzle definitions (data-driven, from `content/puzzles/**/*.toml`) and
//! grading. Schema documented in `.claude/skills/add-puzzle/SKILL.md`.

use crate::compiler::{RunOutcome, RunRequest};
use serde::Deserialize;
#[cfg(not(target_arch = "wasm32"))]
use std::path::{Path, PathBuf};

/// How a submission is judged.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Check {
    /// It just has to compile (classic "fix the borrow error" puzzles).
    Compiles,
    /// Compile, run `main`, compare trimmed stdout to `expected`. The run
    /// can be given `stdin` (what the player "types"; Book 2 onward) and
    /// command-line `args` (Book 12.1 onward).
    Stdout {
        expected: String,
        #[serde(default)]
        stdin: Option<String>,
        #[serde(default)]
        args: Vec<String>,
    },
    /// Compile with hidden `#[test]` fns appended; all must pass.
    Tests { code: String },
    /// The player writes the tests. `subject` (a function given in the
    /// starter) must stay as it is; the player's tests must pass on it and
    /// fail on every mutant (a copy of the source with `find` replaced by
    /// `replace` inside the subject). Book 11.1 onward.
    Mutants {
        subject: String,
        mutants: Vec<Mutant>,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutant {
    pub find: String,
    pub replace: String,
    /// What this mutant gets wrong, told to the player if it survives.
    pub desc: String,
}

/// Module the player's code is wrapped in for a mutants check; mutants
/// are `__m0`, `__m1`... Its `mod __real {` sits on line 1, so line
/// numbers in errors still match the editor.
const REAL: &str = "__real";

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Puzzle {
    /// Unique, stable id: `fNN-NNN-slug`. Save files reference it; never rename.
    pub id: String,
    pub title: String,
    pub floor: u32,
    /// The Rust Book section this teaches, e.g. `"4.2"` (References and Borrowing).
    /// The curriculum follows the Book's order; see docs/CURRICULUM.md.
    pub book: String,
    /// Curriculum tags, e.g. `["ownership", "clone"]`.
    pub concepts: Vec<String>,
    /// 1 (trivial) ..= 5 (boss).
    pub difficulty: u8,
    #[serde(default = "default_xp")]
    pub xp: u32,
    /// Shown in the editor side panel. Plain text, `\n` for line breaks.
    pub prompt: String,
    /// Code the editor opens with. Must NOT pass the check.
    pub starter: String,
    /// Reference solution. MUST pass the check (enforced by `tests/puzzles.rs`).
    pub solution: String,
    /// Code that may not appear (comments, strings and spaces ignored),
    /// e.g. `["clone("]` for "fix it without cloning".
    #[serde(default)]
    pub forbid: Vec<String>,
    /// Hidden code compiled after the player's (e.g. a stand-in `mod rand`
    /// with a fixed secret, or a tiny executor). Not with `mutants`.
    #[serde(default)]
    pub support: Option<String>,
    /// Progressive hints, cheapest first.
    #[serde(default)]
    pub hints: Vec<String>,
    /// Shown after solving: the "why" behind the answer.
    #[serde(default)]
    pub lesson: String,
    pub check: Check,
}

fn default_xp() -> u32 {
    10
}

impl Puzzle {
    pub fn request(&self, source: &str) -> RunRequest {
        let req = match &self.check {
            Check::Tests { code } => RunRequest::new(source).with_tests(code.clone()),
            Check::Mutants { subject, mutants } => {
                // Test mode with no hidden tests: the player's own run.
                return RunRequest::new(mutant_source(source, subject, mutants)).with_tests("");
            }
            Check::Stdout { stdin, args, .. } => {
                let mut r = RunRequest::new(source).with_args(args.iter().cloned());
                r.stdin = stdin.clone();
                r
            }
            Check::Compiles => RunRequest::new(source),
        };
        match &self.support {
            Some(s) => req.with_support(s.clone()),
            None => req,
        }
    }

    /// The first forbidden pattern in `source`, if any.
    pub fn forbidden(&self, source: &str) -> Option<&str> {
        let code = squash(&strip_comments_and_strings(source));
        self.forbid
            .iter()
            .find(|f| code.contains(&squash(f)))
            .map(String::as_str)
    }

    /// The outcome as the player should see it: for a mutants check, only
    /// their own copy's errors and tests (named as they wrote them).
    pub fn present(&self, mut o: RunOutcome, source: &str) -> RunOutcome {
        if let Check::Mutants { .. } = self.check {
            let lines = source.lines().count().max(1);
            o.diagnostics.retain(|d| d.line.is_none_or(|l| l <= lines));
            o.stderr = own_panics(&o.stderr);
            o.stdout.clear();
            let prefix = format!("{REAL}::");
            o.tests = o
                .tests
                .into_iter()
                .filter_map(|(n, ok)| Some((n.strip_prefix(&prefix)?.to_string(), ok)))
                .collect();
        }
        o
    }

    /// Did this outcome (of compiling `source`) solve the puzzle?
    pub fn grade(&self, source: &str, o: &RunOutcome) -> Verdict {
        if let Some(e) = &o.internal_error {
            return Verdict::Internal(e.clone());
        }
        if o.timed_out {
            return Verdict::Fail("Timed out. Infinite loop?".into());
        }
        if !o.compiled {
            let n = o.errors().count();
            return Verdict::Fail(format!(
                "Did not compile ({n} error{}).",
                if n == 1 { "" } else { "s" }
            ));
        }
        if let Some(f) = self.forbidden(source) {
            return Verdict::Fail(format!(
                "It compiles, but this puzzle doesn't allow `{f}`. Find another way!"
            ));
        }
        match &self.check {
            Check::Compiles => Verdict::Pass,
            Check::Mutants { subject, mutants } => grade_mutants(source, subject, mutants, o),
            Check::Stdout {
                expected, stdin, ..
            } => {
                let typed = stdin
                    .as_deref()
                    .map(|s| format!(" (typed: {})", s.trim_end().replace('\n', " / ")))
                    .unwrap_or_default();
                if !o.run_success {
                    Verdict::Fail(format!("Program panicked or exited with an error{typed}."))
                } else if output_matches(expected, &o.stdout) {
                    Verdict::Pass
                } else {
                    Verdict::Fail(format!(
                        "Expected output{typed}:\n{}\nGot:\n{}",
                        expected.trim(),
                        o.stdout.trim()
                    ))
                }
            }
            Check::Tests { .. } => {
                if o.run_success {
                    Verdict::Pass
                } else {
                    let failed: Vec<_> = o
                        .tests
                        .iter()
                        .filter(|t| !t.1)
                        .map(|t| t.0.as_str())
                        .collect();
                    Verdict::Fail(format!("Failing tests: {}", failed.join(", ")))
                }
            }
        }
    }
}

/// The player's source in `mod __real`, then one mutated copy per mutant.
/// If the subject was edited, only the real copy (grading then says so).
fn mutant_source(source: &str, subject: &str, mutants: &[Mutant]) -> String {
    let mut out = format!("mod {REAL} {{ {source}\n}}\n");
    let subject = subject.trim();
    if !source.contains(subject) {
        return out;
    }
    for (i, m) in mutants.iter().enumerate() {
        let mutated = subject.replacen(&m.find, &m.replace, 1);
        let copy = source.replacen(subject, &mutated, 1);
        out.push_str(&format!("#[allow(dead_code)]\nmod __m{i} {{\n{copy}\n}}\n"));
    }
    out
}

fn grade_mutants(source: &str, subject: &str, mutants: &[Mutant], o: &RunOutcome) -> Verdict {
    if !source.contains(subject.trim()) {
        return Verdict::Fail(
            "Keep the given function exactly as it is: your job is the tests below it.".into(),
        );
    }
    let in_mod = |m: &str| {
        let prefix = format!("{m}::");
        o.tests
            .iter()
            .filter(move |(n, _)| n.starts_with(&prefix))
            .collect::<Vec<_>>()
    };
    let real = in_mod(REAL);
    if real.is_empty() {
        return Verdict::Fail("No tests yet: write at least one `#[test]` function.".into());
    }
    let broken: Vec<&str> = real
        .iter()
        .filter(|t| !t.1)
        .map(|t| t.0.trim_start_matches("__real::"))
        .collect();
    if !broken.is_empty() {
        return Verdict::Fail(format!(
            "These tests fail on the correct function, so they test the wrong thing: {}",
            broken.join(", ")
        ));
    }
    let survivors: Vec<&str> = mutants
        .iter()
        .enumerate()
        .filter(|(i, _)| in_mod(&format!("__m{i}")).iter().all(|t| t.1))
        .map(|(_, m)| m.desc.as_str())
        .collect();
    if survivors.is_empty() {
        Verdict::Pass
    } else {
        Verdict::Fail(format!(
            "All your tests pass, but {} of {} broken versions slip through too:\n- {}",
            survivors.len(),
            mutants.len(),
            survivors.join("\n- ")
        ))
    }
}

/// Source with `//` and `/* */` comments and string/char literals blanked.
fn strip_comments_and_strings(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    while i < c.len() {
        match c[i] {
            '/' if c.get(i + 1) == Some(&'/') => {
                while i < c.len() && c[i] != '\n' {
                    i += 1;
                }
            }
            '/' if c.get(i + 1) == Some(&'*') => {
                i += 2;
                while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                    i += 1;
                }
                i += 2;
            }
            '"' => {
                i += 1;
                while i < c.len() && c[i] != '"' {
                    i += if c[i] == '\\' { 2 } else { 1 };
                }
                i += 1;
                out.push_str("\"\"");
            }
            // A char literal ('x', '\n'), not a lifetime ('a).
            '\'' if c.get(i + 2) == Some(&'\'') || c.get(i + 1) == Some(&'\\') => {
                i += if c.get(i + 1) == Some(&'\\') { 4 } else { 3 };
                out.push_str("' '");
            }
            ch => {
                out.push(ch);
                i += 1;
            }
        }
    }
    out
}

fn squash(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// Keep only the panic reports of the player's own tests (`thread
/// '__real::…' panicked`), with that prefix removed.
fn own_panics(stderr: &str) -> String {
    let mut keep = false;
    let mut out = String::new();
    for line in stderr.lines() {
        if let Some(rest) = line.strip_prefix("thread '") {
            keep = rest.starts_with(&format!("{REAL}::"));
        } else if line.starts_with("note: ") || line.starts_with("failures:") {
            keep = false;
        }
        if keep {
            out.push_str(&line.replacen(&format!("{REAL}::"), "", 1));
            out.push('\n');
        }
    }
    out
}

/// Does `stdout` match the expected output (trailing spaces ignored)?
pub fn output_matches(expected: &str, stdout: &str) -> bool {
    normalize(stdout) == normalize(expected)
}

fn normalize(s: &str) -> String {
    s.trim()
        .lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Pass,
    Fail(String),
    /// Not the player's fault (rustc missing, I/O error).
    Internal(String),
}

/// All puzzles embedded in the binary (`content/puzzles/**`), sorted by id.
pub fn load_embedded() -> Result<Vec<Puzzle>, String> {
    let mut puzzles = crate::content::files_under("content/puzzles/")
        .map(|(path, text)| toml::from_str::<Puzzle>(text).map_err(|e| format!("{path}: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    puzzles.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(puzzles)
}

/// All puzzles in a directory tree on disk, sorted by id (content tests).
#[cfg(not(target_arch = "wasm32"))]
pub fn load_dir(root: &Path) -> Result<Vec<Puzzle>, String> {
    let mut files = Vec::new();
    collect_toml(root, &mut files).map_err(|e| format!("{}: {e}", root.display()))?;
    let mut puzzles = files
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            toml::from_str::<Puzzle>(&text).map_err(|e| format!("{}: {e}", p.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    puzzles.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(puzzles)
}

#[cfg(not(target_arch = "wasm32"))]
fn collect_toml(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let p = entry?.path();
        if p.is_dir() {
            collect_toml(&p, out)?;
        } else if p.extension().is_some_and(|e| e == "toml") {
            out.push(p);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn puzzle(check: &str, forbid: &str) -> Puzzle {
        toml::from_str(&format!(
            "id = \"t\"\ntitle = \"t\"\nfloor = 1\nbook = \"11.1\"\nconcepts = []\n\
             difficulty = 1\nprompt = \"\"\nstarter = \"\"\nsolution = \"\"\n{forbid}\n[check]\n{check}"
        ))
        .unwrap()
    }

    fn outcome(tests: &[(&str, bool)]) -> RunOutcome {
        RunOutcome {
            compiled: true,
            run_success: tests.iter().all(|t| t.1),
            tests: tests.iter().map(|(n, ok)| (n.to_string(), *ok)).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn forbid_ignores_comments_strings_and_spacing() {
        let p = puzzle("kind = \"compiles\"", "forbid = [\"clone(\"]");
        assert_eq!(p.forbidden("let b = a.clone ();"), Some("clone("));
        assert_eq!(p.forbidden("let b = String::clone(&a);"), Some("clone("));
        assert_eq!(
            p.forbidden("// no clone() here\nlet s = \"clone()\";"),
            None
        );
        assert_eq!(
            p.forbidden("/* a.clone() */ let c = 'x'; let r: &'static str = \"\";"),
            None
        );
        let v = p.grade("let b = a.clone();", &outcome(&[]));
        assert!(matches!(v, Verdict::Fail(m) if m.contains("clone(")));
        assert_eq!(p.grade("let b = &a;", &outcome(&[])), Verdict::Pass);
    }

    const MUT: &str = "kind = \"mutants\"\nsubject = \"fn is_even(n: u32) -> bool { n % 2 == 0 }\"\n\
        [[check.mutants]]\nfind = \"== 0\"\nreplace = \"== 1\"\ndesc = \"flipped\"\n\
        [[check.mutants]]\nfind = \"n % 2 == 0\"\nreplace = \"true\"\ndesc = \"always even\"";

    #[test]
    fn mutant_source_wraps_and_mutates_only_the_subject() {
        let p = puzzle(MUT, "");
        let src = "fn is_even(n: u32) -> bool { n % 2 == 0 }\nfn other() -> bool { 3 % 2 == 0 }";
        let req = p.request(src);
        assert!(req.source.starts_with("mod __real { fn is_even"));
        assert!(
            req.source
                .contains("mod __m0 {\nfn is_even(n: u32) -> bool { n % 2 == 1 }")
        );
        assert!(
            req.source
                .contains("mod __m1 {\nfn is_even(n: u32) -> bool { true }")
        );
        assert_eq!(
            req.source.matches("3 % 2 == 0").count(),
            3,
            "other code is untouched"
        );
        assert!(req.tests.is_some());
    }

    #[test]
    fn mutants_grading() {
        let p = puzzle(MUT, "");
        let src = "fn is_even(n: u32) -> bool { n % 2 == 0 }";
        let fail = |v: Verdict, has: &str| matches!(v, Verdict::Fail(m) if m.contains(has));
        assert!(fail(
            p.grade("fn is_even() {}", &outcome(&[])),
            "exactly as it is"
        ));
        assert!(fail(p.grade(src, &outcome(&[])), "No tests"));
        let wrong = outcome(&[("__real::tests::t", false), ("__m0::tests::t", true)]);
        assert!(fail(p.grade(src, &wrong), "tests::t"));
        let weak = outcome(&[
            ("__real::tests::t", true),
            ("__m0::tests::t", false),
            ("__m1::tests::t", true),
        ]);
        assert!(fail(p.grade(src, &weak), "always even"));
        let strong = outcome(&[
            ("__real::tests::t", true),
            ("__m0::tests::t", false),
            ("__m1::tests::t", false),
        ]);
        assert_eq!(p.grade(src, &strong), Verdict::Pass);
        let shown = p.present(strong, src);
        assert_eq!(shown.tests, vec![("tests::t".to_string(), true)]);
    }
}
