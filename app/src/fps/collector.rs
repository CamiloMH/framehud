/// Frame-time source abstraction and platform implementations.
///
/// The `FrameSource` trait decouples the measurement mechanism from the ring
/// buffer and stats calculation. Today two implementations exist:
///
/// - `ClockFrameSource` — monotonic-clock delta between `poll()` calls. Works
///   on every platform and serves as the overlay's own vsync proxy (the overlay
///   renders at vsync, so its inter-frame duration mirrors the display cadence).
/// - `DwmFrameSource` (Windows-only) — reads `DWM_TIMING_INFO.qpcFrameComplete`
///   via `DwmGetCompositionTimingInfo`. This reflects the *compositor's*
///   frame completion cadence, a better proxy for what the user actually sees
///   in windowed / borderless-fullscreen titles.
///
/// **Honest limitation:** neither source captures the game's internal GPU render
/// rate when running fullscreen-exclusive. A future hook-based `FrameSource`
/// could tap into DXGI `Present` calls without touching `history` or `stats`.
use std::time::Instant;

// ---------------------------------------------------------------------------
// Trait
// ---------------------------------------------------------------------------

/// Produces frame times on demand.
///
/// Each call to `poll()` returns the elapsed time (ms) since the previous
/// frame, or `None` if no new frame is available (first call, same timestamp,
/// or a platform error).
pub trait FrameSource {
    /// Returns the most recent frame time in milliseconds, or `None`.
    fn poll(&mut self) -> Option<f32>;
}

// ---------------------------------------------------------------------------
// ClockFrameSource — monotonic clock fallback / overlay vsync proxy
// ---------------------------------------------------------------------------

/// Measures frame time by differencing the monotonic clock between successive
/// `poll()` calls.
///
/// The inner `tick()` method separates pure timestamp arithmetic from clock
/// reading, enabling deterministic unit tests without sleeping or mocking
/// `Instant`.
pub struct ClockFrameSource {
    /// Last observed elapsed time (ms from `origin`), or `None` on the first call.
    last_ms: Option<f64>,
    /// Fixed reference point established at construction to keep `elapsed()` small.
    origin: Instant,
}

impl ClockFrameSource {
    /// Creates a new clock source. The first `poll()` returns `None` (no baseline yet).
    pub fn new() -> Self {
        Self {
            last_ms: None,
            origin: Instant::now(),
        }
    }

    /// Pure-logic core: given an absolute timestamp `now_ms`, computes the delta
    /// since the last recorded timestamp and returns it as `Option<f32>`.
    ///
    /// Returns `None` on the first call (no prior baseline) and for any
    /// non-positive delta (clock did not advance, or was called with the same
    /// timestamp twice).
    ///
    /// This method is intentionally private and tested directly to avoid
    /// relying on real wall-clock timing in tests.
    fn tick(&mut self, now_ms: f64) -> Option<f32> {
        let delta = self.last_ms.map(|prev| (now_ms - prev) as f32);
        self.last_ms = Some(now_ms);
        delta.filter(|d| *d > 0.0)
    }
}

impl Default for ClockFrameSource {
    fn default() -> Self {
        Self::new()
    }
}

impl FrameSource for ClockFrameSource {
    fn poll(&mut self) -> Option<f32> {
        let now_ms = self.origin.elapsed().as_secs_f64() * 1000.0;
        self.tick(now_ms)
    }
}

// ---------------------------------------------------------------------------
// DwmFrameSource — Windows DWM composition timing (Windows-only)
// ---------------------------------------------------------------------------

/// Reads the Desktop Window Manager's `qpcFrameComplete` counter to measure
/// the cadence at which the compositor finishes compositing each frame.
///
/// This is a better signal than the overlay's own clock in windowed and
/// borderless-fullscreen scenarios because DWM sees every composition event
/// regardless of which window is in front.
///
/// **Limitation:** DWM composition timing is not available in fullscreen-
/// exclusive mode and may fail (`DwmGetCompositionTimingInfo` returns an error).
/// `poll()` returns `None` on any error so callers degrade gracefully to the
/// clock source.
#[cfg(windows)]
#[allow(dead_code)] // Retenido para un futuro enfoque por-ventana/hook; ver default_source.
pub struct DwmFrameSource {
    /// The `qpcFrameComplete` value from the previous successful poll.
    last_qpc: Option<u64>,
    /// `QueryPerformanceFrequency` — ticks per second. Set once at construction.
    qpc_freq: i64,
}

