//! Lightweight particles: bursts of sparks and confetti, footstep dust,
//! torch embers. A `Particles` lives in screen space (`draw`) or world space
//! (`draw_at(camera offset)`), whichever its owner spawns in.

use super::palette::with_alpha;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// Falls, spins: bursts.
    Spark,
    /// Hangs and spreads: footsteps, landings.
    Dust,
    /// Rises and sways: torches.
    Ember,
}

struct Particle {
    kind: Kind,
    pos: Vec2,
    vel: Vec2,
    life: f32,
    max_life: f32,
    size: f32,
    color: Color,
    spin: f32,
}

#[derive(Default)]
pub struct Particles {
    list: Vec<Particle>,
}

impl Particles {
    /// Radial burst of `n` particles at `pos`, picking colors from `colors`.
    pub fn burst(&mut self, pos: Vec2, n: usize, speed: f32, colors: &[Color]) {
        for _ in 0..n {
            let a = gen_range(0.0, std::f32::consts::TAU);
            let s = speed * gen_range(0.35, 1.0);
            let max_life = gen_range(0.6, 1.3);
            self.list.push(Particle {
                kind: Kind::Spark,
                pos,
                vel: Vec2::from_angle(a) * s - vec2(0.0, speed * 0.4),
                life: max_life,
                max_life,
                size: gen_range(2.0, 5.0),
                color: colors[gen_range(0, colors.len())],
                spin: gen_range(-8.0, 8.0),
            });
        }
    }

    /// A low puff of `n` dust motes at `pos`, drifting sideways.
    pub fn puff(&mut self, pos: Vec2, n: usize, color: Color) {
        for _ in 0..n {
            let max_life = gen_range(0.35, 0.6);
            self.list.push(Particle {
                kind: Kind::Dust,
                pos: pos + vec2(gen_range(-6.0, 6.0), gen_range(-2.0, 2.0)),
                vel: vec2(gen_range(-38.0, 38.0), gen_range(-22.0, -6.0)),
                life: max_life,
                max_life,
                size: gen_range(2.5, 4.5),
                color,
                spin: gen_range(0.0, std::f32::consts::TAU),
            });
        }
    }

    /// One ember rising from a flame at `pos`.
    pub fn ember(&mut self, pos: Vec2, color: Color) {
        let max_life = gen_range(0.9, 1.6);
        self.list.push(Particle {
            kind: Kind::Ember,
            pos: pos + vec2(gen_range(-4.0, 4.0), 0.0),
            vel: vec2(gen_range(-8.0, 8.0), gen_range(-48.0, -28.0)),
            life: max_life,
            max_life,
            size: gen_range(1.2, 2.2),
            color,
            spin: gen_range(0.0, std::f32::consts::TAU),
        });
    }

    pub fn update(&mut self, dt: f32) {
        for p in &mut self.list {
            match p.kind {
                Kind::Spark => {
                    p.vel.y += 520.0 * dt;
                    p.vel *= 1.0 - (dt * 1.8).min(1.0);
                }
                Kind::Dust => p.vel *= 1.0 - (dt * 4.0).min(1.0),
                Kind::Ember => {
                    // Sway as it rises (spin holds the phase).
                    let age = p.max_life - p.life;
                    p.vel.x += (age * 5.0 + p.spin).sin() * 40.0 * dt;
                }
            }
            p.pos += p.vel * dt;
            p.life -= dt;
        }
        self.list.retain(|p| p.life > 0.0);
    }

    /// Draw screen-space particles.
    pub fn draw(&self) {
        self.draw_at(Vec2::ZERO);
    }

    /// Draw world-space particles, shifted by the camera offset `off`.
    pub fn draw_at(&self, off: Vec2) {
        for p in &self.list {
            let t = (p.life / p.max_life).clamp(0.0, 1.0);
            let pos = p.pos + off;
            match p.kind {
                Kind::Spark => {
                    let rot = (p.max_life - p.life) * p.spin;
                    draw_poly(
                        pos.x,
                        pos.y,
                        4,
                        p.size * (0.5 + 0.5 * t),
                        rot.to_degrees(),
                        with_alpha(p.color, t),
                    );
                }
                Kind::Dust => {
                    let r = p.size * (1.0 + 1.2 * (1.0 - t));
                    draw_circle(pos.x, pos.y, r, with_alpha(p.color, 0.32 * t));
                }
                Kind::Ember => {
                    // Flicker, then fade; a soft halo behind a bright core.
                    let a = t * (0.75 + 0.25 * (p.life * 30.0 + p.spin).sin());
                    draw_circle(pos.x, pos.y, p.size * 2.6, with_alpha(p.color, 0.18 * a));
                    draw_circle(pos.x, pos.y, p.size, with_alpha(p.color, a));
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}
