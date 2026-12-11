//! What the editor knows about Rust itself: keywords, primitive types and
//! the parts of `std` the curriculum uses, each with the Book section that
//! teaches it. Pure data.
//!
//! Hover shows any entry. Completion only offers entries whose `book` is
//! at or before the open puzzle's section (curriculum order is sacred).
//! Text is Latin-1 only (the fonts are Latin subsets).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdKind {
    Keyword,
    Primitive,
    Type,
    Trait,
    /// A variant usable without a path (`Some`, `None`, `Ok`, `Err`) or
    /// with its enum (`Ordering::Less`).
    Variant,
    /// Called on a value: `v.len()`.
    Method,
    /// Called on a type: `String::from(..)`.
    AssocFn,
    Macro,
    /// A free function or module path item (`io::stdin`, `std::mem::swap`).
    Function,
    Module,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdItem {
    /// For methods and associated fns: the type they belong to ("String",
    /// "str", "Vec", "slice", "HashMap", "Option", "Result", "Iterator",
    /// "int", "f64", "char", "Ordering", "io"...). Empty otherwise.
    pub owner: &'static str,
    pub name: &'static str,
    pub kind: StdKind,
    /// Shown as code in the hover card.
    pub sig: &'static str,
    /// One or two plain sentences (rich text: `code`, **bold**).
    pub doc: &'static str,
    /// The Book section that introduces it ("8.2"; "2" for chapter 2).
    pub book: &'static str,
}

const fn item(
    owner: &'static str,
    name: &'static str,
    kind: StdKind,
    sig: &'static str,
    doc: &'static str,
    book: &'static str,
) -> StdItem {
    StdItem {
        owner,
        name,
        kind,
        sig,
        doc,
        book,
    }
}

use StdKind::*;

