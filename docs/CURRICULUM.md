# Curriculum: The Rust Book, floor by floor

The game follows **The Rust Programming Language** (doc.rust-lang.org/book,
2024 edition, 21 chapters) in order. DSA topics are woven in **as soon as the
chapter gives the player the tools for them**, and never earlier.

Every puzzle has `book = "<chapter>.<section>"` pointing at the section it
teaches (validated by `tests/puzzles.rs`). The puzzle's **concepts must not
go beyond that section and the ones before it**. That rule is the core
contract of this curriculum. For example, a Ch 3 puzzle can't need `&str`
slices (Ch 4.3) or `Vec` (Ch 8.1).

Doc's Codex pages (`content/codex/`) follow the same rule: one page per
concept tag, whose `book` is no later than the first puzzle using it, with
an example that only uses what the Book has covered by then.

> Tolerated early exposure: `println!`/`format!` macros (used from 1.2), and
> `String::from`/`.len()`/`.push_str` from Ch 4.1, the way the Book itself
> uses them before formally covering them.

## Floor map

Target size: 8 to 15 puzzles per floor, plus 1 boss (3 to 5 stages). The
difficulty curve is 1 to 2 at the start of a floor, 3 to 4 at the end, and 5
for the boss.

### Floor 1: The Cell (Ch 1–3) *(16 puzzles in 4 rooms + the Jailer, 3 stages, in a 5th)*
| Book | Topic | Puzzle ideas |
|---|---|---|
| 1.2 | Hello, World! | Print exactly a line ✅ |
| 2 | Guessing game | Parse a number from a string, compare with `match` + `Ordering` (no `rand`: secret is a constant) ✅; the full game: `read_line` from stdin in a `loop`, `continue` on bad input, `break` on a win, with a stand-in `rand` as support code ✅ |
| 3.1 | Variables, mutability, shadowing, consts | `mut` fix ✅, shadowing to change type ✅ |
| 3.2 | Data types | Integer overflow (`saturating_add`) ✅, tuples + arrays (0-based indexes) ✅, `as` casts |
| 3.3 | Functions | Expression vs statement return ✅, block expressions ✅ |
| 3.5 | Control flow | `if` as an expression ✅, `loop` with `break` value ✅, labeled loops, `while` ✅, `for` over ranges ✅ |
| **DSA** | *first algorithms* | Sum/max of an array ✅; FizzBuzz ✅; Fibonacci (iterative, "climbing stairs") ✅; primality test (√n) ✅; GCD (Euclid) ✅; count digits; linear search in `[i32; N]` |
| **Boss** | **The Jailer** | Multi-stage: decode the cell's combination lock with loops and arithmetic ✅ (101 digit sum, 102 reverse digits, 103 first 3 numbers with a prime digit sum) |

Rooms (each door leads to the next): **The Holding Cell** (1.2–3.1:
001 wake up, 004 guessing lock, 002 rusted lever, 005 shadow play) → **The
Guard Room** (3.2–3.3: 006 cistern, 007 guard's note, 008 plank bridge, 003
door code, 016 the guessing game) → **The Counting House** (3.5: 009 torches, 010 echo, 011
FizzBuzz, 012 hoard ledger) → **The Warden's Stair** (DSA: 013 Fibonacci,
014 primes, 015 GCD) → **The Jailer's Hall** (boss). The speed-checked DSA tests are tuned so the naive
version takes over 10 s against the 5 s run limit (measured).

### Floor 2: The Ownership Vaults (Ch 4) *(16 puzzles in 4 rooms + the Borrow Checker, 3 stages, in a 5th)*

Rooms: **Vault Gate** (4.1: 001 moved key, 002 clone, 003 Copy vs move,
004 returning ownership) → **Lending Library** (4.2: 005 `&`, 006 `&mut`,
007 E0499, 008 dangling E0106) → **Slice Gallery** (4.3: 009 `first_word`,
010 E0502 with a slice, 011 array slices, 012 vowels via bytes) → **Mirror
Hall** (DSA: 013 reverse in place, 014 palindrome, 015 `is_sorted`, 016
rotate by three reversals) → **The Checker's Archive** (boss).
| Book | Topic | Puzzle ideas |
|---|---|---|
| 4.1 | Ownership, moves, `Clone`, `Copy`, scope | Fix use-after-move (E0382) three ways: clone, borrow, restructure |
| 4.2 | References, `&mut`, borrow rules | Fix E0499/E0502; dangling reference E0106 |
| 4.3 | Slices, `&str` | `first_word`, sub-slices of arrays |
| **DSA** | *strings and in-place arrays* | Reverse an array in place (two indices + `swap`); palindrome check; count vowels; rotate an array; `is_sorted` |
| **Boss** | **The Borrow Checker** | Each stage is a borrow error to fix without `clone()` ✅ (101 `&`/`&mut` signatures, 102 slice E0502 + dangling E0106, 103 final: compact zeros in place with read/write pointers) |

