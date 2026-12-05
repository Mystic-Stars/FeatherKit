//! Floating modal card over a dimmed window, used by Settings and Quick Open.
//!
//! Unlike `ui.dialog` (fixed 512 px wide, always centered), the card takes any size and can sit
//! near the top of the window like Winc's quick-open panel. It fades and rises in, closes on
//! Escape or a click on the dimmed area, and ignores input while fading out.

use std::hash::Hash;

use cpui::{Key, Place, Ui};

use crate::theme::{self, RADIUS_PANEL};

/// Where the card sits in the window.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ModalPlace {
    /// Centered in the window.
    Center,
    /// Horizontally centered, `top` logical pixels from the top of the window.
    Top(f32),
}

/// Size and position of a [`modal`] card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModalSpec {
    pub width: f32,
    /// Fixed height, or `None` to fit the content.
    pub height: Option<f32>,
    pub place: ModalPlace,
    /// How strongly the window behind is dimmed, relative to the theme scrim.
    pub dim: f32,
}

/// Smallest distance kept between the card and the window edges.
const MARGIN: f32 = 24.0;
/// Distance the card rises while fading in.
const RISE: f32 = 8.0;

/// Declares the modal card while `open` (and while it fades out) and returns the body's result.
///
/// Sets `*open = false` when dismissed with Escape or a click outside the card.
pub fn modal<R>(
    ui: &mut Ui<'_>,
    key: impl Hash + Copy,
    open: &mut bool,
    spec: ModalSpec,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> Option<R> {
    let shown = ui.animate((key, "modal"), if *open { 1.0 } else { 0.0 });
    if shown <= 0.0 {
        return None;
    }
    let t = ui.theme();
    let (win_w, win_h) = ui.window_size();
    let width = spec.width.min(win_w - 2.0 * MARGIN).max(0.0);
    let top = match spec.place {
        ModalPlace::Center => None,
        ModalPlace::Top(y) => Some(y),
    };
    let height = spec
        .height
        .map(|h| h.min(win_h - 2.0 * MARGIN - top.unwrap_or(0.0)).max(0.0));
    let scrim = t.scrim.alpha((t.scrim.a * spec.dim).min(0.85) * shown);
    let edge = theme::ink(&t).alpha(if t.is_dark() { 0.09 } else { 0.08 });
    let shadow = t.shadow.alpha((t.shadow.a * 2.2).min(0.7));
    let live = *open;

    let mut result = None;
    let mut card_hovered = false;
    let (_, layer) = ui
        .overlay(Place::Fill)
        .bg(scrim)
        .items_center()
        .when(top.is_none(), |c| c.justify_center())
        .when_some(top, |c, y| c.pt(y))
        .children_with_response(|ui| {
            let (r, card) = ui
                .column()
                .w(width)
                .when_some(height, |c, h| c.h(h).overflow_hidden())
                .bg_surface()
                .border(1, edge)
                .rounded(RADIUS_PANEL)
                .shadow(32, 10, shadow)
                .opacity(shown.clamp(0.0, 1.0))
                .offset(0, (1.0 - shown) * RISE)
                .disabled(!live)
                .children_with_response(body);
            card_hovered = card.hovered();
            result = Some(r);
        });

    if live && (ui.key_pressed(Key::Escape) || (layer.clicked() && !card_hovered)) {
        *open = false;
    }
    result
}
