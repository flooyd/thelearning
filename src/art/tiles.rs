//! Dungeon tiles and props, drawn procedurally. `seed` values come from the
//! tile's grid position so the dungeon looks varied but never flickers.

use super::palette::*;
use macroquad::prelude::*;

/// Cheap deterministic hash → 0..1. Use for per-tile variation.
pub fn hash01(x: i32, y: i32, salt: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E37_79B1)
        ^ (y as u32).wrapping_mul(0x85EB_CA77)
        ^ salt.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    (h & 0xFFFF) as f32 / 65535.0
}

/// How a floor of the dungeon looks: stone colours, light colour and the
/// style of its details. One per floor (`theme`).
pub struct Theme {
    pub floor_a: Color,
    pub floor_b: Color,
    pub grout: Color,
    pub wall_top: Color,
    pub wall_face: Color,
    pub wall_shadow: Color,
    /// Stains on floors and walls.
    pub stain: Color,
    /// Wall lights (torches, lanterns).
    pub light: Color,
    pub style: Style,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    /// Floor 1: rough cell stone, cracks, rust, torches.
    Cell,
    /// Floor 2: dressed vault stone, brass inlays and coins, lanterns.
    Vault,
    /// Floor 3: soot-black plate, rivets, glowing ember seams, forge fire.
    Forge,
}

pub const CELL: Theme = Theme {
    floor_a: FLOOR_A,
    floor_b: FLOOR_B,
    grout: FLOOR_GROUT,
    wall_top: WALL_TOP,
    wall_face: WALL_FACE,
    wall_shadow: WALL_SHADOW,
    stain: RUST_STAIN,
    light: TORCH,
    style: Style::Cell,
};

pub const VAULT: Theme = Theme {
    floor_a: VAULT_FLOOR_A,
    floor_b: VAULT_FLOOR_B,
    grout: VAULT_GROUT,
    wall_top: VAULT_WALL_TOP,
    wall_face: VAULT_WALL_FACE,
    wall_shadow: VAULT_WALL_SHADOW,
    stain: VERDIGRIS,
    light: LANTERN,
    style: Style::Vault,
};

pub const FORGE: Theme = Theme {
    floor_a: FORGE_FLOOR_A,
    floor_b: FORGE_FLOOR_B,
    grout: FORGE_GROUT,
    wall_top: FORGE_WALL_TOP,
    wall_face: FORGE_WALL_FACE,
    wall_shadow: FORGE_WALL_SHADOW,
    stain: SOOT,
    light: FORGE_EMBER,
    style: Style::Forge,
};

/// The look of dungeon floor `floor` (1-based).
pub fn theme(floor: u32) -> &'static Theme {
    match floor {
        2 => &VAULT,
        3 => &FORGE,
        _ => &CELL,
    }
}

pub fn draw_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let base = if (gx + gy) % 2 == 0 {
        th.floor_a
    } else {
        th.floor_b
    };
    draw_rectangle(x, y, size, size, th.grout);
    let g = (size * 0.04).max(1.0);
    draw_rectangle(x + g, y + g, size - 2.0 * g, size - 2.0 * g, base);
    if th.style == Style::Vault {
        draw_vault_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Forge {
        draw_forge_floor(x, y, size, gx, gy, th);
        return;
    }
    // Occasional cracks and rust stains.
    let r = hash01(gx, gy, 1);
    if r > 0.82 {
        let a = hash01(gx, gy, 2) * size;
        draw_line(
            x + a * 0.3,
            y + size * 0.2,
            x + a * 0.7,
            y + size * 0.6,
            g,
            th.grout,
        );
        draw_line(
            x + a * 0.7,
            y + size * 0.6,
            x + a * 0.5,
            y + size * 0.85,
            g,
            th.grout,
        );
    } else if r < 0.07 {
        let cx = x + size * (0.3 + 0.4 * hash01(gx, gy, 3));
        let cy = y + size * (0.3 + 0.4 * hash01(gx, gy, 4));
        draw_ellipse(
            cx,
            cy,
            size * 0.16,
            size * 0.12,
            0.0,
            with_alpha(th.stain, 0.18),
        );
    }
}

