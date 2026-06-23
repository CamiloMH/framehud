use std::time::{Duration, Instant};

use egui::{Color32, Frame, Rect, RichText, Sense, Vec2};

use crate::config::settings::{OverlayPosition, Settings};
use crate::fps::{FpsStats, FrameHistory, FrameSource};
use crate::hotkey::Hotkeys;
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
/// correspond to the unscaled egui coordinate space. `main` multiplies this by
/// the user's `scale` to size the window so content and window grow together.
pub const BASE_WINDOW_SIZE: [f32; 2] = [220.0, 130.0];

/// Converts a mouse-wheel scroll delta (egui points) into a `scale` change while
/// in edit mode. One wheel notch (~50 pts) becomes ≈ 0.12 of scale.
const SCROLL_SCALE_SENSITIVITY: f32 = 1.0 / 400.0;

/// Maximum scale change applied per frame from scrolling, to avoid huge jumps.
const SCROLL_SCALE_MAX_PER_FRAME: f32 = 0.25;

/// Width (in points) of the edge/corner band that triggers a resize drag rather
/// than a move drag in edit mode.
const RESIZE_BAND: f32 = 8.0;

/// Clamp range for the overlay scale (matches `Settings::sanitized`).
const SCALE_MIN: f32 = 0.5;
const SCALE_MAX: f32 = 3.0;

/// Accent color for the edit-mode border and header.
const COLOR_EDIT_ACCENT: Color32 = Color32::from_rgb(74, 222, 128);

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
// SessionStats — whole-session aggregates
// ---------------------------------------------------------------------------

/// A new game session is assumed to start when no frame has arrived for this
/// long (the game lost focus, was closed, or the user alt-tabbed away), so the
/// session aggregates reset and each game's stats stand on their own.
const SESSION_RESET_GAP: Duration = Duration::from_secs(3);

/// Whole-session FPS aggregates: average, minimum and maximum since the current
/// game session began. Unlike the rolling history (last ~2 s), these span the
/// entire session and reset only when a new one starts.
#[derive(Debug, Clone, Copy)]
struct SessionStats {
    frames: u64,
    sum_fps: f64,
    min_fps: f32,
    max_fps: f32,
}

impl SessionStats {
    fn new() -> Self {
        Self {
            frames: 0,
            sum_fps: 0.0,
            min_fps: 0.0,
            max_fps: 0.0,
        }
    }

    /// Clears all aggregates for the start of a new session.
    fn reset(&mut self) {
        *self = Self::new();
    }

    /// Folds one FPS sample into the running average, minimum and maximum.
    /// Non-positive samples are ignored.
    fn record(&mut self, fps: f32) {
        if fps <= 0.0 {
            return;
        }
        if self.frames == 0 {
            self.min_fps = fps;
            self.max_fps = fps;
        } else {
            self.min_fps = self.min_fps.min(fps);
            self.max_fps = self.max_fps.max(fps);
        }
        self.frames += 1;
        self.sum_fps += fps as f64;
    }

    /// Average FPS over the whole session (0 before any sample).
    fn avg(&self) -> f32 {
        if self.frames == 0 {
            0.0
        } else {
            (self.sum_fps / self.frames as f64) as f32
        }
    }

    fn min(&self) -> f32 {
        self.min_fps
    }

