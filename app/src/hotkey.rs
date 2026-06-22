use global_hotkey::{
    hotkey::{Code, HotKey},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};

// ---------------------------------------------------------------------------
// Key parser — pure, testable without OS interaction
// ---------------------------------------------------------------------------

/// Converts a key name (from config, case-insensitive) to a `global_hotkey`
/// `Code`. Supports F1–F12 and A–Z. Returns `None` for unrecognized names
/// so the caller can fall back to [`DEFAULT_HOTKEY`] without panicking.
///
/// This is a pure function with no side-effects so it can be tested exhaustively.
pub fn parse_key_code(name: &str) -> Option<Code> {
    match name.trim().to_ascii_uppercase().as_str() {
        "F1" => Some(Code::F1),
        "F2" => Some(Code::F2),
        "F3" => Some(Code::F3),
        "F4" => Some(Code::F4),
        "F5" => Some(Code::F5),
        "F6" => Some(Code::F6),
        "F7" => Some(Code::F7),
        "F8" => Some(Code::F8),
        "F9" => Some(Code::F9),
        "F10" => Some(Code::F10),
        "F11" => Some(Code::F11),
        "F12" => Some(Code::F12),
        "A" => Some(Code::KeyA),
        "B" => Some(Code::KeyB),
        "C" => Some(Code::KeyC),
        "D" => Some(Code::KeyD),
        "E" => Some(Code::KeyE),
        "F" => Some(Code::KeyF),
        "G" => Some(Code::KeyG),
        "H" => Some(Code::KeyH),
        "I" => Some(Code::KeyI),
        "J" => Some(Code::KeyJ),
        "K" => Some(Code::KeyK),
        "L" => Some(Code::KeyL),
        "M" => Some(Code::KeyM),
        "N" => Some(Code::KeyN),
        "O" => Some(Code::KeyO),
        "P" => Some(Code::KeyP),
        "Q" => Some(Code::KeyQ),
        "R" => Some(Code::KeyR),
        "S" => Some(Code::KeyS),
        "T" => Some(Code::KeyT),
        "U" => Some(Code::KeyU),
        "V" => Some(Code::KeyV),
        "W" => Some(Code::KeyW),
        "X" => Some(Code::KeyX),
        "Y" => Some(Code::KeyY),
        "Z" => Some(Code::KeyZ),
        _ => None,
    }
}

/// Fallback key used when the configured hotkey name is not recognized by
/// [`parse_key_code`]. F9 is chosen because it is rarely bound by other apps
/// and is therefore unlikely to conflict on a typical Windows gaming setup.
const DEFAULT_HOTKEY: Code = Code::F9;

// ---------------------------------------------------------------------------
// HotkeyToggle — OS-level hotkey manager wrapper
// ---------------------------------------------------------------------------

/// Registers a global system hotkey and lets callers poll whether it was
/// activated.
///
/// Keeps the [`GlobalHotKeyManager`] alive for the lifetime of this struct —
/// dropping it deregisters the hotkey with the OS.
///
/// # Degraded mode
/// Construction can fail (e.g. the key is already bound by another process).
/// Use [`HotkeyToggle::new`] which returns a `Result`; the caller in
/// [`crate::overlay::renderer::OverlayApp`] stores `Option<HotkeyToggle>` and
/// logs a warning instead of panicking.
pub struct HotkeyToggle {
    /// Keeps the manager alive. Dropping it would unregister all hotkeys.
    _manager: GlobalHotKeyManager,
    /// The unique ID assigned to our registered hotkey by global-hotkey.
    hotkey_id: u32,
}

impl HotkeyToggle {
    /// Creates the OS hotkey manager and registers the key named by `key_name`.
    ///
    /// If `key_name` is not recognized by [`parse_key_code`], falls back to
    /// [`DEFAULT_HOTKEY`]. Returns `Err` if the OS rejects registration (e.g.
    /// the key is already claimed by another app). Callers **must not panic**
    /// on error — store `None` and warn instead.
    ///
    /// No modifier keys are required (bare key press toggles the overlay).
    pub fn new(key_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let manager = GlobalHotKeyManager::new()?;
        let code = parse_key_code(key_name).unwrap_or(DEFAULT_HOTKEY);
        let hotkey = HotKey::new(None, code); // None = no modifier required
        let hotkey_id = hotkey.id();
        manager.register(hotkey)?;
        Ok(Self {
            _manager: manager,
            hotkey_id,
        })
    }

    /// Drains all pending hotkey events from the global channel and returns
    /// `true` if **our** hotkey was pressed since the last call.
    ///
    /// Call once per frame in [`eframe::App::update`]. Events from other
    /// registered hotkeys (if any) are observed and discarded safely.
    pub fn was_toggled(&self) -> bool {
        let mut toggled = false;
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.id == self.hotkey_id && event.state == HotKeyState::Pressed {
                toggled = true;
            }
        }
        toggled
    }
}

// ---------------------------------------------------------------------------
// Tests — pure parser only (HotkeyToggle requires OS; tested via cargo build)
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// F9 (upper and lower case) must parse to Code::F9.
    #[test]
    fn parse_f9() {
        assert_eq!(parse_key_code("F9"), Some(Code::F9), "uppercase F9");
        assert_eq!(parse_key_code("f9"), Some(Code::F9), "lowercase f9 is case-insensitive");
    }

    /// Single ASCII letter must map to the corresponding Code::Key* variant.
    #[test]
    fn parse_letter() {
        assert_eq!(parse_key_code("a"), Some(Code::KeyA), "lowercase 'a' → KeyA");
        assert_eq!(parse_key_code("A"), Some(Code::KeyA), "uppercase 'A' → KeyA");
        assert_eq!(parse_key_code("z"), Some(Code::KeyZ), "lowercase 'z' → KeyZ");
    }

    /// Leading/trailing whitespace must be trimmed before matching.
    #[test]
    fn parse_trims_whitespace() {
        assert_eq!(parse_key_code("  F1  "), Some(Code::F1), "whitespace around F1");
        assert_eq!(parse_key_code("  a  "), Some(Code::KeyA), "whitespace around a");
    }

    /// Unrecognized names and empty strings must yield None (no panic).
    #[test]
    fn parse_unknown_is_none() {
        assert_eq!(parse_key_code("FOO"), None, "unknown name → None");
        assert_eq!(parse_key_code(""), None, "empty string → None");
        assert_eq!(parse_key_code("   "), None, "whitespace-only → None");
    }
}
