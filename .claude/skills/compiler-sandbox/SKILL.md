---
name: compiler-sandbox
description: Use when changing crates/tlor_compiler, crates/tlor_server, src/compiler/ or src/puzzle/ in The Learning of Rust, such as how player code is compiled and run (locally or on the web compile server), diagnostics parsing, timeouts, new check kinds (stdin/args, support code, forbid lists, mutants, quizzes) or grading logic.
---

# Compiler sandbox

On desktop the game compiles the player's code with their **local `rustc`**;
the web build sends it to **`tlor-server`**, which runs the same code. The
files:

- `crates/tlor_compiler/src/lib.rs`: `RunRequest`, `RunOutcome`,
  `WireRequest` (the JSON request), `Health`. All serde; `RunOutcome` is
  the JSON response, so **every field must stay `#[serde(default)]`-safe**
  (old servers/clients must still parse).
- `crates/tlor_compiler/src/runner.rs`: `run_blocking`: temp dir, `rustc`
  invocation, timeouts, libtest output parsing (feature `runner`)
- `crates/tlor_compiler/src/diagnostics.rs`: parses `--error-format=json`
- `crates/tlor_server/src/main.rs`: HTTP: `POST /api/run`,
  `GET /api/health`, limits (body size, `--jobs`), CORS, static files
- `src/compiler/mod.rs`: `CompileJob` (desktop: thread + mpsc; web: HTTP
  poll) and `CompilerStatus`
- `src/puzzle/mod.rs`: the `Check` enum, `Puzzle::request` (builds a
  `RunRequest`), `Puzzle::grade` (→ `Verdict`)

## Invariants (don't break these)

1. **Never block the render thread.** The game uses `CompileJob::spawn` plus
   `poll()`. `run_blocking` is for tests and worker threads only.
2. **stdout and stderr go to files, never pipes.** A chatty program fills a
   pipe buffer and deadlocks `wait`. Output read back is capped at 64 KiB.
3. **Every child has a timeout** (compile 30 s, run 5 s) and is killed when
   it expires. `timed_out` is reported separately, because deadlock and
   complexity puzzles use it as a signal.
4. **Player code comes first in the file.** Anything hidden (tests, future
   `support` code) is appended after it, so diagnostic line numbers match
   the editor. `diagnostics::parse(stderr, player_lines)` nulls out spans
   past the player's code.
5. **One fresh temp dir per run** (`tempfile`), removed on drop. Nothing
   persists between runs.
6. **Infrastructure failures are not the player's fault.** A missing `rustc`
   or an I/O error gives `internal_error` and then `Verdict::Internal`.
   Never show those as failed attempts.
7. **Edition 2024, `--error-format=json`, `--crate-name player`.** Tests use
   `rustc --test` and run with `--test-threads=1`, so the output order is
   deterministic.
8. **The server never trusts the client.** Timeouts and limits are fixed
   server-side (`WireRequest` has no timeout fields). New request fields
   (stdin, args, support code) must be size-limited on the server. See the
   Security section of `docs/WEB.md` before loosening anything.
9. **A new check kind must work on both backends.** Grading runs in the
   game from the `RunOutcome`, so anything grading needs has to travel in
   `RunOutcome` (and its JSON).

## Trust model

The player runs their own code on their own machine, which is equivalent to
`cargo run`. We don't sandbox syscalls. We do prevent accidents: timeouts,
output caps and a temp working dir. Puzzle content ships with the game and
is trusted. If user-shared puzzles are ever added, revisit this (and say so
in DESIGN.md).

## Adding a check kind

1. Add a variant to `puzzle::Check` (serde `tag = "kind"`, snake_case).
2. If it needs new runner input (stdin, args, support code), add a field to
   `RunRequest` with a builder method, and handle it in `runner::assemble`
   or in the run `Command`. Keep invariant 4: support code goes **after**
   the player's code and before tests.
3. Extend `Puzzle::request` and `Puzzle::grade`. Fail messages are shown
   to the player, so make them specific and kind ("Expected 3 lines, got 2").
4. Add unit tests for the parsing and grading logic, and add a real puzzle
   that uses the kind so `tests/puzzles.rs` exercises it end to end.
5. Document the kind in the `add-puzzle` skill schema block and in the
   CURRICULUM.md "Compiler features" table.

Done: `forbid` (`Puzzle::forbidden`, checked in `grade` after a clean
compile) and `mutants` (`mutant_source` wraps the player's code as `mod
__real` on line 1, so error lines still match the editor, plus `mod __mN`
copies; `grade_mutants` judges per module; `present` strips the copies'
diagnostics, test results and panics before the terminal shows them).
Grading needs the submitted source: `grade(src, outcome)`.

Also done: `stdin`/`args` (fields of the `stdout` check; the runner writes
stdin to a file in the temp dir and passes args only to non-test runs)
and puzzle-level `support` code (`assemble` puts it after the player's
code, before the hidden tests). `WireRequest::problem` refuses over
`MAX_ARGS` args or a NUL in one; the body limit caps the rest. Warnings
whose span is past the player's code (support, tests) are dropped in
`diagnostics::parse`: the player can't fix them. `tests/puzzles.rs`
enforces curriculum order: stdin needs book >= 2, args book >= 12.

## Debugging

```sh
export PATH=$HOME/.cargo/bin:$PATH
cargo test compiler        # unit tests for parsing
TLOR_PUZZLE=f01-003 cargo test --test puzzles -- --nocapture
```

To see raw rustc JSON:
`rustc --edition 2024 --error-format=json file.rs 2>&1 | head`.
The useful fields are `level`, `message`, `code.code`,
`spans[].{line_start,column_start,is_primary}` and `rendered`.
