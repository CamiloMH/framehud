use std::time::Duration;

use egui::{Color32, Frame, Rect, RichText, Sense, Vec2};

use crate::config::settings::Settings;
use crate::fps::{FpsStats, FrameHistory, FrameSource};
use crate::hotkey::HotkeyToggle;
use crate::overlay::window::compute_window_position;

// ---------------------------------------------------------------------------
// Named color constants — no magic Color32 literals in draw logic.
// ---------------------------------------------------------------------------

/// FPS counter color when the frame rate is healthy (at or above threshold).
const COLOR_GOOD: Color32 = Color32::from_rgb(74, 222, 128);

/// FPS counter color when the frame rate is in the warning band (80–100% of threshold).
const COLOR_WARNING: Color32 = Color32::from_rgb(250, 204, 21);

/// FPS counter color when the frame rate is critically low (below 80% of threshold).
const COLOR_CRITICAL: Color32 = Color32::from_rgb(248, 113, 113);

/// Muted green used for sparkline bars.
const COLOR_GRAPH_BAR: Color32 = Color32::from_rgb(34, 197, 94);

/// Light grey used for secondary text (1% low, session stats).
const COLOR_SECONDARY_TEXT: Color32 = Color32::from_rgb(180, 180, 180);

// ---------------------------------------------------------------------------
// Named numeric constants
// ---------------------------------------------------------------------------

/// Number of frame times the history ring buffer can hold.
///
/// 120 frames ≈ 2 seconds at 60 fps — enough for the sparkline graph and
/// meaningful percentile computation without excessive memory use.
const HISTORY_CAPACITY: usize = 120;

/// Base width × height of the overlay before applying the user's scale factor.
///
/// eframe scales the *viewport* via `set_zoom_factor`, so these logical pixels
/// correspond to the unscaled egui coordinate space.
const BASE_WINDOW_SIZE: [f32; 2] = [220.0, 130.0];

/// Font size for the main FPS readout.
const FPS_LABEL_SIZE: f32 = 28.0;

/// Font size for secondary metric lines (1% low, session stats).
const SECONDARY_LABEL_SIZE: f32 = 12.0;

/// Height of the sparkline graph area in egui logical pixels.
const GRAPH_HEIGHT: f32 = 28.0;

/// Corner rounding for the overlay background panel.
const PANEL_ROUNDING: f32 = 6.0;

/// Inner padding inside the overlay background panel.
const PANEL_INNER_MARGIN: f32 = 8.0;

// ---------------------------------------------------------------------------
// repaint_interval — pure helper, testable without OS
// ---------------------------------------------------------------------------

/// Converts an fps-limit setting into the egui repaint interval.
///
/// - `fps_limit == 0` → `None` (free repaint, synced to vsync via eframe).
/// - `fps_limit > 0` → `Some(1 / fps_limit)` seconds between repaints.
///
/// **Important:** this caps the OVERLAY'S OWN redraw rate — how many times per
/// second the HUD numbers refresh on screen — and saves CPU/GPU power when the
/// overlay does not need to update faster than the limit. It does **not** affect
/// the game's frame rate, which cannot be controlled from an overlay process
/// without code injection.
pub fn repaint_interval(fps_limit: u32) -> Option<Duration> {
    if fps_limit == 0 {
        None
    } else {
        Some(Duration::from_secs_f32(1.0 / fps_limit as f32))
    }
}

// ---------------------------------------------------------------------------
// FpsTier — pure domain type
// ---------------------------------------------------------------------------

/// Classifies the current FPS relative to the user's alert threshold.
///
/// Used to choose the color of the FPS readout without embedding numeric
/// comparisons inside the drawing code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FpsTier {
    /// FPS is at or above the configured threshold — everything is fine.
    Good,
    /// FPS is between 80 % and 100 % of the threshold — mild warning.
    Warning,
    /// FPS is below 80 % of the threshold — performance is severely degraded.
    Critical,
}

