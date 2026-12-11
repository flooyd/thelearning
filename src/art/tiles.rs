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
    /// Floor 4: walnut floorboards, walls of bookshelves, candles.
    Archive,
    /// Spanish floor 3, la cocina: a checkered tile floor, whitewash walls
    /// with a talavera backsplash, copper pots and chile strings.
    Cocina,
    /// Floor 5: slate flagstones with glowing crystal veins, walls of rock
    /// strata, crystal lamps.
    Fault,
    /// Floor 6: violet marble with pale veins, fluted columns and niches
    /// holding the pure forms, spectral braziers.
    Forms,
    /// Spanish floor 1: terracotta tiles, adobe walls with a talavera band
    /// and papel picado, tin lanterns.
    Hacienda,
    /// Spanish floor 2, el mercado: cobbles, teal plaster walls under
    /// striped awnings with crates of fruit, tin lanterns.
    Mercado,
    /// Spanish floor 4, el pueblo: pink cantera flagstones, houses painted
    /// rosa, ochre and teal with iron window grilles and geraniums, papel
    /// picado strung across.
    Pueblo,
    /// Spanish floor 5, la posada: a woven petate floor, añil walls under
    /// dark wooden vigas, numbered room doors and sarapes.
    Posada,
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

pub const ARCHIVE: Theme = Theme {
    floor_a: ARCHIVE_FLOOR_A,
    floor_b: ARCHIVE_FLOOR_B,
    grout: ARCHIVE_GROUT,
    wall_top: ARCHIVE_WALL_TOP,
    wall_face: ARCHIVE_WALL_FACE,
    wall_shadow: ARCHIVE_WALL_SHADOW,
    stain: INK_STAIN,
    light: CANDLE,
    style: Style::Archive,
};

pub const FAULT: Theme = Theme {
    floor_a: FAULT_FLOOR_A,
    floor_b: FAULT_FLOOR_B,
    grout: FAULT_GROUT,
    wall_top: FAULT_WALL_TOP,
    wall_face: FAULT_WALL_FACE,
    wall_shadow: FAULT_WALL_SHADOW,
    stain: FAULT_DUST,
    light: FAULT_CRYSTAL,
    style: Style::Fault,
};

pub const COCINA: Theme = Theme {
    floor_a: COCINA_FLOOR_A,
    floor_b: COCINA_FLOOR_B,
    grout: COCINA_GROUT,
    wall_top: COCINA_WALL_TOP,
    wall_face: COCINA_WALL_FACE,
    wall_shadow: COCINA_WALL_SHADOW,
    stain: CHILE_RED,
    light: CANDLE,
    style: Style::Cocina,
};

pub const FORMS: Theme = Theme {
    floor_a: FORMS_FLOOR_A,
    floor_b: FORMS_FLOOR_B,
    grout: FORMS_GROUT,
    wall_top: FORMS_WALL_TOP,
    wall_face: FORMS_WALL_FACE,
    wall_shadow: FORMS_WALL_SHADOW,
    stain: FORMS_VEIN,
    light: SPECTRAL,
    style: Style::Forms,
};

pub const HACIENDA: Theme = Theme {
    floor_a: HACIENDA_FLOOR_A,
    floor_b: HACIENDA_FLOOR_B,
    grout: HACIENDA_GROUT,
    wall_top: HACIENDA_WALL_TOP,
    wall_face: HACIENDA_WALL_FACE,
    wall_shadow: HACIENDA_WALL_SHADOW,
    stain: TALAVERA_BLUE,
    light: CANDLE,
    style: Style::Hacienda,
};

pub const PUEBLO: Theme = Theme {
    floor_a: PUEBLO_FLOOR_A,
    floor_b: PUEBLO_FLOOR_B,
    grout: PUEBLO_GROUT,
    wall_top: PUEBLO_WALL_TOP,
    wall_face: PUEBLO_OCRE,
    wall_shadow: PUEBLO_WALL_SHADOW,
    stain: PUEBLO_ROSA,
    light: CANDLE,
    style: Style::Pueblo,
};

pub const POSADA: Theme = Theme {
    floor_a: POSADA_FLOOR_A,
    floor_b: POSADA_FLOOR_B,
    grout: POSADA_GROUT,
    wall_top: POSADA_WALL_TOP,
    wall_face: POSADA_WALL_FACE,
    wall_shadow: POSADA_WALL_SHADOW,
    stain: THREAD_ORANGE,
    light: CANDLE,
    style: Style::Posada,
};

pub const MERCADO: Theme = Theme {
    floor_a: MERCADO_FLOOR_A,
    floor_b: MERCADO_FLOOR_B,
    grout: MERCADO_GROUT,
    wall_top: MERCADO_WALL_TOP,
    wall_face: MERCADO_WALL_FACE,
    wall_shadow: MERCADO_WALL_SHADOW,
    stain: THREAD_ORANGE,
    light: CANDLE,
    style: Style::Mercado,
};

/// The look of a floor on a track.
pub fn theme_for(spanish: bool, floor: u32) -> &'static Theme {
    match (spanish, floor) {
        (true, 2) => &MERCADO,
        (true, 3) => &COCINA,
        (true, 4) => &PUEBLO,
        (true, 5) => &POSADA,
        (true, _) => &HACIENDA,
        _ => theme(floor),
    }
}

/// The look of dungeon floor `floor` (1-based).
pub fn theme(floor: u32) -> &'static Theme {
    match floor {
        2 => &VAULT,
        3 => &FORGE,
        4 => &ARCHIVE,
        5 => &FAULT,
        6 => &FORMS,
        _ => &CELL,
    }
}