#[rustfmt::skip]
pub const ITEMS: &[StdItem] = &[
    // ----- keywords ---------------------------------------------------------------
    item("", "fn", Keyword, "fn name(arg: Type) -> Ret { ... }", "Defines a function. The last expression without a `;` is its return value.", "1.2"),
    item("", "let", Keyword, "let name: Type = value;", "Binds a value to a name. Bindings are **immutable** unless you write `let mut`.", "2"),
    item("", "mut", Keyword, "let mut name = value;", "Makes a binding (or a reference: `&mut`) mutable, so it can be changed.", "2"),
    item("", "use", Keyword, "use std::io;", "Brings a path into scope so you can use a shorter name.", "2"),
    item("", "const", Keyword, "const MAX: u32 = 100;", "A constant: always immutable, needs a type, written in SCREAMING_CASE.", "3.1"),
    item("", "as", Keyword, "x as u64", "Converts between number types. It can truncate, so mind the range.", "3.2"),
    item("", "true", Keyword, "true", "The `bool` value for yes.", "3.2"),
    item("", "false", Keyword, "false", "The `bool` value for no.", "3.2"),
    item("", "return", Keyword, "return value;", "Leaves the function early with a value. At the end, just write the value without `;`.", "3.3"),
    item("", "if", Keyword, "if cond { ... } else { ... }", "Runs a block when the condition (a `bool`) is true. `if` is an expression: it can produce a value.", "3.5"),
    item("", "else", Keyword, "else { ... }", "The branch taken when the `if` condition is false.", "3.5"),
    item("", "loop", Keyword, "loop { ... }", "Repeats forever, until `break`. `break value` makes the loop produce a value.", "3.5"),
    item("", "while", Keyword, "while cond { ... }", "Repeats while the condition is true.", "3.5"),
    item("", "for", Keyword, "for x in collection { ... }", "Runs the block once per item of an iterator, a range (`0..n`) or a collection.", "3.5"),
    item("", "in", Keyword, "for x in iter", "Separates the loop variable from what a `for` loop walks over.", "3.5"),
    item("", "break", Keyword, "break;", "Leaves the innermost loop (or a labelled one: `break 'outer`).", "3.5"),
    item("", "continue", Keyword, "continue;", "Skips to the next iteration of the loop.", "3.5"),
    item("", "struct", Keyword, "struct Name { field: Type }", "Defines a type that groups named fields.", "5.1"),
    item("", "impl", Keyword, "impl Type { fn method(&self) { ... } }", "Adds methods and associated functions to a type, or implements a trait for it.", "5.3"),
    item("", "self", Keyword, "&self", "The value a method was called on. `&self` borrows it, `&mut self` borrows it mutably, `self` takes it.", "5.3"),
    item("", "Self", Keyword, "Self", "Inside an `impl` or trait: the type being implemented.", "5.3"),
    item("", "enum", Keyword, "enum Name { A, B(u32) }", "Defines a type that is exactly one of several variants, each with its own data.", "6.1"),
    item("", "match", Keyword, "match value { pattern => expr, _ => expr }", "Compares a value against patterns, in order. The compiler checks every case is covered.", "6.2"),
    item("", "mod", Keyword, "mod name { ... }", "Defines a module: a named group of items with its own privacy.", "7.2"),
    item("", "pub", Keyword, "pub fn name()", "Makes an item visible outside its module. Items are private by default.", "7.3"),
    item("", "crate", Keyword, "crate::path", "The root of the current crate, at the start of a path.", "7.3"),
    item("", "super", Keyword, "super::name", "The parent module, at the start of a path.", "7.3"),
    item("", "trait", Keyword, "trait Name { fn method(&self); }", "Defines shared behaviour: methods a type promises to have.", "10.2"),
    item("", "where", Keyword, "where T: Trait", "Lists trait bounds after the signature, to keep it readable.", "10.2"),
    item("", "move", Keyword, "move || ...", "Makes a closure take ownership of the values it uses.", "13.1"),
    item("", "dyn", Keyword, "Box<dyn Trait>", "A trait object: some type implementing the trait, chosen at run time.", "18.2"),
    item("", "ref", Keyword, "ref name", "In a pattern: bind by reference instead of moving the value.", "19.2"),
    item("", "type", Keyword, "type Name = Type;", "A type alias: another name for an existing type.", "20.3"),
    item("", "static", Keyword, "static NAME: Type = value;", "A global value with a fixed address for the whole program.", "20.1"),
    item("", "unsafe", Keyword, "unsafe { ... }", "Lets you do the few things the compiler can't check. You promise they're right.", "20.1"),
    item("", "async", Keyword, "async fn name()", "A function that returns a future: work that can pause and resume.", "17.1"),
    item("", "await", Keyword, "future.await", "Waits for a future to finish, letting other work run meanwhile.", "17.1"),
    // ----- primitive types ------------------------------------------------------------
    item("", "i32", Primitive, "i32", "A 32-bit signed integer: the default integer type. Range -2147483648 to 2147483647.", "3.2"),
    item("", "i64", Primitive, "i64", "A 64-bit signed integer.", "3.2"),
    item("", "i8", Primitive, "i8", "An 8-bit signed integer: -128 to 127.", "3.2"),
    item("", "i16", Primitive, "i16", "A 16-bit signed integer.", "3.2"),
    item("", "i128", Primitive, "i128", "A 128-bit signed integer.", "3.2"),
    item("", "u8", Primitive, "u8", "An 8-bit unsigned integer, 0 to 255: one byte.", "3.2"),
    item("", "u16", Primitive, "u16", "A 16-bit unsigned integer.", "3.2"),
    item("", "u32", Primitive, "u32", "A 32-bit unsigned integer: 0 to 4294967295.", "3.2"),
    item("", "u64", Primitive, "u64", "A 64-bit unsigned integer.", "3.2"),
    item("", "u128", Primitive, "u128", "A 128-bit unsigned integer.", "3.2"),
    item("", "usize", Primitive, "usize", "An unsigned integer the size of a pointer. Used for lengths and indexes.", "3.2"),
    item("", "isize", Primitive, "isize", "A signed integer the size of a pointer.", "3.2"),
    item("", "f64", Primitive, "f64", "A 64-bit floating-point number: the default for decimals.", "3.2"),
    item("", "f32", Primitive, "f32", "A 32-bit floating-point number.", "3.2"),
    item("", "bool", Primitive, "bool", "`true` or `false`.", "3.2"),
    item("", "char", Primitive, "char", "One Unicode scalar value, written in single quotes: `'a'`. Four bytes.", "3.2"),
    item("", "str", Primitive, "&str", "A string slice: a borrowed view of UTF-8 text. String literals are `&str`.", "4.3"),
    // ----- std types, traits, variants --------------------------------------------------
    item("", "String", Type, "String", "A growable, owned UTF-8 string, stored on the heap.", "4.1"),
    item("", "Vec", Type, "Vec<T>", "A growable list of values of one type, stored on the heap.", "8.1"),
    item("", "HashMap", Type, "HashMap<K, V>", "Maps keys to values. Import it: `use std::collections::HashMap;`.", "8.3"),
    item("", "HashSet", Type, "HashSet<T>", "A set of unique values. Import it: `use std::collections::HashSet;`.", "8.3"),
    item("", "Option", Type, "enum Option<T> { None, Some(T) }", "A value that might be missing: `Some(value)` or `None`. Rust's answer to null.", "6.1"),
    item("", "Result", Type, "enum Result<T, E> { Ok(T), Err(E) }", "The outcome of something that can fail: `Ok(value)` or `Err(error)`.", "9.2"),
    item("", "Box", Type, "Box<T>", "Owns a value on the heap. Useful for recursive types and trait objects.", "15.1"),
    item("", "Rc", Type, "Rc<T>", "A reference-counted pointer: several owners share one value.", "15.4"),
    item("", "RefCell", Type, "RefCell<T>", "Interior mutability: borrow rules checked at run time instead.", "15.5"),
    item("", "Ordering", Type, "enum Ordering { Less, Equal, Greater }", "The result of comparing two values. From `std::cmp`.", "2"),
    item("Ordering", "Less", Variant, "Ordering::Less", "The first value is smaller.", "2"),
    item("Ordering", "Equal", Variant, "Ordering::Equal", "The values are equal.", "2"),
    item("Ordering", "Greater", Variant, "Ordering::Greater", "The first value is bigger.", "2"),
    item("Option", "Some", Variant, "Some(T)", "An `Option` holding a value.", "6.1"),
    item("Option", "None", Variant, "None", "An `Option` with no value.", "6.1"),
    item("Result", "Ok", Variant, "Ok(T)", "A `Result` that succeeded, holding the value.", "9.2"),
    item("Result", "Err", Variant, "Err(E)", "A `Result` that failed, holding the error.", "9.2"),
    item("", "Debug", Trait, "#[derive(Debug)]", "Lets a value be printed for programmers with `{:?}` (or `{:#?}`).", "5.2"),
    item("", "Clone", Trait, "#[derive(Clone)]", "Lets a value be explicitly duplicated with `.clone()`.", "4.1"),
    item("", "Copy", Trait, "#[derive(Clone, Copy)]", "Simple values that are copied, not moved, on assignment.", "4.1"),
    item("", "PartialEq", Trait, "#[derive(PartialEq)]", "Lets values be compared with `==` and `!=`.", "5.2"),
    item("", "Display", Trait, "impl fmt::Display for T", "Lets a value be printed for users with `{}`.", "10.2"),
    item("", "Iterator", Trait, "trait Iterator { type Item; fn next(&mut self) -> Option<Self::Item>; }", "Anything that produces a sequence of values, one `next()` at a time.", "13.2"),
    // ----- modules and free functions ---------------------------------------------------
    item("", "std", Module, "std", "The standard library.", "2"),
    item("", "io", Module, "std::io", "Input and output: reading stdin, writing stdout.", "2"),
    item("", "collections", Module, "std::collections", "More collections: `HashMap`, `HashSet`, `VecDeque`...", "8.3"),
    item("", "cmp", Module, "std::cmp", "Comparing values: `Ordering`, `min`, `max`.", "2"),
    item("io", "stdin", Function, "fn stdin() -> Stdin", "A handle to the program's standard input.", "2"),
    item("Stdin", "read_line", Method, "fn read_line(&self, buf: &mut String) -> io::Result<usize>", "Reads one line (with its newline) and appends it to `buf`.", "2"),
    item("mem", "swap", Function, "fn swap<T>(a: &mut T, b: &mut T)", "Swaps two values in place.", "8.1"),
    // ----- macros --------------------------------------------------------------------
    item("", "println!", Macro, "println!(\"{} {x}\", a)", "Prints a line to stdout. `{}` shows a value, `{:?}` its debug form, `{x}` a variable.", "1.2"),
    item("", "print!", Macro, "print!(\"...\")", "Like `println!`, without the newline.", "1.2"),
    item("", "todo!", Macro, "todo!()", "Marks unfinished code. It compiles, then panics if it runs.", "3.3"),
    item("", "dbg!", Macro, "dbg!(expr)", "Prints the expression, its value and the line to stderr, and returns the value.", "5.2"),
    item("", "vec!", Macro, "vec![1, 2, 3]", "Creates a `Vec` with these values (or `vec![0; n]`: n zeros).", "8.1"),
    item("", "format!", Macro, "format!(\"{}-{}\", a, b)", "Like `println!`, but returns the `String` instead of printing it.", "8.2"),
    item("", "panic!", Macro, "panic!(\"message\")", "Stops the program with an error message. For bugs, not for expected failures.", "9.1"),
    item("", "assert!", Macro, "assert!(cond)", "Panics if the condition is false. Used in tests.", "11.1"),
    item("", "assert_eq!", Macro, "assert_eq!(left, right)", "Panics, showing both values, if they're not equal. Used in tests.", "11.1"),
    item("", "assert_ne!", Macro, "assert_ne!(left, right)", "Panics if the two values are equal.", "11.1"),
    item("", "eprintln!", Macro, "eprintln!(\"...\")", "Like `println!`, but to stderr.", "12.6"),
    // ----- String ----------------------------------------------------------------------
    item("String", "from", AssocFn, "fn from(s: &str) -> String", "Makes an owned `String` from a string literal.", "4.1"),
    item("String", "new", AssocFn, "fn new() -> String", "An empty `String`.", "2"),
    item("String", "with_capacity", AssocFn, "fn with_capacity(n: usize) -> String", "An empty `String` with room for `n` bytes.", "8.2"),
    item("String", "push_str", Method, "fn push_str(&mut self, s: &str)", "Appends a string slice.", "4.1"),
    item("String", "push", Method, "fn push(&mut self, c: char)", "Appends one character.", "8.2"),
    item("String", "len", Method, "fn len(&self) -> usize", "The length in **bytes** (not characters).", "4.2"),
    item("String", "clear", Method, "fn clear(&mut self)", "Empties the string.", "4.3"),
    item("String", "as_str", Method, "fn as_str(&self) -> &str", "Borrows the whole `String` as a `&str`.", "8.2"),
    item("String", "is_empty", Method, "fn is_empty(&self) -> bool", "True if the length is 0.", "8.2"),
    item("String", "clone", Method, "fn clone(&self) -> String", "A deep copy: new heap memory with the same text.", "4.1"),
    item("String", "pop", Method, "fn pop(&mut self) -> Option<char>", "Removes and returns the last character.", "8.2"),
    item("String", "insert", Method, "fn insert(&mut self, i: usize, c: char)", "Inserts a character at byte index `i`.", "8.2"),
    // ----- str -------------------------------------------------------------------------
    item("str", "len", Method, "fn len(&self) -> usize", "The length in **bytes** (not characters).", "4.3"),
    item("str", "as_bytes", Method, "fn as_bytes(&self) -> &[u8]", "The text's bytes, as a slice of `u8`.", "4.3"),
    item("str", "trim", Method, "fn trim(&self) -> &str", "The text without leading and trailing whitespace (newlines too).", "2"),
    item("str", "parse", Method, "fn parse<F>(&self) -> Result<F, F::Err>", "Parses the text into another type, such as a number: `s.parse::<u32>()`.", "2"),
    item("str", "to_string", Method, "fn to_string(&self) -> String", "An owned `String` copy of the text.", "8.2"),
    item("str", "chars", Method, "fn chars(&self) -> Chars", "Iterates over the characters (`char`s), not the bytes.", "8.2"),
    item("str", "bytes", Method, "fn bytes(&self) -> Bytes", "Iterates over the raw bytes (`u8`s).", "8.2"),
    item("str", "is_empty", Method, "fn is_empty(&self) -> bool", "True if the length is 0.", "8.2"),
    item("str", "to_uppercase", Method, "fn to_uppercase(&self) -> String", "A new `String` in upper case.", "8.2"),
    item("str", "to_lowercase", Method, "fn to_lowercase(&self) -> String", "A new `String` in lower case.", "8.2"),
    item("str", "starts_with", Method, "fn starts_with(&self, p: &str) -> bool", "True if the text begins with `p`.", "8.2"),
    item("str", "ends_with", Method, "fn ends_with(&self, p: &str) -> bool", "True if the text ends with `p`.", "8.2"),
    item("str", "split_whitespace", Method, "fn split_whitespace(&self) -> SplitWhitespace", "Iterates over the words, split on any whitespace.", "8.3"),
    item("str", "split", Method, "fn split(&self, sep: &str) -> Split", "Iterates over the pieces between each `sep`.", "8.2"),
    item("str", "contains", Method, "fn contains(&self, p: &str) -> bool", "True if `p` appears in the text.", "8.2"),
    item("str", "replace", Method, "fn replace(&self, from: &str, to: &str) -> String", "A new `String` with every `from` replaced by `to`.", "8.2"),
    item("str", "lines", Method, "fn lines(&self) -> Lines", "Iterates over the lines of the text.", "12.3"),
    item("str", "find", Method, "fn find(&self, p: &str) -> Option<usize>", "The byte index of the first `p`, if any.", "8.2"),
    item("str", "repeat", Method, "fn repeat(&self, n: usize) -> String", "The text `n` times over.", "8.2"),
    item("str", "cmp", Method, "fn cmp(&self, other: &Self) -> Ordering", "Compares two values: `Less`, `Equal` or `Greater`.", "2"),
    // ----- Vec and slices -----------------------------------------------------------------
    item("Vec", "new", AssocFn, "fn new() -> Vec<T>", "An empty vector.", "8.1"),
    item("Vec", "with_capacity", AssocFn, "fn with_capacity(n: usize) -> Vec<T>", "An empty vector with room for `n` items.", "8.1"),
    item("Vec", "push", Method, "fn push(&mut self, value: T)", "Adds a value at the end.", "8.1"),
    item("Vec", "pop", Method, "fn pop(&mut self) -> Option<T>", "Removes and returns the last value, or `None` if empty.", "8.1"),
    item("Vec", "insert", Method, "fn insert(&mut self, i: usize, value: T)", "Inserts at index `i`, shifting the rest right. O(n).", "8.1"),
    item("Vec", "remove", Method, "fn remove(&mut self, i: usize) -> T", "Removes index `i`, shifting the rest left. O(n).", "8.1"),
    item("Vec", "clear", Method, "fn clear(&mut self)", "Removes every value.", "8.1"),
    item("Vec", "truncate", Method, "fn truncate(&mut self, len: usize)", "Keeps only the first `len` values.", "8.1"),
    item("Vec", "extend", Method, "fn extend(&mut self, iter: I)", "Adds every value from an iterator or collection.", "8.1"),
    item("Vec", "clone", Method, "fn clone(&self) -> Vec<T>", "A deep copy of the vector and its values.", "4.1"),
    item("slice", "len", Method, "fn len(&self) -> usize", "How many items there are.", "4.3"),
    item("slice", "iter", Method, "fn iter(&self) -> Iter<T>", "Iterates over `&T` references to each item.", "4.3"),
    item("slice", "is_empty", Method, "fn is_empty(&self) -> bool", "True if there are no items.", "8.1"),
    item("slice", "get", Method, "fn get(&self, i: usize) -> Option<&T>", "The item at `i`, or `None` if out of bounds (indexing with `[i]` would panic).", "8.1"),
    item("slice", "first", Method, "fn first(&self) -> Option<&T>", "The first item, or `None` if empty.", "8.1"),
    item("slice", "last", Method, "fn last(&self) -> Option<&T>", "The last item, or `None` if empty.", "8.1"),
    item("slice", "contains", Method, "fn contains(&self, x: &T) -> bool", "True if some item equals `x`. O(n).", "8.1"),
    item("slice", "iter_mut", Method, "fn iter_mut(&mut self) -> IterMut<T>", "Iterates over `&mut T` references, to change items in place.", "8.1"),
    item("slice", "sort", Method, "fn sort(&mut self)", "Sorts in place, smallest first. Stable, O(n log n).", "8.1"),
    item("slice", "sort_unstable", Method, "fn sort_unstable(&mut self)", "Sorts in place; equal items may swap. Usually faster.", "8.1"),
    item("slice", "reverse", Method, "fn reverse(&mut self)", "Reverses the order in place.", "8.1"),
    item("slice", "swap", Method, "fn swap(&mut self, a: usize, b: usize)", "Swaps the items at two indexes.", "8.1"),
    item("slice", "binary_search", Method, "fn binary_search(&self, x: &T) -> Result<usize, usize>", "Searches a **sorted** slice in O(log n): `Ok(index)` or `Err(where it would go)`.", "8.1"),
    item("slice", "windows", Method, "fn windows(&self, n: usize) -> Windows<T>", "Iterates over every run of `n` neighbouring items.", "8.1"),
    item("slice", "chunks", Method, "fn chunks(&self, n: usize) -> Chunks<T>", "Iterates over pieces of `n` items (the last may be shorter).", "8.1"),
    item("slice", "join", Method, "fn join(&self, sep: &str) -> String", "Joins strings with `sep` between them.", "8.2"),
    item("slice", "to_vec", Method, "fn to_vec(&self) -> Vec<T>", "Copies the slice into a new `Vec`.", "8.1"),
    // ----- HashMap ----------------------------------------------------------------------
    item("HashMap", "new", AssocFn, "fn new() -> HashMap<K, V>", "An empty map.", "8.3"),
    item("HashMap", "insert", Method, "fn insert(&mut self, k: K, v: V) -> Option<V>", "Stores `v` under `k`, returning the old value if there was one.", "8.3"),
    item("HashMap", "get", Method, "fn get(&self, k: &K) -> Option<&V>", "The value for `k`, or `None`.", "8.3"),
    item("HashMap", "get_mut", Method, "fn get_mut(&mut self, k: &K) -> Option<&mut V>", "A mutable reference to the value for `k`, or `None`.", "8.3"),
    item("HashMap", "contains_key", Method, "fn contains_key(&self, k: &K) -> bool", "True if `k` has a value.", "8.3"),
    item("HashMap", "remove", Method, "fn remove(&mut self, k: &K) -> Option<V>", "Removes `k` and returns its value.", "8.3"),
    item("HashMap", "entry", Method, "fn entry(&mut self, k: K) -> Entry<K, V>", "The slot for `k`, filled or not. Pair with `or_insert`.", "8.3"),
    item("Entry", "or_insert", Method, "fn or_insert(self, default: V) -> &mut V", "Fills the slot with `default` if empty, and returns a mutable reference to the value.", "8.3"),
    item("HashMap", "keys", Method, "fn keys(&self) -> Keys<K, V>", "Iterates over the keys, in no particular order.", "8.3"),
    item("HashMap", "values", Method, "fn values(&self) -> Values<K, V>", "Iterates over the values, in no particular order.", "8.3"),
    item("HashMap", "len", Method, "fn len(&self) -> usize", "How many keys are stored.", "8.3"),
    // ----- Option and Result ----------------------------------------------------------------
    item("Option", "is_some", Method, "fn is_some(&self) -> bool", "True if there's a value.", "6.1"),
    item("Option", "is_none", Method, "fn is_none(&self) -> bool", "True if there's no value.", "6.1"),
    item("Option", "unwrap_or", Method, "fn unwrap_or(self, default: T) -> T", "The value, or `default` if `None`.", "6.1"),
    item("Option", "unwrap", Method, "fn unwrap(self) -> T", "The value, or a **panic** if `None`. Prefer `match`, `if let` or `?`.", "9.2"),
    item("Option", "expect", Method, "fn expect(self, msg: &str) -> T", "Like `unwrap`, with your panic message.", "9.2"),
    item("Option", "ok_or", Method, "fn ok_or(self, err: E) -> Result<T, E>", "Turns `Some(v)` into `Ok(v)` and `None` into `Err(err)`.", "9.2"),
    item("Option", "map", Method, "fn map(self, f: F) -> Option<U>", "Applies a closure to the value, if there is one.", "13.1"),
    item("Option", "take", Method, "fn take(&mut self) -> Option<T>", "Takes the value out, leaving `None` behind.", "17.1"),
    item("Result", "is_ok", Method, "fn is_ok(&self) -> bool", "True if it's `Ok`.", "9.2"),
    item("Result", "is_err", Method, "fn is_err(&self) -> bool", "True if it's `Err`.", "9.2"),
    item("Result", "unwrap", Method, "fn unwrap(self) -> T", "The `Ok` value, or a **panic** on `Err`.", "9.2"),
    item("Result", "expect", Method, "fn expect(self, msg: &str) -> T", "Like `unwrap`, with your panic message.", "2"),
    item("Result", "unwrap_or", Method, "fn unwrap_or(self, default: T) -> T", "The `Ok` value, or `default` on `Err`.", "9.2"),
    item("Result", "ok", Method, "fn ok(self) -> Option<T>", "`Some` of the `Ok` value, dropping any error.", "9.2"),
    item("Result", "map_err", Method, "fn map_err(self, f: F) -> Result<T, F2>", "Applies a closure to the error, if there is one.", "13.1"),
    // ----- numbers and chars ---------------------------------------------------------------
    item("int", "pow", Method, "fn pow(self, exp: u32) -> Self", "Raises the number to a power.", "3.2"),
    item("int", "abs", Method, "fn abs(self) -> Self", "The absolute value (signed types).", "3.2"),
    item("int", "min", Method, "fn min(self, other: Self) -> Self", "The smaller of two values.", "3.2"),
    item("int", "max", Method, "fn max(self, other: Self) -> Self", "The larger of two values.", "3.2"),
    item("int", "checked_add", Method, "fn checked_add(self, rhs: Self) -> Option<Self>", "The sum, or `None` on overflow.", "3.2"),
    item("int", "checked_sub", Method, "fn checked_sub(self, rhs: Self) -> Option<Self>", "The difference, or `None` on overflow.", "3.2"),
    item("int", "checked_mul", Method, "fn checked_mul(self, rhs: Self) -> Option<Self>", "The product, or `None` on overflow.", "3.2"),
    item("int", "wrapping_add", Method, "fn wrapping_add(self, rhs: Self) -> Self", "The sum, wrapping around on overflow.", "3.2"),
    item("int", "saturating_sub", Method, "fn saturating_sub(self, rhs: Self) -> Self", "The difference, stopping at the type's minimum.", "3.2"),
    item("int", "to_string", Method, "fn to_string(&self) -> String", "The number as text.", "8.2"),
    item("int", "cmp", Method, "fn cmp(&self, other: &Self) -> Ordering", "Compares two values: `Less`, `Equal` or `Greater`.", "2"),
    item("f64", "sqrt", Method, "fn sqrt(self) -> f64", "The square root.", "3.2"),
    item("f64", "abs", Method, "fn abs(self) -> f64", "The absolute value.", "3.2"),
    item("f64", "round", Method, "fn round(self) -> f64", "Rounds to the nearest whole number.", "3.2"),
    item("f64", "floor", Method, "fn floor(self) -> f64", "Rounds down.", "3.2"),
    item("char", "is_alphabetic", Method, "fn is_alphabetic(self) -> bool", "True for letters.", "8.2"),
    item("char", "is_numeric", Method, "fn is_numeric(self) -> bool", "True for digits (any script).", "8.2"),
    item("char", "is_ascii_digit", Method, "fn is_ascii_digit(&self) -> bool", "True for `'0'` to `'9'`.", "8.2"),
    item("char", "is_whitespace", Method, "fn is_whitespace(self) -> bool", "True for spaces, tabs and newlines.", "8.2"),
    item("char", "is_uppercase", Method, "fn is_uppercase(self) -> bool", "True for capital letters.", "8.2"),
    item("char", "to_digit", Method, "fn to_digit(self, radix: u32) -> Option<u32>", "The digit's value (`'7'` -> `Some(7)`), or `None`.", "8.2"),
    item("char", "to_ascii_uppercase", Method, "fn to_ascii_uppercase(&self) -> char", "The upper-case letter (ASCII only).", "8.2"),
    item("char", "to_ascii_lowercase", Method, "fn to_ascii_lowercase(&self) -> char", "The lower-case letter (ASCII only).", "8.2"),
    // ----- iterators -------------------------------------------------------------------------
    item("Iterator", "rev", Method, "fn rev(self) -> Rev<Self>", "Iterates in reverse: `(1..4).rev()` gives 3, 2, 1.", "3.5"),
    item("Iterator", "enumerate", Method, "fn enumerate(self) -> Enumerate<Self>", "Pairs each item with its index: `(i, item)`.", "4.3"),
    item("Iterator", "next", Method, "fn next(&mut self) -> Option<Self::Item>", "The next item, or `None` when done.", "13.2"),
    item("Iterator", "map", Method, "fn map(self, f: F) -> Map<Self, F>", "Transforms each item with a closure. Lazy: needs a consumer.", "13.2"),
    item("Iterator", "filter", Method, "fn filter(self, p: P) -> Filter<Self, P>", "Keeps the items the closure returns `true` for.", "13.2"),
    item("Iterator", "collect", Method, "fn collect<B>(self) -> B", "Gathers the items into a collection (`Vec`, `String`, `HashMap`...).", "13.2"),
    item("Iterator", "sum", Method, "fn sum<S>(self) -> S", "Adds every item up.", "13.2"),
    item("Iterator", "count", Method, "fn count(self) -> usize", "How many items there are.", "13.2"),
    item("Iterator", "zip", Method, "fn zip(self, other: U) -> Zip<Self, U>", "Walks two iterators together, in pairs.", "13.2"),
    item("Iterator", "fold", Method, "fn fold(self, init: B, f: F) -> B", "Combines every item into one value, starting from `init`.", "13.2"),
    item("Iterator", "any", Method, "fn any(&mut self, f: F) -> bool", "True if the closure is true for some item.", "13.2"),
    item("Iterator", "all", Method, "fn all(&mut self, f: F) -> bool", "True if the closure is true for every item.", "13.2"),
    item("Iterator", "position", Method, "fn position(&mut self, p: P) -> Option<usize>", "The index of the first item matching the closure.", "13.2"),
    item("Iterator", "skip", Method, "fn skip(self, n: usize) -> Skip<Self>", "Skips the first `n` items.", "13.2"),
    item("Iterator", "take", Method, "fn take(self, n: usize) -> Take<Self>", "Stops after `n` items.", "13.2"),
    item("Iterator", "peekable", Method, "fn peekable(self) -> Peekable<Self>", "Lets you look at the next item without taking it.", "13.2"),
];

