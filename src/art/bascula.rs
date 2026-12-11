//! La Báscula Regateadora, the Spanish track's floor 2 boss: a brass
//! market balance that haggles. A face on the round pivot plate, a beam
//! that tips, a pan of fruit on one side and a pan of coins on the other.
//! Laughing, she tips greedily toward the coins; hit, the beam wobbles
//! hard; beaten, the beam slumps, the pans hit the floor and the coins
//! roll out. About 2.2 tiles tall at scale 1.

use super::boss::BossPose;
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

const INK: Color = PINATA_INK;

/// Draw the scale standing on `feet`.
pub fn draw_bascula(feet: Vec2, s: f32, p: &BossPose) {
    let t = p.time;
    let d = p.defeat;
    let alive = 1.0 - d;
    let o = 2.4 * s;

    draw_ellipse(feet.x, feet.y, 46.0 * s, 9.0 * s, 0.0, SHADOW);
    draw_glow(
        feet - vec2(0.0, 90.0 * s),
        90.0 * s,
        VAULT_BRASS,
        0.12 * alive,
    );

    // Beam tilt: a slow weigh-in sway, a greedy lean when laughing, a hard
    // wobble when hit; slumped and crooked when beaten.
    let tilt = ((t * 1.1).sin() * 0.06
        + p.laugh * 0.3 * (t * 6.0).sin().abs()
        + p.hit * 0.35 * (t * 14.0).sin())
        * alive
        + 0.42 * d;
    let bob = (t * 2.2).sin() * 1.5 * s * alive;
    let pivot = feet - vec2(0.0, (118.0 - 30.0 * d) * s) + vec2(0.0, bob);

    // Base: a stepped brass foot and the column.
    for (w, h, y) in [(40.0, 8.0, 0.0), (28.0, 7.0, 8.0)] {
        let r = Rect::new(feet.x - w * s, feet.y - (y + h) * s, 2.0 * w * s, h * s);
        draw_rectangle(r.x - o, r.y - o, r.w + 2.0 * o, r.h + 2.0 * o, INK);
        draw_rectangle(r.x, r.y, r.w, r.h, VAULT_BRASS_DARK);
        draw_rectangle(r.x, r.y, r.w, r.h * 0.35, VAULT_BRASS);
    }
    let col_top = pivot + vec2(0.0, 18.0 * s);
    let col_bot = feet - vec2(0.0, 15.0 * s);
    draw_line(
        col_top.x,
        col_top.y,
        col_bot.x,
        col_bot.y,
        10.0 * s + 2.0 * o,
        INK,
    );
    draw_line(
        col_top.x,
        col_top.y,
        col_bot.x,
        col_bot.y,
        10.0 * s,
        VAULT_BRASS,
    );
    draw_line(
        col_top.x - 2.5 * s,
        col_top.y,
        col_bot.x - 2.5 * s,
        col_bot.y,
        2.0 * s,
        WARN_GOLD,
    );

    // The beam.
    let half = 66.0 * s;
    let dir = Vec2::from_angle(tilt);
    let left = pivot - dir * half;
    let right = pivot + dir * half;
    draw_line(left.x, left.y, right.x, right.y, 7.0 * s + 2.0 * o, INK);
    draw_line(left.x, left.y, right.x, right.y, 7.0 * s, VAULT_BRASS);
    for end in [left, right] {
        draw_circle(end.x, end.y, 6.0 * s + o, INK);
        draw_circle(end.x, end.y, 6.0 * s, VAULT_BRASS);
    }

    // Pans hang straight down on chains (on the floor once she's beaten).
    let chain = 38.0 * s;
    for (i, end) in [left, right].into_iter().enumerate() {
        let hang = end + vec2(0.0, chain);
        let pan = hang.lerp(
            vec2(
                end.x + if i == 0 { -14.0 } else { 14.0 } * s * d,
                feet.y - 6.0 * s,
            ),
            d,
        );
        for side in [-1.0, 1.0] {
            let a = pan + vec2(side * 20.0 * s, -2.0 * s);
            draw_line(end.x, end.y, a.x, a.y, 1.6 * s, VAULT_BRASS_DARK);
        }
        // Contents first (they sit in the bowl).
        if i == 0 {
            draw_fruit(pan, s);
        } else {
            draw_coins(pan, s, d);
        }
        // The bowl.
        let bowl = [
            pan + vec2(-24.0 * s, -3.0 * s),
            pan + vec2(24.0 * s, -3.0 * s),
            pan + vec2(15.0 * s, 8.0 * s),
            pan + vec2(-15.0 * s, 8.0 * s),
        ];
        draw_triangle(
            bowl[0] + vec2(-o, -o),
            bowl[1] + vec2(o, -o),
            bowl[2] + vec2(o, o),
            INK,
        );
        draw_triangle(
            bowl[0] + vec2(-o, -o),
            bowl[2] + vec2(o, o),
            bowl[3] + vec2(-o, o),
            INK,
        );
        draw_triangle(bowl[0], bowl[1], bowl[2], VAULT_BRASS);
        draw_triangle(bowl[0], bowl[2], bowl[3], VAULT_BRASS);
        draw_line(
            bowl[0].x,
            bowl[0].y,
            bowl[1].x,
            bowl[1].y,
            2.0 * s,
            WARN_GOLD,
        );
    }

    // Spilled coins once she's beaten.
    if d > 0.3 {
        for i in 0..9 {
            let a = i as f32 * 2.2;
            let r = (24.0 + (i % 4) as f32 * 10.0) * s * d;
            let at = vec2(
                right.x + a.cos() * r,
                feet.y - 2.0 * s - (a.sin() * 3.0).abs() * s,
            );
            draw_circle(at.x, at.y, 4.2 * s + 1.0 * s, INK);
            draw_circle(at.x, at.y, 4.2 * s, WARN_GOLD);
        }
    }

    // The face: a round dial plate on the pivot, with a price-tag hat.
    let r = 22.0 * s;
    let face = pivot;
    draw_circle(face.x, face.y, r + o, INK);
    draw_circle(face.x, face.y, r, VAULT_BRASS);
    draw_circle(face.x, face.y, r * 0.8, BONE);
    // Dial ticks round the edge.
    for k in 0..10 {
        let a = k as f32 * std::f32::consts::TAU / 10.0;
        let u = Vec2::from_angle(a);
        let (p0, p1) = (face + u * r * 0.68, face + u * r * 0.78);
        draw_line(p0.x, p0.y, p1.x, p1.y, 1.2 * s, INK_SOFT);
    }
    // A price tag on a string, cocked like a hat.
    let tag = face + vec2(-8.0 * s, -r - 9.0 * s);
    draw_line(
        face.x,
        face.y - r,
        tag.x + 6.0 * s,
        tag.y + 6.0 * s,
        1.2 * s,
        INK,
    );
    let tag_r = Rect::new(tag.x - 12.0 * s, tag.y - 6.0 * s, 24.0 * s, 13.0 * s);
    draw_rectangle(
        tag_r.x - o * 0.6,
        tag_r.y - o * 0.6,
        tag_r.w + o * 1.2,
        tag_r.h + o * 1.2,
        INK,
    );
    draw_rectangle(tag_r.x, tag_r.y, tag_r.w, tag_r.h, THREAD_YELLOW);
    draw_circle(tag_r.x + 4.0 * s, tag_r.y + tag_r.h / 2.0, 1.6 * s, INK);
    // "$" scribble on the tag.
    let dx = tag_r.x + 15.0 * s;
    let dy = tag_r.y + tag_r.h / 2.0;
    draw_line(dx, dy - 4.5 * s, dx, dy + 4.5 * s, 1.0 * s, INK);
    draw_circle_lines(dx, dy - 1.6 * s, 2.2 * s, 1.0 * s, INK);
    draw_circle_lines(dx, dy + 1.6 * s, 2.2 * s, 1.0 * s, INK);

    // Eyes: shrewd and narrowed; X-ed out when beaten.
    for side in [-1.0f32, 1.0] {
        let e = face + vec2(side * 7.5 * s, -3.0 * s);
        if d > 0.5 {
            let k = 3.0 * s;
            draw_line(e.x - k, e.y - k, e.x + k, e.y + k, 1.8 * s, INK);
            draw_line(e.x - k, e.y + k, e.x + k, e.y - k, 1.8 * s, INK);
            continue;
        }
        draw_circle(e.x, e.y, 4.2 * s, BONE);
        let look = vec2((t * 0.8).sin() * 1.2 * s, 0.5 * s);
        draw_circle(e.x + look.x, e.y + look.y, 2.2 * s, INK);
        // Heavy lid: haggler's squint (wide when hit).
        let lid = if p.hit > 0.3 { 0.0 } else { 0.45 };
        if lid > 0.0 {
            draw_rectangle(
                e.x - 4.6 * s,
                e.y - 4.6 * s,
                9.2 * s,
                4.6 * s * lid * 2.0,
                BONE,
            );
            draw_line(
                e.x - 4.6 * s,
                e.y - 4.6 * s + 4.6 * s * lid * 2.0,
                e.x + 4.6 * s,
                e.y - 4.6 * s + 4.6 * s * lid * 2.0,
                1.4 * s,
                INK,
            );
        }
        // Eyebrows: one cocked up, bargaining.
        let lift = if side > 0.0 { 2.5 } else { 0.0 } + 2.0 * p.laugh;
        draw_line(
            e.x - 4.5 * s,
            e.y - (7.0 + lift) * s,
            e.x + 4.5 * s,
            e.y - (8.0 + lift - side) * s,
            2.0 * s,
            INK,
        );
    }
    // Mouth: a sly grin, wide open laughing, a wobbly "o" when hit.
    let m = face + vec2(0.0, 8.0 * s);
    if d > 0.5 {
        // Beaten: a wobbly frown.
        for k in 0..6 {
            let a = k as f32 / 5.0;
            let x = m.x - 7.0 * s + a * 14.0 * s;
            let y = m.y + 2.0 * s - (a * std::f32::consts::PI).sin() * 3.0 * s
                + (a * 18.0).sin() * 0.6 * s;
            draw_circle(x, y, 1.2 * s, INK);
        }
    } else if p.hit > 0.3 {
        draw_circle(m.x, m.y + s, 3.5 * s, INK);
    } else if p.laugh > 0.2 {
        draw_ellipse(m.x, m.y + s, 7.0 * s, 4.5 * s * p.laugh.max(0.5), 0.0, INK);
        draw_rectangle(m.x - 5.0 * s, m.y - 2.5 * s, 10.0 * s, 2.0 * s, BONE);
    } else {
        for k in 0..6 {
            let a = k as f32 / 5.0;
            let x = m.x - 8.0 * s + a * 16.0 * s;
            let y = m.y + (a * std::f32::consts::PI).sin() * 2.5 * s - (a - 0.2).max(0.0) * 2.0 * s;
            draw_circle(x, y, 1.2 * s, INK);
        }
    }
}

