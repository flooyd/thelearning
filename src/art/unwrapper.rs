//! The Unwrapper, floor 5's boss: a lanky mummy that "unwraps" everything,
//! itself included. Loose bandage ends trail from its arms and head, and an
//! amber glow (the panic it's always one `unwrap()` away from) shows through
//! the gaps. Hit, its wrappings fly; laughing, it flails its trailing
//! bandages; beaten, it unravels into a heap of linen. About 2 tiles tall.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

/// Draw the Unwrapper standing on `feet`.
pub fn draw_unwrapper(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let shake = (t * 55.0).sin() * 3.5 * s * p.hit;
    let bounce = (t * 16.0).sin().abs() * 3.0 * s * p.laugh;
    let sway = (t * 1.3).sin() * 3.0 * s * alive;
    let b = feet + vec2(shake, 0.0);

    draw_ellipse(feet.x, feet.y, 34.0 * s, 8.0 * s, 0.0, SHADOW);

    // Beaten: it collapses into a pile of loose bandage.
    let height = 112.0 * s * (1.0 - 0.75 * d);
    let hip = vec2(b.x + sway * 0.3, b.y - height * 0.42);
    let neck = vec2(b.x + sway, b.y - height * 0.82 - bounce);
    let head = neck + vec2(sway * 0.3, -16.0 * s * (1.0 - 0.5 * d));

    let mut parts = Vec::new();
    // Trailing bandage ends, behind the body: from the head and both arms.
    let flutter = |k: f32| (t * (3.0 + 6.0 * p.laugh) + k).sin() * (6.0 + 10.0 * p.laugh) * s;
    let tail_len = 40.0 * s * (0.5 + 0.5 * alive);
    {
        let root = head + vec2(-13.0 * s, -2.0 * s);
        let mid = root + vec2(-tail_len * 0.35, tail_len * 0.35 + flutter(0.0) * 0.4);
        let end = mid + vec2(-tail_len * 0.25 + flutter(1.0) * 0.5, tail_len * 0.5);
        parts.push(Shape::Line(root, mid, 4.5 * s, WRAP_LINEN_SHADE));
        parts.push(Shape::Line(mid, end, 4.0 * s, WRAP_LINEN_SHADE));
    }
    // Legs: two thick wrapped columns.
    for side in [-1.0, 1.0] {
        let top = hip + vec2(side * 9.0 * s, 0.0);
        let foot = vec2(b.x + side * (11.0 + 8.0 * d) * s, b.y - 5.0 * s);
        parts.push(Shape::Line(top, foot, 15.0 * s, WRAP_LINEN_SHADE));
    }
    // Torso: a tapering wrapped bundle.
    let sh = neck + vec2(0.0, 8.0 * s);
    parts.push(Shape::Quad(
        [
            sh + vec2(-22.0 * s, 0.0),
            sh + vec2(22.0 * s, 0.0),
            hip + vec2(15.0 * s, 4.0 * s),
            hip + vec2(-15.0 * s, 4.0 * s),
        ],
        WRAP_LINEN,
    ));
    // Arms: reaching forward like every mummy should, hit flings them up.
    let reach = 1.0 - 0.6 * d;
    let mut hands = Vec::new();
    for side in [-1.0f32, 1.0] {
        let shoulder = sh + vec2(side * 20.0 * s, 4.0 * s);
        let lift = (p.hit * 22.0 + (t * 2.0 + side).sin() * 3.0 * alive) * s;
        let elbow = shoulder + vec2(side * 14.0 * s, (12.0 * s - lift * 0.5) * reach);
        let hand = elbow
            + vec2(
                side * 16.0 * s * reach,
                (8.0 * s - lift) * reach + 24.0 * s * d,
            );
        parts.push(Shape::Line(shoulder, elbow, 11.0 * s, WRAP_LINEN));
        parts.push(Shape::Line(elbow, hand, 10.0 * s, WRAP_LINEN));
        hands.push(hand);
    }
    // Head: a wrapped dome.
    parts.push(Shape::Circle(head, 17.0 * s, WRAP_LINEN));
    draw_outlined(&parts, 2.5 * s, WRAP_DEEP);

    // Bandage seams across everything (no outline): diagonal stripes.
    let seam = with_alpha(WRAP_LINEN_SHADE, 0.9);
    for i in 0..6 {
        let k = (i as f32 + 0.5) / 6.0;
        let l = sh.lerp(hip, k) + vec2(-20.0 * s * (1.0 - 0.3 * k), -3.0 * s);
        let r = sh.lerp(hip, k) + vec2(20.0 * s * (1.0 - 0.3 * k), 4.0 * s);
        draw_line(l.x, l.y, r.x, r.y, 2.0 * s, seam);
    }
    for i in 0..3 {
        let y = head.y - 8.0 * s + i as f32 * 7.0 * s;
        let w = (17.0 * s).powi(2) - (y - head.y).powi(2);
        let w = w.max(0.0).sqrt();
        draw_line(
            head.x - w,
            y - 2.0 * s,
            head.x + w,
            y + 2.0 * s,
            2.0 * s,
            seam,
        );
    }

    // The glow through the gap in its face: an amber eye slit.
    let pulse = 0.8 + 0.2 * (t * 3.0).sin();
    let glow = alive * pulse * (1.0 + p.laugh * 0.8);
    let eye = head + vec2(2.0 * s, 1.0 * s);
    if glow > 0.02 {
        draw_glow(eye, 34.0 * s, WRAP_GLOW, 0.35 * glow);
        draw_glow(sh.lerp(hip, 0.55), 26.0 * s, WRAP_GLOW, 0.18 * glow);
    }
    draw_rectangle(
        eye.x - 11.0 * s,
        eye.y - 3.0 * s,
        22.0 * s,
        6.0 * s,
        WRAP_DEEP,
    );
    if alive > 0.3 {
        let squint = 1.0 - 0.5 * p.laugh;
        for side in [-1.0, 1.0] {
            draw_circle(eye.x + side * 5.0 * s, eye.y, 2.4 * s * squint, WRAP_GLOW);
        }
    } else {
        // X eyes, as is tradition.
        for side in [-1.0, 1.0] {
            let c = eye + vec2(side * 5.0 * s, 0.0);
            let r = 2.4 * s;
            draw_line(c.x - r, c.y - r, c.x + r, c.y + r, 1.5 * s, BONE);
            draw_line(c.x - r, c.y + r, c.x + r, c.y - r, 1.5 * s, BONE);
        }
    }
    // A gap in the chest wrappings where the glow leaks out.
    let gap = sh.lerp(hip, 0.55);
    draw_rectangle(
        gap.x - 7.0 * s,
        gap.y - 2.0 * s,
        14.0 * s,
        4.0 * s,
        with_alpha(WRAP_GLOW, 0.8 * alive + 0.1),
    );

    // Loose ends dangling from both hands.
    for (k, h) in hands.iter().enumerate() {
        let side = if k == 0 { -1.0 } else { 1.0 };
        let end = *h + vec2(side * 6.0 * s + flutter(k as f32 * 2.0) * 0.4, 22.0 * s);
        draw_line(h.x, h.y, end.x, end.y, 4.0 * s, WRAP_LINEN_SHADE);
    }
    // Beaten: a heap of unravelled linen around the feet.
    if d > 0.05 {
        for i in 0..5 {
            let a = i as f32 * 1.3;
            let c = feet + vec2(a.cos() * 24.0 * s, -4.0 * s + a.sin() * 4.0 * s);
            draw_ellipse(
                c.x,
                c.y,
                14.0 * s * d,
                5.0 * s * d,
                a * 20.0,
                WRAP_LINEN_SHADE,
            );
        }
    }
}
