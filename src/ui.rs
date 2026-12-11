//! The UI component kit shared by scenes. Keep widget code here, not in
//! scenes. Vocabulary and specs: the `design-system` skill (plate, eyebrow,
//! chip, keycap, diamond, progress bar, hint/lesson cards, inline code).

use crate::art::palette::*;
use crate::view::{self, Face};
use macroquad::prelude::*;

// ----- shapes ---------------------------------------------------------------------

/// Filled quarter disc (pie slice) as a triangle fan; `start` in radians.
fn quarter(cx: f32, cy: f32, r: f32, start: f32, c: Color) {
    const SEG: usize = 6;
    let step = std::f32::consts::FRAC_PI_2 / SEG as f32;
    let centre = vec2(cx, cy);
    for i in 0..SEG {
        let a = start + i as f32 * step;
        draw_triangle(
            centre,
            centre + Vec2::from_angle(a) * r,
            centre + Vec2::from_angle(a + step) * r,
            c,
        );
    }
}

/// Filled rounded rect. Built from non-overlapping pieces so translucent
/// colours (chips, shadows) have no darker seams.
pub fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if r < 0.5 {
        return draw_rectangle(x, y, w, h, c);
    }
    use std::f32::consts::{FRAC_PI_2, PI};
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    quarter(x + r, y + r, r, PI, c);
    quarter(x + w - r, y + r, r, -FRAC_PI_2, c);
    quarter(x + w - r, y + h - r, r, 0.0, c);
    quarter(x + r, y + h - r, r, FRAC_PI_2, c);
}

/// Rounded outline of thickness `t`, drawn fully inside the rect.
pub fn rrect_lines(x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, c: Color) {
    let r = r.min(w / 2.0).min(h / 2.0).max(t);
    draw_rectangle(x + r, y, w - 2.0 * r, t, c);
    draw_rectangle(x + r, y + h - t, w - 2.0 * r, t, c);
    draw_rectangle(x, y + r, t, h - 2.0 * r, c);
    draw_rectangle(x + w - t, y + r, t, h - 2.0 * r, c);
    let inner = r - t;
    draw_arc(x + r, y + r, 24, inner, 180.0, t, 90.0, c);
    draw_arc(x + w - r, y + r, 24, inner, 270.0, t, 90.0, c);
    draw_arc(x + w - r, y + h - r, 24, inner, 0.0, t, 90.0, c);
    draw_arc(x + r, y + h - r, 24, inner, 90.0, t, 90.0, c);
}

/// Dashed rectangle outline (target highlights, locked hints).
#[allow(clippy::too_many_arguments)]
pub fn dashed_rect(x: f32, y: f32, w: f32, h: f32, t: f32, dash: f32, gap: f32, c: Color) {
    let edge = |x0: f32, y0: f32, len: f32, horizontal: bool| {
        let mut d = 0.0;
        while d < len {
            let l = dash.min(len - d);
            if horizontal {
                draw_rectangle(x0 + d, y0, l, t, c);
            } else {
                draw_rectangle(x0, y0 + d, t, l, c);
            }
            d += dash + gap;
        }
    };
    edge(x, y, w, true);
    edge(x, y + h - t, w, true);
    edge(x, y, h, false);
    edge(x + w - t, y, h, false);
}

/// Rotated square. `filled == false` draws a 2px outline.
pub fn diamond(cx: f32, cy: f32, r: f32, color: Color, filled: bool) {
    if filled {
        draw_poly(cx, cy, 4, r, 0.0, color);
    } else {
        draw_poly_lines(cx, cy, 4, r, 0.0, 2.0, color);
    }
}

/// h-tall progress bar with a rounded track.
pub fn progress_bar(x: f32, y: f32, w: f32, h: f32, frac: f32, fill: Color) {
    rrect(x, y, w, h, h / 2.0, EDITOR_BG);
    let fw = w * frac.clamp(0.0, 1.0);
    if fw > 0.5 {
        rrect(x, y, fw.max(h), h, h / 2.0, fill);
    }
}

// ----- panels ---------------------------------------------------------------------

