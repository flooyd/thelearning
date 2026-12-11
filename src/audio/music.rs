//! The music, composed in code: two looping [`Song`]s that share one set of
//! instruments. Rendered offline into stereo buffers (`render`), on a
//! background thread at startup (a few bars per frame on the web).
//!
//! **"Rust Never Sleeps"** (`Song::Explore`): 120 BPM, A minor, 72 bars (2:24).
//!
//! Arrangement (bars):
//! | bars   | section   | parts                                              |
//! |--------|-----------|----------------------------------------------------|
//! | 0–8    | intro     | pad, arp opening up, hats from bar 4, riser        |
//! | 8–24   | groove    | + kick, clap, hats, bass                           |
//! | 24–40  | theme     | + lead melody (phrases A/B)                        |
//! | 40–48  | breakdown | new chords, no kick, lead C, clap roll + riser     |
//! | 48–64  | drop      | everything, 16th hats, lead C then A/B             |
//! | 64–72  | outro     | strips back to pad + arp so it loops into the intro |
//!
//! **"Borrowed Time"** (`Song::Boss`): 138 BPM, D minor with an A-major
//! dominant (the C♯ is the tension), 32 bars (0:56). No quiet intro: a boss
//! room is already a fight. Rolling 16th bass throughout.
//!
//! | bars   | section | parts                                            |
//! |--------|---------|--------------------------------------------------|
//! | 0–4    | pulse   | pad, rolling bass, arp opening up, hats, riser   |
//! | 4–16   | fight   | + kick, clap, 16th hats; lead A/B from bar 8      |
//! | 16–24  | dread   | Gm–Dm–B♭–A, no clap, lead C, wide arp             |
//! | 24–32  | fight   | everything, lead A/B, clap roll into the loop    |

use super::synth::*;
use std::ops::Range;

// The Spanish track's two songs ("La Hacienda", "¡Dale, Piñata!") live in
// `fiesta.rs`; they share this file's Mix, delay and loop rendering.

pub const BPM: f32 = 120.0;
pub const BEAT: f32 = 60.0 / BPM;
pub const STEP: f32 = BEAT / 4.0; // 16th note
pub const BAR: f32 = BEAT * 4.0;
pub const SONG_BARS: u32 = 72;
const BOSS_BPM: f32 = 138.0;
pub const BOSS_BARS: u32 = 32;

/// A looping track.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Song {
    /// "Rust Never Sleeps": exploring, the title, terminals.
    Explore,
    /// "Borrowed Time": a boss's room, until the boss falls.
    Boss,
    /// "La Hacienda": the Spanish track's rooms (and its title pick).
    Fiesta,
    /// "¡Dale, Piñata!": a Spanish boss's room.
    Pinata,
}

impl Song {
    /// Render order: the first song is what the title screen needs first.
    pub const ALL: [Song; 4] = [Song::Explore, Song::Fiesta, Song::Boss, Song::Pinata];

    pub fn title(self) -> &'static str {
        match self {
            Song::Explore => "Rust Never Sleeps",
            Song::Boss => "Borrowed Time",
            Song::Fiesta => "La Hacienda",
            Song::Pinata => "¡Dale, Piñata!",
        }
    }
    pub fn bpm(self) -> f32 {
        match self {
            Song::Explore => BPM,
            Song::Boss => BOSS_BPM,
            Song::Fiesta => 144.0,
            Song::Pinata => 176.0,
        }
    }
    pub fn beat(self) -> f32 {
        60.0 / self.bpm()
    }
    pub fn step(self) -> f32 {
        self.beat() / 4.0
    }
    /// Playback gain. The acoustic songs keep more dynamics (peaky plucks
    /// and hand drums), so they render ~3 dB quieter and play back louder.
    pub fn level(self) -> f32 {
        match self {
            Song::Explore | Song::Boss => 1.0,
            Song::Fiesta => 1.3,
            Song::Pinata => 1.4,
        }
    }
    /// The Spanish songs are in 3/4.
    pub fn beats_per_bar(self) -> u32 {
        if self.spanish() { 3 } else { 4 }
    }
    pub fn spanish(self) -> bool {
        matches!(self, Song::Fiesta | Song::Pinata)
    }
    pub fn bar(self) -> f32 {
        self.beat() * self.beats_per_bar() as f32
    }
    /// Length in bars (one loop).
    pub fn bars(self) -> u32 {
        match self {
            Song::Explore => SONG_BARS,
            Song::Boss => BOSS_BARS,
            Song::Fiesta => 64,
            Song::Pinata => 32,
        }
    }
    fn parts(self, bar: u32) -> Parts {
        match self {
            Song::Explore => parts(bar),
            Song::Boss => boss_parts(bar),
            Song::Fiesta | Song::Pinata => unreachable!("Spanish songs render in fiesta.rs"),
        }
    }
}
/// Extra render time for decays/echoes; wrapped onto the start for looping.
const TAIL: f32 = 4.0;

