//! Sound effects, synthesized at startup (each is well under a second).

use super::synth::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sfx {
    /// A typed character (several variants, picked at random when played).
    Key,
    KeySpace,
    KeyEnter,
    KeyBack,
    TerminalOpen,
    TerminalClose,
    /// Compile started: a rising charge-up hum.
    Compile,
    Success,
    Error,
    /// Compiled, but tests/output were wrong: softer than `Error`.
    Fail,
    Hint,
    /// Ferris's claw snap (interact with nothing nearby).
    Snap,
}

impl Sfx {
    pub const ALL: [Sfx; 12] = [
        Sfx::Key,
        Sfx::KeySpace,
        Sfx::KeyEnter,
        Sfx::KeyBack,
        Sfx::TerminalOpen,
        Sfx::TerminalClose,
        Sfx::Compile,
        Sfx::Success,
        Sfx::Error,
        Sfx::Fail,
        Sfx::Hint,
        Sfx::Snap,
    ];

    /// How many random variants to pre-render.
    pub fn variants(self) -> u32 {
        if self == Sfx::Key { 5 } else { 1 }
    }
}

fn buffer(seconds: f32) -> Vec<f32> {
    vec![0.0; (seconds * SRF) as usize]
}

fn t_of(i: usize) -> f32 {
    i as f32 / SRF
}

/// Mechanical-keyboard style tick: filtered noise click + tiny tonal body.
fn key_click(pitch: f32, body: f32, seed: u32) -> Vec<f32> {
    let mut b = buffer(0.07);
    let (mut n, mut f, mut o) = (Noise::new(seed), Svf::default(), Osc::default());
    for (i, s) in b.iter_mut().enumerate() {
        let t = t_of(i);
        let click = f.bp(n.sample(), 3200.0 * pitch, 1.4) * ad(t, 0.0003, 0.006);
        let thock = o.sine(body * pitch) * ad(t, 0.001, 0.018) * 0.35;
        *s = click * 1.4 + thock;
    }
    b
}

/// Sequence of short tone blips: (start s, midi note, duration s).
fn blips(notes: &[(f32, f32, f32)], len: f32, duty: f32, gain: f32) -> Vec<f32> {
    let mut b = buffer(len);
    for &(start, note, dur) in notes {
        let (mut o, mut o2, mut f) = (Osc::default(), Osc::default(), Svf::default());
        let hz = midi_hz(note);
        let s0 = (start * SRF) as usize;
        for i in 0..((dur + 0.25) * SRF) as usize {
            if s0 + i >= b.len() {
                break;
            }
            let t = t_of(i);
            let env = adsr(t, dur, 0.003, 0.05, 0.6, 0.2);
            let x = o.pulse(hz, duty) * 0.6 + o2.sine(hz * 2.0) * 0.4;
            b[s0 + i] += f.lp(x, 4000.0, 0.8) * env * gain;
        }
    }
    b
}

pub fn render(sfx: Sfx, variant: u32) -> Vec<f32> {
    let mut b = match sfx {
        Sfx::Key => key_click(0.85 + 0.08 * variant as f32, 180.0, 7 + variant * 31),
        Sfx::KeySpace => key_click(0.6, 120.0, 99),
        Sfx::KeyEnter => key_click(0.5, 95.0, 123),
        Sfx::KeyBack => key_click(1.25, 220.0, 77),
        Sfx::TerminalOpen => {
            let mut b = blips(
                &[(0.0, 69.0, 0.05), (0.06, 76.0, 0.05), (0.12, 81.0, 0.12)],
                0.5,
                0.25,
                0.4,
            );
            // Power-on whoosh: rising bandpassed noise.
            let (mut n, mut f) = (Noise::new(5), Svf::default());
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                *s += f.bp(n.sample(), 400.0 + 6000.0 * t, 1.5) * ad(t, 0.08, 0.1) * 0.35;
            }
            b
        }
        Sfx::TerminalClose => blips(
            &[(0.0, 81.0, 0.04), (0.05, 74.0, 0.04), (0.1, 69.0, 0.08)],
            0.4,
            0.25,
            0.35,
        ),
        Sfx::Compile => {
            let mut b = buffer(0.45);
            let (mut o, mut o2, mut f) = (Osc::default(), Osc::default(), Svf::default());
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                let hz = 110.0 * 2f32.powf(t * 3.0);
                let x = o.saw(hz) * 0.5 + o2.pulse(hz * 1.5, 0.5) * 0.3;
                *s = f.lp(x, 600.0 + 5000.0 * t, 2.5) * adsr(t, 0.3, 0.02, 0.1, 0.8, 0.12) * 0.35;
            }
            b
        }
        Sfx::Success => {
            // A major arpeggio chime with a sparkle on top.
            let mut b = blips(
                &[
                    (0.0, 72.0, 0.08),
                    (0.08, 76.0, 0.08),
                    (0.16, 79.0, 0.08),
                    (0.24, 84.0, 0.45),
                ],
                1.2,
                0.5,
                0.32,
            );
            let mut n = Noise::new(11);
            let mut f = Svf::default();
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                *s += f.hp(n.sample(), 9000.0, 0.7) * ad(t - 0.24, 0.01, 0.35) * 0.12;
            }
            b
        }
        Sfx::Error => {
            let mut b = buffer(0.42);
            let (mut o, mut f) = (Osc::default(), Svf::default());
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                let hz = if t < 0.13 { 196.0 } else { 147.0 };
                let gate = if (0.11..0.15).contains(&t) { 0.2 } else { 1.0 };
                *s =
                    f.lp(o.saw(hz), 1400.0, 1.0) * adsr(t, 0.3, 0.005, 0.05, 0.8, 0.1) * gate * 0.4;
            }
            b
        }
        Sfx::Fail => blips(&[(0.0, 67.0, 0.07), (0.09, 63.0, 0.14)], 0.45, 0.5, 0.33),
        Sfx::Hint => blips(&[(0.0, 84.0, 0.06), (0.07, 88.0, 0.2)], 0.5, 0.5, 0.22),
        Sfx::Snap => key_click(0.7, 140.0, 3),
    };
    // Same peak for every effect: loudness is set by playback volume.
    normalize(&mut b, 0.8);
    // Tiny fade-out so nothing clicks when cut.
    let n = b.len();
    for (i, s) in b.iter_mut().enumerate().skip(n.saturating_sub(200)) {
        *s *= (n - i) as f32 / 200.0;
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sfx_renders_audible_and_bounded() {
        for sfx in Sfx::ALL {
            for v in 0..sfx.variants() {
                let b = render(sfx, v);
                assert!(!b.is_empty());
                let peak = b.iter().fold(0.0f32, |m, s| m.max(s.abs()));
                assert!((0.7..=0.81).contains(&peak), "{sfx:?} peak {peak}");
                assert!(b.iter().all(|s| s.is_finite()));
            }
        }
    }
}
