//! Sound effects, synthesized at startup (each is well under a second).

use super::synth::*;
use super::voices;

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
    // The Spanish track (acoustic, from `voices`).
    /// A guitar strum: a lesson or the flashcards open.
    Strum,
    /// Marimba run up a G chord: a right answer.
    Correcto,
    /// Two soft marimba notes, rising a step: right, but mind the accents.
    Casi,
    /// Two low marimba notes falling: a wrong answer.
    Incorrecto,
    /// A flashcard flips over (paper swish).
    CardFlip,
    /// A tiny high "ting": the accent key changed a letter.
    Accent,
    /// Two trumpets in thirds: a lesson finished.
    Fanfare,
    /// A thwack on papier-mâché with a candy rattle: the piñata is hit.
    PinataHit,
    /// Candy pouring out: the piñata bursts.
    Candy,
    /// A brass "clang" with a ringing tail: the haggling scale is hit.
    Clang,
    /// Coins spilling and rolling: the scale is beaten.
    Coins,
    /// A hollow clay knock and the lid rattling: the pot is hit.
    Lid,
    /// The lid sliding off and spinning to rest, faster and faster: the
    /// pot is won over.
    LidOff,
    /// A rusty pivot squeaking round and a tap on iron: the weathervane
    /// is hit.
    Creak,
    /// The church bell tolling twice: the weathervane points true.
    Bell,
    /// Tick, tock, and the hammer nudging a bell once: the alarm clock
    /// is hit.
    Tick,
    /// The alarm going off: the hammer rattling between two bells: the
    /// clock wakes up.
    Alarm,
}

impl Sfx {
    pub const ALL: [Sfx; 29] = [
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
        Sfx::Strum,
        Sfx::Correcto,
        Sfx::Casi,
        Sfx::Incorrecto,
        Sfx::CardFlip,
        Sfx::Accent,
        Sfx::Fanfare,
        Sfx::PinataHit,
        Sfx::Candy,
        Sfx::Clang,
        Sfx::Coins,
        Sfx::Lid,
        Sfx::LidOff,
        Sfx::Creak,
        Sfx::Bell,
        Sfx::Tick,
        Sfx::Alarm,
    ];