#[derive(Clone, Copy)]
struct Chord {
    bass: u8,
    tones: [u8; 3],
}

const AM: Chord = Chord {
    bass: 33,
    tones: [57, 60, 64],
};
const F: Chord = Chord {
    bass: 29,
    tones: [57, 60, 65],
};
const C: Chord = Chord {
    bass: 36,
    tones: [55, 60, 64],
};
const G: Chord = Chord {
    bass: 31,
    tones: [55, 59, 62],
};
const EM: Chord = Chord {
    bass: 28,
    tones: [55, 59, 64],
};

// Boss track chords (D minor).
const DM: Chord = Chord {
    bass: 26,
    tones: [57, 62, 65],
};
const BB: Chord = Chord {
    bass: 34,
    tones: [58, 62, 65],
};
const A_MAJ: Chord = Chord {
    bass: 33,
    tones: [57, 61, 64],
};
const GM: Chord = Chord {
    bass: 31,
    tones: [55, 58, 62],
};

const PROG_A: [Chord; 4] = [AM, F, C, G];
const BOSS_PROG_A: [Chord; 4] = [DM, BB, C, A_MAJ];
const BOSS_PROG_B: [Chord; 4] = [GM, DM, BB, A_MAJ];

/// Arp orders: indexes into the chord's tones over two octaves.
const ARP_WEAVE: [usize; 16] = [0, 2, 4, 5, 3, 1, 2, 4, 0, 2, 4, 5, 3, 4, 2, 1];
const ARP_CLIMB: [usize; 16] = [0, 1, 2, 3, 4, 5, 4, 3, 1, 2, 3, 4, 5, 4, 3, 2];
const PROG_B: [Chord; 4] = [F, G, EM, AM];

/// A melody: (start step, length in steps, midi note) over 4 bars (64 steps).
type Phrase = &'static [(u32, u32, u8)];

const LEAD_A: Phrase = &[
    (0, 6, 76),
    (6, 2, 74),
    (8, 4, 72),
    (12, 4, 69),
    (16, 6, 72),
    (22, 2, 74),
    (24, 8, 76),
    (32, 6, 79),
    (38, 2, 77),
    (40, 4, 76),
    (44, 4, 72),
    (48, 8, 74),
    (56, 4, 71),
    (60, 4, 74),
];
const LEAD_B: Phrase = &[
    (0, 4, 76),
    (4, 4, 81),
    (8, 8, 79),
    (16, 4, 77),
    (20, 4, 76),
    (24, 8, 72),
    (32, 4, 76),
    (36, 4, 79),
    (40, 4, 84),
    (44, 4, 83),
    (48, 12, 81),
];
const LEAD_C: Phrase = &[
    (0, 8, 72),
    (8, 4, 69),
    (12, 4, 72),
    (16, 8, 74),
    (24, 4, 71),
    (28, 4, 74),
    (32, 8, 76),
    (40, 4, 79),
    (44, 4, 76),
    (48, 16, 76),
];

// Boss leads: chord tones on the strong beats, C# (73) leading back to D.
const BOSS_A: Phrase = &[
    (0, 4, 74),
    (4, 4, 77),
    (8, 8, 81),
    (16, 6, 82),
    (22, 2, 81),
    (24, 8, 77),
    (32, 4, 79),
    (36, 4, 76),
    (40, 8, 72),
    (48, 6, 73),
    (54, 2, 76),
    (56, 8, 81),
];
const BOSS_B: Phrase = &[
    (0, 8, 81),
    (8, 4, 77),
    (12, 4, 74),
    (16, 4, 77),
    (20, 4, 82),
    (24, 8, 86),
    (32, 8, 84),
    (40, 4, 79),
    (44, 4, 76),
    (48, 16, 73),
];
const BOSS_C: Phrase = &[
    (0, 8, 79),
    (8, 4, 82),
    (12, 4, 86),
    (16, 8, 81),
    (24, 8, 77),
    (32, 4, 82),
    (36, 4, 86),
    (40, 8, 77),
    (48, 8, 76),
    (56, 8, 73),
];

