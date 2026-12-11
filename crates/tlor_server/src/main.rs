//! `tlor-server`: compiles and runs player code for the web build of The
//! Learning of Rust, and (optionally) serves the web build itself.
//!
//! ```text
//! tlor-server [--addr 127.0.0.1:8787] [--web dist] [--allow-origin ORIGIN] [--jobs N]
//! ```
//!
//! - `GET  /api/health` → `{"rustc": "rustc 1.x …"}`
//! - `POST /api/run`    `{"source": "...", "tests": "..."?}` → `RunOutcome` JSON
//! - anything else      → a file from `--web DIR` (if given)
//!
//! THIS RUNS UNTRUSTED CODE. The limits here (body size, concurrent jobs,
//! compile/run timeouts, output caps) stop accidents, not attackers: deploy
//! it inside a container/VM with no secrets, little memory and no outbound
//! network. See `docs/WEB.md`.

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;
use tiny_http::{Header, Method, Request, Response, Server};
use tlor_compiler::{Health, RunOutcome, WireRequest, run_blocking, rustc_version};

/// Largest accepted request body (player code + hidden tests).
const MAX_BODY: usize = 256 * 1024;

struct Config {
    addr: String,
    web: Option<PathBuf>,
    allow_origin: Option<String>,
    jobs: usize,
}

fn usage() -> ! {
    eprintln!(
        "usage: tlor-server [--addr HOST:PORT] [--web DIR] [--allow-origin ORIGIN|*] [--jobs N]\n\
         \n  --addr          listen address (default 127.0.0.1:8787)\
         \n  --web           also serve the web build from DIR (then the game needs no ?server=)\
         \n  --allow-origin  CORS: let pages from ORIGIN call the API (default: same origin only)\
         \n  --jobs          max compiles at once; more get HTTP 503 (default: CPUs, max 4)"
    );
    std::process::exit(2)
}

fn parse_args() -> Config {
    let mut c = Config {
        addr: "127.0.0.1:8787".into(),
        web: None,
        allow_origin: None,
        jobs: std::thread::available_parallelism().map_or(2, |n| n.get().min(4)),
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().unwrap_or_else(|| usage());
        match a.as_str() {
            "--addr" => c.addr = val(),
            "--web" => c.web = Some(PathBuf::from(val())),
            "--allow-origin" => c.allow_origin = Some(val()),
            "--jobs" => c.jobs = val().parse().unwrap_or_else(|_| usage()),
            _ => usage(),
        }
    }
    c
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("valid header")
}

struct App {
    cfg: Config,
    rustc: Option<String>,
    active: AtomicUsize,
}

impl App {
    fn respond(&self, req: Request, status: u16, content_type: &str, body: Vec<u8>) {
        let mut res = Response::from_data(body)
            .with_status_code(status)
            .with_header(header("Content-Type", content_type))
            .with_header(header("Cache-Control", "no-cache"))
            .with_header(header("X-Content-Type-Options", "nosniff"));
        if let Some(o) = &self.cfg.allow_origin {
            res = res
                .with_header(header("Access-Control-Allow-Origin", o))
                .with_header(header("Access-Control-Allow-Methods", "GET, POST, OPTIONS"))
                .with_header(header("Access-Control-Allow-Headers", "Content-Type"))
                .with_header(header("Access-Control-Max-Age", "3600"));
        }
        let _ = req.respond(res);
    }

    fn json(&self, req: Request, status: u16, value: &impl serde::Serialize) {
        let body = serde_json::to_vec(value).expect("serializable");
        self.respond(req, status, "application/json", body);
    }

