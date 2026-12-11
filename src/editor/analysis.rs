//! Code intelligence for the editor: hover cards, go to definition,
//! references and completion. Pure logic (no macroquad).
//!
//! It's not rustc and it doesn't type-check. It reads the tokens (from
//! [`highlight`](super::highlight)), finds definitions (functions, methods,
//! parameters, `let`/`for`/`match`/closure bindings, structs and fields,
//! enums and variants, traits, consts) and their scopes, then resolves each
//! name to a definition or to a [`stdlib`] entry. Types are only known when
//! the code spells them out or they're obvious from the initializer
//! (`String::from(..)`, `vec![..]`, a literal, a call with a known return
//! type). Puzzles are one small file, so it simply reruns on every edit.

use super::buffer::Pos;
use super::highlight::{Kind, highlight_all};
use super::stdlib::{self, StdItem, StdKind};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokKind {
    Ident,
    Keyword,
    /// `println!`: the text includes the `!`.
    Macro,
    Punct,
    /// Strings, chars, numbers, lifetimes.
    Literal,
}

#[derive(Debug, Clone)]
pub struct Tok {
    pub line: usize,
    /// Char columns `[start, end)`.
    pub start: usize,
    pub end: usize,
    pub kind: TokKind,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymKind {
    Function,
    Method,
    AssocFn,
    Param,
    SelfParam,
    ClosureParam,
    Local,
    LoopVar,
    Binding,
    Struct,
    Enum,
    Variant,
    Field,
    Trait,
    Const,
    TypeAlias,
    Module,
}

impl SymKind {
    pub fn label(self) -> &'static str {
        match self {
            SymKind::Function => "function",
            SymKind::Method => "method",
            SymKind::AssocFn => "associated function",
            SymKind::Param => "parameter",
            SymKind::SelfParam => "self",
            SymKind::ClosureParam => "closure parameter",
            SymKind::Local => "local variable",
            SymKind::LoopVar => "loop variable",
            SymKind::Binding => "pattern binding",
            SymKind::Struct => "struct",
            SymKind::Enum => "enum",
            SymKind::Variant => "variant",
            SymKind::Field => "field",
            SymKind::Trait => "trait",
            SymKind::Const => "constant",
            SymKind::TypeAlias => "type alias",
            SymKind::Module => "module",
        }
    }

    /// Names you use as values inside a scope (shadowable).
    fn is_value(self) -> bool {
        matches!(
            self,
            SymKind::Param
                | SymKind::SelfParam
                | SymKind::ClosureParam
                | SymKind::Local
                | SymKind::LoopVar
                | SymKind::Binding
        )
    }

    /// Items you name without a path or a receiver.
    fn is_item(self) -> bool {
        matches!(
            self,
            SymKind::Function
                | SymKind::Struct
                | SymKind::Enum
                | SymKind::Trait
                | SymKind::Const
                | SymKind::TypeAlias
                | SymKind::Module
        )
    }
}

#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymKind,
    /// The defining token.
    pub tok: usize,
    /// Code shown in the hover card (may span lines).
    pub sig: String,
    /// `///` doc comment, joined.
    pub doc: String,
    /// The type, when written or inferred.
    pub ty: Option<String>,
    /// Set when `ty` was inferred rather than written.
    pub inferred: bool,
    /// The type a method, field or variant belongs to.
    pub owner: Option<String>,
    /// Tokens `[from, to)` where the name is visible.
    pub scope: (usize, usize),
    /// A `let` initializer `[from, to)`, for inference.
    init: Option<(usize, usize)>,
}

/// What a name refers to.
#[derive(Debug, Clone, Copy)]
pub enum Target {
    Sym(usize),
    Std(&'static StdItem),
}

impl PartialEq for Target {
    fn eq(&self, o: &Self) -> bool {
        match (self, o) {
            (Target::Sym(a), Target::Sym(b)) => a == b,
            (Target::Std(a), Target::Std(b)) => std::ptr::eq(*a, *b),
            _ => false,
        }
    }
}

/// The hover card's content.
#[derive(Debug, Clone, PartialEq)]
pub struct HoverInfo {
    /// Eyebrow: "local variable", "method of Point", "std · method of str".
    pub label: String,
    /// Code, syntax-highlighted.
    pub code: String,
    /// "type: u32 (inferred)".
    pub ty: Option<String>,
    /// Rich text.
    pub doc: String,
    /// "line 4 · 3 uses", "Book §8.2".
    pub footer: String,
    /// The hovered token (line, start col, end col).
    pub span: (usize, usize, usize),
}

/// What a completion inserts and how it's shown.
#[derive(Debug, Clone, PartialEq)]
pub struct Completion {
    pub label: String,
    pub kind: CompKind,
    /// Short type or signature, shown dim on the right.
    pub detail: String,
    /// Rich text for the selected row.
    pub doc: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompKind {
    Sym(SymKind),
    Std(StdKind),
}

#[derive(Debug, Default)]
pub struct Analysis {
    pub toks: Vec<Tok>,
    pub syms: Vec<Symbol>,
    targets: Vec<Option<Target>>,
    /// Matching bracket for each opener (`n` if unclosed).
    close: Vec<usize>,
    /// Innermost `{` containing each token.
    parent: Vec<Option<usize>>,
    /// `{` of an `impl`/`trait` block → the type it's for.
    block_owner: HashMap<usize, String>,
    /// Comments and strings: (line, start, end). No completion inside.
    quiet: Vec<(usize, usize, usize)>,
    lines: Vec<String>,
}

const NONE: usize = usize::MAX;

impl Analysis {
    pub fn new(lines: &[String]) -> Self {
        let mut a = Analysis {
            lines: lines.to_vec(),
            ..Default::default()
        };
        a.lex();
        a.match_brackets();
        a.collect();
        a.resolve();
        a
    }

    // ----- lexing -----------------------------------------------------------------------

    fn lex(&mut self) {
        let spans = highlight_all(&self.lines);
        for (ln, (line, spans)) in self.lines.iter().zip(spans).enumerate() {
            let chars: Vec<char> = line.chars().collect();
            for sp in spans {
                let end = sp.end.min(chars.len());
                if end <= sp.start {
                    continue;
                }
                let text: String = chars[sp.start..end].iter().collect();
                let kind = match sp.kind {
                    Kind::Comment => {
                        self.quiet.push((ln, sp.start, end));
                        continue;
                    }
                    Kind::Attribute => continue,
                    Kind::String | Kind::Char => {
                        self.quiet.push((ln, sp.start + 1, end.saturating_sub(1)));
                        TokKind::Literal
                    }
                    Kind::Number | Kind::Lifetime => TokKind::Literal,
                    Kind::Macro => TokKind::Macro,
                    Kind::Keyword => TokKind::Keyword,
                    Kind::Punct => TokKind::Punct,
                    Kind::Type | Kind::Function | Kind::Text => {
                        if !text.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                            continue; // whitespace
                        }
                        TokKind::Ident
                    }
                };
                self.toks.push(Tok {
                    line: ln,
                    start: sp.start,
                    end,
                    kind,
                    text,
                });
            }
        }
        self.targets = vec![None; self.toks.len()];
    }

    fn match_brackets(&mut self) {
        let n = self.toks.len();
        self.close = vec![NONE; n];
        self.parent = vec![None; n];
        let mut stack: Vec<usize> = Vec::new();
        for i in 0..n {
            self.parent[i] = stack
                .iter()
                .rev()
                .find(|&&o| self.toks[o].text == "{")
                .copied();
            if self.toks[i].kind != TokKind::Punct {
                continue;
            }
            match self.toks[i].text.as_str() {
                "(" | "[" | "{" => stack.push(i),
                ")" | "]" | "}" => {
                    if let Some(o) = stack.pop() {
                        self.close[o] = i;
                    }
                }
                _ => {}
            }
        }
        for o in stack {
            self.close[o] = n;
        }
    }

    // ----- token helpers --------------------------------------------------------------------

    fn p(&self, i: usize, s: &str) -> bool {
        self.toks
            .get(i)
            .is_some_and(|t| t.kind == TokKind::Punct && t.text == s)
    }