/// What plays in a given bar.
struct Parts {
    chord: Chord,
    pad: bool,
    /// Arp filter cutoff in Hz; 0 = arp off.
    arp: f32,
    kick: bool,
    clap: bool,
    /// 0 = none, 1 = offbeat open hats, 2 = + 16th closed hats.
    hats: u8,
    bass: bool,
    /// Bass on every 16th (the boss track) instead of the syncopated line.
    rolling: bool,
    arp_order: &'static [usize; 16],
    /// Lead phrase and which of its 4 bars this is.
    lead: Option<(Phrase, u32)>,
    riser: bool,
    clap_roll: bool,
}

fn parts(bar: u32) -> Parts {
    let in4 = bar % 4;
    let ramp =
        |from: u32, to: u32, a: f32, b: f32| a + (b - a) * (bar - from) as f32 / (to - from) as f32;
    let prog = if (40..56).contains(&bar) {
        PROG_B
    } else {
        PROG_A
    };
    let mut p = Parts {
        chord: prog[in4 as usize],
        pad: true,
        arp: 3000.0,
        kick: false,
        clap: false,
        hats: 0,
        bass: false,
        rolling: false,
        arp_order: &ARP_WEAVE,
        lead: None,
        riser: false,
        clap_roll: false,
    };
    match bar {
        0..8 => {
            p.arp = ramp(0, 8, 500.0, 2600.0);
            p.hats = u8::from(bar >= 4);
            p.riser = bar == 7;
        }
        8..24 => {
            (p.kick, p.clap, p.hats, p.bass) = (true, true, 2, true);
        }
        24..40 => {
            (p.kick, p.clap, p.hats, p.bass) = (true, true, 2, true);
            p.lead = Some((
                if (bar / 4).is_multiple_of(2) {
                    LEAD_A
                } else {
                    LEAD_B
                },
                in4,
            ));
        }
        40..48 => {
            p.arp = ramp(40, 48, 900.0, 4200.0);
            p.hats = if bar >= 44 { 2 } else { 0 };
            p.lead = (bar >= 44).then_some((LEAD_C, in4));
            p.riser = bar == 47;
            p.clap_roll = bar == 47;
        }
        48..64 => {
            (p.kick, p.clap, p.hats, p.bass) = (true, true, 2, true);
            p.arp = 4200.0;
            let phrase = if bar < 56 {
                LEAD_C
            } else if bar < 60 {
                LEAD_A
            } else {
                LEAD_B
            };
            p.lead = Some((phrase, in4));
        }
        _ => {
            p.kick = bar < 68;
            p.bass = bar < 68;
            p.hats = if bar < 70 { 1 } else { 0 };
            p.arp = ramp(64, 72, 3000.0, 520.0);
        }
    }
    p
}

fn boss_parts(bar: u32) -> Parts {
    let in4 = bar % 4;
    let prog = if (16..24).contains(&bar) {
        BOSS_PROG_B
    } else {
        BOSS_PROG_A
    };
    let ab = |bar: u32| {
        if (bar / 4).is_multiple_of(2) {
            BOSS_A
        } else {
            BOSS_B
        }
    };
    let mut p = Parts {
        chord: prog[in4 as usize],
        pad: true,
        arp: 2800.0,
        kick: true,
        clap: true,
        hats: 2,
        bass: true,
        rolling: true,
        arp_order: &ARP_CLIMB,
        lead: None,
        riser: false,
        clap_roll: false,
    };
    match bar {
        0..4 => {
            (p.kick, p.clap, p.hats) = (false, false, 1);
            p.arp = 900.0 + 500.0 * bar as f32;
            p.riser = bar == 3;
        }
        4..16 => p.lead = (bar >= 8).then_some((ab(bar), in4)),
        16..24 => {
            (p.clap, p.hats) = (false, 1);
            p.arp = 4200.0;
            p.lead = Some((BOSS_C, in4));
        }
        _ => {
            p.arp = 3600.0;
            p.lead = Some((ab(bar), in4));
            p.clap_roll = bar == BOSS_BARS - 1;
        }
    }
    p
}

