//! Screen shake. Events add *trauma* (0..1); it decays over about a second
//! and the shake grows with its square, so small knocks stay subtle and big
//! hits really land. [`offset`] moves the whole frame (`view::begin_frame`).
//! The player can turn it off (Settings → Screen shake).

use macroquad::math::{Vec2, vec2};
use std::cell::Cell;

/// Trauma lost per second.
const DECAY: f32 = 1.4;
/// Pixels (virtual) of offset at full trauma.
const MAX_PX: f32 = 14.0;

/// The pure model, testable without a window.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Shake {
    pub trauma: f32,
    time: f32,
}

impl Shake {
    pub fn add(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }

    pub fn update(&mut self, dt: f32) {
        self.time += dt;
        self.trauma = (self.trauma - DECAY * dt).max(0.0);
    }

    /// Smooth pseudo-random wobble (sums of incommensurate sines: no
    /// frame-to-frame jitter), scaled by trauma².
    pub fn offset(&self) -> Vec2 {
        let k = self.trauma * self.trauma * MAX_PX;
        if k < 0.05 {
            return Vec2::ZERO;
        }
        let t = self.time;
        let x = (t * 47.0).sin() * 0.6 + (t * 83.0 + 1.3).sin() * 0.4;
        let y = (t * 59.0 + 0.7).sin() * 0.6 + (t * 97.0 + 2.1).sin() * 0.4;
        vec2(x, y) * k
    }
}

thread_local! {
    static SHAKE: Cell<Shake> = const { Cell::new(Shake { trauma: 0.0, time: 0.0 }) };
    static ENABLED: Cell<bool> = const { Cell::new(true) };
}

/// Knock the screen: 0.2 a bump, 0.4 a hit, 0.7 a boss falling.
pub fn shake(amount: f32) {
    if ENABLED.with(Cell::get) {
        SHAKE.with(|s| {
            let mut v = s.get();
            v.add(amount);
            s.set(v);
        });
    }
}

/// Once per frame, from the main loop.
pub fn update(dt: f32) {
    SHAKE.with(|s| {
        let mut v = s.get();
        v.update(dt);
        s.set(v);
    });
}

/// This frame's screen offset (zero when shake is off).
pub fn offset() -> Vec2 {
    SHAKE.with(Cell::get).offset()
}

/// From the player's settings; turning it off also stops a shake at once.
pub fn set_enabled(on: bool) {
    ENABLED.with(|e| e.set(on));
    if !on {
        SHAKE.with(|s| s.set(Shake::default()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trauma_clamps_and_decays_to_rest() {
        let mut s = Shake::default();
        s.add(0.7);
        s.add(0.7);
        assert_eq!(s.trauma, 1.0);
        s.update(0.1);
        assert!(s.offset().length() <= MAX_PX * 1.01);
        for _ in 0..60 {
            s.update(1.0 / 60.0);
        }
        assert_eq!(s.trauma, 0.0);
        assert_eq!(s.offset(), Vec2::ZERO);
    }

    #[test]
    fn small_knocks_are_much_gentler_than_big_hits() {
        let peak = |amount: f32| {
            let mut s = Shake::default();
            s.add(amount);
            (0..30)
                .map(|_| {
                    s.update(1.0 / 240.0);
                    s.offset().length()
                })
                .fold(0.0f32, f32::max)
        };
        assert!(peak(0.2) * 6.0 < peak(0.7));
    }
}
