//! Player settings (pause menu): volumes, typing sounds, code size, screen
//! shake, code assist. Pure
//! model + persistence. Stored under their own key, apart from the save,
//! so starting over keeps your settings. Applied by `audio::apply`,
//! `fx::set_enabled` and `EditorView::set_font_size`.

use crate::platform;
use serde::{Deserialize, Serialize};

pub const SETTINGS_KEY: &str = "tlor-settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CodeSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CodeSize {
    pub fn font(self) -> f32 {
        match self {
            CodeSize::Small => 15.0,
            CodeSize::Medium => 17.0,
            CodeSize::Large => 20.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CodeSize::Small => "Small",
            CodeSize::Medium => "Medium",
            CodeSize::Large => "Large",
        }
    }

    fn step(self, dir: i32) -> Self {
        const ALL: [CodeSize; 3] = [CodeSize::Small, CodeSize::Medium, CodeSize::Large];
        let i = ALL.iter().position(|c| *c == self).unwrap_or(1) as i32;
        ALL[(i + dir).clamp(0, 2) as usize]
    }
}

/// The editor's code intelligence (`editor::analysis`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum CodeAssist {
    /// Hover cards, go to definition, references and autocomplete.
    #[default]
    On,
    /// Everything but autocomplete: you type every name yourself.
    HoverOnly,
    /// A plain editor.
    Off,
}

impl CodeAssist {
    pub fn label(self) -> &'static str {
        match self {
            CodeAssist::On => "On",
            CodeAssist::HoverOnly => "Hover only",
            CodeAssist::Off => "Off",
        }
    }

    /// Hover, definitions and references.
    pub fn hover(self) -> bool {
        self != CodeAssist::Off
    }

    pub fn complete(self) -> bool {
        self == CodeAssist::On
    }

    fn step(self, dir: i32) -> Self {
        const ALL: [CodeAssist; 3] = [CodeAssist::On, CodeAssist::HoverOnly, CodeAssist::Off];
        let i = ALL.iter().position(|c| *c == self).unwrap_or(0) as i32;
        ALL[(i + dir).clamp(0, 2) as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// 0..=1, in tenths.
    pub music: f32,
    pub sfx: f32,
    /// Key clicks while typing in the editor.
    pub typing_sounds: bool,
    pub code_size: CodeSize,
    /// Shake the screen on hits and big moments.
    pub screen_shake: bool,
    /// Show the "Read first" card when a room brings new Book sections.
    pub read_first: bool,
    /// Hover cards and autocomplete in the editor.
    pub code_assist: CodeAssist,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            music: 0.7,
            sfx: 0.8,
            typing_sounds: true,
            code_size: CodeSize::Medium,
            screen_shake: true,
            read_first: true,
            code_assist: CodeAssist::On,
        }
    }
}

/// The adjustable rows of the pause menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    Music,
    Sfx,
    TypingSounds,
    CodeSize,
    CodeAssist,
    ScreenShake,
    ReadFirst,
}

impl Settings {
    /// Nudge a setting left (`dir` < 0) or right. Returns whether it changed.
    pub fn adjust(&mut self, which: Setting, dir: i32) -> bool {
        let before = *self;
        let tenth = |v: f32| ((v * 10.0).round() as i32 + dir.signum()).clamp(0, 10) as f32 / 10.0;
        match which {
            Setting::Music => self.music = tenth(self.music),
            Setting::Sfx => self.sfx = tenth(self.sfx),
            Setting::TypingSounds => self.typing_sounds = !self.typing_sounds,
            Setting::CodeSize => self.code_size = self.code_size.step(dir.signum()),
            Setting::CodeAssist => self.code_assist = self.code_assist.step(dir.signum()),
            Setting::ScreenShake => self.screen_shake = !self.screen_shake,
            Setting::ReadFirst => self.read_first = !self.read_first,
        }
        *self != before
    }

    /// The value as shown in the menu.
    pub fn value_label(&self, which: Setting) -> String {
        let pct = |v: f32| {
            if v <= 0.0 {
                "Off".to_string()
            } else {
                format!("{}%", (v * 100.0).round() as i32)
            }
        };
        match which {
            Setting::Music => pct(self.music),
            Setting::Sfx => pct(self.sfx),
            Setting::TypingSounds => if self.typing_sounds { "On" } else { "Off" }.into(),
            Setting::CodeSize => self.code_size.label().into(),
            Setting::CodeAssist => self.code_assist.label().into(),
            Setting::ScreenShake => if self.screen_shake { "On" } else { "Off" }.into(),
            Setting::ReadFirst => if self.read_first { "On" } else { "Off" }.into(),
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).expect("settings always serialize")
    }

    /// Lenient: unknown or broken settings fall back to defaults.
    pub fn from_json(s: &str) -> Self {
        let mut v: Settings = serde_json::from_str(s).unwrap_or_default();
        v.music = v.music.clamp(0.0, 1.0);
        v.sfx = v.sfx.clamp(0.0, 1.0);
        v
    }
}

pub fn load() -> Settings {
    platform::storage_get(SETTINGS_KEY).map_or_else(Settings::default, |s| Settings::from_json(&s))
}

pub fn store(s: &Settings) -> Result<(), String> {
    platform::storage_set(SETTINGS_KEY, &s.to_json())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_step_in_tenths_and_clamp() {
        let mut s = Settings::default();
        assert!(s.adjust(Setting::Music, 1));
        assert_eq!(s.music, 0.8);
        for _ in 0..20 {
            s.adjust(Setting::Music, 1);
        }
        assert_eq!(s.music, 1.0);
        assert!(!s.adjust(Setting::Music, 1), "no change at the top");
        for _ in 0..20 {
            s.adjust(Setting::Sfx, -1);
        }
        assert_eq!(s.sfx, 0.0);
        assert_eq!(s.value_label(Setting::Sfx), "Off");
        assert_eq!(s.value_label(Setting::Music), "100%");
    }

    #[test]
    fn toggles_and_sizes() {
        let mut s = Settings::default();
        s.adjust(Setting::TypingSounds, 1);
        assert!(!s.typing_sounds);
        assert_eq!(s.value_label(Setting::ScreenShake), "On");
        s.adjust(Setting::ScreenShake, -1);
        assert!(!s.screen_shake);
        s.adjust(Setting::CodeSize, 1);
        assert_eq!(s.code_size, CodeSize::Large);
        assert!(!s.adjust(Setting::CodeSize, 1));
        s.adjust(Setting::CodeSize, -1);
        s.adjust(Setting::CodeSize, -1);
        assert_eq!(s.code_size, CodeSize::Small);
        assert!(s.code_assist.complete());
        s.adjust(Setting::CodeAssist, 1);
        assert_eq!(s.value_label(Setting::CodeAssist), "Hover only");
        assert!(s.code_assist.hover() && !s.code_assist.complete());
        s.adjust(Setting::CodeAssist, 1);
        assert!(!s.code_assist.hover());
        assert!(!s.adjust(Setting::CodeAssist, 1));
    }

    #[test]
    fn json_round_trips_and_is_lenient() {
        let s = Settings {
            music: 0.3,
            code_size: CodeSize::Large,
            ..Default::default()
        };
        assert_eq!(Settings::from_json(&s.to_json()), s);
        assert_eq!(Settings::from_json("garbage"), Settings::default());
        let partial = Settings::from_json(r#"{"music": 7.0}"#);
        assert_eq!(partial.music, 1.0);
        assert!(partial.typing_sounds);
    }
}