pub(super) struct Mix {
    /// Interleaved stereo.
    out: Vec<f32>,
    /// Mono send into the ping-pong delay.
    send: Vec<f32>,
    /// Absolute song time (s) of sample 0, for sidechain lookups.
    start_bar: u32,
    song: Song,
}

impl Mix {
    fn frames(&self) -> usize {
        self.send.len()
    }

    #[inline]
    pub(super) fn add(&mut self, i: usize, l: f32, r: f32, send: f32) {
        if i < self.send.len() {
            self.out[i * 2] += l;
            self.out[i * 2 + 1] += r;
            self.send[i] += send;
        }
    }

    /// Kick sidechain: how much sustained parts duck at local time `t`.
    fn duck(&self, t: f32, depth: f32) -> f32 {
        let song = self.song;
        if song.spanish() {
            return 1.0;
        }
        let bar = self.start_bar + (t / song.bar()) as u32;
        if !song.parts(bar % song.bars()).kick {
            return 1.0;
        }
        let ph = t % song.beat();
        1.0 - depth * (ph / 0.004).min(1.0) * (-ph / 0.11).exp()
    }
}

pub(super) fn idx(t: f32) -> usize {
    (t * SRF) as usize
}

fn kick(m: &mut Mix, t0: f32, vel: f32, n: &mut Noise) {
    let mut osc = Osc::default();
    let s0 = idx(t0);
    for k in 0..idx(0.45) {
        let t = k as f32 / SRF;
        let hz = 46.0 + 120.0 * (-t / 0.04).exp();
        let body = osc.sine(hz) * (-t / 0.3).exp() * (t / 0.001).min(1.0);
        let click = n.sample() * (-t / 0.003).exp() * 0.25;
        let v = soft_clip((body + click) * 1.6) * 0.62 * vel;
        m.add(s0 + k, v, v, 0.0);
    }
}

fn clap(m: &mut Mix, t0: f32, vel: f32, n: &mut Noise) {
    let (mut f, mut tone) = (Svf::default(), Osc::default());
    let s0 = idx(t0);
    for k in 0..idx(0.35) {
        let t = k as f32 / SRF;
        let bursts: f32 = [0.0, 0.011, 0.022]
            .iter()
            .map(|o| ad(t - o, 0.0005, 0.008))
            .sum::<f32>()
            + 0.8 * ad(t - 0.03, 0.001, 0.09);
        let x = f.bp(n.sample(), 1600.0, 1.3) * bursts * 1.6
            + tone.sine(195.0) * (-t / 0.05).exp() * 0.25;
        let v = x * 0.42 * vel;
        m.add(s0 + k, v, v, v * 0.15);
    }
}

fn hat(m: &mut Mix, t0: f32, open: bool, vel: f32, pan: f32, n: &mut Noise) {
    let mut f = Svf::default();
    let decay = if open { 0.16 } else { 0.03 };
    let s0 = idx(t0);
    let (gl, gr) = pan_gains(pan);
    for k in 0..idx(decay * 5.0) {
        let t = k as f32 / SRF;
        let v = f.hp(n.sample(), 7500.0, 0.8) * ad(t, 0.0008, decay) * 0.16 * vel;
        m.add(s0 + k, v * gl, v * gr, 0.0);
    }
}

fn bass(m: &mut Mix, t0: f32, len: f32, note: u8) {
    let (mut a, mut sub, mut f) = (Osc::default(), Osc::default(), Svf::default());
    let hz = midi_hz(note as f32);
    let s0 = idx(t0);
    for k in 0..idx(len + 0.08) {
        let t = k as f32 / SRF;
        let env = adsr(t, len, 0.003, 0.12, 0.7, 0.06);
        let cutoff = 160.0 + 1500.0 * (-t / 0.08).exp();
        let x = f.lp(a.saw(hz) * 0.7, cutoff, 2.2) + sub.sine(hz) * 0.55;
        let v = x * env * 0.34 * m.duck(t0 + t, 0.7);
        m.add(s0 + k, v, v, 0.0);
    }
}