/// Classifies `fps` into a `FpsTier` based on `threshold`.
///
/// When `threshold == 0` the alert feature is disabled and `Good` is always
/// returned. This is a pure function with no side effects so it can be
/// exercised exhaustively in tests.
///
/// # Arguments
/// * `fps`       — current frames per second to evaluate.
/// * `threshold` — alert threshold in fps; `0` disables the alert.
pub fn fps_tier(fps: f32, threshold: u32) -> FpsTier {
    if threshold == 0 {
        return FpsTier::Good;
    }
    let t = threshold as f32;
    if fps >= t {
        FpsTier::Good
    } else if fps >= t * 0.8 {
        FpsTier::Warning
    } else {
        FpsTier::Critical
    }
}

// ---------------------------------------------------------------------------
// OverlayApp — eframe::App implementation
// ---------------------------------------------------------------------------

/// The main eframe application: a transparent, always-on-top, click-through
/// window that renders live FPS metrics using egui.
///
/// `OverlayApp` owns the frame-time source and history ring buffer. On each
/// `update()` call it samples a new frame time, recomputes statistics, and
/// redraws the overlay. Window positioning is deferred until the first frame
/// so that the actual monitor size is available from egui's viewport info.
pub struct OverlayApp {
    /// Loaded (and sanitized) user configuration.
    settings: Settings,
    /// Platform frame-time source (DWM on Windows, monotonic clock elsewhere).
    source: Box<dyn FrameSource>,
    /// Rolling frame-time history for stats and the sparkline.
    history: FrameHistory,
    /// Set to `true` after the window has been repositioned on the first frame.
    positioned: bool,
    /// Whether the overlay is currently visible. `false` hides the panel but
    /// keeps the update loop running so hotkey events are still processed.
    pub visible: bool,
    /// Global hotkey that toggles `visible`. `None` when OS registration failed
    /// (e.g. the key was already bound by another process) — the overlay then
    /// runs without a hotkey rather than refusing to start.
    hotkey: Option<HotkeyToggle>,
}

impl OverlayApp {
    /// Creates the overlay app from the eframe creation context.
    ///
    /// Loads settings from disk (falling back to defaults on any error),
    /// applies the user's zoom factor to the egui context, initialises
    /// the frame-time source and history buffer, and registers the global
    /// hotkey. If hotkey registration fails (e.g. already claimed by another
    /// app), a warning is logged and the overlay runs without hotkey support
    /// rather than refusing to start.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = Settings::load().sanitized();
        // Apply the user's scale preference globally so all egui widgets scale.
        cc.egui_ctx.set_zoom_factor(settings.scale);

        // Register the global hotkey — degrade gracefully on failure.
        let hotkey = match HotkeyToggle::new(&settings.hotkey) {
            Ok(h) => Some(h),
            Err(e) => {
                log::warn!(
                    "Failed to register hotkey '{}': {}. Running without hotkey support.",
                    settings.hotkey,
                    e
                );
                None
            }
        };

        Self {
            source: crate::fps::default_source(),
            history: FrameHistory::new(HISTORY_CAPACITY),
            positioned: false,
            visible: true,
            hotkey,
            settings,
        }
    }
}

impl eframe::App for OverlayApp {
    /// Returns a fully transparent clear color so the OS composites the
    /// overlay against whatever is underneath rather than painting a solid
    /// background.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    /// Main render loop called once per display refresh.
    ///
    /// 1. Polls the hotkey toggle and flips `visible` if activated.
    /// 2. Polls the frame-time source and records the sample.
    /// 3. Positions the window on the first frame (requires monitor size from egui).
    /// 4. Draws the FPS overlay panel if `visible` is true.
    /// 5. Schedules the next repaint — either after a fixed interval (fps_limit > 0)
    ///    or immediately (fps_limit == 0, vsync-driven). Note: the interval caps the
    ///    overlay's own redraw rate to save CPU; it does not affect the game's FPS.
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Poll the global hotkey — toggle visibility if it was pressed.
        if let Some(ref hk) = self.hotkey {
            if hk.was_toggled() {
                self.visible = !self.visible;
            }
        }

