//! The title screen: pick a track. Ferris stands for Rust, Lupita (with
//! Tilde, her sidekick) for Spanish; the wordmark's last word flips to match ("THE LEARNING
//! OF / RUST" in Ferris orange, or "SPANISH" in green).

use super::{ExploreScene, GameState, Scene, Track, Transition};
use crate::art::{
    DocPose, FerrisPose, LupitaPose, Mood, TildePose, draw_doc, draw_ferris, draw_lupita,
    draw_tilde, palette::*, tiles,
};
use crate::audio::{self, Sfx};
use crate::compiler::CompilerStatus;
use crate::platform::IS_WEB;
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

pub struct TitleScene {
    ferris: FerrisPose,
    lupita: LupitaPose,
    tilde: TildePose,
    /// Doc floats beside Ferris, as Tilde does beside Lupita.
    doc: DocPose,
    t: f32,
    /// The highlighted track (None until the first frame reads the save).
    pick: Option<Track>,
    /// 0 = Rust .. 1 = Spanish, eased toward the pick (drives the flip).
    k: f32,
}

impl Default for TitleScene {
    fn default() -> Self {
        Self::new()
    }
}

impl TitleScene {
    pub fn new() -> Self {
        Self {
            ferris: FerrisPose::default(),
            lupita: LupitaPose {
                look: -1.0,
                ..Default::default()
            },
            doc: DocPose {
                look: 1.0,
                ..Default::default()
            },
            tilde: TildePose {
                look: -1.0,
                ..Default::default()
            },
            t: 0.0,
            pick: None,
            k: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<Transition> {
        self.t += dt;
        let pick = *self.pick.get_or_insert(gs.track);
        if pick == Track::Spanish && self.t < dt * 1.5 {
            self.k = 1.0;
        }
        let target = if pick == Track::Spanish { 1.0 } else { 0.0 };
        self.k += (target - self.k) * (dt * 7.0).min(1.0);
        self.ferris.update(dt, Vec2::ZERO, 1.0);
        // Claws up, gently celebrating, while Rust is picked.
        if pick == Track::Rust {
            self.ferris.joy = self.ferris.joy.max(0.45);
        }
        self.lupita.time += dt;
        self.tilde.time += dt;
        self.doc.time += dt;
        self.doc.talking = pick == Track::Rust && (self.t % 5.0) < 1.4;
        self.doc.mood = if pick == Track::Rust {
            Mood::Happy
        } else {
            Mood::Neutral
        };
        self.tilde.talking = self.lupita.talking;
        self.tilde.mood = if pick == Track::Spanish {
            Mood::Happy
        } else {
            Mood::Neutral
        };
        self.lupita.talking = pick == Track::Spanish && (self.t % 5.0) < 1.8;
        self.lupita.mood = if pick == Track::Spanish {
            Mood::Happy
        } else {
            Mood::Neutral
        };
        // Choose with A/D, the arrows, or a click on a character.
        let m = crate::view::mouse();
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        let left = is_key_pressed(KeyCode::A)
            || is_key_pressed(KeyCode::Left)
            || (clicked && m.x < view::W / 2.0 && m.y > 300.0 && m.y < 520.0);
        let right = is_key_pressed(KeyCode::D)
            || is_key_pressed(KeyCode::Right)
            || (clicked && m.x >= view::W / 2.0 && m.y > 300.0 && m.y < 520.0);
        let new_pick = if left {
            Track::Rust
        } else if right {
            Track::Spanish
        } else if is_key_pressed(KeyCode::Tab) {
            if pick == Track::Rust {
                Track::Spanish
            } else {
                Track::Rust
            }
        } else {
            pick
        };
        if new_pick != pick {
            self.pick = Some(new_pick);
            audio::play(Sfx::Key);
            if new_pick == Track::Rust {
                self.ferris.trigger_joy();
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            if gs.track != new_pick {
                gs.track = new_pick;
                gs.save.dirty = true;
            }
            self.ferris.trigger_joy();
            audio::play(Sfx::TerminalOpen);
            return Some(Transition::To(Scene::Explore(Box::new(
                ExploreScene::resume(gs),
            ))));
        }
        if is_key_pressed(KeyCode::Escape) {
            return Some(Transition::Quit);
        }
        None
    }

    /// The highlighted track's music: switching the pick crossfades.
    pub fn song(&self, gs: &GameState) -> crate::audio::Song {
        if self.pick.unwrap_or(gs.track) == Track::Spanish {
            crate::audio::Song::Fiesta
        } else {
            crate::audio::Song::Explore
        }
    }

    pub fn draw(&self, gs: &GameState) {
        clear_background(VOID);
        let (w, h) = (view::W, view::H);
        let cx = w / 2.0;

        let k = self.k;
        let spanish = k > 0.5;
        let accent = lerp_color(FERRIS, ES_GREEN, k);
        let ferris_x = cx - 230.0;
        let lupita_x = cx + 230.0;

        // A warm glow behind whoever is picked.
        tiles::draw_glow(vec2(cx, 400.0), 560.0, accent, 0.16);
        tiles::draw_glow(vec2(ferris_x, 420.0), 260.0, FERRIS, 0.28 * (1.0 - k));
        tiles::draw_glow(vec2(lupita_x, 400.0), 260.0, ES_GREEN, 0.28 * k);
        // Drifting embers (Rust) and confetti (Spanish).
        let confetti = [
            THREAD_PINK,
            THREAD_ORANGE,
            ES_GREEN,
            THREAD_BLUE,
            THREAD_YELLOW,
        ];
        for i in 0..44 {
            let fi = i as f32;
            let x = (fi * 97.3 + self.t * (8.0 + fi % 5.0)) % w;
            let y = h - ((fi * 53.1 + self.t * (20.0 + fi % 7.0 * 4.0)) % h);
            let ember = with_alpha(TORCH, (0.15 + 0.1 * (fi % 4.0)) * (1.0 - k));
            draw_circle(x, y, 1.0 + fi % 3.0, ember);
            let c = confetti[i % confetti.len()];
            let r = 2.0 + fi % 3.0;
            draw_rectangle(x, y, r * 1.6, r, with_alpha(c, 0.35 * k));
        }

        // Wordmark: "THE LEARNING OF" over the picked subject. The word
        // flips (squashes vertically) as the pick changes.
        let kicker = "THE LEARNING OF";
        let kw = view::measure_tracked(kicker, 34.0, 0.32, Face::Heading);
        let base = 64.0 + view::cap_height(34.0, Face::Heading);
        view::text_tracked(kicker, cx - kw / 2.0, base, 34.0, 0.32, BONE, Face::Heading);
        let (word, deep, face_c) = if spanish {
            ("SPANISH", ES_GREEN_DEEP, ES_GREEN)
        } else {
            ("RUST", FERRIS_DEEP, FERRIS)
        };
        let squash = ((k - 0.5).abs() * 2.0).clamp(0.08, 1.0);
        let size = 168.0 * if spanish { 0.78 } else { 1.0 };
        let ww = view::measure_face(word, size, Face::Display).width;
        // Squash by drawing at a smaller size around the word's middle.
        let sz = size * squash;
        let wws = view::measure_face(word, sz, Face::Display).width;
        let top = 132.0 + (size - sz) * 0.4 + if spanish { 18.0 } else { 0.0 };
        let _ = ww;
        view::text_top(word, cx - wws / 2.0, top + 5.0, sz, deep, Face::Display);
        view::text_top(word, cx - wws / 2.0, top, sz, face_c, Face::Display);

        let sub = if spanish {
            "a dungeon crawl through your first Spanish"
        } else {
            "a dungeon crawl through The Rust Book"
        };
        let sw = view::measure_face(sub, 19.0, Face::BodyItalic).width;
        let cap = view::cap_height(19.0, Face::BodyItalic);
        view::text_face(
            sub,
            cx - sw / 2.0,
            275.0 + cap / 2.0,
            19.0,
            TEXT_DIM,
            Face::BodyItalic,
        );
        draw_rectangle(cx - sw / 2.0 - 14.0 - 72.0, 274.0, 72.0, 2.0, UI_BORDER);
        draw_rectangle(cx + sw / 2.0 + 14.0, 274.0, 72.0, 2.0, UI_BORDER);

        // Two pedestals: Ferris (Rust) and Lupita (Spanish). The picked one
        // glows; the other waits in the dim.
        for (x, on, edge) in [(ferris_x, 1.0 - k, FERRIS), (lupita_x, k, ES_GREEN)] {
            draw_ellipse(x, 480.0, 120.0, 17.0, 0.0, UI_PANEL);
            draw_ellipse_lines(
                x,
                480.0,
                120.0,
                17.0,
                0.0,
                2.0,
                lerp_color(UI_BORDER, edge, on),
            );
        }
        draw_ferris(vec2(ferris_x, 418.0), 2.2 + 0.25 * (1.0 - k), &self.ferris);
        draw_lupita(vec2(lupita_x, 480.0), 1.6 + 0.15 * k, &self.lupita);
        draw_tilde(vec2(lupita_x + 105.0, 470.0), 1.3 + 0.15 * k, &self.tilde);
        draw_doc(
            vec2(ferris_x - 150.0, 470.0),
            1.3 + 0.15 * (1.0 - k),
            &self.doc,
        );
        // Dim whoever isn't picked.
        // (A soft dark pool, not a box.)
        let doc_x = ferris_x - 150.0;
        let tilde_x = lupita_x + 105.0;
        for (x, y, r, off) in [
            (ferris_x, 418.0, 190.0, k),
            (doc_x, 420.0, 110.0, k),
            (lupita_x, 420.0, 190.0, 1.0 - k),
            (tilde_x, 425.0, 110.0, 1.0 - k),
        ] {
            if off > 0.01 {
                tiles::draw_glow(vec2(x, y), r, VOID, 0.75 * off);
            }
        }
        // Name tags.
        for (x, label, c, on) in [
            (ferris_x, "Rust", FERRIS, 1.0 - k),
            (lupita_x, "Español", ES_GREEN, k),
        ] {
            let cw = ui::chip_width(label, true);
            ui::chip(
                label,
                lerp_color(TEXT_FAINT, c, on),
                x - cw / 2.0,
                504.0,
                true,
            );
        }
        // The picked pair says hello: Lupita (bubble to her right) or Doc
        // (bubble to his left, its tail pointing down at him).
        let bubble = |line: &str, anchor: f32, right: bool, edge: Color| {
            let tw = view::measure_face(line, 17.0, Face::BodyBold).width;
            let (bw, bh) = (tw + 28.0, 38.0);
            let bx = if right { anchor } else { anchor - bw };
            let by = 318.0;
            ui::rrect(bx, by, bw, bh, 8.0, UI_PANEL);
            ui::rrect_lines(bx, by, bw, bh, 8.0, 2.0, edge);
            let (t0, t1, tip) = if right {
                (bx + 14.0, bx + 30.0, bx + 4.0)
            } else {
                (bx + bw - 30.0, bx + bw - 14.0, bx + bw - 4.0)
            };
            draw_triangle(
                vec2(t0, by + bh - 1.0),
                vec2(t1, by + bh - 1.0),
                vec2(tip, by + bh + 14.0),
                edge,
            );
            let base = by + (bh + view::cap_height(17.0, Face::BodyBold)) / 2.0;
            view::text_face(line, bx + 14.0, base, 17.0, BONE, Face::BodyBold);
        };
        if k > 0.9 {
            bubble(
                "¡Hola! ¿Aprendemos español?",
                lupita_x + 60.0,
                true,
                ES_GREEN,
            );
        } else if k < 0.1 {
            bubble("Let's get you out of here!", doc_x + 30.0, false, FERRIS);
        }

        // Call to action.
        let label = if spanish {
            "¡Vamos! Start Spanish"
        } else {
            "Begin your escape"
        };
        let kcw = ui::keycap_width("ENTER");
        let lw = view::measure_face(label, 20.0, Face::BodyBold).width;
        let (bw, bh) = (24.0 + kcw + 14.0 + lw + 24.0, 52.0);
        let (bx, by) = (cx - bw / 2.0, 548.0);
        let pulse = 0.8 + 0.2 * (self.t * 2.4).sin();
        let dark = if spanish { ES_GREEN_DEEP } else { FERRIS_DARK };
        ui::rrect(bx, by, bw, bh, 6.0, with_alpha(UI_BG, 0.85));
        ui::rrect_lines(bx, by, bw, bh, 6.0, 2.0, with_alpha(face_c, pulse));
        ui::keycap("ENTER", bx + 24.0, by + (bh - 22.0) / 2.0, dark);
        let base = by + (bh + view::cap_height(20.0, Face::BodyBold)) / 2.0;
        view::text_face(
            label,
            bx + 24.0 + kcw + 14.0,
            base,
            20.0,
            BONE,
            Face::BodyBold,
        );
        // Progress on each track, under its tag.
        for (x, xp, track) in [
            (ferris_x, gs.xp, Track::Rust),
            (lupita_x, gs.xp_es, Track::Spanish),
        ] {
            if xp > 0 {
                let rank = crate::rank::Rank::of(track, xp);
                let s = format!("LV {} · {xp} XP", rank.level);
                let tw = view::measure_face(&s, 13.0, Face::MonoBold).width;
                view::text_face(&s, x - tw / 2.0, 548.0, 13.0, WARN_GOLD, Face::MonoBold);
                let tw = view::measure_face(rank.title, 14.0, Face::BodyBold).width;
                view::text_face(rank.title, x - tw / 2.0, 568.0, 14.0, BONE, Face::BodyBold);
            }
        }

        // Secondary keys.
        // (A browser tab can't quit, so the web build only teaches F10.)
        let items: &[(&str, &str)] = if IS_WEB {
            &[("A / D", "Rust or Spanish"), ("F10", "music")]
        } else {
            &[
                ("A / D", "Rust or Spanish"),
                ("F10", "music"),
                ("ESC", "quit"),
            ]
        };
        let gap = 34.0;
        let kw = ui::key_hints_width(items, 14.0, gap);
        let mut kx = cx - kw / 2.0;
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                draw_circle(kx - gap / 2.0, 627.0, 1.5, TEXT_FAINT);
            }
            kx += ui::key_hints(std::slice::from_ref(item), kx, 616.0, 14.0, gap, TEXT_DIM) + gap;
        }

        // Compiler status, version.
        let (dot, status, col) = match &gs.compiler {
            CompilerStatus::Ready(v) => (RUNE_SOLVED, v.clone(), TEXT_DIM),
            CompilerStatus::Checking => {
                let dots = ".".repeat(1 + (self.t * 3.0) as usize % 3);
                (
                    WARN_GOLD,
                    format!("connecting to the compile server{dots}"),
                    TEXT_DIM,
                )
            }
            CompilerStatus::Unavailable(why) => (ERROR_RED, why.clone(), ERROR_RED),
        };
        let cap = view::cap_height(13.0, Face::Mono);
        draw_circle(28.0, 690.0 - cap / 2.0, 4.0, dot);
        view::text_face(&status, 40.0, 690.0, 13.0, col, Face::Mono);
        let ver = concat!("v", env!("CARGO_PKG_VERSION"));
        let vw = view::measure_face(ver, 13.0, Face::Mono).width;
        view::text_face(ver, w - 24.0 - vw, 690.0, 13.0, TEXT_FAINT, Face::Mono);
    }
}

/// Blend two colours, `t` 0 = `a` .. 1 = `b`.
fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}
