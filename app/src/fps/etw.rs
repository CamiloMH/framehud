//! ETW-based frame source — the real per-process present rate (game FPS).
//!
//! Windows records every Direct3D `Present` in Event Tracing for Windows (ETW)
//! via the `Microsoft-Windows-DXGI` provider. By subscribing to those events
//! and filtering to the foreground window's process, FrameHUD reports the
//! focused game's **actual** frame rate — without injecting into the game, so
//! it is safe with anti-cheat. This is the same mechanism Intel PresentMon uses.
//!
//! **Requires administrator privileges** (the graphics ETW providers need
//! elevation). When the session cannot start, the caller falls back to the
//! clock source. The ETW consumer runs on its own thread spawned by ferrisetw;
//! `poll()` reads the latest frame time for the current foreground process.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ferrisetw::provider::Provider;
use ferrisetw::schema_locator::SchemaLocator;
use ferrisetw::trace::UserTrace;
use ferrisetw::EventRecord;

use super::collector::FrameSource;

/// `Microsoft-Windows-DXGI` provider GUID.
const DXGI_PROVIDER_GUID: &str = "ca11c036-0102-4a2d-a6ad-f03cfed5d3c9";

/// DXGI `PresentStart` event id — emitted once per `Present()` call, i.e. once
/// per rendered frame the application hands to the compositor/display.
const EVENT_PRESENT_START: u16 = 42;

/// Real-time ETW session name. A killed process (Ctrl+C) does not run `Drop`,
/// so the named session can linger in the OS and make the next start fail with
/// `ALREADY_EXISTS`; [`stop_stale_session`] clears it before starting.
const SESSION_NAME: &str = "FrameHUD-DXGI";

/// ETW event timestamps are in 100-nanosecond units (FILETIME-like), so one
/// millisecond is 10_000 ticks. Pure so it can be unit-tested.
fn ticks_to_ms(delta_ticks: i64) -> f32 {
    delta_ticks as f32 / 10_000.0
}

/// Lower bound of a plausible game frame time: 1 ms (a 1000 fps ceiling).
/// Sub-millisecond present-to-present deltas occur in bursts at level load and
/// would spike the counter to absurd values (e.g. 9999), so they are dropped.
const MIN_FRAME_TICKS: i64 = 10_000;

/// Upper bound of a plausible game frame time: 1000 ms (a 1 fps floor). Larger
/// gaps mean the game was alt-tabbed away or paused, not a real slow frame.
const MAX_FRAME_TICKS: i64 = 10_000_000;

/// Whether a raw present-to-present delta (100 ns ticks) is a plausible game
/// frame time. Used to reject startup bursts and alt-tab gaps that would
/// otherwise dirty the min / max / 1 % low statistics. Pure for testing.
fn is_plausible_frame(delta_ticks: i64) -> bool {
    (MIN_FRAME_TICKS..=MAX_FRAME_TICKS).contains(&delta_ticks)
}

/// Grace period after a game gains focus before its frames are reported. The
/// first couple of seconds (level load, shader compilation, present bursts)
/// produce erratic frame times that would pollute the statistics, so they are
/// skipped entirely.
const FOCUS_WARMUP: Duration = Duration::from_secs(2);

/// Per-process present tracking shared between the ETW callback thread and `poll`.
#[derive(Default)]
struct ProcPresent {
    /// Raw ETW timestamp of the previous present for this process.
    last_ts: i64,
    /// Last computed frame time (ms) between two presents.
    frame_ms: f32,
    /// Increments on every new present, so `poll` can detect a fresh frame.
    seq: u64,
}

/// Shared map: process id → its latest present timing.
type Shared = Arc<Mutex<HashMap<u32, ProcPresent>>>;

/// Frame source backed by the DXGI present ETW provider.
pub struct EtwFrameSource {
    /// Kept alive for the lifetime of the source — dropping it stops the
    /// ETW session and its background thread.
    _trace: UserTrace,
    shared: Shared,
    /// `seq` of the last present this source returned, to avoid duplicates.
    last_seq: u64,
    /// Foreground PID observed on the previous `poll`, to reset on focus change.
    last_pid: u32,
    /// When the current foreground game gained focus — frames are withheld
    /// until [`FOCUS_WARMUP`] has elapsed since then.
    focus_since: Instant,
}

impl EtwFrameSource {
    /// Starts the ETW session and its background processing thread.
    ///
    /// Returns `Err` if the session cannot start — most commonly because the
    /// process is not elevated (ETW graphics providers require administrator
    /// rights). The caller should fall back to a clock source in that case.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Clear any session left behind by a previously killed instance so the
        // start below doesn't fail with ALREADY_EXISTS.
        stop_stale_session(SESSION_NAME);

        let shared: Shared = Arc::new(Mutex::new(HashMap::new()));
        let cb_shared = shared.clone();

