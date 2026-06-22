use crate::config::settings::OverlayPosition;

/// Margin in pixels between the overlay and the screen edge.
///
/// Applied to all corner positions to keep the overlay visually separated
/// from the monitor boundary, regardless of resolution.
const SCREEN_MARGIN: f32 = 16.0;

/// Computes the absolute (x, y) position of the overlay window's top-left
/// corner given the positioning mode, monitor size, window size, and a custom
/// coordinate pair.
///
/// For corner positions, `SCREEN_MARGIN` is applied between the overlay and
/// the screen edge. For `OverlayPosition::Custom`, `custom` is returned as-is.
///
/// This is a pure function with no side effects so it can be unit-tested
/// without opening a real window or querying a display.
///
/// # Arguments
/// * `position` — which corner (or custom) the overlay should anchor to.
/// * `monitor`  — `[width, height]` of the monitor in physical pixels.
/// * `window`   — `[width, height]` of the overlay window.
/// * `custom`   — `[x, y]` absolute coordinates used when `position` is `Custom`.
///
/// # Returns
/// `[x, y]` of the window's top-left corner.
pub fn compute_window_position(
    position: OverlayPosition,
    monitor: [f32; 2],
    window: [f32; 2],
    custom: [f32; 2],
) -> [f32; 2] {
    let m = SCREEN_MARGIN;
    match position {
        OverlayPosition::TopLeft => [m, m],
        OverlayPosition::TopRight => [monitor[0] - window[0] - m, m],
        OverlayPosition::BottomLeft => [m, monitor[1] - window[1] - m],
        OverlayPosition::BottomRight => [
            monitor[0] - window[0] - m,
            monitor[1] - window[1] - m,
        ],
        OverlayPosition::Custom => custom,
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::settings::OverlayPosition;

    const MONITOR: [f32; 2] = [1920.0, 1080.0];
    const WINDOW: [f32; 2] = [200.0, 100.0];

    /// TopLeft must be exactly [SCREEN_MARGIN, SCREEN_MARGIN].
    #[test]
    fn top_left_is_margin() {
        let pos = compute_window_position(
            OverlayPosition::TopLeft,
            MONITOR,
            WINDOW,
            [0.0, 0.0],
        );
        assert_eq!(pos, [16.0, 16.0]);
    }

    /// TopRight must account for window width: x = monitor_w - window_w - margin.
    #[test]
    fn top_right_accounts_for_window_width() {
        let pos = compute_window_position(
            OverlayPosition::TopRight,
            MONITOR,
            WINDOW,
            [0.0, 0.0],
        );
        // 1920 - 200 - 16 = 1704, y = 16
        assert_eq!(pos, [1704.0, 16.0]);
    }

    /// BottomRight must account for both window width and height.
    #[test]
    fn bottom_right_accounts_for_both() {
        let pos = compute_window_position(
            OverlayPosition::BottomRight,
            MONITOR,
            WINDOW,
            [0.0, 0.0],
        );
        // x = 1920 - 200 - 16 = 1704, y = 1080 - 100 - 16 = 964
        assert_eq!(pos, [1704.0, 964.0]);
    }

    /// Custom position must return the supplied coordinates unchanged.
    #[test]
    fn custom_uses_custom_coords() {
        let pos = compute_window_position(
            OverlayPosition::Custom,
            MONITOR,
            WINDOW,
            [500.0, 500.0],
        );
        assert_eq!(pos, [500.0, 500.0]);
    }
}
