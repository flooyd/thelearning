//! Parsing of `rustc --error-format=json` output.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    Error,
    Warning,
    Note,
    Help,
}

/// A compiler message, simplified for display in the game.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub level: Level,
    /// e.g. `Some("E0382")` for "use of moved value".
    pub code: Option<String>,
    pub message: String,
    /// 1-based line/column of the primary span in the player's source.
    pub line: Option<usize>,
    pub column: Option<usize>,
    /// 1-based end of the primary span (exclusive column), same line rules.
    pub end_line: Option<usize>,
    pub end_column: Option<usize>,
    /// The full human-readable rendering, as `cargo build` would print it.
    pub rendered: String,
}

#[cfg(feature = "runner")]
#[derive(Deserialize)]
struct RawDiag {
    #[serde(rename = "$message_type", default)]
    message_type: Option<String>,
    message: String,
    level: String,
    code: Option<RawCode>,
    #[serde(default)]
    spans: Vec<RawSpan>,
    rendered: Option<String>,
}

#[cfg(feature = "runner")]
#[derive(Deserialize)]
struct RawCode {
    code: String,
}

#[cfg(feature = "runner")]
#[derive(Deserialize)]
struct RawSpan {
    line_start: usize,
    column_start: usize,
    #[serde(default)]
    line_end: usize,
    #[serde(default)]
    column_end: usize,
    is_primary: bool,
}

/// Parse rustc's stderr (one JSON object per line). Non-JSON lines are ignored.
/// `max_line` drops spans that point into the appended hidden tests.
#[cfg(feature = "runner")]
pub fn parse(stderr: &str, max_line: usize) -> Vec<Diagnostic> {
    stderr
        .lines()
        .filter_map(|l| serde_json::from_str::<RawDiag>(l).ok())
        .filter(|d| d.message_type.as_deref().unwrap_or("diagnostic") == "diagnostic")
        .filter_map(|d| {
            let level = match d.level.as_str() {
                "error" | "error: internal compiler error" => Level::Error,
                "warning" => Level::Warning,
                "note" => Level::Note,
                "help" => Level::Help,
                _ => return None,
            };
            // "aborting due to N previous errors" adds noise, not information.
            if d.message.starts_with("aborting due to") {
                return None;
            }
            // "N warnings emitted" too; it would also count hidden code's.
            if level == Level::Warning && d.spans.is_empty() && d.message.contains("emitted") {
                return None;
            }
            let primary = d.spans.iter().find(|s| s.is_primary);
            // A warning in hidden code (support, tests) is nothing the
            // player can act on. (Errors there still show: content bugs.)
            if level == Level::Warning && primary.is_some_and(|s| s.line_start > max_line) {
                return None;
            }
            let (line, column, end_line, end_column) = match primary {
                Some(s) if s.line_start <= max_line => (
                    Some(s.line_start),
                    Some(s.column_start),
                    Some(s.line_end.clamp(s.line_start, max_line)),
                    Some(s.column_end),
                ),
                _ => (None, None, None, None),
            };
            Some(Diagnostic {
                level,
                code: d.code.map(|c| c.code),
                message: d.message,
                line,
                column,
                end_line,
                end_column,
                rendered: d.rendered.unwrap_or_default(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_error_with_code_and_span() {
        let line = r#"{"$message_type":"diagnostic","message":"borrow of moved value: `s`","code":{"code":"E0382","explanation":null},"level":"error","spans":[{"line_start":4,"column_start":20,"is_primary":true}],"children":[],"rendered":"error[E0382]: ..."}"#;
        let d = parse(line, 100);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].level, Level::Error);
        assert_eq!(d[0].code.as_deref(), Some("E0382"));
        assert_eq!(d[0].line, Some(4));
    }

    #[test]
    fn hides_spans_in_hidden_tests_and_skips_noise() {
        let a = r#"{"message":"x","code":null,"level":"error","spans":[{"line_start":50,"column_start":1,"is_primary":true}],"rendered":""}"#;
        let b = r#"{"message":"aborting due to 1 previous error","code":null,"level":"error","spans":[],"rendered":""}"#;
        let d = parse(&format!("{a}\nnot json\n{b}"), 10);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, None);
    }

    #[test]
    fn drops_warnings_from_hidden_code() {
        let mine = r#"{"message":"unused variable","code":null,"level":"warning","spans":[{"line_start":3,"column_start":9,"is_primary":true}],"rendered":""}"#;
        let hidden = r#"{"message":"function `rng` is never used","code":null,"level":"warning","spans":[{"line_start":40,"column_start":1,"is_primary":true}],"rendered":""}"#;
        let summary = r#"{"message":"2 warnings emitted","code":null,"level":"warning","spans":[],"rendered":""}"#;
        let d = parse(&format!("{mine}\n{hidden}\n{summary}"), 10);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].line, Some(3));
    }
}