    fn kw(&self, i: usize, s: &str) -> bool {
        self.toks
            .get(i)
            .is_some_and(|t| t.kind == TokKind::Keyword && t.text == s)
    }

    fn ident(&self, i: usize) -> bool {
        self.toks.get(i).is_some_and(|t| t.kind == TokKind::Ident)
    }

    /// Tokens `i` and `i+1` touch (no space between): `::`, `=>`, `->`.
    fn adjacent(&self, i: usize) -> bool {
        match (self.toks.get(i), self.toks.get(i + 1)) {
            (Some(a), Some(b)) => a.line == b.line && a.end == b.start,
            _ => false,
        }
    }

    /// `::` starting at `i`.
    fn path_sep(&self, i: usize) -> bool {
        self.p(i, ":") && self.p(i + 1, ":") && self.adjacent(i)
    }

    /// A lone `:` (not part of `::`).
    fn colon(&self, i: usize) -> bool {
        self.p(i, ":")
            && !(self.p(i + 1, ":") && self.adjacent(i))
            && !(i > 0 && self.p(i - 1, ":") && self.adjacent(i - 1))
    }

    /// A lone `=` (not `==`, `=>`, `<=`, `+=`...).
    fn assign(&self, i: usize) -> bool {
        if !self.p(i, "=") {
            return false;
        }
        let glued_next = self.adjacent(i)
            && self
                .toks
                .get(i + 1)
                .is_some_and(|t| t.kind == TokKind::Punct && matches!(t.text.as_str(), "=" | ">"));
        let glued_prev = i > 0
            && self.adjacent(i - 1)
            && self.toks[i - 1].kind == TokKind::Punct
            && matches!(
                self.toks[i - 1].text.as_str(),
                "=" | "!" | "<" | ">" | "+" | "-" | "*" | "/" | "%" | "&" | "|" | "^"
            );
        !glued_next && !glued_prev
    }

    /// `=>` starting at `i`.
    fn fat_arrow(&self, i: usize) -> bool {
        self.p(i, "=") && self.p(i + 1, ">") && self.adjacent(i)
    }

    /// The first index in `[from, to)` at bracket depth 0 where `pred`
    /// holds. Bracket groups are skipped whole.
    fn find(&self, from: usize, to: usize, pred: impl Fn(usize) -> bool) -> Option<usize> {
        let mut i = from;
        while i < to.min(self.toks.len()) {
            if pred(i) {
                return Some(i);
            }
            if self.p(i, "(") || self.p(i, "[") || self.p(i, "{") {
                i = self.close[i].saturating_add(1);
            } else {
                i += 1;
            }
        }
        None
    }

    /// Split `[from, to)` on commas at depth 0 (angle brackets count as
    /// depth too: `HashMap<K, V>`).
    fn split_commas(&self, from: usize, to: usize) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut start = from;
        let mut angle = 0i32;
        let mut i = from;
        while i < to {
            if self.p(i, "(") || self.p(i, "[") || self.p(i, "{") {
                i = self.close[i].saturating_add(1).min(to);
                continue;
            }
            if self.p(i, "<") {
                angle += 1;
            } else if self.p(i, ">") && !(i > 0 && self.p(i - 1, "-") && self.adjacent(i - 1)) {
                angle -= 1;
            } else if self.p(i, ",") && angle <= 0 {
                if i > start {
                    out.push((start, i));
                }
                start = i + 1;
            }
            i += 1;
        }
        if to > start {
            out.push((start, to));
        }
        out
    }

    /// Skip a `<...>` generic list at `i`, if there is one.
    fn skip_generics(&self, i: usize) -> usize {
        if !self.p(i, "<") {
            return i;
        }
        let mut depth = 0;
        let mut j = i;
        while j < self.toks.len() {
            if self.p(j, "<") {
                depth += 1;
            } else if self.p(j, ">") && !(self.p(j - 1, "-") && self.adjacent(j - 1)) {
                depth -= 1;
                if depth == 0 {
                    return j + 1;
                }
            } else if self.p(j, "{") || self.p(j, ";") {
                return j;
            }
            j += 1;
        }
        j
    }