        let provider = Provider::by_guid(DXGI_PROVIDER_GUID)
            .add_callback(move |record: &EventRecord, _schema: &SchemaLocator| {
                if record.event_id() != EVENT_PRESENT_START {
                    return;
                }
                let pid = record.process_id();
                let ts = record.raw_timestamp();
                if let Ok(mut map) = cb_shared.lock() {
                    let entry = map.entry(pid).or_default();
                    if entry.last_ts != 0 {
                        let dt = ts - entry.last_ts;
                        // Only record plausible frames; drop startup bursts and
                        // alt-tab gaps so they never enter the statistics.
                        if is_plausible_frame(dt) {
                            entry.frame_ms = ticks_to_ms(dt);
                            entry.seq = entry.seq.wrapping_add(1);
                        }
                    }
                    entry.last_ts = ts;
                }
            })
            .build();

        let trace = UserTrace::new()
            .named(SESSION_NAME.to_string())
            .enable(provider)
            .start_and_process()
            .map_err(|e| format!("ETW trace failed to start: {e:?}"))?;

        Ok(Self {
            _trace: trace,
            shared,
            last_seq: 0,
            last_pid: 0,
            focus_since: Instant::now(),
        })
    }
}

impl FrameSource for EtwFrameSource {
    /// Returns the foreground game's most recent *new* frame time, or `None`
    /// when no new present has arrived for it since the last call (or focus
    /// just changed, to avoid emitting a stale cross-process delta).
    fn poll(&mut self) -> Option<f32> {
        let pid = foreground_pid()?;
        let map = self.shared.lock().ok()?;
        let entry = map.get(&pid)?;

        // Focus changed to a different process: restart the warm-up and baseline
        // so we never emit a stale cross-process delta.
        if pid != self.last_pid {
            self.last_pid = pid;
            self.last_seq = entry.seq;
            self.focus_since = Instant::now();
            return None;
        }

        // During the warm-up, keep the baseline current but report nothing, so
        // the load-time burst never reaches the statistics.
        if self.focus_since.elapsed() < FOCUS_WARMUP {
            self.last_seq = entry.seq;
            return None;
        }

        if entry.seq != self.last_seq {
            self.last_seq = entry.seq;
            return Some(entry.frame_ms);
        }
        None
    }
}

/// Stops any lingering real-time ETW session named `name`, ignoring errors
/// (e.g. when no such session exists). Used to recover from a previous instance
/// that was killed without running `Drop` and left the session registered.
fn stop_stale_session(name: &str) {
    use std::mem::size_of;
    use windows::core::PCWSTR;
    use windows::Win32::System::Diagnostics::Etw::{
        ControlTraceW, CONTROLTRACE_HANDLE, EVENT_TRACE_CONTROL_STOP, EVENT_TRACE_PROPERTIES,
    };

    // Null-terminated wide session name.
    let wide: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    // The properties buffer must leave room after the struct for the session
    // name (and a log-file name); ControlTraceW writes the name there.
    let header = size_of::<EVENT_TRACE_PROPERTIES>();
    let total = header + wide.len() * 2 + 2;
    let mut buf = vec![0u8; total];

    // SAFETY: `buf` is at least `total` bytes; we set the required header fields
    // before the call and pass a name we own. Errors are intentionally ignored.
    unsafe {
        let props = buf.as_mut_ptr() as *mut EVENT_TRACE_PROPERTIES;
        (*props).Wnode.BufferSize = total as u32;
        (*props).LoggerNameOffset = header as u32;
        let _ = ControlTraceW(
            CONTROLTRACE_HANDLE::default(),
            PCWSTR(wide.as_ptr()),
            props,
            EVENT_TRACE_CONTROL_STOP,
        );
    }
}

/// Returns the process id that owns the current foreground window, or `None`.
///
/// The focused window is the game the user is playing; the overlay itself is
/// click-through and does not take focus, so this reliably targets the game.
fn foreground_pid() -> Option<u32> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        (pid != 0).then_some(pid)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_to_ms_converts_100ns_units() {
        // 166_667 ticks of 100 ns ≈ 16.6667 ms (≈ 60 fps).
        let ms = ticks_to_ms(166_667);
        assert!((ms - 16.6667).abs() < 0.01, "expected ≈16.67 ms, got {ms}");
        // 333_333 ticks ≈ 33.33 ms (≈ 30 fps).
        assert!((ticks_to_ms(333_333) - 33.3333).abs() < 0.01);
        assert_eq!(ticks_to_ms(0), 0.0);
    }

    #[test]
    fn rejects_implausible_frames() {
        // Sub-millisecond burst (the 9999-fps startup spike) → rejected.
        assert!(!is_plausible_frame(5_000), "0.5 ms (2000 fps) must be rejected");
        // Multi-second alt-tab gap → rejected.
        assert!(!is_plausible_frame(50_000_000), "5 s gap must be rejected");
        // Normal game frames are accepted.
        assert!(is_plausible_frame(166_667), "16.6 ms (60 fps) accepted");
        assert!(is_plausible_frame(333_333), "33.3 ms (30 fps) accepted");
        assert!(is_plausible_frame(41_667), "4.17 ms (240 fps) accepted");
    }
}
