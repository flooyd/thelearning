//! Lupita, the hero of the Spanish track (Ferris's counterpart): a
//! Mexican adventurer in a woven straw sombrero with pom-poms, an embroidered
//! blouse, a long braid and a green skirt. One hand holds a flashcard, the
//! other sits on her hip. Big on expression: eyebrows, lashes, a red
//! smile, gold hoops. Procedural, outlined in ink like everyone else.
//!
//! At scale 1 she's about 96 px from her feet to the top of the sombrero.

use super::doc::Mood;
use super::palette::*;
use macroquad::prelude::*;

/// Animation state; the owner advances `time` and sets the rest.
#[derive(Debug, Clone, Default)]
pub struct LupitaPose {
    pub time: f32,
    pub talking: bool,
    /// Facing: -1 left .. 1 right (she looks toward Ferris).
    pub look: f32,
    /// Horizontal velocity (px/s): walking bob and skirt sway.
    pub vx: f32,
    /// Overall speed (px/s), for the walk.
    pub speed: f32,
    /// Happy: arms up. Alert: one eyebrow raised, card held out.
    pub mood: Mood,
}

impl LupitaPose {
    fn blink(&self) -> f32 {
        let p = (self.time + 2.1) % 3.9;
        if p < 0.12 {
            (p / 0.06 - 1.0).abs()
        } else {
            1.0
        }
    }
}

/// Height above her feet where a speech bubble should start (scale 1).
pub const HEAD_ROOM: f32 = 104.0;

