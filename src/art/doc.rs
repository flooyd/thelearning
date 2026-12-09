//! Doc, Ferris's companion: a small hovering CRT computer whose face glows
//! on its screen, and the keeper of the Codex. Procedural like Ferris.
//!
//! Two passes again: every shell part is first drawn inflated in
//! `DOC_SHELL_DEEP` (the ink outline), then filled.

use super::palette::*;
use super::tiles::draw_glow;
use crate::ui::{rrect, rrect_lines};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mood {
    #[default]
    Neutral,
    /// ^ ^ eyes, arms up.
    Happy,
    /// Wide eyes, round mouth: "I've got something for you".
    Alert,
}

/// Animation state; the owner advances `time`, sets the rest each frame.
#[derive(Debug, Clone, Default)]
pub struct DocPose {
    pub time: f32,
    /// Talking: the mouth moves and the antenna lights up.
    pub talking: bool,
    /// Gaze: -1 left .. 1 right.
    pub look: f32,
    /// Horizontal velocity (px/s), for antenna sway and lean.
    pub vx: f32,
    pub mood: Mood,
    /// Show the gold "new pages" badge.
    pub badge: bool,
}

impl DocPose {
    fn blink(&self) -> f32 {
        // Offset from Ferris's blink so they don't blink in sync.
        let p = (self.time + 1.3) % 4.3;
        if p < 0.12 {
            (p / 0.06 - 1.0).abs()
        } else {
            1.0
        }
    }
}

