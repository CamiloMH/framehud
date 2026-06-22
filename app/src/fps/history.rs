/// Ring-buffer accumulator for frame times and derived statistics.
///
/// `FrameHistory` stores the last N frame times (ms) in a fixed-capacity
/// `VecDeque`. When full, the oldest entry is dropped automatically (FIFO),
/// so callers never need to manage eviction. `capacity` is supplied by the
/// caller — there is no magic constant here.
///
/// `stats()` delegates entirely to `crate::fps::stats::*` to avoid duplicating
/// calculation logic (DRY). The renderer reads an `FpsStats` snapshot each frame;
/// the snapshot is cheap to copy (`Copy`) and fully decouples computation from
/// drawing.
///
/// **Honest limitation:** the frame times accumulated here are produced by a
/// `FrameSource` that measures composition-level or overlay-vsync timing, not
/// the game's internal GPU render rate. See `collector` module for details.
use std::collections::VecDeque;

use crate::fps::stats;

/// Immutable snapshot of FPS metrics computed from the frame-time history.
///
/// Created by `FrameHistory::stats()` and consumed by the renderer each frame.
/// All fields are `0.0` when there is no data yet (empty history).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FpsStats {
    /// FPS derived from the most recently recorded frame time.
    pub current: f32,
    /// Average FPS over the entire history window.
    pub avg: f32,
    /// 1% low FPS — average of the slowest 1% of frames. Key stutter indicator.
    pub low_1pct: f32,
    /// 0.1% low FPS — average of the slowest 0.1% of frames. Captures rare spikes.
    pub low_01pct: f32,
    /// Minimum FPS observed (derived from the single longest frame time).
    pub min: f32,
    /// Maximum FPS observed (derived from the single shortest frame time).
    pub max: f32,
}

/// Fixed-capacity circular buffer of frame times (milliseconds).
///
/// Once `capacity` entries are stored, each new `push` evicts the oldest,
/// keeping memory usage constant regardless of session length.
pub struct FrameHistory {
    times_ms: VecDeque<f32>,
    capacity: usize,
}

impl FrameHistory {
    /// Creates a new history buffer that retains up to `capacity` frame times.
    ///
    /// A typical value is 120 frames (≈2 s at 60 Hz). The caller chooses the
    /// window so different UI components can use different resolutions.
    pub fn new(capacity: usize) -> Self {
        Self {
            times_ms: VecDeque::with_capacity(capacity),
            capacity,
        }
    }

    /// Records a frame time in milliseconds.
    ///
    /// Invalid values (`<= 0`, `NaN`, `Inf`) are silently discarded to protect
    /// downstream stats functions from nonsensical inputs. When the buffer is
    /// full the oldest entry is evicted before inserting the new one.
    pub fn push(&mut self, frame_ms: f32) {
        if !frame_ms.is_finite() || frame_ms <= 0.0 {
            return;
        }
        if self.times_ms.len() == self.capacity {
            self.times_ms.pop_front();
        }
        self.times_ms.push_back(frame_ms);
    }

    /// Returns the number of frame times currently stored.
    pub fn len(&self) -> usize {
        self.times_ms.len()
    }

    /// Returns `true` if no frame times have been recorded yet.
    pub fn is_empty(&self) -> bool {
        self.times_ms.is_empty()
    }

    /// The most recent frame time in milliseconds, or `None` if the buffer is empty.
    pub fn latest_ms(&self) -> Option<f32> {
        self.times_ms.back().copied()
    }

    /// Returns all stored frame times in chronological order (oldest → newest).
    ///
    /// Intended for the sparkline graph in the overlay renderer.
    pub fn frame_times(&self) -> Vec<f32> {
        self.times_ms.iter().copied().collect()
    }

    /// Computes a statistics snapshot from the current history.
    ///
    /// Delegates all arithmetic to `crate::fps::stats` functions — no
    /// calculation logic lives here (DRY). Returns an all-zeros `FpsStats`
    /// when the history is empty.
    pub fn stats(&self) -> FpsStats {
        let times = self.frame_times();
        FpsStats {
            current: self
                .latest_ms()
                .map(stats::fps_from_frame_ms)
                .unwrap_or(0.0),
            avg: stats::avg_fps(&times),
            low_1pct: stats::percentile_low_fps(&times, 1.0),
            low_01pct: stats::percentile_low_fps(&times, 0.1),
            min: stats::min_fps(&times),
            max: stats::max_fps(&times),
        }
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 0.01;

    // 1. push_ignores_invalid
    #[test]
    fn push_ignores_invalid() {
        let mut h = FrameHistory::new(10);
        h.push(0.0);
        h.push(-5.0);
        h.push(f32::NAN);
        h.push(f32::INFINITY);
        h.push(f32::NEG_INFINITY);
        assert_eq!(h.len(), 0, "invalid pushes must not increase len");
    }

    // 2. ring_buffer_drops_oldest
    #[test]
    fn ring_buffer_drops_oldest() {
        let mut h = FrameHistory::new(3);
        h.push(1.0);
        h.push(2.0);
        h.push(3.0);
        h.push(4.0); // should evict 1.0
        assert_eq!(h.len(), 3);
        let times = h.frame_times();
        assert!(
            !times.contains(&1.0),
            "oldest value (1.0) should have been evicted; got {:?}",
            times
        );
        assert!(times.contains(&4.0), "newest value (4.0) must be present");
    }

    // 3. latest_ms_returns_last_pushed
    #[test]
    fn latest_ms_returns_last_pushed() {
        let mut h = FrameHistory::new(10);
        assert_eq!(h.latest_ms(), None);
        h.push(10.0);
        h.push(20.0);
        assert_eq!(h.latest_ms(), Some(20.0));
    }

    // 4. frame_times_chronological_order
    #[test]
    fn frame_times_chronological_order() {
        let mut h = FrameHistory::new(10);
        h.push(10.0);
        h.push(20.0);
        h.push(30.0);
        assert_eq!(h.frame_times(), vec![10.0, 20.0, 30.0]);
    }

    // 5. stats_on_empty_is_zeros
    #[test]
    fn stats_on_empty_is_zeros() {
        let h = FrameHistory::new(10);
        let s = h.stats();
        assert_eq!(s.current, 0.0);
        assert_eq!(s.avg, 0.0);
        assert_eq!(s.low_1pct, 0.0);
        assert_eq!(s.low_01pct, 0.0);
        assert_eq!(s.min, 0.0);
        assert_eq!(s.max, 0.0);
    }

    // 6. stats_delegates_correctly
    #[test]
    fn stats_delegates_correctly() {
        let mut h = FrameHistory::new(120);
        for ms in [10.0_f32, 20.0, 15.0, 8.0, 12.0] {
            h.push(ms);
        }
        let times = h.frame_times();
        let expected_avg = stats::avg_fps(&times);
        let got = h.stats();
        assert!(
            (got.avg - expected_avg).abs() < EPSILON,
            "stats().avg ({}) must match stats::avg_fps({}) ({})",
            got.avg,
            expected_avg,
            expected_avg
        );
    }
}