/// Draw Lupita standing on `feet`.
pub fn draw_lupita(feet: Vec2, s: f32, p: &LupitaPose) {
    let f = if p.look < 0.0 { -1.0 } else { 1.0 };
    let walking = (p.speed / 160.0).clamp(0.0, 1.0);
    let step = (p.time * 10.0).sin();
    let bob = step.abs() * 2.0 * s * walking + (p.time * 1.8).sin() * 0.6 * s;
    let sway = (-p.vx / 200.0).clamp(-1.0, 1.0) * 4.0 * s + step * 1.5 * s * walking;
    let x = |dx: f32| feet.x + dx * f * s;
    let ink = LUPITA_INK;
    let o = 2.2 * s;

    draw_ellipse(feet.x, feet.y, 22.0 * s, 5.5 * s, 0.0, SHADOW);

    let waist = feet.y - 40.0 * s - bob;
    let shoulder = waist - 22.0 * s;
    let head = vec2(x(0.5), shoulder - 13.0 * s);
    let happy = p.mood == Mood::Happy;
    let alert = p.mood == Mood::Alert;

    // Shoes peeking out under the hem, stepping.
    for (side, ph) in [(-1.0, 0.0), (1.0, std::f32::consts::PI)] {
        let lift = ((p.time * 10.0 + ph).sin().max(0.0)) * 2.5 * s * walking;
        let c = vec2(x(side * 7.0), feet.y - 2.0 * s - lift);
        draw_ellipse(c.x, c.y, 6.0 * s + o, 3.0 * s + o, 0.0, ink);
        draw_ellipse(c.x, c.y, 6.0 * s, 3.0 * s, 0.0, LIPS);
    }

    // The braid hangs behind her back shoulder (drawn first, behind).
    let braid_top = head + vec2(-8.0 * f * s, 4.0 * s);
    let braid_end = vec2(x(-13.0) + sway * 0.4, waist + 4.0 * s);
    draw_line(
        braid_top.x,
        braid_top.y,
        braid_end.x,
        braid_end.y,
        7.0 * s + 2.0 * o,
        ink,
    );
    for k in 0..5 {
        let t = k as f32 / 4.0;
        let c = braid_top.lerp(braid_end, t);
        draw_circle(c.x, c.y, 3.8 * s, LUPITA_HAIR);
    }
    draw_circle(braid_end.x, braid_end.y + 2.0 * s, 3.0 * s, THREAD_PINK);

    // Skirt: a flared trapezoid with ruffle bands and a scalloped hem.
    let hem = feet.y - 4.0 * s;
    // (Corners in screen order, not mirrored: a mirrored quad twists.)
    let skirt = [
        vec2(feet.x - 13.0 * s, waist),
        vec2(feet.x + 13.0 * s, waist),
        vec2(feet.x + 23.0 * s + sway, hem),
        vec2(feet.x - 23.0 * s + sway, hem),
    ];
    quad(&skirt, ink, o);
    quad(&skirt, ES_GREEN_DEEP, 0.0);
    for (k, c) in [(0.62, THREAD_PINK), (0.8, THREAD_ORANGE)] {
        let a = skirt[0].lerp(skirt[3], k);
        let b = skirt[1].lerp(skirt[2], k);
        let a2 = skirt[0].lerp(skirt[3], k + 0.07);
        let b2 = skirt[1].lerp(skirt[2], k + 0.07);
        quad(&[a, b, b2, a2], c, 0.0);
    }
    for i in 0..7 {
        let c = skirt[3].lerp(skirt[2], (i as f32 + 0.5) / 7.0);
        draw_circle(c.x, c.y, 3.2 * s, ES_GREEN_DEEP);
    }
    // A pink sash at the waist.
    draw_rectangle(
        x(-13.0).min(x(13.0)),
        waist - 3.0 * s,
        26.0 * s,
        5.0 * s,
        THREAD_PINK,
    );

    // Arms: one on her hip, one holding the flashcard (both up when happy).
    let sh_back = vec2(x(-12.0), shoulder + 4.0 * s);
    let sh_front = vec2(x(12.0), shoulder + 4.0 * s);
    let wave = (p.time * 12.0).sin() * 3.0 * s;
    let (hand_back, elbow_back) = if happy {
        (
            vec2(x(-20.0), shoulder - 16.0 * s + wave),
            vec2(x(-20.0), shoulder - 2.0 * s),
        )
    } else {
        // Hand on hip: the elbow juts out.
        (vec2(x(-12.0), waist), vec2(x(-22.0), shoulder + 12.0 * s))
    };
    let raise = if happy {
        -18.0
    } else if alert || p.talking {
        -6.0 + (p.time * 3.0).sin() * 1.5
    } else {
        6.0
    };
    let hand_front = vec2(
        x(22.0),
        shoulder + raise * s - if happy { wave } else { 0.0 },
    );
    let elbow_front = vec2(x(19.0), shoulder + 10.0 * s);
    for (sh, el, hd) in [
        (sh_back, elbow_back, hand_back),
        (sh_front, elbow_front, hand_front),
    ] {
        for (a, b) in [(sh, el), (el, hd)] {
            draw_line(a.x, a.y, b.x, b.y, 5.0 * s + 2.0 * o, ink);
        }
        draw_circle(hd.x, hd.y, 3.4 * s + o, ink);
    }
    for (sh, el, hd) in [
        (sh_back, elbow_back, hand_back),
        (sh_front, elbow_front, hand_front),
    ] {
        draw_line(sh.x, sh.y, el.x, el.y, 5.0 * s, LUPITA_SKIN);
        draw_line(el.x, el.y, hd.x, hd.y, 5.0 * s, LUPITA_SKIN);
        draw_circle(el.x, el.y, 2.5 * s, LUPITA_SKIN);
        draw_circle(hd.x, hd.y, 3.4 * s, LUPITA_SKIN);
    }

    // Blouse: a rounded body with puffed sleeves and an embroidered yoke.
    let body = Rect::new(feet.x - 13.0 * s, shoulder, 26.0 * s, waist - shoulder);
    crate::ui::rrect(
        body.x - o,
        body.y - o,
        body.w + 2.0 * o,
        body.h + 2.0 * o,
        6.0 * s + o,
        ink,
    );
    for sh in [sh_back, sh_front] {
        draw_circle(sh.x, sh.y, 6.5 * s + o, ink);
    }
    crate::ui::rrect(body.x, body.y, body.w, body.h, 6.0 * s, BLOUSE);
    for sh in [sh_back, sh_front] {
        draw_circle(sh.x, sh.y, 6.5 * s, BLOUSE);
    }
    // Square neckline with flowers stitched round it.
    let neck_y = shoulder + 2.0 * s;
    draw_rectangle(
        feet.x - 6.0 * s,
        shoulder - 1.0 * s,
        12.0 * s,
        5.0 * s,
        LUPITA_SKIN,
    );
    let flowers = [
        THREAD_PINK,
        THREAD_ORANGE,
        THREAD_BLUE,
        THREAD_YELLOW,
        ES_GREEN,
    ];
    for i in 0..7 {
        let t = i as f32 / 6.0;
        let fx = feet.x + (-10.0 + 20.0 * t) * s;
        let fy = neck_y + 5.0 * s + (t - 0.5).abs() * 4.0 * s;
        let c = flowers[i % flowers.len()];
        draw_circle(fx, fy, 2.1 * s, c);
        draw_circle(fx, fy, 0.8 * s, THREAD_YELLOW);
    }

    // The flashcard in her front hand (behind the hand, card first).
    if !happy {
        let c = hand_front + vec2(3.0 * f * s, -9.0 * s);
        let (w, h) = (15.0 * s, 11.0 * s);
        let tilt = 0.2 * f + (p.time * 1.7).sin() * 0.04;
        let (u, v) = (Vec2::from_angle(tilt), Vec2::from_angle(tilt).perp());
        let q = [
            c - u * w / 2.0 - v * h / 2.0,
            c + u * w / 2.0 - v * h / 2.0,
            c + u * w / 2.0 + v * h / 2.0,
            c - u * w / 2.0 + v * h / 2.0,
        ];
        quad(&q, ink, o * 0.8);
        quad(&q, BONE, 0.0);
        // A green "¡!" and a scribble of a word.
        let m = c - u * w * 0.28;
        draw_line(
            m.x,
            m.y - v.y * 3.0 * s,
            m.x,
            m.y + 1.5 * s,
            1.6 * s,
            ES_GREEN_DEEP,
        );
        draw_circle(m.x, m.y + 3.5 * s, 0.9 * s, ES_GREEN_DEEP);
        let a = c - u * w * 0.1;
        let b = c + u * w * 0.35;
        draw_line(a.x, a.y, b.x, b.y, 1.4 * s, INK_SOFT);
        draw_circle(hand_front.x, hand_front.y, 3.4 * s, LUPITA_SKIN);
    }

    // Head.
    draw_circle(head.x, head.y, 12.0 * s + o, ink);
    draw_circle(head.x, head.y, 12.0 * s, LUPITA_SKIN);
    // Hair: dark, parted, framing the face under the hat.
    draw_circle(head.x - 7.0 * f * s, head.y - 3.0 * s, 6.5 * s, LUPITA_HAIR);
    draw_circle(head.x + 6.0 * f * s, head.y - 6.0 * s, 5.0 * s, LUPITA_HAIR);
    // Gold hoop on the visible ear.
    draw_circle_lines(
        head.x - 9.5 * f * s,
        head.y + 7.0 * s,
        3.0 * s,
        1.3 * s,
        GILT,
    );

    // Face, turned toward `f`.
    let face = head + vec2(3.0 * f * s, 2.0 * s);
    let blink = p.blink();
    for side in [-1.0f32, 1.0] {
        let e = face + vec2(side * 4.4 * s, -s);
        if blink > 0.3 {
            draw_ellipse(e.x, e.y, 1.9 * s, 2.6 * s * blink, 0.0, LUPITA_INK);
            draw_circle(e.x + 0.6 * s, e.y - 0.9 * s, 0.7 * s, BONE);
        } else {
            draw_line(e.x - 2.0 * s, e.y, e.x + 2.0 * s, e.y, 1.2 * s, LUPITA_INK);
        }
        // Lashes: a flick at the outer corner.
        let outer = e + vec2(side * 2.0 * s, -1.8 * s);
        draw_line(
            outer.x,
            outer.y,
            outer.x + side * 1.6 * s,
            outer.y - 1.2 * s,
            1.0 * s,
            LUPITA_INK,
        );
        // Eyebrows: arched; the front one shoots up when she's alert.
        let lift = if alert && side * f > 0.0 { 2.5 } else { 0.0 };
        let b = e + vec2(0.0, -5.0 * s - lift * s);
        draw_line(
            b.x - 2.4 * s,
            b.y + 0.8 * s,
            b.x,
            b.y - 0.6 * s,
            1.3 * s,
            LUPITA_HAIR,
        );
        draw_line(
            b.x,
            b.y - 0.6 * s,
            b.x + 2.4 * s,
            b.y + 0.6 * s,
            1.3 * s,
            LUPITA_HAIR,
        );
        // Blush.
        draw_circle(
            e.x + side * 1.5 * s,
            e.y + 4.5 * s,
            2.2 * s,
            with_alpha(THREAD_PINK, 0.35),
        );
    }
    // Mouth: a red smile; open and moving when she talks.
    let m = face + vec2(0.0, 6.0 * s);
    let open = if p.talking {
        ((p.time * 16.0).sin() * 0.5 + 0.5) * 2.2 * s
    } else if happy {
        1.8 * s
    } else {
        0.0
    };
    if open > 0.3 * s {
        draw_ellipse(m.x, m.y, 3.2 * s, open + 0.8 * s, 0.0, LIPS);
        draw_ellipse(m.x, m.y + open * 0.3, 2.0 * s, open * 0.5, 0.0, LUPITA_INK);
    } else {
        for k in 0..5 {
            let t = k as f32 / 4.0 - 0.5;
            draw_circle(
                m.x + t * 7.0 * s,
                m.y - (0.25 - t * t) * 3.0 * s,
                1.1 * s,
                LIPS,
            );
        }
    }

    // The sombrero: a wide straw brim curling up at the ends, a tall crown
    // with a woven band, pom-poms dangling from the brim.
    let tilt = 2.0 * f * s;
    let brim = head + vec2(0.0, -12.5 * s);
    let crown_base = brim + vec2(tilt * 0.3, -s);
    let crown = [
        crown_base + vec2(-10.0 * s, 0.0),
        crown_base + vec2(10.0 * s, 0.0),
        crown_base + vec2(7.0 * s + tilt, -17.0 * s),
        crown_base + vec2(-7.0 * s + tilt, -17.0 * s),
    ];
    // Ink pass.
    draw_ellipse(brim.x, brim.y, 34.0 * s + o, 6.5 * s + o, 0.0, ink);
    for side in [-1.0, 1.0] {
        draw_ellipse(
            brim.x + side * 30.0 * s,
            brim.y - 3.0 * s,
            6.0 * s + o,
            4.0 * s + o,
            side * 0.5,
            ink,
        );
    }
    quad(&crown, ink, o);
    draw_circle(
        crown_base.x + tilt,
        crown_base.y - 17.0 * s,
        7.0 * s + o,
        ink,
    );
    // Fill.
    draw_ellipse(brim.x, brim.y, 34.0 * s, 6.5 * s, 0.0, STRAW);
    for side in [-1.0, 1.0] {
        draw_ellipse(
            brim.x + side * 30.0 * s,
            brim.y - 3.0 * s,
            6.0 * s,
            4.0 * s,
            side * 0.5,
            STRAW,
        );
    }
    // Weave: rings on the brim.
    for r in [0.55, 0.8] {
        draw_ellipse_lines(
            brim.x,
            brim.y,
            34.0 * s * r,
            6.5 * s * r,
            0.0,
            1.0 * s,
            STRAW_DARK,
        );
    }
    quad(&crown, STRAW, 0.0);
    draw_circle(crown_base.x + tilt, crown_base.y - 17.0 * s, 7.0 * s, STRAW);
    // Band: green with a pink zigzag.
    let b0 = crown[0].lerp(crown[3], 0.15);
    let b1 = crown[1].lerp(crown[2], 0.15);
    let b2 = crown[1].lerp(crown[2], 0.42);
    let b3 = crown[0].lerp(crown[3], 0.42);
    quad(&[b0, b1, b2, b3], ES_GREEN, 0.0);
    for i in 0..5 {
        let t0 = i as f32 / 5.0;
        let t1 = (i as f32 + 0.5) / 5.0;
        let lo = b0.lerp(b1, t0);
        let hi = b3.lerp(b2, t1);
        let lo2 = b0.lerp(b1, t0 + 0.2);
        draw_line(lo.x, lo.y, hi.x, hi.y, 1.2 * s, THREAD_PINK);
        draw_line(hi.x, hi.y, lo2.x, lo2.y, 1.2 * s, THREAD_PINK);
    }
    // Pom-poms along the brim's outer edges (clear of her face), swinging
    // as she walks.
    let poms = [THREAD_PINK, THREAD_ORANGE, THREAD_BLUE, THREAD_YELLOW];
    for (i, c) in poms.iter().enumerate() {
        let t = [0.03, 0.15, 0.85, 0.97][i];
        let a = std::f32::consts::PI * (1.0 - t);
        let at = brim + vec2(a.cos() * 32.0 * s, a.sin() * 6.0 * s);
        let swing = (p.time * 6.0 + i as f32).sin() * 1.5 * s * (0.3 + walking);
        let end = at + vec2(swing, 5.0 * s);
        draw_line(at.x, at.y, end.x, end.y, 0.8 * s, STRAW_DARK);
        draw_circle(end.x, end.y, 2.4 * s + 0.8 * s, ink);
        draw_circle(end.x, end.y, 2.4 * s, *c);
    }
}

/// A filled quad, grown by `o` from its centre (for the ink pass).
fn quad(q: &[Vec2; 4], c: Color, o: f32) {
    let mid = (q[0] + q[1] + q[2] + q[3]) / 4.0;
    let g: Vec<Vec2> = q
        .iter()
        .map(|v| *v + (*v - mid).normalize_or_zero() * o * 1.4)
        .collect();
    draw_triangle(g[0], g[1], g[2], c);
    draw_triangle(g[0], g[2], g[3], c);
}