        // 2. Sample a frame time and push it into the ring buffer.
        if let Some(ms) = self.source.poll() {
            self.history.push(ms);
        }

        // 3. First-frame window positioning using the reported monitor size.
        if !self.positioned {
            if let Some(monitor) = ctx.input(|i| i.viewport().monitor_size) {
                let pos = compute_window_position(
                    self.settings.position,
                    [monitor.x, monitor.y],
                    BASE_WINDOW_SIZE,
                    [
                        self.settings.custom_x as f32,
                        self.settings.custom_y as f32,
                    ],
                );
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
                    pos[0], pos[1],
                )));
                self.positioned = true;
            }
        }

        // 4. Draw the overlay panel (skipped when hidden — hotkey toggled it off).
        if self.visible {
            let stats = self.history.stats();
            let frame_times = self.history.frame_times();
            egui::CentralPanel::default()
                .frame(Frame::none()) // panel itself is transparent; draw_overlay adds the bg
                .show(ctx, |ui| {
                    draw_overlay(ui, &self.settings, &stats, &frame_times);
                });
        }

        // 5. Schedule next repaint via the refresh limiter.
        //    request_repaint_after lets eframe sleep between frames (saves power);
        //    request_repaint asks for the next vsync immediately.
        match repaint_interval(self.settings.fps_limit) {
            Some(interval) => ctx.request_repaint_after(interval),
            None => ctx.request_repaint(),
        }
    }
}

// ---------------------------------------------------------------------------
// draw_overlay — pure drawing helper
// ---------------------------------------------------------------------------

/// Renders all overlay elements into `ui`.
///
/// Draws a semi-transparent rounded background frame and then, inside it:
/// - The main FPS readout coloured by `fps_tier`.
/// - Optionally the 1 % / 0.1 % low metrics.
/// - Optionally session aggregate stats (avg / min / max).
/// - Optionally a sparkline bar chart of recent frame times.
///
/// Color constants and font sizes are named module-level constants — no
/// magic numbers or raw `Color32` literals appear here.
fn draw_overlay(ui: &mut egui::Ui, settings: &Settings, stats: &FpsStats, frame_times: &[f32]) {
    // Build the alpha-blended background based on user opacity setting.
    let bg_alpha = (settings.opacity * 200.0) as u8;
    let background = Color32::from_rgba_unmultiplied(0, 0, 0, bg_alpha);

    Frame::none()
        .fill(background)
        .rounding(PANEL_ROUNDING)
        .inner_margin(PANEL_INNER_MARGIN)
        .show(ui, |ui| {
            // --- Main FPS label ---
            let tier = fps_tier(stats.current, settings.fps_alert_threshold);
            let fps_color = match tier {
                FpsTier::Good => COLOR_GOOD,
                FpsTier::Warning => COLOR_WARNING,
                FpsTier::Critical => COLOR_CRITICAL,
            };
            ui.label(
                RichText::new(format!("FPS: {:.0}", stats.current))
                    .size(FPS_LABEL_SIZE)
                    .strong()
                    .color(fps_color),
            );

            // --- 1 % low / 0.1 % low ---
            if settings.show_1pct_low {
                ui.label(
                    RichText::new(format!(
                        "1% Low: {:.0}   0.1%: {:.0}",
                        stats.low_1pct, stats.low_01pct
                    ))
                    .size(SECONDARY_LABEL_SIZE)
                    .color(COLOR_SECONDARY_TEXT),
                );
            }

            // --- Session aggregates ---
            if settings.show_session_stats {
                ui.label(
                    RichText::new(format!(
                        "Avg {:.0}  Min {:.0}  Max {:.0}",
                        stats.avg, stats.min, stats.max
                    ))
                    .size(SECONDARY_LABEL_SIZE)
                    .color(COLOR_SECONDARY_TEXT),
                );
            }

            // --- Sparkline bar chart ---
            if settings.show_graph && !frame_times.is_empty() {
                draw_sparkline(ui, frame_times);
            }
        });
}