    /// Source text from token `a` to the end of token `b - 1`, whitespace
    /// collapsed to single spaces.
    fn src(&self, a: usize, b: usize) -> String {
        if a >= b || b > self.toks.len() {
            return String::new();
        }
        let (s, e) = (&self.toks[a], &self.toks[b - 1]);
        let mut out = String::new();
        for (ln, line) in self.lines.iter().enumerate().take(e.line + 1).skip(s.line) {
            let chars: Vec<char> = line.chars().collect();
            let from = if ln == s.line { s.start } else { 0 };
            let to = if ln == e.line { e.end } else { chars.len() };
            if from < to.min(chars.len()) {
                out.extend(&chars[from..to.min(chars.len())]);
            }
            out.push(' ');
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    /// Whole lines `first..=last`, dedented; long blocks are cut.
    fn block(&self, first: usize, last: usize) -> String {
        let lines = &self.lines[first..=last.min(self.lines.len() - 1)];
        let indent = lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len())
            .min()
            .unwrap_or(0);
        let mut out: Vec<String> = lines
            .iter()
            .map(|l| l.get(indent..).unwrap_or("").trim_end().to_string())
            .collect();
        if out.len() > 8 {
            out.truncate(7);
            out.push("    ...".into());
        }
        out.join("\n")
    }

    /// `///` lines right above `line` (attributes may sit between).
    fn doc_above(&self, line: usize) -> String {
        let mut docs = Vec::new();
        let mut l = line;
        while l > 0 {
            l -= 1;
            let t = self.lines[l].trim_start();
            if let Some(d) = t.strip_prefix("///") {
                docs.push(d.trim().to_string());
            } else if !t.starts_with("#[") {
                break;
            }
        }
        docs.reverse();
        let mut out = String::new();
        for d in docs {
            if d.is_empty() {
                out.push_str("\n\n");
            } else {
                if !out.is_empty() && !out.ends_with('\n') {
                    out.push(' ');
                }
                out.push_str(&d);
            }
        }
        out.trim().to_string()
    }

    /// The block a token sits in, as a scope `[open, close]`.
    fn block_scope(&self, i: usize) -> (usize, usize) {
        match self.parent[i] {
            Some(o) => (o, self.close[o].min(self.toks.len())),
            None => (0, self.toks.len()),
        }
    }

    /// The type of the `impl` around token `i`, if any.
    fn owner_of(&self, i: usize) -> Option<String> {
        let mut p = self.parent.get(i).copied().flatten();
        while let Some(o) = p {
            if let Some(t) = self.block_owner.get(&o) {
                return Some(t.clone());
            }
            p = self.parent[o];
        }
        None
    }

    /// Back up over `pub`, `const`, `async`, `unsafe` before an item keyword.
    fn item_start(&self, mut i: usize) -> usize {
        while i > 0
            && self.toks[i - 1].kind == TokKind::Keyword
            && matches!(
                self.toks[i - 1].text.as_str(),
                "pub" | "const" | "async" | "unsafe"
            )
        {
            i -= 1;
        }
        i
    }

    /// Names bound by a pattern in `[from, to)`: lower-case identifiers
    /// that aren't paths, calls, variants or struct-pattern field names.
    fn bindings(&self, from: usize, to: usize) -> Vec<usize> {
        (from..to.min(self.toks.len()))
            .filter(|&i| {
                let t = &self.toks[i];
                t.kind == TokKind::Ident
                    && t.text != "_"
                    && t.text.starts_with(|c: char| c.is_lowercase() || c == '_')
                    && !self.p(i + 1, "(")
                    && !self.p(i + 1, "{")
                    && !self.p(i + 1, "!")
                    && !self.path_sep(i + 1)
                    // `Point { x: a }` names a field (a colon at `to`
                    // is the pattern's own type annotation).
                    && !(i + 1 < to && self.colon(i + 1))
                    && !(i >= 2 && self.path_sep(i - 2))
                    && !(i >= 1 && self.p(i - 1, "."))
            })
            .collect()
    }

    fn push(&mut self, sym: Symbol) -> usize {
        let idx = self.syms.len();
        if sym.tok < self.targets.len() {
            self.targets[sym.tok] = Some(Target::Sym(idx));
        }
        self.syms.push(sym);
        idx
    }

    fn sym(&self, name: &str, kind: SymKind, tok: usize, scope: (usize, usize)) -> Symbol {
        Symbol {
            name: name.to_string(),
            kind,
            tok,
            sig: String::new(),
            doc: String::new(),
            ty: None,
            inferred: false,
            owner: None,
            scope,
            init: None,
        }
    }

    // ----- definitions ----------------------------------------------------------------------

    fn collect(&mut self) {
        // impl/trait blocks first, so methods know their owner wherever
        // they sit in the file.
        for i in 0..self.toks.len() {
            if self.kw(i, "impl") {
                let j = self.skip_generics(i + 1);
                let Some(brace) =
                    self.find(j, self.toks.len(), |k| self.p(k, "{") || self.p(k, ";"))
                else {
                    continue;
                };
                if !self.p(brace, "{") {
                    continue;
                }
                let head = self
                    .find(j, brace, |k| self.kw(k, "for"))
                    .map_or(j, |f| f + 1);
                if let Some(t) = (head..brace).find(|&k| self.ident(k)) {
                    self.block_owner.insert(brace, self.toks[t].text.clone());
                }
            } else if self.kw(i, "trait") && self.ident(i + 1) {
                let name = self.toks[i + 1].text.clone();
                if let Some(brace) = self.find(i + 2, self.toks.len(), |k| self.p(k, "{")) {
                    self.block_owner.insert(brace, name);
                }
            }
        }
        for i in 0..self.toks.len() {
            let t = &self.toks[i];
            match (t.kind, t.text.as_str()) {
                (TokKind::Keyword, "fn") => self.def_fn(i),
                (TokKind::Keyword, "let") => self.def_let(i),
                (TokKind::Keyword, "for") => self.def_for(i),
                (TokKind::Keyword, "match") => self.def_match(i),
                (TokKind::Keyword, "struct") => self.def_struct(i),
                (TokKind::Keyword, "enum") => self.def_enum(i),
                (TokKind::Keyword, "trait") => self.def_simple(i, SymKind::Trait),
                (TokKind::Keyword, "mod") => self.def_simple(i, SymKind::Module),
                (TokKind::Keyword, "type") => self.def_simple(i, SymKind::TypeAlias),
                (TokKind::Keyword, "const" | "static") => self.def_const(i),
                (TokKind::Punct, "|") => self.def_closure(i),
                _ => {}
            }
        }
    }

    fn def_fn(&mut self, i: usize) {
        if !self.ident(i + 1) {
            return;
        }
        let name = self.toks[i + 1].text.clone();
        let open = self.skip_generics(i + 2);
        if !self.p(open, "(") {
            return;
        }
        let close = self.close[open].min(self.toks.len());
        let n = self.toks.len();
        let end = self
            .find(close + 1, n, |k| self.p(k, "{") || self.p(k, ";"))
            .unwrap_or(n);
        let body = self.p(end, "{").then_some(end);
        let start = self.item_start(i);
        let owner = self.parent[i].and_then(|o| self.block_owner.get(&o).cloned());
        let params = self.split_commas(open + 1, close);
        let has_self = params
            .first()
            .is_some_and(|&(a, b)| (a..b).any(|k| self.kw(k, "self")));
        let kind = match (&owner, has_self) {
            (Some(_), true) => SymKind::Method,
            (Some(_), false) => SymKind::AssocFn,
            _ => SymKind::Function,
        };
        let mut s = self.sym(&name, kind, i + 1, self.block_scope(i));
        s.sig = self.src(start, end);
        s.doc = self.doc_above(self.toks[start].line);
        s.ty = s.sig.split_once("->").map(|(_, r)| {
            let r = r.split(" where ").next().unwrap_or(r).trim();
            match &owner {
                Some(o) => r.replace("Self", o),
                None => r.to_string(),
            }
        });
        s.owner = owner.clone();
        self.push(s);

        let scope = match body {
            Some(b) => (b, self.close[b].min(n)),
            None => (open, close),
        };
        for (a, b) in params {
            if let Some(k) = (a..b).find(|&k| self.kw(k, "self")) {
                let r = self.src(a, k);
                let o = owner.as_deref().unwrap_or("Self");
                let ty = if r.ends_with("mut") {
                    format!("{r} {o}")
                } else {
                    format!("{r}{o}")
                };
                let mut s = self.sym("self", SymKind::SelfParam, k, scope);
                s.sig = format!("self: {ty}");
                s.ty = Some(ty);
                s.owner = owner.clone();
                self.push(s);
                continue;
            }
            let Some(c) = (a..b).find(|&k| self.colon(k)) else {
                continue;
            };
            let ty = self.src(c + 1, b);
            for k in self.bindings(a, c) {
                let mut s = self.sym(&self.toks[k].text.clone(), SymKind::Param, k, scope);
                s.sig = format!("{}: {ty}", self.toks[k].text);
                s.doc = format!("A parameter of `{name}`.");
                s.ty = Some(ty.clone());
                self.push(s);
            }
        }
    }

    fn def_let(&mut self, i: usize) {
        let n = self.toks.len();
        let cond = i > 0 && (self.kw(i - 1, "if") || self.kw(i - 1, "while"));
        let (_, block_end) = self.block_scope(i);
        if cond {
            // if let / while let PATTERN = expr { scope }
            let Some(eq) = self.find(i + 1, block_end, |k| self.assign(k)) else {
                return;
            };
            let Some(body) = self.find(eq + 1, block_end, |k| self.p(k, "{")) else {
                return;
            };
            let scope = (body, self.close[body].min(n));
            let sig = self.src(i - 1, body);
            for k in self.bindings(i + 1, eq) {
                let mut s = self.sym(&self.toks[k].text.clone(), SymKind::Binding, k, scope);
                s.sig = sig.clone();
                self.push(s);
            }
            return;
        }
        let end = self
            .find(i + 1, block_end, |k| self.p(k, ";"))
            .unwrap_or(block_end);
        let pat_end = self
            .find(i + 1, end, |k| self.colon(k) || self.assign(k))
            .unwrap_or(end);
        let mut ty = None;
        let mut init = None;
        let eq = self.find(pat_end, end, |k| self.assign(k));
        if self.colon(pat_end) {
            let t = self.src(pat_end + 1, eq.unwrap_or(end));
            ty = (!t.is_empty()).then_some(t);
        }
        if let Some(eq) = eq {
            let stop = self
                .find(eq + 1, end, |k| self.kw(k, "else"))
                .unwrap_or(end);
            init = Some((eq + 1, stop));
        }
        let mut sig = self.src(i, end);
        if self.p(end, ";") {
            sig.push(';');
        }
        if sig.chars().count() > 90 {
            sig = sig.chars().take(86).collect::<String>() + " ...";
        }
        let binds = self.bindings(i + 1, pat_end);
        let single = binds.len() == 1;
        for k in binds {
            let mut s = self.sym(
                &self.toks[k].text.clone(),
                SymKind::Local,
                k,
                (end, block_end),
            );
            s.sig = sig.clone();
            s.ty = ty.clone();
            if single && ty.is_none() {
                s.init = init;
            }
            self.push(s);
        }
    }

    fn def_for(&mut self, i: usize) {
        let n = self.toks.len();
        let (_, block_end) = self.block_scope(i);
        let Some(inn) = self.find(i + 1, block_end, |k| self.kw(k, "in")) else {
            return;
        };
        let Some(body) = self.find(inn + 1, block_end, |k| self.p(k, "{")) else {
            return;
        };
        let scope = (body, self.close[body].min(n));
        let sig = self.src(i, body);
        // A range of integer literals gives integers.
        let range_int = (inn + 1..body).any(|k| self.p(k, "."))
            && (inn + 1..body).all(|k| {
                let t = &self.toks[k];
                t.kind == TokKind::Punct
                    || t.kind == TokKind::Ident
                    || (t.kind == TokKind::Literal
                        && t.text.starts_with(|c: char| c.is_ascii_digit()))
            });
        for k in self.bindings(i + 1, inn) {
            let mut s = self.sym(&self.toks[k].text.clone(), SymKind::LoopVar, k, scope);
            s.sig = sig.clone();
            if range_int {
                s.init = Some((inn + 1, body));
            }
            self.push(s);
        }
    }

    fn def_match(&mut self, i: usize) {
        let n = self.toks.len();
        let (_, block_end) = self.block_scope(i);
        let Some(brace) = self.find(i + 1, block_end, |k| self.p(k, "{")) else {
            return;
        };
        let end = self.close[brace].min(n);
        let mut k = brace + 1;
        while k < end {
            let Some(arrow) = self.find(k, end, |j| self.fat_arrow(j)) else {
                break;
            };
            let pat_end = self.find(k, arrow, |j| self.kw(j, "if")).unwrap_or(arrow);
            let b = arrow + 2;
            let arm_end = if self.p(b, "{") {
                self.close[b].min(end) + 1
            } else {
                self.find(b, end, |j| self.p(j, ",")).unwrap_or(end)
            };
            let sig = self.src(k, pat_end);
            for t in self.bindings(k, pat_end) {
                let mut s = self.sym(
                    &self.toks[t].text.clone(),
                    SymKind::Binding,
                    t,
                    (k, arm_end),
                );
                s.sig = format!("{sig} =>");
                self.push(s);
            }
            k = arm_end;
            if self.p(k, ",") {
                k += 1;
            }
        }
    }

    fn def_closure(&mut self, i: usize) {
        let starts = i == 0
            || self.toks[i - 1].kind == TokKind::Punct
                && matches!(self.toks[i - 1].text.as_str(), "(" | "," | "=" | "{" | ";")
            || self.kw(i - 1, "move")
            || self.kw(i - 1, "return");
        // `||` (no params) or the closing bar of a previous closure.
        if !starts || (self.p(i + 1, "|") && self.adjacent(i)) {
            return;
        }
        let n = self.toks.len();
        let Some(bar) = (i + 1..n.min(i + 40)).find(|&k| self.p(k, "|")) else {
            return;
        };
        let body = bar + 1;
        let end = if self.p(body, "{") {
            self.close[body].min(n)
        } else {
            let mut k = body;
            while k < n {
                let t = &self.toks[k];
                if t.kind == TokKind::Punct
                    && matches!(t.text.as_str(), "," | ";" | ")" | "]" | "}")
                {
                    break;
                }
                if self.p(k, "(") || self.p(k, "[") || self.p(k, "{") {
                    k = self.close[k].saturating_add(1);
                } else {
                    k += 1;
                }
            }
            k.min(n)
        };
        for (a, b) in self.split_commas(i + 1, bar) {
            let c = (a..b).find(|&k| self.colon(k)).unwrap_or(b);
            let ty = (c < b).then(|| self.src(c + 1, b));
            for k in self.bindings(a, c) {
                let mut s = self.sym(
                    &self.toks[k].text.clone(),
                    SymKind::ClosureParam,
                    k,
                    (bar, end),
                );
                s.sig = self.src(i, bar + 1);
                s.ty = ty.clone();
                self.push(s);
            }
        }
    }

    fn def_struct(&mut self, i: usize) {
        if !self.ident(i + 1) {
            return;
        }
        let name = self.toks[i + 1].text.clone();
        let start = self.item_start(i);
        let j = self.skip_generics(i + 2);
        let n = self.toks.len();
        let (first, last) = (
            self.toks[start].line,
            self.toks[self.close.get(j).copied().unwrap_or(j).min(n - 1)].line,
        );
        let mut s = self.sym(&name, SymKind::Struct, i + 1, self.block_scope(i));
        s.doc = self.doc_above(first);
        s.sig = if self.p(j, "{") || self.p(j, "(") {
            self.block(first, last)
        } else {
            self.src(start, j + 1)
        };
        self.push(s);
        if self.p(j, "{") {
            for (a, b) in self.split_commas(j + 1, self.close[j].min(n)) {
                let Some(c) = (a..b).find(|&k| self.colon(k)) else {
                    continue;
                };
                let Some(f) = (a..c).rev().find(|&k| self.ident(k)) else {
                    continue;
                };
                let ty = self.src(c + 1, b);
                let mut s = self.sym(&self.toks[f].text.clone(), SymKind::Field, f, (0, n));
                s.sig = format!("{}: {ty}", self.toks[f].text);
                s.doc = self.doc_above(self.toks[f].line);
                s.ty = Some(ty);
                s.owner = Some(name.clone());
                self.push(s);
            }
        }
    }

    fn def_enum(&mut self, i: usize) {
        if !self.ident(i + 1) {
            return;
        }
        let name = self.toks[i + 1].text.clone();
        let start = self.item_start(i);
        let j = self.skip_generics(i + 2);
        if !self.p(j, "{") {
            return;
        }
        let n = self.toks.len();
        let close = self.close[j].min(n);
        let mut s = self.sym(&name, SymKind::Enum, i + 1, self.block_scope(i));
        s.doc = self.doc_above(self.toks[start].line);
        s.sig = self.block(self.toks[start].line, self.toks[close.min(n - 1)].line);
        self.push(s);
        for (a, b) in self.split_commas(j + 1, close) {
            let Some(v) = (a..b).find(|&k| self.ident(k)) else {
                continue;
            };
            let mut s = self.sym(&self.toks[v].text.clone(), SymKind::Variant, v, (0, n));
            s.sig = format!("{name}::{}", self.src(v, b));
            s.doc = self.doc_above(self.toks[v].line);
            s.ty = Some(name.clone());
            s.owner = Some(name.clone());
            self.push(s);
        }
    }

    fn def_simple(&mut self, i: usize, kind: SymKind) {
        if !self.ident(i + 1) {
            return;
        }
        let start = self.item_start(i);
        let n = self.toks.len();
        let end = self
            .find(i + 2, n, |k| self.p(k, "{") || self.p(k, ";"))
            .unwrap_or(n);
        let mut s = self.sym(
            &self.toks[i + 1].text.clone(),
            kind,
            i + 1,
            self.block_scope(i),
        );
        s.sig = self.src(start, end);
        s.doc = self.doc_above(self.toks[start].line);
        self.push(s);
    }

    fn def_const(&mut self, i: usize) {
        let k = if self.kw(i + 1, "mut") { i + 2 } else { i + 1 };
        if !self.ident(k) || !self.colon(k + 1) {
            return; // `const fn`, `*const T`...
        }
        let n = self.toks.len();
        let end = self.find(k, n, |j| self.p(j, ";")).unwrap_or(n);
        let eq = self.find(k, end, |j| self.assign(j)).unwrap_or(end);
        let start = self.item_start(i);
        let mut s = self.sym(
            &self.toks[k].text.clone(),
            SymKind::Const,
            k,
            self.block_scope(i),
        );
        s.sig = self.src(start, end) + ";";
        s.doc = self.doc_above(self.toks[start].line);
        s.ty = Some(self.src(k + 2, eq));
        self.push(s);
    }

    // ----- resolution -------------------------------------------------------------------

    fn resolve(&mut self) {
        // Locals whose type comes from their initializer, by where it ends:
        // inferred just before the first token after it is resolved.
        let mut pending: Vec<usize> = (0..self.syms.len())
            .filter(|&s| self.syms[s].init.is_some())
            .collect();
        pending.sort_by_key(|&s| std::cmp::Reverse(self.syms[s].init.unwrap().1));
        for t in 0..self.toks.len() {
            while let Some(&s) = pending.last() {
                if self.syms[s].init.unwrap().1 > t {
                    break;
                }
                pending.pop();
                let (a, b) = self.syms[s].init.unwrap();
                let owner = self.owner_of(a);
                if let Some(mut ty) = self.infer(a, b) {
                    if let Some(o) = owner {
                        ty = ty.replace("Self", &o);
                    }
                    self.syms[s].ty = Some(ty);
                    self.syms[s].inferred = true;
                }
            }
            if self.targets[t].is_none() {
                self.targets[t] = self.resolve_tok(t);
            }
        }
    }

    fn resolve_tok(&self, t: usize) -> Option<Target> {
        let tok = &self.toks[t];
        let name = tok.text.as_str();
        match tok.kind {
            TokKind::Macro => return stdlib::global(name).map(Target::Std),
            TokKind::Keyword if name == "self" => {
                return self.lexical(t, "self").map(Target::Sym);
            }
            TokKind::Keyword if name == "Self" => {
                let o = self.owner_of(t)?;
                return self
                    .find_sym(|s| s.name == o && matches!(s.kind, SymKind::Struct | SymKind::Enum))
                    .map(Target::Sym);
            }
            TokKind::Keyword => return stdlib::global(name).map(Target::Std),
            TokKind::Ident => {}
            _ => return None,
        }
        // Member: `recv.name`.
        if t >= 2 && self.p(t - 1, ".") && !self.p(t - 2, ".") {
            let ty = self.type_of(t - 2);
            let base = ty.as_deref().map(base_type);
            let call = self.p(t + 1, "(") || self.path_sep(t + 1);
            let kinds: &[SymKind] = if call {
                &[SymKind::Method, SymKind::AssocFn]
            } else {
                &[SymKind::Field]
            };
            let local = |owner_must_match: bool| {
                self.find_sym(|s| {
                    s.name == name
                        && kinds.contains(&s.kind)
                        && (!owner_must_match || s.owner.as_deref() == base.as_deref())
                })
            };
            if let Some(s) = local(true) {
                return Some(Target::Sym(s));
            }
            let owners = ty.as_deref().and_then(stdlib::owners_for);
            if call && let Some(i) = stdlib::method(name, owners) {
                // A known std type: trust the std entry over a same-named
                // local method.
                if owners.is_some() || local(false).is_none() {
                    return Some(Target::Std(i));
                }
            }
            return local(false).map(Target::Sym);
        }
        // Path: `Qual::name`.
        if t >= 3 && self.path_sep(t - 2) {
            let q = &self.toks[t - 3];
            let qual = if q.text == "Self" {
                self.owner_of(t).unwrap_or_default()
            } else {
                q.text.clone()
            };
            if let Some(s) =
                self.find_sym(|s| s.name == name && s.owner.as_deref() == Some(qual.as_str()))
            {
                return Some(Target::Sym(s));
            }
            return stdlib::path(&qual, name).map(Target::Std);
        }
        // Field name in a struct literal or pattern: `Point { x: 1 }`.
        if self.colon(t + 1)
            && let Some(b) = self.parent[t]
            && (self.p(t - 1, "{") || self.p(t - 1, ","))
            && b > 0
            && self.ident(b - 1)
        {
            let st = self.toks[b - 1].text.clone();
            if let Some(s) = self.find_sym(|s| {
                s.name == name
                    && s.kind == SymKind::Field
                    && s.owner.as_deref() == Some(st.as_str())
            }) {
                return Some(Target::Sym(s));
            }
        }
        if let Some(s) = self.lexical(t, name) {
            return Some(Target::Sym(s));
        }
        let items: Vec<usize> = (0..self.syms.len())
            .filter(|&s| self.syms[s].name == name && self.syms[s].kind.is_item())
            .collect();
        if let Some(&s) = items
            .iter()
            .find(|&&s| in_scope(self.syms[s].scope, t))
            .or(items.first())
        {
            return Some(Target::Sym(s));
        }
        stdlib::global(name).map(Target::Std)
    }

    /// The innermost value binding named `name` visible at token `t`.
    fn lexical(&self, t: usize, name: &str) -> Option<usize> {
        (0..self.syms.len())
            .filter(|&s| {
                let s = &self.syms[s];
                s.name == name && s.kind.is_value() && in_scope(s.scope, t) && s.tok <= t
            })
            .max_by_key(|&s| self.syms[s].tok)
    }

    fn find_sym(&self, pred: impl Fn(&Symbol) -> bool) -> Option<usize> {
        self.syms.iter().position(pred)
    }

    /// The type of the expression ending at token `r` (a receiver), as
    /// far as we can tell.
    fn type_of(&self, r: usize) -> Option<String> {
        let tok = &self.toks[r];
        match tok.kind {
            TokKind::Literal if tok.text.starts_with('"') => Some("&str".into()),
            TokKind::Literal if tok.text.starts_with('\'') => Some("char".into()),
            TokKind::Ident | TokKind::Keyword => match self.targets[r]? {
                Target::Sym(s) => {
                    let s = &self.syms[s];
                    match s.kind {
                        SymKind::Struct | SymKind::Enum => Some(s.name.clone()),
                        _ => s.ty.clone(),
                    }
                }
                Target::Std(i) if i.kind == StdKind::Type => Some(i.name.to_string()),
                Target::Std(_) => None,
            },
            // `x.foo()` / `foo()`: the return type of whatever was called.
            TokKind::Punct if tok.text == ")" => {
                let open = (0..r).rev().find(|&o| self.close[o] == r)?;
                if open == 0 {
                    return None;
                }
                let f = open - 1;
                match self.targets[f]? {
                    Target::Sym(s) => {
                        let s = &self.syms[s];
                        match s.kind {
                            SymKind::Variant => s.owner.clone(),
                            _ => s.ty.clone(),
                        }
                    }
                    Target::Std(i) => {
                        let ret = i.sig.split_once("->").map(|(_, r)| r.trim().to_string());
                        if ret.as_deref() == Some("Self") || ret.as_deref() == Some("T") {
                            // pow/abs/min on an int, unwrap on Option<T>...
                            if f >= 2 && self.p(f - 1, ".") {
                                let recv = self.type_of(f - 2)?;
                                return Some(match i.owner {
                                    "Option" | "Result" => inner_type(&recv)?,
                                    _ => recv,
                                });
                            }
                            return None;
                        }
                        ret
                    }
                }
            }
            _ => None,
        }
    }

    /// The type of a `let` initializer `[a, b)`, if it's obvious.
    fn infer(&self, a: usize, b: usize) -> Option<String> {
        if a >= b {
            return None;
        }
        let first = &self.toks[a];
        if b - a == 1 {
            return match first.kind {
                TokKind::Literal => literal_type(&first.text),
                TokKind::Keyword if first.text == "true" || first.text == "false" => {
                    Some("bool".into())
                }
                TokKind::Ident => self.type_of(a),
                _ => None,
            };
        }
        // Range loop variables: `for i in 0..n`.
        if (a..b).any(|k| self.p(k, ".") && self.p(k + 1, ".")) {
            let lit = (a..b).find(|&k| self.toks[k].kind == TokKind::Literal);
            return lit
                .and_then(|k| literal_type(&self.toks[k].text))
                .or(Some("i32".into()));
        }
        if first.kind == TokKind::Macro {
            return match first.text.as_str() {
                "vec!" => {
                    let elem = self
                        .toks
                        .get(a + 2)
                        .filter(|t| t.kind == TokKind::Literal)
                        .and_then(|t| literal_type(&t.text))
                        .unwrap_or_else(|| "_".into());
                    Some(format!("Vec<{elem}>"))
                }
                "format!" => Some("String".into()),
                _ => None,
            };
        }
        // `&x` / `&mut x`.
        if self.p(a, "&") {
            let k = if self.kw(a + 1, "mut") { a + 2 } else { a + 1 };
            if k + 1 == b {
                let inner = self.type_of(k)?;
                let m = if k == a + 2 { "&mut " } else { "&" };
                return Some(format!("{m}{inner}"));
            }
            return None;
        }
        // `Point { .. }`
        if first.kind == TokKind::Ident && self.p(a + 1, "{") && self.close[a + 1] + 1 == b {
            return Some(first.text.clone());
        }
        // `Type::new()` and friends.
        if first.kind == TokKind::Ident && self.path_sep(a + 1) && self.ident(a + 3) {
            let call_end = if self.p(a + 4, "(") {
                self.close[a + 4] + 1
            } else {
                a + 4
            };
            if call_end == b {
                return match (first.text.as_str(), self.toks[a + 3].text.as_str()) {
                    ("String", "from" | "new" | "with_capacity") => Some("String".into()),
                    ("Vec", "new" | "with_capacity") => Some("Vec<_>".into()),
                    ("HashMap", "new") => Some("HashMap<_, _>".into()),
                    _ => self.type_of(b - 1).or_else(|| match self.targets[a + 3] {
                        Some(Target::Sym(s)) if self.syms[s].kind == SymKind::Variant => {
                            self.syms[s].owner.clone()
                        }
                        _ => None,
                    }),
                };
            }
        }
        // Ends in a call: `s.trim()`, `area(&r)`.
        if self.p(b - 1, ")") {
            return self.type_of(b - 1);
        }
        // `a.b` field access at the end.
        if b >= a + 3 && self.p(b - 2, ".") && self.ident(b - 1) {
            return self.type_of(b - 1);
        }
        None
    }

    // ----- queries ----------------------------------------------------------------------

    /// The token at a position. `touch` also accepts the column just after
    /// a token (a cursor at the end of a word).
    pub fn token_at(&self, pos: Pos, touch: bool) -> Option<usize> {
        let hit = |t: &Tok| {
            t.line == pos.line
                && t.start <= pos.col
                && (pos.col < t.end || (touch && pos.col == t.end))
        };
        let named = |t: &Tok| matches!(t.kind, TokKind::Ident | TokKind::Keyword | TokKind::Macro);
        // Prefer a name over the punctuation right after it.
        self.toks
            .iter()
            .position(|t| hit(t) && named(t))
            .or_else(|| self.toks.iter().position(|t| hit(t) && pos.col < t.end))
    }

    pub fn target_at(&self, pos: Pos, touch: bool) -> Option<Target> {
        self.targets[self.token_at(pos, touch)?]
    }

    /// Where the name at `pos` is defined (not for std items).
    pub fn definition(&self, pos: Pos, touch: bool) -> Option<Pos> {
        match self.target_at(pos, touch)? {
            Target::Sym(s) => {
                let t = &self.toks[self.syms[s].tok];
                Some(Pos::new(t.line, t.start))
            }
            Target::Std(_) => None,
        }
    }

    /// Every token naming the same thing as the one at `pos`, definition
    /// included, in order: (line, start, end, is_definition).
    pub fn references(&self, pos: Pos, touch: bool) -> Vec<(usize, usize, usize, bool)> {
        let Some(target) = self.target_at(pos, touch) else {
            return Vec::new();
        };
        let def = match target {
            Target::Sym(s) => Some(self.syms[s].tok),
            Target::Std(_) => None,
        };
        (0..self.toks.len())
            .filter(|&t| self.targets[t] == Some(target))
            .map(|t| {
                let k = &self.toks[t];
                (k.line, k.start, k.end, Some(t) == def)
            })
            .collect()
    }

    /// The hover card for the name at `pos`. `book` is the puzzle's
    /// section: std items taught later say so.
    pub fn hover(&self, pos: Pos, touch: bool, book: (u32, u32)) -> Option<HoverInfo> {
        let t = self.token_at(pos, touch)?;
        let tok = &self.toks[t];
        let span = (tok.line, tok.start, tok.end);
        match self.targets[t]? {
            Target::Sym(si) => {
                let s = &self.syms[si];
                let uses = self
                    .targets
                    .iter()
                    .filter(|x| **x == Some(Target::Sym(si)))
                    .count()
                    .saturating_sub(1);
                let mut label = s.kind.label().to_string();
                if let (Some(o), SymKind::Method | SymKind::AssocFn | SymKind::Field) =
                    (&s.owner, s.kind)
                {
                    label = format!("{label} of {o}");
                }
                let ty = if s.inferred || (s.ty.is_some() && !s.sig.contains(':')) {
                    s.ty.as_ref().map(|t| {
                        format!(
                            "{}: {t}{}",
                            s.name,
                            if s.inferred { "  (inferred)" } else { "" }
                        )
                    })
                } else {
                    None
                };
                let line = self.toks[s.tok].line + 1;
                let footer = match uses {
                    0 => format!("line {line} · not used yet"),
                    1 => format!("line {line} · 1 use"),
                    n => format!("line {line} · {n} uses"),
                };
                Some(HoverInfo {
                    label,
                    code: s.sig.clone(),
                    ty: ty.filter(|_| {
                        !matches!(
                            s.kind,
                            SymKind::Function | SymKind::Method | SymKind::AssocFn
                        )
                    }),
                    doc: s.doc.clone(),
                    footer,
                    span,
                })
            }
            Target::Std(i) => {
                let label = match (i.kind, i.owner) {
                    (StdKind::Keyword, _) => "keyword".to_string(),
                    (StdKind::Primitive, _) => "primitive type".to_string(),
                    (StdKind::Macro, _) => "std · macro".to_string(),
                    (StdKind::Type, _) => "std · type".to_string(),
                    (StdKind::Trait, _) => "std · trait".to_string(),
                    (StdKind::Module, _) => "std · module".to_string(),
                    (StdKind::Variant, o) => format!("std · variant of {o}"),
                    (StdKind::Method, "int") => "std · integer method".to_string(),
                    (StdKind::Method, o) => format!("std · method of {o}"),
                    (StdKind::AssocFn, o) => format!("std · {o}::{}", i.name),
                    (StdKind::Function, o) => format!("std · {o}::{}", i.name),
                };
                let later = if stdlib::taught(i, book) {
                    ""
                } else {
                    " · later in the Book"
                };
                Some(HoverInfo {
                    label,
                    code: i.sig.to_string(),
                    ty: None,
                    doc: i.doc.to_string(),
                    footer: format!("Book §{}{later}", i.book),
                    span,
                })
            }
        }
    }

    /// The type of the `impl` around a position.
    fn owner_at(&self, pos: Pos) -> Option<String> {
        let t = self.first_tok_at_or_after(pos);
        if t < self.toks.len() {
            self.owner_of(t)
        } else {
            self.toks
                .len()
                .checked_sub(1)
                .and_then(|l| self.owner_of(l))
        }
    }

    fn first_tok_at_or_after(&self, pos: Pos) -> usize {
        self.toks
            .iter()
            .position(|t| (t.line, t.end) >= (pos.line, pos.col))
            .unwrap_or(self.toks.len())
    }

    fn in_quiet(&self, pos: Pos) -> bool {
        self.quiet
            .iter()
            .any(|&(l, a, b)| l == pos.line && a <= pos.col && pos.col <= b && a < b)
    }

    /// Completions at the cursor: the column where the word being typed
    /// starts, and the candidates (only std items taught by `book`).
    /// `None` inside comments and strings, or after a number.
    pub fn completions(&self, cursor: Pos, book: (u32, u32)) -> Option<(usize, Vec<Completion>)> {
        let line: Vec<char> = self.lines.get(cursor.line)?.chars().collect();
        let col = cursor.col.min(line.len());
        if self.in_quiet(Pos::new(cursor.line, col)) {
            return None;
        }
        let mut start = col;
        while start > 0 && (line[start - 1].is_alphanumeric() || line[start - 1] == '_') {
            start -= 1;
        }
        let prefix: String = line[start..col].iter().collect();
        if prefix.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let before: String = line[..start].iter().collect();
        let mut out: Vec<(u8, Completion)> = Vec::new();
        let sym_item = |s: &Symbol, rank: u8| {
            let detail = match s.kind {
                SymKind::Function | SymKind::Method | SymKind::AssocFn => s
                    .sig
                    .find('(')
                    .map(|i| s.sig[i..].to_string())
                    .unwrap_or_default(),
                SymKind::Struct | SymKind::Enum | SymKind::Trait | SymKind::Module => {
                    s.kind.label().to_string()
                }
                _ => s.ty.clone().unwrap_or_else(|| s.kind.label().to_string()),
            };
            (
                rank,
                Completion {
                    label: s.name.clone(),
                    kind: CompKind::Sym(s.kind),
                    detail,
                    doc: s.doc.clone(),
                },
            )
        };
        let std_item = |i: &StdItem| {
            (
                3,
                Completion {
                    label: i.name.to_string(),
                    kind: CompKind::Std(i.kind),
                    detail: match i.kind {
                        StdKind::Method | StdKind::AssocFn => i
                            .sig
                            .find('(')
                            .map(|p| i.sig[p..].to_string())
                            .unwrap_or_default(),
                        StdKind::Keyword => "keyword".into(),
                        _ => i.sig.to_string(),
                    },
                    doc: i.doc.to_string(),
                },
            )
        };

        if before.ends_with('.') && !before.ends_with("..") {
            // Members of the receiver.
            let recv = self
                .toks
                .iter()
                .position(|t| t.line == cursor.line && t.end + 1 == start);
            let ty = recv.and_then(|r| self.type_of(r));
            let base = ty.as_deref().map(base_type);
            for s in &self.syms {
                if matches!(s.kind, SymKind::Field | SymKind::Method)
                    && (base.is_none() || s.owner.as_deref() == base.as_deref())
                {
                    out.push(sym_item(s, 0));
                }
            }
            let owners = ty.as_deref().and_then(stdlib::owners_for);
            let local_type = base.as_deref().is_some_and(|b| {
                self.syms
                    .iter()
                    .any(|s| s.name == b && matches!(s.kind, SymKind::Struct | SymKind::Enum))
            });
            if !local_type {
                for i in stdlib::ITEMS {
                    if i.kind == StdKind::Method
                        && stdlib::taught(i, book)
                        && owners.is_none_or(|os| os.contains(&i.owner))
                    {
                        out.push(std_item(i));
                    }
                }
            }
        } else if let Some(q) = before.strip_suffix("::") {
            // Associated items: `Shape::`, `String::`, `io::`.
            let qual: String = q
                .chars()
                .rev()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let qual = if qual == "Self" {
                self.owner_at(cursor).unwrap_or_default()
            } else {
                qual
            };
            for s in &self.syms {
                if s.owner.as_deref() == Some(qual.as_str())
                    && matches!(
                        s.kind,
                        SymKind::Variant | SymKind::AssocFn | SymKind::Method
                    )
                {
                    out.push(sym_item(s, 0));
                }
            }
            for i in stdlib::ITEMS {
                if i.owner == qual && i.kind != StdKind::Method && stdlib::taught(i, book) {
                    out.push(std_item(i));
                }
            }
            if qual == "std" {
                for i in stdlib::ITEMS {
                    if i.kind == StdKind::Module && i.name != "std" && stdlib::taught(i, book) {
                        out.push(std_item(i));
                    }
                }
            }
            if qual == "collections" {
                for name in ["HashMap", "HashSet"] {
                    if let Some(i) = stdlib::global(name).filter(|i| stdlib::taught(i, book)) {
                        out.push(std_item(i));
                    }
                }
            }
        } else {
            let t = self.first_tok_at_or_after(Pos::new(cursor.line, start));
            let mut seen = std::collections::HashSet::new();
            // Innermost (latest) bindings first, shadowed ones dropped.
            let mut values: Vec<&Symbol> = self
                .syms
                .iter()
                .filter(|s| s.kind.is_value() && in_scope(s.scope, t) && s.tok < t)
                .collect();
            values.sort_by_key(|s| std::cmp::Reverse(s.tok));
            for s in values {
                if seen.insert(s.name.clone()) {
                    out.push(sym_item(s, 0));
                }
            }
            for s in &self.syms {
                if s.kind.is_item() && seen.insert(s.name.clone()) {
                    out.push(sym_item(s, 1));
                }
            }
            for i in stdlib::ITEMS {
                let global = i.owner.is_empty()
                    || (i.kind == StdKind::Variant && matches!(i.owner, "Option" | "Result"));
                if global && stdlib::taught(i, book) && seen.insert(i.name.to_string()) {
                    out.push(std_item(i));
                }
            }
        }

        let lower = prefix.to_lowercase();
        out.retain(|(_, c)| c.label.to_lowercase().starts_with(&lower) && c.label != prefix);
        out.sort_by(|(ra, a), (rb, b)| {
            let exact = |c: &Completion| !c.label.starts_with(&prefix);
            (exact(a), ra, a.label.len(), &a.label).cmp(&(exact(b), rb, b.label.len(), &b.label))
        });
        let mut seen = std::collections::HashSet::new();
        let items: Vec<Completion> = out
            .into_iter()
            .map(|(_, c)| c)
            .filter(|c| seen.insert(c.label.clone()))
            .take(50)
            .collect();
        Some((start, items))
    }
}

fn in_scope(scope: (usize, usize), t: usize) -> bool {
    scope.0 <= t && t < scope.1
}

/// `&mut Vec<u32>` → `Vec`; `[u32]` → `[u32]`.
fn base_type(ty: &str) -> String {
    let t = ty.trim().trim_start_matches('&');
    let t = t.trim_start_matches("mut ").trim();
    let t = t
        .strip_prefix("'")
        .map_or(t, |r| r.split_once(' ').map_or(r, |(_, r)| r));
    t.split('<').next().unwrap_or(t).trim().to_string()
}

/// `Option<u32>` → `u32`; `Result<String, E>` → `String`.
fn inner_type(ty: &str) -> Option<String> {
    let (_, rest) = ty.split_once('<')?;
    let rest = rest.strip_suffix('>')?;
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => return Some(rest[..i].trim().to_string()),
            _ => {}
        }
    }
    Some(rest.trim().to_string())
}

