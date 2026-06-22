// En release oculta la ventana de consola (cmd negro) para que FrameHUD sea una
// app de ventana pura. En debug se mantiene la consola para ver logs al desarrollar.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod fps;
mod hotkey;
mod overlay;

use overlay::OverlayApp;

/// Entry point for FrameHUD.
///
/// Configures an eframe native window that is transparent, borderless,
/// always-on-top and hidden from the taskbar. The window is sized to the
/// base overlay size times the user's saved `scale`, so content (zoomed to
/// match in `OverlayApp::new`) and window grow together.
///
/// Click-through is applied at runtime (not here) — see `OverlayApp::update`.
/// The window is created resizable so the edit-mode rescale can drive the
/// window size with `ViewportCommand::InnerSize`.
///
/// The actual overlay content is rendered by `OverlayApp::update()`.
fn main() -> eframe::Result {
    env_logger::init();

    // Load settings up front to size the window proportionally to the scale.
    let settings = config::settings::Settings::load().sanitized();
    let base = overlay::renderer::BASE_WINDOW_SIZE;
    let inner = [base[0] * settings.scale, base[1] * settings.scale];

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size(inner)
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_taskbar(false)
            .with_resizable(true),
        // NOTA: mouse_passthrough NO se setea aquí — hacerlo al crear la ventana
        // la vuelve invisible en Windows. Se aplica en runtime en OverlayApp::update.
        ..Default::default()
    };

    eframe::run_native(
        "FrameHUD",
        options,
        Box::new(|cc| Ok(Box::new(OverlayApp::new(cc)))),
    )
}
