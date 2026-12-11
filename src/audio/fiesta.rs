//! The Spanish track's music: acoustic, in 3/4, built from [`super::voices`].
//! Both songs share the toolkit in `music.rs` (`Mix`, the ping-pong delay,
//! looping) but have their own arrangement here.
//!
//! **"La Hacienda"** (`Song::Fiesta`): a ranchera waltz, 144 BPM, G major,
//! 64 bars (1:20). Guitarrón on beat 1, guitar strums on 2 and 3.
//!
//! | bars  | section | parts                                                 |
//! |-------|---------|-------------------------------------------------------|
//! | 0–16  | intro   | guitarrón, guitar; shaker from 4, marimba from 8     |
//! | 16–32 | trumpets| + two trumpets in thirds (melody A)                  |
//! | 32–48 | violins | IV-chord section, violins in thirds (melody B)       |
//! | 48–64 | tutti   | trumpets (A) over a violin bed; thins out to loop    |
//!
//! **"¡Dale, Piñata!"** (`Song::Pinata`): a huapango-style fight, 176 BPM,
//! E minor with a B7 dominant (the D♯ is the tension), 32 bars (0:33).
//! Strummed on every eighth, accents swapping between 3/4 and 6/8 each bar
//! (sesquiáltera), cajón underneath.
//!
//! | bars  | section | parts                                            |
//! |-------|---------|--------------------------------------------------|
//! | 0–8   | vamp    | rasgueo, guitarrón, shaker; cajón from 4, riser  |
//! | 8–16  | fight   | + trumpets (lead A)                              |
//! | 16–24 | turn    | Am–Em–B7–Em, violins (lead B)                    |
//! | 24–32 | fight   | trumpets (A) + violin bed, cajón roll into loop  |

use super::music::{Mix, Song, idx, riser};
use super::synth::*;
use super::voices::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct EsChord {
    pub bass: u8,
    pub tones: [u8; 3],
}

impl EsChord {
    fn has(self, note: u8) -> bool {
        self.bass % 12 == note % 12 || self.tones.iter().any(|t| t % 12 == note % 12)
    }
    /// The guitarrón's other note: the fifth, kept in its low register.
    fn fifth(self) -> u8 {
        if self.bass + 7 <= 47 {
            self.bass + 7
        } else {
            self.bass - 5
        }
    }
}

const G: EsChord = EsChord {
    bass: 43,
    tones: [55, 59, 62],
};
const D7: EsChord = EsChord {
    bass: 38,
    tones: [54, 57, 60],
};
const G7: EsChord = EsChord {
    bass: 43,
    tones: [53, 59, 62],
};
const C: EsChord = EsChord {
    bass: 36,
    tones: [55, 60, 64],
};
const EM: EsChord = EsChord {
    bass: 40,
    tones: [55, 59, 64],
};
const AM: EsChord = EsChord {
    bass: 45,
    tones: [57, 60, 64],
};
const B7: EsChord = EsChord {
    bass: 35,
    tones: [54, 57, 63],
};

pub(super) const FIESTA_A: [EsChord; 16] = [G, G, D7, D7, D7, D7, G, G, G, G7, C, C, G, D7, G, G];
pub(super) const FIESTA_B: [EsChord; 16] = [C, C, G, G, D7, D7, G, G, C, C, G, EM, AM, D7, G, G];
pub(super) const PINATA_A: [EsChord; 8] = [EM, EM, B7, B7, B7, B7, EM, EM];
pub(super) const PINATA_B: [EsChord; 8] = [AM, AM, EM, EM, B7, B7, EM, EM];

/// A melody in eighth notes: (start, length, midi), 6 eighths to a bar.
pub(super) type Line = &'static [(u32, u32, u8)];

