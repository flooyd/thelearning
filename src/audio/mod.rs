//! Audio: everything is synthesized in code (no audio files).
//!
//! - [`synth`]: DSP building blocks (oscillators, filters, envelopes, WAV). Pure.
//! - [`music`]: the looping tracks (exploring and bosses, Rust and Spanish;
//!   the Spanish two are arranged in `fiesta` from [`voices`]). Desktop renders
//!   them on a background thread; the web build (no threads) renders a few
//!   bars per frame within a small time budget (`music::Renderer`). The
//!   explore track comes first; scenes pick one with [`set_song`] and
//!   `poll` crossfades.
//! - [`sfx`]: short effects, rendered at startup.
//!
//! Runtime API: `init().await` once, `poll().await` every frame, then
//! `play(Sfx::X)` from anywhere. `TLOR_MUTE=1` disables audio entirely;
//! `TLOR_SCREENSHOT` runs load everything but play at volume 0 (silent, but
//! the whole code path is exercised).

mod fiesta;
pub mod music;
pub mod sfx;
pub mod synth;
pub mod voices;

pub use music::Song;
pub use sfx::Sfx;

use macroquad::audio::{
    PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, channel};

/// Where the music render is happening.
enum MusicJob {
    /// Each finished song arrives as (song, WAV); the thread then exits.
    #[cfg(not(target_arch = "wasm32"))]
    Thread(Receiver<(Song, Vec<u8>)>),
    /// Rendered incrementally inside `poll` (web), one song after another.
    #[allow(dead_code)]
    Frames(Box<music::Renderer>),
}

/// Seconds for a track to fade in, and out, when the song changes.
const FADE_IN: f32 = 1.2;
const FADE_OUT: f32 = 0.9;

/// One rendered song and its place in the crossfade.
struct Track {
    sound: Sound,
    /// 0..1 crossfade gain.
    gain: f32,
    playing: bool,
}

/// Max milliseconds of music rendering per frame on the web.
#[cfg(target_arch = "wasm32")]
const RENDER_BUDGET_MS: f64 = 6.0;

pub const MUSIC_VOLUME: f32 = 0.42;

struct Audio {
    sfx: HashMap<(Sfx, u32), Sound>,
    tracks: HashMap<Song, Track>,
    /// The song the current scene wants.
    want: Song,
    /// Some track has played (later starts fade in).
    started: bool,
    music_job: Option<MusicJob>,
    music_on: bool,
    /// Global volume multiplier (0 for silent dev runs).
    master: f32,
    /// From the player's settings.
    music_vol: f32,
    sfx_vol: f32,
    typing: bool,
}

impl Audio {
    fn music_volume(&self) -> f32 {
        if self.music_on {
            MUSIC_VOLUME * self.music_vol * self.master
        } else {
            0.0
        }
    }
}

thread_local! {
    // Leaked like fonts: a `Sound` dropped at process exit (after the audio
    // context is gone) can crash.
    static AUDIO: Cell<Option<&'static RefCell<Audio>>> = const { Cell::new(None) };
}

fn with_audio(f: impl FnOnce(&mut Audio)) {
    if let Some(a) = AUDIO.with(Cell::get) {
        f(&mut a.borrow_mut());
    }
}

fn disabled() -> bool {
    crate::platform::flag("mute")
}

fn silent() -> bool {
    crate::platform::config("screenshot").is_some()
}

/// The explore track is still rendering/loading in the background.
pub fn music_pending() -> bool {
    AUDIO
        .with(Cell::get)
        .is_some_and(|a| !a.borrow().tracks.contains_key(&Song::Explore))
}

/// Ask for `song`; `poll` crossfades to it (it starts from its beginning).
/// Cheap: call it every frame.
pub fn set_song(song: Song) {
    with_audio(|a| a.want = song);
}

