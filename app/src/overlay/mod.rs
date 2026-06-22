/// Overlay rendering subsystem.
///
/// `window` provides the pure `compute_window_position` helper (testable without
/// a display) and `renderer` contains the `eframe::App` implementation plus the
/// `fps_tier` colour classifier.  Both sub-modules expose their own unit tests.
pub mod renderer;
pub mod window;

/// Re-export the app struct so `main.rs` can write `use overlay::OverlayApp`.
pub use renderer::OverlayApp;