/// Fiesta melody A (trumpets), 16 bars over `FIESTA_A`.
pub(super) const TRUMPET_A: Line = &[
    (0, 2, 74),
    (2, 2, 71),
    (4, 2, 74),
    (6, 4, 79),
    (10, 1, 78),
    (11, 1, 76),
    (12, 4, 74),
    (16, 2, 72),
    (18, 6, 69),
    (24, 2, 72),
    (26, 2, 69),
    (28, 2, 72),
    (30, 4, 78),
    (34, 1, 76),
    (35, 1, 74),
    (36, 4, 71),
    (40, 2, 69),
    (42, 6, 67),
    (48, 2, 71),
    (50, 2, 74),
    (52, 2, 79),
    (54, 4, 77),
    (58, 2, 74),
    (60, 4, 76),
    (64, 2, 79),
    (66, 2, 76),
    (68, 2, 74),
    (70, 2, 72),
    (72, 2, 71),
    (74, 2, 74),
    (76, 2, 79),
    (78, 4, 78),
    (82, 2, 81),
    (84, 2, 71),
    (86, 2, 74),
    (88, 2, 71),
    (90, 6, 67),
];

/// Fiesta melody B (violins), 16 bars over `FIESTA_B`.
pub(super) const VIOLIN_B: Line = &[
    (0, 4, 76),
    (4, 2, 79),
    (6, 6, 84),
    (12, 4, 83),
    (16, 2, 81),
    (18, 6, 79),
    (24, 4, 81),
    (28, 2, 78),
    (30, 2, 74),
    (32, 2, 78),
    (34, 2, 81),
    (36, 6, 79),
    (42, 2, 74),
    (44, 2, 79),
    (46, 2, 83),
    (48, 4, 84),
    (52, 1, 83),
    (53, 1, 81),
    (54, 6, 79),
    (60, 2, 83),
    (62, 2, 81),
    (64, 2, 79),
    (66, 4, 79),
    (70, 2, 76),
    (72, 2, 76),
    (74, 2, 81),
    (76, 2, 84),
    (78, 4, 84),
    (82, 2, 81),
    (84, 4, 83),
    (88, 2, 81),
    (90, 6, 79),
];

/// Piñata lead A, 8 bars over `PINATA_A`.
pub(super) const PINATA_LEAD_A: Line = &[
    (0, 1, 71),
    (1, 1, 71),
    (2, 2, 76),
    (4, 2, 79),
    (6, 2, 79),
    (8, 1, 78),
    (9, 1, 76),
    (10, 2, 71),
    (12, 2, 78),
    (14, 2, 81),
    (16, 2, 78),
    (18, 4, 75),
    (22, 2, 71),
    (24, 1, 81),
    (25, 1, 79),
    (26, 2, 78),
    (28, 2, 75),
    (30, 2, 78),
    (32, 1, 76),
    (33, 1, 75),
    (34, 2, 78),
    (36, 2, 76),
    (38, 2, 79),
    (40, 2, 83),
    (42, 4, 76),
];

/// Piñata lead B, 8 bars over `PINATA_B`.
pub(super) const PINATA_LEAD_B: Line = &[
    (0, 2, 81),
    (2, 2, 84),
    (4, 2, 81),
    (6, 4, 76),
    (10, 2, 72),
    (12, 2, 71),
    (14, 2, 76),
    (16, 2, 79),
    (18, 4, 83),
    (22, 1, 81),
    (23, 1, 79),
    (24, 2, 78),
    (26, 2, 81),
    (28, 2, 83),
    (30, 4, 81),
    (34, 2, 78),
    (36, 2, 79),
    (38, 1, 78),
    (39, 1, 76),
    (40, 2, 75),
    (42, 6, 76),
];

/// Pitch classes of each song's scale (G major; E harmonic minor).
const G_MAJOR: [u8; 7] = [7, 9, 11, 0, 2, 4, 6];
const E_HARMONIC: [u8; 7] = [4, 6, 7, 9, 11, 0, 3];

/// The second voice: a diatonic third under the melody when that's in the
/// chord, otherwise the nearest chord tone at least a minor third below.
pub(super) fn harmony(note: u8, chord: EsChord, scale: &[u8; 7]) -> u8 {
    if let Some(i) = scale.iter().position(|&p| p == note % 12) {
        let target = scale[(i + 5) % 7];
        let below = (1..=4).map(|d| note - d).find(|n| n % 12 == target);
        if let Some(b) = below
            && chord.has(b)
        {
            return b;
        }
    }
    (3..=9)
        .map(|d| note - d)
        .find(|&n| chord.has(n))
        .unwrap_or(note - 3)
}

