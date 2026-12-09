//! The Borrow Checker, floor 2's boss: a hovering hooded archivist with a
//! glowing `&` on its chest, a ledger of every loan in one hand and a
//! DENIED stamp in the other. About two tiles tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use crate::ui::rrect;
use crate::view::{self, Face};
use macroquad::prelude::*;

/// Draw the Borrow Checker hovering over `feet`.
pub fn draw_borrow_checker(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let hover = (16.0 + 4.0 * (t * 1.8).sin()) * s * alive;
    let shake = (t * 55.0).sin() * 3.5 * s * p.hit;
    // Laughing: the stamp slams down twice a second.
    let slam = (t * 12.0).sin().max(0.0) * 14.0 * s * p.laugh;
    let b = vec2(feet.x + shake, feet.y - hover - 4.0 * s + 8.0 * s * d);

    let shadow_w = 34.0 * s * (1.0 - hover / (40.0 * s));
    draw_ellipse(feet.x, feet.y, shadow_w, 8.0 * s, 0.0, SHADOW);

    let sh_y = b.y - 76.0 * s + 14.0 * s * d;
    let head = vec2(b.x + 7.0 * s * d, sh_y - 18.0 * s + 6.0 * s * d);
    let flail = 7.0 * s * p.hit;
    let scroll_hand = vec2(b.x - 40.0 * s - flail, b.y - 44.0 * s + 18.0 * s * d);
    let stamp_hand = vec2(b.x + 42.0 * s + flail, b.y - 60.0 * s + slam + 24.0 * s * d);

    let mut parts = Vec::new();
    // Robe: a long bell, hem rippling as it hovers.
    let ripple = (t * 3.0).sin() * 3.0 * s * alive;
    parts.push(Shape::Quad(
        [
            vec2(b.x - 22.0 * s, sh_y),
            vec2(b.x + 22.0 * s, sh_y),
            vec2(b.x + 34.0 * s + ripple, b.y),
            vec2(b.x - 34.0 * s - ripple, b.y),
        ],
        BC_ROBE,
    ));
    for i in 0..4 {
        let x = b.x + (i as f32 - 1.5) * 18.0 * s;
        let y = b.y + ((t * 3.0 + i as f32).sin() * 1.5 * s * alive);
        parts.push(Shape::Circle(vec2(x, y), 9.0 * s, BC_ROBE));
    }
    // Sleeves and hands.
    for (side, hand) in [(-1.0, scroll_hand), (1.0, stamp_hand)] {
        let shoulder = vec2(b.x + side * 20.0 * s, sh_y + 8.0 * s);
        parts.push(Shape::Line(shoulder, hand, 14.0 * s, BC_ROBE_DARK));
        parts.push(Shape::Circle(hand, 6.5 * s, BC_HAND));
    }
    // The stamp: handle up from the hand, block below it.
    let stamp = if d > 0.5 {
        vec2(b.x + 46.0 * s, feet.y - 6.0 * s)
    } else {
        stamp_hand + vec2(0.0, 9.0 * s)
    };
    parts.push(Shape::Line(
        stamp + vec2(0.0, -16.0 * s),
        stamp + vec2(0.0, -2.0 * s),
        5.0 * s,
        BC_WOOD,
    ));
    parts.push(Shape::Rect(
        Rect::new(stamp.x - 11.0 * s, stamp.y - 2.0 * s, 22.0 * s, 9.0 * s),
        2.0 * s,
        BC_WOOD,
    ));
    // The ledger: held upright, or unrolled on the floor once beaten.
    let scroll = if d > 0.5 {
        Rect::new(b.x - 66.0 * s, feet.y - 8.0 * s, 40.0 * s, 9.0 * s)
    } else {
        Rect::new(
            scroll_hand.x - 9.0 * s,
            scroll_hand.y - 22.0 * s,
            18.0 * s,
            34.0 * s,
        )
    };
    parts.push(Shape::Rect(scroll, 2.0 * s, BC_PARCHMENT));
    // Hood: round head, peaked tip.
    parts.push(Shape::Quad(
        [
            head + vec2(-14.0 * s, -10.0 * s),
            head + vec2(-2.0 * s, -34.0 * s + 6.0 * s * d),
            head + vec2(6.0 * s + 10.0 * s * d, -30.0 * s + 10.0 * s * d),
            head + vec2(14.0 * s, -10.0 * s),
        ],
        BC_ROBE,
    ));
    parts.push(Shape::Circle(head, 20.0 * s, BC_ROBE));

    draw_outlined(&parts, 2.5 * s, BC_DEEP);

    // Details (no outline): robe fold light, hood rim, scroll lines,
    // stamp ink, face, sigil.
    draw_triangle(
        vec2(b.x - 18.0 * s, sh_y + 6.0 * s),
        vec2(b.x - 6.0 * s, sh_y + 6.0 * s),
        vec2(b.x - 26.0 * s, b.y - 4.0 * s),
        with_alpha(BC_ROBE_LIGHT, 0.45),
    );
    draw_circle_lines(head.x, head.y, 15.5 * s, 2.0 * s, BC_ROBE_LIGHT);
    let lines = if d > 0.5 { 0 } else { 5 };
    for i in 0..lines {
        let y = scroll.y + (6.0 + i as f32 * 5.5) * s;
        let w = if i % 2 == 0 { 10.0 } else { 7.0 };
        draw_line(
            scroll.x + 4.0 * s,
            y,
            scroll.x + (4.0 + w) * s,
            y,
            1.4 * s,
            with_alpha(BC_DEEP, 0.55),
        );
    }
    rrect(
        stamp.x - 10.0 * s,
        stamp.y + 4.5 * s,
        20.0 * s,
        2.5 * s,
        1.0 * s,
        ERROR_RED,
    );

    // The face: darkness under the hood, two gold eyes.
    draw_ellipse(head.x, head.y + 3.0 * s, 13.0 * s, 11.0 * s, 0.0, VOID);
    let pulse = 0.85 + 0.15 * (t * 2.4).sin();
    let glow = alive * pulse * (1.0 + p.laugh * 0.6);
    if glow > 0.02 {
        draw_glow(
            vec2(head.x, head.y + 2.0 * s),
            28.0 * s,
            BC_GOLD,
            0.35 * glow,
        );
    }
    // A slow, suspicious blink every few seconds.
    let blink = ((t * 0.7).fract() > 0.96) as i32 as f32;
    for side in [-1.0, 1.0] {
        let c = if alive > 0.3 {
            with_alpha(BC_GOLD, glow.min(1.0))
        } else {
            BC_ROBE_DARK
        };
        let h = 2.6 * s * (1.0 - blink * 0.8);
        draw_ellipse(
            head.x + side * 5.5 * s,
            head.y + 2.0 * s,
            2.6 * s,
            h,
            0.0,
            c,
        );
    }

    // The `&` sigil on the chest.
    let size = 30.0 * s;
    let w = view::measure_face("&", size, Face::Heading).width;
    let cy = sh_y + 32.0 * s;
    if glow > 0.02 {
        draw_glow(vec2(b.x, cy), 26.0 * s, BC_GOLD, 0.25 * glow);
    }
    let c = with_alpha(BC_GOLD, 0.35 + 0.65 * alive);
    let base = cy + view::cap_height(size, Face::Heading) / 2.0;
    view::text_face("&", b.x - w / 2.0, base, size, c, Face::Heading);
}