    /// How many random variants to pre-render.
    pub fn variants(self) -> u32 {
        match self {
            Sfx::Key => 5,
            Sfx::CardFlip | Sfx::PinataHit | Sfx::Clang | Sfx::Lid | Sfx::Creak | Sfx::Tick => 3,
            _ => 1,
        }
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

/// A ceramic tick: a few inharmonic partials that die fast (a clay lid
/// tapping on the pot's rim).
fn ceramic_tick(hz: f32, seed: u32) -> Vec<f32> {
    let mut b = buffer(0.09);
    let mut o = [Osc::default(), Osc::default(), Osc::default()];
    let mut n = Noise::new(seed);
    for (i, s) in b.iter_mut().enumerate() {
        let t = t_of(i);
        *s = (o[0].sine(hz) + 0.6 * o[1].sine(hz * 2.3) + 0.3 * o[2].sine(hz * 3.9))
            * (-t / 0.018).exp()
            + n.sample() * (-t / 0.002).exp() * 0.5;
    }
    b
}

/// A struck bell: inharmonic partials (ratio, gain, decay s) over `hz`,
/// with a short metallic strike transient.
fn bell(hz: f32, partials: &[(f32, f32, f32)], len: f32, seed: u32) -> Vec<f32> {
    let mut b = buffer(len);
    let mut oscs: Vec<Osc> = partials.iter().map(|_| Osc::default()).collect();
    let mut n = Noise::new(seed);
    for (i, s) in b.iter_mut().enumerate() {
        let t = t_of(i);
        *s = partials
            .iter()
            .zip(oscs.iter_mut())
            .map(|(&(m, g, dec), o)| o.sine(hz * m) * g * (-t / dec).exp())
            .sum::<f32>()
            * (t / 0.002).min(1.0);
        *s += n.sample() * (-t / 0.003).exp() * 0.25;
    }
    b
}

/// Mix `src` into `dst` at `start` seconds.
fn mix_in(dst: &mut [f32], src: &[f32], start: f32, gain: f32) {
    let s0 = (start * SRF) as usize;
    for (d, s) in dst.iter_mut().skip(s0).zip(src) {
        *d += s * gain;
    }
}

/// Marimba notes: (start s, midi, gain).
fn marimba_run(notes: &[(f32, f32, f32)], len: f32) -> Vec<f32> {
    let mut b = buffer(len);
    for (i, &(start, note, gain)) in notes.iter().enumerate() {
        mix_in(
            &mut b,
            &voices::marimba(midi_hz(note), 17 + i as u32),
            start,
            gain,
        );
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
        Sfx::Strum => {
            // An upward flourish on G: six strings, 18 ms apart.
            let mut b = buffer(1.1);
            for (i, n) in [43.0, 50.0, 55.0, 59.0, 62.0, 67.0].iter().enumerate() {
                let s = voices::pluck(midi_hz(*n), 1.0, 0.55, 0.996, 3 + i as u32 * 11);
                mix_in(&mut b, &s, i as f32 * 0.018, 0.5);
            }
            b
        }
        Sfx::Correcto => marimba_run(
            &[
                (0.0, 67.0, 0.8),
                (0.07, 71.0, 0.8),
                (0.14, 74.0, 0.85),
                (0.21, 79.0, 1.0),
                (0.21, 83.0, 0.4),
            ],
            1.1,
        ),
        Sfx::Casi => marimba_run(&[(0.0, 74.0, 0.8), (0.13, 76.0, 0.9)], 0.9),
        Sfx::Incorrecto => marimba_run(&[(0.0, 64.0, 0.9), (0.14, 60.0, 0.9)], 0.95),
        Sfx::CardFlip => {
            let mut b = buffer(0.22);
            let (mut n, mut f) = (Noise::new(41 + variant * 13), Svf::default());
            let pitch = 1.0 + 0.12 * variant as f32;
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                let sweep = (1800.0 + 5200.0 * (t / 0.12).min(1.0)) * pitch;
                *s = f.bp(n.sample(), sweep, 1.6) * ad(t, 0.05, 0.05) * 0.8;
                // The card landing: a soft tap.
                *s += f.lp(n.sample(), 900.0, 0.7) * ad(t - 0.13, 0.001, 0.012) * 0.5;
            }
            b
        }
        Sfx::Accent => marimba_run(&[(0.0, 91.0, 1.0)], 0.35),
        Sfx::Fanfare => {
            // G - B - D - G, with a harmony a third (or sixth) below.
            let mut b = buffer(1.3);
            let notes = [
                (0.0, 0.11, 67.0, 64.0),
                (0.12, 0.11, 71.0, 67.0),
                (0.24, 0.11, 74.0, 71.0),
                (0.36, 0.6, 79.0, 74.0),
            ];
            for (start, len, top, low) in notes {
                mix_in(&mut b, &voices::brass(midi_hz(top), len), start, 0.6);
                mix_in(
                    &mut b,
                    &voices::brass(midi_hz(low), len),
                    start + 0.005,
                    0.42,
                );
            }
            b
        }
        Sfx::PinataHit => {
            let mut b = buffer(0.6);
            let thump = voices::cajon(true, 5 + variant);
            mix_in(&mut b, &thump, 0.0, 0.9);
            // Paper crinkle, then a few candies rattling inside.
            let (mut n, mut f) = (Noise::new(77 + variant * 5), Svf::default());
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                let crinkle = (n.sample() * 40.0).sin().signum() * 0.5 + 0.5;
                *s += f.bp(n.sample(), 3200.0, 2.0) * ad(t, 0.002, 0.08) * crinkle * 0.9;
            }
            let mut r = Noise::new(9 + variant);
            for k in 0..5 {
                let at = 0.05 + k as f32 * 0.06 + 0.02 * r.sample();
                let hz = 2400.0 + 900.0 * r.sample();
                mix_in(&mut b, &voices::marimba(hz, 30 + k), at, 0.12);
            }
            b
        }
        Sfx::Clang => {
            // Inharmonic bell partials, like struck brass.
            let mut b = buffer(0.9);
            let parts = [
                (1.0, 1.0, 0.5),
                (2.76, 0.5, 0.25),
                (5.4, 0.3, 0.1),
                (8.9, 0.15, 0.05),
            ];
            let hz = 420.0 * (1.0 + 0.04 * variant as f32);
            let mut oscs = [
                Osc::default(),
                Osc::default(),
                Osc::default(),
                Osc::default(),
            ];
            let mut n = Noise::new(3 + variant);
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                *s = parts
                    .iter()
                    .zip(oscs.iter_mut())
                    .map(|(&(m, g, dec), o)| o.sine(hz * m) * g * (-t / dec).exp())
                    .sum::<f32>()
                    * (t / 0.001).min(1.0);
                *s += n.sample() * (-t / 0.004).exp() * 0.4;
            }
            b
        }
        Sfx::Lid => {
            // A hollow knock on fired clay (a low, quickly damped body),
            // then the lid rattling three or four times.
            let mut b = buffer(0.5);
            let mut o = Osc::default();
            let body = 180.0 * (1.0 + 0.05 * variant as f32);
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                *s = o.sine(body * (1.0 + 0.3 * (-t / 0.01).exp())) * ad(t, 0.001, 0.09);
            }
            let mut r = Noise::new(40 + variant);
            for k in 0..4 {
                let at = 0.03 + k as f32 * (0.055 - 0.008 * k as f32) + 0.005 * r.sample();
                let hz = 1500.0 + 250.0 * r.sample();
                mix_in(
                    &mut b,
                    &ceramic_tick(hz, 60 + k + variant),
                    at,
                    0.5 - 0.08 * k as f32,
                );
            }
            b
        }
        Sfx::LidOff => {
            // A lid spinning down on its rim: ticks closer and closer
            // together, then still.
            let mut b = buffer(1.15);
            let mut r = Noise::new(808);
            let (mut at, mut gap) = (0.0, 0.16);
            let mut k = 0;
            while at < 1.0 {
                let hz = 1700.0 + 200.0 * r.sample();
                mix_in(
                    &mut b,
                    &ceramic_tick(hz, 90 + k),
                    at,
                    0.45 * (1.0 - 0.5 * at),
                );
                at += gap;
                gap = (gap * 0.86).max(0.012);
                k += 1;
            }
            b
        }
        Sfx::Creak => {
            // Stick-slip: a bandpassed buzz whose pitch and grain rate
            // glide up and back as the pivot turns, then an iron tap.
            let mut b = buffer(0.55);
            let (mut o, mut f, mut n) = (Osc::default(), Svf::default(), Noise::new(17 + variant));
            let base = 700.0 * (1.0 + 0.08 * variant as f32);
            let mut phase = 0.0f32;
            for (i, s) in b.iter_mut().enumerate() {
                let t = t_of(i);
                let glide = (t / 0.4 * std::f32::consts::PI).sin().max(0.0);
                let rate = 40.0 + 50.0 * glide;
                phase = (phase + rate / SRF).fract();
                let grain = (-phase * 12.0).exp();
                let x = o.saw(base * (1.0 + 0.5 * glide)) * 0.7 + n.sample() * 0.3;
                *s = f.bp(x, base * 2.0 * (1.0 + 0.4 * glide), 3.0) * grain * ad(t, 0.02, 0.15);
            }
            let tap = bell(
                1150.0,
                &[(1.0, 0.6, 0.06), (2.7, 0.3, 0.03), (5.1, 0.15, 0.02)],
                0.2,
                5 + variant,
            );
            mix_in(&mut b, &tap, 0.0, 0.6);
            b
        }
        Sfx::Bell => {
            // A bronze church bell: hum, prime, minor third, fifth and
            // nominal, long decays; struck twice.
            let parts = [
                (0.5, 0.45, 1.4),
                (1.0, 0.6, 1.0),
                (1.19, 0.35, 0.8),
                (1.5, 0.25, 0.6),
                (2.0, 0.3, 0.5),
                (2.66, 0.12, 0.3),
            ];
            let mut b = buffer(1.8);
            let toll = bell(392.0, &parts, 1.8, 9);
            mix_in(&mut b, &toll, 0.0, 0.6);
            mix_in(&mut b, &toll, 0.75, 0.45);
            b
        }
        Sfx::Tick => {
            // Tick, tock (a hollow wooden click each), then one small ding.
            let mut b = buffer(0.6);
            let pitch = 1.0 + 0.06 * variant as f32;
            mix_in(
                &mut b,
                &ceramic_tick(2400.0 * pitch, 70 + variant),
                0.0,
                0.6,
            );
            mix_in(
                &mut b,
                &ceramic_tick(1700.0 * pitch, 80 + variant),
                0.13,
                0.6,
            );
            let ding = bell(
                1320.0 * pitch,
                &[(1.0, 0.5, 0.25), (2.4, 0.25, 0.12), (4.1, 0.1, 0.06)],
                0.35,
                3 + variant,
            );
            mix_in(&mut b, &ding, 0.26, 0.45);
            b
        }
        Sfx::Alarm => {
            // The hammer rattling between two bells, about 18 strikes a
            // second, fading out as he settles.
            let mut b = buffer(1.3);
            let parts = [(1.0, 0.5, 0.12), (2.76, 0.3, 0.06), (5.4, 0.15, 0.03)];
            let left = bell(1250.0, &parts, 0.2, 21);
            let right = bell(1480.0, &parts, 0.2, 22);
            let mut at = 0.0;
            let mut k = 0;
            while at < 1.05 {
                let g = 0.5 * (1.0 - 0.6 * at);
                mix_in(&mut b, if k % 2 == 0 { &left } else { &right }, at, g);
                at += 1.0 / 18.0;
                k += 1;
            }
            b
        }
        Sfx::Coins => {
            // Coins: bright two-partial pings, landing and then rolling.
            let mut b = buffer(1.2);
            let mut r = Noise::new(321);
            for k in 0..22 {
                let p = k as f32 / 22.0;
                let at = 0.85 * p.powf(1.4) + 0.015 * r.sample().abs();
                let hz = 2600.0 + 1400.0 * r.sample().abs();
                let mut ping = buffer(0.25);
                let (mut o1, mut o2) = (Osc::default(), Osc::default());
                for (i, s) in ping.iter_mut().enumerate() {
                    let t = t_of(i);
                    *s = (o1.sine(hz) + 0.6 * o2.sine(hz * 2.71)) * (-t / 0.05).exp();
                }
                mix_in(&mut b, &ping, at, 0.3 * (1.0 - 0.5 * p));
            }
            b
        }
        Sfx::Candy => {
            // A shower of hard candy: many tiny clicks, thinning out.
            let mut b = buffer(1.15);
            let mut r = Noise::new(123);
            for k in 0..46 {
                let p = k as f32 / 46.0;
                let at = 0.9 * p * p + 0.02 * r.sample().abs();
                let hz = 2000.0 + 1800.0 * r.sample().abs();
                mix_in(
                    &mut b,
                    &voices::marimba(hz, 50 + k),
                    at,
                    0.22 * (1.0 - 0.6 * p),
                );
            }
            // A "pop" as it bursts.
            mix_in(&mut b, &voices::cajon(false, 4), 0.0, 0.8);
            b
        }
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