#[derive(Clone, Copy, PartialEq)]
enum Lead {
    Trumpets,
    Violins,
}

/// What plays in a bar.
struct EsParts {
    chord: EsChord,
    /// Guitar: 0 off, 1 waltz (beats 2 and 3), 2 rasgueo (every eighth).
    strum: u8,
    strum_vel: f32,
    bass: bool,
    /// 0 off, 1 soft eighths, 2 accented.
    shaker: u8,
    cajon: bool,
    marimba: bool,
    /// Sustained violin chord underneath.
    violin_bed: bool,
    lead: Option<(Line, u32, Lead)>,
    scale: &'static [u8; 7],
    riser: bool,
    roll: bool,
}

fn fiesta_parts(bar: u32) -> EsParts {
    let prog = if (32..48).contains(&bar) {
        FIESTA_B
    } else {
        FIESTA_A
    };
    let in16 = bar % 16;
    let mut p = EsParts {
        chord: prog[in16 as usize],
        strum: 1,
        strum_vel: 1.0,
        bass: true,
        shaker: 1,
        cajon: false,
        marimba: false,
        violin_bed: false,
        lead: None,
        scale: &G_MAJOR,
        riser: false,
        roll: false,
    };
    match bar {
        0..16 => {
            p.strum_vel = 0.7 + 0.3 * (bar as f32 / 15.0);
            p.shaker = u8::from(bar >= 4);
            p.marimba = bar >= 8;
        }
        16..32 => p.lead = Some((TRUMPET_A, in16, Lead::Trumpets)),
        32..48 => {
            p.lead = Some((VIOLIN_B, in16, Lead::Violins));
            p.shaker = 2;
        }
        _ => {
            p.lead = Some((TRUMPET_A, in16, Lead::Trumpets));
            p.violin_bed = bar < 60;
            p.shaker = if bar < 62 { 2 } else { 0 };
            p.strum_vel = if bar >= 60 { 0.8 } else { 1.0 };
        }
    }
    p
}

fn pinata_parts(bar: u32) -> EsParts {
    let prog = if (16..24).contains(&bar) {
        PINATA_B
    } else {
        PINATA_A
    };
    let in8 = bar % 8;
    let mut p = EsParts {
        chord: prog[in8 as usize],
        strum: 2,
        strum_vel: 1.0,
        bass: true,
        shaker: 2,
        cajon: true,
        marimba: false,
        violin_bed: false,
        lead: None,
        scale: &E_HARMONIC,
        riser: false,
        roll: false,
    };
    match bar {
        0..8 => {
            p.cajon = bar >= 4;
            p.shaker = 1;
            p.riser = bar == 7;
        }
        8..16 => p.lead = Some((PINATA_LEAD_A, in8, Lead::Trumpets)),
        16..24 => p.lead = Some((PINATA_LEAD_B, in8, Lead::Violins)),
        _ => {
            p.lead = Some((PINATA_LEAD_A, in8, Lead::Trumpets));
            p.violin_bed = true;
            p.roll = bar == 31;
        }
    }
    p
}

/// Add a mono buffer at local time `t0` with gain, pan and delay send.
fn place(m: &mut Mix, t0: f32, buf: &[f32], gain: f32, pan: f32, send: f32) {
    let (gl, gr) = pan_gains(pan);
    let s0 = idx(t0);
    for (k, &x) in buf.iter().enumerate() {
        let v = x * gain;
        m.add(s0 + k, v * gl, v * gr, v * send);
    }
}

