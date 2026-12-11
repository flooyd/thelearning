//! Acoustic-ish instrument voices for the Spanish track (pure): each
//! renders one mono note into a buffer, so the music ([`super::fiesta`])
//! and the sound effects share them.
//!
//! - [`pluck`]: Karplus-Strong string (guitar, vihuela, guitarrón)
//! - [`brass`]: a mariachi trumpet: filtered saw that brightens as it
//!   speaks, a little scoop into the note, late vibrato
//! - [`bowed`]: a violin: three detuned saws, slow bow, vibrato
//! - [`marimba`]: sine partials (1, 3.9, 9.2) with a mallet tick
//! - [`shaker`], [`cajon`]: percussion

use super::synth::*;
use std::f32::consts::TAU;

fn samples(seconds: f32) -> usize {
    (seconds * SRF) as usize
}

/// A plucked string. `bright` 0..1 colours the pluck (0.2 dull, 0.9
/// twangy); `sustain` 0..1 is how long it rings (0.99+ rings for seconds).
pub fn pluck(hz: f32, dur: f32, bright: f32, sustain: f32, seed: u32) -> Vec<f32> {
    // The loop is the line (n samples) averaged with the next-newer sample
    // (that's n - 0.5), plus an allpass for the fraction. Keep the
    // fraction in 0.1..1.1: an allpass near 0 delay rings.
    let period = SRF / hz + 0.5;
    let mut n = (period.floor() as usize).max(3);
    let mut frac = period - n as f32;
    if frac < 0.1 {
        n -= 1;
        frac += 1.0;
    }
    let c = (1.0 - frac) / (1.0 + frac);
    let mut noise = Noise::new(seed);
    let mut lp = 0.0f32;
    let mut line: Vec<f32> = (0..n)
        .map(|_| {
            lp += (noise.sample() - lp) * bright.clamp(0.05, 1.0);
            lp
        })
        .collect();
    let mean = line.iter().sum::<f32>() / n as f32;
    line.iter_mut().for_each(|s| *s -= mean);
    let (mut x1, mut y1) = (0.0f32, 0.0f32);
    let mut out = Vec::with_capacity(samples(dur));
    let mut j = 0;
    // A 1.5 ms pick attack: the line starts at full amplitude, which clicks.
    let ramp = samples(0.0015) as f32;
    for k in 0..samples(dur) {
        let x = line[j];
        let avg = 0.5 * (x + line[(j + 1) % n]) * sustain;
        let y = c * avg + x1 - c * y1;
        (x1, y1) = (avg, y);
        line[j] = y;
        out.push(x * (k as f32 / ramp).min(1.0));
        j = (j + 1) % n;
    }
    fade_tail(&mut out, 0.03);
    out
}

/// A trumpet note held for `len` seconds (plus a short release).
pub fn brass(hz: f32, len: f32) -> Vec<f32> {
    let (mut a, mut b, mut f) = (Osc::default(), Osc::with_phase(0.37), Svf::default());
    let total = len + 0.12;
    (0..samples(total))
        .map(|k| {
            let t = k as f32 / SRF;
            let env = adsr(t, len, 0.03, 0.18, 0.82, 0.1);
            let scoop = -0.45 * (-t / 0.035).exp();
            let vib = 0.2 * ((t - 0.22) / 0.25).clamp(0.0, 1.0) * (TAU * 5.6 * t).sin();
            let f0 = hz * 2f32.powf((scoop + vib) / 12.0);
            let x = a.saw(f0) * 0.7 + b.pulse(f0, 0.32) * 0.3;
            let open = 0.55 * ad(t, 0.025, 0.35) + 0.6 * env;
            f.lp(x, 450.0 + 4200.0 * open, 1.1) * env
        })
        .collect()
}

/// A violin note held for `len` seconds.
pub fn bowed(hz: f32, len: f32) -> Vec<f32> {
    let mut oscs = [Osc::default(), Osc::with_phase(0.31), Osc::with_phase(0.67)];
    const DETUNE: [f32; 3] = [-0.07, 0.0, 0.065];
    let (mut lp, mut hp) = (Svf::default(), Svf::default());
    let total = len + 0.25;
    (0..samples(total))
        .map(|k| {
            let t = k as f32 / SRF;
            let env = adsr(t, len, 0.09, 0.2, 0.85, 0.22);
            let vib = 0.18 * ((t - 0.15) / 0.3).clamp(0.0, 1.0) * (TAU * 6.1 * t).sin();
            let x: f32 = oscs
                .iter_mut()
                .zip(DETUNE)
                .map(|(o, d)| o.saw(hz * 2f32.powf((vib + d) / 12.0)))
                .sum::<f32>()
                / 3.0;
            hp.hp(lp.lp(x, 3400.0, 0.8), 260.0, 0.7) * env
        })
        .collect()
}