/// Parse a Book section ("8.2", "2") into a comparable (chapter, section).
pub fn section(book: &str) -> (u32, u32) {
    let mut it = book
        .split('.')
        .map(|n| n.trim().parse::<u32>().unwrap_or(0));
    (it.next().unwrap_or(0), it.next().unwrap_or(0))
}

/// Is `item` taught at or before `book`?
pub fn taught(item: &StdItem, book: (u32, u32)) -> bool {
    section(item.book) <= book
}

/// Owner groups a receiver type's methods come from: a `String` also has
/// every `str` method, a `Vec` every slice method, and so on. `None` means
/// the type is unknown (offer everything).
pub fn owners_for(ty: &str) -> Option<&'static [&'static str]> {
    let t = ty.trim_start_matches('&').trim_start_matches("mut ").trim();
    let base = t.split(['<', ' ']).next().unwrap_or(t);
    Some(match base {
        "String" => &["String", "str"],
        "str" => &["str"],
        "Vec" => &["Vec", "slice", "Iterator"],
        _ if t.starts_with('[') => &["slice", "Iterator"],
        "HashMap" => &["HashMap"],
        "Option" => &["Option"],
        "Result" => &["Result"],
        "char" => &["char"],
        "f64" | "f32" => &["f64"],
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" => &["int"],
        "Stdin" => &["Stdin"],
        _ => return None,
    })
}