/// Strum the chord: strings sound a few ms apart, low to high (down) or
/// high to low (up, lighter and brighter).
fn strum(m: &mut Mix, t0: f32, chord: EsChord, down: bool, vel: f32, seed: u32) {
    let mut notes = [
        chord.tones[0],
        chord.tones[1],
        chord.tones[2],
        chord.tones[0] + 12,
        chord.tones[1] + 12,
    ];
    if !down {
        notes.reverse();
    }
    let gap = if down { 0.011 } else { 0.008 };
    for (i, &n) in notes.iter().enumerate() {
        let bright = if down { 0.5 } else { 0.7 };
        let b = pluck(midi_hz(n as f32), 0.55, bright, 0.994, seed + i as u32 * 7);
        let pan = -0.35 + 0.17 * i as f32;
        place(m, t0 + i as f32 * gap, &b, 0.13 * vel, pan, 0.05);
    }
}

fn guitarron(m: &mut Mix, t0: f32, note: u8, vel: f32, seed: u32) {
    let hz = midi_hz(note as f32);
    let mut b = pluck(hz, 0.9, 0.28, 0.997, seed);
    let mut o = Osc::default();
    for (k, s) in b.iter_mut().enumerate() {
        let t = k as f32 / SRF;
        *s += o.sine(hz) * (-t / 0.35).exp() * (t / 0.004).min(1.0) * 0.35;
    }
    place(m, t0, &b, 0.36 * vel, 0.0, 0.0);
}

