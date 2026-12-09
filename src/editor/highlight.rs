//! A small Rust tokenizer for syntax highlighting. Pure logic.
//!
//! Works line by line, carrying [`LineState`] across lines so block comments
//! and multi-line strings highlight correctly. It's a highlighter, not a
//! parser: it guesses (e.g. `Capitalized` = type, `ident(` = function call).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Text,
    Keyword,
    Type,
    Function,
    Macro,
    String,
    Char,
    Lifetime,
    Number,
    Comment,
    Attribute,
    Punct,
}

/// A highlighted run of a line, in char columns `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: Kind,
}

/// Tokenizer state carried from the end of one line to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineState {
    #[default]
    Normal,
    /// Inside `/* */`, with nesting depth (Rust block comments nest).
    BlockComment(u32),
    /// Inside a `"..."` string that continues on the next line.
    Str,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub",
    "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true", "type",
    "unsafe", "use", "where", "while",
];

const PRIMITIVES: &[&str] = &[
    "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize", "f32",
    "f64", "bool", "char", "str",
];

/// Highlight every line of a document.
pub fn highlight_all(lines: &[String]) -> Vec<Vec<Span>> {
    let mut state = LineState::Normal;
    lines
        .iter()
        .map(|l| {
            let (spans, next) = highlight_line(l, state);
            state = next;
            spans
        })
        .collect()
}

