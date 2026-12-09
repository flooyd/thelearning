#!/usr/bin/env bash
# Build the web version into dist/ (wasm + macroquad's JS bundle + our plugin).
# Serve it with the compile server:   cargo run -p tlor_server -- --web dist
# then open http://127.0.0.1:8787    (details: docs/WEB.md)
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
OUT="${1:-dist}"

rustup target list --installed | grep -q wasm32-unknown-unknown \
    || rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown

# macroquad's JS must match the macroquad version we linked, so take it from
# the exact crate cargo resolved rather than vendoring a copy.
MQ_TOML=$(cargo metadata --format-version 1 \
    | grep -o '"manifest_path":"[^"]*/macroquad-[0-9][^"/]*/Cargo.toml"' | head -1 | cut -d'"' -f4)
[ -n "$MQ_TOML" ] || { echo "could not locate the macroquad crate" >&2; exit 1; }

rm -rf "$OUT"
mkdir -p "$OUT"
cp target/wasm32-unknown-unknown/release/the_learning_of_rust.wasm "$OUT/"
cp "$(dirname "$MQ_TOML")/js/mq_js_bundle.js" "$OUT/"
cp web/index.html web/tlor.js "$OUT/"
echo "web build: $OUT/ ($(du -sh "$OUT" | cut -f1))"