/// Forge floor: riveted iron plates, soot, and now and then a seam of
/// ember glowing through a crack.
fn draw_forge_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    // A faint top-left bevel so each plate reads as raised metal.
    draw_rectangle(
        x + g,
        y + g,
        size - 2.0 * g,
        g,
        with_alpha(th.wall_top, 0.35),
    );
    draw_rectangle(
        x + g,
        y + g,
        g,
        size - 2.0 * g,
        with_alpha(th.wall_top, 0.2),
    );
    for (cx, cy) in [(0.18, 0.18), (0.82, 0.18), (0.18, 0.82), (0.82, 0.82)] {
        draw_circle(x + size * cx, y + size * cy, size * 0.035, FORGE_IRON);
    }
    let r = hash01(gx, gy, 1);
    if r > 0.94 {
        // An ember seam: a dark crack with molten light inside.
        let a = vec2(x + size * (0.2 + 0.2 * hash01(gx, gy, 2)), y + size * 0.3);
        let b = vec2(x + size * 0.55, y + size * (0.45 + 0.2 * hash01(gx, gy, 3)));
        let c = vec2(x + size * (0.7 + 0.15 * hash01(gx, gy, 4)), y + size * 0.75);
        draw_glow((a + b + c) / 3.0, size * 0.5, FORGE_EMBER, 0.1);
        for (p, q) in [(a, b), (b, c)] {
            draw_line(p.x, p.y, q.x, q.y, g * 2.2, th.grout);
            draw_line(p.x, p.y, q.x, q.y, g * 0.8, with_alpha(FORGE_EMBER, 0.65));
        }
    } else if r < 0.12 {
        let cx = x + size * (0.3 + 0.4 * hash01(gx, gy, 5));
        let cy = y + size * (0.3 + 0.4 * hash01(gx, gy, 6));
        draw_ellipse(
            cx,
            cy,
            size * 0.22,
            size * 0.15,
            0.0,
            with_alpha(th.stain, 0.35),
        );
    }
}

/// Vault floor: a polished sheen, brass diamonds where four slabs meet,
/// the odd dropped coin and verdigris.
fn draw_vault_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    draw_triangle(
        vec2(x + size * 0.08, y + size * 0.08),
        vec2(x + size * 0.55, y + size * 0.08),
        vec2(x + size * 0.08, y + size * 0.55),
        with_alpha(th.wall_top, 0.18),
    );
    if gx % 2 == 0 && gy % 2 == 0 {
        let c = vec2(x, y);
        let r = size * 0.09;
        draw_triangle(
            c + vec2(0.0, -r),
            c + vec2(r, 0.0),
            c + vec2(0.0, r),
            VAULT_BRASS_DARK,
        );
        draw_triangle(
            c + vec2(0.0, -r),
            c + vec2(-r, 0.0),
            c + vec2(0.0, r),
            VAULT_BRASS_DARK,
        );
    }
    let h = hash01(gx, gy, 1);
    if h > 0.88 {
        let cx = x + size * (0.25 + 0.5 * hash01(gx, gy, 3));
        let cy = y + size * (0.3 + 0.4 * hash01(gx, gy, 4));
        draw_circle(cx, cy, size * 0.075, VAULT_BRASS_DARK);
        draw_circle(
            cx - size * 0.01,
            cy - size * 0.01,
            size * 0.055,
            VAULT_BRASS,
        );
    } else if h < 0.06 {
        let cx = x + size * (0.3 + 0.4 * hash01(gx, gy, 5));
        let cy = y + size * (0.3 + 0.4 * hash01(gx, gy, 6));
        draw_ellipse(
            cx,
            cy,
            size * 0.2,
            size * 0.13,
            0.0,
            with_alpha(th.stain, 0.16),
        );
    }
}

/// A wall tile. `open_below` = the tile beneath is walkable, so we show the
/// wall's front face (gives the top-down room a sense of height).
pub fn draw_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    if th.style == Style::Vault {
        draw_vault_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    draw_rectangle(x, y, size, size, th.wall_top);
    // Brick seams on top.
    let g = (size * 0.05).max(1.0);
    let off = if gy % 2 == 0 { 0.0 } else { size * 0.5 };
    draw_line(x, y + size * 0.5, x + size, y + size * 0.5, g, th.wall_face);
    draw_line(x + off, y, x + off, y + size * 0.5, g, th.wall_face);
    draw_line(
        x + (off + size * 0.5) % size,
        y + size * 0.5,
        x + (off + size * 0.5) % size,
        y + size,
        g,
        th.wall_face,
    );
    if hash01(gx, gy, 7) > 0.85 {
        draw_circle(
            x + size * 0.7,
            y + size * 0.3,
            size * 0.08,
            with_alpha(th.stain, 0.6),
        );
    }
    if open_below {
        let face_h = size * 0.45;
        draw_rectangle(x, y + size - face_h, size, face_h, th.wall_face);
        draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
    }
}

