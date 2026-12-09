//! Desktop implementation of [`crate::platform`].

use std::path::PathBuf;

/// `TLOR_<KEY>` from the environment.
pub fn config(key: &str) -> Option<String> {
    std::env::var(format!("TLOR_{}", key.to_ascii_uppercase())).ok()
}

/// Where saves live: `$TLOR_DATA_DIR`, else the OS's per-user data dir.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(d) = config("data_dir") {
        return Some(PathBuf::from(d));
    }
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(windows) {
        env("APPDATA")?
    } else if cfg!(target_os = "macos") {
        env("HOME")?.join("Library/Application Support")
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))?
    };
    Some(base.join("the-learning-of-rust"))
}

fn key_path(key: &str) -> Option<PathBuf> {
    let safe: String = key
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    Some(data_dir()?.join(format!("{safe}.json")))
}

/// Open `url` in the default browser. Spawns the opener and returns at
/// once (never waits on it).
pub fn open_url(url: &str) -> Result<(), String> {
    use std::process::{Command, Stdio};
    let mut cmd = if cfg!(target_os = "windows") {
        let mut c = Command::new("cmd");
        c.args(["/C", "start", "", url]);
        c
    } else if cfg!(target_os = "macos") {
        let mut c = Command::new("open");
        c.arg(url);
        c
    } else {
        let mut c = Command::new("xdg-open");
        c.arg(url);
        c
    };
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
        .map_err(|e| format!("couldn't open a browser: {e}"))
}

pub fn storage_get(key: &str) -> Option<String> {
    std::fs::read_to_string(key_path(key)?).ok()
}

/// Write atomically (temp file + rename) so a crash never leaves half a save.
pub fn storage_set(key: &str, value: &str) -> Result<(), String> {
    let path = key_path(key).ok_or("no data directory (HOME/APPDATA unset)")?;
    let dir = path.parent().expect("key_path always has a parent");
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, value).map_err(|e| format!("{}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))
}
