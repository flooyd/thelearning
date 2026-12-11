//! What every boss shares: its pose (hit, laugh, defeat), the outlined
//! shape list bosses are built from, and `draw_boss`, which picks the art
//! by boss id.

use super::{
    bascula, borrow_checker, despertador, grand_index, jailer, lich, olla, pinata, shape_golem,
    unwrapper, veleta,
};
use crate::ui::rrect;
use macroquad::prelude::*;

#[derive(Debug, Clone, Default)]
pub struct BossPose {
    pub time: f32,
    /// 1 right after a stage falls: stagger and shake. Decays.
    pub hit: f32,
    /// 1 when the player fails: a mocking bounce. Decays.
    pub laugh: f32,
    /// 0 = standing .. 1 = kneeling, beaten. Eases toward its target.
    pub defeat: f32,
}

impl BossPose {
    pub fn update(&mut self, dt: f32, defeated: bool) {
        self.time += dt;
        self.hit = (self.hit - dt * 1.4).max(0.0);
        self.laugh = (self.laugh - dt * 1.1).max(0.0);
        let target = if defeated { 1.0 } else { 0.0 };
        self.defeat += (target - self.defeat) * (dt * 2.5).min(1.0);
    }

    pub fn trigger_hit(&mut self) {
        self.hit = 1.0;
    }

    pub fn trigger_laugh(&mut self) {
        self.laugh = 1.0;
    }
}

pub(super) enum Shape {
    Quad([Vec2; 4], Color),
    Rect(Rect, f32, Color),
    Circle(Vec2, f32, Color),
    Line(Vec2, Vec2, f32, Color),
}

impl Shape {
    /// `o` = outline growth; `None` colour = the fill's own.
    pub(super) fn draw(&self, o: f32, ink: Option<Color>) {
        match *self {
            Shape::Quad(p, c) => {
                let mid = (p[0] + p[1] + p[2] + p[3]) / 4.0;
                let q: Vec<Vec2> = p
                    .iter()
                    .map(|v| *v + (*v - mid).normalize_or_zero() * o * 1.4)
                    .collect();
                let c = ink.unwrap_or(c);
                draw_triangle(q[0], q[1], q[2], c);
                draw_triangle(q[0], q[2], q[3], c);
            }
            Shape::Rect(r, rad, c) => rrect(
                r.x - o,
                r.y - o,
                r.w + 2.0 * o,
                r.h + 2.0 * o,
                rad + o,
                ink.unwrap_or(c),
            ),
            Shape::Circle(p, r, c) => draw_circle(p.x, p.y, r + o, ink.unwrap_or(c)),
            Shape::Line(a, b, w, c) => {
                let c = ink.unwrap_or(c);
                draw_line(a.x, a.y, b.x, b.y, w + 2.0 * o, c);
                // Round caps so thick limbs don't end in hard corners.
                draw_circle(a.x, a.y, w / 2.0 + o, c);
                draw_circle(b.x, b.y, w / 2.0 + o, c);
            }
        }
    }
}

/// Draw the boss `id` standing (or hovering) over `feet`.
pub fn draw_boss(id: &str, feet: Vec2, s: f32, p: &BossPose) {
    match id {
        "f02-borrow-checker" => borrow_checker::draw_borrow_checker(feet, s, p),
        "f03-shape-golem" => shape_golem::draw_shape_golem(feet, s, p),
        "f04-grand-index" => grand_index::draw_grand_index(feet, s, p),
        "f05-unwrapper" => unwrapper::draw_unwrapper(feet, s, p),
        "f06-lich" => lich::draw_lich(feet, s, p),
        "es01-pinata" => pinata::draw_pinata(feet, s, p),
        "es02-bascula" => bascula::draw_bascula(feet, s, p),
        "es03-olla" => olla::draw_olla(feet, s, p),
        "es04-veleta" => veleta::draw_veleta(feet, s, p),
        "es05-despertador" => despertador::draw_despertador(feet, s, p),
        _ => jailer::draw_jailer(feet, s, p),
    }
}

/// Draw `parts` with one ink outline around the whole silhouette.
pub(super) fn draw_outlined(parts: &[Shape], o: f32, ink: Color) {
    for part in parts {
        part.draw(o, Some(ink));
    }
    for part in parts {
        part.draw(0.0, None);
    }
}
