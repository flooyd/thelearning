//! The game's side of the compiler: request/outcome types come from the
//! `tlor_compiler` crate; this module runs them without blocking the frame
//! loop.
//!
//! - Desktop: [`CompileJob`] runs the local `rustc` on a worker thread.
//! - Web: there is no `rustc` in a browser, so [`CompileJob`] POSTs the code
//!   to `tlor-server` (`crates/tlor_server`) and polls the HTTP request.
//!   The server URL comes from `platform::config("server")` (empty = same
//!   origin, i.e. the server also serves the web build).

pub use tlor_compiler::{Diagnostic, Health, Level, RunOutcome, RunRequest, WireRequest};
#[cfg(not(target_arch = "wasm32"))]
pub use tlor_compiler::{run_blocking, rustc_version};

/// Is a compiler available, and which one?
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompilerStatus {
    /// Still asking the compile server (web only).
    Checking,
    /// `rustc --version` output.
    Ready(String),
    /// Why compiling won't work (shown on the title screen).
    Unavailable(String),
}

#[cfg(not(target_arch = "wasm32"))]
mod backend {
    use super::*;
    use std::sync::mpsc::{self, Receiver, TryRecvError};

    /// Desktop: the local rustc, checked synchronously at startup (fast).
    pub fn initial_status() -> CompilerStatus {
        match rustc_version() {
            Some(v) => CompilerStatus::Ready(v),
            None => CompilerStatus::Unavailable("rustc not found · install from rustup.rs".into()),
        }
    }

    /// Desktop never needs a probe.
    pub struct StatusProbe;

    impl StatusProbe {
        pub fn start() -> Option<Self> {
            None
        }
        pub fn poll(&self) -> Option<CompilerStatus> {
            None
        }
    }

    /// A compile/run happening on a background thread.
    pub struct CompileJob {
        rx: Receiver<RunOutcome>,
    }

    impl CompileJob {
        pub fn spawn(req: RunRequest) -> Self {
            let (tx, rx) = mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(run_blocking(&req));
            });
            Self { rx }
        }

        /// Non-blocking: `Some` exactly once, when the job is done.
        pub fn poll(&self) -> Option<RunOutcome> {
            match self.rx.try_recv() {
                Ok(o) => Some(o),
                Err(TryRecvError::Empty) => None,
                Err(TryRecvError::Disconnected) => {
                    Some(RunOutcome::internal("compiler thread crashed"))
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod backend {
    use super::*;
    use crate::platform::{self, HttpRequest};

    fn server_url() -> String {
        platform::config("server")
            .unwrap_or_default()
            .trim_end_matches('/')
            .to_string()
    }

    fn describe_server() -> String {
        let u = server_url();
        if u.is_empty() { "this site".into() } else { u }
    }

    pub fn initial_status() -> CompilerStatus {
        CompilerStatus::Checking
    }

    /// Web: asks `GET /api/health` which rustc the server has.
    pub struct StatusProbe(HttpRequest);

    impl StatusProbe {
        pub fn start() -> Option<Self> {
            Some(Self(HttpRequest::send(
                "GET",
                &format!("{}/api/health", server_url()),
                None,
            )))
        }

        pub fn poll(&self) -> Option<CompilerStatus> {
            let res = self.0.poll()?;
            let health = (res.status == 200)
                .then(|| serde_json::from_str::<Health>(&res.body).ok())
                .flatten();
            Some(match health {
                Some(Health { rustc: Some(v) }) => CompilerStatus::Ready(v),
                Some(Health { rustc: None }) => {
                    CompilerStatus::Unavailable("the compile server has no rustc".into())
                }
                None => CompilerStatus::Unavailable(format!(
                    "compile server unreachable ({})",
                    describe_server()
                )),
            })
        }
    }

    /// A compile/run happening on `tlor-server`.
    pub struct CompileJob(HttpRequest);

    impl CompileJob {
        pub fn spawn(req: RunRequest) -> Self {
            let body = serde_json::to_string(&req.to_wire()).unwrap_or_default();
            Self(HttpRequest::send(
                "POST",
                &format!("{}/api/run", server_url()),
                Some(&body),
            ))
        }

        /// Non-blocking: `Some` once the server has answered.
        pub fn poll(&self) -> Option<RunOutcome> {
            let res = self.0.poll()?;
            Some(match res.status {
                200 => serde_json::from_str(&res.body).unwrap_or_else(|e| {
                    RunOutcome::internal(format!("bad reply from the compile server: {e}"))
                }),
                0 => RunOutcome::internal(format!(
                    "Can't reach the compile server ({}). Is tlor-server running?",
                    describe_server()
                )),
                429 | 503 => {
                    RunOutcome::internal("The compile server is busy. Try again in a moment.")
                }
                s => RunOutcome::internal(format!("compile server error {s}: {}", res.body.trim())),
            })
        }
    }
}

pub use backend::{CompileJob, StatusProbe, initial_status};