#[cfg(windows)]
#[allow(dead_code)] // Retenido para un futuro enfoque por-ventana/hook; ver default_source.
impl DwmFrameSource {
    /// Initialises the DWM source and queries `QueryPerformanceFrequency`.
    ///
    /// Panics if `QueryPerformanceFrequency` fails (this would be catastrophic
    /// on any modern Windows system).
    pub fn new() -> Self {
        use windows::Win32::System::Performance::QueryPerformanceFrequency;
        let mut freq = 0i64;
        // SAFETY: `freq` is a valid pointer and QPF never fails on Win Vista+.
        unsafe { QueryPerformanceFrequency(&mut freq).expect("QueryPerformanceFrequency failed") };
        Self {
            last_qpc: None,
            qpc_freq: freq,
        }
    }
}

#[cfg(windows)]
impl Default for DwmFrameSource {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
impl FrameSource for DwmFrameSource {
    /// Returns the frame time (ms) between the last two DWM composition events.
    ///
    /// Passes `HWND(0)` (null) to `DwmGetCompositionTimingInfo` so the call
    /// returns timing for the entire desktop compositor rather than a single
    /// window.
    ///
    /// Returns `None` when:
    /// - this is the first call (no previous QPC counter to diff against),
    /// - `DwmGetCompositionTimingInfo` returns an error (DWM disabled,
    ///   fullscreen-exclusive mode, etc.), or
    /// - the QPC counter did not advance (duplicate composition event).
    fn poll(&mut self) -> Option<f32> {
        use std::mem;
        use windows::Win32::Foundation::HWND;
        use windows::Win32::Graphics::Dwm::{DwmGetCompositionTimingInfo, DWM_TIMING_INFO};

        let mut info = DWM_TIMING_INFO {
            cbSize: mem::size_of::<DWM_TIMING_INFO>() as u32,
            ..Default::default()
        };

        // SAFETY: `info` is properly initialised with cbSize; the pointer is valid.
        let result =
            unsafe { DwmGetCompositionTimingInfo(HWND(std::ptr::null_mut()), &mut info) };

        if result.is_err() {
            return None;
        }

        let current_qpc = info.qpcFrameComplete;
        let prev_qpc = self.last_qpc.replace(current_qpc)?;

        if current_qpc <= prev_qpc {
            return None;
        }

        let delta_ticks = (current_qpc - prev_qpc) as f64;
        let frame_ms = delta_ticks / self.qpc_freq as f64 * 1000.0;
        Some(frame_ms as f32)
    }
}

// ---------------------------------------------------------------------------
// Factory
// ---------------------------------------------------------------------------

/// Returns the best available `FrameSource` for the current platform.
///
/// On Windows it first tries [`crate::fps::etw::EtwFrameSource`], which reads
/// the focused game's **real** present rate from the DXGI ETW provider (no
/// injection). That requires administrator rights; if the ETW session cannot
/// start, it falls back to `ClockFrameSource` — the overlay's own vsync-synced
/// cadence, which reflects the display refresh rate rather than the game's
/// internal frame rate (`DwmFrameSource` is retained but unused; see its docs).
pub fn default_source() -> Box<dyn FrameSource> {
    #[cfg(windows)]
    {
        match crate::fps::etw::EtwFrameSource::new() {
            Ok(source) => {
                log::info!("Using ETW DXGI frame source — reporting the focused game's real FPS.");
                return Box::new(source);
            }
            Err(e) => {
                log::warn!(
                    "ETW frame source unavailable ({e}); using clock fallback. \
                     Run FrameHUD as administrator to see the game's real FPS."
                );
            }
        }
    }
    Box::new(ClockFrameSource::new())
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 0.001;

    // 1. clock_first_tick_is_none
    #[test]
    fn clock_first_tick_is_none() {
        let mut src = ClockFrameSource::new();
        assert_eq!(src.tick(100.0), None, "first tick must return None");
    }

    // 2. clock_computes_delta
    #[test]
    fn clock_computes_delta() {
        let mut src = ClockFrameSource::new();
        src.tick(100.0); // establish baseline
        let delta = src.tick(116.0);
        assert!(delta.is_some(), "second tick must return Some");
        let d = delta.unwrap();
        assert!(
            (d - 16.0).abs() < EPSILON,
            "expected delta ≈ 16.0 ms, got {d}"
        );
    }

    // 3. clock_ignores_non_positive_delta
    #[test]
    fn clock_ignores_non_positive_delta() {
        let mut src = ClockFrameSource::new();
        src.tick(100.0); // establish baseline
        // Same timestamp → delta = 0.0 → filtered out
        assert_eq!(
            src.tick(100.0),
            None,
            "zero delta (same timestamp) must return None"
        );
        // Advance baseline was updated to 100.0; test with lower value too
        let mut src2 = ClockFrameSource::new();
        src2.tick(200.0);
        assert_eq!(
            src2.tick(100.0),
            None,
            "negative delta (backwards clock) must return None"
        );
    }
}
