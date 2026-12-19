//! Mouse and touchpad settings (speed, natural scrolling, tap to click),
//! kept in ~/.config/karakulak/pointer.json and applied to every device as
//! it appears and whenever Settings changes them.

use serde_json::{Value, json};
use smithay::reexports::input::Device;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Settings {
    /// -1 (slow) to 1 (fast).
    pub speed: f64,
    /// Content follows the fingers, as on phones (touchpads).
    pub natural: bool,
    /// A light tap clicks (touchpads).
    pub tap: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { speed: 0.0, natural: true, tap: true }
    }
}

impl Settings {
    pub fn from_json(value: &Value) -> Self {
        let default = Settings::default();
        Settings {
            speed: value["speed"].as_f64().unwrap_or(default.speed).clamp(-1.0, 1.0),
            natural: value["natural"].as_bool().unwrap_or(default.natural),
            tap: value["tap"].as_bool().unwrap_or(default.tap),
        }
    }

    pub fn to_json(self) -> Value {
        json!({ "speed": self.speed, "natural": self.natural, "tap": self.tap })
    }
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("karakulak/pointer.json"))
}

pub fn load() -> Settings {
    path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .map(|v| Settings::from_json(&v))
        .unwrap_or_default()
}

pub fn save(settings: Settings) {
    let Some(path) = path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = std::fs::write(&path, settings.to_json().to_string()) {
        tracing::warn!("could not save {}: {e}", path.display());
    }
}

/// Applies the settings to one mouse or touchpad; ignored typing on
/// touchpads stays on.
pub fn apply(device: &mut Device, settings: Settings) {
    if device.config_accel_is_available() {
        let _ = device.config_accel_set_speed(settings.speed);
    }
    if device.config_scroll_has_natural_scroll() {
        let _ = device.config_scroll_set_natural_scroll_enabled(settings.natural);
    }
    if device.config_tap_finger_count() > 0 {
        let _ = device.config_tap_set_enabled(settings.tap);
        let _ = device.config_dwt_set_enabled(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_it_writes_and_clamps() {
        let s = Settings { speed: 0.5, natural: false, tap: true };
        assert_eq!(Settings::from_json(&s.to_json()), s);
        assert_eq!(Settings::from_json(&json!({ "speed": 9 })).speed, 1.0);
        assert_eq!(Settings::from_json(&json!({})), Settings::default());
    }
}
