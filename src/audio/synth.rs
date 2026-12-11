//! Tiny DSP toolkit for offline synthesis. Pure Rust, no macroquad, so it
//! can be unit-tested and used from a background thread.

use std::f32::consts::{PI, TAU};

pub const SR: u32 = 44_100;
pub const SRF: f32 = SR as f32;

pub fn midi_hz(note: f32) -> f32 {
    440.0 * 2f32.powf((note - 69.0) / 12.0)
}

/// Deterministic xorshift noise in -1..1 (same song every run).
#[derive(Clone)]
pub struct Noise(u32);

impl Noise {
    pub fn new(seed: u32) -> Self {
        Self(seed.max(1))
    }
    pub fn sample(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// PolyBLEP residual: removes most aliasing from saw/square edges.
fn poly_blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let t = t / dt;
        t + t - t * t - 1.0
    } else if t > 1.0 - dt {
        let t = (t - 1.0) / dt;
        t * t + t + t + 1.0
    } else {
        0.0
    }
}

/// Band-limited oscillator. `phase` in 0..1.
#[derive(Clone, Default)]
pub struct Osc {
    pub phase: f32,
}

impl Osc {
    pub fn with_phase(phase: f32) -> Self {
        Self { phase }
    }

    fn advance(&mut self, hz: f32) -> (f32, f32) {
        let dt = (hz / SRF).min(0.5);
        let t = self.phase;
        self.phase = (self.phase + dt).fract();
        (t, dt)
    }

    pub fn sine(&mut self, hz: f32) -> f32 {
        let (t, _) = self.advance(hz);
        (t * TAU).sin()
    }

    pub fn saw(&mut self, hz: f32) -> f32 {
        let (t, dt) = self.advance(hz);
        2.0 * t - 1.0 - poly_blep(t, dt)
    }

    /// Pulse with duty cycle `duty` (0.5 = square).
    pub fn pulse(&mut self, hz: f32, duty: f32) -> f32 {
        let (t, dt) = self.advance(hz);
        let mut v = if t < duty { 1.0 } else { -1.0 };
        v += poly_blep(t, dt);
        v -= poly_blep((t + 1.0 - duty).fract(), dt);
        v
    }

    pub fn triangle(&mut self, hz: f32) -> f32 {
        let (t, _) = self.advance(hz);
        4.0 * (t - 0.5).abs() - 1.0
    }
}

/// Topology-preserving state-variable filter (Zavalishin). Stable under fast
/// cutoff modulation.
#[derive(Clone, Default)]
pub struct Svf {
    ic1: f32,
    ic2: f32,
}

pub struct SvfOut {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Svf {
    /// `q` ~0.5 (soft) .. 10 (very resonant).
    pub fn process(&mut self, x: f32, cutoff: f32, q: f32) -> SvfOut {
        let g = (PI * cutoff.clamp(20.0, SRF * 0.45) / SRF).tan();
        let k = 1.0 / q.max(0.3);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        SvfOut {
            low: v2,
            band: v1,
            high: x - k * v1 - v2,
        }
    }

    pub fn lp(&mut self, x: f32, cutoff: f32, q: f32) -> f32 {
        self.process(x, cutoff, q).low
    }
    pub fn bp(&mut self, x: f32, cutoff: f32, q: f32) -> f32 {
        self.process(x, cutoff, q).band
    }
    pub fn hp(&mut self, x: f32, cutoff: f32, q: f32) -> f32 {
        self.process(x, cutoff, q).high
    }
}

/// Attack / exponential-decay envelope at time `t` seconds.
pub fn ad(t: f32, attack: f32, decay: f32) -> f32 {
    if t < 0.0 {
        0.0
    } else if t < attack {
        t / attack
    } else {
        (-(t - attack) / decay).exp()
    }
}

/// Linear ADSR with note length `len` (release starts at `len`).
pub fn adsr(t: f32, len: f32, a: f32, d: f32, s: f32, r: f32) -> f32 {
    let env_at = |t: f32| {
        if t < a {
            t / a
        } else if t < a + d {
            1.0 - (1.0 - s) * (t - a) / d
        } else {
            s
        }
    };
    if t < 0.0 {
        0.0
    } else if t < len {
        env_at(t)
    } else {
        let rel = 1.0 - (t - len) / r;
        if rel <= 0.0 { 0.0 } else { env_at(len) * rel }
    }
}

/// Equal-power pan: -1 = left, 1 = right.
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let a = (pan.clamp(-1.0, 1.0) + 1.0) * PI / 4.0;
    (a.cos(), a.sin())
}

pub fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

/// Encode interleaved f32 samples (-1..1) as a 16-bit PCM WAV file.
pub fn wav_bytes(samples: &[f32], channels: u16) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data_len as usize);
    let byte_rate = SR * channels as u32 * 2;
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&channels.to_le_bytes());
    b.extend_from_slice(&SR.to_le_bytes());
    b.extend_from_slice(&byte_rate.to_le_bytes());
    b.extend_from_slice(&(channels * 2).to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        b.extend_from_slice(&v.to_le_bytes());
    }
    b
}

/// A stereo-linked compressor over interleaved samples: above `threshold`
/// (linear) the level rises at `1/ratio`; fast attack, slower release.
pub fn compress(stereo: &mut [f32], threshold: f32, ratio: f32) {
    let att = 1.0 - (-1.0 / (0.0004 * SRF)).exp();
    let rel = 1.0 - (-1.0 / (0.12 * SRF)).exp();
    let mut env = 0.0f32;
    for f in stereo.as_chunks_mut::<2>().0 {
        let level = f[0].abs().max(f[1].abs());
        env += (level - env) * if level > env { att } else { rel };
        if env > threshold {
            let gain = (threshold * (env / threshold).powf(1.0 / ratio)) / env;
            f[0] *= gain;
            f[1] *= gain;
        }
    }
}

/// Scale so the loudest sample hits `peak`.
pub fn normalize(samples: &mut [f32], peak: f32) {
    let max = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if max > 1e-6 {
        let k = peak / max;
        samples.iter_mut().for_each(|s| *s *= k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midi_reference_pitches() {
        assert!((midi_hz(69.0) - 440.0).abs() < 1e-3);
        assert!((midi_hz(57.0) - 220.0).abs() < 1e-3);
    }

    #[test]
    fn oscillators_stay_bounded() {
        let mut o = Osc::default();
        for i in 0..10_000 {
            let hz = 50.0 + i as f32;
            assert!(o.saw(hz).abs() <= 1.5);
            assert!(o.pulse(hz, 0.3).abs() <= 2.5);
        }
    }

    #[test]
    fn lowpass_attenuates_high_frequencies() {
        let (mut f, mut o) = (Svf::default(), Osc::default());
        let mut energy = 0.0;
        for _ in 0..SR as usize / 10 {
            energy += f.lp(o.sine(8000.0), 300.0, 0.7).powi(2);
        }
        assert!(energy / (SR as f32 / 10.0) < 0.01);
    }

    #[test]
    fn wav_header_is_valid() {
        let w = wav_bytes(&[0.0, 0.5, -0.5, 1.0], 2);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(u32::from_le_bytes(w[40..44].try_into().unwrap()), 8);
    }

    #[test]
    fn envelopes() {
        assert_eq!(ad(-1.0, 0.01, 0.1), 0.0);
        assert!((ad(0.01, 0.01, 0.1) - 1.0).abs() < 1e-6);
        assert!(adsr(2.0, 1.0, 0.1, 0.1, 0.5, 0.5) == 0.0);
    }
}