/// A marimba bar.
pub fn marimba(hz: f32, seed: u32) -> Vec<f32> {
    let mut n = Noise::new(seed);
    let mut f = Svf::default();
    let (mut o1, mut o2, mut o3) = (Osc::default(), Osc::default(), Osc::default());
    let mut out: Vec<f32> = (0..samples(0.9))
        .map(|k| {
            let t = k as f32 / SRF;
            let att = (t / 0.002).min(1.0);
            let body = o1.sine(hz) * (-t / 0.42).exp()
                + o2.sine(hz * 3.93) * (-t / 0.07).exp() * 0.3
                + o3.sine(hz * 9.2) * (-t / 0.018).exp() * 0.12;
            let tick = f.bp(n.sample(), 2600.0, 1.2) * (-t / 0.004).exp() * 0.5;
            (body + tick) * att
        })
        .collect();
    fade_tail(&mut out, 0.05);
    out
}

/// One shake of a shaker (or maracas): a burst of high noise.
pub fn shaker(vel: f32, seed: u32) -> Vec<f32> {
    let mut n = Noise::new(seed);
    let (mut bp, mut hp) = (Svf::default(), Svf::default());
    (0..samples(0.09))
        .map(|k| {
            let t = k as f32 / SRF;
            hp.hp(bp.bp(n.sample(), 5200.0, 0.9), 3500.0, 0.7) * ad(t, 0.012, 0.028) * vel
        })
        .collect()
}

/// A cajón: `bass` is the low centre hit, otherwise the snappy edge slap.
pub fn cajon(bass: bool, seed: u32) -> Vec<f32> {
    let mut n = Noise::new(seed);
    let (mut o, mut f) = (Osc::default(), Svf::default());
    (0..samples(0.3))
        .map(|k| {
            let t = k as f32 / SRF;
            if bass {
                let hz = 62.0 + 70.0 * (-t / 0.025).exp();
                soft_clip(o.sine(hz) * (-t / 0.16).exp() * 1.4)
                    + f.lp(n.sample(), 900.0, 0.8) * (-t / 0.01).exp() * 0.4
            } else {
                let snap = f.bp(n.sample(), 2300.0, 1.0) * (-t / 0.045).exp() * 1.3;
                snap + o.sine(205.0) * (-t / 0.05).exp() * 0.35
            }
        })
        .collect()
}

fn fade_tail(b: &mut [f32], seconds: f32) {
    let n = b.len();
    let k = samples(seconds).min(n).max(1);
    for (i, s) in b.iter_mut().enumerate().skip(n - k) {
        *s *= (n - i) as f32 / k as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Estimate the pitch by autocorrelation (the lag that best repeats).
    fn pitch(b: &[f32]) -> f32 {
        let s = &b[samples(0.05)..samples(0.25)];
        let corr = |lag: usize| -> f32 { s.iter().zip(&s[lag..]).map(|(a, b)| a * b).sum() };
        let lags = (SRF / 1200.0) as usize..(SRF / 50.0) as usize;
        let best = lags.max_by(|&a, &b| corr(a).total_cmp(&corr(b))).unwrap();
        // Prefer the shortest lag that repeats nearly as well (not 2x the period).
        let peak = corr(best);
        let first = (best / 3..best)
            .find(|&l| corr(l) > 0.9 * peak && corr(l) >= corr(l - 1) && corr(l) >= corr(l + 1))
            .unwrap_or(best);
        // Parabolic interpolation around the peak, for sub-sample accuracy.
        let (y0, y1, y2) = (corr(first - 1), corr(first), corr(first + 1));
        let shift = 0.5 * (y0 - y2) / (y0 - 2.0 * y1 + y2);
        SRF / (first as f32 + shift)
    }

    #[test]
    fn pluck_is_in_tune_and_decays() {
        for note in [43.0, 55.0, 67.0, 74.0] {
            let hz = midi_hz(note);
            let b = pluck(hz, 1.0, 0.3, 0.996, 7);
            let p = pitch(&b);
            // Within about 10 cents.
            assert!((p / hz - 1.0).abs() < 0.006, "note {note}: {p} Hz vs {hz}");
            let early = b[..samples(0.1)].iter().map(|x| x.abs()).sum::<f32>();
            let late = b[samples(0.8)..samples(0.9)]
                .iter()
                .map(|x| x.abs())
                .sum::<f32>();
            assert!(late < early, "note {note} should decay");
        }
    }

    #[test]
    fn voices_are_bounded_and_audible() {
        let hz = midi_hz(72.0);
        let all = [
            pluck(hz, 0.5, 0.6, 0.995, 1),
            brass(hz, 0.4),
            bowed(hz, 0.4),
            marimba(hz, 2),
            shaker(1.0, 3),
            cajon(true, 4),
            cajon(false, 5),
        ];
        for (i, b) in all.iter().enumerate() {
            let peak = b.iter().fold(0.0f32, |m, s| m.max(s.abs()));
            assert!(b.iter().all(|s| s.is_finite()), "voice {i}");
            assert!((0.02..4.0).contains(&peak), "voice {i} peak {peak}");
        }
    }
}
