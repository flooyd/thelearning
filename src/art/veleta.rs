//! La Veleta Mareada, the Spanish floor 4 boss: the bell tower's
//! wrought-iron weathervane, a copper rooster (gone green with age) on a
//! spinning arrow over the four arms of the compass, all on a stone cap.
//! She spins as if the wind never stopped, with dizzy spiral eyes.
//! Laughing, she whirls; hit, she wobbles and her spin stutters; beaten,
//! she slows to a stop pointing true, and her eye clears. About 1.9 tiles
//! tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use macroquad::prelude::*;

/// Where the arrow points (radians about the pole) at time `t`: a steady
/// dizzy spin, faster when she laughs, settling to 0 (north, facing right)
/// as she's beaten.
fn heading(p: &BossPose) -> f32 {
    let t = p.time;
    let alive = 1.0 - p.defeat;
    let spin = t * 2.2 + (t * 0.7).sin() * 1.5 + p.laugh * (t * 9.0).sin() * 2.0;
    spin * alive * alive
}

/// Draw the weathervane standing on `feet`.
pub fn draw_veleta(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let sway = (t * 38.0).sin() * 0.07 * p.hit + (t * 1.3).sin() * 0.03 * alive;
    let b = feet + vec2((t * 50.0).sin() * 2.5 * s * p.hit, 0.0);
    draw_ellipse(feet.x, feet.y, 34.0 * s, 8.0 * s, 0.0, SHADOW);

    let rot = |v: Vec2| -> Vec2 {
        let (sn, cs) = sway.sin_cos();
        b + vec2(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s
    };
    let a = heading(p);
    // The arrow turns about the pole. Seen from the side it would vanish
    // edge-on, so it stays nearly broadside and squeezes only briefly as
    // it flips to point the other way.
    let face = a.cos();
    let flat = face.signum() * face.abs().powf(0.25).max(0.3);
    let fx = |x: f32, y: f32| rot(vec2(x * flat, y));

    let mut parts = vec![
        // A stone cap, like the top of the bell tower.
        Shape::Quad(
            [
                rot(vec2(-26.0, 0.0)),
                rot(vec2(26.0, 0.0)),
                rot(vec2(18.0, -16.0)),
                rot(vec2(-18.0, -16.0)),
            ],
            PUEBLO_ROSA,
        ),
        Shape::Rect(
            Rect::new(b.x - 22.0 * s, b.y - 20.0 * s, 44.0 * s, 6.0 * s),
            2.0 * s,
            PUEBLO_WALL_TOP,
        ),
        // The pole.
        Shape::Line(
            rot(vec2(0.0, -18.0)),
            rot(vec2(0.0, -112.0)),
            4.0 * s,
            IRON_BLACK,
        ),
        // The compass arms: east-west across, north-south foreshortened.
        Shape::Line(
            rot(vec2(-30.0, -52.0)),
            rot(vec2(30.0, -52.0)),
            3.0 * s,
            IRON_BLACK,
        ),
        Shape::Line(
            rot(vec2(-12.0, -47.0)),
            rot(vec2(12.0, -57.0)),
            3.0 * s,
            IRON_BLACK,
        ),
        Shape::Circle(rot(vec2(0.0, -52.0)), 5.0 * s, VELETA_COPPER_DARK),
        // The arrow: a shaft, a head and a feathered tail.
        Shape::Line(fx(-34.0, -80.0), fx(32.0, -80.0), 3.5 * s, IRON_BLACK),
        Shape::Quad(
            [
                fx(30.0, -87.0),
                fx(44.0, -80.0),
                fx(30.0, -73.0),
                fx(34.0, -80.0),
            ],
            VELETA_COPPER,
        ),
        Shape::Quad(
            [
                fx(-26.0, -80.0),
                fx(-34.0, -90.0),
                fx(-44.0, -90.0),
                fx(-36.0, -80.0),
            ],
            VELETA_COPPER,
        ),
        Shape::Quad(
            [
                fx(-26.0, -80.0),
                fx(-34.0, -70.0),
                fx(-44.0, -70.0),
                fx(-36.0, -80.0),
            ],
            VELETA_COPPER,
        ),
        // The rooster, riding the arrow: tail fan, body, neck, head.
        Shape::Quad(
            [
                fx(-6.0, -94.0),
                fx(-24.0, -128.0),
                fx(-30.0, -112.0),
                fx(-14.0, -90.0),
            ],
            VELETA_COPPER_DARK,
        ),
        Shape::Circle(fx(0.0, -98.0), 13.0 * s, VELETA_COPPER),
        Shape::Quad(
            [
                fx(4.0, -104.0),
                fx(12.0, -122.0),
                fx(20.0, -118.0),
                fx(14.0, -100.0),
            ],
            VELETA_COPPER,
        ),
        Shape::Circle(fx(15.0, -122.0), 8.0 * s, VELETA_COPPER),
        // Beak.
        Shape::Quad(
            [
                fx(21.0, -125.0),
                fx(31.0, -121.0),
                fx(21.0, -118.0),
                fx(21.0, -121.0),
            ],
            STRAW,
        ),
    ];
    // Comb and wattle.
    for (dx, dy) in [(9.0, -131.0), (14.0, -133.0), (19.0, -131.0)] {
        parts.push(Shape::Circle(fx(dx, dy), 3.5 * s, CHILE_RED));
    }
    parts.push(Shape::Circle(fx(21.0, -114.0), 3.0 * s, CHILE_RED));
    // Legs down to the arrow.
    parts.push(Shape::Line(
        fx(-3.0, -86.0),
        fx(-3.0, -80.0),
        2.0 * s,
        IRON_BLACK,
    ));
    parts.push(Shape::Line(
        fx(4.0, -86.0),
        fx(4.0, -80.0),
        2.0 * s,
        IRON_BLACK,
    ));
    draw_outlined(&parts, 2.5 * s, VELETA_INK);

    // Patina highlights: light from the top left.
    let body = fx(0.0, -98.0);
    draw_ellipse(
        body.x - 4.0 * s * flat.signum(),
        body.y - 5.0 * s,
        6.0 * s * flat.abs().max(0.3),
        3.5 * s,
        0.0,
        with_alpha(BONE, 0.22),
    );
    // Wing feathers: two arcs on the body.
    for k in 0..2 {
        let c = fx(-2.0 + 4.0 * k as f32, -96.0 + 3.0 * k as f32);
        draw_ellipse(
            c.x,
            c.y,
            7.0 * s * flat.abs().max(0.3),
            3.0 * s,
            0.0,
            with_alpha(VELETA_COPPER_DARK, 0.7),
        );
    }

    // The eye: a dizzy spiral while she spins, a clear eye when beaten.
    // Hidden only in the instant she's edge-on.
    if flat.abs() > 0.25 {
        let e = fx(17.0, -123.0);
        if alive > 0.35 {
            let turns = 1.8;
            let spin = t * 8.0 + p.laugh * 10.0;
            let n = 14;
            let mut prev = e;
            for k in 1..=n {
                let f = k as f32 / n as f32;
                let ang = spin + f * turns * std::f32::consts::TAU;
                let r = 3.6 * f * s;
                let q = e + vec2(ang.cos() * r * flat, ang.sin() * r);
                draw_line(prev.x, prev.y, q.x, q.y, 1.2 * s, VELETA_INK);
                prev = q;
            }
        } else {
            draw_circle(e.x, e.y, 2.8 * s, BONE);
            draw_circle(e.x + 0.8 * s * flat, e.y, 1.6 * s, VELETA_INK);
        }
    }

    // Wind: little curled strokes whipping past while she's dizzy.
    if alive > 0.05 {
        let n = 3 + (p.laugh * 3.0) as i32;
        for k in 0..n {
            let phase = (t * 0.9 + k as f32 / n as f32).fract();
            let y = b.y - (40.0 + 26.0 * k as f32 % 80.0) * s;
            let x = b.x + (-60.0 + 120.0 * phase) * s;
            let a = (1.0 - (2.0 * phase - 1.0).abs()) * 0.4 * alive;
            draw_line(x, y, x + 14.0 * s, y, 1.5 * s, with_alpha(BONE, a));
            draw_circle(
                x + 16.0 * s,
                y - 2.0 * s,
                2.0 * s,
                with_alpha(BONE, a * 0.6),
            );
        }
    }
}
