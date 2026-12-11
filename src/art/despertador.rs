//! El Despertador Dormilón, the Spanish floor 5 boss: the inn's red
//! twin-bell alarm clock, fast asleep. His dial is his face: sleepy eyes,
//! a snoring mouth, the hands creeping round; brass bells and a hammer on
//! top, two little feet. Laughing, he snores and bobs; hit, his bells
//! shiver and he startles; beaten, he wakes up ringing, eyes wide. About
//! 1.7 tiles tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use macroquad::prelude::*;

/// Draw the clock standing on `feet`.
pub fn draw_despertador(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    // Ringing (beaten) is a fast buzz; a hit is a shiver.
    let ring = d * (t * 60.0).sin();
    let shake = (t * 45.0).sin() * p.hit + ring * 0.6;
    let breathe = (t * 1.4).sin() * alive;
    let bob = (t * 7.0).sin().abs() * 4.0 * p.laugh + breathe * 1.5;
    let b = feet + vec2(shake * 2.5 * s, -bob * s);
    draw_ellipse(feet.x, feet.y, 36.0 * s, 8.0 * s, 0.0, SHADOW);

    let tilt = shake * 0.05 + breathe * 0.03;
    let rot = |v: Vec2| -> Vec2 {
        let (sn, cs) = tilt.sin_cos();
        b + vec2(v.x * cs - v.y * sn, v.x * sn + v.y * cs) * s
    };
    let center = rot(vec2(0.0, -50.0));
    let mut parts = Vec::new();
    // Feet.
    for side in [-1.0, 1.0] {
        parts.push(Shape::Line(
            rot(vec2(side * 18.0, -20.0)),
            rot(vec2(side * 26.0, -4.0)),
            6.0 * s,
            CLOCK_RED_DARK,
        ));
        parts.push(Shape::Circle(
            rot(vec2(side * 27.0, -3.0)),
            5.0 * s,
            VAULT_BRASS,
        ));
    }
    // Bells, each shivering on its own when he rings.
    for side in [-1.0f32, 1.0] {
        let jig = vec2(side * ring.abs() * 2.0, 0.0);
        let bc = rot(vec2(side * 24.0, -90.0)) + jig * s;
        parts.push(Shape::Line(
            rot(vec2(side * 12.0, -80.0)),
            bc,
            4.0 * s,
            VAULT_BRASS_DARK,
        ));
        parts.push(Shape::Circle(bc, 15.0 * s, VAULT_BRASS));
    }
    // The hammer between the bells: swings when he rings.
    let swing = ring * 0.5;
    let pivot = rot(vec2(0.0, -86.0));
    let head = pivot + Vec2::from_angle(-std::f32::consts::FRAC_PI_2 + swing) * 18.0 * s;
    parts.push(Shape::Line(pivot, head, 3.0 * s, VAULT_BRASS_DARK));
    parts.push(Shape::Circle(head, 4.5 * s, VAULT_BRASS));
    // The carrying handle on top.
    parts.push(Shape::Line(
        rot(vec2(-12.0, -96.0)),
        rot(vec2(-8.0, -106.0)),
        3.0 * s,
        VAULT_BRASS_DARK,
    ));
    parts.push(Shape::Line(
        rot(vec2(-8.0, -106.0)),
        rot(vec2(8.0, -106.0)),
        3.0 * s,
        VAULT_BRASS_DARK,
    ));
    parts.push(Shape::Line(
        rot(vec2(8.0, -106.0)),
        rot(vec2(12.0, -96.0)),
        3.0 * s,
        VAULT_BRASS_DARK,
    ));
    // The case.
    parts.push(Shape::Circle(center, 38.0 * s, CLOCK_RED));
    draw_outlined(&parts, 2.5 * s, CLOCK_INK);

    // Shading on the case and bells: dark underside, light top left.
    draw_circle(
        center.x,
        center.y + 6.0 * s,
        34.0 * s,
        with_alpha(CLOCK_RED_DARK, 0.4),
    );
    draw_circle(center.x, center.y, 33.0 * s, CLOCK_RED);
    draw_ellipse(
        center.x - 20.0 * s,
        center.y - 22.0 * s,
        8.0 * s,
        4.0 * s,
        -40.0,
        with_alpha(BONE, 0.3),
    );
    for side in [-1.0f32, 1.0] {
        let bc = rot(vec2(side * 24.0, -90.0)) + vec2(side * ring.abs() * 2.0 * s, 0.0);
        draw_ellipse(
            bc.x - 5.0 * s,
            bc.y - 6.0 * s,
            4.0 * s,
            2.5 * s,
            -30.0,
            with_alpha(BONE, 0.45),
        );
    }

    // The dial: brass bezel, cream face, hour ticks.
    draw_circle(center.x, center.y, 29.0 * s, VAULT_BRASS);
    draw_circle(center.x, center.y, 26.0 * s, BONE);
    for k in 0..12 {
        let a = k as f32 / 12.0 * std::f32::consts::TAU;
        let o = Vec2::from_angle(a);
        let (r0, r1) = if k % 3 == 0 {
            (20.0, 25.0)
        } else {
            (22.5, 25.0)
        };
        let p0 = center + o * r0 * s;
        let p1 = center + o * r1 * s;
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.4 * s, CLOCK_INK);
    }
    // The hands, behind the face features: creeping while he sleeps,
    // whirling when he wakes.
    let speed = 0.25 + 6.0 * d + 2.0 * p.hit;
    let minute = -std::f32::consts::FRAC_PI_2 + t * speed;
    let hour = -std::f32::consts::FRAC_PI_2 + t * speed / 12.0 + 1.2;
    for (a, len, w) in [(minute, 20.0, 1.6), (hour, 13.0, 2.4)] {
        let q = center + Vec2::from_angle(a) * len * s;
        draw_line(
            center.x,
            center.y,
            q.x,
            q.y,
            w * s,
            with_alpha(CLOCK_INK, 0.35),
        );
    }
    draw_circle(center.x, center.y, 2.0 * s, with_alpha(CLOCK_INK, 0.5));

    // The face.
    let startled = (p.hit * 1.4).min(1.0);
    let open = (d.max(startled)).min(1.0);
    for side in [-1.0f32, 1.0] {
        let e = center + vec2(side * 10.0 * s, -5.0 * s);
        if open > 0.5 {
            // Awake: wide round eyes.
            draw_circle(e.x, e.y, 5.0 * s, with_alpha(BONE, 1.0));
            draw_circle(e.x, e.y, 5.0 * s * open, CLOCK_INK);
            draw_circle(e.x, e.y, 3.6 * s * open, BONE);
            draw_circle(e.x + 0.6 * s, e.y + 0.4 * s, 2.0 * s, CLOCK_INK);
        } else {
            // Asleep: drooping lids (downward arcs) and heavy brows.
            for k in 0..4 {
                let a0 = std::f32::consts::PI * (k as f32 / 4.0);
                let a1 = std::f32::consts::PI * ((k + 1) as f32 / 4.0);
                let p0 = e + vec2(a0.cos() * 5.0 * s, a0.sin() * 2.5 * s);
                let p1 = e + vec2(a1.cos() * 5.0 * s, a1.sin() * 2.5 * s);
                draw_line(p0.x, p0.y, p1.x, p1.y, 1.8 * s, CLOCK_INK);
            }
        }
    }
    // Mouth: a snoring "o" that grows and shrinks; a shout when awake.
    let m = center + vec2(0.0, 10.0 * s);
    if open > 0.5 {
        draw_ellipse(m.x, m.y, 6.0 * s, 5.0 * s, 0.0, CLOCK_INK);
        draw_ellipse(m.x, m.y + 2.0 * s, 3.5 * s, 2.0 * s, 0.0, CLOCK_RED);
    } else {
        let snore = 0.5 + 0.5 * (t * 1.4).sin();
        draw_ellipse(m.x, m.y, 3.0 * s, (1.2 + 2.2 * snore) * s, 0.0, CLOCK_INK);
    }
    // Rosy cheeks.
    for side in [-1.0, 1.0] {
        let c = center + vec2(side * 17.0 * s, 5.0 * s);
        draw_circle(c.x, c.y, 3.5 * s, with_alpha(PINATA_PINK, 0.35));
    }

    // Floating Zs while asleep; ringing lines when awake.
    if alive > 0.3 {
        for k in 0..3 {
            let phase = (t * 0.45 + k as f32 / 3.0).fract();
            let z = center + vec2((30.0 + 14.0 * phase) * s, (-40.0 - 40.0 * phase) * s);
            let r = (3.0 + 3.0 * phase) * s;
            let col = with_alpha(BONE, (1.0 - phase) * 0.7 * alive);
            draw_line(z.x - r, z.y - r, z.x + r, z.y - r, 1.5 * s, col);
            draw_line(z.x + r, z.y - r, z.x - r, z.y + r, 1.5 * s, col);
            draw_line(z.x - r, z.y + r, z.x + r, z.y + r, 1.5 * s, col);
        }
    }
    if d > 0.3 {
        for side in [-1.0f32, 1.0] {
            let bc = rot(vec2(side * 24.0, -90.0));
            for k in 0..3 {
                let r = (22.0 + 7.0 * k as f32 + 3.0 * (t * 12.0).sin()) * s;
                let a0 = if side < 0.0 { 3.6 } else { -0.5 };
                let p0 = bc + Vec2::from_angle(a0) * r;
                let p1 = bc + Vec2::from_angle(a0 + 0.6) * r;
                draw_line(
                    p0.x,
                    p0.y,
                    p1.x,
                    p1.y,
                    1.5 * s,
                    with_alpha(WARN_GOLD, 0.6 * d),
                );
            }
        }
    }
}
