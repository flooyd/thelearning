//! The pause menu (ESC in the dungeon): resume, settings, the Codex, back
//! to the title, quit. Settings apply and are stored as soon as they change.

use super::GameState;
use crate::art::palette::*;
use crate::audio::{self, Sfx};
use crate::platform::IS_WEB;
use crate::settings::{self, Setting};
use crate::ui;
use crate::view::{self, Face};
use macroquad::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseAction {
    Resume,
    Codex,
    Title,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Item {
    Do(PauseAction),
    Set(Setting),
}

impl Item {
    fn label(self) -> &'static str {
        match self {
            Item::Do(PauseAction::Resume) => "Resume",
            Item::Do(PauseAction::Codex) => "Open Doc's Codex",
            Item::Do(PauseAction::Title) => "Back to the title",
            Item::Do(PauseAction::Quit) => "Quit the game",
            Item::Set(Setting::Music) => "Music",
            Item::Set(Setting::Sfx) => "Sound effects",
            Item::Set(Setting::TypingSounds) => "Typing sounds",
            Item::Set(Setting::CodeSize) => "Code size",
            Item::Set(Setting::CodeAssist) => "Code assist",
            Item::Set(Setting::ScreenShake) => "Screen shake",
            Item::Set(Setting::ReadFirst) => "\"Read first\" cards",
        }
    }
}

const W: f32 = 520.0;
const ROW_H: f32 = 42.0;
const SECTION_H: f32 = 30.0;
const TOP: f32 = 112.0;

pub struct PauseMenu {
    items: Vec<Item>,
    selected: usize,
    time: f32,
}

impl Default for PauseMenu {
    fn default() -> Self {
        Self::new()
    }
}

impl PauseMenu {
    pub fn new() -> Self {
        let mut items = vec![
            Item::Do(PauseAction::Resume),
            Item::Set(Setting::Music),
            Item::Set(Setting::Sfx),
            Item::Set(Setting::TypingSounds),
            Item::Set(Setting::CodeSize),
            Item::Set(Setting::CodeAssist),
            Item::Set(Setting::ScreenShake),
            Item::Set(Setting::ReadFirst),
            Item::Do(PauseAction::Codex),
            Item::Do(PauseAction::Title),
        ];
        // A browser tab can't quit itself.
        if !IS_WEB {
            items.push(Item::Do(PauseAction::Quit));
        }
        clear_input_queue();
        audio::play(Sfx::TerminalOpen);
        Self {
            items,
            selected: 0,
            time: 0.0,
        }
    }

