//! Ferris the crab, drawn entirely from primitives so it is crisp at any
//! scale and every part can be animated. No textures.
//!
//! Drawing happens in two passes: an *outline* pass (every shape inflated and
//! drawn in `FERRIS_DEEP`) then a *fill* pass. That gives a clean ink outline
//! around the whole silhouette instead of around each overlapping part.

use super::palette::*;
use macroquad::prelude::*;

/// Animation state. Owned by whoever controls Ferris (player, cutscene, title
/// screen); `update` advances it, `draw_ferris` renders it.
#[derive(Debug, Clone)]
pub struct FerrisPose {
    /// Seconds since spawn: drives idle breathing and blinking.
    pub time: f32,
    /// Advances while walking: drives leg cycle and bob.
    pub walk_phase: f32,
    /// 0.0 = still, 1.0 = full walking speed (blended for smooth start/stop).
    pub walk_amount: f32,
    /// -1.0 = facing left, 1.0 = right (blended; used for eye look + lean).
    pub facing: f32,
    /// 1.0 right after a claw snap, decays to 0.
    pub snap: f32,
    /// Squash/stretch impulse (positive = squashed), decays to 0.
    pub squash: f32,
    /// 1.0 = celebrating (claws up, bouncing), decays to 0.
    pub joy: f32,
    /// 1.0 = a spectral clone (Clone ability): colours wash toward teal.
    pub ghost: f32,
}

impl Default for FerrisPose {
    fn default() -> Self {
        Self {
            time: 0.0,
            walk_phase: 0.0,
            walk_amount: 0.0,
            facing: 1.0,
            snap: 0.0,
            squash: 0.0,
            joy: 0.0,
            ghost: 0.0,
        }
    }
}

impl FerrisPose {
    /// `velocity` in pixels/sec, `max_speed` used to normalize walk amount.
    pub fn update(&mut self, dt: f32, velocity: Vec2, max_speed: f32) {
        self.time += dt;
        let speed = velocity.length();
        let target = (speed / max_speed).clamp(0.0, 1.0);
        let was_walking = self.walk_amount > 0.3;
        self.walk_amount += (target - self.walk_amount) * (dt * 12.0).min(1.0);
        self.walk_phase += dt * (6.0 + 10.0 * self.walk_amount) * self.walk_amount;
        if velocity.x.abs() > 1.0 {
            let target_facing = velocity.x.signum();
            self.facing += (target_facing - self.facing) * (dt * 10.0).min(1.0);
        }
        // Little landing squash when stopping.
        if was_walking && self.walk_amount <= 0.3 {
            self.squash = 0.18;
        }
        self.snap = (self.snap - dt * 3.0).max(0.0);
        self.joy = (self.joy - dt * 0.6).max(0.0);
        self.squash *= (1.0 - dt * 10.0).max(0.0);
    }

    pub fn trigger_snap(&mut self) {
        self.snap = 1.0;
        self.squash = 0.12;
    }

    pub fn trigger_joy(&mut self) {
        self.joy = 1.0;
        self.squash = -0.2;
    }

    fn blink(&self) -> f32 {
        // Blink for ~0.12s every ~3.7s; returns eye openness 0..1.
        let p = self.time % 3.7;
        if p < 0.12 {
            (p / 0.06 - 1.0).abs()
        } else {
            1.0
        }
    }
}

/// Body-relative geometry, computed once per frame and shared by both passes.
struct Rig {
    c: Vec2,
    s: f32,
    body_w: f32,
    body_h: f32,
    legs: [(Vec2, Vec2, Vec2); 6],
    claws: [(Vec2, Vec2, f32); 2], // (shoulder, claw center, pointing angle rad)
    pinch: f32,
}

fn rig(pos: Vec2, scale: f32, p: &FerrisPose) -> Rig {
    let s = scale;
    let walk = p.walk_amount;
    let breathe = (p.time * 2.2).sin() * 0.025 * (1.0 - walk);
    let bob = -(p.walk_phase * 2.0).sin().abs() * 2.5 * s * walk;
    let hop = -((p.time * 9.0).sin().abs()) * 8.0 * s * p.joy;
    let sq = p.squash + breathe;
    let c = pos + vec2(0.0, bob + hop);
    let body_w = 28.0 * s * (1.0 + sq);
    let body_h = 19.0 * s * (1.0 - sq);

    let mut legs = [(Vec2::ZERO, Vec2::ZERO, Vec2::ZERO); 6];
    for i in 0..3 {
        for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let fi = i as f32;
            // Alternate gait: opposite legs out of phase.
            let phase = p.walk_phase * 2.0
                + fi * 2.1
                + if side > 0.0 {
                    std::f32::consts::PI
                } else {
                    0.0
                };
            let lift = phase.sin().max(0.0) * 4.0 * s * walk;
            let swing = phase.cos() * 3.0 * s * walk;
            let hip = c + vec2(side * (body_w * 0.55 + fi * 3.0 * s), (4.0 + fi * 3.5) * s);
            let knee = hip + vec2(side * (9.0 + fi * 1.5) * s + swing, (-3.0 + fi) * s - lift);
            let foot = knee + vec2(side * 4.0 * s + swing * 0.5, (12.0 - fi) * s - lift * 0.3);
            legs[i * 2 + k] = (hip, knee, foot);
        }
    }

    let wave = (p.time * 10.0).sin() * p.joy;
    let mut claws = [(Vec2::ZERO, Vec2::ZERO, 0.0); 2];
    for (k, side) in [-1.0f32, 1.0].into_iter().enumerate() {
        let raise = 4.0 * s * p.snap + 10.0 * s * p.joy;
        let shoulder = c + vec2(side * body_w * 0.82, -2.0 * s);
        let claw = shoulder + vec2(side * (9.0 * s + wave * 2.0 * s), -(12.0 * s + raise));
        let angle = (claw - shoulder).to_angle();
        claws[k] = (shoulder, claw, angle);
    }
    // Pinch gap: open at rest, slams shut on snap.
    let pinch = 0.55 - 0.5 * (p.snap * std::f32::consts::PI).sin().max(0.0);
    Rig {
        c,
        s,
        body_w,
        body_h,
        legs,
        claws,
        pinch,
    }
}

