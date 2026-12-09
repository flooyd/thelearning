//! Fixed virtual resolution. All game code draws in a 1280x720 coordinate
//! space; this module letterboxes and scales it to the real window, whatever
//! its size or DPI scale. NEVER use `screen_width()`/`screen_height()` for
//! layout: use [`W`]/[`H`]. Draw text through [`text_face`] and friends (not
//! `draw_text`) so glyphs are rasterized at native resolution and stay sharp.

use macroquad::miniquad::{BlendFactor, BlendState, Equation};
use macroquad::prelude::*;

pub const W: f32 = 1280.0;
pub const H: f32 = 720.0;

/// Physical-pixels-per-virtual-pixel for the current frame.
fn scale() -> f32 {
    let (sw, sh) = miniquad::window::screen_size();
    (sw / W).min(sh / H)
}

thread_local! {
    /// The virtual rect the camera shows: (top-left, zoom). Clips use it.
    static CAM: std::cell::Cell<(Vec2, f32)> = const { std::cell::Cell::new((Vec2::ZERO, 1.0)) };
}

/// Call once per frame before any drawing. Screen shake (`fx::offset`,
/// zero at rest) moves the whole frame.
pub fn begin_frame() {
    zoom(1.0);
}

/// Zoom what's drawn next by `k` around the screen centre (overlay open
/// transitions). `zoom(1.0)` restores the normal camera.
pub fn zoom(k: f32) {
    let (sw, sh) = miniquad::window::screen_size();
    let s = scale();
    let (vw, vh) = (W * s, H * s);
    let (vx, vy) = ((sw - vw) / 2.0, (sh - vh) / 2.0);
    let o = crate::fx::offset();
    let (w, h) = (W / k, H / k);
    let top_left = vec2(-o.x + (W - w) / 2.0, -o.y + (H - h) / 2.0);
    CAM.with(|c| c.set((top_left, k)));
    let mut cam = Camera2D::from_display_rect(Rect::new(top_left.x, top_left.y, w, h));
    // from_display_rect is y-up; flip so +y is down like screen space.
    cam.zoom.y = -cam.zoom.y;
    cam.viewport = Some((vx as i32, vy as i32, vw as i32, vh as i32));
    set_camera(&cam);
}

// ----- end of frame: opaque alpha ----------------------------------------------
//
// Translucent draws (glows, tints) blend the framebuffer's ALPHA channel down
// too. On desktop that's invisible, but a browser composites the WebGL canvas
// with the page using that alpha, so the page would show through and colours
// wash out. `end_frame` rewrites alpha to 1 everywhere (colour untouched).

const OPAQUE_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
}
"#;

const OPAQUE_FRAGMENT: &str = r#"#version 100
void main() {
    gl_FragColor = vec4(0.0, 0.0, 0.0, 1.0);
}
"#;

thread_local! {
    // Leaked like fonts: GPU resources dropped at exit can crash.
    static OPAQUE: std::cell::Cell<Option<&'static Material>> = const { std::cell::Cell::new(None) };
}

fn opaque_material() -> Option<&'static Material> {
    if let Some(m) = OPAQUE.with(|c| c.get()) {
        return Some(m);
    }
    let m = load_material(
        ShaderSource::Glsl {
            vertex: OPAQUE_VERTEX,
            fragment: OPAQUE_FRAGMENT,
        },
        MaterialParams {
            // Colour = 0·src + 1·dst (unchanged); alpha = 1·src + 0·dst = 1.
            // Done with blending, NOT a colour write mask: glClear respects
            // the mask, so a leftover alpha-only mask stops the next frame's
            // clear_background from clearing RGB (frames pile up).
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Zero,
                    BlendFactor::One,
                )),
                alpha_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::Zero,
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .map_err(|e| eprintln!("view: opaque-alpha material failed: {e:?}"))
    .ok()?;
    let m: &'static Material = Box::leak(Box::new(m));
    OPAQUE.with(|c| c.set(Some(m)));
    Some(m)
}

/// Call once per frame after all drawing: forces framebuffer alpha to 1.
pub fn end_frame() {
    if let Some(m) = opaque_material() {
        gl_use_material(m);
        draw_rectangle(0.0, 0.0, W, H, WHITE);
        gl_use_default_material();
    }
}

/// Clip drawing to `r` (virtual coordinates) until [`pop_clip`]. Not
/// nestable: one clip at a time.
pub fn push_clip(r: Rect) {
    let (sw, sh) = miniquad::window::screen_size();
    let s = scale();
    let (ox, oy) = ((sw - W * s) / 2.0, (sh - H * s) / 2.0);
    // Follow the camera (shake, zoom) so clips stay on what they clip.
    let (tl, k) = CAM.with(std::cell::Cell::get);
    let ks = k * s;
    let clip = (
        (ox + (r.x - tl.x) * ks).floor() as i32,
        (oy + (r.y - tl.y) * ks).floor() as i32,
        (r.w * ks).ceil() as i32,
        (r.h * ks).ceil() as i32,
    );
    // SAFETY: only changes macroquad's batched clip state, as `draw_*` do.
    unsafe { get_internal_gl() }.quad_gl.scissor(Some(clip));
}

pub fn pop_clip() {
    // SAFETY: as in `push_clip`.
    unsafe { get_internal_gl() }.quad_gl.scissor(None);
}

/// Mouse position in virtual coordinates.
pub fn mouse() -> Vec2 {
    let (mx, my) = mouse_position();
    let dpi = screen_dpi_scale();
    let (sw, sh) = miniquad::window::screen_size();
    let s = scale();
    vec2(
        (mx * dpi - (sw - W * s) / 2.0) / s,
        (my * dpi - (sh - H * s) / 2.0) / s,
    )
}