fn arp(m: &mut Mix, t0: f32, note: u8, cutoff: f32, pan: f32, vel: f32) {
    let (mut o, mut o2, mut f) = (Osc::default(), Osc::with_phase(0.3), Svf::default());
    let hz = midi_hz(note as f32);
    let s0 = idx(t0);
    let (gl, gr) = pan_gains(pan);
    for k in 0..idx(0.45) {
        let t = k as f32 / SRF;
        let env = ad(t, 0.002, 0.12);
        let x = o.pulse(hz, 0.35) * 0.7 + o2.saw(hz * 2.003) * 0.2;
        let v =
            f.lp(x, cutoff * (0.35 + 0.65 * env), 1.6) * env * 0.15 * vel * m.duck(t0 + t, 0.45);
        m.add(s0 + k, v * gl, v * gr, v * 0.55);
    }
}

fn pad(m: &mut Mix, t0: f32, len: f32, tones: [u8; 3]) {
    const DETUNE: [f32; 3] = [-0.09, 0.0, 0.085];
    const PANS: [f32; 3] = [-0.75, 0.0, 0.75];
    let s0 = idx(t0);
    let rel = 0.9;
    let mut oscs: Vec<Osc> = (0..9)
        .map(|i| Osc::with_phase(i as f32 * 0.137 % 1.0))
        .collect();
    let (mut fl, mut fr) = (Svf::default(), Svf::default());
    let hz: Vec<f32> = tones
        .iter()
        .flat_map(|&n| DETUNE.map(|d| midi_hz(n as f32 + d)))
        .collect();
    let gains: Vec<(f32, f32)> = (0..9).map(|i| pan_gains(PANS[i % 3])).collect();
    for k in 0..idx(len + rel) {
        let t = k as f32 / SRF;
        let env = adsr(t, len, 0.35, 0.6, 0.75, rel);
        let (mut l, mut r) = (0.0, 0.0);
        for i in 0..9 {
            let s = oscs[i].saw(hz[i]);
            l += s * gains[i].0;
            r += s * gains[i].1;
        }
        let lfo = 1.0 + 0.35 * (TAU_F * 0.11 * (t0 + t)).sin();
        let cutoff = 1100.0 * lfo;
        let g = env * 0.075 * m.duck(t0 + t, 0.35);
        let (l, r) = (fl.lp(l, cutoff, 0.9) * g, fr.lp(r, cutoff, 0.9) * g);
        m.add(s0 + k, l, r, (l + r) * 0.12);
    }
}

const TAU_F: f32 = std::f32::consts::TAU;

fn lead(m: &mut Mix, t0: f32, len: f32, note: u8) {
    let (mut a, mut b, mut f) = (Osc::default(), Osc::with_phase(0.5), Svf::default());
    let s0 = idx(t0);
    let (gl, gr) = pan_gains(0.12);
    for k in 0..idx(len + 0.2) {
        let t = k as f32 / SRF;
        let vib = 0.16 * ((t - 0.18) / 0.2).clamp(0.0, 1.0) * (TAU_F * 5.5 * t).sin();
        let hz = midi_hz(note as f32 + vib);
        let env = adsr(t, len, 0.012, 0.25, 0.75, 0.16);
        let x = a.pulse(hz, 0.5) * 0.55 + b.saw(hz * 1.004) * 0.45;
        let v = f.lp(x, 2600.0 + 1400.0 * env, 1.2) * env * 0.15;
        m.add(s0 + k, v * gl, v * gr, v * 0.5);
    }
}

pub(super) fn riser(m: &mut Mix, t0: f32, len: f32, n: &mut Noise) {
    let mut f = Svf::default();
    let s0 = idx(t0);
    for k in 0..idx(len) {
        let t = k as f32 / SRF;
        let p = t / len;
        let x = f.bp(n.sample(), 300.0 * 20f32.powf(p), 2.0) * p * p * 0.3;
        let (gl, gr) = pan_gains((TAU_F * 2.0 * t).sin() * 0.6);
        m.add(s0 + k, x * gl, x * gr, x * 0.3);
    }
}

/// Ping-pong delay (dotted 8th) from the send bus into the stereo mix.
fn ping_pong(m: &mut Mix) {
    let d = idx(m.song.beat() * 0.75);
    let (mut rl, mut rr) = (vec![0.0f32; d], vec![0.0f32; d]);
    let (mut lp_l, mut lp_r) = (0.0f32, 0.0f32);
    let mut j = 0;
    for i in 0..m.frames() {
        let (out_l, out_r) = (rl[j], rr[j]);
        // Darken each repeat a little (one-pole lowpass in the loop).
        lp_l += (out_r - lp_l) * 0.35;
        lp_r += (out_l - lp_r) * 0.35;
        rl[j] = m.send[i] + lp_l * 0.42;
        rr[j] = lp_r * 0.42;
        j = (j + 1) % d;
        m.out[i * 2] += out_l * 0.5;
        m.out[i * 2 + 1] += out_r * 0.5;
    }
}