/// Vault wall: big dressed blocks, a brass band along the face, and now
/// and then a round vault door set into it.
fn draw_vault_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.04).max(1.0);
    let off = if gy % 2 == 0 { 0.0 } else { size * 0.5 };
    draw_line(x, y + g / 2.0, x + size, y + g / 2.0, g, th.wall_face);
    draw_line(x + off, y, x + off, y + size, g, th.wall_face);
    draw_rectangle(
        x + g,
        y + g,
        size - 2.0 * g,
        size * 0.12,
        with_alpha(BONE, 0.04),
    );
    if !open_below {
        return;
    }
    let face_h = size * 0.5;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    draw_rectangle(x, fy + face_h * 0.22, size, size * 0.05, VAULT_BRASS_DARK);
    draw_rectangle(x, fy + face_h * 0.22, size, size * 0.02, VAULT_BRASS);
    if hash01(gx, gy, 9) > 0.72 {
        let c = vec2(x + size * 0.5, fy + face_h * 0.58);
        let r = size * 0.17;
        draw_circle(c.x, c.y, r + size * 0.03, VAULT_BRASS_DARK);
        draw_circle(c.x, c.y, r, th.wall_top);
        draw_circle_lines(c.x, c.y, r * 0.62, size * 0.02, VAULT_BRASS);
        for k in 0..6 {
            let d = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 6.0) * r * 0.62;
            draw_line(c.x, c.y, c.x + d.x, c.y + d.y, size * 0.02, VAULT_BRASS);
        }
        draw_circle(c.x, c.y, size * 0.035, VAULT_BRASS);
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// A rune terminal: where puzzles live. Its glow is `draw_terminal_glow`.
pub fn draw_terminal(x: f32, y: f32, size: f32, time: f32, solved: bool) {
    let glow = if solved { RUNE_SOLVED } else { RUNE_GLOW };
    // Stone plinth.
    draw_rectangle(
        x + size * 0.18,
        y + size * 0.15,
        size * 0.64,
        size * 0.72,
        WALL_FACE,
    );
    draw_rectangle(
        x + size * 0.18,
        y + size * 0.15,
        size * 0.64,
        size * 0.1,
        WALL_TOP,
    );
    // Glowing rune screen with a little `>_` prompt.
    let sx = x + size * 0.27;
    let sy = y + size * 0.3;
    let (sw, sh) = (size * 0.46, size * 0.34);
    draw_rectangle(sx, sy, sw, sh, UI_BG);
    draw_rectangle_lines(sx, sy, sw, sh, (size * 0.03).max(1.0), glow);
    let t = (size * 0.04).max(1.0);
    draw_line(
        sx + sw * 0.15,
        sy + sh * 0.3,
        sx + sw * 0.35,
        sy + sh * 0.5,
        t,
        glow,
    );
    draw_line(
        sx + sw * 0.35,
        sy + sh * 0.5,
        sx + sw * 0.15,
        sy + sh * 0.7,
        t,
        glow,
    );
    if solved || (time * 2.0).fract() < 0.5 {
        draw_line(
            sx + sw * 0.45,
            sy + sh * 0.72,
            sx + sw * 0.75,
            sy + sh * 0.72,
            t,
            glow,
        );
    }
}

/// A wall torch with a flickering flame. Its light is `draw_torch_light`.
pub fn draw_torch(x: f32, y: f32, size: f32, time: f32, gx: i32, th: &Theme) {
    if th.style == Style::Vault {
        draw_lantern(x, y, size, time, gx, th);
        return;
    }
    let c = vec2(x + size * 0.5, y + size * 0.55);
    let flick = (time * 13.0 + gx as f32).sin() * 0.5 + (time * 7.3).sin() * 0.5;
    draw_rectangle(c.x - size * 0.05, c.y, size * 0.1, size * 0.3, WALL_SHADOW);
    draw_ellipse(
        c.x,
        c.y - size * 0.05,
        size * (0.12 + 0.02 * flick),
        size * 0.2,
        0.0,
        TORCH,
    );
    draw_ellipse(
        c.x,
        c.y - size * 0.02,
        size * 0.06,
        size * 0.1,
        0.0,
        WARN_GOLD,
    );
}