pub fn highlight_line(line: &str, mut state: LineState) -> (Vec<Span>, LineState) {
    let c: Vec<char> = line.chars().collect();
    let n = c.len();
    let mut out = Vec::new();
    let mut i = 0;
    let mut push = |start: usize, end: usize, kind: Kind| {
        if end > start {
            out.push(Span { start, end, kind });
        }
    };

    while i < n {
        match state {
            LineState::BlockComment(mut depth) => {
                let start = i;
                while i < n && depth > 0 {
                    if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                        depth -= 1;
                        i += 2;
                    } else if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                        depth += 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
                push(start, i, Kind::Comment);
                state = if depth == 0 {
                    LineState::Normal
                } else {
                    LineState::BlockComment(depth)
                };
                continue;
            }
            LineState::Str => {
                let start = i;
                let closed = scan_string_body(&c, &mut i);
                push(start, i, Kind::String);
                state = if closed {
                    LineState::Normal
                } else {
                    LineState::Str
                };
                continue;
            }
            LineState::Normal => {}
        }

        let ch = c[i];
        let start = i;
        if ch == '/' && c.get(i + 1) == Some(&'/') {
            push(i, n, Kind::Comment);
            break;
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            state = LineState::BlockComment(1);
            push(start, i, Kind::Comment);
        } else if ch == '"' {
            i += 1;
            let closed = scan_string_body(&c, &mut i);
            push(start, i, Kind::String);
            if !closed {
                state = LineState::Str;
            }
        } else if ch == '\'' {
            // Char literal: 'x' or '\n' / '\u{..}'. Otherwise a lifetime.
            if c.get(i + 1) == Some(&'\\') {
                i += 2;
                while i < n && c[i] != '\'' {
                    i += 1;
                }
                i = (i + 1).min(n);
                push(start, i, Kind::Char);
            } else if c.get(i + 2) == Some(&'\'') {
                i += 3;
                push(start, i, Kind::Char);
            } else {
                i += 1;
                while i < n && is_ident(c[i]) {
                    i += 1;
                }
                push(start, i, Kind::Lifetime);
            }
        } else if ch == '#'
            && (c.get(i + 1) == Some(&'[')
                || (c.get(i + 1) == Some(&'!') && c.get(i + 2) == Some(&'[')))
        {
            let mut depth = 0;
            while i < n {
                match c[i] {
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            push(start, i, Kind::Attribute);
        } else if ch.is_ascii_digit() {
            while i < n
                && (c[i].is_ascii_alphanumeric()
                    || c[i] == '_'
                    || (c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit)))
            {
                i += 1;
            }
            push(start, i, Kind::Number);
        } else if is_ident_start(ch) {
            while i < n && is_ident(c[i]) {
                i += 1;
            }
            let word: String = c[start..i].iter().collect();
            let next = c.get(i).copied();
            let kind = if next == Some('!') && !KEYWORDS.contains(&word.as_str()) {
                i += 1;
                Kind::Macro
            } else if KEYWORDS.contains(&word.as_str()) {
                Kind::Keyword
            } else if PRIMITIVES.contains(&word.as_str()) || ch.is_uppercase() {
                Kind::Type
            } else if next == Some('(')
                || (next == Some(':') && c.get(i + 1) == Some(&':') && c.get(i + 2) == Some(&'<'))
            {
                Kind::Function
            } else {
                Kind::Text
            };
            push(start, i, kind);
        } else if ch.is_whitespace() {
            while i < n && c[i].is_whitespace() {
                i += 1;
            }
            push(start, i, Kind::Text);
        } else {
            i += 1;
            push(start, i, Kind::Punct);
        }
    }
    (out, state)
}

/// Advance `i` past a string body (just after the opening quote). Returns
/// whether the closing quote was found on this line.
fn scan_string_body(c: &[char], i: &mut usize) -> bool {
    while *i < c.len() {
        match c[*i] {
            '\\' => *i += 2,
            '"' => {
                *i += 1;
                return true;
            }
            _ => *i += 1,
        }
    }
    *i = c.len();
    false
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(line: &str) -> Vec<(String, Kind)> {
        let chars: Vec<char> = line.chars().collect();
        highlight_line(line, LineState::Normal)
            .0
            .into_iter()
            .filter(|s| s.kind != Kind::Text)
            .map(|s| (chars[s.start..s.end].iter().collect(), s.kind))
            .collect()
    }

    #[test]
    fn basic_tokens() {
        let k = kinds(r#"let s: String = format!("hi {}", 42);"#);
        assert!(k.contains(&("let".into(), Kind::Keyword)));
        assert!(k.contains(&("String".into(), Kind::Type)));
        assert!(k.contains(&("format!".into(), Kind::Macro)));
        assert!(k.contains(&(r#""hi {}""#.into(), Kind::String)));
        assert!(k.contains(&("42".into(), Kind::Number)));
    }

    #[test]
    fn functions_lifetimes_chars_attrs() {
        let k = kinds("#[derive(Debug)] fn longest<'a>(x: &'a str) -> char { 'x' }");
        assert!(k.contains(&("#[derive(Debug)]".into(), Kind::Attribute)));
        assert!(k.contains(&("'a".into(), Kind::Lifetime)));
        assert!(k.contains(&("'x'".into(), Kind::Char)));
        assert!(k.contains(&("str".into(), Kind::Type)));
        let k = kinds("door_code(3, 4)");
        assert_eq!(k[0], ("door_code".into(), Kind::Function));
    }

    #[test]
    fn comments_and_escapes() {
        let k = kinds(r#"let q = "say \"hi\""; // done"#);
        assert!(k.contains(&(r#""say \"hi\"""#.into(), Kind::String)));
        assert!(k.contains(&("// done".into(), Kind::Comment)));
    }

    #[test]
    fn multiline_state() {
        let lines: Vec<String> = ["/* start", "still */ let", "let s = \"a", "b\";"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let all = highlight_all(&lines);
        assert_eq!(all[0][0].kind, Kind::Comment);
        assert_eq!(all[1][0].kind, Kind::Comment);
        assert_eq!(all[1].last().unwrap().kind, Kind::Keyword);
        assert_eq!(
            all[3][0],
            Span {
                start: 0,
                end: 2,
                kind: Kind::String
            }
        );
    }

    #[test]
    fn nested_block_comments() {
        let (_, st) = highlight_line("/* a /* b */ c", LineState::Normal);
        assert_eq!(st, LineState::BlockComment(1));
    }
}