fn literal_type(text: &str) -> Option<String> {
    if text.starts_with('"') {
        return Some("&str".into());
    }
    if text.starts_with('\'') {
        return (text.len() > 2 && text.ends_with('\'')).then(|| "char".into());
    }
    if !text.starts_with(|c: char| c.is_ascii_digit()) {
        return None;
    }
    for suffix in [
        "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
        "f32", "f64",
    ] {
        if text.ends_with(suffix) && !text.starts_with("0x") {
            return Some(suffix.into());
        }
    }
    Some(
        if text.contains('.') || text.contains('e') && !text.starts_with("0x") {
            "f64".into()
        } else {
            "i32".into()
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn analyze(src: &str) -> Analysis {
        let lines: Vec<String> = src.lines().map(String::from).collect();
        Analysis::new(&lines)
    }

    /// Position of the `n`th (0-based) occurrence of `word` in `src`.
    fn at(src: &str, word: &str, n: usize) -> Pos {
        let mut k = 0;
        for (l, line) in src.lines().enumerate() {
            let chars: Vec<char> = line.chars().collect();
            let w: Vec<char> = word.chars().collect();
            for c in 0..chars.len() {
                if chars[c..].starts_with(&w) {
                    let before_ok =
                        c == 0 || !(chars[c - 1].is_alphanumeric() || chars[c - 1] == '_');
                    let after = c + w.len();
                    let after_ok = after >= chars.len()
                        || !(chars[after].is_alphanumeric() || chars[after] == '_');
                    if before_ok && after_ok {
                        if k == n {
                            return Pos::new(l, c);
                        }
                        k += 1;
                    }
                }
            }
        }
        panic!("no occurrence {n} of {word}");
    }

    const BOOK: (u32, u32) = (99, 0);

    const SRC: &str = r#"/// How many coins fit.
fn capacity(width: u32, depth: u32) -> u32 {
    let total = width * depth;
    total
}

struct Vault {
    /// Gold in the vault.
    gold: u32,
    name: String,
}

impl Vault {
    fn new(name: &str) -> Self {
        Vault { gold: 0, name: String::from(name) }
    }

    fn deposit(&mut self, coins: u32) {
        self.gold += coins;
    }
}

fn main() {
    let mut v = Vault::new("crypt");
    v.deposit(capacity(3, 4));
    let label = String::from("vault");
    let n = label.len();
    for i in 0..3 {
        println!("{i} {n}");
    }
    let total = 5;
    println!("{}", total);
}
"#;

    #[test]
    fn functions_have_signatures_and_docs() {
        let a = analyze(SRC);
        let h = a.hover(at(SRC, "capacity", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "function");
        assert_eq!(h.code, "fn capacity(width: u32, depth: u32) -> u32");
        assert_eq!(h.doc, "How many coins fit.");
        assert!(h.footer.contains("line 2"), "{}", h.footer);
        assert!(h.footer.contains("1 use"), "{}", h.footer);
    }

    #[test]
    fn locals_params_and_shadowing() {
        let a = analyze(SRC);
        // `total` on line 4 is the one from line 3.
        let def = a.definition(at(SRC, "total", 1), false).unwrap();
        assert_eq!(def, at(SRC, "total", 0));
        // The last `total` is main's, not capacity's.
        let def = a.definition(at(SRC, "total", 3), false).unwrap();
        assert_eq!(def, at(SRC, "total", 2));
        let h = a.hover(at(SRC, "width", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "parameter");
        assert_eq!(h.code, "width: u32");
        let refs = a.references(at(SRC, "width", 0), false);
        assert_eq!(refs.len(), 2);
        assert!(refs[0].3, "the definition comes first");
    }

    #[test]
    fn methods_fields_and_self() {
        let a = analyze(SRC);
        let h = a.hover(at(SRC, "deposit", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "method of Vault");
        assert_eq!(h.code, "fn deposit(&mut self, coins: u32)");
        let h = a.hover(at(SRC, "gold", 2), false, BOOK).unwrap();
        assert_eq!(h.label, "field of Vault");
        assert_eq!(h.doc, "Gold in the vault.");
        // The field name in a struct literal resolves to the field too.
        assert_eq!(
            a.definition(at(SRC, "gold", 1), false),
            Some(at(SRC, "gold", 0))
        );
        let h = a.hover(at(SRC, "self", 1), false, BOOK).unwrap();
        assert_eq!(h.code, "self: &mut Vault");
        let h = a.hover(at(SRC, "new", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "associated function of Vault");
    }

    #[test]
    fn inference_and_std() {
        let a = analyze(SRC);
        let h = a.hover(at(SRC, "v", 0), false, BOOK).unwrap();
        assert_eq!(h.ty.as_deref(), Some("v: Vault  (inferred)"));
        let h = a.hover(at(SRC, "label", 0), false, BOOK).unwrap();
        assert_eq!(h.ty.as_deref(), Some("label: String  (inferred)"));
        let h = a.hover(at(SRC, "n", 0), false, BOOK).unwrap();
        assert_eq!(h.ty.as_deref(), Some("n: usize  (inferred)"));
        let h = a.hover(at(SRC, "i", 0), false, BOOK).unwrap();
        assert_eq!(h.ty.as_deref(), Some("i: i32  (inferred)"));
        let h = a.hover(at(SRC, "len", 0), false, BOOK).unwrap();
        assert_eq!(h.label, "std · method of String");
        let h = a.hover(at(SRC, "from", 1), false, (3, 1)).unwrap();
        assert!(h.footer.contains("later in the Book"), "{}", h.footer);
        let h = a.hover(at(SRC, "println", 0), false, BOOK).unwrap();
        assert_eq!(h.label, "std · macro");
        let h = a.hover(at(SRC, "let", 0), false, BOOK).unwrap();
        assert_eq!(h.label, "keyword");
        assert!(a.definition(at(SRC, "len", 0), false).is_none());
    }

    #[test]
    fn patterns_and_closures() {
        let src = "fn f(o: Option<u32>, s: &str) -> u32 {\n    match o {\n        Some(x) if x > 2 => x,\n        _ => 0,\n    };\n    if let Some(y) = o { y } else { 0 };\n    let c = |k: u32| k + 1;\n    let Point { px, .. } = p;\n    c(px)\n}";
        let a = analyze(src);
        assert_eq!(a.definition(at(src, "x", 2), false), Some(at(src, "x", 0)));
        assert_eq!(a.definition(at(src, "x", 1), false), Some(at(src, "x", 0)));
        assert_eq!(a.definition(at(src, "y", 1), false), Some(at(src, "y", 0)));
        let h = a.hover(at(src, "k", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "closure parameter");
        assert_eq!(
            a.definition(at(src, "px", 1), false),
            Some(at(src, "px", 0))
        );
        let h = a.hover(at(src, "Some", 0), false, BOOK).unwrap();
        assert_eq!(h.label, "std · variant of Option");
    }

    #[test]
    fn enums_and_paths() {
        let src = "enum Shape {\n    /// A round one.\n    Circle(f64),\n    Square(f64),\n}\nfn area(s: Shape) -> f64 {\n    match s {\n        Shape::Circle(r) => r * r * 3.14,\n        Shape::Square(w) => w * w,\n    }\n}";
        let a = analyze(src);
        let h = a.hover(at(src, "Circle", 1), false, BOOK).unwrap();
        assert_eq!(h.label, "variant");
        assert_eq!(h.code, "Shape::Circle(f64)");
        assert_eq!(h.doc, "A round one.");
        let h = a.hover(at(src, "Shape", 0), false, BOOK).unwrap();
        assert!(h.code.starts_with("enum Shape {\n"), "{}", h.code);
        assert_eq!(a.definition(at(src, "r", 1), false), Some(at(src, "r", 0)));
    }

    fn labels(
        a: &Analysis,
        src: &str,
        word: &str,
        n: usize,
        extra: usize,
        book: (u32, u32),
    ) -> Vec<String> {
        let p = at(src, word, n);
        let (_, items) = a
            .completions(Pos::new(p.line, p.col + extra), book)
            .unwrap();
        items.into_iter().map(|c| c.label).collect()
    }

    #[test]
    fn completion_scopes_members_and_gating() {
        let src = "fn main() {\n    let count = 3;\n    let name = String::from(\"x\");\n    co\n    name.le\n    String::fr\n    let nums = vec![1, 2];\n    nums.\n}";
        let a = analyze(src);
        let l = labels(&a, src, "co", 0, 2, BOOK);
        assert_eq!(l[0], "count");
        assert!(l.contains(&"const".to_string()) && l.contains(&"continue".to_string()));
        // Before 3.5, `continue` isn't taught yet.
        let l = labels(&a, src, "co", 0, 2, (3, 1));
        assert!(!l.contains(&"continue".to_string()), "{l:?}");
        let l = labels(&a, src, "le", 0, 2, BOOK);
        assert_eq!(l, vec!["len"]);
        let l = labels(&a, src, "fr", 0, 2, BOOK);
        assert_eq!(l, vec!["from"]);
        // After a dot, with no prefix: the Vec's methods, gated.
        let p = at(src, "nums", 1);
        let (start, items) = a.completions(Pos::new(p.line, p.col + 5), (8, 1)).unwrap();
        assert_eq!(start, p.col + 5);
        let names: Vec<_> = items.iter().map(|c| c.label.as_str()).collect();
        assert!(
            names.contains(&"push") && names.contains(&"len"),
            "{names:?}"
        );
        assert!(
            !names.contains(&"map") && !names.contains(&"trim"),
            "{names:?}"
        );
    }

    #[test]
    fn local_members_complete() {
        let a = analyze(SRC);
        let src = SRC.replace("v.deposit(capacity(3, 4));", "v.de");
        let a2 = analyze(&src);
        let p = at(&src, "de", 0);
        let (_, items) = a2.completions(Pos::new(p.line, p.col + 2), BOOK).unwrap();
        assert_eq!(items[0].label, "deposit");
        assert!(a.syms.iter().any(|s| s.name == "deposit"));
    }

    #[test]
    fn no_completion_in_comments_or_strings() {
        let src = "fn main() {\n    // co\n    let s = \"co\";\n}";
        let a = analyze(src);
        let p = at(src, "co", 0);
        assert!(a.completions(Pos::new(p.line, p.col + 2), BOOK).is_none());
        let p = at(src, "co", 1);
        assert!(a.completions(Pos::new(p.line, p.col + 2), BOOK).is_none());
    }

    #[test]
    fn broken_code_does_not_panic() {
        for src in [
            "fn",
            "fn main( {",
            "let",
            "impl",
            "struct S {",
            "match x { Some(",
            "|",
            "for x in",
            "let x: = ;",
            "fn f<T(",
            "enum E { A(, }",
            "x.",
            "::",
        ] {
            let a = analyze(src);
            for l in 0..1 {
                for c in 0..=src.len() {
                    let p = Pos::new(l, c);
                    let _ = a.hover(p, true, BOOK);
                    let _ = a.completions(p, BOOK);
                    let _ = a.references(p, true);
                }
            }
        }
    }
}