**Unlocks:** Borrow, Clone.

### Floor 3: The Armory (Ch 5–6) *(16 puzzles in 4 rooms + the Shape Golem, 3 stages, in a 5th)*

Rooms: **Forge Gate** (5.1–5.2: 001 missing field E0063, 002 `..update`,
003 tuple structs, 004 `#[derive(Debug)]` E0277) → **Smithy** (5.3: 005
`area`/`perimeter`, 006 `can_hold`, 007 `Plate::new`/`square`, 008 `&mut
self` E0594; Clone alcove) → **Sigil Hall** (6.x: 009 `Option` split
loot, 010 enum data + `match`, 011 exhaustive E0004, 012 `let ... else`
with `forbid = ["match"]`; Borrow alcove) → **Proving Grounds** (DSA: 013
bounding box, 014 traffic-light state machine, 015 binary search with a
timing test, 016 `match` on a tuple) → **Golem's Crucible** (boss: 101
coin values, 102 the machine struct, 103 `buy -> Option<u32>`).
| Book | Topic | Puzzle ideas |
|---|---|---|
| 5.1–5.3 | Structs, tuple structs, methods, associated fns, `#[derive(Debug)]` | `Rectangle::area`, `can_hold`, `square()` constructor |
| 6.1 | Enums with data, `Option` | `Shape` enum area; `Option<u32>` safe divide |
| 6.2 | `match`, exhaustiveness | Coin sorter; `match` on tuples |
| 6.3 | `if let`, `let ... else` | Concise Option handling |
| **DSA** | *modelling and state* | Points and distances; bounding box; a traffic-light **state machine** enum; binary search on an array returning `Option<usize>` |
| **Boss** | **The Shape Golem** | Implement a tiny vending machine state machine |

**Unlocks:** Match *(not built yet: the Armory reuses Clone and Borrow alcoves)*.

### Floor 4: The Archives (Ch 7–8) *(20 puzzles in 5 rooms + the Grand Index, 3 stages, in a 6th)*