    fn max(&self) -> f32 {
        self.max_fps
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
    /// Global hotkeys (visibility + edit mode). `None` when OS registration
    /// failed — the overlay then runs without hotkeys rather than refusing to
    /// start.
    hotkeys: Option<Hotkeys>,
    /// Frames rendered so far. Used to throttle logging and to defer enabling
    /// click-through until after the first paint.
    frames: u64,
    /// Current click-through state actually applied to the window (`None` until
    /// the first time we set it). Enabling passthrough at window creation makes
    /// the layered window invisible on Windows, so we drive it at runtime and
    /// flip it off while editing so the user can grab the window.
    passthrough_on: Option<bool>,
    /// When `true`, the overlay is in edit mode: click-through is disabled and a
    /// drag/resize chrome is shown so the user can reposition and rescale it.
    edit_mode: bool,
    /// The resize zone locked in at the start of the current edit-mode drag, or
    /// `None` when the drag is a move (interior) or no drag is in progress.
    /// Decided once from the press origin so the gesture stays a resize even as
    /// the pointer leaves the edge band mid-drag.
    active_resize: Option<ResizeZone>,
    /// Whole-session avg / min / max aggregates (vs the rolling history).
    session: SessionStats,
    /// Instant of the last recorded frame, used to detect a session gap and
    /// reset `session` when a new game session begins.
    last_frame_at: Option<Instant>,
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
        // Write a default config on first run so the file exists and the user
        // can edit options like `fps_limit` and `fps_alert_threshold` by hand.
        if !Settings::config_path().exists() {
            if let Err(e) = settings.save() {
                log::warn!("Could not create default config: {e}");
            }
        }
        // Apply the user's scale preference globally so all egui widgets scale.
        cc.egui_ctx.set_zoom_factor(settings.scale);
        // Labels are selectable by default, which shows an I-beam text cursor
        // over every label. The overlay has no editable text, so disable it to
        // keep the cursor a plain arrow (and the move cursor in edit mode).
        cc.egui_ctx
            .style_mut(|s| s.interaction.selectable_labels = false);

        // Register the global hotkeys — degrade gracefully on failure.
        let hotkeys = match Hotkeys::new(&settings.hotkey) {
            Ok(h) => Some(h),
            Err(e) => {
                log::warn!(
                    "Failed to register hotkeys (toggle '{}' + edit F8): {}. Running without hotkeys.",
                    settings.hotkey,
                    e
                );
                None
            }
        };

        log::info!(
            "FrameHUD starting: position={:?} scale={} opacity={} fps_alert={} hotkey={}",
            settings.position,
            settings.scale,
            settings.opacity,
            settings.fps_alert_threshold,
            if hotkeys.is_some() { "registered" } else { "none" },
        );

        Self {
            source: crate::fps::default_source(),
            history: FrameHistory::new(HISTORY_CAPACITY),
            positioned: false,
            visible: true,
            hotkeys,
            settings,
            frames: 0,
            passthrough_on: None,
            edit_mode: false,
            active_resize: None,
            session: SessionStats::new(),
            last_frame_at: None,
        }
    }

    /// Applies the current `settings.scale` to both the egui content zoom and
    /// the window size, so the overlay grows/shrinks proportionally.
    fn apply_scale(&self, ctx: &egui::Context) {
        ctx.set_zoom_factor(self.settings.scale);
        let size = egui::vec2(
            BASE_WINDOW_SIZE[0] * self.settings.scale,
            BASE_WINDOW_SIZE[1] * self.settings.scale,
        );
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
    }

    /// Persists the overlay's current on-screen position and scale to disk.
    ///
    /// Called when the user leaves edit mode. Reads the live window position
    /// from egui's viewport info and stores it as an absolute (`Custom`)
    /// position so the overlay reopens exactly where the user left it.
    fn persist_layout(&mut self, ctx: &egui::Context) {
        if let Some(outer) = ctx.input(|i| i.viewport().outer_rect) {
            self.settings.position = OverlayPosition::Custom;
            self.settings.custom_x = outer.min.x.round() as i32;
            self.settings.custom_y = outer.min.y.round() as i32;
        }
        if let Err(e) = self.settings.save() {
            log::warn!("Failed to save layout to config: {e}");
        }
    }

