use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Describes where the overlay is anchored on screen.
///
/// Using an enum prevents accidental use of raw string literals for domain values
/// and makes exhaustive matching possible when the renderer needs to position the window.
/// Serializes to TOML as kebab-case strings (e.g. `"top-right"`) so human-edited
/// config files remain readable.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum OverlayPosition {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
    /// Absolute pixel coordinates supplied via `custom_x` / `custom_y`.
    Custom,
}

/// Persistent configuration for FrameHUD.
///
/// All fields are optional in the TOML file (`#[serde(default)]`): missing keys
/// are silently filled with `Settings::default()`, which means users can ship a
/// minimal config and still get sensible behaviour after an upgrade that adds
/// new fields.
///
/// After loading from disk, call `sanitized()` to clamp `opacity` and `scale`
/// to their valid ranges in case the user edited the file by hand.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Corner of the screen where the overlay is rendered.  Ignored when
    /// `position` is `OverlayPosition::Custom`.
    pub position: OverlayPosition,

    /// Horizontal pixel offset used only when `position == Custom`.
    pub custom_x: i32,

    /// Vertical pixel offset used only when `position == Custom`.
    pub custom_y: i32,

    /// Background opacity of the overlay panel.  Valid range: `0.1..=1.0`.
    /// Values outside the range are silently clamped by `sanitized()`.
    pub opacity: f32,

    /// Uniform scale multiplier for the entire overlay.  Valid range: `0.5..=3.0`.
    pub scale: f32,

    /// FPS value below which the overlay changes colour to warn the user.
    /// `0` disables the alert entirely.
    pub fps_alert_threshold: u32,

    /// Hard cap passed to the frame-limiter.  `0` means no limit.
    pub fps_limit: u32,

    /// Whether to render the rolling FPS history graph below the counter.
    pub show_graph: bool,

    /// Whether to show the 1 % low FPS metric alongside the average.
    pub show_1pct_low: bool,

    /// Whether to display aggregate min/max/avg statistics for the session.
    pub show_session_stats: bool,

    /// Global hotkey string that toggles overlay visibility.
    /// Parsed by the `global-hotkey` crate; default is `"F9"`.
    pub hotkey: String,
}

impl Default for Settings {
    /// Returns the factory defaults.
    ///
    /// Implemented manually because several fields differ from Rust's zero-value
    /// defaults (e.g. `opacity = 0.85`, `scale = 1.0`, `hotkey = "F9"`).
    fn default() -> Self {
        Self {
            position: OverlayPosition::TopRight,
            custom_x: 0,
            custom_y: 0,
            opacity: 0.85,
            scale: 1.0,
            fps_alert_threshold: 60,
            fps_limit: 0,
            show_graph: true,
            show_1pct_low: true,
            show_session_stats: true,
            hotkey: "F9".to_string(),
        }
    }
}

impl Settings {
    /// Returns the platform-specific path to `config.toml`.
    ///
    /// Windows  → `%APPDATA%\framehud\config.toml`
    /// macOS    → `~/Library/Application Support/framehud/config.toml`
    /// Linux    → `~/.config/framehud/config.toml`
    ///
    /// Falls back to the current working directory when `dirs::config_dir()`
    /// returns `None` (unusual, but possible in headless CI environments).
    pub fn config_path() -> PathBuf {
        let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
        base.join("framehud").join("config.toml")
    }

    /// Loads settings from `config_path()`.
    ///
    /// If the file does not exist, cannot be read, or contains invalid TOML,
    /// `Settings::default()` is returned silently — the overlay should always
    /// start successfully even on first launch or after a corrupt config.
    pub fn load() -> Settings {
        let path = Self::config_path();
        let contents = std::fs::read_to_string(&path).unwrap_or_default();
        parse_or_default(&contents)
    }

    /// Persists the current settings to `config_path()`, creating the parent
    /// directory if it does not yet exist.
    ///
    /// Returns an error on I/O failure (e.g. read-only filesystem) so the
    /// caller can decide whether to surface a warning to the user.
    pub fn save(&self) -> Result<(), Box<dyn std::error::Error>> {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let toml_str = toml::to_string(self)?;
        std::fs::write(&path, toml_str)?;
        Ok(())
    }

    /// Returns a clone of `self` with `opacity` clamped to `0.1..=1.0` and
    /// `scale` clamped to `0.5..=3.0`.
    ///
    /// Call this after `load()` to sanitize configs that were edited by hand
    /// with out-of-range values, preventing rendering glitches.
    pub fn sanitized(&self) -> Settings {
        Settings {
            opacity: self.opacity.clamp(0.1, 1.0),
            scale: self.scale.clamp(0.5, 3.0),
            ..self.clone()
        }
    }
}