    fn handle(&self, mut req: Request) {
        let path = req.url().split('?').next().unwrap_or("/").to_string();
        match (req.method(), path.as_str()) {
            (Method::Options, _) => self.respond(req, 204, "text/plain", Vec::new()),
            (Method::Get, "/api/health") => self.json(
                req,
                200,
                &Health {
                    rustc: self.rustc.clone(),
                },
            ),
            (Method::Post, "/api/run") => {
                let mut body = Vec::new();
                let too_big = req.body_length().is_some_and(|n| n > MAX_BODY)
                    || Read::read_to_end(
                        &mut Read::take(req.as_reader(), MAX_BODY as u64 + 1),
                        &mut body,
                    )
                    .is_err()
                    || body.len() > MAX_BODY;
                if too_big {
                    return self.respond(req, 413, "text/plain", b"code too large".to_vec());
                }
                let Ok(wire) = serde_json::from_slice::<WireRequest>(&body) else {
                    return self.respond(
                        req,
                        400,
                        "text/plain",
                        b"expected {\"source\": ...}".to_vec(),
                    );
                };
                if let Some(why) = wire.problem() {
                    return self.respond(req, 400, "text/plain", why.into_bytes());
                }
                // Claim a job slot, or tell the client to retry.
                if self.active.fetch_add(1, Ordering::SeqCst) >= self.cfg.jobs {
                    self.active.fetch_sub(1, Ordering::SeqCst);
                    return self.respond(req, 503, "text/plain", b"busy".to_vec());
                }
                let t = Instant::now();
                let outcome: RunOutcome = run_blocking(&wire.into_request());
                self.active.fetch_sub(1, Ordering::SeqCst);
                eprintln!(
                    "run: {:>5} ms  compiled={} success={} timed_out={} internal={}",
                    t.elapsed().as_millis(),
                    outcome.compiled,
                    outcome.run_success,
                    outcome.timed_out,
                    outcome.internal_error.is_some()
                );
                self.json(req, 200, &outcome);
            }
            (Method::Get | Method::Head, p) if self.cfg.web.is_some() => self.serve_file(req, p),
            _ => self.respond(req, 404, "text/plain", b"not found".to_vec()),
        }
    }

    fn serve_file(&self, req: Request, url_path: &str) {
        let root = self.cfg.web.as_ref().expect("checked by caller");
        let rel = url_path.trim_start_matches('/');
        let rel = if rel.is_empty() { "index.html" } else { rel };
        // Only plain path segments: no `..`, no absolute paths.
        let safe = Path::new(rel)
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
        let file = root.join(rel);
        match fs::read(&file) {
            Ok(bytes) if safe => {
                let ct = match file.extension().and_then(|e| e.to_str()) {
                    Some("html") => "text/html; charset=utf-8",
                    Some("js") => "text/javascript; charset=utf-8",
                    Some("wasm") => "application/wasm",
                    Some("css") => "text/css; charset=utf-8",
                    Some("png") => "image/png",
                    Some("svg") => "image/svg+xml",
                    _ => "application/octet-stream",
                };
                self.respond(req, 200, ct, bytes);
            }
            _ => self.respond(req, 404, "text/plain", b"not found".to_vec()),
        }
    }
}

fn main() {
    let cfg = parse_args();
    let rustc = rustc_version();
    match &rustc {
        Some(v) => eprintln!("tlor-server: using {v}"),
        None => eprintln!("tlor-server: WARNING: rustc not found; every run will fail"),
    }
    let server = Server::http(&cfg.addr).unwrap_or_else(|e| {
        eprintln!("tlor-server: can't listen on {}: {e}", cfg.addr);
        std::process::exit(1)
    });
    eprintln!(
        "tlor-server: listening on http://{}  (jobs={}, web={}, cors={})",
        cfg.addr,
        cfg.jobs,
        cfg.web
            .as_ref()
            .map_or("off".into(), |p| p.display().to_string()),
        cfg.allow_origin.as_deref().unwrap_or("same-origin")
    );
    let app = Arc::new(App {
        cfg,
        rustc,
        active: AtomicUsize::new(0),
    });
    for req in server.incoming_requests() {
        let app = Arc::clone(&app);
        // A thread per request: compiles block for seconds; `--jobs` caps them.
        std::thread::spawn(move || app.handle(req));
    }
}