/// Render `bars` of `song` as interleaved stereo f32 at [`SR`], normalized.
/// Rendering the whole song (`0..song.bars()`) wraps the tail onto the
/// start so the result loops seamlessly.
pub fn render(song: Song, bars: Range<u32>) -> Vec<f32> {
    let mut r = Renderer::new(song, bars);
    while !r.step() {}
    r.finish()
}

/// A resumable render: [`Renderer::step`] renders one bar, so callers without
/// threads (the web build) can spread the work over many frames. Output is
/// identical to [`render`].
pub struct Renderer {
    bars: Range<u32>,
    next: u32,
    m: Mix,
    noise: Noise,
    human: Noise,
    song_frames: usize,
}

impl Renderer {
    pub fn new(song: Song, bars: Range<u32>) -> Self {
        let n_bars = bars.end - bars.start;
        let song_frames = idx(n_bars as f32 * song.bar());
        let frames = song_frames + idx(TAIL);
        Self {
            next: bars.start,
            m: Mix {
                out: vec![0.0; frames * 2],
                send: vec![0.0; frames],
                start_bar: bars.start,
                song,
            },
            noise: Noise::new(0x5EED_F155),
            human: Noise::new(42),
            song_frames,
            bars,
        }
    }

    pub fn song(&self) -> Song {
        self.m.song
    }

    /// Render the next bar. Returns true once every bar is done.
    pub fn step(&mut self) -> bool {
        if self.next >= self.bars.end {
            return true;
        }
        let bar = self.next;
        self.next += 1;
        let song = self.m.song;
        let (m, noise, human) = (&mut self.m, &mut self.noise, &mut self.human);
        let (bar_len, step) = (song.bar(), song.step());
        let tb = (bar - self.bars.start) as f32 * bar_len;
        if song.spanish() {
            super::fiesta::render_bar(m, song, bar, tb, noise, human);
            return self.next >= self.bars.end;
        }
        let p = song.parts(bar);
        let at = |s: u32| tb + s as f32 * step;

        if p.pad {
            pad(m, tb, bar_len, p.chord.tones);
        }
        if p.arp > 0.0 {
            let pool: Vec<u8> = (0..2)
                .flat_map(|o| p.chord.tones.map(|n| n + 12 * o + 12))
                .collect();
            for (s, &k) in p.arp_order.iter().enumerate() {
                let pan = if s % 2 == 0 { -0.6 } else { 0.6 };
                let vel = if s % 4 == 0 {
                    1.0
                } else {
                    0.75 + 0.1 * human.sample()
                };
                arp(m, at(s as u32), pool[k], p.arp, pan, vel);
            }
        }
        if p.kick {
            for s in [0, 4, 8, 12] {
                kick(m, at(s), 1.0, noise);
            }
        }
        if p.clap {
            clap(m, at(4), 1.0, noise);
            clap(m, at(12), 1.0, noise);
        }
        if p.clap_roll {
            for s in 0..16 {
                clap(m, at(s), 0.25 + 0.75 * s as f32 / 15.0, noise);
            }
        }
        if p.hats >= 1 {
            for s in [2, 6, 10, 14] {
                hat(m, at(s), true, 0.55, 0.45, noise);
            }
        }
        if p.hats >= 2 {
            for s in 0..16 {
                let vel = if s % 2 == 0 { 0.45 } else { 0.28 } + 0.08 * human.sample();
                hat(m, at(s), false, vel, -0.45, noise);
            }
        }
        if p.bass && p.rolling {
            for s in 0..16 {
                let oct = if s % 4 == 2 { 12 } else { 0 };
                bass(m, at(s), step * 0.8, p.chord.bass + oct);
            }
        } else if p.bass {
            const STEPS: [(u32, u8); 8] = [
                (0, 0),
                (2, 0),
                (3, 12),
                (6, 0),
                (8, 0),
                (10, 0),
                (11, 12),
                (14, 0),
            ];
            for (s, oct) in STEPS {
                bass(m, at(s), step * 1.5, p.chord.bass + oct);
            }
        }
        if let Some((phrase, part)) = p.lead {
            for &(start, len, note) in phrase.iter().filter(|n| n.0 / 16 == part) {
                lead(m, at(start % 16), len as f32 * step * 0.95, note);
            }
        }
        if p.riser {
            riser(m, tb, bar_len, noise);
        }
        self.next >= self.bars.end
    }

