//! La Olla Gruñona, the Spanish floor 3 boss: a big clay cooking pot (an
//! olla de barro) with a grumpy face under her rim, two loop handles, a
//! lid that rattles as she simmers, and steam rising. Laughing, the lid
//! hops; hit, she wobbles and puffs; beaten, the lid slides off and she
//! smiles. About 1.8 tiles tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

/// Draw the pot sitting on `feet`.
pub fn draw_olla(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let wobble = (t * 40.0).sin() * 0.08 * p.hit + (t * 1.2).sin() * 0.02 * alive;
    let b = feet + vec2((t * 55.0).sin() * 3.0 * s * p.hit, 0.0);

    // Embers under her: she's always on the fire.
    let ember = 0.6 + 0.4 * (t * 5.0).sin();
    draw_glow(
        feet + vec2(0.0, -4.0 * s),
        46.0 * s,
        THREAD_ORANGE,
        0.25 * ember * alive + 0.05,
    );
    draw_ellipse(feet.x, feet.y, 44.0 * s, 9.0 * s, 0.0, SHADOW);

    // The body: a wide belly over a narrow foot, then the neck and rim.
    let rot = |v: Vec2| -> Vec2 {
        let (sn, cs) = wobble.sin_cos();
        b + vec2(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s
    };
    let belly = rot(vec2(0.0, -40.0));
    let neck = rot(vec2(0.0, -76.0));
    let mut parts = vec![
        // Foot.
        Shape::Quad(
            [
                rot(vec2(-20.0, -6.0)),
                rot(vec2(20.0, -6.0)),
                rot(vec2(26.0, -18.0)),
                rot(vec2(-26.0, -18.0)),
            ],
            CLAY_DARK,
        ),
        // Belly.
        Shape::Circle(belly, 42.0 * s, CLAY),
        // Neck and rim.
        Shape::Quad(
            [
                rot(vec2(-28.0, -70.0)),
                rot(vec2(28.0, -70.0)),
                rot(vec2(24.0, -82.0)),
                rot(vec2(-24.0, -82.0)),
            ],
            CLAY,
        ),
        Shape::Rect(
            Rect::new(neck.x - 32.0 * s, neck.y - 10.0 * s, 64.0 * s, 9.0 * s),
            4.0 * s,
            CLAY_DARK,
        ),
    ];
    // Loop handles on both sides.
    for side in [-1.0, 1.0] {
        let a = rot(vec2(side * 30.0, -66.0));
        let c = rot(vec2(side * 46.0, -56.0));
        let e = rot(vec2(side * 40.0, -44.0));
        parts.push(Shape::Line(a, c, 7.0 * s, CLAY_DARK));
        parts.push(Shape::Line(c, e, 7.0 * s, CLAY_DARK));
    }
    // The lid: hops when she laughs, slides off when beaten.
    let hop = ((t * 18.0).sin().abs() * 6.0 * p.laugh + (t * 9.0).sin().abs() * 1.5 * alive) * s;
    // Beaten, the lid ends up on the floor beside her, nearly flat.
    let on_top = neck + vec2(0.0, -14.0 * s - hop);
    let on_floor = b + vec2(66.0 * s, -6.0 * s);
    let lid_c = on_top.lerp(on_floor, d);
    let tilt = wobble * alive + 0.15 * d;
    let lid = |v: Vec2| -> Vec2 {
        let (sn, cs) = tilt.sin_cos();
        lid_c + vec2(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s
    };
    parts.push(Shape::Quad(
        [
            lid(vec2(-30.0, 4.0)),
            lid(vec2(30.0, 4.0)),
            lid(vec2(18.0, -6.0)),
            lid(vec2(-18.0, -6.0)),
        ],
        CLAY,
    ));
    parts.push(Shape::Circle(lid(vec2(0.0, -8.0)), 5.0 * s, CLAY_DARK));
    draw_outlined(&parts, 2.5 * s, CLAY_INK);

    // A glazed band with little painted flowers around the belly.
    let band_y = belly.y - 14.0 * s;
    let half = (42.0f32.powi(2) - 14.0f32.powi(2)).sqrt() * s;
    draw_line(
        belly.x - half,
        band_y,
        belly.x + half,
        band_y,
        5.0 * s,
        CLAY_DARK,
    );
    for k in -2..=2 {
        let c = vec2(belly.x + k as f32 * 13.0 * s, band_y);
        draw_circle(c.x, c.y, 2.4 * s, BONE);
    }
    // A highlight on her belly.
    draw_ellipse(
        belly.x - 18.0 * s,
        belly.y - 18.0 * s,
        9.0 * s,
        5.0 * s,
        -30.0,
        with_alpha(BONE, 0.18),
    );

    // The face, on the belly below the band.
    let face = belly + vec2(0.0, 6.0 * s);
    let squint = 1.0 - 0.6 * p.laugh;
    for side in [-1.0f32, 1.0] {
        let e = face + vec2(side * 13.0 * s, -4.0 * s);
        if alive > 0.4 {
            draw_ellipse(e.x, e.y, 5.0 * s, 4.5 * s * squint, 0.0, BONE);
            draw_circle(e.x + 1.0 * s, e.y + 0.5 * s, 2.4 * s * squint, CLAY_INK);
            // Grumpy brows, slanting down to the middle.
            let inner = e + vec2(-side * 6.0 * s, -7.0 * s + 2.0 * s * p.laugh);
            let outer = e + vec2(side * 6.0 * s, -10.0 * s);
            draw_line(inner.x, inner.y, outer.x, outer.y, 2.5 * s, CLAY_INK);
        } else {
            // Beaten: content, closed eyes (little arcs).
            for k in 0..4 {
                let a0 = std::f32::consts::PI * (k as f32 / 4.0);
                let a1 = std::f32::consts::PI * ((k + 1) as f32 / 4.0);
                let p0 = e + vec2(a0.cos() * 5.0 * s, -a0.sin() * 3.5 * s);
                let p1 = e + vec2(a1.cos() * 5.0 * s, -a1.sin() * 3.5 * s);
                draw_line(p0.x, p0.y, p1.x, p1.y, 2.0 * s, CLAY_INK);
            }
        }
    }
    // Mouth: a frown that turns into a smile as she's won over.
    let m = face + vec2(0.0, 12.0 * s);
    let curve = -1.0 + 2.0 * d; // -1 frown, +1 smile
    let open = p.laugh * 4.0 * s;
    for k in 0..6 {
        let x0 = -9.0 + 3.0 * k as f32;
        let x1 = x0 + 3.0;
        let y = |x: f32| curve * (1.0 - (x / 9.0).powi(2)) * 4.0;
        let a = m + vec2(x0 * s, y(x0) * s);
        let c = m + vec2(x1 * s, y(x1) * s);
        draw_line(a.x, a.y, c.x, c.y, 2.5 * s, CLAY_INK);
    }
    if open > 0.3 {
        draw_ellipse(m.x, m.y + 2.0 * s, 6.0 * s, open, 0.0, CLAY_INK);
    }
    // Rosy cheeks once she's happy.
    if d > 0.3 {
        for side in [-1.0, 1.0] {
            let c = face + vec2(side * 20.0 * s, 6.0 * s);
            draw_circle(c.x, c.y, 4.0 * s, with_alpha(PINATA_PINK, 0.45 * d));
        }
    }

    // Steam: soft puffs rising and fading, more of them when she's hit.
    let steam_n = 3 + (p.hit * 3.0) as i32;
    for k in 0..steam_n {
        let phase = (t * 0.6 + k as f32 / steam_n as f32).fract();
        let rise = phase * 50.0 * s;
        let x =
            neck.x + ((t * 1.5 + k as f32 * 2.0).sin() * 10.0 - 8.0 + 8.0 * k as f32 % 16.0) * s;
        let y = neck.y - 22.0 * s - rise;
        let a = (1.0 - phase) * 0.35 * (0.4 + 0.6 * alive);
        draw_circle(x, y, (6.0 + 6.0 * phase) * s, with_alpha(BONE, a));
    }
}