pub fn draw_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let base = if (gx + gy) % 2 == 0 || th.style == Style::Archive {
        th.floor_a
    } else {
        th.floor_b
    };
    if th.style == Style::Archive {
        // Boards run on across tiles: no grout frame.
        draw_rectangle(x, y, size, size, base);
        draw_archive_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Mercado {
        draw_mercado_floor(x, y, size, gx, gy, th);
        return;
    }
    draw_rectangle(x, y, size, size, th.grout);
    let g = (size * 0.04).max(1.0);
    draw_rectangle(x + g, y + g, size - 2.0 * g, size - 2.0 * g, base);
    if th.style == Style::Vault {
        draw_vault_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Hacienda {
        draw_hacienda_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Forge {
        draw_forge_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Fault {
        draw_fault_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Forms {
        draw_forms_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Cocina {
        draw_cocina_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Pueblo {
        draw_pueblo_floor(x, y, size, gx, gy, th);
        return;
    }
    if th.style == Style::Posada {
        draw_posada_floor(x, y, size, gx, gy, th);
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

/// Archive floor: three walnut boards per tile (their joints staggered
/// row by row), the odd dropped page and blot of ink.
fn draw_archive_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    let bh = size / 3.0;
    for k in 0..3 {
        let by = y + k as f32 * bh;
        draw_line(x, by, x + size, by, g * 0.8, with_alpha(th.grout, 0.7));
        // Long boards: an end joint only now and then.
        if hash01(gx, gy * 3 + k, 11) > 0.82 {
            let jx = x + size * (0.15 + 0.7 * hash01(gx, gy * 3 + k, 12));
            draw_line(jx, by, jx, by + bh, g * 0.8, with_alpha(th.grout, 0.7));
        }
        // Grain: a faint lighter streak along some boards.
        if hash01(gx, gy * 3 + k, 13) > 0.5 {
            draw_rectangle(
                x,
                by + bh * 0.45,
                size,
                g * 0.6,
                with_alpha(th.wall_top, 0.15),
            );
        }
    }
    let r = hash01(gx, gy, 1);
    if r > 0.965 {
        // A dropped page, slightly turned.
        let c = vec2(
            x + size * (0.3 + 0.4 * hash01(gx, gy, 2)),
            y + size * (0.3 + 0.4 * hash01(gx, gy, 3)),
        );
        let a = (hash01(gx, gy, 4) - 0.5) * 0.9;
        let (u, v) = (Vec2::from_angle(a), Vec2::from_angle(a).perp());
        let (w, h) = (size * 0.17, size * 0.22);
        let q = [
            c - u * w - v * h,
            c + u * w - v * h,
            c + u * w + v * h,
            c - u * w + v * h,
        ];
        let paper = with_alpha(PARCHMENT_SHADE, 0.55);
        draw_triangle(q[0], q[1], q[2], paper);
        draw_triangle(q[0], q[2], q[3], paper);
        for i in 0..3 {
            let t = -0.5 + i as f32 * 0.35;
            let p = c + v * h * t - u * w * 0.6;
            let e = p + u * w * (1.0 + 0.2 * (i % 2) as f32);
            draw_line(p.x, p.y, e.x, e.y, g * 0.7, with_alpha(INK, 0.35));
        }
    } else if r < 0.06 {
        let cx = x + size * (0.3 + 0.4 * hash01(gx, gy, 5));
        let cy = y + size * (0.3 + 0.4 * hash01(gx, gy, 6));
        draw_circle(cx, cy, size * 0.11, with_alpha(th.stain, 0.7));
        draw_circle(
            cx + size * 0.12,
            cy + size * 0.05,
            size * 0.035,
            with_alpha(th.stain, 0.7),
        );
    }
}

/// Hacienda floor: square terracotta tiles, a talavera inlay where four
/// meet now and then, and the odd fallen marigold petal.
fn draw_hacienda_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    // A warm sheen on the top-left of each tile.
    draw_triangle(
        vec2(x + size * 0.06, y + size * 0.06),
        vec2(x + size * 0.5, y + size * 0.06),
        vec2(x + size * 0.06, y + size * 0.5),
        with_alpha(th.wall_top, 0.12),
    );
    if (gx * 5 + gy * 3) % 11 == 0 {
        // A small blue-and-white talavera tile at the corner.
        let c = vec2(x, y);
        let r = size * 0.12;
        let q = [
            c + vec2(0.0, -r),
            c + vec2(r, 0.0),
            c + vec2(0.0, r),
            c + vec2(-r, 0.0),
        ];
        draw_triangle(q[0], q[1], q[2], BONE);
        draw_triangle(q[0], q[2], q[3], BONE);
        draw_circle(c.x, c.y, r * 0.45, TALAVERA_BLUE);
        for k in 0..4 {
            let d = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_2) * r * 0.75;
            draw_circle(c.x + d.x, c.y + d.y, r * 0.14, TALAVERA_BLUE);
        }
    }
    if hash01(gx, gy, 1) > 0.92 {
        let c = vec2(
            x + size * (0.3 + 0.4 * hash01(gx, gy, 2)),
            y + size * (0.3 + 0.4 * hash01(gx, gy, 3)),
        );
        for k in 0..3 {
            let d = Vec2::from_angle(hash01(gx, gy, 4) * 6.0 + k as f32 * 2.1) * size * 0.05;
            draw_circle(
                c.x + d.x,
                c.y + d.y,
                size * 0.035,
                with_alpha(THREAD_ORANGE, 0.7),
            );
        }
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
    if th.style == Style::Archive {
        draw_archive_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Hacienda {
        draw_hacienda_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Mercado {
        draw_mercado_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Fault {
        draw_fault_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Forms {
        draw_forms_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Cocina {
        draw_cocina_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Pueblo {
        draw_pueblo_wall(x, y, size, gx, gy, open_below, th);
        return;
    }
    if th.style == Style::Posada {
        draw_posada_wall(x, y, size, gx, gy, open_below, th);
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

/// Archive wall: dark wood on top; the face is a bookshelf, its books
/// different heights and colours, now and then one leaning over.
fn draw_archive_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.04).max(1.0);
    // The top is the shelf case's lid: planks running across.
    for k in 1..3 {
        let ly = y + size * k as f32 / 3.0;
        draw_line(x, ly, x + size, ly, g, th.wall_face);
    }
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    let spines = [SPINE_RED, SPINE_GREEN, SPINE_BLUE, SPINE_OCHRE];
    // One shelf of books standing on a board.
    let board = fy + face_h * 0.86;
    let mut bx = x + size * 0.04;
    let mut i = 0;
    while bx < x + size * 0.94 {
        let w = size * (0.07 + 0.06 * hash01(gx * 13 + i, gy, 21));
        let w = w.min(x + size * 0.96 - bx);
        let h = face_h * (0.55 + 0.25 * hash01(gx * 13 + i, gy, 22));
        let c = spines[(hash01(gx * 13 + i, gy, 23) * 4.0) as usize % 4];
        if hash01(gx * 13 + i, gy, 24) > 0.9 && w > size * 0.08 {
            // A gap, then a book leaning on its neighbour.
            let base = vec2(bx + w * 1.6, board);
            let top = base + vec2(-h * 0.45, -h * 0.88);
            draw_line(base.x, base.y, top.x, top.y, w, c);
            bx += w * 2.2;
        } else {
            draw_rectangle(bx, board - h, w, h, c);
            // A gilt band near the top of the spine, and a shadow seam.
            draw_rectangle(bx, board - h + h * 0.16, w, g * 0.8, with_alpha(GILT, 0.6));
            draw_rectangle(
                bx + w - g * 0.6,
                board - h,
                g * 0.6,
                h,
                with_alpha(th.wall_shadow, 0.5),
            );
            bx += w + g * 0.4;
        }
        i += 1;
    }
    draw_rectangle(x, board, size, size * 0.06, th.wall_top);
    // The case's uprights at the tile edges.
    draw_rectangle(x, fy, g * 1.2, face_h, th.wall_top);
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// Hacienda wall: rough adobe, a band of talavera tiles along the face,
/// and strings of papel picado (cut-paper flags) above it.
fn draw_hacienda_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.04).max(1.0);
    // Adobe texture: a few soft patches.
    for k in 0..2 {
        let h = hash01(gx, gy, 30 + k);
        draw_circle(
            x + size * (0.2 + 0.6 * h),
            y + size * (0.2 + 0.5 * hash01(gx, gy, 40 + k)),
            size * 0.12,
            with_alpha(th.wall_face, 0.25),
        );
    }
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    // Talavera band: alternating blue and white tiles.
    let band_y = fy + face_h * 0.55;
    let tw = size / 4.0;
    for k in 0..4 {
        let tx = x + k as f32 * tw;
        let blue = (gx * 4 + k) % 2 == 0;
        draw_rectangle(tx, band_y, tw, tw, if blue { TALAVERA_BLUE } else { BONE });
        let c = vec2(tx + tw / 2.0, band_y + tw / 2.0);
        draw_circle(c.x, c.y, tw * 0.22, if blue { BONE } else { TALAVERA_BLUE });
    }
    draw_rectangle(x, band_y - g, size, g, th.wall_shadow);
    // Papel picado: a string with little cut-paper flags.
    let colors = [
        THREAD_PINK,
        THREAD_ORANGE,
        ES_GREEN,
        THREAD_BLUE,
        THREAD_YELLOW,
    ];
    let sy = fy + face_h * 0.12;
    let sag = |t: f32| sy + (t * std::f32::consts::PI).sin() * size * 0.05;
    draw_line(x, sag(0.0), x + size, sag(1.0), g * 0.6, th.wall_shadow);
    for k in 0..3 {
        let t = (k as f32 + 0.5) / 3.0;
        let fx = x + size * t;
        let top = sag(t);
        let (w, h) = (size * 0.22, size * 0.2);
        let c = colors[((gx * 3 + k) as usize + gy as usize) % colors.len()];
        draw_rectangle(fx - w / 2.0, top, w, h, c);
        // Cut-outs and a zigzag bottom edge.
        draw_circle(fx, top + h * 0.45, w * 0.16, th.wall_face);
        for z in 0..3 {
            let zx = fx - w / 2.0 + w * (z as f32 + 0.5) / 3.0;
            draw_triangle(
                vec2(zx - w / 6.0, top + h),
                vec2(zx + w / 6.0, top + h),
                vec2(zx, top + h * 0.8),
                th.wall_face,
            );
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// Market cobbles: four rounded stones per tile on dark grout, each a
/// little different, with a highlight; the odd fallen marigold petal.
fn draw_mercado_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    draw_rectangle(x, y, size, size, th.grout);
    for k in 0..4 {
        let (i, j) = ((k % 2) as f32, (k / 2) as f32);
        let jx = hash01(gx * 2 + k % 2, gy * 2 + k / 2, 50) - 0.5;
        let jy = hash01(gx * 2 + k % 2, gy * 2 + k / 2, 51) - 0.5;
        let c = vec2(
            x + size * (0.25 + 0.5 * i + 0.06 * jx),
            y + size * (0.25 + 0.5 * j + 0.06 * jy),
        );
        let base = if hash01(gx, gy, 52 + k as u32) > 0.5 {
            th.floor_a
        } else {
            th.floor_b
        };
        let (rx, ry) = (size * (0.21 + 0.02 * jx), size * (0.19 + 0.02 * jy));
        draw_ellipse(c.x, c.y, rx, ry, 0.0, base);
        draw_ellipse(
            c.x - rx * 0.25,
            c.y - ry * 0.3,
            rx * 0.5,
            ry * 0.35,
            0.0,
            with_alpha(BONE, 0.035),
        );
    }
    if hash01(gx, gy, 60) > 0.93 {
        let c = vec2(
            x + size * (0.3 + 0.4 * hash01(gx, gy, 61)),
            y + size * (0.3 + 0.4 * hash01(gx, gy, 62)),
        );
        draw_circle(c.x, c.y, size * 0.04, with_alpha(th.stain, 0.8));
    }
}

/// Market wall: teal plaster on top; the face has a striped, scalloped
/// awning over crates of fruit.
fn draw_mercado_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    // Clay roof tiles: rows of overlapping scallops, offset every row.
    draw_rectangle(x, y, size, size, MERCADO_ROOF_DARK);
    let rows = 3;
    let rh = size / rows as f32;
    for r in 0..rows {
        let ry = y + r as f32 * rh;
        let off = if (gy * rows + r) % 2 == 0 {
            0.0
        } else {
            size / 8.0
        };
        draw_rectangle(x, ry, size, rh * 0.55, th.wall_top);
        for k in -1..4 {
            let cx = x + off + (k as f32 + 0.5) * size / 4.0;
            if cx < x - size / 8.0 || cx > x + size + size / 8.0 {
                continue;
            }
            let left = (cx - size / 8.0).max(x);
            let right = (cx + size / 8.0).min(x + size);
            // The rounded lip of each tile (clipped to this wall cell).
            draw_rectangle(left, ry + rh * 0.5, right - left, rh * 0.3, th.wall_top);
            draw_line(
                left,
                ry + rh * 0.12,
                right,
                ry + rh * 0.12,
                1.0,
                with_alpha(BONE, 0.12),
            );
        }
    }
    if !open_below {
        return;
    }
    let g = (size * 0.04).max(1.0);
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    // The awning: four stripes per tile, colours changing every 3 tiles.
    let stripe =
        [THREAD_PINK, ES_GREEN, THREAD_ORANGE, THREAD_BLUE][(gx / 3).rem_euclid(4) as usize];
    let aw_h = face_h * 0.4;
    let sw = size / 4.0;
    for k in 0..4 {
        let c = if k % 2 == 0 { stripe } else { BONE };
        draw_rectangle(x + k as f32 * sw, fy, sw, aw_h, c);
        // Scalloped edge.
        draw_circle(x + (k as f32 + 0.5) * sw, fy + aw_h, sw * 0.5, c);
    }
    draw_rectangle(x, fy, size, g, th.wall_shadow);
    // A crate below with fruit heaped on it.
    let crate_y = fy + face_h * 0.72;
    draw_rectangle(x + g, crate_y, size - 2.0 * g, face_h * 0.28, WOOD_DARK);
    draw_rectangle(x + g, crate_y, size - 2.0 * g, g, WOOD);
    let fruit = [THREAD_ORANGE, LIPS, ES_GREEN, THREAD_YELLOW];
    let f = fruit[(gx * 7 + gy).rem_euclid(4) as usize];
    for k in 0..4 {
        let fx = x + size * (0.17 + 0.22 * k as f32);
        let r = size * 0.075;
        draw_circle(fx, crate_y - r * 0.6, r, f);
        draw_circle(fx - r * 0.3, crate_y - r, r * 0.3, with_alpha(BONE, 0.35));
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// A Spanish lesson station: a chalkboard on a wooden easel, with a few
/// lines of chalk; a gold star once the lesson is done.
pub fn draw_chalkboard(x: f32, y: f32, size: f32, time: f32, solved: bool) {
    let c = vec2(x + size * 0.5, y + size * 0.5);
    // Easel legs.
    for (a, b) in [
        (vec2(-0.22, -0.1), vec2(-0.32, 0.48)),
        (vec2(0.22, -0.1), vec2(0.32, 0.48)),
        (vec2(0.0, -0.1), vec2(0.0, 0.45)),
    ] {
        let (a, b) = (c + a * size, c + b * size);
        draw_line(a.x, a.y, b.x, b.y, size * 0.06, WOOD_DARK);
    }
    draw_ellipse(
        c.x,
        c.y + size * 0.46,
        size * 0.36,
        size * 0.07,
        0.0,
        SHADOW,
    );
    let (w, h) = (size * 0.78, size * 0.52);
    let r = Rect::new(c.x - w / 2.0, c.y - h * 0.75, w, h);
    crate::ui::rrect(r.x - 3.0, r.y - 3.0, r.w + 6.0, r.h + 6.0, 4.0, WOOD);
    draw_rectangle(r.x, r.y, r.w, r.h, CHALKBOARD);
    // Chalk "writing": a title line and two shorter ones.
    let chalk = with_alpha(BONE, 0.75);
    draw_line(
        r.x + w * 0.12,
        r.y + h * 0.28,
        r.x + w * 0.7,
        r.y + h * 0.28,
        2.0,
        chalk,
    );
    draw_line(
        r.x + w * 0.12,
        r.y + h * 0.52,
        r.x + w * 0.55,
        r.y + h * 0.52,
        1.5,
        chalk,
    );
    draw_line(
        r.x + w * 0.12,
        r.y + h * 0.74,
        r.x + w * 0.42,
        r.y + h * 0.74,
        1.5,
        chalk,
    );
    // The tray with a stub of chalk.
    draw_rectangle(
        r.x - 2.0,
        r.y + r.h + 1.0,
        r.w + 4.0,
        size * 0.05,
        WOOD_DARK,
    );
    draw_rectangle(
        r.x + w * 0.65,
        r.y + r.h - 1.0,
        size * 0.1,
        size * 0.035,
        BONE,
    );
    if solved {
        let sc = vec2(r.x + r.w * 0.84, r.y + r.h * 0.4);
        let rr = size * (0.1 + 0.01 * (time * 3.0).sin());
        for k in 0..5 {
            let a0 = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::TAU / 5.0;
            let a1 = a0 + std::f32::consts::TAU / 10.0;
            let a2 = a0 - std::f32::consts::TAU / 10.0;
            draw_triangle(
                sc + Vec2::from_angle(a0) * rr,
                sc + Vec2::from_angle(a1) * rr * 0.45,
                sc + Vec2::from_angle(a2) * rr * 0.45,
                WARN_GOLD,
            );
        }
        draw_circle(sc.x, sc.y, rr * 0.45, WARN_GOLD);
    } else {
        // A blinking chalk question mark: there's a lesson here.
        if (time * 2.0).sin() > -0.3 {
            let qc = vec2(r.x + r.w * 0.84, r.y + r.h * 0.5);
            draw_circle_lines(qc.x, qc.y - 4.0, 4.0, 1.6, ES_GREEN_LIGHT);
            draw_line(qc.x, qc.y, qc.x, qc.y + 4.0, 1.6, ES_GREEN_LIGHT);
            draw_circle(qc.x, qc.y + 7.5, 1.2, ES_GREEN_LIGHT);
        }
    }
}

/// The chalkboard's light: green while there's a lesson to do, gold once
/// it's done.
pub fn draw_chalkboard_glow(x: f32, y: f32, size: f32, time: f32, solved: bool, highlighted: bool) {
    let c = vec2(x + size * 0.5, y + size * 0.45);
    let glow = if solved { WARN_GOLD } else { ES_GREEN };
    let pulse = 0.5 + 0.5 * (time * 2.5).sin();
    let k = if highlighted {
        0.6
    } else {
        0.18 + 0.12 * pulse
    };
    draw_glow(c, size * 1.1, glow, k);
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
    if th.style == Style::Archive {
        draw_candles(x, y, size, time, gx, th);
        return;
    }
    if matches!(
        th.style,
        Style::Hacienda | Style::Mercado | Style::Cocina | Style::Pueblo | Style::Posada
    ) {
        draw_tin_lantern(x, y, size, time, gx);
        return;
    }
    if th.style == Style::Fault {
        draw_crystal_lamp(x, y, size, time, gx);
        return;
    }
    if th.style == Style::Forms {
        draw_brazier(x, y, size, time, gx);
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
        // Candles: small, soft, a gentle waver.
        Style::Archive => (flick * 0.5, 0.3),
        Style::Hacienda | Style::Mercado | Style::Cocina | Style::Pueblo | Style::Posada => {
            (flick * 0.4, 0.32)
        }
        // Crystals don't flicker: they pulse, slowly.
        Style::Fault => ((time * 1.7 + gx as f32).sin() * 0.6, 0.3),
        // Spectral fire: cold, slow and wavering.
        Style::Forms => ((time * 3.1 + gx as f32).sin() * 0.5, 0.28),
    };
    draw_glow(c, size * (2.2 + 0.08 * flick), th.light, power);
}

/// A three-candle sconce (the archive's torch): wax pillars of different
/// heights on a brass dish, each flame wavering on its own.
fn draw_candles(x: f32, y: f32, size: f32, time: f32, gx: i32, th: &Theme) {
    let c = vec2(x + size * 0.5, y + size * 0.72);
    draw_rectangle(
        c.x - size * 0.03,
        c.y,
        size * 0.06,
        size * 0.14,
        VAULT_BRASS_DARK,
    );
    draw_ellipse(c.x, c.y, size * 0.24, size * 0.05, 0.0, VAULT_BRASS_DARK);
    draw_ellipse(
        c.x,
        c.y - size * 0.01,
        size * 0.21,
        size * 0.035,
        0.0,
        VAULT_BRASS,
    );
    for (k, (dx, h)) in [(-0.13, 0.2), (0.0, 0.3), (0.13, 0.16)]
        .into_iter()
        .enumerate()
    {
        let bx = c.x + size * dx;
        let top = c.y - size * h;
        draw_rectangle(bx - size * 0.035, top, size * 0.07, size * h, BONE);
        draw_rectangle(
            bx + size * 0.012,
            top,
            size * 0.023,
            size * h,
            with_alpha(th.wall_shadow, 0.25),
        );
        let w = (time * (6.0 + k as f32 * 1.7) + gx as f32 * 2.1 + k as f32).sin();
        let flame = vec2(bx + w * size * 0.01, top - size * 0.06);
        draw_ellipse(flame.x, flame.y, size * 0.035, size * 0.07, 0.0, th.light);
        draw_ellipse(
            flame.x,
            flame.y + size * 0.02,
            size * 0.016,
            size * 0.035,
            0.0,
            WARN_GOLD,
        );
    }
}

/// A punched-tin star lantern (Spanish floors' torch): its points glow.
fn draw_tin_lantern(x: f32, y: f32, size: f32, time: f32, gx: i32) {
    let c = vec2(x + size * 0.5, y + size * 0.58);
    let flick = 0.85 + 0.15 * (time * 6.0 + gx as f32).sin();
    draw_line(
        c.x,
        y + size * 0.2,
        c.x,
        c.y - size * 0.15,
        size * 0.03,
        WOOD_DARK,
    );
    let r = size * 0.2;
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0 + 0.2 * (time * 0.8).sin();
        let tip = c + Vec2::from_angle(a) * r;
        let l = c + Vec2::from_angle(a + 0.4) * r * 0.45;
        let rr = c + Vec2::from_angle(a - 0.4) * r * 0.45;
        let col = if k % 2 == 0 {
            THREAD_PINK
        } else {
            THREAD_YELLOW
        };
        draw_triangle(tip, l, rr, col);
    }
    draw_circle(c.x, c.y, r * 0.5, with_alpha(CANDLE, flick));
    // Punched holes.
    for k in 0..6 {
        let d = Vec2::from_angle(k as f32 * 1.05) * r * 0.28;
        draw_circle(c.x + d.x, c.y + d.y, size * 0.012, WOOD_DARK);
    }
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

/// A passage out of the room (the way back `<`, or a side exit): steps
/// leading off toward `dir` (the way out, a unit grid step) into darkness,
/// with a chevron pointing the way.
pub fn draw_passage(x: f32, y: f32, size: f32, dir: (i32, i32), time: f32, th: &Theme) {
    let (dx, dy) = (dir.0 as f32, dir.1 as f32);
    let c = vec2(x + size / 2.0, y + size / 2.0);
    let out = vec2(dx, dy);
    let across = vec2(-dy, dx);
    // Steps: bands across the passage, darker the further out they go.
    let n = 5;
    for i in 0..n {
        let k = i as f32 / n as f32;
        let mid = c + out * size * (k - 0.5 + 0.5 / n as f32);
        let half_w = across * size * 0.5;
        let half_d = out * size * 0.5 / n as f32;
        let corners = [
            mid - half_w - half_d,
            mid + half_w - half_d,
            mid + half_w + half_d,
            mid - half_w + half_d,
        ];
        let shade = with_alpha(VOID, 0.15 + 0.8 * k);
        draw_triangle(corners[0], corners[1], corners[2], shade);
        draw_triangle(corners[0], corners[2], corners[3], shade);
        let (a, b) = (corners[0], corners[1]);
        let edge = with_alpha(th.wall_top, 0.5 * (1.0 - k));
        draw_line(a.x, a.y, b.x, b.y, 2.0, edge);
    }
    // A chevron, bobbing outward.
    let bob = (time * 3.0).sin() * size * 0.05;
    let tip = c + out * (size * 0.12 + bob);
    let w = size * 0.16;
    let col = with_alpha(BONE, 0.75);
    for side in [-1.0, 1.0] {
        let tail = tip - out * w + across * w * side;
        draw_line(tip.x, tip.y, tail.x, tail.y, size * 0.05, col);
    }
}

/// Fault floor: slate flagstones, darker toward one corner, and now and
/// then a crack with a crystal vein glowing inside it.
fn draw_fault_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    // Stone grain: a faint diagonal sheen.
    draw_triangle(
        vec2(x + g, y + g),
        vec2(x + size * 0.55, y + g),
        vec2(x + g, y + size * 0.55),
        with_alpha(th.wall_top, 0.12),
    );
    let r = hash01(gx, gy, 1);
    if r > 0.93 {
        // A fissure, zig-zagging across, with blue light in it.
        let a = vec2(x + size * 0.1, y + size * (0.2 + 0.3 * hash01(gx, gy, 2)));
        let b = vec2(x + size * 0.4, y + size * (0.45 + 0.2 * hash01(gx, gy, 3)));
        let c = vec2(x + size * 0.65, y + size * (0.3 + 0.2 * hash01(gx, gy, 4)));
        let d = vec2(x + size * 0.9, y + size * (0.6 + 0.3 * hash01(gx, gy, 5)));
        for (p, q) in [(a, b), (b, c), (c, d)] {
            draw_line(p.x, p.y, q.x, q.y, g * 2.4, th.grout);
            draw_line(p.x, p.y, q.x, q.y, g * 0.9, with_alpha(FAULT_CRYSTAL, 0.45));
        }
    } else if r < 0.1 {
        // Loose grit.
        for k in 0..4 {
            let px = x + size * (0.2 + 0.6 * hash01(gx, gy, 10 + k));
            let py = y + size * (0.2 + 0.6 * hash01(gx, gy, 20 + k));
            draw_circle(px, py, size * 0.025, with_alpha(th.stain, 0.7));
        }
    }
}

/// Fault wall: rough slate on top; the face shows bands of rock strata
/// (tilted a little: the fault!), with a crystal cluster here and there.
fn draw_fault_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.05).max(1.0);
    // Blocky cracks on the top.
    let k = hash01(gx, gy, 7);
    draw_line(
        x,
        y + size * (0.3 + 0.3 * k),
        x + size,
        y + size * (0.5 - 0.2 * k),
        g,
        th.wall_face,
    );
    if !open_below {
        return;
    }
    let face_h = size * 0.5;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    // Strata: bands that step up or down from tile to tile.
    let tilt = ((gx % 5) as f32 - 2.0) * size * 0.02;
    for (i, c) in [
        (0, FAULT_STRATA_RED),
        (1, FAULT_STRATA_BLUE),
        (2, FAULT_STRATA_RED),
    ] {
        let by = fy + face_h * (0.18 + i as f32 * 0.27);
        let h = face_h * 0.11;
        draw_triangle(
            vec2(x, by - tilt),
            vec2(x + size, by + tilt),
            vec2(x + size, by + tilt + h),
            c,
        );
        draw_triangle(
            vec2(x, by - tilt),
            vec2(x + size, by + tilt + h),
            vec2(x, by - tilt + h),
            c,
        );
    }
    if hash01(gx, gy, 9) > 0.8 {
        // A crystal cluster growing out of the face.
        let base = vec2(
            x + size * (0.3 + 0.4 * hash01(gx, gy, 11)),
            y + size - g * 1.5,
        );
        for (dx, h, w) in [(-0.09, 0.26, 0.07), (0.0, 0.36, 0.09), (0.09, 0.22, 0.06)] {
            let b = base + vec2(dx * size, 0.0);
            let tip = b + vec2(dx * size * 0.6, -h * size);
            draw_triangle(
                b - vec2(w * size, 0.0),
                b + vec2(w * size, 0.0),
                tip,
                FAULT_CRYSTAL_DEEP,
            );
            draw_triangle(
                b,
                b + vec2(w * size, 0.0),
                tip,
                with_alpha(FAULT_CRYSTAL, 0.8),
            );
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// A crystal lamp (the fault's torch): a cluster of glowing shards in an
/// iron bracket, pulsing slowly.
fn draw_crystal_lamp(x: f32, y: f32, size: f32, time: f32, gx: i32) {
    let c = vec2(x + size * 0.5, y + size * 0.62);
    let pulse = 0.75 + 0.25 * (time * 1.7 + gx as f32).sin();
    draw_rectangle(
        c.x - size * 0.16,
        c.y + size * 0.08,
        size * 0.32,
        size * 0.06,
        FORGE_IRON,
    );
    draw_rectangle(
        c.x - size * 0.03,
        c.y + size * 0.08,
        size * 0.06,
        size * 0.22,
        FORGE_IRON,
    );
    for (dx, h, w) in [(-0.09, 0.22, 0.06), (0.0, 0.32, 0.075), (0.09, 0.18, 0.055)] {
        let b = c + vec2(dx * size, size * 0.08);
        let tip = b + vec2(dx * size * 0.5, -h * size);
        draw_triangle(
            b - vec2(w * size, 0.0),
            b + vec2(w * size, 0.0),
            tip,
            FAULT_CRYSTAL_DEEP,
        );
        draw_triangle(
            b - vec2(w * size * 0.2, 0.0),
            b + vec2(w * size, 0.0),
            tip,
            with_alpha(FAULT_CRYSTAL, pulse),
        );
    }
}

/// Kitchen floor: a checkerboard of slate-blue and baked-clay tiles (the
/// grout frame is already drawn), each with a soft sheen; now and then a
/// spilled bean or a dusting of flour.
fn draw_cocina_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    draw_triangle(
        vec2(x + g, y + g),
        vec2(x + size * 0.45, y + g),
        vec2(x + g, y + size * 0.45),
        with_alpha(BONE, 0.05),
    );
    let r = hash01(gx, gy, 1);
    if r > 0.93 {
        // Flour: a pale smudge.
        let c = vec2(
            x + size * (0.3 + 0.4 * hash01(gx, gy, 2)),
            y + size * (0.3 + 0.4 * hash01(gx, gy, 3)),
        );
        draw_ellipse(
            c.x,
            c.y,
            size * 0.14,
            size * 0.08,
            0.0,
            with_alpha(BONE, 0.06),
        );
    } else if r < 0.05 {
        // A dropped bean.
        let c = vec2(
            x + size * (0.25 + 0.5 * hash01(gx, gy, 4)),
            y + size * (0.25 + 0.5 * hash01(gx, gy, 5)),
        );
        draw_ellipse(c.x, c.y, size * 0.05, size * 0.032, 20.0, th.wall_shadow);
    }
}

/// Kitchen wall: whitewashed plaster on top; the face is a talavera
/// backsplash, with a copper pot or a string of red chiles hanging on it.
fn draw_cocina_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.04).max(1.0);
    for k in 0..2 {
        draw_circle(
            x + size * (0.2 + 0.6 * hash01(gx, gy, 30 + k)),
            y + size * (0.2 + 0.5 * hash01(gx, gy, 40 + k)),
            size * 0.1,
            with_alpha(BONE, 0.06),
        );
    }
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    // Backsplash: two rows of small tiles, a blue flower on every other.
    let tw = size / 4.0;
    for row in 0..2 {
        for k in 0..4 {
            let tx = x + k as f32 * tw;
            let ty = fy + face_h * 0.35 + row as f32 * tw;
            draw_rectangle(tx + g * 0.5, ty + g * 0.5, tw - g, tw - g, BONE);
            let c = vec2(tx + tw / 2.0, ty + tw / 2.0);
            if (gx * 4 + k + row) % 2 == 0 {
                for p in 0..4 {
                    let d = Vec2::from_angle(p as f32 * std::f32::consts::FRAC_PI_2) * tw * 0.2;
                    draw_circle(c.x + d.x, c.y + d.y, tw * 0.12, TALAVERA_BLUE);
                }
                draw_circle(c.x, c.y, tw * 0.08, THREAD_YELLOW);
            } else {
                draw_circle(c.x, c.y, tw * 0.1, with_alpha(TALAVERA_BLUE, 0.6));
            }
        }
    }
    let h = hash01(gx, gy, 9);
    if h > 0.78 {
        // A copper pot on a hook.
        let c = vec2(x + size * 0.5, fy + face_h * 0.45);
        draw_line(c.x, fy, c.x, c.y - size * 0.12, g, th.wall_shadow);
        draw_ellipse(c.x, c.y, size * 0.2, size * 0.14, 0.0, COPPER_DARK);
        draw_ellipse(
            c.x - size * 0.02,
            c.y - size * 0.02,
            size * 0.17,
            size * 0.11,
            0.0,
            COPPER,
        );
        draw_rectangle(
            c.x - size * 0.22,
            c.y - size * 0.13,
            size * 0.44,
            size * 0.04,
            COPPER_DARK,
        );
        draw_ellipse(
            c.x - size * 0.07,
            c.y - size * 0.03,
            size * 0.04,
            size * 0.025,
            0.0,
            with_alpha(BONE, 0.5),
        );
    } else if h < 0.2 {
        // A ristra: red chiles strung down from the top.
        let x0 = x + size * (0.3 + 0.4 * hash01(gx, gy, 12));
        draw_line(x0, fy, x0, fy + face_h * 0.8, g * 0.6, STRAW_DARK);
        for k in 0..4 {
            let cy = fy + face_h * (0.15 + k as f32 * 0.17);
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let tip = vec2(x0 + side * size * 0.1, cy + size * 0.06);
            draw_triangle(
                vec2(x0, cy - size * 0.03),
                vec2(x0, cy + size * 0.04),
                tip,
                CHILE_RED,
            );
            draw_circle(x0, cy, size * 0.02, ES_GREEN_DEEP);
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// Town square: pink cantera flagstones (the grout frame is drawn), some
/// split into two slabs, with a worn sheen and now and then a fallen
/// petal from the geraniums.
fn draw_pueblo_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    let r = hash01(gx, gy, 1);
    if r < 0.25 {
        // A seam splits the tile into two slabs.
        let k = 0.35 + 0.3 * hash01(gx, gy, 2);
        if r < 0.12 {
            draw_line(x + size * k, y, x + size * k, y + size, g, th.grout);
        } else {
            draw_line(x, y + size * k, x + size, y + size * k, g, th.grout);
        }
    }
    draw_ellipse(
        x + size * (0.3 + 0.4 * hash01(gx, gy, 3)),
        y + size * (0.3 + 0.4 * hash01(gx, gy, 4)),
        size * 0.18,
        size * 0.1,
        0.0,
        with_alpha(BONE, 0.04),
    );
    if hash01(gx, gy, 5) > 0.94 {
        let c = vec2(
            x + size * (0.25 + 0.5 * hash01(gx, gy, 6)),
            y + size * (0.25 + 0.5 * hash01(gx, gy, 7)),
        );
        draw_circle(c.x, c.y, size * 0.035, with_alpha(CHILE_RED, 0.7));
    }
}

/// A row of town houses: a painted parapet on top (rosa, ochre or teal,
/// changing every few tiles, with a pale cornice); the face is the house
/// front with an iron-grilled window and a pot of geraniums, or a wooden
/// door, and papel picado strung along the top.
fn draw_pueblo_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    let paint = [PUEBLO_ROSA, PUEBLO_OCRE, PUEBLO_TEAL][(gx / 3).rem_euclid(3) as usize];
    let g = (size * 0.04).max(1.0);
    // Flat roof edge: clay tiles behind a painted parapet.
    draw_rectangle(x, y, size, size, PUEBLO_ROOF_DARK);
    for k in 0..4 {
        let cx = x + (k as f32 + 0.5) * size / 4.0;
        draw_circle(cx, y + size * 0.22, size / 8.0, th.wall_top);
    }
    draw_rectangle(x, y + size * 0.42, size, size * 0.58, paint);
    draw_rectangle(x, y + size * 0.42, size, g * 1.5, with_alpha(BONE, 0.5));
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, paint);
    draw_rectangle(x, fy, size, g, with_alpha(BONE, 0.35));
    let h = hash01(gx, gy, 9);
    if h < 0.3 {
        // A wooden door under a painted arch.
        let w = size * 0.5;
        let dx = x + (size - w) / 2.0;
        draw_circle(dx + w / 2.0, fy + face_h * 0.4, w / 2.0, th.wall_shadow);
        draw_rectangle(dx, fy + face_h * 0.4, w, face_h * 0.6, th.wall_shadow);
        draw_circle(dx + w / 2.0, fy + face_h * 0.42, w / 2.0 - g, WOOD_DARK);
        draw_rectangle(
            dx + g,
            fy + face_h * 0.42,
            w - 2.0 * g,
            face_h * 0.58,
            WOOD_DARK,
        );
        draw_line(
            dx + w / 2.0,
            fy + face_h * 0.3,
            dx + w / 2.0,
            fy + face_h,
            g,
            WOOD,
        );
    } else if h < 0.75 {
        // A window with an iron grille and geraniums on the sill.
        let w = size * 0.46;
        let wx = x + (size - w) / 2.0;
        let wy = fy + face_h * 0.22;
        let wh = face_h * 0.5;
        draw_rectangle(
            wx - g,
            wy - g,
            w + 2.0 * g,
            wh + 2.0 * g,
            with_alpha(BONE, 0.6),
        );
        draw_rectangle(wx, wy, w, wh, th.wall_shadow);
        for k in 1..4 {
            let bx = wx + w * k as f32 / 4.0;
            draw_line(bx, wy, bx, wy + wh, g * 0.8, IRON_BLACK);
        }
        draw_line(
            wx,
            wy + wh * 0.5,
            wx + w,
            wy + wh * 0.5,
            g * 0.8,
            IRON_BLACK,
        );
        let sill = wy + wh + g;
        draw_rectangle(wx - g, sill, w + 2.0 * g, size * 0.08, CLAY);
        for k in 0..3 {
            let c = vec2(wx + w * (0.2 + 0.3 * k as f32), sill - size * 0.03);
            draw_circle(c.x, c.y, size * 0.05, ES_GREEN_DEEP);
            draw_circle(c.x, c.y - size * 0.03, size * 0.035, CHILE_RED);
        }
    }
    // Papel picado: a string of little cut-paper flags.
    if gy % 2 == 0 {
        let flags = [
            THREAD_PINK,
            THREAD_YELLOW,
            ES_GREEN,
            THREAD_BLUE,
            THREAD_ORANGE,
        ];
        let sag = |t: f32| fy + size * 0.06 + (t * std::f32::consts::PI).sin() * size * 0.05;
        draw_line(x, sag(0.0), x + size, sag(1.0), 1.0, with_alpha(BONE, 0.4));
        for k in 0..3 {
            let t = (k as f32 + 0.5) / 3.0;
            let fx = x + size * t;
            let c = flags[(gx * 3 + k).rem_euclid(5) as usize];
            let top = sag(t);
            draw_rectangle(fx - size * 0.09, top, size * 0.18, size * 0.14, c);
            draw_triangle(
                vec2(fx - size * 0.09, top + size * 0.14),
                vec2(fx + size * 0.09, top + size * 0.14),
                vec2(fx, top + size * 0.09),
                paint,
            );
            draw_circle(fx, top + size * 0.06, size * 0.025, paint);
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// Inn floor: a woven palm petate (the grout frame is drawn), strands
/// running across and down in alternating squares; a sarape rug here
/// and there.
fn draw_posada_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, _th: &Theme) {
    let n = 4;
    let c = size / n as f32;
    for i in 0..n {
        for j in 0..n {
            let cx = x + i as f32 * c;
            let cy = y + j as f32 * c;
            let across = (i + j + gx + gy) % 2 == 0;
            for k in 1..3 {
                let o = c * k as f32 / 3.0;
                if across {
                    draw_line(
                        cx + 1.0,
                        cy + o,
                        cx + c - 1.0,
                        cy + o,
                        1.0,
                        with_alpha(STRAW_DARK, 0.16),
                    );
                } else {
                    draw_line(
                        cx + o,
                        cy + 1.0,
                        cx + o,
                        cy + c - 1.0,
                        1.0,
                        with_alpha(STRAW_DARK, 0.16),
                    );
                }
            }
        }
    }
    if hash01(gx, gy, 3) > 0.95 {
        // A folded sarape: bright stripes.
        let stripes = [
            THREAD_PINK,
            THREAD_ORANGE,
            THREAD_YELLOW,
            ES_GREEN,
            THREAD_BLUE,
        ];
        let h = size * 0.1;
        for (k, col) in stripes.iter().enumerate() {
            draw_rectangle(
                x + size * 0.15,
                y + size * 0.25 + k as f32 * h,
                size * 0.7,
                h,
                with_alpha(*col, 0.75),
            );
        }
        // Fringes on both short ends.
        for k in 0..6 {
            let fy = y + size * 0.27 + k as f32 * size * 0.09;
            for (x0, x1) in [(0.15, 0.09), (0.85, 0.91)] {
                draw_line(
                    x + size * x0,
                    fy,
                    x + size * x1,
                    fy,
                    1.0,
                    with_alpha(BONE, 0.5),
                );
            }
        }
    }
}

/// Inn wall: a dark wooden viga (beam) on top, its end showing every few
/// tiles; the face is añil-blue plaster over a terracotta stripe, with a
/// numbered room door or a sarape hung on a peg.
fn draw_posada_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    draw_rectangle(x, y, size, size, th.wall_top);
    // Wood grain.
    for k in 0..3 {
        let ly = y + size * (0.2 + 0.25 * k as f32) + size * 0.05 * hash01(gx, gy, 20 + k);
        draw_line(x, ly, x + size, ly, 1.0, with_alpha(WOOD_DARK, 0.7));
    }
    if gx.rem_euclid(4) == 0 {
        let c = vec2(x + size * 0.5, y + size * 0.45);
        draw_circle(c.x, c.y, size * 0.2, WOOD_DARK);
        draw_circle(c.x, c.y, size * 0.12, WOOD);
        draw_circle(c.x, c.y, size * 0.05, WOOD_DARK);
    }
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    draw_rectangle(x, fy + face_h * 0.78, size, face_h * 0.22, CLAY_DARK);
    draw_rectangle(x, fy + face_h * 0.78, size, g * 0.8, CLAY);
    let h = hash01(gx, gy, 9);
    if h < 0.28 {
        // A room door with a brass number plate.
        let w = size * 0.52;
        let dx = x + (size - w) / 2.0;
        draw_rectangle(
            dx - g,
            fy + face_h * 0.08,
            w + 2.0 * g,
            face_h * 0.92,
            WOOD_DARK,
        );
        draw_rectangle(dx, fy + face_h * 0.1, w, face_h * 0.9, WOOD);
        for k in 1..3 {
            let px = dx + w * k as f32 / 3.0;
            draw_line(px, fy + face_h * 0.1, px, fy + face_h, 1.0, WOOD_DARK);
        }
        draw_circle(dx + w / 2.0, fy + face_h * 0.3, size * 0.05, VAULT_BRASS);
        draw_circle(dx + w * 0.82, fy + face_h * 0.6, size * 0.03, VAULT_BRASS);
    } else if h > 0.8 {
        // A sarape hung from a peg.
        let stripes = [
            THREAD_PINK,
            THREAD_ORANGE,
            THREAD_YELLOW,
            ES_GREEN,
            THREAD_BLUE,
            BONE,
        ];
        let w = size * 0.4;
        let sx = x + (size - w) / 2.0;
        let sh = face_h * 0.11;
        draw_circle(x + size / 2.0, fy + face_h * 0.06, size * 0.03, WOOD_DARK);
        for (k, col) in stripes.iter().enumerate() {
            draw_rectangle(sx, fy + face_h * 0.08 + k as f32 * sh, w, sh, *col);
        }
        for k in 0..5 {
            let tx = sx + w * (k as f32 + 0.5) / 5.0;
            let ty = fy + face_h * 0.08 + 6.0 * sh;
            draw_line(tx, ty, tx, ty + size * 0.05, 1.0, BONE);
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// Hall of Forms floor: polished marble (the grout frame is drawn) with a
/// pale vein wandering across some tiles and a soft reflection.
fn draw_forms_floor(x: f32, y: f32, size: f32, gx: i32, gy: i32, th: &Theme) {
    let g = (size * 0.04).max(1.0);
    // Polish: a faint diagonal sheen.
    draw_triangle(
        vec2(x + g, y + g),
        vec2(x + size * 0.55, y + g),
        vec2(x + g, y + size * 0.55),
        with_alpha(th.stain, 0.035),
    );
    if hash01(gx, gy, 1) < 0.18 {
        // A vein: one long, gently bending stroke corner to corner.
        let y0 = y + size * (0.1 + 0.3 * hash01(gx, gy, 2));
        let y1 = y + size * (0.6 + 0.3 * hash01(gx, gy, 3));
        let mid = vec2(
            x + size * 0.5,
            (y0 + y1) / 2.0 + size * 0.12 * (hash01(gx, gy, 4) - 0.5),
        );
        draw_line(x + g, y0, mid.x, mid.y, 1.0, with_alpha(th.stain, 0.13));
        draw_line(
            mid.x,
            mid.y,
            x + size - g,
            y1,
            1.0,
            with_alpha(th.stain, 0.13),
        );
    }
}

/// Hall of Forms wall: dressed marble blocks on top; the face is a run of
/// fluted columns, and every few tiles a niche holding one of the pure
/// forms: a sphere, a cube or a pyramid.
fn draw_forms_wall(x: f32, y: f32, size: f32, gx: i32, gy: i32, open_below: bool, th: &Theme) {
    draw_rectangle(x, y, size, size, th.wall_top);
    let g = (size * 0.04).max(1.0);
    let off = if gy % 2 == 0 { 0.0 } else { size * 0.5 };
    draw_line(x, y + size * 0.5, x + size, y + size * 0.5, g, th.wall_face);
    draw_line(x + off, y, x + off, y + size * 0.5, g, th.wall_face);
    if hash01(gx, gy, 7) > 0.7 {
        let vx = x + size * hash01(gx, gy, 8);
        draw_line(
            vx,
            y,
            vx + size * 0.2,
            y + size * 0.45,
            1.0,
            with_alpha(th.stain, 0.25),
        );
    }
    if !open_below {
        return;
    }
    let face_h = size * 0.55;
    let fy = y + size - face_h;
    draw_rectangle(x, fy, size, face_h, th.wall_face);
    // Capital and base mouldings.
    draw_rectangle(x, fy, size, g * 1.5, with_alpha(th.stain, 0.35));
    draw_rectangle(
        x,
        y + size - g * 3.0,
        size,
        g * 1.5,
        with_alpha(th.stain, 0.2),
    );
    if gx.rem_euclid(4) == 2 {
        // A niche with a pure form on a little plinth.
        let w = size * 0.56;
        let nx = x + (size - w) / 2.0;
        let ny = fy + face_h * 0.14;
        let nh = face_h * 0.74;
        draw_circle(nx + w / 2.0, ny + w / 2.0, w / 2.0, th.wall_shadow);
        draw_rectangle(nx, ny + w / 2.0, w, nh - w / 2.0, th.wall_shadow);
        let c = vec2(nx + w / 2.0, ny + nh - size * 0.13);
        draw_rectangle(
            c.x - size * 0.12,
            ny + nh - size * 0.05,
            size * 0.24,
            size * 0.05,
            th.wall_top,
        );
        let r = size * 0.09;
        match (gx / 4).rem_euclid(3) {
            0 => {
                draw_circle(c.x, c.y, r, FORMS_SHAPE);
                draw_circle(
                    c.x - r * 0.35,
                    c.y - r * 0.35,
                    r * 0.3,
                    with_alpha(BONE, 0.6),
                );
            }
            1 => {
                draw_rectangle(c.x - r, c.y - r, r * 2.0, r * 2.0, FORMS_SHAPE);
                draw_triangle(
                    vec2(c.x - r, c.y - r),
                    vec2(c.x + r, c.y - r),
                    vec2(c.x - r * 0.5, c.y - r * 1.5),
                    th.stain,
                );
            }
            _ => draw_triangle(
                vec2(c.x - r * 1.1, c.y + r),
                vec2(c.x + r * 1.1, c.y + r),
                vec2(c.x, c.y - r * 1.2),
                FORMS_SHAPE,
            ),
        }
    } else {
        // Fluted column: shaded channels.
        for k in 0..4 {
            let fx = x + size * (0.2 + 0.2 * k as f32);
            draw_line(
                fx,
                fy + g * 2.0,
                fx,
                y + size - g * 3.5,
                g,
                with_alpha(th.wall_shadow, 0.55),
            );
            draw_line(
                fx + g,
                fy + g * 2.0,
                fx + g,
                y + size - g * 3.5,
                1.0,
                with_alpha(th.stain, 0.15),
            );
        }
    }
    draw_rectangle(x, y + size - g * 1.5, size, g * 1.5, th.wall_shadow);
}

/// A bronze brazier on a wall bracket with cold spectral flames.
fn draw_brazier(x: f32, y: f32, size: f32, time: f32, gx: i32) {
    let c = vec2(x + size * 0.5, y + size * 0.62);
    draw_rectangle(
        c.x - size * 0.03,
        c.y,
        size * 0.06,
        size * 0.26,
        LICH_ROBE_DARK,
    );
    draw_triangle(
        vec2(c.x - size * 0.2, c.y - size * 0.02),
        vec2(c.x + size * 0.2, c.y - size * 0.02),
        vec2(c.x, c.y + size * 0.12),
        LICH_GOLD,
    );
    for k in 0..3 {
        let ph = time * (5.0 + k as f32) + gx as f32 * 1.7 + k as f32 * 2.1;
        let h = size * (0.18 + 0.05 * ph.sin());
        let fx = c.x + size * (k as f32 - 1.0) * 0.08;
        draw_triangle(
            vec2(fx - size * 0.06, c.y - size * 0.02),
            vec2(fx + size * 0.06, c.y - size * 0.02),
            vec2(fx + size * 0.02 * (ph * 1.3).sin(), c.y - size * 0.02 - h),
            with_alpha(SPECTRAL, 0.85),
        );
    }
    draw_circle(c.x, c.y - size * 0.06, size * 0.05, with_alpha(BONE, 0.7));
}
