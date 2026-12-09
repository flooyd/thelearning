//! Everything that differs between desktop and the browser, behind one API:
//!
//! - [`config`]: dev/deploy settings. Desktop: env var `TLOR_<KEY>`
//!   (`config("scene")` reads `TLOR_SCENE`). Web: URL query `?scene=…`, then
//!   `window.TLOR_CONFIG.scene` from `index.html`.
//! - [`storage_get`] / [`storage_set`]: small persistent strings (the save).
//!   Desktop: one file per key in the platform data dir. Web: `localStorage`.
//! - `HttpRequest` (web only): non-blocking `fetch`, polled each frame.
//! - [`open_url`]: the Rust Book in the browser (desktop: the system's
//!   opener; web: a new tab).
//!
//! The web half talks to `web/tlor.js`, a miniquad JS plugin; keep the two in
//! sync (function names and the `version`).

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::*;

/// Running in a browser?
pub const IS_WEB: bool = cfg!(target_arch = "wasm32");

/// True if `config(key)` is set to anything but "", "0", "false" or "off".
pub fn flag(key: &str) -> bool {
    config(key).is_some_and(|v| !matches!(v.trim(), "" | "0" | "false" | "off"))
}