/// The standard panel: shadow, fill, 2px border, top highlight, rivets.
pub fn plate(x: f32, y: f32, w: f32, h: f32, radius: f32, rivets: bool) {
    rrect(x + 6.0, y + 6.0, w, h, radius, SHADOW);
    rrect(x, y, w, h, radius, UI_PANEL);
    rrect_lines(x, y, w, h, radius, 2.0, UI_BORDER);
    draw_rectangle(
        x + radius,
        y + 2.0,
        w - 2.0 * radius,
        1.0,
        with_alpha(WALL_TOP, 0.8),
    );
    if rivets {
        for (rx, ry) in [
            (x + 13.0, y + 13.0),
            (x + w - 13.0, y + 13.0),
            (x + 13.0, y + h - 13.0),
            (x + w - 13.0, y + h - 13.0),
        ] {
            draw_circle(rx, ry, 3.0, RIVET);
        }
    }
}

/// Fit one line of text into `max_w`: shrink from `size` down to
/// `min_size` (1px steps), then cut it with "..." at `min_size`. Returns
/// the text to draw and its size.
pub fn fit(s: &str, max_w: f32, size: f32, min_size: f32, face: Face) -> (String, f32) {
    let mut sz = size;
    while sz > min_size && view::measure_face(s, sz, face).width > max_w {
        sz -= 1.0;
    }
    if view::measure_face(s, sz, face).width <= max_w {
        return (s.to_string(), sz);
    }
    let chars: Vec<char> = s.chars().collect();
    for n in (0..chars.len()).rev() {
        let t: String = chars[..n].iter().collect::<String>().trim_end().to_string() + "...";
        if view::measure_face(&t, sz, face).width <= max_w {
            return (t, sz);
        }
    }
    ("...".into(), sz)
}

// ----- labels, chips, keycaps -------------------------------------------------------

pub const LABEL_SIZE: f32 = 12.0;
pub const LABEL_TRACKING: f32 = 0.14;

/// Uppercase tracked LABEL (Atkinson 700, 12px). `top` = cap top. Returns width.
pub fn eyebrow(s: &str, x: f32, top: f32, color: Color) -> f32 {
    let base = top + view::cap_height(LABEL_SIZE, Face::BodyBold);
    view::text_tracked(
        &s.to_uppercase(),
        x,
        base,
        LABEL_SIZE,
        LABEL_TRACKING,
        color,
        Face::BodyBold,
    )
}

pub fn eyebrow_width(s: &str) -> f32 {
    view::measure_tracked(
        &s.to_uppercase(),
        LABEL_SIZE,
        LABEL_TRACKING,
        Face::BodyBold,
    )
}

const CHIP_H: f32 = 24.0;
const CHIP_TRACKING: f32 = 0.1;

pub fn chip_width(label: &str, with_diamond: bool) -> f32 {
    let tw = view::measure_tracked(
        &label.to_uppercase(),
        LABEL_SIZE,
        CHIP_TRACKING,
        Face::BodyBold,
    );
    tw + if with_diamond { 13.0 } else { 0.0 } + 18.0
}

/// Status chip (h24): tinted fill, uppercase label in `color`. Returns width.
pub fn chip(label: &str, color: Color, x: f32, top: f32, with_diamond: bool) -> f32 {
    let w = chip_width(label, with_diamond);
    rrect(x, top, w, CHIP_H, 4.0, with_alpha(color, 0.14 * color.a));
    let mut tx = x + 9.0;
    if with_diamond {
        diamond(tx + 3.5, top + CHIP_H / 2.0, 5.0, color, true);
        tx += 13.0;
    }
    let base = top + (CHIP_H + view::cap_height(LABEL_SIZE, Face::BodyBold)) / 2.0;
    view::text_tracked(
        &label.to_uppercase(),
        tx,
        base,
        LABEL_SIZE,
        CHIP_TRACKING,
        color,
        Face::BodyBold,
    );
    w
}

const KEY_H: f32 = 22.0;
const KEY_SIZE: f32 = 12.0;

pub fn keycap_width(key: &str) -> f32 {
    (view::measure_face(key, KEY_SIZE, Face::MonoBold).width + 12.0).max(24.0)
}