    /// Shows the settings window (a child viewport) while in edit mode, letting
    /// the user tune the refresh limiter, alert threshold, opacity and the
    /// visible metrics without editing `config.toml` by hand. Changes apply
    /// live and are written to disk when the user leaves edit mode.
    fn show_settings_window(&mut self, ctx: &egui::Context) {
        let settings = &mut self.settings;
        let viewport_id = egui::ViewportId::from_hash_of("framehud-settings");
        let builder = egui::ViewportBuilder::default()
            .with_title("FrameHUD · Ajustes")
            .with_inner_size([320.0, 360.0])
            .with_resizable(false)
            .with_always_on_top();

        ctx.show_viewport_immediate(viewport_id, builder, move |ctx, _class| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.add_space(4.0);
                ui.label(RichText::new("Ajustes de FrameHUD").size(15.0).strong());
                ui.separator();

                ui.add(egui::Slider::new(&mut settings.opacity, 0.1..=1.0).text("Opacidad"));
                ui.add_space(8.0);

                ui.label("Alerta de FPS");
                ui.add(
                    egui::Slider::new(&mut settings.fps_alert_threshold, 0..=300)
                        .text("umbral")
                        .suffix(" fps"),
                );
                ui.small("El número se pone amarillo/rojo bajo este valor. 0 = sin alerta.");
                ui.add_space(8.0);

                ui.label("Limitador de refresco");
                ui.add(
                    egui::Slider::new(&mut settings.fps_limit, 0..=240)
                        .text("límite")
                        .suffix(" fps"),
                );
                ui.small("Capa el redibujado del overlay para ahorrar energía. 0 = sin límite.");
                ui.add_space(8.0);

                ui.separator();
                ui.checkbox(&mut settings.show_1pct_low, "Mostrar 1% Low / 0.1%");
                ui.checkbox(&mut settings.show_session_stats, "Mostrar Avg / Min / Max");
                ui.checkbox(&mut settings.show_graph, "Mostrar gráfica de frame times");

                ui.add_space(10.0);
                ui.small("Los cambios se guardan al salir del modo edición (F8).");
            });
        });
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
        self.frames += 1;

        // 1. Poll the global hotkeys once and dispatch.
        if let Some(ref hk) = self.hotkeys {
            let ev = hk.poll();
            if ev.toggle_visibility {
                self.visible = !self.visible;
            }
            if ev.toggle_edit {
                self.edit_mode = !self.edit_mode;
                if self.edit_mode {
                    self.visible = true; // always show the overlay while positioning it
                } else {
                    self.persist_layout(ctx); // leaving edit mode → save position + scale
                }
            }
        }

        // 2. Sample a frame time: feed the rolling history and the whole-session
        //    aggregates. A long gap since the last frame means a new game session
        //    (focus lost / game closed), so the session aggregates reset.
        if let Some(ms) = self.source.poll() {
            let now = Instant::now();
            if self
                .last_frame_at
                .is_some_and(|last| now.duration_since(last) > SESSION_RESET_GAP)
            {
                self.session.reset();
            }
            self.last_frame_at = Some(now);
            self.session.record(crate::fps::stats::fps_from_frame_ms(ms));
            self.history.push(ms);
        }

        // 3. Click-through follows edit mode — OFF while editing so the user can
        //    grab and resize the window, ON otherwise so clicks reach the game.
        //    Applied only after the first paint: enabling passthrough at window
        //    creation makes the layered window invisible on Windows.
        if self.frames >= 2 {
            let desired = !self.edit_mode;
            if self.passthrough_on != Some(desired) {
                ctx.send_viewport_cmd(egui::ViewportCommand::MousePassthrough(desired));
                self.passthrough_on = Some(desired);
            }
        }

        // 4. First-frame window positioning using the reported monitor size.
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

        // 5. Draw. Shown when visible, or always while in edit mode.
        if self.visible || self.edit_mode {
            // Current FPS and 1 % lows come from the rolling history; the
            // avg / min / max line shows the whole-session aggregates instead.
            let rolling = self.history.stats();
            let stats = FpsStats {
                avg: self.session.avg(),
                min: self.session.min(),
                max: self.session.max(),
                ..rolling
            };
            let frame_times = self.history.frame_times();
            let edit = self.edit_mode;
            let settings = &self.settings;
            let mut start_drag = false;
            let mut scale_delta = 0.0_f32;
            let mut active_resize = self.active_resize;
            let mut request_close = false;

            egui::CentralPanel::default()
                .frame(Frame::none()) // panel itself is transparent; draw_overlay adds the bg
                .show(ctx, |ui| {
                    if edit {
                        draw_edit_chrome(
                            ui,
                            &mut start_drag,
                            &mut scale_delta,
                            &mut active_resize,
                            &mut request_close,
                        );
                    }
                    draw_overlay(ui, settings, &stats, &frame_times);
                });
            self.active_resize = active_resize;

            // Apply edit-mode intents after the panel closure releases its borrow.
            if request_close {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            if start_drag {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            if scale_delta != 0.0 {
                self.settings.scale = (self.settings.scale + scale_delta).clamp(SCALE_MIN, SCALE_MAX);
                self.apply_scale(ctx);
            }
        }

        // Settings window (child viewport) — only while editing.
        if self.edit_mode {
            self.show_settings_window(ctx);
        }

        // 6. Schedule next repaint via the refresh limiter.
        match repaint_interval(self.settings.fps_limit) {
            Some(interval) => ctx.request_repaint_after(interval),
            None => ctx.request_repaint(),
        }
    }
}

