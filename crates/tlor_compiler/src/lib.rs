//! The "compiler" behind every puzzle terminal: runs the player's code
//! through `rustc` in a throwaway temp dir, with timeouts, and reports
//! structured diagnostics.
//!
//! Shared by the game (desktop: runs locally on a worker thread) and
//! `tlor-server` (web: the browser POSTs a [`WireRequest`] and gets a
//! [`RunOutcome`] back as JSON).
//!
//! Design rules (see `.claude/skills/compiler-sandbox`):
//! - Never block a render loop: callers run [`run_blocking`] off-thread.
//! - stdout/stderr of child processes go to files, never pipes (no deadlocks).
//! - Every child process has a hard timeout and is killed when it expires.
//! - Hidden tests are appended *after* the player's code so diagnostic line
//!   numbers always match what the player sees in the editor.

mod diagnostics;
#[cfg(feature = "runner")]
mod runner;

pub use diagnostics::{Diagnostic, Level};
#[cfg(feature = "runner")]
pub use runner::{run_blocking, rustc_version};

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Default limits. The server always applies these; it never trusts the client.
pub const COMPILE_TIMEOUT: Duration = Duration::from_secs(30);
pub const RUN_TIMEOUT: Duration = Duration::from_secs(5);

/// What to do with the player's code.
#[derive(Debug, Clone)]
pub struct RunRequest {
    /// The player's source, exactly as typed in the editor.
    pub source: String,
    /// Hidden test code (bodies of `#[test]` fns). When present the code is
    /// built with `rustc --test` and the test binary is run.
    pub tests: Option<String>,
    /// Max time for `rustc` itself.
    pub compile_timeout: Duration,
    /// Max time for the produced binary.
    pub run_timeout: Duration,
}

impl RunRequest {
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            tests: None,
            compile_timeout: COMPILE_TIMEOUT,
            run_timeout: RUN_TIMEOUT,
        }
    }

    pub fn with_tests(mut self, tests: impl Into<String>) -> Self {
        self.tests = Some(tests.into());
        self
    }

    /// The JSON body sent to `tlor-server` (timeouts stay server-side).
    pub fn to_wire(&self) -> WireRequest {
        WireRequest {
            source: self.source.clone(),
            tests: self.tests.clone(),
        }
    }
}

/// `POST /api/run` body.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WireRequest {
    pub source: String,
    #[serde(default)]
    pub tests: Option<String>,
}

impl WireRequest {
    /// A request with the default (server-enforced) limits.
    pub fn into_request(self) -> RunRequest {
        let mut r = RunRequest::new(self.source);
        r.tests = self.tests;
        r
    }
}

/// `GET /api/health` response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Health {
    /// `rustc --version` on the server, if it has one.
    pub rustc: Option<String>,
}

/// Everything the game needs to show the result of a run.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct RunOutcome {
    /// `rustc` exited successfully.
    pub compiled: bool,
    /// Parsed `--error-format=json` diagnostics (errors and warnings).
    pub diagnostics: Vec<Diagnostic>,
    /// The program/test binary ran and exited with status 0.
    pub run_success: bool,
    pub stdout: String,
    pub stderr: String,
    /// Compile or run step was killed for exceeding its timeout.
    pub timed_out: bool,
    /// Infrastructure failure (rustc missing, I/O error, server down...).
    /// Not the player's fault.
    pub internal_error: Option<String>,
    /// Per-test results when hidden tests were used: (name, passed).
    pub tests: Vec<(String, bool)>,
}

impl RunOutcome {
    pub fn errors(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter().filter(|d| d.level == Level::Error)
    }

    /// An outcome that only reports an infrastructure problem.
    pub fn internal(msg: impl Into<String>) -> Self {
        Self {
            internal_error: Some(msg.into()),
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_round_trips_through_json() {
        let o = RunOutcome {
            compiled: true,
            diagnostics: vec![Diagnostic {
                level: Level::Warning,
                code: Some("unused_variables".into()),
                message: "unused variable: `x`".into(),
                line: Some(2),
                column: Some(9),
                end_line: Some(2),
                end_column: Some(10),
                rendered: "warning: unused".into(),
            }],
            tests: vec![("adds".into(), true)],
            stdout: "hi\n".into(),
            ..Default::default()
        };
        let back: RunOutcome = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back.diagnostics[0].level, Level::Warning);
        assert_eq!(back.tests, o.tests);
        assert!(back.compiled && back.stdout == "hi\n");
    }

    #[test]
    fn wire_request_ignores_client_timeouts() {
        let w: WireRequest =
            serde_json::from_str(r#"{"source":"fn main(){}","compile_timeout":9999}"#).unwrap();
        let r = w.into_request();
        assert_eq!(r.compile_timeout, COMPILE_TIMEOUT);
        assert!(r.tests.is_none());
    }
}
