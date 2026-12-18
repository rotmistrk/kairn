//! Display width of diagram text (CJK and emoji take two cells).

use txv_core::text::display_width;

/// Cells `text` takes on screen.
pub fn text_width(text: &str) -> usize {
    usize::from(display_width(text, 1))
}