// ----- fonts ------------------------------------------------------------------
//
// Three families, each with one job (docs/DESIGN.md, `design-system` skill):
// Grenze (headings/display), Atkinson Hyperlegible Next (everything you read),
// JetBrains Mono (code, keycaps, numbers).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Face {
    /// Grenze SemiBold: H1/H2, tracked headings.
    Heading,
    /// Grenze ExtraBold: title wordmark, banners, "Solved".
    Display,
    /// Atkinson Hyperlegible Next Regular: default UI/body text.
    Body,
    BodyBold,
    BodyItalic,
    /// JetBrains Mono Regular: editor, output.
    Mono,
    /// JetBrains Mono Bold: keycaps, XP numbers, error codes.
    MonoBold,
}

const FACE_COUNT: usize = 7;

thread_local! {
    // Leaked on purpose: a `Font` dropped during process exit (after
    // macroquad's GL context is gone) segfaults. Fonts live forever anyway.
    static FONTS: std::cell::Cell<[Option<&'static Font>; FACE_COUNT]> =
        const { std::cell::Cell::new([None; FACE_COUNT]) };
}

fn load(bytes: &'static [u8], what: &str) -> &'static Font {
    let f = load_ttf_font_from_bytes(bytes).unwrap_or_else(|e| panic!("bundled font {what}: {e}"));
    Box::leak(Box::new(f))
}

/// Load bundled fonts. Call once after the window exists (start of `main`).
pub fn load_fonts() {
    let fonts = [
        Some(load(
            include_bytes!("../assets/fonts/Grenze-SemiBold.ttf"),
            "Grenze SemiBold",
        )),
        Some(load(
            include_bytes!("../assets/fonts/Grenze-ExtraBold.ttf"),
            "Grenze ExtraBold",
        )),
        Some(load(
            include_bytes!("../assets/fonts/AtkinsonHyperlegibleNext-Regular.ttf"),
            "Atkinson",
        )),
        Some(load(
            include_bytes!("../assets/fonts/AtkinsonHyperlegibleNext-Bold.ttf"),
            "Atkinson Bold",
        )),
        Some(load(
            include_bytes!("../assets/fonts/AtkinsonHyperlegibleNext-Italic.ttf"),
            "Atkinson Italic",
        )),
        Some(load(
            include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
            "JetBrains Mono",
        )),
        Some(load(
            include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
            "JetBrains Mono Bold",
        )),
    ];
    FONTS.with(|c| c.set(fonts));
}

fn font(face: Face) -> Option<&'static Font> {
    FONTS.with(|c| c.get()[face as usize])
}

/// Sharp text in `face` at a virtual **baseline** position.
pub fn text_face(
    s: impl AsRef<str>,
    x: f32,
    y: f32,
    size: f32,
    color: Color,
    face: Face,
) -> TextDimensions {
    let k = scale();
    let font_size = (size * k).round().max(1.0) as u16;
    draw_text_ex(
        s,
        x,
        y,
        TextParams {
            font: font(face),
            font_size,
            font_scale: 1.0 / k,
            color,
            ..Default::default()
        },
    )
}

/// Measure text in `face`, in virtual pixels.
pub fn measure_face(s: impl AsRef<str>, size: f32, face: Face) -> TextDimensions {
    let k = scale();
    let font_size = (size * k).round().max(1.0) as u16;
    measure_text(s.as_ref(), font(face), font_size, 1.0 / k)
}

/// Distance from the top of a line box to the baseline: the cap height
/// ("H"), so lines with and without descenders align.
pub fn cap_height(size: f32, face: Face) -> f32 {
    measure_face("H", size, face).offset_y
}

/// Draw with `top` as the TOP of the caps (how the design specs give y).
pub fn text_top(
    s: impl AsRef<str>,
    x: f32,
    top: f32,
    size: f32,
    color: Color,
    face: Face,
) -> TextDimensions {
    text_face(s, x, top + cap_height(size, face), size, color, face)
}

/// Letter-spaced text (eyebrows, chips, "THE LEARNING OF"). `tracking` in
/// em. `y` is the baseline. Returns the drawn width.
pub fn text_tracked(
    s: &str,
    x: f32,
    y: f32,
    size: f32,
    tracking: f32,
    color: Color,
    face: Face,
) -> f32 {
    let mut cx = x;
    let extra = size * tracking;
    let mut buf = [0u8; 4];
    for ch in s.chars() {
        let g = ch.encode_utf8(&mut buf);
        text_face(&*g, cx, y, size, color, face);
        cx += measure_face(&*g, size, face).width + extra;
    }
    (cx - x - extra).max(0.0)
}

/// Width of [`text_tracked`] output.
pub fn measure_tracked(s: &str, size: f32, tracking: f32, face: Face) -> f32 {
    let mut buf = [0u8; 4];
    let n = s.chars().count() as f32;
    s.chars()
        .map(|ch| measure_face(&*ch.encode_utf8(&mut buf), size, face).width)
        .sum::<f32>()
        + size * tracking * (n - 1.0).max(0.0)
}

/// Body text (Atkinson) at a baseline. Returns dimensions in virtual pixels.
pub fn text(s: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    text_face(s, x, y, size, color, Face::Body)
}

/// Measure body text in virtual pixels (matches [`text`]).
pub fn measure(s: impl AsRef<str>, size: f32) -> TextDimensions {
    measure_face(s, size, Face::Body)
}

/// Monospace text (JetBrains Mono) for code, at a baseline.
pub fn mono(s: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) {
    text_face(s, x, y, size, color, Face::Mono);
}

/// Width of one monospace cell at `size`, in virtual pixels.
pub fn mono_advance(size: f32) -> f32 {
    measure_face("MMMMMMMMMM", size, Face::Mono).width / 10.0
}
