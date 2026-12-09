//! Bugs: small compiler-error beetles that roam the dungeon. Catch one and
//! it asks a quiz. Seen from the side like Ferris, facing left or right.

use super::palette::*;
use macroquad::prelude::*;

#[derive(Debug, Clone, Default)]
pub struct BugPose {
    pub time: f32,
    /// Advances while scuttling: drives the legs.
    pub walk_phase: f32,
    /// 0 = still .. 1 = full speed.
    pub walk_amount: f32,
    /// -1 = facing left, 1 = right.
    pub facing: f32,
    /// 0 .. 1: squashed flat (answered right).
    pub squash: f32,
}

impl BugPose {
    pub fn update(&mut self, dt: f32, vel: Vec2) {
        self.time += dt;
        let speed = vel.length();
        self.walk_amount += ((speed / 80.0).min(1.0) - self.walk_amount) * (dt * 10.0).min(1.0);
        self.walk_phase += dt * (6.0 + speed * 0.2);
        if vel.x.abs() > 1.0 {
            self.facing = vel.x.signum();
        }
        if self.facing == 0.0 {
            self.facing = 1.0;
        }
    }
}

/// Draw a bug standing at `pos` (its centre, about 12·s above its feet).
pub fn draw_bug(pos: Vec2, s: f32, p: &BugPose) {
    let f = if p.facing < 0.0 { -1.0 } else { 1.0 };
    let sq = p.squash;
    let (sx, sy) = (1.0 + 0.35 * sq, 1.0 - 0.7 * sq);
    let bob = (p.walk_phase * 2.0).sin().abs() * 1.5 * s * p.walk_amount * (1.0 - sq);
    let c = pos + vec2(0.0, -bob + 6.0 * s * sq);
    let feet_y = pos.y + 12.0 * s;

    draw_ellipse(pos.x, feet_y, 20.0 * s * sx, 4.0 * s, 0.0, SHADOW);

    let head = c + vec2(f * 15.0 * s * sx, 2.0 * s * sy);
    let body = (16.0 * s * sx, 11.0 * s * sy);
    // Legs: three, scuttling in alternation; splayed flat when squashed.
    let legs = |col: Color, w: f32| {
        for k in 0..3 {
            let x = c.x + f * (k as f32 - 1.0) * 8.0 * s * sx;
            let phase = p.walk_phase * 2.0 + k as f32 * 2.1;
            let swing = phase.sin() * 4.0 * s * p.walk_amount;
            let hip = vec2(x, c.y + 4.0 * s * sy);
            let foot = vec2(
                x + swing + (k as f32 - 1.0) * 7.0 * s * sq,
                feet_y - (phase.cos().max(0.0) * 2.5 * s * p.walk_amount),
            );
            let knee = (hip + foot) / 2.0 + vec2(f * 2.0 * s, -3.0 * s * (1.0 - sq));
            draw_line(hip.x, hip.y, knee.x, knee.y, w, col);
            draw_line(knee.x, knee.y, foot.x, foot.y, w, col);
        }
    };
    legs(BUG_DEEP, 4.6 * s);
    legs(BUG_LEG, 2.2 * s);

    // Antennae, twitching.
    let tw = (p.time * 9.0).sin() * 2.0 * s;
    for (k, lift) in [(0.0, 0.0), (1.0, 3.0)] {
        let base = head + vec2(f * 2.0 * s, -5.0 * s * sy);
        let tip = base
            + vec2(
                f * (9.0 + 3.0 * k) * s,
                (-10.0 + lift + tw * (1.0 - k)) * s * sy,
            );
        draw_line(base.x, base.y, tip.x, tip.y, 3.4 * s, BUG_DEEP);
        draw_line(base.x, base.y, tip.x, tip.y, 1.4 * s, BUG_LEG);
        draw_circle(tip.x, tip.y, 2.2 * s, BUG_SHELL_LIGHT);
    }

    // Outline, then fills.
    let o = 2.0 * s;
    draw_ellipse(c.x, c.y, body.0 + o, body.1 + o, 0.0, BUG_DEEP);
    draw_circle(head.x, head.y, 7.5 * s * sy.max(0.5) + o, BUG_DEEP);
    draw_circle(head.x, head.y, 7.5 * s * sy.max(0.5), BUG_LEG);
    draw_ellipse(c.x, c.y, body.0, body.1, 0.0, BUG_SHELL);
    // Shell: a lighter dome, the wing seam, two spots.
    draw_ellipse(
        c.x - f * 2.0 * s,
        c.y - 3.0 * s * sy,
        body.0 * 0.8,
        body.1 * 0.55,
        0.0,
        BUG_SHELL_LIGHT,
    );
    draw_line(
        c.x + f * 10.0 * s * sx,
        c.y - body.1 * 0.9,
        c.x - f * 6.0 * s * sx,
        c.y + body.1 * 0.7,
        1.6 * s,
        BUG_DEEP,
    );
    for (dx, dy) in [(-6.0, -2.0), (3.0, 3.0)] {
        draw_circle(
            c.x + f * dx * s * sx,
            c.y + dy * s * sy,
            2.2 * s * sy.max(0.4),
            BUG_DEEP,
        );
    }
    draw_ellipse(
        c.x - f * 6.0 * s,
        c.y - 6.0 * s * sy,
        4.0 * s,
        1.8 * s * sy,
        0.0,
        with_alpha(BONE, 0.55),
    );

    // Eyes: big and shifty, or crossed out once squashed.
    let eye = head + vec2(f * 3.0 * s, -1.5 * s * sy);
    if sq > 0.5 {
        for d in [-1.0, 1.0] {
            draw_line(
                eye.x - 2.5 * s,
                eye.y - 2.5 * s * d,
                eye.x + 2.5 * s,
                eye.y + 2.5 * s * d,
                1.4 * s,
                BONE,
            );
        }
    } else {
        draw_circle(eye.x, eye.y, 3.2 * s, BONE);
        let look = (p.time * 1.3).sin() * 0.8 * s;
        draw_circle(eye.x + f * 1.0 * s + look, eye.y, 1.6 * s, BUG_DEEP);
    }
}
