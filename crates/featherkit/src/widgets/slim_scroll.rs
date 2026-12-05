//! Vertical scroll container with a Winc-style edge-aligned overlay scrollbar.
//!
//! Built strictly from native CPUI containers (`stack`, `column`, `row`, `overflow_hidden`,
//! `offset`). Unlike `ui.scroll()`, the thumb stays hidden while browsing rows, smoothly fades in
//! on scroll (holding briefly before fading out) or when the pointer enters the right gutter,
//! uses Winc's subtle translucent ink colors, and sits flush against the right edge of the card
//! with vertical end clearance so it never overlaps rows or pokes past rounded card corners.

use std::hash::Hash;
use std::time::Duration;

use cpui::{Motion, Rect, Ui};

use crate::theme;

/// Thumb width in logical pixels (sleek capsule, matches Winc's settings scrollbar).
const BAR_W: f32 = 4.0;
/// Distance between the thumb and the right edge of the viewport.
const BAR_INSET: f32 = 2.0;
/// Width of the right-edge hover / drag gutter (matches the 8 px right padding of sidebar rows so
/// the scrollbar hit zone never overlaps sidebar items, with the 4 px thumb centered inside it).
const BAR_HIT_W: f32 = 8.0;
/// Vertical clearance kept at both ends of the track so the thumb clears rounded card corners.
const BAR_END: f32 = 4.0;
/// Shortest thumb length in logical pixels.
const BAR_MIN: f32 = 28.0;

/// How long the thumb remains visible after scrolling stops or the pointer leaves the gutter.
const HOLD: Duration = Duration::from_millis(800);
/// Fade-in duration (seconds).
const SHOW_SECS: f32 = 0.14;
/// Fade-out duration (seconds).
const HIDE_SECS: f32 = 0.28;
/// Color-deepening duration on hover / drag (seconds).
const HEAT_SECS: f32 = 0.14;

/// Padding and spacing applied to the scrollable content inside [`slim_scroll`].
#[derive(Debug, Clone, Copy)]
pub struct SlimScrollSpec {
    pub pad_x: f32,
    pub pad_top: f32,
    pub pad_bottom: f32,
    pub gap: f32,
}

#[derive(Debug, Clone, Copy, Default)]
struct SlimScrollState {
    offset: f32,
    viewport_rect: Rect,
    content_h: f32,
    /// While dragging the scrollbar: pointer offset relative to thumb top.
    grab: Option<f32>,
    /// Elapsed timestamp until which the thumb stays visible after scrolling or leaving the bar.
    hold_until: Option<Duration>,
    /// Whether the right gutter was hovered or dragged on the previous pass.
    was_held: bool,
    /// Whether the viewport or right gutter was hovered on the previous pass.
    was_over: bool,
}

/// Computes `(thumb_top, thumb_height, track_length)` relative to the viewport top; `None` when
/// the content fits without scrolling.
fn thumb_geometry(viewport_h: f32, content_h: f32, offset: f32) -> Option<(f32, f32, f32)> {
    let max = content_h - viewport_h;
    let track = viewport_h - 2.0 * BAR_END;
    if max <= 0.5 || viewport_h <= 0.0 || track <= 0.0 {
        return None;
    }
    let len = (track * viewport_h / content_h).clamp(BAR_MIN.min(track), track);
    let ratio = (offset / max).clamp(0.0, 1.0);
    let top = BAR_END + (track - len) * ratio;
    Some((top, len, track))
}

