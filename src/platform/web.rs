//! Browser implementation of [`crate::platform`], backed by `web/tlor.js`.
//!
//! Strings go JS → Rust in two steps: a call returns a byte length (or -1)
//! and stashes the bytes; `tlor_take_pending` copies them into our buffer.
//! The game is single-threaded, so the stash can't be clobbered in between.

unsafe extern "C" {
    fn tlor_take_pending(dst: *mut u8);
    fn tlor_config_get(kp: *const u8, kl: usize) -> i32;
    fn tlor_storage_get(kp: *const u8, kl: usize) -> i32;
    fn tlor_storage_set(kp: *const u8, kl: usize, vp: *const u8, vl: usize) -> i32;
    fn tlor_open_url(up: *const u8, ul: usize) -> i32;
    fn tlor_http_send(
        mp: *const u8,
        ml: usize,
        up: *const u8,
        ul: usize,
        bp: *const u8,
        bl: usize,
    ) -> u32;
    fn tlor_http_poll(id: u32) -> i32;
    fn tlor_http_take_body(id: u32) -> i32;
    fn tlor_http_free(id: u32);
}

/// Checked by miniquad's plugin loader against `version` in `tlor.js`.
#[unsafe(no_mangle)]
pub extern "C" fn tlor_crate_version() -> u32 {
    1
}

fn take(len: i32) -> Option<String> {
    let len = usize::try_from(len).ok()?;
    let mut buf = vec![0u8; len];
    // SAFETY: JS writes exactly `len` bytes (what it just reported) into buf.
    unsafe { tlor_take_pending(buf.as_mut_ptr()) };
    String::from_utf8(buf).ok()
}

/// URL query `?key=…`, then `window.TLOR_CONFIG[key]`.
pub fn config(key: &str) -> Option<String> {
    let k = key.to_ascii_lowercase();
    // SAFETY: (ptr, len) of a live str; JS only reads it.
    take(unsafe { tlor_config_get(k.as_ptr(), k.len()) })
}

/// `window.open(url)` in a new tab. Called the frame after a key press, so
/// the page still has the user's activation; blocked popups report an error.
pub fn open_url(url: &str) -> Result<(), String> {
    // SAFETY: (ptr, len) of a live str; JS only reads it.
    let ok = unsafe { tlor_open_url(url.as_ptr(), url.len()) };
    if ok == 1 {
        Ok(())
    } else {
        Err("the browser blocked the new tab".into())
    }
}

/// `localStorage.getItem(key)`.
pub fn storage_get(key: &str) -> Option<String> {
    // SAFETY: as above.
    take(unsafe { tlor_storage_get(key.as_ptr(), key.len()) })
}

/// `localStorage.setItem(key, value)` (fails when storage is full/blocked).
pub fn storage_set(key: &str, value: &str) -> Result<(), String> {
    // SAFETY: as above.
    let ok = unsafe { tlor_storage_set(key.as_ptr(), key.len(), value.as_ptr(), value.len()) };
    if ok == 1 {
        Ok(())
    } else {
        Err("the browser refused to store the save (private mode or storage full?)".into())
    }
}

/// A finished HTTP request. `status` is 0 when the network request failed
/// (server down, CORS refused); `body` then holds the error text.
pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// An in-flight `fetch`. Poll it once per frame; freed on drop.
pub struct HttpRequest(u32);

impl HttpRequest {
    pub fn send(method: &str, url: &str, body: Option<&str>) -> Self {
        let b = body.unwrap_or("");
        // SAFETY: (ptr, len) pairs of live strs; JS copies them synchronously.
        Self(unsafe {
            tlor_http_send(
                method.as_ptr(),
                method.len(),
                url.as_ptr(),
                url.len(),
                b.as_ptr(),
                b.len(),
            )
        })
    }

    /// `Some` once the response (or a network error) has arrived.
    pub fn poll(&self) -> Option<HttpResponse> {
        // SAFETY: plain integer FFI.
        let status = unsafe { tlor_http_poll(self.0) };
        if status < 0 {
            return None;
        }
        // SAFETY: plain integer FFI; then `take` copies the stashed body.
        let body = take(unsafe { tlor_http_take_body(self.0) }).unwrap_or_default();
        Some(HttpResponse {
            status: status as u16,
            body,
        })
    }
}

impl Drop for HttpRequest {
    fn drop(&mut self) {
        // SAFETY: plain integer FFI.
        unsafe { tlor_http_free(self.0) }
    }
}