// ---------------------------------------------------------------------------
// draw_edit_chrome — edit-mode controls (move / resize)
// ---------------------------------------------------------------------------

/// An edge or corner of the overlay the pointer is hovering in edit mode.
///
/// Drives the resize cursor and how a drag delta maps to a uniform scale
/// change (so the overlay grows/shrinks proportionally, matching the wheel).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ResizeZone {
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

impl ResizeZone {
    /// The native resize cursor to show for this zone.
    fn cursor(self) -> egui::CursorIcon {
        use egui::CursorIcon as C;
        match self {
            Self::North | Self::South => C::ResizeVertical,
            Self::East | Self::West => C::ResizeHorizontal,
            Self::NorthWest | Self::SouthEast => C::ResizeNwSe,
            Self::NorthEast | Self::SouthWest => C::ResizeNeSw,
        }
    }

    /// Converts a per-frame drag delta into a uniform scale change. Dragging an
    /// edge/corner outward grows the overlay; inward shrinks it. Horizontal
    /// motion is normalised by the base width and vertical by the base height
    /// so both axes feel consistent; corners average the two.
    fn scale_delta(self, delta: Vec2) -> f32 {
        let dx = delta.x / BASE_WINDOW_SIZE[0];
        let dy = delta.y / BASE_WINDOW_SIZE[1];
        match self {
            Self::East => dx,
            Self::West => -dx,
            Self::South => dy,
            Self::North => -dy,
            Self::SouthEast => (dx + dy) * 0.5,
            Self::NorthWest => (-dx - dy) * 0.5,
            Self::NorthEast => (dx - dy) * 0.5,
            Self::SouthWest => (-dx + dy) * 0.5,
        }
    }
}

/// Returns the resize zone the pointer is in, if it is within [`RESIZE_BAND`]
/// of an edge or corner of `rect` (and inside the rect). `None` means the
/// interior, which is treated as a move handle.
fn resize_zone(rect: Rect, p: egui::Pos2) -> Option<ResizeZone> {
    if !rect.contains(p) {
        return None;
    }
    let b = RESIZE_BAND;
    let left = p.x - rect.left() <= b;
    let right = rect.right() - p.x <= b;
    let top = p.y - rect.top() <= b;
    let bottom = rect.bottom() - p.y <= b;
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => ResizeZone::NorthWest,
        (_, true, true, _) => ResizeZone::NorthEast,
        (true, _, _, true) => ResizeZone::SouthWest,
        (_, true, _, true) => ResizeZone::SouthEast,
        (_, true, _, _) => ResizeZone::East,
        (true, _, _, _) => ResizeZone::West,
        (_, _, _, true) => ResizeZone::South,
        (_, _, true, _) => ResizeZone::North,
        _ => return None,
    })
}