/// Render one bar of a Spanish song at local time `tb`.
pub(super) fn render_bar(m: &mut Mix, song: Song, bar: u32, tb: f32, n: &mut Noise, h: &mut Noise) {
    let p = match song {
        Song::Pinata => pinata_parts(bar),
        _ => fiesta_parts(bar),
    };
    let eighth = song.beat() / 2.0;
    let at = |e: u32| tb + e as f32 * eighth;
    let seed = |k: u32| bar * 977 + k * 131 + 1;
    let swing = |h: &mut Noise| h.sample() * 0.006;

    if p.bass {
        if p.strum == 2 {
            // Huapango: follow the accents (3/4 on even bars, 6/8 on odd).
            let hits: &[(u32, bool)] = if bar.is_multiple_of(2) {
                &[(0, true), (2, false), (4, true)]
            } else {
                &[(0, true), (3, false)]
            };
            for &(e, root) in hits {
                let note = if root { p.chord.bass } else { p.chord.fifth() };
                guitarron(m, at(e), note, 1.0, seed(e));
            }
        } else {
            let note = if bar.is_multiple_of(2) {
                p.chord.bass
            } else {
                p.chord.fifth()
            };
            guitarron(m, at(0), note, 1.0, seed(0));
        }
    }
    match p.strum {
        1 => {
            strum(m, at(2) + swing(h), p.chord, true, p.strum_vel, seed(2));
            strum(
                m,
                at(4) + swing(h),
                p.chord,
                true,
                p.strum_vel * 0.9,
                seed(4),
            );
            strum(
                m,
                at(5) + swing(h),
                p.chord,
                false,
                p.strum_vel * 0.45,
                seed(5),
            );
        }
        2 => {
            let accents: [f32; 6] = if bar.is_multiple_of(2) {
                [1.0, 0.45, 0.85, 0.45, 0.85, 0.5]
            } else {
                [1.0, 0.45, 0.5, 0.9, 0.45, 0.5]
            };
            for (e, a) in accents.iter().enumerate() {
                let down = e % 2 == 0 || *a > 0.8;
                strum(
                    m,
                    at(e as u32) + swing(h),
                    p.chord,
                    down,
                    a * p.strum_vel,
                    seed(e as u32),
                );
            }
        }
        _ => {}
    }
    if p.shaker > 0 {
        for e in 0..6 {
            let accent = p.shaker == 2 && e % 2 == 0;
            let vel = if accent { 1.0 } else { 0.6 } + 0.1 * h.sample();
            let b = shaker(vel, seed(e + 40));
            let pan = if e % 2 == 0 { 0.45 } else { 0.3 };
            place(m, at(e) + 0.004 * h.sample(), &b, 0.22, pan, 0.0);
        }
    }
    if p.cajon {
        let slaps: &[u32] = if bar.is_multiple_of(2) { &[2, 4] } else { &[3] };
        place(m, at(0), &cajon(true, seed(60)), 0.4, 0.0, 0.0);
        for &e in slaps {
            place(m, at(e), &cajon(false, seed(61 + e)), 0.32, -0.1, 0.05);
        }
    }
    if p.roll {
        for e in 0..12 {
            let t = tb + e as f32 * eighth / 2.0;
            let b = cajon(false, seed(80 + e));
            place(m, t, &b, 0.12 + 0.3 * e as f32 / 11.0, -0.1, 0.05);
        }
    }
    if p.marimba {
        let pool = [
            p.chord.tones[0] + 12,
            p.chord.tones[1] + 12,
            p.chord.tones[2] + 12,
            p.chord.tones[0] + 24,
        ];
        for (e, &k) in [0usize, 1, 2, 3, 2, 1].iter().enumerate() {
            let b = marimba(midi_hz(pool[k] as f32), seed(e as u32 + 20));
            let pan = if e % 2 == 0 { -0.5 } else { 0.5 };
            let vel = if e == 0 { 1.0 } else { 0.7 };
            place(m, at(e as u32), &b, 0.11 * vel, pan, 0.4);
        }
    }
    if p.violin_bed {
        let len = song.bar();
        for (i, &t) in p.chord.tones.iter().enumerate() {
            let b = bowed(midi_hz((t + 12) as f32), len);
            place(m, tb, &b, 0.045, -0.5 + 0.5 * i as f32, 0.1);
        }
    }
    if let Some((line, part, voice)) = p.lead {
        for &(start, len, note) in line.iter().filter(|x| x.0 / 6 == part) {
            let t0 = at(start % 6);
            let dur = len as f32 * eighth * 0.92;
            let second = harmony(note, p.chord, p.scale);
            match voice {
                Lead::Trumpets => {
                    place(m, t0, &brass(midi_hz(note as f32), dur), 0.17, -0.2, 0.35);
                    place(
                        m,
                        t0 + 0.006,
                        &brass(midi_hz(second as f32), dur),
                        0.12,
                        0.25,
                        0.3,
                    );
                }
                Lead::Violins => {
                    let d = len as f32 * eighth;
                    place(m, t0, &bowed(midi_hz(note as f32), d), 0.2, -0.3, 0.35);
                    place(m, t0, &bowed(midi_hz(second as f32), d), 0.14, 0.3, 0.3);
                }
            }
        }
    }
    if p.riser {
        riser(m, tb, song.bar(), n);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every melody note that starts a beat is in its bar's chord, and its
    /// harmony note is too.
    #[test]
    fn melodies_fit_their_chords() {
        let cases: [(Line, &[EsChord], &[u8; 7]); 4] = [
            (TRUMPET_A, &FIESTA_A, &G_MAJOR),
            (VIOLIN_B, &FIESTA_B, &G_MAJOR),
            (PINATA_LEAD_A, &PINATA_A, &E_HARMONIC),
            (PINATA_LEAD_B, &PINATA_B, &E_HARMONIC),
        ];
        for (line, prog, scale) in cases {
            for &(start, len, note) in line {
                assert!(start + len <= prog.len() as u32 * 6, "note past the end");
                let chord = prog[(start / 6) as usize];
                assert!(
                    scale.contains(&(note % 12)) || chord.has(note),
                    "{note} off-key"
                );
                if start % 6 == 0 {
                    assert!(
                        chord.has(note),
                        "note {note} at eighth {start} not in {chord:?}"
                    );
                    assert!(chord.has(harmony(note, chord, scale)));
                }
            }
        }
    }

    #[test]
    fn harmony_sits_a_third_or_so_below() {
        assert_eq!(harmony(74, G, &G_MAJOR), 71); // D over G: B
        assert_eq!(harmony(79, G, &G_MAJOR), 74); // G: third below E isn't in G, so D
        assert_eq!(harmony(78, D7, &G_MAJOR), 74); // F#: D
        for n in 60..90 {
            let h = harmony(n, EM, &E_HARMONIC);
            assert!((3..=9).contains(&(n - h)));
        }
    }
}