/// Draw Doc hovering above `ground` (the floor point under it; the shadow
/// goes there). At scale 1 the body is 40×34 px.
pub fn draw_doc(ground: Vec2, s: f32, p: &DocPose) {
    let bob = (p.time * 2.4).sin();
    let hover = (30.0 + bob * 3.0) * s;
    let c = ground - vec2(0.0, hover + 17.0 * s);
    let lean = (p.vx / 300.0).clamp(-1.0, 1.0);

    // Shadow and thruster glow.
    draw_ellipse(
        ground.x,
        ground.y,
        15.0 * s * (1.0 - bob * 0.08),
        4.5 * s,
        0.0,
        SHADOW,
    );
    draw_glow(
        c + vec2(0.0, 22.0 * s),
        18.0 * s,
        RUNE_GLOW,
        0.45 + 0.1 * bob,
    );

    let happy = p.mood == Mood::Happy;
    let arm_y = if happy { -6.0 } else { 4.0 + bob * 1.5 };
    let wave = if happy {
        (p.time * 12.0).sin() * 2.0
    } else {
        0.0
    };
    let arms = [
        c + vec2(-23.0 * s, (arm_y + wave) * s),
        c + vec2(23.0 * s, (arm_y - wave) * s),
    ];
    let tip = c + vec2((6.0 - lean * 5.0) * s, -31.0 * s);
    let stalk = c + vec2(6.0 * s, -21.0 * s);

    // Outline pass.
    let o = 2.0 * s;
    draw_line(
        stalk.x,
        stalk.y,
        tip.x,
        tip.y,
        2.0 * s + 2.0 * o,
        DOC_SHELL_DEEP,
    );
    draw_circle(tip.x, tip.y, 3.2 * s + o, DOC_SHELL_DEEP);
    for a in arms {
        draw_circle(a.x, a.y, 4.0 * s + o, DOC_SHELL_DEEP);
    }
    rrect(
        c.x - 13.0 * s - o,
        c.y - 22.0 * s - o,
        26.0 * s + 2.0 * o,
        10.0 * s + 2.0 * o,
        3.0 * s + o,
        DOC_SHELL_DEEP,
    );
    rrect(
        c.x - 20.0 * s - o,
        c.y - 17.0 * s - o,
        40.0 * s + 2.0 * o,
        34.0 * s + 2.0 * o,
        6.0 * s + o,
        DOC_SHELL_DEEP,
    );

    // Fill pass: antenna, arms, the CRT's back, the case.
    draw_line(stalk.x, stalk.y, tip.x, tip.y, 2.0 * s, DOC_SHELL_DARK);
    let tip_c = if p.talking && (p.time * 8.0).sin() > 0.0 {
        FERRIS_LIGHT
    } else {
        FERRIS
    };
    draw_circle(tip.x, tip.y, 3.2 * s, tip_c);
    draw_circle(tip.x - s, tip.y - s, 1.0 * s, FERRIS_SHINE);
    for a in arms {
        draw_circle(a.x, a.y, 4.0 * s, DOC_SHELL);
        draw_circle(a.x - 1.2 * s, a.y - 1.2 * s, 1.4 * s, DOC_SHELL_LIGHT);
    }
    rrect(
        c.x - 13.0 * s,
        c.y - 22.0 * s,
        26.0 * s,
        10.0 * s,
        3.0 * s,
        DOC_SHELL_DARK,
    );
    rrect(
        c.x - 20.0 * s,
        c.y - 17.0 * s,
        40.0 * s,
        34.0 * s,
        6.0 * s,
        DOC_SHELL_DARK,
    );
    rrect(
        c.x - 20.0 * s,
        c.y - 17.0 * s,
        40.0 * s,
        27.0 * s,
        6.0 * s,
        DOC_SHELL,
    );
    draw_rectangle(
        c.x - 14.0 * s,
        c.y - 15.5 * s,
        22.0 * s,
        1.5 * s,
        DOC_SHELL_LIGHT,
    );

    // Chin: floppy slot and a power LED.
    draw_rectangle(
        c.x - 1.0 * s,
        c.y + 11.5 * s,
        13.0 * s,
        2.0 * s,
        DOC_SHELL_DEEP,
    );
    let led = 0.6 + 0.4 * (p.time * 3.0).sin();
    draw_circle(
        c.x - 12.0 * s,
        c.y + 12.5 * s,
        1.7 * s,
        with_alpha(RUNE_SOLVED, led),
    );

    // Screen: glass, phosphor wash, scanlines.
    let (sx, sy, sw, sh) = (c.x - 15.0 * s, c.y - 13.0 * s, 30.0 * s, 20.0 * s);
    rrect(sx, sy, sw, sh, 3.0 * s, DOC_SCREEN);
    rrect(
        sx + s,
        sy + s,
        sw - 2.0 * s,
        sh - 2.0 * s,
        2.5 * s,
        with_alpha(RUNE_GLOW, 0.07),
    );
    let mut ly = sy + 2.0 * s;
    while ly < sy + sh - s {
        draw_rectangle(
            sx + 1.5 * s,
            ly,
            sw - 3.0 * s,
            0.6 * s,
            with_alpha(RUNE_GLOW, 0.05),
        );
        ly += 2.5 * s;
    }
    rrect_lines(sx, sy, sw, sh, 3.0 * s, 1.2 * s, DOC_SHELL_DARK);

    // Face, in phosphor.
    let glow = RUNE_GLOW;
    let look = p.look.clamp(-1.0, 1.0) * 2.0 * s;
    let ey = c.y - 5.5 * s;
    for side in [-1.0, 1.0] {
        let ex = c.x + side * 6.0 * s + look;
        match p.mood {
            Mood::Happy => {
                // ^ eyes
                draw_line(ex - 2.5 * s, ey + 1.5 * s, ex, ey - 1.5 * s, 1.6 * s, glow);
                draw_line(ex, ey - 1.5 * s, ex + 2.5 * s, ey + 1.5 * s, 1.6 * s, glow);
            }
            mood => {
                let h = if mood == Mood::Alert { 7.5 } else { 6.0 } * s * p.blink().max(0.15);
                rrect(ex - 1.8 * s, ey - h / 2.0, 3.6 * s, h, 1.5 * s, glow);
            }
        }
    }
    let my = c.y + 2.5 * s;
    let mx = c.x + look;
    if p.talking {
        let open = (1.2 + 2.6 * (p.time * 14.0).sin().abs()) * s;
        rrect(mx - 3.0 * s, my - open / 2.0, 6.0 * s, open, 1.2 * s, glow);
    } else if p.mood == Mood::Alert {
        draw_circle_lines(mx, my, 1.8 * s, 1.2 * s, glow);
    } else {
        // A small smile: three segments of an arc.
        let pts: Vec<Vec2> = (0..4)
            .map(|i| {
                let t = i as f32 / 3.0 * 2.0 - 1.0;
                vec2(mx + t * 3.5 * s, my - 0.8 * s + (1.0 - t * t) * 1.6 * s)
            })
            .collect();
        for w in pts.windows(2) {
            draw_line(w[0].x, w[0].y, w[1].x, w[1].y, 1.4 * s, glow);
        }
    }

    if p.badge {
        // A bobbing gold diamond: unread pages.
        let b = tip + vec2(9.0 * s, -6.0 * s + (p.time * 4.0).sin() * 1.5 * s);
        crate::ui::diamond(b.x, b.y, 5.0 * s + 1.5, DOC_SHELL_DEEP, false);
        crate::ui::diamond(b.x, b.y, 5.0 * s, WARN_GOLD, true);
    }
}
