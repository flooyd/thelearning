#!/usr/bin/env bash
# Screenshot the web build in headless Firefox (verify-game skill).
#
#   scripts/webshot/shot.sh OUT.png ["query"] [seconds]
#   e.g. scripts/webshot/shot.sh /tmp/t.png "scene=terminal-error&hints=1" 8
#
# Needs: dist/ built (scripts/build-web.sh) and tlor-server serving it on
# :8787 (cargo run -p tlor_server -- --web dist). In ?capture= mode
# web/index.html keeps the WebGL buffer and POSTs the canvas as a PNG to a
# one-shot receiver (capture.py) on :8789. Firefox's own --screenshot can't
# see WebGL canvases, which is why this exists.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
OUT=$1; Q=${2:-}; SECS=${3:-5}
GAME=${TLOR_WEB_URL:-http://127.0.0.1:8787/}
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
rm -f "$OUT"
python3 -I "$HERE/capture.py" 8789 "$OUT" & CAP=$!
printf 'user_pref("devtools.console.stdout.content", true);\nuser_pref("media.autoplay.default", 0);\n' > "$TMP/user.js"
URL="${GAME}?capture=http%3A%2F%2F127.0.0.1%3A8789%2F&capture_after=$SECS${Q:+&$Q}"
timeout $((SECS + 30)) firefox --headless --no-remote --profile "$TMP" --window-size=1280,720 "$URL" > "$TMP/console.log" 2>&1 & FF=$!
for _ in $(seq 1 $((SECS * 4 + 80))); do [ -s "$OUT" ] && break; sleep 0.25; done
kill $FF $CAP 2>/dev/null; wait 2>/dev/null
if [ -s "$OUT" ]; then
    echo "saved $OUT"
else
    echo "no capture; browser console:" >&2
    grep -iv "XPI\|addons" "$TMP/console.log" | tail -20 >&2
    exit 1
fi
