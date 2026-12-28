//! Persisted settings, JSON-compatible with the Python app:
//! %APPDATA%\KothaType\settings.json with the same keys, so switching
//! between the Python and Rust builds keeps the user's choices.
//! Missing/corrupt files and invalid values fall back to defaults.
//!
//! Developer: surjolive (https://github.com/surjolive)

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub fn app_data_dir() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return PathBuf::from(appdata).join("KothaType");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home).join(".kothatype")
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub default_language: String,
    pub translator_default: String,
    pub auto_update: bool,
    pub history_enabled: bool,
    pub spoken_punctuation: bool,
    pub auto_capitalization: bool,
    pub start_hidden: bool,
    pub sound_feedback: bool,
    pub theme: String,
    /// Small always-on-top ON/OFF button floating over other apps.
    /// Default OFF so existing users are not surprised by a new
    /// window; opt in from Settings ("Floating button").
    pub floating_button: bool,
    /// Last floating-button position (screen coords). -1 = never
    /// moved, use the default bottom-right spot.
    pub floating_button_x: i32,
    pub floating_button_y: i32,
    /// Launch KothaType when Windows starts (HKCU Run key).
    /// Default OFF; opt in from Settings ("Start with Windows").
    pub start_with_windows: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            default_language: "auto".to_string(),
            translator_default: "off".to_string(),
            auto_update: true,
            history_enabled: true,
            spoken_punctuation: true,
            auto_capitalization: true,
            start_hidden: true,
            sound_feedback: false,
            theme: "light".to_string(),
            floating_button: false,
            floating_button_x: -1,
            floating_button_y: -1,
            start_with_windows: false,
        }
    }
}

impl Settings {
    pub fn validated(mut self) -> Settings {
        let d = Settings::default();
        if !["bn-BD", "en-US", "hi-IN", "auto"].contains(&self.default_language.as_str()) {
            self.default_language = d.default_language;
        }
        if !["off", "bn-en", "en-bn", "auto"].contains(&self.translator_default.as_str()) {
            self.translator_default = d.translator_default;
        }
        if !["light", "dark"].contains(&self.theme.as_str()) {
            self.theme = d.theme;
        }
        // Screen coords can be negative on multi-monitor setups, but
        // anything wildly off-screen is corrupt: forget the position.
        if !(-10_000..=10_000).contains(&self.floating_button_x) {
            self.floating_button_x = d.floating_button_x;
        }
        if !(-10_000..=10_000).contains(&self.floating_button_y) {
            self.floating_button_y = d.floating_button_y;
        }
        self
    }

    pub fn from_json(text: &str) -> Settings {
        serde_json::from_str::<Settings>(text)
            .unwrap_or_default()
            .validated()
    }
}

pub struct SettingsStore {
    pub path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: Option<PathBuf>) -> SettingsStore {
        SettingsStore {
            path: path.unwrap_or_else(|| app_data_dir().join("settings.json")),
        }
    }
    pub fn load(&self) -> Settings {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Settings::from_json(&text),
            Err(_) => Settings::default(),
        }
    }
    pub fn save(&self, settings: &Settings) -> bool {
        let data = match serde_json::to_string_pretty(&settings.clone().validated()) {
            Ok(d) => d,
            Err(_) => return false,
        };
        if let Some(parent) = self.path.parent() {
            if std::fs::create_dir_all(parent).is_err() {
                return false;
            }
        }
        let tmp = self.path.with_extension("json.tmp");
        std::fs::write(&tmp, data).is_ok() && std::fs::rename(&tmp, &self.path).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_python() {
        let s = Settings::default();
        assert_eq!(s.default_language, "auto");
        assert_eq!(s.translator_default, "off");
        assert!(s.auto_update && s.history_enabled && s.start_hidden);
        assert!(!s.sound_feedback);
        // v1.6.0 additions default OFF (no surprise window / autostart).
        assert!(!s.floating_button && !s.start_with_windows);
        assert_eq!((s.floating_button_x, s.floating_button_y), (-1, -1));
    }

    #[test]
    fn old_json_without_new_keys_defaults_off() {
        // settings.json written by <= v1.5.x has none of the new keys.
        let s = Settings::from_json(r#"{"default_language":"bn-BD","theme":"dark"}"#);
        assert_eq!(s.default_language, "bn-BD");
        assert!(!s.floating_button && !s.start_with_windows);
        assert_eq!((s.floating_button_x, s.floating_button_y), (-1, -1));
    }

    #[test]
    fn floating_and_startup_roundtrip_and_validate() {
        let s = Settings::from_json(
            r#"{"floating_button":true,"floating_button_x":120,"floating_button_y":-40,"start_with_windows":true}"#,
        );
        assert!(s.floating_button && s.start_with_windows);
        assert_eq!((s.floating_button_x, s.floating_button_y), (120, -40));
        let bad = Settings::from_json(
            r#"{"floating_button_x":999999,"floating_button_y":-999999}"#,
        );
        assert_eq!((bad.floating_button_x, bad.floating_button_y), (-1, -1));
    }

    #[test]
    fn invalid_values_fall_back() {
        let s = Settings::from_json(
            r#"{"default_language":"xx","translator_default":"on","theme":"pink","auto_update":false}"#,
        );
        assert_eq!(s.default_language, "auto");
        assert_eq!(s.translator_default, "off");
        assert_eq!(s.theme, "light");
        assert!(!s.auto_update);
    }

    #[test]
    fn corrupt_json_defaults() {
        assert_eq!(Settings::from_json("not json"), Settings::default());
        assert_eq!(Settings::from_json("[1,2]"), Settings::default());
    }

    #[test]
    fn roundtrip_file() {
        let dir = std::env::temp_dir().join(format!("kothatype-test-{}", std::process::id()));
        let store = SettingsStore::new(Some(dir.join("settings.json")));
        let mut s = Settings::default();
        s.default_language = "bn-BD".to_string();
        s.theme = "dark".to_string();
        assert!(store.save(&s));
        assert_eq!(store.load(), s);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
