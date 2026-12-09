//! Doc's behaviour, as pure logic: following Ferris around and talking with
//! typewriter text. Drawing is `art::doc`; the explore scene owns both.

use macroquad::math::{Vec2, vec2};

/// Where Doc hovers relative to Ferris: beside and a little behind.
const SIDE: f32 = 52.0;
const BACK: f32 = -10.0;
/// Spring stiffness (1/s²). Damping is set for a slight, friendly overshoot.
const K: f32 = 30.0;
const DAMP: f32 = 8.0;

/// A point that trails a leader with a soft spring (Doc's ground position).
#[derive(Debug, Clone)]
pub struct Follower {
    pub pos: Vec2,
    pub vel: Vec2,
    /// -1 = Doc on Ferris's left, 1 = right. Flips (smoothly, via the
    /// spring) when Ferris turns, so Doc stays behind.
    side: f32,
}

impl Follower {
    pub fn new(leader: Vec2) -> Self {
        Self {
            pos: Self::target(leader, -1.0),
            vel: Vec2::ZERO,
            side: -1.0,
        }
    }

    fn target(leader: Vec2, side: f32) -> Vec2 {
        leader + vec2(side * SIDE, BACK)
    }

    /// `facing` is Ferris's facing (-1 left .. 1 right).
    pub fn update(&mut self, dt: f32, leader: Vec2, facing: f32) {
        // Stay behind Ferris: opposite his facing, with hysteresis.
        if facing > 0.5 {
            self.side = -1.0;
        } else if facing < -0.5 {
            self.side = 1.0;
        }
        let to = Self::target(leader, self.side) - self.pos;
        let acc = to * K - self.vel * DAMP;
        self.vel += acc * dt;
        self.pos += self.vel * dt;
    }

    /// Which way Doc looks: toward Ferris.
    pub fn facing(&self, leader: Vec2) -> f32 {
        if leader.x >= self.pos.x { 1.0 } else { -1.0 }
    }
}

/// Characters per second of the typewriter.
const TYPE_SPEED: f32 = 48.0;
/// Seconds a finished line stays up (plus a bit per character).
const HOLD: f32 = 3.0;

/// One line of speech, revealed a character at a time. Text may use the
/// `ui::rich_wrapped` markup (`code`, **bold**).
#[derive(Debug, Clone)]
pub struct Speech {
    pub text: String,
    /// Characters revealed so far (fractional).
    shown: f32,
    /// Seconds since fully revealed.
    held: f32,
}

impl Speech {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            shown: 0.0,
            held: 0.0,
        }
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn update(&mut self, dt: f32) {
        if self.typing() {
            self.shown = (self.shown + dt * TYPE_SPEED).min(self.len() as f32);
        } else {
            self.held += dt;
        }
    }

    pub fn typing(&self) -> bool {
        (self.shown as usize) < self.len()
    }

    /// Show the whole line now (a key press while typing).
    pub fn skip(&mut self) {
        self.shown = self.len() as f32;
    }

    pub fn done(&self) -> bool {
        self.held > HOLD + self.len() as f32 * 0.03
    }

    /// 0..1 fade for the last half second.
    pub fn alpha(&self) -> f32 {
        let left = HOLD + self.len() as f32 * 0.03 - self.held;
        (left * 2.0).clamp(0.0, 1.0)
    }

    /// The revealed part, with any open `code` / **bold** span closed so the
    /// markup still renders.
    pub fn visible(&self) -> String {
        visible_prefix(&self.text, self.shown as usize)
    }
}

/// The first `n` characters of rich text, with open markup closed.
pub fn visible_prefix(text: &str, n: usize) -> String {
    let mut out: String = text.chars().take(n).collect();
    // A trailing lone `*` may be half of a `**` marker: drop it.
    if out.ends_with('*') && !out.ends_with("**") {
        out.pop();
    }
    // A marker that opens right at the end would make an empty span: drop
    // it; otherwise close what's open.
    if out.matches("**").count() % 2 == 1 {
        if out.ends_with("**") {
            out.truncate(out.len() - 2);
        } else {
            out.push_str("**");
        }
    }
    if out.chars().filter(|&c| c == '`').count() % 2 == 1 {
        if out.ends_with('`') {
            out.pop();
        } else {
            out.push('`');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follower_settles_beside_and_behind_the_leader() {
        let mut f = Follower::new(vec2(0.0, 0.0));
        let leader = vec2(300.0, 100.0);
        for _ in 0..600 {
            f.update(1.0 / 60.0, leader, 1.0);
        }
        // Facing right: Doc settles on the left.
        assert!((f.pos - (leader + vec2(-SIDE, BACK))).length() < 1.0);
        // Turning left moves Doc to the right side.
        for _ in 0..600 {
            f.update(1.0 / 60.0, leader, -1.0);
        }
        assert!(f.pos.x > leader.x);
    }

    #[test]
    fn follower_does_not_fly_off_with_big_steps() {
        let mut f = Follower::new(Vec2::ZERO);
        for _ in 0..200 {
            f.update(1.0 / 20.0, vec2(500.0, 0.0), 1.0); // the clamped max dt
        }
        assert!((f.pos.x - (500.0 - SIDE)).abs() < 5.0);
    }

    #[test]
    fn speech_types_holds_then_ends() {
        let mut s = Speech::new("Hi!");
        assert_eq!(s.visible(), "");
        s.update(1.0 / 48.0 * 2.0 + 0.001);
        assert_eq!(s.visible(), "Hi");
        s.update(1.0);
        assert!(!s.typing() && !s.done());
        assert_eq!(s.visible(), "Hi!");
        for _ in 0..10 {
            s.update(1.0);
        }
        assert!(s.done());
    }

    #[test]
    fn partial_markup_is_closed() {
        assert_eq!(visible_prefix("Press `Tab` now", 8), "Press `T`");
        assert_eq!(visible_prefix("a **bold** b", 5), "a **b**");
        assert_eq!(visible_prefix("a **bold** b", 3), "a ");
        assert_eq!(visible_prefix("a **bold** b", 4), "a ");
        assert_eq!(visible_prefix("Press `Tab`", 7), "Press ");
        assert_eq!(visible_prefix("a **bold** b", 12), "a **bold** b");
    }
}
