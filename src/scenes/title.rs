use super::{ExploreScene, GameState, Scene, Transition};
use crate::art::{FerrisPose, draw_ferris, palette::*, tiles};
use crate::audio::{self, Sfx};
use crate::compiler::CompilerStatus;
use crate::platform::IS_WEB;
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

pub struct TitleScene {
    ferris: FerrisPose,
    t: f32,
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
            t: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<Transition> {
        self.t += dt;
        self.ferris.update(dt, Vec2::ZERO, 1.0);
        // Claws up, gently celebrating, all the time.
        self.ferris.joy = self.ferris.joy.max(0.45);
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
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

    pub fn draw(&self, gs: &GameState) {
        clear_background(VOID);
        let (w, h) = (view::W, view::H);
        let cx = w / 2.0;

        // Warm glow behind Ferris.
        tiles::draw_glow(vec2(cx, 400.0), 520.0, FERRIS, 0.22);
        // Drifting embers.
        for i in 0..40 {
            let fi = i as f32;
            let x = (fi * 97.3 + self.t * (8.0 + fi % 5.0)) % w;
            let y = h - ((fi * 53.1 + self.t * (20.0 + fi % 7.0 * 4.0)) % h);
            draw_circle(
                x,
                y,
                1.0 + fi % 3.0,
                with_alpha(TORCH, 0.15 + 0.1 * (fi % 4.0)),
            );
        }

        // Wordmark.
        let kicker = "THE LEARNING OF";
        let kw = view::measure_tracked(kicker, 34.0, 0.32, Face::Heading);
        let base = 64.0 + view::cap_height(34.0, Face::Heading);
        view::text_tracked(kicker, cx - kw / 2.0, base, 34.0, 0.32, BONE, Face::Heading);
        let rust_w = view::measure_face("RUST", 168.0, Face::Display).width;
        view::text_top(
            "RUST",
            cx - rust_w / 2.0,
            137.0,
            168.0,
            FERRIS_DEEP,
            Face::Display,
        );
        view::text_top(
            "RUST",
            cx - rust_w / 2.0,
            132.0,
            168.0,
            FERRIS,
            Face::Display,
        );

        let sub = "a dungeon crawl through The Rust Book";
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

        // Ferris on a pedestal.
        draw_ellipse(cx, 480.0, 130.0, 18.0, 0.0, UI_PANEL);
        draw_ellipse_lines(cx, 480.0, 130.0, 18.0, 0.0, 2.0, UI_BORDER);
        draw_ferris(vec2(cx, 418.0), 2.6, &self.ferris);

        // Call to action.
        let label = "Begin your escape";
        let kcw = ui::keycap_width("ENTER");
        let lw = view::measure_face(label, 20.0, Face::BodyBold).width;
        let (bw, bh) = (24.0 + kcw + 14.0 + lw + 24.0, 52.0);
        let (bx, by) = (cx - bw / 2.0, 536.0);
        let pulse = 0.8 + 0.2 * (self.t * 2.4).sin();
        ui::rrect(bx, by, bw, bh, 6.0, with_alpha(UI_BG, 0.85));
        ui::rrect_lines(bx, by, bw, bh, 6.0, 2.0, with_alpha(FERRIS, pulse));
        ui::keycap("ENTER", bx + 24.0, by + (bh - 22.0) / 2.0, FERRIS_DARK);
        let base = by + (bh + view::cap_height(20.0, Face::BodyBold)) / 2.0;
        view::text_face(
            label,
            bx + 24.0 + kcw + 14.0,
            base,
            20.0,
            BONE,
            Face::BodyBold,
        );

        // Secondary keys.
        // (A browser tab can't quit, so the web build only teaches F10.)
        let items: &[(&str, &str)] = if IS_WEB {
            &[("F10", "music")]
        } else {
            &[("F10", "music"), ("ESC", "quit")]
        };
        let gap = 34.0;
        let kw = ui::key_hints_width(items, 14.0, gap);
        let mut kx = cx - kw / 2.0;
        for (i, item) in items.iter().enumerate() {
            if i > 0 {
                draw_circle(kx - gap / 2.0, 611.0, 1.5, TEXT_FAINT);
            }
            kx += ui::key_hints(std::slice::from_ref(item), kx, 600.0, 14.0, gap, TEXT_DIM) + gap;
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