    /// Delay, loop wrap, clip and normalize. Call after `step` returned true.
    pub fn finish(self) -> Vec<f32> {
        let full = self.bars == (0..self.m.song.bars());
        let spanish = self.m.song.spanish();
        let mut m = self.m;
        let frames = m.frames();
        ping_pong(&mut m);
        let mut out = m.out;
        let song_frames = self.song_frames;
        if full {
            for i in 0..(frames - song_frames) * 2 {
                out[i] += out[song_frames * 2 + i];
            }
            out.truncate(song_frames * 2);
        }
        if spanish {
            // Acoustic plucks and hand drums are spiky: tame the peaks so
            // the songs sit as loud as the synth tracks.
            normalize(&mut out, 0.89);
            compress(&mut out, 0.35, 8.0);
        }
        for s in &mut out {
            *s = soft_clip(*s * 1.1);
        }
        normalize(&mut out, 0.89);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn song_length_is_2_24() {
        assert_eq!(SONG_BARS as f32 * BAR, 144.0);
    }

    #[test]
    fn excerpt_renders_clean_audio() {
        // The drop: every instrument is playing.
        let a = render(Song::Explore, 48..49);
        assert_eq!(a.len(), (idx(BAR) + idx(TAIL)) * 2);
        assert!(a.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let rms = (a.iter().map(|s| s * s).sum::<f32>() / a.len() as f32).sqrt();
        assert!(rms > 0.05, "too quiet: {rms}");
    }

    #[test]
    fn stepwise_render_matches_one_shot() {
        let one = render(Song::Explore, 46..50);
        let mut r = Renderer::new(Song::Explore, 46..50);
        let mut steps = 0;
        while !r.step() {
            steps += 1;
        }
        assert_eq!(steps, 3);
        assert_eq!(r.finish(), one);
    }

    #[test]
    fn every_lead_note_fits_its_phrase() {
        for phrase in [LEAD_A, LEAD_B, LEAD_C, BOSS_A, BOSS_B, BOSS_C] {
            for &(start, len, _) in phrase {
                assert!(start + len <= 64);
            }
        }
    }

    #[test]
    fn spanish_songs_are_waltzes_and_loud() {
        assert_eq!(Song::Fiesta.beats_per_bar(), 3);
        assert!((Song::Fiesta.bars() as f32 * Song::Fiesta.bar() - 80.0).abs() < 0.1);
        for (song, bar) in [(Song::Fiesta, 50), (Song::Pinata, 26)] {
            let a = render(song, bar..bar + 1);
            assert_eq!(a.len(), (idx(song.bar()) + idx(TAIL)) * 2);
            assert!(a.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
            let rms = (a.iter().map(|s| s * s).sum::<f32>() / a.len() as f32).sqrt();
            assert!(rms > 0.05, "{song:?} too quiet: {rms}");
        }
    }

    #[test]
    fn boss_track_is_faster_and_loud_in_the_fight() {
        assert!(Song::Boss.bpm() > Song::Explore.bpm());
        assert!((BOSS_BARS as f32 * Song::Boss.bar() - 55.65).abs() < 0.1);
        let a = render(Song::Boss, 26..27);
        assert!(a.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
        let rms = (a.iter().map(|s| s * s).sum::<f32>() / a.len() as f32).sqrt();
        assert!(rms > 0.05, "too quiet: {rms}");
    }

    /// Boss leads land on a chord tone (any octave) at the start of each beat.
    #[test]
    fn boss_lead_fits_the_chords() {
        for (phrase, prog) in [
            (BOSS_A, BOSS_PROG_A),
            (BOSS_B, BOSS_PROG_A),
            (BOSS_C, BOSS_PROG_B),
        ] {
            for &(start, _, note) in phrase.iter().filter(|n| n.0 % 4 == 0) {
                let chord = prog[(start / 16) as usize];
                assert!(
                    chord.tones.iter().any(|t| (t % 12) == note % 12),
                    "note {note} at step {start} isn't in its chord"
                );
            }
        }
    }
}
