//! The Shape Golem, floor 3's boss: a forge-built golem of plain shapes (a
//! square chest, round boulder shoulders, block legs, a wedge head) bound
//! in iron, with a glowing `=>` rune for a heart: it matches everything.
//! One fist is a cube, the other a cone. About 2.2 tiles tall at scale 1.

use super::boss::{BossPose, Shape, draw_outlined};
use super::palette::*;
use super::tiles::draw_glow;
use crate::view::{self, Face};
use macroquad::prelude::*;

/// Draw the Shape Golem standing on `feet`.
pub fn draw_shape_golem(feet: Vec2, s: f32, p: &BossPose) {
    let d = p.defeat;
    let alive = 1.0 - d;
    let t = p.time;
    let shake = (t * 55.0).sin() * 3.5 * s * p.hit;
    // Breathing: the body bobs slowly, like a bellows.
    let bob = (t * 1.6).sin() * 2.0 * s * alive;
    // Laughing: both fists pound up and down.
    let pound = (t * 11.0).sin().max(0.0) * 16.0 * s * p.laugh;
    // Beaten: it slumps down onto its knees.
    let sink = 30.0 * s * d;
    let b = vec2(feet.x + shake, feet.y);

    draw_ellipse(feet.x, feet.y, 46.0 * s, 9.0 * s, 0.0, SHADOW);

    let hip = b.y - 46.0 * s + sink;
    let chest = Rect::new(b.x - 30.0 * s, hip - 62.0 * s + bob, 60.0 * s, 62.0 * s);
    let sh_y = chest.y + 12.0 * s;
    let head = vec2(b.x + 4.0 * s * d, chest.y - 12.0 * s + 8.0 * s * d);
    let flail = 6.0 * s * p.hit;
    let cube = vec2(
        b.x - 56.0 * s - flail,
        hip - 10.0 * s - pound + 22.0 * s * d,
    );
    let cone = vec2(
        b.x + 56.0 * s + flail,
        hip - 14.0 * s - pound + 26.0 * s * d,
    );

    let mut parts = Vec::new();
    // Legs: two stone blocks (they fold under when beaten).
    for side in [-1.0, 1.0] {
        let leg_h = 46.0 * s - sink * 0.8;
        parts.push(Shape::Rect(
            Rect::new(
                b.x + side * 17.0 * s - 12.0 * s,
                b.y - leg_h,
                24.0 * s,
                leg_h,
            ),
            3.0 * s,
            GOLEM_STONE,
        ));
    }
    // Arms: iron chains of a limb from boulder shoulder to fist.
    for (side, hand) in [(-1.0, cube), (1.0, cone)] {
        let shoulder = vec2(b.x + side * 34.0 * s, sh_y + bob);
        parts.push(Shape::Line(shoulder, hand, 17.0 * s, GOLEM_IRON));
    }
    // The chest: a big square.
    parts.push(Shape::Rect(chest, 5.0 * s, GOLEM_STONE));
    for side in [-1.0, 1.0] {
        parts.push(Shape::Circle(
            vec2(b.x + side * 34.0 * s, sh_y + bob),
            16.0 * s,
            GOLEM_STONE,
        ));
    }
    // Fists: a cube and a cone.
    parts.push(Shape::Rect(
        Rect::new(cube.x - 14.0 * s, cube.y - 14.0 * s, 28.0 * s, 28.0 * s),
        3.0 * s,
        GOLEM_STONE,
    ));
    parts.push(Shape::Quad(
        [
            cone + vec2(-15.0 * s, -12.0 * s),
            cone + vec2(15.0 * s, -12.0 * s),
            cone + vec2(2.0 * s, 20.0 * s),
            cone + vec2(-2.0 * s, 20.0 * s),
        ],
        GOLEM_STONE,
    ));
    // Head: a wedge (wide brow, narrow jaw).
    parts.push(Shape::Quad(
        [
            head + vec2(-24.0 * s, -20.0 * s),
            head + vec2(24.0 * s, -20.0 * s),
            head + vec2(11.0 * s, 14.0 * s),
            head + vec2(-11.0 * s, 14.0 * s),
        ],
        GOLEM_STONE,
    ));

    draw_outlined(&parts, 2.5 * s, GOLEM_DEEP);

    // Details: light on the top faces, iron bands and rivets, cracks.
    let light = with_alpha(GOLEM_STONE_LIGHT, 0.7);
    // Iron rings banding each arm, so the limbs read against dark floors.
    for (side, hand) in [(-1.0, cube), (1.0, cone)] {
        let shoulder = vec2(b.x + side * 34.0 * s, sh_y + bob);
        for k in [0.45, 0.72] {
            let c = shoulder.lerp(hand, k);
            draw_circle(c.x, c.y, 9.5 * s, GOLEM_STONE_LIGHT);
            draw_circle(c.x, c.y, 7.0 * s, GOLEM_IRON);
        }
    }
    draw_rectangle(
        head.x - 20.0 * s,
        head.y - 17.0 * s,
        40.0 * s,
        3.0 * s,
        light,
    );
    draw_rectangle(
        chest.x + 4.0 * s,
        chest.y + 3.0 * s,
        chest.w - 8.0 * s,
        4.0 * s,
        light,
    );
    draw_rectangle(
        cube.x - 11.0 * s,
        cube.y - 11.0 * s,
        22.0 * s,
        3.0 * s,
        light,
    );
    for side in [-1.0, 1.0] {
        let c = vec2(b.x + side * 34.0 * s, sh_y + bob);
        draw_circle(
            c.x - 4.0 * s,
            c.y - 5.0 * s,
            6.0 * s,
            with_alpha(GOLEM_STONE_LIGHT, 0.5),
        );
    }
    for y in [chest.y + 16.0 * s, chest.y + chest.h - 12.0 * s] {
        draw_rectangle(chest.x, y, chest.w, 5.0 * s, GOLEM_IRON);
        for i in 0..4 {
            let x = chest.x + (8.0 + i as f32 * 14.6) * s;
            draw_circle(x, y + 2.5 * s, 1.6 * s, GOLEM_STONE_LIGHT);
        }
    }
    draw_line(
        chest.x + 8.0 * s,
        chest.y + chest.h - 20.0 * s,
        chest.x + 20.0 * s,
        chest.y + chest.h - 30.0 * s,
        1.6 * s,
        GOLEM_DEEP,
    );

    // One wide slit of an eye, glowing like the forge.
    let pulse = 0.85 + 0.15 * (t * 2.2).sin();
    let glow = alive * pulse * (1.0 + p.laugh * 0.6);
    let eye = head + vec2(0.0, -5.0 * s);
    if glow > 0.02 {
        draw_glow(eye, 26.0 * s, FORGE_EMBER, 0.4 * glow);
    }
    let eye_c = if alive > 0.3 {
        with_alpha(FORGE_EMBER, glow.min(1.0))
    } else {
        GOLEM_DEEP
    };
    draw_rectangle(eye.x - 13.0 * s, eye.y - 2.5 * s, 26.0 * s, 5.0 * s, eye_c);

    // The heart: a glowing `=>` rune between the bands.
    let size = 26.0 * s;
    let rune = "=>";
    let w = view::measure_face(rune, size, Face::Mono).width;
    let cy = chest.y + chest.h / 2.0 + 2.0 * s;
    if glow > 0.02 {
        draw_glow(vec2(b.x, cy), 30.0 * s, FORGE_EMBER, 0.3 * glow);
    }
    let c = with_alpha(FORGE_EMBER, 0.3 + 0.7 * alive);
    let base = cy + view::cap_height(size, Face::Mono) / 2.0;
    view::text_face(rune, b.x - w / 2.0, base, size, c, Face::Mono);
}
