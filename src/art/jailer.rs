//! The Jailer, floor 1's boss: a hulking iron warden with a glowing red
//! visor and a ring of brass keys. About two tiles tall at scale 1.
//!
//! The body is a list of [`Shape`]s, drawn twice: inflated in
//! `JAILER_DEEP` (the ink outline around the whole silhouette), then
//! filled. Glows and eyes go on top without an outline.

use super::boss::{BossPose, Shape};
use super::palette::*;
use super::tiles::draw_glow;
use crate::ui::rrect;
use macroquad::prelude::*;

/// Draw the Jailer standing on `feet`.
pub fn draw_jailer(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let breathe = (t * 1.6).sin() * 1.5 * s * alive;
    let shake = (t * 55.0).sin() * 3.5 * s * p.hit;
    let bounce = (t * 16.0).sin().abs() * 3.0 * s * p.laugh;
    let b = feet + vec2(shake, 0.0);

    let hip_y = b.y - 40.0 * s + 16.0 * s * d;
    let sh_y = hip_y - 52.0 * s + breathe - bounce + 6.0 * s * d;
    let head = vec2(b.x + 5.0 * s * d, sh_y - 19.0 * s + 9.0 * s * d);
    let flail = 8.0 * s * p.hit;

    draw_ellipse(feet.x, feet.y, 38.0 * s, 9.0 * s, 0.0, SHADOW);

    // Keys: on the belt, or on the floor once he's beaten.
    let ring = if d > 0.5 {
        vec2(b.x + 44.0 * s, feet.y - 4.0 * s)
    } else {
        vec2(b.x + 25.0 * s, hip_y + 9.0 * s)
    };
    let sway = (t * 2.3).sin() * 0.35 + p.hit * (t * 30.0).sin() * 0.6;

    let mut parts = Vec::new();
    // Legs and boots.
    for side in [-1.0, 1.0] {
        let x = b.x + side * 10.0 * s;
        let knee = vec2(x + side * 2.0 * s, hip_y + (feet.y - hip_y) * 0.5);
        parts.push(Shape::Line(
            vec2(x, hip_y),
            knee,
            13.0 * s,
            JAILER_IRON_DARK,
        ));
        parts.push(Shape::Line(
            knee,
            vec2(x, feet.y - 6.0 * s),
            12.0 * s,
            JAILER_IRON_DARK,
        ));
        parts.push(Shape::Rect(
            Rect::new(x - 9.0 * s, feet.y - 9.0 * s, 18.0 * s, 9.0 * s),
            3.0 * s,
            JAILER_LEATHER,
        ));
    }
    // Arms, behind the torso's edges.
    for side in [-1.0, 1.0] {
        let shoulder = vec2(b.x + side * 33.0 * s, sh_y + 8.0 * s);
        let hand = vec2(
            b.x + side * (40.0 * s + flail),
            hip_y + 4.0 * s - flail * 0.5 + 10.0 * s * d,
        );
        parts.push(Shape::Line(shoulder, hand, 13.0 * s, JAILER_IRON_DARK));
        parts.push(Shape::Circle(hand, 8.5 * s, JAILER_IRON));
    }
    // Torso: broad shoulders, narrower waist.
    parts.push(Shape::Quad(
        [
            vec2(b.x - 33.0 * s, sh_y),
            vec2(b.x + 33.0 * s, sh_y),
            vec2(b.x + 22.0 * s, hip_y),
            vec2(b.x - 22.0 * s, hip_y),
        ],
        JAILER_IRON,
    ));
    parts.push(Shape::Rect(
        Rect::new(b.x - 24.0 * s, hip_y - 7.0 * s, 48.0 * s, 10.0 * s),
        2.0 * s,
        JAILER_LEATHER,
    ));
    // Pauldrons and helmet.
    for side in [-1.0, 1.0] {
        parts.push(Shape::Circle(
            vec2(b.x + side * 32.0 * s, sh_y + 4.0 * s),
            13.0 * s,
            JAILER_IRON_LIGHT,
        ));
    }
    parts.push(Shape::Circle(
        head + vec2(0.0, -8.0 * s),
        17.0 * s,
        JAILER_IRON,
    ));
    parts.push(Shape::Rect(
        Rect::new(head.x - 17.0 * s, head.y - 8.0 * s, 34.0 * s, 26.0 * s),
        5.0 * s,
        JAILER_IRON,
    ));
    parts.push(Shape::Quad(
        [
            head + vec2(-4.0 * s, -23.0 * s),
            head + vec2(0.0, -36.0 * s),
            head + vec2(4.0 * s, -23.0 * s),
            head + vec2(0.0, -20.0 * s),
        ],
        JAILER_IRON_DARK,
    ));
    // The key ring.
    parts.push(Shape::Circle(ring, 7.5 * s, JAILER_BRASS));

    let o = 2.5 * s;
    for part in &parts {
        part.draw(o, Some(JAILER_DEEP));
    }
    for part in &parts {
        part.draw(0.0, None);
    }

    // Details (no outline): chest plate light, rivets, buckle, visor, keys.
    draw_triangle(
        vec2(b.x - 27.0 * s, sh_y + 4.0 * s),
        vec2(b.x - 2.0 * s, sh_y + 4.0 * s),
        vec2(b.x - 17.0 * s, hip_y - 12.0 * s),
        with_alpha(JAILER_IRON_LIGHT, 0.35),
    );
    for i in 0..3 {
        let y = sh_y + (12.0 + i as f32 * 11.0) * s;
        draw_circle(b.x + 12.0 * s, y, 1.6 * s, JAILER_IRON_LIGHT);
    }
    rrect(
        b.x - 5.0 * s,
        hip_y - 6.0 * s,
        10.0 * s,
        8.0 * s,
        1.5 * s,
        JAILER_BRASS,
    );
    draw_circle(
        head.x - 7.0 * s,
        head.y - 14.0 * s,
        4.0 * s,
        with_alpha(JAILER_IRON_LIGHT, 0.5),
    );
    draw_circle(ring.x, ring.y, 4.5 * s, JAILER_DEEP);
    for k in 0..3 {
        let a = std::f32::consts::FRAC_PI_2 + (k as f32 - 1.0) * 0.5 + sway;
        let a = if d > 0.5 {
            a + std::f32::consts::FRAC_PI_2
        } else {
            a
        };
        let dir = Vec2::from_angle(a);
        let top = ring + dir * 7.0 * s;
        let tip = ring + dir * 19.0 * s;
        draw_line(top.x, top.y, tip.x, tip.y, 2.4 * s, JAILER_BRASS);
        let tooth = tip - dir * 3.0 * s + dir.perp() * 3.0 * s;
        draw_line(
            tip.x - dir.x * 3.0 * s,
            tip.y - dir.y * 3.0 * s,
            tooth.x,
            tooth.y,
            2.0 * s,
            JAILER_BRASS,
        );
    }

    // Visor slit and eyes.
    let vy = head.y + 1.0 * s;
    rrect(
        head.x - 13.0 * s,
        vy - 3.5 * s,
        26.0 * s,
        7.0 * s,
        2.0 * s,
        VOID,
    );
    let pulse = 0.85 + 0.15 * (t * 3.0).sin();
    let glow = alive * pulse * (1.0 + p.laugh * 0.5);
    if glow > 0.02 {
        draw_glow(vec2(head.x, vy), 30.0 * s, ERROR_RED, 0.45 * glow);
    }
    for side in [-1.0, 1.0] {
        let c = if alive > 0.3 {
            with_alpha(ERROR_RED, glow.min(1.0))
        } else {
            JAILER_IRON_DARK
        };
        draw_circle(head.x + side * 6.0 * s, vy, 2.4 * s, c);
    }
    for i in 0..3 {
        draw_circle(
            head.x + (i as f32 - 1.0) * 5.0 * s,
            head.y + 11.0 * s,
            1.2 * s,
            JAILER_DEEP,
        );
    }
}
