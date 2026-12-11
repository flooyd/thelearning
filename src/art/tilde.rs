//! Tilde, Lupita's sidekick on the Spanish track (Doc's counterpart): the
//! little wave that sits on the ñ, come to life. A thick green "~" stroke
//! that floats, wiggles as it moves, and wears two eyes on its front
//! hump. Happy, it bounces and its tips curl up; alert, it stands tall.
//!
//! At scale 1 it's about 44 px wide.

use super::doc::Mood;
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

#[derive(Debug, Clone, Default)]
pub struct TildePose {
    pub time: f32,
    pub talking: bool,
    /// Facing: -1 left .. 1 right.
    pub look: f32,
    /// Horizontal velocity (px/s): it leans and wiggles faster.
    pub vx: f32,
    pub mood: Mood,
}

impl TildePose {
    fn blink(&self) -> f32 {
        let p = (self.time + 0.7) % 3.6;
        if p < 0.12 {
            (p / 0.06 - 1.0).abs()
        } else {
            1.0
        }
    }
}

/// Height above the ground where its speech bubble should start (scale 1).
pub const HEAD_ROOM: f32 = 74.0;

/// Draw Tilde floating above `ground` (its shadow goes there).
pub fn draw_tilde(ground: Vec2, s: f32, p: &TildePose) {
    let f = if p.look < 0.0 { -1.0 } else { 1.0 };
    let happy = p.mood == Mood::Happy;
    let alert = p.mood == Mood::Alert;
    let bob = (p.time * 2.6).sin();
    let bounce = if happy {
        (p.time * 9.0).sin().abs() * 6.0
    } else {
        0.0
    };
    let hover = (40.0 + bob * 4.0 + bounce) * s;
    let c = ground - vec2(0.0, hover);
    let lean = (p.vx / 300.0).clamp(-1.0, 1.0) * 0.25;

    draw_ellipse(
        ground.x,
        ground.y,
        16.0 * s * (1.0 - bob * 0.08),
        4.0 * s,
        0.0,
        SHADOW,
    );
    draw_glow(c, 30.0 * s, ES_GREEN, 0.28 + 0.06 * bob);

    // The wave: a sine stroke from tip to tip. It ripples along, faster
    // when moving or talking; alert, it's taller.
    let speed = 3.0 + p.vx.abs() / 60.0 + if p.talking { 3.0 } else { 0.0 };
    let amp = if alert { 11.0 } else { 8.0 } * s;
    let half = 22.0 * s;
    let n = 24;
    let pts: Vec<Vec2> = (0..=n)
        .map(|i| {
            let t = i as f32 / n as f32;
            let x = (t * 2.0 - 1.0) * half;
            // One full wave: up on the front half, down on the back
            // (mirrored by facing), plus a ripple.
            let phase = t * std::f32::consts::TAU;
            let mut y = -phase.sin() * amp * f;
            y += (p.time * speed - t * 6.0).sin() * 1.6 * s;
            // Happy: the tips curl up.
            if happy {
                let edge = (t * 2.0 - 1.0).abs();
                y -= edge.powi(3) * 6.0 * s;
            }
            let v = vec2(x, y);
            c + vec2(v.x - v.y * lean, v.y + v.x * lean)
        })
        .collect();
    let width = 11.0 * s;
    for (wdt, col) in [(width + 4.4 * s, LUPITA_INK), (width, ES_GREEN)] {
        for w in pts.windows(2) {
            draw_line(w[0].x, w[0].y, w[1].x, w[1].y, wdt, col);
        }
        for q in &pts {
            draw_circle(q.x, q.y, wdt / 2.0, col);
        }
    }
    // A light streak along the top of the stroke.
    for w in pts.windows(2).step_by(2) {
        let up = vec2(0.0, -width * 0.22);
        draw_line(
            w[0].x + up.x,
            w[0].y + up.y,
            w[1].x + up.x,
            w[1].y + up.y,
            2.0 * s,
            with_alpha(ES_GREEN_LIGHT, 0.7),
        );
    }

    // The face lives on the front hump (the highest point).
    let hump = pts
        .iter()
        .copied()
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap_or(c);
    let face = hump + vec2(0.0, 1.0 * s);
    let blink = p.blink();
    for side in [-1.0, 1.0] {
        let e = face + vec2(side * 3.6 * s + f * 1.0 * s, -0.5 * s);
        if happy {
            // ^ ^ eyes.
            draw_line(
                e.x - 2.0 * s,
                e.y + 1.0 * s,
                e.x,
                e.y - 1.2 * s,
                1.4 * s,
                LUPITA_INK,
            );
            draw_line(
                e.x,
                e.y - 1.2 * s,
                e.x + 2.0 * s,
                e.y + 1.0 * s,
                1.4 * s,
                LUPITA_INK,
            );
        } else {
            draw_circle(e.x, e.y, 2.6 * s, BONE);
            if blink > 0.3 {
                draw_ellipse(
                    e.x + f * 0.6 * s,
                    e.y,
                    1.5 * s,
                    1.9 * s * blink,
                    0.0,
                    LUPITA_INK,
                );
            } else {
                draw_line(e.x - 2.0 * s, e.y, e.x + 2.0 * s, e.y, 1.2 * s, LUPITA_INK);
            }
        }
    }
    // A little mouth just under the eyes, opening as it talks.
    let m = face + vec2(f * 1.0 * s, 4.0 * s);
    let open = if p.talking {
        ((p.time * 15.0).sin() * 0.5 + 0.5) * 1.8 * s
    } else {
        0.0
    };
    if open > 0.3 * s {
        draw_ellipse(m.x, m.y, 2.0 * s, open, 0.0, LUPITA_INK);
    } else {
        draw_line(
            m.x - 1.6 * s,
            m.y,
            m.x + 1.6 * s,
            m.y + 0.4 * s,
            1.1 * s,
            LUPITA_INK,
        );
    }
    // Sparkles trailing behind it.
    for i in 0..3 {
        let t = (p.time * 0.8 + i as f32 / 3.0) % 1.0;
        let at = c + vec2(
            -f * (half + t * 14.0 * s),
            (i as f32 - 1.0) * 6.0 * s - t * 6.0 * s,
        );
        draw_circle(
            at.x,
            at.y,
            (1.0 - t) * 1.8 * s,
            with_alpha(ES_GREEN_LIGHT, 1.0 - t),
        );
    }
}