/// Render and load all SFX, and start rendering the music in the background.
pub async fn init() {
    if disabled() {
        return;
    }
    let mut sounds = HashMap::new();
    for s in Sfx::ALL {
        for v in 0..s.variants() {
            let wav = synth::wav_bytes(&sfx::render(s, v), 1);
            if let Ok(snd) = load_sound_from_bytes(&wav).await {
                sounds.insert((s, v), snd);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let job = {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            for song in Song::ALL {
                let samples = music::render(song, 0..song.bars());
                if tx.send((song, synth::wav_bytes(&samples, 2))).is_err() {
                    return;
                }
            }
        });
        MusicJob::Thread(rx)
    };
    #[cfg(target_arch = "wasm32")]
    let job = MusicJob::Frames(Box::new(music::Renderer::new(
        Song::Explore,
        0..Song::Explore.bars(),
    )));
    let audio = Audio {
        sfx: sounds,
        tracks: HashMap::new(),
        want: Song::Explore,
        started: false,
        music_job: Some(job),
        music_on: true,
        master: if silent() { 0.0 } else { 1.0 },
        music_vol: 1.0,
        sfx_vol: 1.0,
        typing: true,
    };
    AUDIO.with(|a| a.set(Some(Box::leak(Box::new(RefCell::new(audio))))));
}

/// Call every frame: loads songs as their renders finish, and crossfades
/// toward the wanted one.
pub async fn poll() {
    let Some(a) = AUDIO.with(Cell::get) else {
        return;
    };
    let ready = advance_music(&mut a.borrow_mut());
    if let Some((song, wav)) = ready
        && let Ok(sound) = load_sound_from_bytes(&wav).await
    {
        a.borrow_mut().tracks.insert(
            song,
            Track {
                sound,
                gain: 0.0,
                playing: false,
            },
        );
    }
    crossfade(
        &mut a.borrow_mut(),
        macroquad::time::get_frame_time().min(0.1),
    );
}

/// Move each track's gain toward 1 (wanted) or 0; start a track from its
/// beginning when it's wanted, stop it once silent. Until the wanted song
/// has rendered, whatever is playing carries on.
fn crossfade(a: &mut Audio, dt: f32) {
    let want = if a.tracks.contains_key(&a.want) {
        a.want
    } else {
        Song::Explore
    };
    let volume = a.music_volume();
    let started = &mut a.started;
    for (&song, t) in a.tracks.iter_mut() {
        let on = song == want;
        if on && !t.playing {
            play_sound(
                &t.sound,
                PlaySoundParams {
                    looped: true,
                    volume: 0.0,
                },
            );
            t.playing = true;
            // The explore track comes straight in at startup; switches fade.
            t.gain = if song == Song::Explore && !*started {
                1.0
            } else {
                0.0
            };
            *started = true;
        }
        t.gain = if on {
            (t.gain + dt / FADE_IN).min(1.0)
        } else {
            (t.gain - dt / FADE_OUT).max(0.0)
        };
        if t.playing && !on && t.gain <= 0.0 {
            stop_sound(&t.sound);
            t.playing = false;
        } else if t.playing {
            set_sound_volume(&t.sound, volume * t.gain * song.level());
        }
    }
}

/// Move the music render along; `Some((song, wav))` as each one finishes.
fn advance_music(a: &mut Audio) -> Option<(Song, Vec<u8>)> {
    match a.music_job.take()? {
        #[cfg(not(target_arch = "wasm32"))]
        MusicJob::Thread(rx) => match rx.try_recv() {
            Ok(done) => {
                a.music_job = Some(MusicJob::Thread(rx));
                Some(done)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                a.music_job = Some(MusicJob::Thread(rx));
                None
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => None,
        },
        MusicJob::Frames(mut r) => {
            #[cfg(target_arch = "wasm32")]
            {
                let start = macroquad::time::get_time();
                while (macroquad::time::get_time() - start) * 1000.0 < RENDER_BUDGET_MS {
                    if r.step() {
                        // ~150 ms in one frame (delay + normalize + WAV) on a
                        // typical laptop: acceptable, once per song.
                        return Some(finish_frames(a, *r));
                    }
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            if r.step() {
                return Some(finish_frames(a, *r));
            }
            a.music_job = Some(MusicJob::Frames(r));
            None
        }
    }
}

/// Finish a frame-by-frame render and queue the next song, if any.
fn finish_frames(a: &mut Audio, r: music::Renderer) -> (Song, Vec<u8>) {
    let song = r.song();
    if let Some(next) = Song::ALL.iter().skip_while(|s| **s != song).nth(1) {
        a.music_job = Some(MusicJob::Frames(Box::new(music::Renderer::new(
            *next,
            0..next.bars(),
        ))));
    }
    (song, synth::wav_bytes(&r.finish(), 2))
}

/// Play a sound effect (random variant where there are several).
pub fn play(s: Sfx) {
    with_audio(|a| {
        let key = matches!(s, Sfx::Key | Sfx::KeySpace | Sfx::KeyBack | Sfx::KeyEnter);
        if (key && !a.typing) || a.sfx_vol <= 0.0 {
            return;
        }
        let v = macroquad::rand::gen_range(0, s.variants());
        if let Some(snd) = a.sfx.get(&(s, v)) {
            let volume = match s {
                Sfx::Key | Sfx::KeySpace | Sfx::KeyBack | Sfx::KeyEnter => 0.22,
                Sfx::Snap => 0.35,
                Sfx::Hint | Sfx::TerminalClose => 0.45,
                Sfx::Accent | Sfx::CardFlip => 0.35,
                Sfx::Strum | Sfx::Casi | Sfx::Incorrecto => 0.5,
                Sfx::Fanfare | Sfx::Candy | Sfx::Coins => 0.6,
                Sfx::Clang | Sfx::Lid => 0.5,
                Sfx::LidOff => 0.55,
                // Sparse transients: rendered ~5 dB quieter than Clang.
                Sfx::Creak | Sfx::Tick => 0.75,
                Sfx::Bell => 0.42,
                Sfx::Alarm => 0.5,
                _ => 0.55,
            };
            play_sound(
                snd,
                PlaySoundParams {
                    looped: false,
                    volume: volume * a.sfx_vol * a.master,
                },
            );
        }
    });
}

/// Toggle background music; returns whether it's now on.
pub fn toggle_music() -> bool {
    let mut on = false;
    with_audio(|a| {
        a.music_on = !a.music_on;
        on = a.music_on;
        let v = a.music_volume();
        for (s, t) in a.tracks.iter().filter(|(_, t)| t.playing) {
            set_sound_volume(&t.sound, v * t.gain * s.level());
        }
    });
    on
}

/// Apply the player's settings (volumes, typing sounds) right away.
pub fn apply(s: &crate::settings::Settings) {
    with_audio(|a| {
        a.music_vol = s.music;
        a.sfx_vol = s.sfx;
        a.typing = s.typing_sounds;
        let v = a.music_volume();
        for (s, t) in a.tracks.iter().filter(|(_, t)| t.playing) {
            set_sound_volume(&t.sound, v * t.gain * s.level());
        }
    });
}