Rooms: **Reading Room** (7.2–7.4: 001 private fn E0603, 002 private field
behind a getter, 003 `use`, 004 `super::`), **Stacks** (8.1: 005 build a
`Vec`, 006 push while borrowed E0502, 007 `get` vs `[]`, 008 dedupe
sorted), **Scriptorium** (8.2: 009 `+` moves vs `format!`, 010 chars vs
bytes, 011 pig latin, 012 title case), **Card Catalogue** (8.3: 013 word
tally with `entry`, 014 median and mode, 015 first unique, 016 two-sum,
100k keys), **Restricted Section** (DSA: 017 balanced brackets with a
stack, 018 anagrams, 019 sliding window, 200k nights, 020 insertion sort
with `.sort` forbidden). The boss is the **Grand Index** (the
Librarian's book, renamed for the art): split words, build the inverted
index, intersect two posting lists with two pointers. 12 bug quizzes.
Not built from the ideas below: RPN calculator, bubble/selection sort,
merge two sorted vecs (the boss's intersection covers it), modules in
separate files (7.5 needs more than one file).
| Book | Topic | Puzzle ideas |
|---|---|---|
| 7.x | Modules, `pub`, `use`, paths | Inline `mod` blocks: fix privacy errors E0603/E0616 |
| 8.1 | `Vec<T>` | Push/pop/iterate; dedupe sorted vec |
| 8.2 | `String`, UTF-8, chars vs bytes | Pig latin (the Book's exercise); char counting |
| 8.3 | `HashMap`, entry API | Word frequency; median and mode (the Book's exercise) |
| **DSA** | *core interview toolkit* | **Hashing:** two-sum, anagram check, first unique char. **Stack** (`Vec` as stack): balanced brackets, RPN calculator. **Two pointers:** merge two sorted vecs, remove duplicates. **Sliding window:** max sum subarray of size k. **Sorting:** implement bubble, insertion and selection sort. **Binary search** on `Vec` |
| **Boss** | **The Grand Index** | Build an inverted index: words → line numbers |

### Floor 5: The Fault Lines (Ch 9) *(17 puzzles in 5 rooms, 2 of them in an optional side room, + the Unwrapper, 3 stages, in a 6th)*
| Book | Topic | Puzzle ideas |
|---|---|---|
| 9.1 | `panic!`, backtraces | Find the panic (index out of bounds) |
| 9.2 | `Result`, `?`, custom errors | Parse "x,y" into a point with errors; chain with `?` |
| 9.3 | When to panic | Validated newtype `Guess::new` |
| **DSA** | *parsing* | Tokenizer for arithmetic expressions; validate a date string; parse a CSV line with quoted fields |
| **Boss** | **The Unwrapper** | Remove every `unwrap()` from a program while keeping its behavior |

**Unlocks:** `?` Dash.

### Floor 6: The Hall of Forms (Ch 10) *(16 puzzles in 4 rooms + the Lifetime Lich, 3 stages, in a 5th)*
| Book | Topic | Puzzle ideas |
|---|---|---|
| 10.1 | Generic fns, structs, enums | `largest<T: PartialOrd>` ✅; `Mould<T, U>` ✅; `impl<T>` vs `impl Point<f64>` ✅ |
| 10.2 | Traits, default methods, trait bounds, `impl Trait` | `Summary` trait ✅; default methods ✅; `Display` for a struct ✅; `T: Summary + Display` ✅ |
| 10.3 | Lifetimes | `longest<'a>` ✅; struct holding `&str` ✅; returning a local (E0515) ✅; tie the output to one input only (elision) ✅ |
| **DSA** | *generic containers* | Generic `Stack<T>` ✅ and `Queue<T>` (two-stack queue, amortized O(1)) ✅; generic insertion sort ✅; generic binary search `T: Ord` ✅; `Matrix` with `Add` ✅ |
| **Boss** | **The Lifetime Lich** | A tokenizer whose tokens borrow `&mut self` instead of the text (E0499) ✅; `split_pair` tied to `line` only ✅; the grimoire: struct lifetimes, `Display` and a result that outlives its list ✅ |

Rooms: **The Moulding Room** (10.1: 001 largest, 002 twin moulds, 003
measuring rod, 004 generic stack) → **The Hall of Traits** (10.2: 005
summary, 006 default inscription, 007 rune display, 008 herald) → **The
Lifetime Crypt** (10.3: 009 longest, 010 excerpt, 011 fading echo, 012
first choice) → **The Forge of Forms** (DSA: 013 queue, 014 sort, 015
binary search, 016 matrix) → **The Lich's Sanctum** (boss). Ch 10 has no
closures, iterator adaptors, match guards or `while let` (all later):
hidden tests drain with `loop { match ... }`. The Book shows operator
traits in ch 20; `Add` is here as "implement a std trait", like `Display`.

### Floor 7: The Proving Grounds (Ch 11–12)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 11.1–11.3 | Writing tests, `assert!`, `#[should_panic]`, `Result` tests | **Reverse puzzles:** player writes tests that catch the hidden buggy implementations (mutation testing) |
| 12.x | minigrep project | Build `search` and `search_case_insensitive`, `Config::build` with args (needs the args/stdin feature, M4) |
| **DSA** | *string searching* | Naive substring search; count occurrences; longest common prefix; (stretch) KMP prefix function |
| **Boss** | **The Examiner** | Write a test suite that kills all 5 mutants |

### Floor 8: The Iterator Mines (Ch 13–14)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 13.1 | Closures, `Fn`/`FnMut`/`FnOnce`, capturing | Sort by key with closures; counter closure |
| 13.2 | Iterators, adapters, consumers | `map`/`filter`/`fold`/`zip`/`enumerate`/`windows`; implement `Iterator` for a struct |
| 13.3–13.4 | Refactoring with iterators, performance | Rewrite loops as iterator chains |
| 14 | Cargo, crates.io (reading + quiz only) | Doc comments and doc-test syntax quiz |
| **DSA** | *functional DSA* | Prefix sums; merge intervals; group-by with `fold`; Fibonacci iterator; Kadane's max subarray; `chunks`/`windows` problems |
| **Boss** | **The Foreman** | A data pipeline of 5 chained transformations |

### Floor 9: The Pointer Labyrinth (Ch 15)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 15.1 | `Box<T>`, recursive types | Cons list; expression tree eval |
| 15.2–15.3 | `Deref`, `Drop` | Custom smart pointer `MyBox`; drop order puzzle |
| 15.4–15.5 | `Rc<T>`, `RefCell<T>`, interior mutability | Shared ownership graph; mock object with `RefCell` |
| 15.6 | Reference cycles, `Weak` | Tree with parent pointers |
| **DSA** | *linked structures* | **Singly linked list** (`Option<Box<Node>>`): push, pop, reverse, find middle. **Binary search tree:** insert, contains, in-order traversal, height. **Graphs** (adjacency list `Vec<Vec<usize>>`): **BFS**, **DFS**, connected components, cycle detection |
| **Boss** | **The Minotaur** | Shortest path out of a grid maze (BFS), then reconstruct the path |

**Unlocks:** Box.

### Floor 10: The Concurrent Forge (Ch 16–17)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 16.1 | `thread::spawn`, `join`, `move` closures | Parallel chunk sums |
| 16.2 | Channels (`mpsc`) | Producer/consumer pipeline |
| 16.3 | `Mutex`, `Arc` | Shared counter; fix E0277 `Rc` not `Send` |
| 16.4 | `Send`/`Sync` | Quiz + fix |
| 17.x | Async/await, futures | Needs a tiny `block_on` executor in puzzle `support` code (no tokio; M4) |
| **DSA** | *parallel algorithms* | Parallel merge sort (split, spawn, merge); map-reduce word count; work queue |
| **Boss** | **The Deadlock Twins** | Find and fix a lock-ordering deadlock; the run times out until it's fixed |

**Unlocks:** Spawn.

### Floor 11: The Shapeshifter's Court (Ch 18–19)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 18.x | Trait objects, `dyn`, state pattern | `Vec<Box<dyn Draw>>`; blog post state pattern |
| 19.x | Patterns everywhere, refutability, `@` bindings, guards | Destructure nested enums; match guards |
| **DSA** | *interpreters* | **Expression evaluator** (tokenizer → recursive-descent parser → AST enum → eval); stack VM; simple regex matcher (`.` and `*`) |
| **Boss** | **The Shapeshifter** | A mini language interpreter, stage by stage |

### Floor 12: The Deep Arcana (Ch 20)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 20.x | `unsafe` (read-only awareness), advanced traits (associated types, operator overloading, supertraits, newtype), advanced types, function pointers, macros (`macro_rules!`) | Implement `Add` for `Point`; `macro_rules! vec_of_strings` |
| **DSA** | *advanced algorithms* | **Heaps:** `BinaryHeap` + `Reverse`, k-largest, **Dijkstra**. **Dynamic programming:** climbing stairs, coin change, LCS, knapsack. **Union-Find** (Kruskal MST). **Trie** (autocomplete). **Topological sort** |
| **Boss** | **The Archmage** | A dungeon-routing problem: weighted shortest path with keys (Dijkstra + state) |

### Floor 13: The Surface (Ch 21)
| Book | Topic | Puzzle ideas |
|---|---|---|
| 21.x | Final project: multithreaded web server | Build the ThreadPool step by step (Worker, Job, channels, graceful shutdown), tested with simulated requests (no real sockets) |
| **Finale** | **The Gauntlet** | A mixed DSA gauntlet across all topics, then the escape cutscene |

## Compiler features the curriculum needs (track in ROADMAP)

| Need | First floor | Plan |
|---|---|---|
| `stdout` / `tests` / `compiles` checks | 1 | ✅ done |
| Provide **stdin** / **args** to the program | 1 (guessing game), 7 | ✅ `stdin = "..."`, `args = [...]` fields in the `stdout` check |
| **Support code** (hidden helper modules, e.g. a fake `rand`, a mini executor) | 1, 10 | ✅ `support = """..."""` (top level) appended between player code and tests |
| **Must-not-contain** rules (e.g. no `.clone()`, no `unwrap`) | 2, 5 | ✅ `forbid = ["clone("]`: comments, strings and spaces ignored |
| **Mutation tests** (player writes tests against buggy impls) | 7 | ✅ `kind = "mutants"`: `subject` + `[[check.mutants]]` find/replace/desc; player tests must pass on the real code and fail on every mutant |
| **Quiz** (multiple choice, predict output) | 1+ (bugs) | Separate `content/quizzes/` format, no compiler needed |
| **Timeout as signal** (deadlock puzzles) | 10 | Already reported as `timed_out` |