fn draw_fruit(pan: Vec2, s: f32) {
    let fruit = [
        (-11.0, -6.0, THREAD_ORANGE),
        (0.0, -9.0, LIPS),
        (11.0, -6.0, ES_GREEN),
        (-5.0, -14.0, THREAD_YELLOW),
        (6.0, -15.0, THREAD_ORANGE),
    ];
    for (x, y, c) in fruit {
        let at = pan + vec2(x * s, y * s);
        draw_circle(at.x, at.y, 6.5 * s, INK);
        draw_circle(at.x, at.y, 5.2 * s, c);
        draw_circle(
            at.x - 1.8 * s,
            at.y - 1.8 * s,
            1.4 * s,
            with_alpha(BONE, 0.6),
        );
    }
    // A leaf on the top orange.
    let leaf = pan + vec2(8.0 * s, -21.0 * s);
    draw_ellipse(leaf.x, leaf.y, 3.5 * s, 1.6 * s, -20.0, ES_GREEN_DEEP);
}

fn draw_coins(pan: Vec2, s: f32, d: f32) {
    let n = (7.0 * (1.0 - d)).round() as i32;
    for k in 0..n {
        let x = ((k * 5) % 7) as f32 * 4.0 - 12.0;
        let y = -4.0 - (k / 3) as f32 * 4.0;
        let at = pan + vec2(x * s, y * s);
        draw_ellipse(at.x, at.y, 6.5 * s, 3.2 * s, 0.0, INK);
        draw_ellipse(at.x, at.y, 5.4 * s, 2.4 * s, 0.0, WARN_GOLD);
    }
}
