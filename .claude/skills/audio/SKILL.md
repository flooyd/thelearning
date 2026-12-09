---
name: audio
description: Use when creating or changing music or sound effects for The Learning of Rust (src/audio/), such as composing a new track or section, adding an Sfx, rebalancing the mix, or hooking sounds to game events. Covers the synth toolkit, the composition format, mixing targets and how to check audio objectively without listening.
---

# Audio

All audio is **synthesized in code**. There are no audio files.

| File | Role |
|---|---|
| `src/audio/synth.rs` | DSP toolkit (pure): `Osc` (polyBLEP saw/pulse, sine, triangle), `Svf` (lp/bp/hp), `ad`, `adsr`, `pan_gains`, `Noise` (deterministic), `wav_bytes`, `normalize` |
| `src/audio/music.rs` | The songs (`Song::Explore`, `Song::Boss`): `parts(bar)` / `boss_parts(bar)` arrangement tables, chord progressions, lead phrases, shared instrument voices, ping-pong delay, `render(song, bars)` |
| `src/audio/sfx.rs` | The `Sfx` enum and `render(sfx, variant)` |
| `src/audio/mod.rs` | Runtime: `init().await`, `poll().await` (starts the music when its thread finishes), `play(Sfx)`, `toggle_music()` |
| `examples/export_audio.rs` | Writes every sound to WAV and prints the analysis |

## You can't listen, so measure

```sh
export PATH=$HOME/.cargo/bin:$PATH
cargo run -q --example export_audio -- <scratchpad>/audio
```

Targets, for the current track at the last check:

| Metric | Target | Current |
|---|---|---|
| Render time (dev) | < 3 s (it's on a thread, but music starts late if slow) | 1.5 s |
| Full sections (groove/theme/drop) RMS | -12 … -8 dBFS | ≈ -9.8 |
| Quiet sections (intro/breakdown) RMS | 8–12 dB under full | ≈ -19.5 |
| Samples near full scale | ≈ 0 | 4 |
| L/R correlation | 0.85–0.97 (1.0 = mono) | 0.96 |
| Loop seam jump | ≤ typical sample step | 0.004 vs 0.066 |
| SFX peaks | all normalized to 0.8; loudness set by `play()` volume | ✓ |

Also offer the user the WAV paths so they can listen for themselves. Ask
them about feel ("too busy?", "lead too loud?"), because numbers can't
judge taste.

## Music conventions

- Timing is in **bars and 16th steps** (`BAR`, `STEP`, 120 BPM). Phrases
  are `&[(start_step, len_steps, midi)]` over 4 bars (64 steps).
- **The arrangement lives in one place:** the `parts(bar)` match. To change
  structure, edit that table and the section table in the module doc.
- **Two songs, one toolkit:** tempo and length come from `Song` (`bar()`,
  `step()`, `bars()`); never use the `BAR`/`STEP` consts in shared code.
  Scenes pick a song with `audio::set_song` (main loop, from
  `Scene::song`); `poll` crossfades and restarts the new one from bar 0.
  `export_audio` analyzes both.
- **Stay in key:** A minor (Explore); D minor with an A-major V (Boss,
  tested by `boss_lead_fits_the_chords`). Write melody notes as chord tones on strong
  beats; check them against `PROG_A`/`PROG_B`.
- **Seamless loop:** the outro must thin out to what the intro starts with
  (pad + arp). `render(song, 0..song.bars())` wraps the tail onto the start.
- **Sidechain:** sustained parts multiply by `m.duck(t, depth)`. New
  sustained voices should duck too, or the kick gets muddy.
- **Determinism:** randomness only from `Noise::new(seed)`. Same song every
  run.
- **Performance:** voices render only their own note span. Avoid
  per-sample allocation, and keep a full render under about 3 s in dev
  (`[profile.dev] opt-level = 1`).
- **A new track:** add `music2.rs` (or parametrize `render`), and add a
  `play_music(Track)` API in `mod.rs` that crossfades or stops the old
  `Sound`. Keep sounds leaked (see below).

## SFX conventions

- Add a variant to `Sfx` **and** to `Sfx::ALL`; give it `variants() > 1`
  if repetition would get annoying (typing has 5).
- Keep effects short (< 1.2 s) and end them with the built-in fade. Every
  effect is normalized to 0.8, so set loudness in `play()`'s volume match.
- **Hook sounds at the event source,** not in `draw`. The editor plays at
  most one key sound per frame.
- Sound language: rising = opening or good, falling = closing, saw buzz =
  compiler error, soft two-tone = wrong answer, bells = hints and success.

## Runtime gotchas

- A `Sound` dropped at process exit segfaults, the same as fonts. The
  `Audio` struct is leaked on purpose. Don't store `Sound`s in scenes.
- `load_sound_from_bytes` is `async` and decodes WAV through quad-snd and
  audrey. Anything that isn't 44.1 kHz gets nearest-neighbor resampled, so
  always render at `synth::SR`.
- `TLOR_SCREENSHOT` runs load all audio at **volume 0**.
  `TLOR_WAIT_MUSIC=1` makes the screenshot wait until the music is playing,
  which is a cheap end-to-end check. `TLOR_MUTE=1` skips audio entirely.
- Unit tests cover the synth math, a one-bar render of the drop (bounded,
  finite, audible) and every SFX. Run `cargo test audio`.
