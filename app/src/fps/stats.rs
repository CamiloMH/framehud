/// Pure FPS calculation functions.
///
/// These are stateless utilities that derive display metrics from raw frame-time
/// slices (milliseconds per frame). Keeping them pure makes them trivially
/// testable and lets `history::FrameHistory::stats()` delegate to them without
/// duplicating any logic (DRY).
///
/// **Honest limitation:** the frame times fed into these functions come from
/// `FrameSource` implementations that measure composition-level timing (DWM on
/// Windows, or the overlay's own vsync cadence). They are a good proxy for the
/// displayed cadence in windowed / borderless-fullscreen games, but they do NOT
/// capture the GPU-internal frame rate of fullscreen-exclusive titles. A
/// hook-based `FrameSource` could replace the source without touching this
/// module.

/// Converts a frame time in milliseconds to frames-per-second.
///
/// Returns `0.0` for any non-positive input to prevent division-by-zero and
/// to signal "no valid data" to callers uniformly.
pub fn fps_from_frame_ms(ms: f32) -> f32 {
    if ms <= 0.0 {
        0.0
    } else {
        1000.0 / ms
    }
}

/// Average FPS over a slice of frame times (ms).
///
/// Returns `0.0` if the slice is empty (no frames recorded yet).
pub fn avg_fps(frame_times_ms: &[f32]) -> f32 {
    if frame_times_ms.is_empty() {
        return 0.0;
    }
    let sum: f32 = frame_times_ms.iter().sum();
    fps_from_frame_ms(sum / frame_times_ms.len() as f32)
}

/// "N% low" FPS — the stutter indicator.
///
/// Takes the `pct`% slowest frames (longest frame times), averages their frame
/// times, and converts to FPS. A low value here means severe frame-time spikes.
///
/// `pct` is expressed as a percentage (e.g. `1.0` for 1%, `0.1` for 0.1%).
/// At least one frame is always considered (ceiling), so the function never
/// returns `NaN` or `0.0` due to an empty worst-frame set when the slice has
/// at least one entry.
///
/// Returns `0.0` for an empty slice.
pub fn percentile_low_fps(frame_times_ms: &[f32], pct: f32) -> f32 {
    if frame_times_ms.is_empty() {
        return 0.0;
    }
    // Number of frames in the worst-N% bucket — always at least 1.
    let count = ((frame_times_ms.len() as f32 * pct / 100.0).ceil() as usize).max(1);

    // Sort a copy descending (worst = longest frame time first).
    let mut sorted = frame_times_ms.to_vec();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));

    let worst = &sorted[..count.min(sorted.len())];
    let avg_worst: f32 = worst.iter().sum::<f32>() / worst.len() as f32;
    fps_from_frame_ms(avg_worst)
}

/// Minimum FPS observed, derived from the longest frame time in the slice.
///
/// Returns `0.0` for an empty slice.
pub fn min_fps(frame_times_ms: &[f32]) -> f32 {
    frame_times_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .reduce(f32::max)
        .map(fps_from_frame_ms)
        .unwrap_or(0.0)
}

/// Maximum FPS observed, derived from the shortest frame time in the slice.
///
/// Returns `0.0` for an empty slice.
pub fn max_fps(frame_times_ms: &[f32]) -> f32 {
    frame_times_ms
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v > 0.0)
        .reduce(f32::min)
        .map(fps_from_frame_ms)
        .unwrap_or(0.0)
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const EPSILON: f32 = 0.01;

    // 1. fps_from_frame_ms_basic
    #[test]
    fn fps_from_frame_ms_basic() {
        let fps = fps_from_frame_ms(16.666);
        assert!((fps - 60.0).abs() < EPSILON, "expected ~60 fps, got {fps}");
        assert_eq!(fps_from_frame_ms(0.0), 0.0);
        assert_eq!(fps_from_frame_ms(-5.0), 0.0);
    }

    // 2a. avg_fps_empty_is_zero
    #[test]
    fn avg_fps_empty_is_zero() {
        assert_eq!(avg_fps(&[]), 0.0);
    }

    // 2b. avg_fps_uniform
    #[test]
    fn avg_fps_uniform() {
        // [10.0, 10.0, 10.0] → avg frame time 10 ms → 100 fps
        let fps = avg_fps(&[10.0, 10.0, 10.0]);
        assert!((fps - 100.0).abs() < EPSILON, "expected 100 fps, got {fps}");
    }

    // 3. percentile_low_picks_slowest
    #[test]
    fn percentile_low_picks_slowest() {
        // 99 fast frames (10 ms each) + 1 slow frame (100 ms)
        let mut frames: Vec<f32> = vec![10.0; 99];
        frames.push(100.0);
        // 1% low should pick the 1 worst frame → ~10 fps
        let low = percentile_low_fps(&frames, 1.0);
        assert!(
            low < 15.0,
            "1% low should reflect the 100ms frame (~10 fps), got {low}"
        );
        // Must not equal general average (~99 fps)
        let avg = avg_fps(&frames);
        assert!(
            (low - avg).abs() > 50.0,
            "1% low should differ greatly from avg; low={low}, avg={avg}"
        );
    }

    // 4. percentile_low_at_least_one_sample
    #[test]
    fn percentile_low_at_least_one_sample() {
        // 5 frames, pct=1.0 → 0.05 raw frames → ceil to 1; must not be 0/NaN
        let frames = vec![10.0_f32; 5];
        let low = percentile_low_fps(&frames, 1.0);
        assert!(
            low > 0.0 && low.is_finite(),
            "expected a positive finite FPS, got {low}"
        );
    }

    // 5. percentile_low_empty_is_zero
    #[test]
    fn percentile_low_empty_is_zero() {
        assert_eq!(percentile_low_fps(&[], 1.0), 0.0);
    }

    // 6. min_fps_from_longest_frame and max_fps_from_shortest_frame
    #[test]
    fn min_fps_from_longest_frame() {
        // [10.0, 20.0, 5.0]: longest = 20 ms → min fps ≈ 50
        let frames = [10.0_f32, 20.0, 5.0];
        let min = min_fps(&frames);
        assert!((min - 50.0).abs() < EPSILON, "expected ~50 fps, got {min}");
    }

    #[test]
    fn max_fps_from_shortest_frame() {
        // [10.0, 20.0, 5.0]: shortest = 5 ms → max fps ≈ 200
        let frames = [10.0_f32, 20.0, 5.0];
        let max = max_fps(&frames);
        assert!((max - 200.0).abs() < EPSILON, "expected ~200 fps, got {max}");
    }
}
