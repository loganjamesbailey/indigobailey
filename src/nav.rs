//! Navigation thresholds shared by the page and the script.
//!
//! The scroll offset is written into the document. The script compares
//! `window.scrollY` with that attribute using `>`. The mobile width is the
//! breakpoint in the stylesheet.

/// Scroll offset, in CSS pixels, after which the bar picks up a surface.
/// The original client used `window.scrollY > 60`.
pub const SCROLL_ELEVATION_PX: i32 = 60;

/// Viewport width at which the desktop links give way to the menu button.
pub const MOBILE_MAX_PX: i32 = 768;

/// Whether the bar should show its surface. Exclusive of the threshold, matching
/// the original `scrollY > 60` check.
pub fn is_scrolled(scroll_y: i32) -> bool {
    scroll_y > SCROLL_ELEVATION_PX
}

/// The menu locks page scrolling only while it is open.
pub fn menu_locks_scroll(menu_open: bool) -> bool {
    menu_open
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scroll_threshold_is_exclusive() {
        assert!(!is_scrolled(SCROLL_ELEVATION_PX));
        assert!(is_scrolled(SCROLL_ELEVATION_PX + 1));
        assert!(!is_scrolled(0));
        assert_eq!(SCROLL_ELEVATION_PX, 60);
    }

    #[test]
    fn menu_locks_scroll_only_while_open() {
        assert!(!menu_locks_scroll(false));
        assert!(menu_locks_scroll(true));
        assert_eq!(MOBILE_MAX_PX, 768);
    }
}
