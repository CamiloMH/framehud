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

/// Fallback key used when the configured visibility hotkey name is not
/// recognized by [`parse_key_code`]. F9 is rarely bound by other apps.
const DEFAULT_HOTKEY: Code = Code::F9;

/// Default key that toggles edit mode (drag/resize the overlay). F8 sits next
/// to the F9 visibility toggle and is rarely claimed by other apps.
const DEFAULT_EDIT_HOTKEY: Code = Code::F8;

// ---------------------------------------------------------------------------
// Hotkeys — OS-level hotkey manager for the overlay's global shortcuts
// ---------------------------------------------------------------------------

/// Which hotkeys fired during a single [`Hotkeys::poll`] call.
#[derive(Debug, Clone, Copy, Default)]
pub struct HotkeyEvents {
    /// The visibility hotkey (default F9) was pressed.
    pub toggle_visibility: bool,
    /// The edit-mode hotkey (default F8) was pressed.
    pub toggle_edit: bool,
}

/// Registers FrameHUD's global system hotkeys (visibility toggle + edit-mode
/// toggle) and lets the caller poll which fired each frame.
///
/// Keeps the [`GlobalHotKeyManager`] alive for the lifetime of this struct —
/// dropping it deregisters the hotkeys. The global event channel is drained
/// exactly once per [`Hotkeys::poll`] and dispatched by id, so no consumer
/// starves the other.
///
/// # Degraded mode
/// Construction can fail (e.g. a key is already bound by another process).
/// The caller in [`crate::overlay::renderer::OverlayApp`] stores
/// `Option<Hotkeys>` and logs a warning instead of panicking.
pub struct Hotkeys {
    /// Keeps the manager alive. Dropping it would unregister all hotkeys.
    _manager: GlobalHotKeyManager,
    /// ID of the visibility-toggle hotkey.
    visibility_id: u32,
    /// ID of the edit-mode-toggle hotkey.
    edit_id: u32,
}

impl Hotkeys {
    /// Registers the visibility hotkey named by `toggle_key_name` (falling back
    /// to [`DEFAULT_HOTKEY`]) plus the edit-mode hotkey [`DEFAULT_EDIT_HOTKEY`].
    ///
    /// Returns `Err` if the OS rejects either registration (e.g. the key is
    /// already claimed, or the visibility key collides with the edit key).
    /// Callers **must not panic** on error — store `None` and warn instead.
    pub fn new(toggle_key_name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let manager = GlobalHotKeyManager::new()?;

        let visibility = HotKey::new(None, parse_key_code(toggle_key_name).unwrap_or(DEFAULT_HOTKEY));
        let edit = HotKey::new(None, DEFAULT_EDIT_HOTKEY);
        let visibility_id = visibility.id();
        let edit_id = edit.id();

        manager.register(visibility)?;
        manager.register(edit)?;

        Ok(Self {
            _manager: manager,
            visibility_id,
            edit_id,
        })
    }

    /// Drains all pending hotkey events from the global channel once and reports
    /// which of our hotkeys were pressed. Call once per frame in
    /// [`eframe::App::update`].
    pub fn poll(&self) -> HotkeyEvents {
        let mut events = HotkeyEvents::default();
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }
            if event.id == self.visibility_id {
                events.toggle_visibility = true;
            } else if event.id == self.edit_id {
                events.toggle_edit = true;
            }
        }
        events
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
