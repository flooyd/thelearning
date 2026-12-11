# The web build

The game runs in a browser as WebAssembly. Everything works the same as on
desktop except **compiling**: a browser can't run `rustc`, so the web build
sends the player's code to **`tlor-server`** (`crates/tlor_server`), which
compiles and runs it with the same runner the desktop game uses
(`crates/tlor_compiler`) and sends back the same structured result.

```
browser (wasm game) ── POST /api/run {source, tests} ──▶ tlor-server ──▶ rustc + run (timeouts)
                    ◀── RunOutcome JSON (diagnostics, stdout, tests) ──
```

## Build and run locally

```sh
scripts/build-web.sh                         # → dist/ (wasm + JS, ~1.6 MB)
cargo run -p tlor_server -- --web dist       # serves dist/ AND the API
# open http://127.0.0.1:8787
```

One process serves both the page and the API, so they're the same origin
and no CORS setup is needed.

### Serving the page somewhere else (CDN, GitHub Pages…)

Point the game at the server and let that origin call the API:

```sh
tlor-server --addr 0.0.0.0:8787 --allow-origin https://you.github.io
```

and in `index.html` set `window.TLOR_CONFIG = { server: "https://api.example.com" }`
(or pass `?server=https://api.example.com` in the URL).

## Saves

Same JSON format as desktop (`src/save.rs`), stored in the browser's
`localStorage` under `tlor-save` (per site). Clearing site data deletes it.
Desktop keeps it in `~/.local/share/the-learning-of-rust/tlor-save.json`
(Linux), `%APPDATA%\the-learning-of-rust\` (Windows) or
`~/Library/Application Support/the-learning-of-rust/` (macOS).

## Configuration (`platform::config`)

| Key | Desktop | Web | Meaning |
|---|---|---|---|
| `server` | n/a | `?server=` / `TLOR_CONFIG.server` | compile server base URL ("" = same origin) |
| `scene`, `hints` | `TLOR_SCENE`, `TLOR_HINTS` | `?scene=`, `?hints=` | dev hooks (see `src/main.rs`) |
| `save` / `no_save` | `TLOR_SAVE` / `TLOR_NO_SAVE` | `?save=1` | force saving on / off |
| `mute` | `TLOR_MUTE` | `?mute=1` | no audio |
| `data_dir` | `TLOR_DATA_DIR` | n/a | where the desktop save lives |

## How the web build differs (code map)

| Concern | Desktop | Web |
|---|---|---|
| Compiling | `CompileJob` thread → local rustc | `CompileJob` → HTTP to tlor-server |
| Compiler status | `rustc --version` at startup | `GET /api/health` (title shows "connecting…") |
| Music render | background thread | `music::Renderer`, a few bars per frame (6 ms budget) |
| Storage, config, HTTP | `platform/native.rs` | `platform/web.rs` ↔ `web/tlor.js` (miniquad plugin) |
| Content files | embedded (`build.rs`) | embedded (`build.rs`) |
| Quit | ESC quits | ESC returns to the title (tabs can't quit) |

Gotchas found while porting:

- Newer `rust-lld` rejects undefined symbols, but every JS function is an
  import: `.cargo/config.toml` passes `--allow-undefined` for wasm32.
- WebGL canvases are composited with the page using the framebuffer's
  **alpha**, which translucent draws lower. `view::end_frame` rewrites alpha
  to 1 with a blend-only pass. Never use a colour write mask for that:
  `glClear` honours the mask, so the next frame wouldn't clear RGB.
- `eprintln!` goes nowhere in the browser; use `macroquad::logging::info!`
  (shows in the browser console).
- `std::thread`, `std::process`, `std::fs` and `std::time::Instant` don't
  work on `wasm32-unknown-unknown`. Keep them behind
  `#[cfg(not(target_arch = "wasm32"))]`, and check with
  `cargo build --target wasm32-unknown-unknown`.
- F1–F10 are captured by miniquad (F5 won't reload the page), but browser
  shortcuts like Ctrl+W/Ctrl+T can't be intercepted.

## Security

`tlor-server` runs **arbitrary code from anyone who can reach it**. Its own
limits stop accidents, not attackers:

- request body ≤ 256 KiB (player code, tests, support code and stdin
  together), at most 32 command-line args, none containing NUL; `--jobs` concurrent compiles (more get HTTP 503)
- rustc 30 s and program 5 s timeouts (killed on expiry); output capped at 64 KiB
- a fresh temp dir per run, deleted afterwards

Before exposing it beyond localhost:

1. Run it in a container or VM with **nothing worth stealing**: no secrets,
   no mounted volumes, non-root (the Dockerfile does this), read-only root
   filesystem, memory, CPU and process limits (see the `docker run` line in
   the `Dockerfile`).
2. **Block outbound network** from that container (an internal Docker
   network behind a reverse proxy, or firewall egress rules), or player code
   can reach the internet and your LAN.
3. Put it behind a reverse proxy with TLS and per-IP **rate limiting**; the
   server has no accounts or rate limits of its own.
4. Prefer a host that exists only for this.

Not done yet (good next steps if this goes public): a per-run sandbox
(e.g. `bubblewrap`/`nsjail` with no network and an rlimit on memory), and
per-IP rate limiting inside the server.
