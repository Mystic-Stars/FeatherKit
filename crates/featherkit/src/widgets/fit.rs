//! Viewport-fitted multiline text area sizing.
//!
//! `textarea` only accepts a row count, so layouts that should fill the visible tool area measure
//! last frame's geometry and refine the count until their bottom edge meets the viewport bottom.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use cpui::Ui;

const MAX_ROWS: u32 = 60;

thread_local! {
    /// `(content_top, visible_height)` of the tool body scroll area from the last layout.
    static VIEWPORT: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
    /// Per-layout `(target_rows, rows_used_last_pass)` for [`fit_rows`].
    static FITTED: RefCell<HashMap<String, (u32, u32)>> = RefCell::new(HashMap::new());
}

/// Records the tool body scroll area geometry from the last layout (called by the shell).
///
/// `content_top` is the window y of the scrolled content's top edge and `visible_h` the height
/// available to content inside the viewport padding.
pub fn set_viewport(content_top: f32, visible_h: f32) {
    let valid = visible_h > 0.0;
    VIEWPORT.with(|v| v.set(valid.then_some((content_top, visible_h))));
}

/// Estimated vertical advance of one text area row.
pub fn row_advance(ui: &Ui<'_>) -> f32 {
    ui.theme().font_size.max(12.0) * 1.5
}

/// Estimated rows before any layout has been measured.
fn initial_rows(ui: &Ui<'_>, panels: u32, min: u32) -> u32 {
    let (_, win_h) = ui.window_size();
    let avail = (win_h - 380.0).max(0.0) / panels.max(1) as f32;
    ((avail / row_advance(ui)) as u32).clamp(min, MAX_ROWS)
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
            let step = (delta / (advance * panels as f32)).floor() as i64;
            (used as i64 + step).clamp(min as i64, MAX_ROWS as i64) as u32
        }
        _ => rows,
    };
    FITTED.with(|m| m.borrow_mut().insert(id, (target, rows)));
    if target != rows {
        ui.request_repaint();
    }
    result
}