/// Look up a name with no qualifier (keyword, type, macro, prelude
/// variant, module).
pub fn global(name: &str) -> Option<&'static StdItem> {
    ITEMS.iter().find(|i| {
        i.name == name
            && (i.owner.is_empty() || (i.kind == Variant && matches!(i.owner, "Option" | "Result")))
    })
}

/// Look up `owner::name` (`String::from`, `Ordering::Less`, `io::stdin`).
pub fn path(owner: &str, name: &str) -> Option<&'static StdItem> {
    ITEMS
        .iter()
        .find(|i| i.owner == owner && i.name == name && i.kind != Method)
        .or_else(|| global(name).filter(|i| matches!(i.kind, Type | Module | Function)))
}

/// Look up a method by name, preferring the receiver's owners.
pub fn method(name: &str, owners: Option<&[&str]>) -> Option<&'static StdItem> {
    let methods = || ITEMS.iter().filter(|i| i.kind == Method && i.name == name);
    if let Some(os) = owners
        && let Some(i) = methods().find(|i| os.contains(&i.owner))
    {
        return Some(i);
    }
    methods().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sections_compare_in_book_order() {
        assert!(section("2") < section("3.1"));
        assert!(section("3.5") < section("3.12"));
        assert!(section("8.2") <= section("8.2"));
        let map = method("map", None).unwrap();
        assert!(!taught(map, section("8.3")));
        assert!(taught(map, section("13.2")));
    }

    #[test]
    fn lookups() {
        assert_eq!(global("Some").unwrap().owner, "Option");
        assert_eq!(global("println!").unwrap().kind, Macro);
        assert_eq!(path("String", "from").unwrap().kind, AssocFn);
        assert_eq!(path("Ordering", "Less").unwrap().kind, Variant);
        let owners = owners_for("&String");
        assert_eq!(method("len", owners).unwrap().owner, "String");
        assert_eq!(
            method("len", owners_for("Vec<u32>")).unwrap().owner,
            "slice"
        );
        assert_eq!(method("trim", owners_for("String")).unwrap().owner, "str");
    }

    #[test]
    fn every_entry_is_well_formed() {
        for i in ITEMS {
            assert!(section(i.book).0 >= 1, "{} has book {:?}", i.name, i.book);
            assert!(!i.doc.is_empty() && !i.sig.is_empty(), "{}", i.name);
            for c in i.doc.chars().chain(i.sig.chars()) {
                assert!((c as u32) <= 0xFF, "{}: {c:?} isn't in the fonts", i.name);
            }
            if matches!(i.kind, Method | AssocFn) {
                assert!(!i.owner.is_empty(), "{} needs an owner", i.name);
            }
        }
    }
}