/// Renders a vertically scrollable fill container with a slender Winc-style overlay scrollbar.
pub fn slim_scroll<R>(
    ui: &mut Ui<'_>,
    key: impl Hash + Copy,
    spec: SlimScrollSpec,
    body: impl FnOnce(&mut Ui<'_>) -> R,
) -> R {
    let state_key = (key, "slim-scroll");
    let mut state = ui.local(state_key, SlimScrollState::default);

    let now = ui.elapsed();
    let wheel = ui.input().scroll;
    let pointer = ui.pointer();
    let down = ui.input().down;
    let pressed = ui.input().pressed;

    let viewport_h = state.viewport_rect.h;
    let max_scroll = (state.content_h - viewport_h).max(0.0);

    // End drag cleanly on pointer release and keep the thumb visible briefly before fading out.
    if !down && state.grab.take().is_some() {
        state.hold_until = Some(now + HOLD);
    }

    // Apply ongoing thumb drag before layout so both content and thumb track at zero latency.
    if let (Some(grab), Some((_, py)), Some((_, len, track))) = (
        state.grab,
        pointer,
        thumb_geometry(viewport_h, state.content_h, state.offset),
    ) {
        let span = (track - len).max(1.0);
        let ratio = ((py - state.viewport_rect.y - grab - BAR_END) / span).clamp(0.0, 1.0);
        state.offset = ratio * max_scroll;
    }

    // Apply mouse-wheel / trackpad scroll immediately when hovered on the previous pass.
    let mut wheel_applied = false;
    if wheel != 0.0
        && state.was_over
        && max_scroll > 0.5
        && pointer.is_some_and(|(px, py)| state.viewport_rect.contains(px, py))
    {
        state.offset = (state.offset + wheel).clamp(0.0, max_scroll);
        state.hold_until = Some(now + HOLD);
        wheel_applied = true;
    }

    let scrollable = max_scroll > 0.5;
    let holding = scrollable && state.hold_until.is_some_and(|until| now < until);
    if !holding {
        state.hold_until = None;
    }
    let held_now = scrollable && (state.was_held || state.grab.is_some());
    let visible = scrollable && (held_now || holding);
    if holding && !held_now {
        ui.request_repaint();
    }

    let opacity = ui.animate_with(
        (key, "slim-scroll-alpha"),
        if visible { 1.0 } else { 0.0 },
        Motion::new(if visible { SHOW_SECS } else { HIDE_SECS }),
    );
    let heat = ui.animate_with(
        (key, "slim-scroll-heat"),
        if held_now { 1.0 } else { 0.0 },
        Motion::new(HEAT_SECS),
    );

    let t = ui.theme();
    let normal = theme::scrollbar(&t);
    let active = theme::scrollbar_active(&t);
    let thumb_color = normal.alpha((normal.a + (active.a - normal.a) * heat) * opacity);
    let thumb = thumb_geometry(viewport_h, state.content_h, state.offset);

    let (result, content_resp, viewport_resp, strip_resp) = ui.stack().fill().children(|ui| {
        let ((result, content_resp), viewport_resp) = ui
            .column()
            .fill()
            .overflow_hidden()
            .children_with_response(|ui| {
                ui.column()
                    .w_fill()
                    .px(spec.pad_x)
                    .pt(spec.pad_top)
                    .pb(spec.pad_bottom)
                    .gap(spec.gap)
                    .offset(0, -state.offset.round())
                    .children_with_response(body)
            });

        let strip_resp = if scrollable {
            let (_, resp) = ui
                .column()
                .w(BAR_HIT_W)
                .h_fill()
                .pr(BAR_INSET)
                .items_end()
                .justify_self_end()
                .overflow_hidden()
                .children_with_response(|ui| {
                    if opacity > 0.01
                        && let Some((top, len, _)) = thumb
                    {
                        ui.row()
                            .w(BAR_W)
                            .h(len.round())
                            .offset(0, top.round())
                            .bg(thumb_color)
                            .rounded_full()
                            .children(|_| {});
                    }
                });
            ui.grab(&resp);
            Some(resp)
        } else {
            None
        };

        (result, content_resp, viewport_resp, strip_resp)
    });

    let vr = viewport_resp.rect();
    let cr = content_resp.rect();
    let new_max = (cr.h - vr.h).max(0.0);

    // Keep offset clamped when the window resizes or collapsible groups shrink.
    let clamped = state.offset.clamp(0.0, new_max);
    if (clamped - state.offset).abs() > 0.01 {
        state.offset = clamped;
        ui.request_repaint();
    }

    if let Some(strip) = strip_resp {
        if pressed
            && strip.hovered()
            && let (Some((_, py)), Some((top, len, track))) =
                (pointer, thumb_geometry(vr.h, cr.h, state.offset))
        {
            let local_y = py - vr.y;
            if local_y >= top && local_y <= top + len {
                state.grab = Some(local_y - top);
            } else {
                // Click on track jumps the thumb center directly to the pointer and starts drag.
                let grab = len * 0.5;
                state.grab = Some(grab);
                let span = (track - len).max(1.0);
                let ratio = ((local_y - grab - BAR_END) / span).clamp(0.0, 1.0);
                state.offset = ratio * new_max;
                ui.request_repaint();
            }
            state.hold_until = Some(now + HOLD);
        }

        let next_held = strip.hovered() || state.grab.is_some();
        if state.was_held && !next_held {
            state.hold_until = Some(now + HOLD);
            ui.request_repaint();
        } else if next_held != state.was_held {
            ui.request_repaint();
        }
        state.was_held = next_held;
    } else {
        state.was_held = false;
        state.grab = None;
    }

    let over_now = viewport_resp.hovered() || strip_resp.is_some_and(|s| s.hovered());
    if !wheel_applied && wheel != 0.0 && over_now && new_max > 0.5 {
        state.offset = (state.offset + wheel).clamp(0.0, new_max);
        state.hold_until = Some(now + HOLD);
        ui.request_repaint();
    }

    state.was_over = over_now;
    state.viewport_rect = vr;
    state.content_h = cr.h;
    ui.local_mut(state_key, SlimScrollState::default, |kept| *kept = state);

    result
}