/// Parses a TOML string into `Settings`, falling back to `Settings::default()`
/// on any error (empty input, syntax error, type mismatch).
///
/// Extracted as a pure function so tests can exercise the fallback path without
/// touching the filesystem.
fn parse_or_default(contents: &str) -> Settings {
    toml::from_str(contents).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_values_are_correct() {
        let s = Settings::default();
        assert_eq!(s.position, OverlayPosition::TopRight);
        assert!((s.opacity - 0.85).abs() < f32::EPSILON, "opacity should be 0.85, got {}", s.opacity);
        assert!((s.scale - 1.0).abs() < f32::EPSILON, "scale should be 1.0, got {}", s.scale);
        assert_eq!(s.fps_alert_threshold, 60);
        assert_eq!(s.fps_limit, 0);
        assert!(s.show_graph);
        assert_eq!(s.hotkey, "F9");
        assert_eq!(s.custom_x, 0);
        assert_eq!(s.custom_y, 0);
        assert!(s.show_1pct_low);
        assert!(s.show_session_stats);
    }

    #[test]
    fn position_serializes_to_kebab_case() {
        let cases = [
            (OverlayPosition::TopLeft,     "top-left"),
            (OverlayPosition::TopRight,    "top-right"),
            (OverlayPosition::BottomLeft,  "bottom-left"),
            (OverlayPosition::BottomRight, "bottom-right"),
            (OverlayPosition::Custom,      "custom"),
        ];

        for (variant, expected_kebab) in cases {
            let mut s = Settings::default();
            s.position = variant;
            let toml_str = toml::to_string(&s).expect("serialization should succeed");
            let expected_line = format!("position = \"{}\"", expected_kebab);
            assert!(
                toml_str.contains(&expected_line),
                "Expected TOML to contain '{}' for {:?}, got:\n{}",
                expected_line,
                variant,
                toml_str
            );
        }
    }

    #[test]
    fn toml_roundtrip_preserves_values() {
        let original = Settings {
            position: OverlayPosition::BottomLeft,
            custom_x: 100,
            custom_y: 200,
            opacity: 0.6,
            scale: 1.5,
            fps_alert_threshold: 30,
            fps_limit: 120,
            show_graph: false,
            show_1pct_low: false,
            show_session_stats: false,
            hotkey: "F10".to_string(),
        };

        let toml_str = toml::to_string(&original).expect("serialization should succeed");
        let restored: Settings = toml::from_str(&toml_str).expect("deserialization should succeed");

        assert_eq!(restored.position, original.position);
        assert_eq!(restored.custom_x, original.custom_x);
        assert_eq!(restored.custom_y, original.custom_y);
        assert!((restored.opacity - original.opacity).abs() < f32::EPSILON);
        assert!((restored.scale - original.scale).abs() < f32::EPSILON);
        assert_eq!(restored.fps_alert_threshold, original.fps_alert_threshold);
        assert_eq!(restored.fps_limit, original.fps_limit);
        assert_eq!(restored.show_graph, original.show_graph);
        assert_eq!(restored.show_1pct_low, original.show_1pct_low);
        assert_eq!(restored.show_session_stats, original.show_session_stats);
        assert_eq!(restored.hotkey, original.hotkey);
    }

    #[test]
    fn missing_fields_use_defaults() {
        // Only opacity is specified; everything else must fall back to their defaults.
        let partial_toml = r#"opacity = 0.5"#;
        let s: Settings = toml::from_str(partial_toml).expect("partial TOML should deserialize");

        assert!((s.opacity - 0.5).abs() < f32::EPSILON);
        // All other fields must be the defaults.
        let d = Settings::default();
        assert_eq!(s.position, d.position);
        assert_eq!(s.custom_x, d.custom_x);
        assert_eq!(s.custom_y, d.custom_y);
        assert!((s.scale - d.scale).abs() < f32::EPSILON);
        assert_eq!(s.fps_alert_threshold, d.fps_alert_threshold);
        assert_eq!(s.fps_limit, d.fps_limit);
        assert_eq!(s.show_graph, d.show_graph);
        assert_eq!(s.show_1pct_low, d.show_1pct_low);
        assert_eq!(s.show_session_stats, d.show_session_stats);
        assert_eq!(s.hotkey, d.hotkey);
    }

    #[test]
    fn sanitized_clamps_opacity_and_scale() {
        // Values above max should be clamped to max.
        let high = Settings {
            opacity: 5.0,
            scale: 10.0,
            ..Settings::default()
        };
        let clamped = high.sanitized();
        assert!((clamped.opacity - 1.0).abs() < f32::EPSILON, "opacity 5.0 → 1.0, got {}", clamped.opacity);
        assert!((clamped.scale - 3.0).abs() < f32::EPSILON, "scale 10.0 → 3.0, got {}", clamped.scale);

        // Values below min should be clamped to min.
        let low = Settings {
            opacity: 0.0,
            scale: 0.1,
            ..Settings::default()
        };
        let clamped = low.sanitized();
        assert!((clamped.opacity - 0.1).abs() < f32::EPSILON, "opacity 0.0 → 0.1, got {}", clamped.opacity);
        assert!((clamped.scale - 0.5).abs() < f32::EPSILON, "scale 0.1 → 0.5, got {}", clamped.scale);
    }

    #[test]
    fn load_returns_default_when_file_missing() {
        // parse_or_default must return Settings::default() for an empty or invalid TOML string.
        let from_empty = parse_or_default("");
        let from_invalid = parse_or_default("this is not valid toml ===");

        let d = Settings::default();

        assert_eq!(from_empty.position, d.position);
        assert!((from_empty.opacity - d.opacity).abs() < f32::EPSILON);
        assert!((from_empty.scale - d.scale).abs() < f32::EPSILON);
        assert_eq!(from_empty.hotkey, d.hotkey);

        assert_eq!(from_invalid.position, d.position);
        assert!((from_invalid.opacity - d.opacity).abs() < f32::EPSILON);
        assert_eq!(from_invalid.hotkey, d.hotkey);
    }
}