/// One keycap (h22, 3px lip). `edge` is the outline colour (UI_BORDER
/// normally; a state colour when the key belongs to a coloured element).
pub fn keycap(key: &str, x: f32, top: f32, edge: Color) -> f32 {
    let w = keycap_width(key);
    rrect(x, top, w, KEY_H, 4.0, KEYCAP_EDGE);
    rrect(x, top, w, KEY_H - 3.0, 4.0, UI_PANEL_HI);
    rrect_lines(x, top, w, KEY_H, 4.0, 1.0, edge);
    let tw = view::measure_face(key, KEY_SIZE, Face::MonoBold).width;
    let base = top + (KEY_H - 3.0 + view::cap_height(KEY_SIZE, Face::MonoBold)) / 2.0;
    view::text_face(
        key,
        x + (w - tw) / 2.0,
        base,
        KEY_SIZE,
        TEXT,
        Face::MonoBold,
    );
    w
}

/// A row of keycaps with labels: `[F5] Run   [F1] Hint ...`. Returns width.
pub fn key_hints(
    items: &[(&str, &str)],
    x: f32,
    top: f32,
    label_size: f32,
    gap: f32,
    label_color: Color,
) -> f32 {
    let mut cx = x;
    for (i, (key, label)) in items.iter().enumerate() {
        if i > 0 {
            cx += gap;
        }
        cx += keycap(key, cx, top, UI_BORDER);
        if !label.is_empty() {
            cx += 8.0;
            let base = top + (KEY_H - 3.0 + view::cap_height(label_size, Face::Body)) / 2.0;
            cx += view::text_face(label, cx, base, label_size, label_color, Face::Body).width;
        }
    }
    cx - x
}

pub fn key_hints_width(items: &[(&str, &str)], label_size: f32, gap: f32) -> f32 {
    items
        .iter()
        .map(|(k, l)| {
            keycap_width(k)
                + if l.is_empty() {
                    0.0
                } else {
                    8.0 + view::measure_face(l, label_size, Face::Body).width
                }
        })
        .sum::<f32>()
        + gap * (items.len().saturating_sub(1)) as f32
}

// ----- rich text: `code` and **bold** -----------------------------------------------

/// A styled run of one source line.
#[derive(Debug, Clone, PartialEq)]
pub enum Run {
    Text { s: String, bold: bool },
    Code(String),
}

/// Split a line into runs. `` `code` `` and `**bold**` are recognised;
/// `*emphasis*` drops its markers (there is no italic face: the words read
/// as plain text). Unmatched markers stay literal text.
pub fn parse_rich(line: &str) -> Vec<Run> {
    let mut runs = Vec::new();
    let mut buf = String::new();
    let mut bold = false;
    let mut rest = line;
    let flush = |buf: &mut String, bold: bool, runs: &mut Vec<Run>| {
        if !buf.is_empty() {
            runs.push(Run::Text {
                s: std::mem::take(buf),
                bold,
            });
        }
    };
    while let Some(c) = rest.chars().next() {
        if c == '`'
            && let Some(end) = rest[1..].find('`')
        {
            flush(&mut buf, bold, &mut runs);
            runs.push(Run::Code(rest[1..1 + end].to_string()));
            rest = &rest[end + 2..];
            continue;
        }
        if rest.starts_with("**") && (bold || rest[2..].contains("**")) {
            flush(&mut buf, bold, &mut runs);
            bold = !bold;
            rest = &rest[2..];
            continue;
        }
        if c == '*'
            && let Some(inner) = emphasis(rest)
        {
            buf.push_str(inner);
            rest = &rest[inner.len() + 2..];
            continue;
        }
        buf.push(c);
        rest = &rest[c.len_utf8()..];
    }
    flush(&mut buf, bold, &mut runs);
    runs
}