    /// Section label shown above row `i`, if one starts there.
    fn section(&self, i: usize) -> Option<&'static str> {
        match (i, self.items[i]) {
            (_, Item::Set(Setting::Music)) => Some("Settings"),
            (_, Item::Do(PauseAction::Codex)) => Some("Game"),
            _ => None,
        }
    }

    /// Row tops (virtual y) and the panel's height.
    fn layout(&self) -> (Vec<f32>, Rect) {
        let mut y = 0.0;
        let mut tops = Vec::new();
        for i in 0..self.items.len() {
            if self.section(i).is_some() {
                y += SECTION_H;
            }
            tops.push(y);
            y += ROW_H;
        }
        let h = TOP + y + 72.0;
        let panel = Rect::new((view::W - W) / 2.0, (view::H - h) / 2.0, W, h);
        (tops.into_iter().map(|t| panel.y + TOP + t).collect(), panel)
    }

    fn row_rect(&self, panel: Rect, top: f32) -> Rect {
        Rect::new(panel.x + 24.0, top, panel.w - 48.0, ROW_H - 4.0)
    }

    fn change(&mut self, which: Setting, dir: i32, gs: &mut GameState) {
        let mut changed = gs.settings.adjust(which, dir);
        // Enter/click on the last value wraps around for the cyclic ones.
        if !changed && dir > 0 && matches!(which, Setting::CodeSize | Setting::CodeAssist) {
            while gs.settings.adjust(which, -1) {
                changed = true;
            }
        }
        if !changed {
            return;
        }
        audio::apply(&gs.settings);
        crate::fx::set_enabled(gs.settings.screen_shake);
        audio::play(Sfx::Key);
        if gs.save.enabled {
            gs.save.error = settings::store(&gs.settings).err();
        }
    }

    pub fn update(&mut self, dt: f32, gs: &mut GameState) -> Option<PauseAction> {
        self.time += dt;
        if is_key_pressed(KeyCode::Escape) {
            clear_input_queue();
            audio::play(Sfx::TerminalClose);
            return Some(PauseAction::Resume);
        }
        let n = self.items.len();
        let moved = if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            Some((self.selected + 1) % n)
        } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            Some((self.selected + n - 1) % n)
        } else {
            None
        };
        let (tops, panel) = self.layout();
        let m = view::mouse();
        let hovered = tops
            .iter()
            .position(|t| self.row_rect(panel, *t).contains(m));
        if let Some(i) = moved {
            self.selected = i;
            audio::play(Sfx::Key);
        } else if let Some(i) = hovered
            && mouse_delta_position() != Vec2::ZERO
        {
            self.selected = i;
        }

        let item = self.items[self.selected];
        let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A);
        let right = is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D);
        // A click on the selected row acts like Enter.
        let click = is_mouse_button_pressed(MouseButton::Left) && hovered == Some(self.selected);
        let enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) || click;
        match item {
            Item::Set(s) => {
                let dir = if left {
                    -1
                } else if right || enter {
                    1
                } else {
                    0
                };
                if dir != 0 {
                    // Enter on a volume at 100% wraps to off, then up again.
                    let wraps = enter && matches!(s, Setting::Music | Setting::Sfx);
                    let full = match s {
                        Setting::Music => gs.settings.music >= 1.0,
                        Setting::Sfx => gs.settings.sfx >= 1.0,
                        _ => false,
                    };
                    if wraps && full {
                        for _ in 0..10 {
                            gs.settings.adjust(s, -1);
                        }
                        audio::apply(&gs.settings);
                        crate::fx::set_enabled(gs.settings.screen_shake);
                        if gs.save.enabled {
                            gs.save.error = settings::store(&gs.settings).err();
                        }
                    } else {
                        self.change(s, dir, gs);
                    }
                }
                None
            }
            Item::Do(a) if enter => {
                clear_input_queue();
                audio::play(if a == PauseAction::Resume {
                    Sfx::TerminalClose
                } else {
                    Sfx::Snap
                });
                Some(a)
            }
            Item::Do(_) => None,
        }
    }

    pub fn draw(&self, gs: &GameState) {
        draw_rectangle(0.0, 0.0, view::W, view::H, with_alpha(VOID, 0.72));
        let (tops, panel) = self.layout();
        ui::plate(panel.x, panel.y, panel.w, panel.h, 8.0, true);
        let x = panel.x + 32.0;
        ui::eyebrow("Paused", x, panel.y + 30.0, RUNE_GLOW);
        view::text_top(
            "Catch your breath",
            x,
            panel.y + 48.0,
            34.0,
            BONE,
            Face::Heading,
        );
        draw_rectangle(
            panel.x + 2.0,
            panel.y + TOP - 16.0,
            panel.w - 4.0,
            1.0,
            UI_BORDER,
        );

        for (i, (item, top)) in self.items.iter().zip(&tops).enumerate() {
            if let Some(label) = self.section(i) {
                ui::eyebrow(label, x, top - SECTION_H + 10.0, TEXT_DIM);
            }
            let r = self.row_rect(panel, *top);
            let selected = i == self.selected;
            if selected {
                ui::rrect(r.x, r.y, r.w, r.h, 4.0, UI_PANEL_HI);
                draw_rectangle(r.x, r.y + 7.0, 3.0, r.h - 14.0, RUNE_GLOW);
            }
            let mid = r.y + r.h / 2.0;
            let face = Face::BodyBold;
            let base = mid + view::cap_height(17.0, face) / 2.0;
            let color = if selected { BONE } else { TEXT };
            let label = match item {
                Item::Do(PauseAction::Codex) if gs.spanish() => "Open Tilde's flashcards",
                _ => item.label(),
            };
            view::text_face(label, r.x + 16.0, base, 17.0, color, face);
            if let Item::Set(s) = item {
                self.draw_value(gs, *s, r, selected);
            }
        }

        let items = [
            ("W / S", "choose"),
            ("A / D", "change"),
            ("ENTER", "select"),
            ("ESC", "resume"),
        ];
        let w = ui::key_hints_width(&items, 14.0, 18.0);
        ui::key_hints(
            &items,
            panel.x + (panel.w - w) / 2.0,
            panel.y + panel.h - 48.0,
            14.0,
            18.0,
            TEXT_DIM,
        );
        if let Some(e) = &gs.save.error {
            let msg = format!("couldn't save settings: {e}");
            let (msg, size) = ui::fit(&msg, panel.w - 64.0, 12.0, 11.0, Face::Mono);
            view::text_face(
                &msg,
                x,
                panel.y + panel.h - 16.0,
                size,
                ERROR_RED,
                Face::Mono,
            );
        }
    }

    /// Right side of a setting row: `< value >`, with a bar for volumes.
    fn draw_value(&self, gs: &GameState, s: Setting, r: Rect, selected: bool) {
        let mid = r.y + r.h / 2.0;
        let right = r.x + r.w - 16.0;
        let label = gs.settings.value_label(s);
        let face = Face::Mono;
        let lw = view::measure_face(&label, 14.0, face).width;
        let base = mid + view::cap_height(14.0, face) / 2.0;
        let arrow_c = if selected { RUNE_GLOW } else { TEXT_FAINT };
        // `>` at the far right, value right-aligned before it, `<` before that.
        let gt_w = view::measure_face(">", 14.0, face).width;
        view::text_face(">", right - gt_w, base, 14.0, arrow_c, face);
        let vx = right - gt_w - 12.0 - lw;
        let c = if label == "Off" { TEXT_FAINT } else { TEXT };
        view::text_face(&label, vx, base, 14.0, c, face);
        let mut lt_x = vx - 12.0 - gt_w;
        let vol = match s {
            Setting::Music => Some(gs.settings.music),
            Setting::Sfx => Some(gs.settings.sfx),
            _ => None,
        };
        if let Some(v) = vol {
            // Fixed slot so the bar doesn't move as the label changes width.
            let bar_r = right - gt_w - 12.0 - view::measure_face("100%", 14.0, face).width - 14.0;
            ui::progress_bar(bar_r - 120.0, mid - 3.0, 120.0, 6.0, v, RUNE_GLOW);
            lt_x = bar_r - 120.0 - 12.0 - gt_w;
        }
        view::text_face("<", lt_x, base, 14.0, arrow_c, face);
    }
}
