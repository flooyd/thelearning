//! The Grand Index, floor 4's boss: a huge open tome hovering over the
//! Archives' floor. One gilt-ringed eye sits on its spine, its pages
//! riffle, and bookmark ribbons hang from it like tentacles. Laughing,
//! its pages flap; beaten, it snaps shut and drops. About 2.2 tiles
//! tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

/// Draw the Grand Index hovering over `feet`.
pub fn draw_grand_index(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let shake = (t * 55.0).sin() * 3.5 * s * p.hit;
    // Hovering: a slow rise and fall; beaten, it drops to the floor.
    let hover = (32.0 + (t * 1.4).sin() * 5.0) * s * alive;
    let b = vec2(feet.x + shake, feet.y);

    let shadow_w = 44.0 * s * (0.8 + 0.2 * (1.0 - hover / (40.0 * s)).clamp(0.0, 1.0));
    draw_ellipse(feet.x, feet.y, shadow_w, 8.0 * s, 0.0, SHADOW);

    // The spine runs down the middle; pages open out to either side.
    let bottom = b.y - 8.0 * s - hover;
    let h = 78.0 * s;
    let spine_top = vec2(b.x, bottom - h);
    let spine_bot = vec2(b.x, bottom);
    // How open: 1 = spread wide, 0.12 = slammed shut.
    let open = 0.12 + 0.88 * alive;
    let w = 62.0 * s * open;
    // The outer edges sit a little higher: an open book's V.
    let lift = 12.0 * s * open;
    let flap = (t * 14.0).sin() * 10.0 * s * p.laugh;

    let mut parts = Vec::new();
    // Ribbons first (behind): three bookmarks dangling from the spine.
    let ribbons = [(-10.0, SPINE_RED), (0.0, GILT), (10.0, SPINE_BLUE)];
    for (k, (dx, c)) in ribbons.iter().enumerate() {
        let root = spine_bot + vec2(dx * s * open, -4.0 * s);
        let sway = (t * 2.0 + k as f32 * 1.3).sin() * 7.0 * s * alive;
        let len = (36.0 + k as f32 * 6.0) * s * (0.4 + 0.6 * alive);
        let mid = root + vec2(sway * 0.5, len * 0.5);
        let end = root + vec2(sway, len);
        parts.push(Shape::Line(root, mid, 5.0 * s, *c));
        parts.push(Shape::Line(mid, end, 5.0 * s, *c));
    }
    // The leather cover, a little bigger than the pages.
    for side in [-1.0, 1.0] {
        parts.push(Shape::Quad(
            [
                spine_top + vec2(0.0, -4.0 * s),
                spine_top + vec2(side * (w + 6.0 * s), -lift - 4.0 * s),
                spine_bot + vec2(side * (w + 6.0 * s), -lift + 5.0 * s),
                spine_bot + vec2(0.0, 6.0 * s),
            ],
            INDEX_LEATHER,
        ));
    }
    // The page blocks.
    for side in [-1.0, 1.0] {
        parts.push(Shape::Quad(
            [
                spine_top,
                spine_top + vec2(side * w, -lift),
                spine_bot + vec2(side * w, -lift),
                spine_bot,
            ],
            PARCHMENT_SHADE,
        ));
    }
    draw_outlined(&parts, 2.5 * s, INDEX_DEEP);

    // The top pages, lighter, with lines of tiny ink text. A laugh makes
    // the right one flap.
    for side in [-1.0f32, 1.0] {
        let f = if side > 0.0 { flap } else { 0.0 };
        let inset = 3.0 * s * open;
        let q = [
            spine_top + vec2(side * inset, 2.0 * s),
            spine_top + vec2(side * (w - 3.0 * s), -lift + 2.0 * s - f),
            spine_bot + vec2(side * (w - 3.0 * s), -lift - 3.0 * s - f * 0.4),
            spine_bot + vec2(side * inset, -3.0 * s),
        ];
        draw_triangle(q[0], q[1], q[2], PARCHMENT);
        draw_triangle(q[0], q[2], q[3], PARCHMENT);
        if open > 0.5 {
            for i in 0..7 {
                let k = 0.14 + i as f32 * 0.11;
                let a = q[0].lerp(q[3], k).lerp(q[1].lerp(q[2], k), 0.15);
                let len = 0.55 + 0.25 * (((i * 7 + side as i32 * 3) % 5) as f32 / 5.0);
                let e = q[0]
                    .lerp(q[3], k)
                    .lerp(q[1].lerp(q[2], k), 0.15 + len * 0.7);
                draw_line(a.x, a.y, e.x, e.y, 1.6 * s, with_alpha(INK, 0.55));
            }
        }
    }
    // Gilt corner clasps on the cover.
    for side in [-1.0, 1.0] {
        for c in [
            spine_top + vec2(side * (w + 3.0 * s), -lift - 1.0 * s),
            spine_bot + vec2(side * (w + 3.0 * s), -lift + 2.0 * s),
        ] {
            draw_circle(c.x, c.y, 3.6 * s, GILT);
        }
    }

    // The eye, set in a gilt medallion on top of the spine.
    let eye = spine_top + vec2(0.0, -10.0 * s);
    let pulse = 0.85 + 0.15 * (t * 2.0).sin();
    let glow = alive * pulse * (1.0 + p.laugh * 0.6);
    if glow > 0.02 {
        draw_glow(eye, 30.0 * s, CANDLE, 0.35 * glow);
    }
    draw_circle(eye.x, eye.y, 15.0 * s, INDEX_DEEP);
    draw_circle(eye.x, eye.y, 13.0 * s, GILT);
    draw_circle(eye.x, eye.y, 10.0 * s, PARCHMENT);
    if alive > 0.3 {
        // The pupil drifts, reading; laughing, it rolls.
        let look = vec2((t * 0.9).sin() * 3.0, (t * 0.6).cos() * 1.5) * s
            + vec2((t * 9.0).cos(), (t * 9.0).sin()) * 3.0 * s * p.laugh;
        draw_circle(eye.x + look.x, eye.y + look.y, 5.5 * s, INDEX_LEATHER);
        draw_circle(eye.x + look.x, eye.y + look.y, 2.6 * s, INDEX_DEEP);
        draw_circle(
            eye.x + look.x - 1.8 * s,
            eye.y + look.y - 1.8 * s,
            1.2 * s,
            PARCHMENT,
        );
    } else {
        // Shut: a closed lid line.
        draw_line(
            eye.x - 9.0 * s,
            eye.y,
            eye.x + 9.0 * s,
            eye.y,
            2.0 * s,
            INDEX_DEEP,
        );
    }
}