/// Draw Ferris centered at `pos` (body center). `scale` 1.0 ≈ 64px wide.
pub fn draw_ferris(pos: Vec2, scale: f32, pose: &FerrisPose) {
    let r = rig(pos, scale, pose);
    let s = r.s;

    // Ground shadow (not outlined, not bobbing).
    draw_ellipse(pos.x, pos.y + 22.0 * s, 32.0 * s, 6.0 * s, 0.0, SHADOW);

    // Pass 1: outline. Pass 2: fill.
    for (grow, outline) in [(2.2 * s, true), (0.0, false)] {
        let ghost = |c: Color| {
            let k = pose.ghost * 0.6;
            Color::new(
                c.r + (RUNE_GLOW.r - c.r) * k,
                c.g + (RUNE_GLOW.g - c.g) * k,
                c.b + (RUNE_GLOW.b - c.b) * k,
                c.a,
            )
        };
        let col = |c: Color| ghost(if outline { FERRIS_DEEP } else { c });

        // Legs.
        for &(hip, knee, foot) in &r.legs {
            let t = 4.2 * s + grow * 2.0;
            draw_line(hip.x, hip.y, knee.x, knee.y, t, col(FERRIS_DARK));
            draw_line(knee.x, knee.y, foot.x, foot.y, t * 0.85, col(FERRIS_DARK));
            draw_circle(knee.x, knee.y, t * 0.5, col(FERRIS_DARK));
            draw_circle(foot.x, foot.y, t * 0.42, col(FERRIS_DARK));
        }

        // Arms + claws.
        for &(shoulder, claw, angle) in &r.claws {
            let t = 4.5 * s + grow * 2.0;
            draw_line(shoulder.x, shoulder.y, claw.x, claw.y, t, col(FERRIS_DARK));
            let base = 6.5 * s + grow;
            draw_circle(claw.x, claw.y, base, col(FERRIS));
            for dir in [-1.0f32, 1.0] {
                let a = angle + dir * r.pinch;
                let tip = claw + Vec2::from_angle(a) * 7.0 * s;
                draw_ellipse(
                    tip.x,
                    tip.y,
                    6.5 * s + grow,
                    3.2 * s + grow,
                    a.to_degrees(),
                    col(FERRIS),
                );
            }
        }

        // Spikes along the top of the shell.
        let n = 7;
        for i in 0..n {
            let t = i as f32 / (n - 1) as f32;
            let a = (200.0 + 140.0 * t).to_radians();
            let dir = Vec2::from_angle(a);
            let edge = |ang: f32| r.c + vec2(ang.cos() * r.body_w, ang.sin() * r.body_h) * 0.92;
            let spread = 0.17;
            let b1 = edge(a - spread);
            let b2 = edge(a + spread);
            let tip = edge(a) + dir * (7.5 * s + grow * 1.6);
            let push = |v: Vec2| v + (v - r.c).normalize_or_zero() * grow * 0.5;
            draw_triangle(push(b1), push(b2), tip, col(FERRIS));
        }

        // Body.
        draw_ellipse(
            r.c.x,
            r.c.y,
            r.body_w + grow,
            r.body_h + grow,
            0.0,
            col(FERRIS),
        );
    }

    // Shading on top of the fill (no outline).
    draw_ellipse(
        r.c.x,
        r.c.y + 7.0 * s,
        r.body_w * 0.82,
        r.body_h * 0.42,
        0.0,
        with_alpha(FERRIS_DARK, 0.55),
    );
    draw_ellipse(
        r.c.x - 9.0 * s,
        r.c.y - 8.0 * s,
        10.0 * s,
        4.5 * s,
        -18.0,
        with_alpha(FERRIS_LIGHT, 0.9),
    );
    draw_ellipse(
        r.c.x - 12.0 * s,
        r.c.y - 10.0 * s,
        3.5 * s,
        1.8 * s,
        -18.0,
        FERRIS_SHINE,
    );
    for &(_, claw, _) in &r.claws {
        draw_circle(
            claw.x - 2.0 * s,
            claw.y - 2.0 * s,
            2.0 * s,
            with_alpha(FERRIS_LIGHT, 0.9),
        );
    }

    // Eyes: look toward facing direction, blink occasionally.
    let look = vec2(pose.facing * 1.6 * s, 0.0);
    let open = pose.blink();
    for side in [-1.0f32, 1.0] {
        let e = r.c + vec2(side * 7.5 * s, -5.0 * s) + look;
        if open > 0.15 {
            draw_ellipse(e.x, e.y, 4.3 * s, 4.6 * s * open, 0.0, EYE);
            draw_circle(
                e.x - 1.3 * s + look.x * 0.3,
                e.y - 1.6 * s * open,
                1.5 * s,
                EYE_GLINT,
            );
        } else {
            draw_line(e.x - 4.0 * s, e.y, e.x + 4.0 * s, e.y, 1.6 * s, EYE);
        }
    }

    // Mouth: a small smile, wider when joyful.
    let m = r.c + vec2(look.x * 0.6, 1.5 * s);
    let width = 25.0 + 30.0 * pose.joy;
    draw_arc(
        m.x,
        m.y,
        16,
        3.5 * s,
        90.0 - width - 20.0,
        1.4 * s,
        2.0 * (width + 20.0),
        EYE,
    );
}
