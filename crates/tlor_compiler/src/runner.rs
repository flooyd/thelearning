//! Blocking compile + run with the local `rustc`. Call from a worker thread
//! (the game's `CompileJob`) or a server request handler, never a frame loop.

use super::{RunOutcome, RunRequest, diagnostics};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

const EDITION: &str = "2024";
/// Name of the module hidden tests are wrapped in. Puzzle tests can `use super::*`.
pub const HIDDEN_TESTS_MOD: &str = "__hidden_tests";

/// Locate `rustc`: `$TLOR_RUSTC`, then `PATH`, then `~/.cargo/bin/rustc`.
fn rustc_path() -> PathBuf {
    if let Ok(p) = std::env::var("TLOR_RUSTC") {
        return PathBuf::from(p);
    }
    if Command::new("rustc")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok()
    {
        return PathBuf::from("rustc");
    }
    if let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) {
        let p = Path::new(&home).join(".cargo/bin/rustc");
        if p.exists() {
            return p;
        }
    }
    PathBuf::from("rustc")
}

/// `Some("rustc 1.x.y ...")` if a usable compiler is installed.
pub fn rustc_version() -> Option<String> {
    let out = Command::new(rustc_path()).arg("--version").output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Build the final source file: player code, then (optionally) support
/// code, then hidden tests. Player code stays first so error lines match
/// the editor.
fn assemble(req: &RunRequest) -> String {
    let mut src = req.source.clone();
    if let Some(support) = &req.support {
        if !src.ends_with('\n') {
            src.push('\n');
        }
        src.push_str(&format!("\n// --- support ---\n{support}\n"));
    }
    if let Some(tests) = &req.tests {
        if !src.ends_with('\n') {
            src.push('\n');
        }
        src.push_str(&format!(
            "\n#[cfg(test)]\n#[allow(unused_imports)]\nmod {HIDDEN_TESTS_MOD} {{\n    use super::*;\n{tests}\n}}\n"
        ));
    }
    src
}

/// Wait for `child` up to `timeout`; kill it if it runs too long.
/// Returns `None` on timeout.
fn wait_with_timeout(child: &mut Child, timeout: Duration) -> std::io::Result<Option<ExitStatus>> {
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Spawn `cmd` with stdout/stderr redirected to files in `dir` (and stdin
/// read from one, if given), wait with timeout.
fn run_to_files(
    mut cmd: Command,
    dir: &Path,
    tag: &str,
    timeout: Duration,
    stdin: Option<&str>,
) -> std::io::Result<(Option<ExitStatus>, String, String)> {
    let out_p = dir.join(format!("{tag}.stdout"));
    let err_p = dir.join(format!("{tag}.stderr"));
    let input = match stdin {
        Some(text) => {
            let in_p = dir.join(format!("{tag}.stdin"));
            fs::write(&in_p, text)?;
            Stdio::from(File::open(&in_p)?)
        }
        None => Stdio::null(),
    };
    let mut child = cmd
        .current_dir(dir)
        .stdin(input)
        .stdout(File::create(&out_p)?)
        .stderr(File::create(&err_p)?)
        .spawn()?;
    let status = wait_with_timeout(&mut child, timeout)?;
    // Cap what we read back so a print loop can't eat all memory.
    let read = |p: &Path| -> String {
        let bytes = fs::read(p).unwrap_or_default();
        let cut = bytes.len().min(64 * 1024);
        String::from_utf8_lossy(&bytes[..cut]).into_owned()
    };
    Ok((status, read(&out_p), read(&err_p)))
}

pub fn run_blocking(req: &RunRequest) -> RunOutcome {
    match run_inner(req) {
        Ok(o) => o,
        Err(e) => RunOutcome {
            internal_error: Some(e.to_string()),
            ..Default::default()
        },
    }
}

fn run_inner(req: &RunRequest) -> std::io::Result<RunOutcome> {
    let mut outcome = RunOutcome::default();
    let dir = tempfile::Builder::new().prefix("tlor-").tempdir()?;
    let src_path = dir.path().join("main.rs");
    fs::write(&src_path, assemble(req))?;
    let bin = dir.path().join(if cfg!(windows) {
        "player.exe"
    } else {
        "player"
    });

    let mut rustc = Command::new(rustc_path());
    rustc
        .arg("--edition")
        .arg(EDITION)
        .arg("--error-format=json")
        .arg("--crate-name")
        .arg("player")
        .arg("-o")
        .arg(&bin)
        .arg("main.rs"); // relative to the temp dir: errors show `main.rs:3:5`, not a temp path
    if req.tests.is_some() {
        rustc.arg("--test");
    }

    let (status, _out, err) =
        match run_to_files(rustc, dir.path(), "rustc", req.compile_timeout, None) {
            Ok(r) => r,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                outcome.internal_error =
                    Some("`rustc` not found. Install Rust from https://rustup.rs".into());
                return Ok(outcome);
            }
            Err(e) => return Err(e),
        };
    let player_lines = req.source.lines().count().max(1);
    outcome.diagnostics = diagnostics::parse(&err, player_lines);
    let Some(status) = status else {
        outcome.timed_out = true;
        return Ok(outcome);
    };
    outcome.compiled = status.success();
    if !outcome.compiled {
        return Ok(outcome);
    }

    let mut run = Command::new(&bin);
    if req.tests.is_some() {
        run.arg("--test-threads=1");
    } else {
        run.args(&req.args);
    }
    let (status, out, err) = run_to_files(
        run,
        dir.path(),
        "run",
        req.run_timeout,
        req.stdin.as_deref(),
    )?;
    outcome.stdout = out;
    outcome.stderr = err;
    match status {
        None => outcome.timed_out = true,
        Some(s) => outcome.run_success = s.success(),
    }
    if req.tests.is_some() {
        outcome.tests = parse_test_lines(&outcome.stdout);
    }
    Ok(outcome)
}

/// Parse libtest lines like `test __hidden_tests::adds ... ok`.
fn parse_test_lines(stdout: &str) -> Vec<(String, bool)> {
    stdout
        .lines()
        .filter_map(|l| {
            let rest = l.strip_prefix("test ")?;
            let (name, result) = rest.rsplit_once(" ... ")?;
            let name = name
                .trim_start_matches(&format!("{HIDDEN_TESTS_MOD}::"))
                .to_string();
            Some((name, result.trim() == "ok"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_libtest_output() {
        let out =
            "running 2 tests\ntest __hidden_tests::a ... ok\ntest __hidden_tests::b ... FAILED\n";
        assert_eq!(
            parse_test_lines(out),
            vec![("a".into(), true), ("b".into(), false)]
        );
    }

    /// Needs a local `rustc`, like the content tests.
    #[test]
    fn stdin_args_and_support_reach_the_program() {
        let src = r#"
use std::io::Read;
fn main() {
    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input).unwrap();
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("{} {} {}", input.trim(), args.join(","), helper::secret());
}"#;
        let req = RunRequest::new(src)
            .with_stdin("hola\n")
            .with_args(["a b", "c"])
            .with_support("mod helper { pub fn secret() -> u32 { 7 } }");
        let o = run_blocking(&req);
        assert!(o.internal_error.is_none(), "{:?}", o.internal_error);
        assert!(o.compiled && o.run_success, "{:?}", o.diagnostics);
        assert_eq!(o.stdout.trim(), "hola a b,c 7");
        // No stdin: reading gets end-of-file at once, never blocks.
        let o = run_blocking(&RunRequest::new(src.replace("helper::secret()", "0")));
        assert_eq!(o.stdout, "  0\n");
    }

    #[test]
    fn support_errors_are_not_blamed_on_player_lines() {
        let o = run_blocking(
            &RunRequest::new("fn main() {}").with_support("fn broken() -> u32 { \"x\" }"),
        );
        assert!(!o.compiled);
        assert!(o.diagnostics.iter().all(|d| d.line.is_none()));
    }

    #[test]
    fn support_goes_between_player_code_and_tests() {
        let src = assemble(
            &RunRequest::new("fn main() {}")
                .with_support("mod rand {}")
                .with_tests("#[test] fn t() {}"),
        );
        let (p, s, t) = (
            src.find("fn main").unwrap(),
            src.find("mod rand").unwrap(),
            src.find("mod __hidden_tests").unwrap(),
        );
        assert!(p == 0 && p < s && s < t);
    }

    #[test]
    fn hidden_tests_come_after_player_code() {
        let src = assemble(&RunRequest::new("fn main() {}").with_tests("#[test] fn t() {}"));
        assert!(src.starts_with("fn main() {}\n"));
        assert!(src.contains("mod __hidden_tests"));
    }
}