/// Soft radial light: stacked circles with falling alpha. Draw in the lights
/// pass (after all tiles) or neighbouring tiles will cut it off.
pub fn draw_glow(c: Vec2, radius: f32, color: Color, intensity: f32) {
    // A vertex-coloured disc: one draw, smooth falloff, no ring banding (and
    // no per-ring alpha so small it rounds away in an 8-bit framebuffer).
    // Rings of (radius fraction, alpha fraction), roughly (1 - r)^2.
    const RINGS: [(f32, f32); 4] = [(0.25, 0.62), (0.5, 0.3), (0.75, 0.09), (1.0, 0.0)];
    const SIDES: usize = 48;
    let col = |a: f32| with_alpha(color, intensity * a);
    let mut vertices = Vec::with_capacity(1 + RINGS.len() * SIDES);
    vertices.push(Vertex::new(c.x, c.y, 0.0, 0.0, 0.0, col(1.0)));
    for (rf, af) in RINGS {
        for i in 0..SIDES {
            let p =
                c + Vec2::from_angle(i as f32 / SIDES as f32 * std::f32::consts::TAU) * radius * rf;
            vertices.push(Vertex::new(p.x, p.y, 0.0, 0.0, 0.0, col(af)));
        }
    }
    let mut indices: Vec<u16> = Vec::with_capacity(SIDES * 3 * (1 + 2 * (RINGS.len() - 1)));
    let ring = |r: usize, i: usize| (1 + r * SIDES + i % SIDES) as u16;
    for i in 0..SIDES {
        indices.extend([0, ring(0, i), ring(0, i + 1)]);
        for r in 0..RINGS.len() - 1 {
            let (a, b, c2, d) = (
                ring(r, i),
                ring(r, i + 1),
                ring(r + 1, i),
                ring(r + 1, i + 1),
            );
            indices.extend([a, c2, b, b, c2, d]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

/// Pulsing glow around a terminal (brighter when Ferris is close).
pub fn draw_terminal_glow(x: f32, y: f32, size: f32, time: f32, solved: bool, highlighted: bool) {
    let c = vec2(x + size * 0.5, y + size * 0.5);
    let glow = if solved { RUNE_SOLVED } else { RUNE_GLOW };
    let pulse = 0.5 + 0.5 * (time * 2.5).sin();
    let k = if highlighted { 0.75 } else { 0.3 + 0.2 * pulse };
    draw_glow(c, size * 1.1, glow, k);
}

/// Warm flickering light pool below a wall torch.
pub fn draw_torch_light(x: f32, y: f32, size: f32, time: f32, gx: i32, th: &Theme) {
    let flick = (time * 13.0 + gx as f32).sin() * 0.5 + (time * 7.3).sin() * 0.5;
    let c = vec2(x + size * 0.5, y + size * 0.9);
    let (flick, power) = match th.style {
        Style::Cell => (flick, 0.35),
        // Lanterns burn steady.
        Style::Vault => (flick * 0.25, 0.3),
        // Forge fire: hotter, and it roars.
        Style::Forge => (flick * 1.3, 0.4),
    };
    draw_glow(c, size * (2.2 + 0.08 * flick), th.light, power);
}

/// A brass lantern on a bracket (vault floors' torch).
fn draw_lantern(x: f32, y: f32, size: f32, time: f32, gx: i32, th: &Theme) {
    let c = vec2(x + size * 0.5, y + size * 0.6);
    let flick = 0.9 + 0.1 * (time * 5.0 + gx as f32).sin();
    draw_line(
        c.x,
        c.y - size * 0.28,
        c.x,
        c.y - size * 0.14,
        size * 0.04,
        VAULT_BRASS_DARK,
    );
    let (w, h) = (size * 0.22, size * 0.28);
    draw_rectangle(
        c.x - w / 2.0 - 2.0,
        c.y - h / 2.0 - 2.0,
        w + 4.0,
        h + 4.0,
        th.wall_shadow,
    );
    draw_rectangle(c.x - w / 2.0, c.y - h / 2.0, w, h, VAULT_BRASS_DARK);
    draw_rectangle(
        c.x - w / 2.0 + size * 0.03,
        c.y - h / 2.0 + size * 0.03,
        w - size * 0.06,
        h - size * 0.06,
        with_alpha(th.light, flick),
    );
    draw_line(
        c.x,
        c.y - h / 2.0,
        c.x,
        c.y + h / 2.0,
        size * 0.02,
        VAULT_BRASS_DARK,
    );
    draw_rectangle(
        c.x - w / 2.0 - size * 0.02,
        c.y - h / 2.0 - size * 0.04,
        w + size * 0.04,
        size * 0.05,
        VAULT_BRASS,
    );
}

// --- Ability mechanisms ----------------------------------------------------

/// A pressure plate. `down` 0..1 = how pressed (eased).
pub fn draw_plate(x: f32, y: f32, size: f32, down: f32, th: &Theme) {
    let i = size * 0.16;
    let (px, py, w) = (x + i, y + i, size - 2.0 * i);
    draw_rectangle(px - 2.0, py - 2.0, w + 4.0, w + 4.0, th.wall_shadow);
    let lift = (1.0 - down) * size * 0.05;
    draw_rectangle(px, py - lift, w, w, th.wall_face);
    draw_rectangle(px, py - lift, w, size * 0.04, with_alpha(th.wall_top, 0.8));
    let c = vec2(x + size / 2.0, y + size / 2.0 - lift);
    let rune = with_alpha(RUNE_GLOW, 0.3 + 0.7 * down);
    draw_circle_lines(c.x, c.y, w * 0.28, size * 0.025, rune);
    draw_line(c.x - w * 0.2, c.y, c.x + w * 0.2, c.y, size * 0.025, rune);
    if down > 0.05 {
        draw_glow(c, size * 0.6, RUNE_GLOW, 0.25 * down);
    }
}

/// Iron bars that drop when a plate is held. `open` 0..1 (eased): the bars
/// sink into the floor.
pub fn draw_bars(x: f32, y: f32, size: f32, open: f32, th: &Theme) {
    draw_rectangle(x, y + size * 0.42, size, size * 0.16, th.wall_shadow);
    for k in 0..5 {
        let bx = x + size * (0.14 + k as f32 * 0.18);
        draw_circle(bx, y + size * 0.5, size * 0.035, th.grout);
    }
    let h = size * (1.0 - open);
    if h < 1.0 {
        return;
    }
    let top = y + size - h - size * 0.0;
    for k in 0..5 {
        let bx = x + size * (0.14 + k as f32 * 0.18);
        draw_line(bx, top, bx, top + h, size * 0.07, JAILER_IRON_DARK);
        draw_line(
            bx - size * 0.01,
            top,
            bx - size * 0.01,
            top + h,
            size * 0.025,
            JAILER_IRON_LIGHT,
        );
    }
    draw_rectangle(x, top, size, size * 0.08, JAILER_IRON);
    draw_rectangle(x, top + h * 0.55, size, size * 0.06, JAILER_IRON);
}

/// The relic's pedestal; `relic` = the relic is on it (not borrowed).
pub fn draw_pedestal(x: f32, y: f32, size: f32, time: f32, relic: bool, th: &Theme) {
    let c = x + size / 2.0;
    draw_ellipse(c, y + size * 0.86, size * 0.3, size * 0.08, 0.0, SHADOW);
    draw_rectangle(
        c - size * 0.24,
        y + size * 0.7,
        size * 0.48,
        size * 0.16,
        th.wall_face,
    );
    draw_rectangle(
        c - size * 0.16,
        y + size * 0.38,
        size * 0.32,
        size * 0.34,
        th.wall_top,
    );
    draw_rectangle(
        c - size * 0.16,
        y + size * 0.38,
        size * 0.06,
        size * 0.34,
        with_alpha(BONE, 0.08),
    );
    draw_rectangle(
        c - size * 0.26,
        y + size * 0.3,
        size * 0.52,
        size * 0.1,
        VAULT_BRASS_DARK,
    );
    draw_rectangle(
        c - size * 0.26,
        y + size * 0.3,
        size * 0.52,
        size * 0.03,
        VAULT_BRASS,
    );
    if relic {
        let bob = (time * 2.0).sin() * size * 0.03;
        draw_relic(vec2(c, y + size * 0.12 + bob), size * 0.16);
    }
}

/// The borrowable relic: a gold crystal with an `&`-like twist of light.
pub fn draw_relic(c: Vec2, r: f32) {
    draw_triangle(
        c + vec2(0.0, -r * 1.3),
        c + vec2(r, 0.0),
        c + vec2(-r, 0.0),
        BC_GOLD,
    );
    draw_triangle(
        c + vec2(0.0, r * 1.3),
        c + vec2(r, 0.0),
        c + vec2(-r, 0.0),
        VAULT_BRASS,
    );
    draw_triangle(
        c + vec2(0.0, -r * 1.1),
        c + vec2(r * 0.35, -r * 0.1),
        c + vec2(-r * 0.2, -r * 0.1),
        with_alpha(BONE, 0.7),
    );
}

/// Light around a relic (lights pass).
pub fn draw_relic_light(c: Vec2, size: f32, time: f32) {
    draw_glow(c, size * (0.9 + 0.05 * (time * 3.0).sin()), BC_GOLD, 0.35);
}

/// A golden seal across a doorway: passable while Ferris borrows the relic.
/// `open` 0..1 (eased) fades it to a faint frame.
pub fn draw_seal(x: f32, y: f32, size: f32, time: f32, open: f32) {
    let a = 1.0 - open;
    draw_rectangle(x, y + size * 0.1, size * 0.08, size * 0.8, VAULT_BRASS_DARK);
    draw_rectangle(
        x + size * 0.92,
        y + size * 0.1,
        size * 0.08,
        size * 0.8,
        VAULT_BRASS_DARK,
    );
    if a < 0.02 {
        return;
    }
    let shimmer = 0.75 + 0.25 * (time * 3.0 + y * 0.1).sin();
    draw_rectangle(
        x + size * 0.08,
        y + size * 0.1,
        size * 0.84,
        size * 0.8,
        with_alpha(BC_GOLD, 0.22 * a * shimmer),
    );
    for k in 0..3 {
        let ly =
            y + size * (0.25 + k as f32 * 0.25) + (time * 20.0 + k as f32 * 7.0) % (size * 0.1);
        draw_line(
            x + size * 0.1,
            ly,
            x + size * 0.9,
            ly,
            size * 0.02,
            with_alpha(BC_GOLD, 0.5 * a),
        );
    }
    // The seal's emblem: a gold diamond with the relic's mark.
    let c = vec2(x + size / 2.0, y + size / 2.0);
    let r = size * 0.16;
    draw_triangle(
        c + vec2(0.0, -r),
        c + vec2(r, 0.0),
        c + vec2(0.0, r),
        with_alpha(BC_GOLD, a),
    );
    draw_triangle(
        c + vec2(0.0, -r),
        c + vec2(-r, 0.0),
        c + vec2(0.0, r),
        with_alpha(BC_GOLD, a),
    );
    draw_circle(c.x, c.y, r * 0.35, with_alpha(VAULT_BRASS_DARK, a));
}

/// A treasure chest; `opened` shows it empty with the lid up.
pub fn draw_chest(x: f32, y: f32, size: f32, time: f32, opened: bool) {
    let (cx, base) = (x + size / 2.0, y + size * 0.82);
    let w = size * 0.62;
    draw_ellipse(cx, base + size * 0.04, w * 0.55, size * 0.07, 0.0, SHADOW);
    let body_h = size * 0.3;
    let bx = cx - w / 2.0;
    let by = base - body_h;
    draw_rectangle(bx - 2.0, by - 2.0, w + 4.0, body_h + 4.0, BC_DEEP);
    draw_rectangle(bx, by, w, body_h, BC_WOOD);
    if opened {
        draw_rectangle(bx - 2.0, by - size * 0.26, w + 4.0, size * 0.2, BC_DEEP);
        draw_rectangle(bx, by - size * 0.24, w, size * 0.16, BC_WOOD);
        draw_rectangle(
            bx + size * 0.04,
            by - size * 0.04,
            w - size * 0.08,
            size * 0.06,
            VOID,
        );
    } else {
        let lid = size * 0.16;
        draw_rectangle(bx - 2.0, by - lid - 2.0, w + 4.0, lid + 2.0, BC_DEEP);
        draw_rectangle(bx, by - lid, w, lid, BC_WOOD);
        draw_rectangle(bx, by - lid, w, size * 0.03, with_alpha(BONE, 0.15));
        let tw = 0.5 + 0.5 * (time * 2.5).sin();
        draw_glow(vec2(cx, by), size * 0.5, WARN_GOLD, 0.12 + 0.08 * tw);
    }
    for f in [0.2, 0.8] {
        let sx = bx + w * f - size * 0.03;
        draw_rectangle(
            sx,
            by - if opened { 0.0 } else { size * 0.16 },
            size * 0.06,
            body_h + if opened { 0.0 } else { size * 0.16 },
            VAULT_BRASS,
        );
    }
    if !opened {
        draw_rectangle(
            cx - size * 0.05,
            by - size * 0.05,
            size * 0.1,
            size * 0.1,
            VAULT_BRASS,
        );
        draw_circle(cx, by, size * 0.02, BC_DEEP);
    }
}