/// Draws the edit-mode chrome over the overlay and reports the user's intent.
///
/// - Pointer near an edge/corner → resize cursor; dragging rescales the overlay
///   proportionally (mapped through [`ResizeZone::scale_delta`]).
/// - Pointer in the interior → move cursor; dragging moves the window.
/// - Mouse wheel anywhere → rescale.
///
/// Out-parameters carry intent back to the caller (which holds the borrows
/// needed to send viewport commands / mutate settings):
/// - `start_drag` — the overlay was grabbed to move this frame.
/// - `scale_delta` — accumulated scale change from a resize drag or the wheel.
fn draw_edit_chrome(
    ui: &mut egui::Ui,
    start_drag: &mut bool,
    scale_delta: &mut f32,
    active_resize: &mut Option<ResizeZone>,
    request_close: &mut bool,
) {
    let rect = ui.max_rect();
    let resp = ui.interact(rect, ui.id().with("fh_edit"), Sense::click_and_drag());

    // Decide resize-vs-move ONCE, at the moment the drag starts, from the press
    // origin — not every frame — so the gesture stays a resize even after the
    // pointer leaves the edge band while dragging.
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        *active_resize = origin.and_then(|p| resize_zone(rect, p));
        if active_resize.is_none() {
            *start_drag = true; // interior press → move the window
        }
    }

    // While a resize drag is active, map the drag delta to a proportional scale.
    if let Some(z) = *active_resize {
        if resp.dragged() {
            *scale_delta += z.scale_delta(resp.drag_delta());
        }
    }
    if resp.drag_stopped() {
        *active_resize = None;
    }

    // Cursor: the locked resize zone while dragging, else the zone under the
    // pointer while hovering, else the move cursor.
    let hover_zone = ui
        .input(|i| i.pointer.hover_pos())
        .and_then(|p| resize_zone(rect, p));
    let cursor = active_resize
        .or(hover_zone)
        .map(ResizeZone::cursor)
        .unwrap_or(egui::CursorIcon::Move);
    resp.on_hover_cursor(cursor);

    // Mouse wheel over the overlay also rescales it.
    let scroll = ui.input(|i| i.raw_scroll_delta.y);
    if scroll != 0.0 {
        *scale_delta += (scroll * SCROLL_SCALE_SENSITIVITY)
            .clamp(-SCROLL_SCALE_MAX_PER_FRAME, SCROLL_SCALE_MAX_PER_FRAME);
    }

    // Close button (top-right): a red ✕ that quits FrameHUD. Interacted before
    // taking the painter so the borrow of `ui` is free for `ui.interact`.
    const CLOSE_SIZE: f32 = 16.0;
    let close_rect = Rect::from_min_size(
        egui::pos2(rect.right() - CLOSE_SIZE - 4.0, rect.top() + 4.0),
        Vec2::splat(CLOSE_SIZE),
    );
    let close_resp = ui
        .interact(close_rect, ui.id().with("fh_close"), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    if close_resp.clicked() {
        *request_close = true;
    }
    let close_color = if close_resp.hovered() {
        COLOR_CRITICAL
    } else {
        COLOR_SECONDARY_TEXT
    };

    // Green border, corner grip, and the close ✕ — all painted in one pass.
    let painter = ui.painter();
    painter.rect_stroke(rect.shrink(1.0), PANEL_ROUNDING, egui::Stroke::new(1.5, COLOR_EDIT_ACCENT));
    let grip = egui::Stroke::new(1.5, COLOR_EDIT_ACCENT);
    for off in [4.0_f32, 8.0, 12.0] {
        painter.line_segment(
            [
                egui::pos2(rect.right() - off, rect.bottom() - 3.0),
                egui::pos2(rect.right() - 3.0, rect.bottom() - off),
            ],
            grip,
        );
    }
    let x = egui::Stroke::new(1.6, close_color);
    let pad = 4.5;
    painter.line_segment(
        [close_rect.left_top() + Vec2::splat(pad), close_rect.right_bottom() - Vec2::splat(pad)],
        x,
    );
    painter.line_segment(
        [
            egui::pos2(close_rect.right() - pad, close_rect.top() + pad),
            egui::pos2(close_rect.left() + pad, close_rect.bottom() - pad),
        ],
        x,
    );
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

    // --- SessionStats tests ---

    /// Empty session reports zeros; recording folds avg/min/max correctly.
    #[test]
    fn session_stats_accumulate_avg_min_max() {
        let mut s = SessionStats::new();
        assert_eq!(s.avg(), 0.0);
        assert_eq!(s.min(), 0.0);
        assert_eq!(s.max(), 0.0);

        s.record(60.0);
        s.record(30.0);
        s.record(90.0);
        assert!((s.avg() - 60.0).abs() < 0.001, "avg of 60/30/90 = 60");
        assert_eq!(s.min(), 30.0);
        assert_eq!(s.max(), 90.0);
    }

    /// Non-positive samples are ignored; reset clears the aggregates.
    #[test]
    fn session_stats_ignore_invalid_and_reset() {
        let mut s = SessionStats::new();
        s.record(120.0);
        s.record(0.0); // ignored
        s.record(-5.0); // ignored
        assert_eq!(s.min(), 120.0);
        assert_eq!(s.max(), 120.0);

        s.reset();
        assert_eq!(s.avg(), 0.0);
        assert_eq!(s.min(), 0.0);
    }
}