/// Draws a hand-painted bar chart of `frame_times` into `ui`.
///
/// Each bar's height is proportional to its frame time relative to the
/// maximum observed frame time: a taller bar means a *slower* (worse) frame.
/// This convention makes stutter spikes immediately visible as tall bars.
///
/// Uses `ui.painter()` directly — no extra crate dependencies.
fn draw_sparkline(ui: &mut egui::Ui, frame_times: &[f32]) {
    let available_width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(available_width, GRAPH_HEIGHT), Sense::hover());

    let painter = ui.painter();
    let n = frame_times.len();
    if n == 0 {
        return;
    }

    // Find the maximum frame time to normalise bar heights.
    let max_ms = frame_times
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);

    if max_ms <= 0.0 {
        return;
    }

    let bar_width = (rect.width() / n as f32).max(1.0);

    for (i, &ms) in frame_times.iter().enumerate() {
        let normalized = (ms / max_ms).clamp(0.0, 1.0);
        let bar_height = normalized * rect.height();

        let x = rect.left() + i as f32 * bar_width;
        let bar_rect = Rect::from_min_max(
            egui::pos2(x, rect.bottom() - bar_height),
            egui::pos2((x + bar_width - 1.0).max(x + 0.5), rect.bottom()),
        );
        painter.rect_filled(bar_rect, 0.0, COLOR_GRAPH_BAR);
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// fps_tier must return Good when fps equals or exceeds the threshold.
    #[test]
    fn tier_good_at_or_above_threshold() {
        assert_eq!(fps_tier(60.0, 60), FpsTier::Good, "fps == threshold → Good");
        assert_eq!(fps_tier(144.0, 60), FpsTier::Good, "fps > threshold → Good");
    }

    /// fps_tier must return Warning when fps is in [80 % threshold, threshold).
    #[test]
    fn tier_warning_band() {
        // 80 % of 60 = 48.0; values at 50 and 48 are both Warning.
        assert_eq!(fps_tier(50.0, 60), FpsTier::Warning, "fps=50 in [48,60) → Warning");
        assert_eq!(fps_tier(48.0, 60), FpsTier::Warning, "fps=48 == 80% threshold → Warning");
    }

    /// fps_tier must return Critical when fps is below 80 % of the threshold.
    #[test]
    fn tier_critical_below_80pct() {
        // 80 % of 60 = 48.0; 40 < 48 → Critical.
        assert_eq!(fps_tier(40.0, 60), FpsTier::Critical, "fps=40 < 48 → Critical");
    }

    /// When the threshold is 0 (alert disabled), every fps value must be Good.
    #[test]
    fn tier_disabled_threshold_is_good() {
        assert_eq!(fps_tier(10.0, 0), FpsTier::Good, "threshold=0 → always Good");
        assert_eq!(fps_tier(0.0, 0), FpsTier::Good, "threshold=0 with fps=0 → Good");
    }

    // --- repaint_interval tests ---

    /// fps_limit == 0 means free repaint; interval must be None.
    #[test]
    fn repaint_interval_zero_is_none() {
        assert_eq!(repaint_interval(0), None, "fps_limit=0 → None (free repaint)");
    }

    /// fps_limit == 60 must produce an interval of ≈ 16.67 ms.
    #[test]
    fn repaint_interval_60_is_about_16ms() {
        let interval = repaint_interval(60).expect("fps_limit=60 must yield Some");
        let ms = interval.as_secs_f32() * 1000.0;
        assert!(
            (ms - 16.667).abs() < 0.1,
            "expected ≈16.67 ms, got {ms:.3} ms"
        );
    }

    /// fps_limit == 30 must produce an interval of ≈ 33.33 ms.
    #[test]
    fn repaint_interval_30_is_about_33ms() {
        let interval = repaint_interval(30).expect("fps_limit=30 must yield Some");
        let ms = interval.as_secs_f32() * 1000.0;
        assert!(
            (ms - 33.333).abs() < 0.1,
            "expected ≈33.33 ms, got {ms:.3} ms"
        );
    }
}
