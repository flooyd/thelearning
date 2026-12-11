//! La Piñata Parlanchina, the Spanish track's floor 1 boss: a classic
//! seven-point star piñata hanging from a rope, tissue-paper fringes on
//! every cone, streamers at the tips and a cheeky face. Laughing, she
//! swings and spins; hit, she jolts; beaten, she cracks open and candy
//! spills on the floor. About 2.2 tiles tall at scale 1.

use super::boss::BossPose;
use super::palette::*;
use super::tiles::draw_glow;
use macroquad::prelude::*;

const FRINGES: [Color; 5] = [
    PINATA_PINK,
    THREAD_ORANGE,
    THREAD_YELLOW,
    ES_GREEN,
    THREAD_BLUE,
];

/// Draw the piñata hanging over `feet`.
pub fn draw_pinata(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let ink = PINATA_INK;
    let o = 2.4 * s;

    // Swinging on her rope: gently always, wildly when hit or laughing.
    let swing =
        (t * 1.3).sin() * 0.06 + (t * 9.0).sin() * 0.18 * p.hit + (t * 5.0).sin() * 0.12 * p.laugh;
    let spin = (t * 0.7).sin() * 0.15 + p.laugh * t * 4.0;
    let pivot = vec2(feet.x, feet.y - 150.0 * s);
    let rope = 62.0 * s;
    let c = pivot + Vec2::from_angle(std::f32::consts::FRAC_PI_2 + swing) * rope;
    // Beaten: she drops to the floor and splits.
    let c = c.lerp(vec2(feet.x, feet.y - 26.0 * s), d);

    // Shadow grows as she falls.
    draw_ellipse(feet.x, feet.y, (34.0 + 12.0 * d) * s, 7.0 * s, 0.0, SHADOW);

    if alive > 0.05 {
        draw_line(
            pivot.x,
            pivot.y - 60.0 * s,
            c.x,
            c.y - 24.0 * s,
            2.0 * s,
            STRAW_DARK,
        );
    }
    // Candy spilling out once she's broken.
    if d > 0.2 {
        for i in 0..14 {
            let a = i as f32 * 2.4;
            let r = (18.0 + (i % 5) as f32 * 9.0) * s * d;
            let at = vec2(
                feet.x + a.cos() * r * 1.4,
                feet.y - 4.0 * s + a.sin().abs() * -3.0 * s,
            );
            let col = FRINGES[i % FRINGES.len()];
            draw_circle(at.x, at.y, 3.0 * s + 1.0 * s, ink);
            draw_circle(at.x, at.y, 3.0 * s, col);
            // Twisted wrapper ends.
            draw_line(at.x - 5.0 * s, at.y, at.x + 5.0 * s, at.y, 1.5 * s, col);
        }
    }

    // Seven cones round the body, each a striped spike with a streamer.
    let split = 14.0 * s * d;
    let r_body = 24.0 * s;
    for pass in 0..2 {
        for k in 0..7 {
            let a = spin + k as f32 * std::f32::consts::TAU / 7.0 - std::f32::consts::FRAC_PI_2;
            let dir = Vec2::from_angle(a);
            let side_off = if dir.x < 0.0 { -split } else { split };
            let base = c + vec2(side_off, 0.0) + dir * r_body * 0.75;
            let tip = c + vec2(side_off, 0.0) + dir * (r_body + 30.0 * s) * (1.0 - 0.3 * d);
            let n = dir.perp() * 9.0 * s;
            if pass == 0 {
                draw_triangle(base + n * 1.25, base - n * 1.25, tip + dir * o * 1.6, ink);
                continue;
            }
            // Stripes of fringe from base to tip.
            for b in 0..4 {
                let t0 = b as f32 / 4.0;
                let t1 = (b as f32 + 1.0) / 4.0;
                let p0 = base.lerp(tip, t0);
                let p1 = base.lerp(tip, t1);
                let w0 = 1.0 - t0;
                let w1 = 1.0 - t1;
                let col = FRINGES[(k + b) % FRINGES.len()];
                draw_triangle(p0 + n * w0, p0 - n * w0, p1 + n * w1, col);
                draw_triangle(p0 - n * w0, p1 - n * w1, p1 + n * w1, col);
                // Fringe cuts along the stripe's edge.
                for j in 0..3 {
                    let e = p0.lerp(p1, (j as f32 + 0.5) / 3.0);
                    let w = 1.0 - (t0 + (t1 - t0) * (j as f32 + 0.5) / 3.0);
                    draw_line(
                        e.x + n.x * w,
                        e.y + n.y * w,
                        e.x + n.x * w * 1.35,
                        e.y + n.y * w * 1.35,
                        1.0 * s,
                        with_alpha(ink, 0.35),
                    );
                }
            }
            // Streamers flutter from the tip.
            for j in 0..2 {
                let flutter = (t * 7.0 + k as f32 + j as f32).sin() * 4.0 * s;
                let end = tip
                    + dir * 12.0 * s
                    + dir.perp() * (flutter + (j as f32 - 0.5) * 6.0 * s)
                    + vec2(0.0, 8.0 * s);
                let col = FRINGES[(k * 2 + j + 1) % FRINGES.len()];
                draw_line(tip.x, tip.y, end.x, end.y, 2.2 * s, col);
            }
        }
    }

    // The body: a round pot covered in pink fringe (split in two halves
    // once she's broken).
    for (dx, from, to) in [(-split, 0.5, 1.5), (split, -0.5, 0.5)] {
        let bc = c + vec2(dx, 0.0);
        if d < 0.05 {
            draw_circle(bc.x, bc.y, r_body + o, ink);
            draw_circle(bc.x, bc.y, r_body, PINATA_PINK);
            break;
        }
        // Half discs (fans of triangles).
        let steps = 12;
        for i in 0..steps {
            let a0 = (from + (to - from) * i as f32 / steps as f32) * std::f32::consts::PI;
            let a1 = (from + (to - from) * (i + 1) as f32 / steps as f32) * std::f32::consts::PI;
            let p0 = bc + Vec2::from_angle(a0) * (r_body + o);
            let p1 = bc + Vec2::from_angle(a1) * (r_body + o);
            draw_triangle(bc, p0, p1, ink);
        }
        for i in 0..steps {
            let a0 = (from + (to - from) * i as f32 / steps as f32) * std::f32::consts::PI;
            let a1 = (from + (to - from) * (i + 1) as f32 / steps as f32) * std::f32::consts::PI;
            let p0 = bc + Vec2::from_angle(a0) * r_body;
            let p1 = bc + Vec2::from_angle(a1) * r_body;
            draw_triangle(bc, p0, p1, PINATA_PINK);
        }
    }
    // Fringe rows on the body.
    if d < 0.05 {
        for row in 0..3 {
            let y = c.y - 10.0 * s + row as f32 * 10.0 * s;
            let half = (r_body * r_body - (y - c.y).powi(2)).max(0.0).sqrt();
            let col = FRINGES[(row + 1) % FRINGES.len()];
            draw_rectangle(
                c.x - half,
                y - 1.5 * s,
                half * 2.0,
                3.0 * s,
                with_alpha(col, 0.7),
            );
        }
    }

    // The face: big eyes and a cheeky grin (dizzy crosses when beaten).
    let face = c + vec2(0.0, -2.0 * s);
    if alive > 0.4 {
        let pulse = 0.85 + 0.15 * (t * 2.0).sin();
        if p.laugh > 0.1 {
            draw_glow(face, 34.0 * s, THREAD_YELLOW, 0.3 * p.laugh * pulse);
        }
        for side in [-1.0, 1.0] {
            let e = face + vec2(side * 8.0 * s, -3.0 * s);
            draw_circle(e.x, e.y, 5.5 * s, BONE);
            draw_circle(e.x, e.y, 5.5 * s - 0.1, BONE);
            let look = vec2((t * 0.8).sin() * 1.5 * s, 0.5 * s);
            draw_circle(e.x + look.x, e.y + look.y, 2.8 * s, ink);
            draw_circle(
                e.x + look.x - 1.0 * s,
                e.y + look.y - 1.0 * s,
                0.9 * s,
                BONE,
            );
            // Long paper lashes.
            for l in 0..3 {
                let a = -std::f32::consts::FRAC_PI_2 + side * (0.4 + l as f32 * 0.35);
                let from = e + Vec2::from_angle(a) * 5.5 * s;
                let to = e + Vec2::from_angle(a) * 8.5 * s;
                draw_line(from.x, from.y, to.x, to.y, 1.2 * s, ink);
            }
        }
        let grin = 1.0 + p.laugh * 1.5;
        let m = face + vec2(0.0, 8.0 * s);
        draw_ellipse(m.x, m.y, 7.0 * s, 2.5 * s * grin, 0.0, ink);
        draw_ellipse(
            m.x,
            m.y + 1.0 * s * grin,
            4.0 * s,
            1.2 * s * grin,
            0.0,
            LIPS,
        );
    } else {
        for side in [-1.0, 1.0] {
            let e = c + vec2(side * (8.0 * s + split), -5.0 * s);
            let k = 2.8 * s;
            draw_line(e.x - k, e.y - k, e.x + k, e.y + k, 1.6 * s, ink);
            draw_line(e.x - k, e.y + k, e.x + k, e.y - k, 1.6 * s, ink);
        }
    }
}
