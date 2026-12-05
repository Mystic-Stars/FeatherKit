//! Viewport-fitted multiline text area sizing.
//!
//! `textarea` only accepts a row count, so layouts that should fill the visible tool area measure
//! last frame's geometry and refine the count until their bottom edge meets the viewport bottom.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use cpui::{Font, Ui};

const MAX_ROWS: u32 = 60;

thread_local! {
    /// `(content_top, visible_height)` of the tool body scroll area from the last layout.
    ///
    /// `content_top` is measured in the same previous layout pass as children inside `tool.ui()`
    /// (so scroll offset cancels out in `rect.y - content_top`), while `visible_height` is the
    /// scroll-invariant unscrolled height available to tool content.
    static VIEWPORT: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
    /// Per-layout `(target_rows, rows_used_last_pass)` for [`fit_rows`].
    static FITTED: RefCell<HashMap<String, (u32, u32)>> = RefCell::new(HashMap::new());
}

/// Records the tool body scroll area geometry from the last layout (called by the shell before
/// rendering the tool body).
///
/// `content_top` is the window y of the scrolled content's top edge (from the same previous pass
/// as tool widgets) and `visible_h` is the scroll-invariant height available to content inside
/// the viewport padding.
pub fn set_viewport(content_top: f32, visible_h: f32) {
    let valid = visible_h > 0.0;
    VIEWPORT.with(|v| v.set(valid.then_some((content_top, visible_h))));
}

/// Exact vertical advance of one multiline `textarea` row, matching CPUI's `wrap::line_advance`.
pub fn row_advance(ui: &Ui<'_>) -> f32 {
    let size = ui.theme().font_size;
    let m = ui.font_system().metrics(Font::ui(size));
    let line = (m.ascent + m.descent).ceil();
    (size * 1.5).max(line).round().max(1.0)
}

/// Estimated rows before any layout has been measured.
fn initial_rows(ui: &Ui<'_>, panels: u32, min: u32) -> u32 {
    let (_, win_h) = ui.window_size();
    let avail = (win_h - 380.0).max(0.0) / panels.max(1) as f32;
    ((avail / row_advance(ui)) as u32).clamp(min, MAX_ROWS)
}

/// Refines `used` rows by `delta` vertical pixels with a half-pixel deadband so small rounding
/// residuals never oscillate between adjacent row counts.
fn refine_rows(used: u32, delta: f32, advance: f32, panels: u32, min: u32) -> u32 {
    let row_step = (advance * panels.max(1) as f32).max(1.0);
    let step = ((delta + 0.5) / row_step).floor() as i64;
    (used as i64 + step).clamp(min as i64, MAX_ROWS as i64) as u32
}

/// Lays out `body` with a row count chosen so its bottom edge meets the bottom of the visible
/// tool area, given `panels` text areas stacked vertically inside it (each gets `rows`).
///
/// The count is refined from last frame's measured layout and never drops below `min`.
pub fn fit_rows<R>(
    ui: &mut Ui<'_>,
    key: &str,
    panels: u32,
    min: u32,
    body: impl FnOnce(&mut Ui<'_>, u32) -> R,
) -> R {
    let panels = panels.max(1);
    let id = format!("{key}/{panels}");
    let rows = FITTED
        .with(|m| m.borrow().get(&id).map(|e| e.0))
        .unwrap_or_else(|| initial_rows(ui, panels, min))
        .max(min);

    let (result, resp) = ui
        .column()
        .w_fill()
        .children_with_response(|ui| body(ui, rows));

    let rect = resp.rect();
    let advance = row_advance(ui);
    let previous = FITTED.with(|m| m.borrow().get(&id).map(|e| e.1));
    let target = match (VIEWPORT.with(Cell::get), previous) {
        (Some((top, visible_h)), Some(used)) if rect.h > 0.0 => {
            let delta = visible_h - (rect.y + rect.h - top);
            refine_rows(used, delta, advance, panels, min)
        }
        _ => rows,
    };
    FITTED.with(|m| m.borrow_mut().insert(id, (target, rows)));
    if target != rows {
        ui.request_repaint();
    }
    result
}

/// Returns the last computed row count for `(key, panels)` (used by automated offscreen tests).
#[doc(hidden)]
pub fn fitted_rows_for_test(key: &str, panels: u32) -> Option<u32> {
    let id = format!("{key}/{}", panels.max(1));
    FITTED.with(|m| m.borrow().get(&id).map(|e| e.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refine_rows_converges_in_one_step_without_oscillation() {
        let advance = 20.0;
        let panels = 1;
        let min = 8;
        let chrome = 140.0;
        for avail_int in 200..=700 {
            let avail = avail_int as f32 + 0.3;
            let mut rows = 12u32;
            let height = |r: u32| chrome + r as f32 * advance;

            // Step 1: refine from initial guess.
            let delta1 = avail - height(rows);
            rows = refine_rows(rows, delta1, advance, panels, min);

            // Step 2: must already be a fixed point (zero oscillation).
            let delta2 = avail - height(rows);
            let next = refine_rows(rows, delta2, advance, panels, min);
            assert_eq!(
                next, rows,
                "oscillated for avail={avail}: rows={rows}, delta2={delta2}, next={next}"
            );
        }
    }

    #[test]
    fn refine_rows_is_invariant_to_scroll_offset() {
        let advance = 20.0;
        let visible_h = 560.0;
        let offset_in_content = 140.0;
        let rect_h = 400.0;
        let base_top = 160.0;

        let base = refine_rows(
            18,
            visible_h - ((base_top + offset_in_content) + rect_h - base_top),
            advance,
            1,
            8,
        );
        for scroll_y in [0.0, 48.0, 120.0, 350.0, 900.0] {
            let top = base_top - scroll_y;
            let rect_y = top + offset_in_content;
            let delta = visible_h - (rect_y + rect_h - top);
            let rows = refine_rows(18, delta, advance, 1, 8);
            assert_eq!(rows, base, "scroll_y={scroll_y} changed rows");
        }
    }
}
