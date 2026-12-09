//! Key auto-repeat. macroquad's `is_key_pressed` ignores OS repeat events, so
//! held arrows/backspace would only fire once. Pure timing logic.

pub const DELAY: f32 = 0.42;
pub const INTERVAL: f32 = 0.033;

#[derive(Debug, Default, Clone)]
pub struct Repeat {
    held: f32,
    next: f32,
}

impl Repeat {
    /// Call every frame. Returns how many times the action should fire.
    pub fn tick(&mut self, pressed: bool, down: bool, dt: f32) -> u32 {
        if pressed {
            self.held = 0.0;
            self.next = DELAY;
            return 1;
        }
        if !down {
            self.held = 0.0;
            return 0;
        }
        self.held += dt;
        let mut fires = 0;
        while self.held >= self.next && fires < 8 {
            fires += 1;
            self.next += INTERVAL;
        }
        fires
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_once_then_repeats_after_delay() {
        let mut r = Repeat::default();
        assert_eq!(r.tick(true, true, 0.016), 1);
        assert_eq!(r.tick(false, true, 0.2), 0);
        assert_eq!(r.tick(false, true, 0.2), 0);
        assert!(r.tick(false, true, 0.1) >= 1);
        assert_eq!(r.tick(false, false, 0.1), 0);
    }
}