/// `rest` starts with `*`: the text of a `*word or words*` span, if it is
/// one (no `**`, no spaces just inside the markers, no code in it).
fn emphasis(rest: &str) -> Option<&str> {
    let body = rest.strip_prefix('*')?;
    if body.starts_with(['*', ' ']) {
        return None;
    }
    let end = body.find('*')?;
    let inner = &body[..end];
    let after = &body[end + 1..];
    (!inner.is_empty() && !inner.ends_with(' ') && !inner.contains('`') && !after.starts_with('*'))
        .then_some(inner)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum AtomKind {
    Plain,
    Bold,
    Code,
}

/// An unbreakable word or code span; `space` = preceded by a space.
#[derive(Debug, Clone, PartialEq)]
struct Atom {
    text: String,
    kind: AtomKind,
    space: bool,
}

fn atoms(runs: &[Run]) -> Vec<Atom> {
    let mut out = Vec::new();
    let mut space = false;
    for run in runs {
        match run {
            Run::Code(c) => {
                out.push(Atom {
                    text: c.clone(),
                    kind: AtomKind::Code,
                    space,
                });
                space = false;
            }
            Run::Text { s, bold } => {
                let kind = if *bold {
                    AtomKind::Bold
                } else {
                    AtomKind::Plain
                };
                let mut word = String::new();
                for ch in s.chars() {
                    if ch == ' ' {
                        if !word.is_empty() {
                            out.push(Atom {
                                text: std::mem::take(&mut word),
                                kind,
                                space,
                            });
                        }
                        space = true;
                    } else {
                        word.push(ch);
                    }
                }
                if !word.is_empty() {
                    out.push(Atom {
                        text: word,
                        kind,
                        space,
                    });
                    space = false;
                }
            }
        }
    }
    out
}

const CODE_PAD: f32 = 5.0;

fn atom_width(a: &Atom, size: f32) -> f32 {
    match a.kind {
        AtomKind::Plain => view::measure_face(&a.text, size, Face::Body).width,
        AtomKind::Bold => view::measure_face(&a.text, size, Face::BodyBold).width,
        AtomKind::Code => {
            view::measure_face(&a.text, size - 2.0, Face::Mono).width + CODE_PAD * 2.0
        }
    }
}

/// Inline `code` chip: JetBrains Mono (size−2) in SYN_TYPE on EDITOR_BG.
/// `base` is the surrounding text's baseline. Returns width.
pub fn inline_code(code: &str, x: f32, base: f32, size: f32, alpha: f32) -> f32 {
    let ms = size - 2.0;
    let tw = view::measure_face(code, ms, Face::Mono).width;
    let cap = view::cap_height(ms, Face::Mono);
    let (top, h) = (base - cap - 5.0, cap + 10.0);
    rrect(
        x,
        top,
        tw + CODE_PAD * 2.0,
        h,
        3.0,
        with_alpha(EDITOR_BG, alpha),
    );
    rrect_lines(
        x,
        top,
        tw + CODE_PAD * 2.0,
        h,
        3.0,
        1.0,
        with_alpha(INLINE_CODE_BORDER, alpha),
    );
    view::text_face(
        code,
        x + CODE_PAD,
        base,
        ms,
        with_alpha(SYN_TYPE, alpha),
        Face::Mono,
    );
    tw + CODE_PAD * 2.0
}

#[allow(clippy::too_many_arguments)]
fn rich_impl(
    text: &str,
    x: f32,
    top: f32,
    size: f32,
    line_h: f32,
    max_w: f32,
    color: Color,
    draw: bool,
) -> f32 {
    let space_w = view::measure_face("a a", size, Face::Body).width
        - view::measure_face("aa", size, Face::Body).width;
    let cap = view::cap_height(size, Face::Body);
    let mut y = top;
    for line in text.lines() {
        if line.trim().is_empty() {
            y += line_h * 0.45;
            continue;
        }
        if line.starts_with("    ") {
            if draw {
                let base = y + (line_h + cap) / 2.0;
                view::text_face(
                    line.trim_start(),
                    x + 16.0,
                    base,
                    size - 2.0,
                    with_alpha(BONE, color.a),
                    Face::Mono,
                );
            }
            y += line_h;
            continue;
        }
        let mut cx = x;
        for a in atoms(&parse_rich(line)) {
            let w = atom_width(&a, size);
            let mut sp = if a.space && cx > x { space_w } else { 0.0 };
            if cx > x && cx + sp + w > x + max_w {
                y += line_h;
                cx = x;
                sp = 0.0;
            }
            cx += sp;
            if draw {
                let base = y + (line_h + cap) / 2.0;
                match a.kind {
                    AtomKind::Plain => {
                        view::text_face(&a.text, cx, base, size, color, Face::Body);
                    }
                    AtomKind::Bold => {
                        view::text_face(
                            &a.text,
                            cx,
                            base,
                            size,
                            with_alpha(BONE, color.a),
                            Face::BodyBold,
                        );
                    }
                    AtomKind::Code => {
                        inline_code(&a.text, cx, base, size, color.a);
                    }
                }
            }
            cx += w;
        }
        y += line_h;
    }
    y
}

/// Rich text block: wraps to `max_w`, renders `code` as inline chips and
/// `**bold**` in Atkinson 700 / BONE; blank lines are paragraph gaps and
/// 4-space-indented lines are verbatim code. Returns the y below the block.
pub fn rich_wrapped(
    text: &str,
    x: f32,
    top: f32,
    size: f32,
    line_h: f32,
    max_w: f32,
    color: Color,
) -> f32 {
    rich_impl(text, x, top, size, line_h, max_w, color, true)
}

/// Height [`rich_wrapped`] would use.
pub fn rich_height(text: &str, size: f32, line_h: f32, max_w: f32) -> f32 {
    rich_impl(text, 0.0, 0.0, size, line_h, max_w, TEXT, false)
}

/// Widest line [`rich_wrapped`] would produce (for sizing bubbles).
pub fn rich_width(text: &str, size: f32, max_w: f32) -> f32 {
    let space_w = view::measure_face("a a", size, Face::Body).width
        - view::measure_face("aa", size, Face::Body).width;
    let mut widest: f32 = 0.0;
    for line in text.lines() {
        let mut cx: f32 = 0.0;
        for a in atoms(&parse_rich(line)) {
            let w = atom_width(&a, size);
            let sp = if a.space && cx > 0.0 { space_w } else { 0.0 };
            if cx > 0.0 && cx + sp + w > max_w {
                widest = widest.max(cx);
                cx = w;
            } else {
                cx += sp + w;
            }
        }
        widest = widest.max(cx);
    }
    widest
}

// ----- authored text ------------------------------------------------------------------

/// Turn authored text (TOML strings with hard line breaks) into paragraphs:
/// single newlines become spaces; blank lines and indented (code) lines are
/// kept as-is.
pub fn reflow(text: &str) -> String {
    let mut out = String::new();
    let mut prev_joinable = false;
    for line in text.trim_end().lines() {
        let is_code = line.starts_with("    ");
        let blank = line.trim().is_empty();
        if prev_joinable && !is_code && !blank {
            out.push(' ');
            out.push_str(line.trim());
        } else {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(if is_code { line } else { line.trim() });
        }
        prev_joinable = !is_code && !blank;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{AtomKind, Run, atoms, parse_rich, reflow};

    fn text(s: &str, bold: bool) -> Run {
        Run::Text { s: s.into(), bold }
    }

    #[test]
    fn rich_parses_code_and_bold() {
        assert_eq!(
            parse_rich("Make `main` print **twice**, ok"),
            vec![
                text("Make ", false),
                Run::Code("main".into()),
                text(" print ", false),
                text("twice", true),
                text(", ok", false)
            ]
        );
    }

    #[test]
    fn rich_unmatched_markers_are_literal() {
        assert_eq!(parse_rich("a ` b"), vec![text("a ` b", false)]);
        assert_eq!(parse_rich("x ** y"), vec![text("x ** y", false)]);
        assert_eq!(parse_rich("a * b * c"), vec![text("a * b * c", false)]);
        assert_eq!(
            parse_rich("how it is *right now*: **estar**"),
            vec![text("how it is right now: ", false), text("estar", true)]
        );
        assert_eq!(parse_rich("`&str`"), vec![Run::Code("&str".into())]);
    }

    #[test]
    fn atoms_track_spaces_around_code_and_punctuation() {
        let a = atoms(&parse_rich("lend `main`, so **this**."));
        let summary: Vec<(&str, AtomKind, bool)> = a
            .iter()
            .map(|a| (a.text.as_str(), a.kind, a.space))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("lend", AtomKind::Plain, false),
                ("main", AtomKind::Code, true),
                (",", AtomKind::Plain, false),
                ("so", AtomKind::Plain, true),
                ("this", AtomKind::Bold, true),
                (".", AtomKind::Plain, false),
            ]
        );
    }

    #[test]
    fn reflow_joins_paragraphs_keeps_code_and_blanks() {
        let t = "The door has\na keypad.\n\nPrint:\n\n    Hello\nDone.";
        assert_eq!(
            reflow(t),
            "The door has a keypad.\n\nPrint:\n\n    Hello\nDone."
        );
    }
}
