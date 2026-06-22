mod config;
mod fps;
mod hotkey;
mod overlay;

use overlay::OverlayApp;

/// Entry point for FrameHUD.
///
/// Configures an eframe native window that is:
/// - Transparent (no opaque background)
/// - Borderless / decoration-free
/// - Always on top of other windows
/// - Click-through (mouse events pass through to the window below)
/// - Hidden from the taskbar
/// - Non-resizable (dimensions are controlled via config scale)
///
/// The actual overlay content is rendered by `OverlayApp::update()`.
fn main() -> eframe::Result {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([220.0_f32, 130.0_f32])
            .with_decorations(false)
            .with_transparent(true)
            .with_always_on_top()
            .with_mouse_passthrough(true)
            .with_taskbar(false)
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "FrameHUD",
        options,
        Box::new(|cc| Ok(Box::new(OverlayApp::new(cc)))),
    )
}
