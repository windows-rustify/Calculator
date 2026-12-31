//! Platform-independent geometry and pagination for the no-scroll native surface.
pub const INITIAL_WIDTH: f64 = 360.0;
pub const INITIAL_HEIGHT: f64 = 600.0;
pub const MIN_WIDTH: f64 = 340.0;
pub const MIN_HEIGHT: f64 = 560.0;
pub const INSET: f64 = 10.0;
pub const HEADER_HEIGHT: f64 = 42.0;
pub const TITLE_AND_SPACING: f64 = 44.0;
pub const RECORDS_PER_PAGE: usize = 5;

// Use a finite reference canvas so WinUI's Viewbox can fit dense modes without
// creating a scrolling viewport. Preserve aspect ratio for hit testing/text.
pub fn body_size(width: f64, height: f64, design_height: f64) -> (f64, f64) {
    let width = if width.is_finite() { width } else { INITIAL_WIDTH };
    let height = if height.is_finite() { height } else { INITIAL_HEIGHT };
    (
        (width - INSET * 2.0).clamp(320.0, 1600.0),
        (height - TITLE_AND_SPACING - HEADER_HEIGHT - INSET * 2.0)
            .clamp(design_height, 1100.0),
    )
}

// A page is clamped after a removal or a clear. Page zero is the newest records.
pub fn page_bounds(len: usize, requested: usize) -> (usize, usize, usize, usize) {
    let pages = len.div_ceil(RECORDS_PER_PAGE).max(1);
    let page = requested.min(pages - 1);
    let end = len.saturating_sub(page * RECORDS_PER_PAGE);
    let start = end.saturating_sub(RECORDS_PER_PAGE);
    (start, end, page, pages)
}

// Calculator modes, then two pages of converter modes. All 19 remain reachable.
pub fn navigation_range(page: usize) -> std::ops::Range<usize> {
    match page {
        1 => 6..13,
        2 => 13..19,
        _ => 0..6,
    }
}

// The alternate layer changes functions only; digits, operators, grouping,
// clear and equals retain their positions in both layers.
pub fn scientific_keys(second: bool) -> [&'static str; 35] {
    [
        "2nd", "(", ")", "C", "⌫",
        "π", "e", if second { "x³" } else { "x²" }, "1/x", "|x|",
        if second { "∛x" } else { "√x" }, "xʸ", "EXP", "n!", "÷",
        if second { "2ˣ" } else { "10ˣ" }, "7", "8", "9", "×",
        if second { "log₂" } else { "log" }, "4", "5", "6", "−",
        if second { "eˣ" } else { "ln" }, "1", "2", "3", "+",
        "mod", "+/−", "0", ".", "=",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scientific_key_layers_keep_digit_and_operator_positions() {
        let primary = scientific_keys(false);
        let alternate = scientific_keys(true);
        assert_eq!(primary.len(), 35);
        assert_eq!(primary.iter().zip(alternate.iter()).filter(|(a,b)| a != b).count(), 5);
        for key in ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "+", "−", "×", "÷", "=", "C", "⌫", "2nd"] {
            assert_eq!(primary.iter().position(|value| *value == key), alternate.iter().position(|value| *value == key));
        }
        for key in ["x³", "∛x", "2ˣ", "log₂", "eˣ"] { assert!(alternate.contains(&key)); }
    }

    #[test]
    fn default_window_is_compact_and_dense_modes_have_finite_layout() {
        assert_eq!((INITIAL_WIDTH, INITIAL_HEIGHT), (360.0, 600.0));
        assert_eq!(body_size(INITIAL_WIDTH, INITIAL_HEIGHT, 480.0), (340.0, 494.0));
        assert_eq!(body_size(MIN_WIDTH, MIN_HEIGHT, 560.0), (320.0, 560.0));
        let (width, height) = body_size(f64::NAN, f64::INFINITY, 530.0);
        assert_eq!((width, height), (340.0, 530.0));
    }

    #[test]
    fn navigation_pages_cover_all_modes_without_overlap() {
        let modes: Vec<_> = (0..3).flat_map(navigation_range).collect();
        assert_eq!(modes, (0..19).collect::<Vec<_>>());
    }

    #[test]
    fn record_pages_preserve_all_entries_and_clamp_after_deletion() {
        assert_eq!(page_bounds(12, 0), (7, 12, 0, 3));
        assert_eq!(page_bounds(12, 1), (2, 7, 1, 3));
        assert_eq!(page_bounds(12, 2), (0, 2, 2, 3));
        assert_eq!(page_bounds(6, 9), (0, 1, 1, 2));
        assert_eq!(page_bounds(0, usize::MAX), (0, 0, 0, 1));
    }
}
