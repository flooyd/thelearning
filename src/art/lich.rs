//! The Lifetime Lich, floor 6's boss: a hovering skeletal sorcerer in
//! tattered teal robes, crowned, with cold spectral eyes and a staff
//! topped by his phylactery. Chain links (the references he hoards) orbit
//! him. Laughing, his eyes flare and the chains spin faster; hit, he
//! recoils and the chains fly wide; beaten, the robe sinks to the floor,
//! the glow goes out and the chains drop. About 2.1 tiles tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

/// Draw the Lich hovering over `feet`.
pub fn draw_lich(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let hover = ((t * 1.6).sin() * 5.0 + 8.0) * s * alive;
    let shake = (t * 50.0).sin() * 3.0 * s * p.hit;
    let lean = -0.12 * p.hit + 0.04 * (t * 0.9).sin() * alive;
    let b = feet + vec2(shake, -hover);

    // Shadow stays on the floor, shrinking as he rises.
    draw_ellipse(
        feet.x,
        feet.y,
        (32.0 - 0.6 * hover / s.max(0.01)) * s,
        7.0 * s,
        0.0,
        SHADOW,
    );
    draw_glow(
        feet + vec2(0.0, -50.0 * s),
        70.0 * s,
        SPECTRAL,
        0.12 * alive,
    );

    // Beaten, he slumps: everything above the hem squashes down.
    let squash = 1.0 - 0.62 * d;
    let rot = |v: Vec2| -> Vec2 {
        let v = vec2(v.x * (1.0 + 0.25 * d), v.y * squash);
        let (sn, cs) = (lean * (v.y / -100.0)).sin_cos();
        b + vec2(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s
    };

    let mut parts = Vec::new();
    // Staff, behind the robe on his right.
    let staff_top = rot(vec2(34.0, -128.0));
    let staff_foot = if d > 0.5 {
        rot(vec2(70.0, -2.0))
    } else {
        rot(vec2(30.0, 4.0))
    };
    parts.push(Shape::Line(staff_foot, staff_top, 4.0 * s, LICH_ROBE_DARK));
    // The robe: shoulders to a wide, tattered hem.
    let shoulder_y = -92.0;
    parts.push(Shape::Quad(
        [
            rot(vec2(-17.0, shoulder_y)),
            rot(vec2(17.0, shoulder_y)),
            rot(vec2(30.0, -12.0)),
            rot(vec2(-30.0, -12.0)),
        ],
        LICH_ROBE,
    ));
    // Tatters: ragged points along the hem, fluttering.
    for k in 0..6 {
        let x0 = -30.0 + 10.0 * k as f32;
        let flap = (t * 4.0 + k as f32 * 1.3).sin() * 3.0 * alive;
        parts.push(Shape::Quad(
            [
                rot(vec2(x0, -14.0)),
                rot(vec2(x0 + 10.0, -14.0)),
                rot(vec2(x0 + 6.0 + flap, -2.0 + (k % 2) as f32 * 4.0)),
                rot(vec2(x0 + 3.0 + flap, -4.0)),
            ],
            LICH_ROBE,
        ));
    }
    // Sleeves: the left arm raised to cast, the right on the staff.
    let cast = 0.5 + 0.5 * p.laugh.max((t * 1.2).sin() * 0.3 + 0.3) * alive;
    let l_sh = rot(vec2(-15.0, shoulder_y + 4.0));
    let l_hand = rot(vec2(-40.0, -70.0 - 26.0 * cast));
    let r_sh = rot(vec2(15.0, shoulder_y + 4.0));
    let r_hand = rot(vec2(31.0, -70.0));
    parts.push(Shape::Line(l_sh, l_hand, 11.0 * s, LICH_ROBE));
    parts.push(Shape::Line(r_sh, r_hand, 11.0 * s, LICH_ROBE));
    // Hood, then the skull inside it.
    let head = rot(vec2(0.0, -108.0));
    parts.push(Shape::Circle(head, 19.0 * s, LICH_ROBE_DARK));
    // The phylactery: a gold-set gem on the staff.
    parts.push(Shape::Circle(staff_top, 7.0 * s, LICH_GOLD));
    draw_outlined(&parts, 2.5 * s, LICH_INK);

    // Robe shading: darker folds down the middle and under the arms.
    for fx in [-12.0, 0.0, 12.0] {
        let a = rot(vec2(fx * 0.5, shoulder_y + 8.0));
        let c = rot(vec2(fx * 1.6, -16.0));
        draw_line(a.x, a.y, c.x, c.y, 2.0 * s, with_alpha(LICH_ROBE_DARK, 0.7));
    }
    // A gold clasp at the collar.
    let clasp = rot(vec2(0.0, shoulder_y + 2.0));
    draw_circle(clasp.x, clasp.y, 3.2 * s, LICH_GOLD);
    // Bony hands.
    for h in [l_hand, r_hand] {
        draw_circle(h.x, h.y, 4.5 * s, LICH_BONE);
        draw_circle(
            h.x + 1.0 * s,
            h.y + 1.5 * s,
            2.5 * s,
            with_alpha(LICH_BONE_SHADE, 0.6),
        );
    }

    // The skull, under the hood's shadow.
    let skull = head + vec2(0.0, 3.0 * s * squash);
    draw_circle(skull.x, skull.y, 13.0 * s, LICH_BONE);
    draw_rectangle(
        skull.x - 8.0 * s,
        skull.y + 7.0 * s,
        16.0 * s,
        7.0 * s,
        LICH_BONE,
    );
    draw_ellipse(
        skull.x,
        skull.y + 4.0 * s,
        13.0 * s,
        6.0 * s,
        0.0,
        with_alpha(LICH_BONE_SHADE, 0.45),
    );
    // Teeth.
    for k in -2..=2 {
        let tx = skull.x + k as f32 * 3.0 * s;
        draw_line(
            tx,
            skull.y + 9.0 * s,
            tx,
            skull.y + 13.5 * s,
            1.0 * s,
            LICH_INK,
        );
    }
    // Nose.
    draw_triangle(
        skull.xy() + vec2(-2.0 * s, 5.0 * s),
        skull.xy() + vec2(2.0 * s, 5.0 * s),
        skull.xy() + vec2(0.0, 1.5 * s),
        LICH_INK,
    );
    // Eye sockets with spectral fire: flaring when he laughs, out when beaten.
    let flare = 0.8 + 0.2 * (t * 6.0).sin() + 0.6 * p.laugh;
    for side in [-1.0f32, 1.0] {
        let e = skull + vec2(side * 5.0 * s, -s);
        draw_circle(e.x, e.y, 4.0 * s, LICH_INK);
        if alive > 0.05 {
            draw_glow(e, 10.0 * s * flare, SPECTRAL, 0.5 * alive);
            draw_circle(e.x, e.y, 1.8 * s * flare, with_alpha(SPECTRAL, alive));
        }
    }
    // The crown: three gold points on the hood.
    let crown_y = head.y - 15.0 * s;
    for k in -1..=1 {
        let cx = head.x + k as f32 * 8.0 * s;
        let h = if k == 0 { 11.0 } else { 7.0 };
        draw_triangle(
            vec2(cx - 4.5 * s, crown_y + 3.0 * s),
            vec2(cx + 4.5 * s, crown_y + 3.0 * s),
            vec2(cx, crown_y - h * s),
            LICH_GOLD,
        );
    }
    draw_rectangle(
        head.x - 13.0 * s,
        crown_y + 1.0 * s,
        26.0 * s,
        4.0 * s,
        LICH_GOLD,
    );
    // Phylactery glow.
    draw_glow(staff_top, 18.0 * s, SPECTRAL, 0.35 * alive + 0.05);
    draw_circle(
        staff_top.x,
        staff_top.y,
        3.5 * s,
        with_alpha(SPECTRAL, 0.5 + 0.5 * alive),
    );

    // Orbiting chain links: the references he hoards. Hit flings them
    // wide; beaten, they drop to the floor in a row.
    let n = 7;
    let center = rot(vec2(0.0, -70.0));
    for k in 0..n {
        let a = t * (0.9 + 1.5 * p.laugh) + k as f32 / n as f32 * std::f32::consts::TAU;
        let r = (46.0 + 20.0 * p.hit) * s;
        let orbit = center + vec2(a.cos() * r, a.sin() * r * 0.45);
        let floor = feet + vec2((k as f32 - 3.0) * 9.0 * s, -3.0 * s);
        let c = orbit.lerp(floor, d);
        let behind = a.sin() < 0.0 && d < 0.5;
        let col = if behind {
            with_alpha(LICH_GOLD, 0.45)
        } else {
            LICH_GOLD
        };
        let tilt = if k % 2 == 0 { 0.0 } else { 90.0 };
        draw_ellipse_lines(
            c.x,
            c.y,
            4.5 * s,
            2.6 * s,
            tilt + a.to_degrees() * 0.2,
            1.6 * s,
            col,
        );
    }
}
