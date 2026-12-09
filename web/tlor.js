// The Learning of Rust: browser services for the wasm build (miniquad plugin).
// Pairs with src/platform/web.rs; keep function names and `version` in sync.
//
//   localStorage    tlor_storage_get / tlor_storage_set   (the save file)
//   config          tlor_config_get: ?key=value in the URL, then window.TLOR_CONFIG
//   links           tlor_open_url: open the Rust Book in a new tab
//   fetch           tlor_http_send / _poll / _take_body / _free (compile server)
//
// Strings JS -> Rust: a call returns a byte length (or -1 for "none") and
// stashes the UTF-8 bytes; Rust then calls tlor_take_pending(dst) to copy them.
"use strict";
(function () {
    const enc = new TextEncoder();
    const dec = new TextDecoder();
    let pending = new Uint8Array(0);
    const requests = new Map();
    let nextId = 1;

    function str(ptr, len) {
        // `wasm_memory` is the global set by miniquad's gl.js.
        return dec.decode(new Uint8Array(wasm_memory.buffer, ptr, len));
    }
    function stash(s) {
        pending = enc.encode(s);
        return pending.length;
    }

    function register(importObject) {
        const env = importObject.env;

        env.tlor_take_pending = function (dst) {
            new Uint8Array(wasm_memory.buffer, dst, pending.length).set(pending);
            pending = new Uint8Array(0);
        };

        env.tlor_config_get = function (kp, kl) {
            const key = str(kp, kl);
            const q = new URLSearchParams(window.location.search).get(key);
            if (q !== null) return stash(q);
            const c = window.TLOR_CONFIG && window.TLOR_CONFIG[key];
            return c === undefined || c === null ? -1 : stash(String(c));
        };

        env.tlor_open_url = function (up, ul) {
            const url = str(up, ul);
            // Only ever the Book; never navigate anywhere else from content.
            if (!url.startsWith("https://doc.rust-lang.org/")) return 0;
            // Not the "noopener" feature: with it, window.open always returns
            // null and a blocked popup can't be told apart. Cut the link by hand.
            const w = window.open(url, "_blank");
            if (!w) return 0;
            w.opener = null;
            return 1;
        };

        env.tlor_storage_get = function (kp, kl) {
            try {
                const v = window.localStorage.getItem(str(kp, kl));
                return v === null ? -1 : stash(v);
            } catch (e) {
                console.warn("tlor: localStorage unavailable", e);
                return -1;
            }
        };

        env.tlor_storage_set = function (kp, kl, vp, vl) {
            try {
                window.localStorage.setItem(str(kp, kl), str(vp, vl));
                return 1;
            } catch (e) {
                console.warn("tlor: could not save", e);
                return 0;
            }
        };

        env.tlor_http_send = function (mp, ml, up, ul, bp, bl) {
            const id = nextId++;
            const r = { done: false, status: 0, body: "" };
            requests.set(id, r);
            const init = { method: str(mp, ml) };
            if (bl > 0) {
                init.body = str(bp, bl);
                init.headers = { "Content-Type": "application/json" };
            }
            fetch(str(up, ul), init)
                .then((res) => res.text().then((t) => {
                    r.status = res.status;
                    r.body = t;
                    r.done = true;
                }))
                .catch((e) => {
                    r.status = 0;
                    r.body = String(e);
                    r.done = true;
                });
            return id;
        };

        env.tlor_http_poll = function (id) {
            const r = requests.get(id);
            return r && r.done ? r.status : -1;
        };

        env.tlor_http_take_body = function (id) {
            const r = requests.get(id);
            return r ? stash(r.body) : -1;
        };

        env.tlor_http_free = function (id) {
            requests.delete(id);
        };
    }

    miniquad_add_plugin({ register_plugin: register, name: "tlor", version: 1 });
})();
