//! Setup Scrolling and key navigation actions for a window pane.
use gpui::{
    AnyElement, App, FocusHandle, IntoElement, MouseButton, ParentElement, Pixels, RenderOnce,
    ScrollHandle, Window, div, prelude::*, px,
};

use crate::content::{LineDown, LineUp, PageDown, PageUp, ScrollToBottom, ScrollToTop};

#[derive(IntoElement)]
/// A Window Pane
pub struct Pane {
    id: &'static str,
    focus_handle: FocusHandle,
    scroll_handle: ScrollHandle,
    children: Vec<AnyElement>,
}

impl Pane {
    pub fn new(id: &'static str, focus_handle: FocusHandle, scroll_handle: ScrollHandle) -> Self {
        Self {
            id,
            focus_handle,
            scroll_handle,
            children: Vec::new(),
        }
    }
}

impl RenderOnce for Pane {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .flex_col()
            .flex_1()
            .h_full()
            .min_w_0()
            .pb_1()
            .mr_1()
            .key_context("Pane")
            .track_focus(&self.focus_handle)
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &PageDown, window, _cx| {
                    scroll_by_page(&scroll_handle, 1.0, window);
                }
            })
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &PageUp, window, _cx| {
                    scroll_by_page(&scroll_handle, -1.0, window);
                }
            })
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &LineUp, window, _cx| {
                    let step = window.line_height();
                    scroll_by(&scroll_handle, -step, window);
                }
            })
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &LineDown, window, _cx| {
                    let step = window.line_height();
                    scroll_by(&scroll_handle, step, window);
                }
            })
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &ScrollToTop, window, _cx| {
                    scroll_to_top(&scroll_handle, window);
                }
            })
            .on_action({
                let scroll_handle = self.scroll_handle.clone();
                move |_: &ScrollToBottom, window, _cx| {
                    scroll_to_bottom(&scroll_handle, window);
                }
            })
            .on_mouse_down(MouseButton::Left, {
                let focus_handle = self.focus_handle.clone();
                move |_, window, cx| {
                    focus_handle.focus(window, cx);
                }
            })
            .on_hover({
                let focus_handle = self.focus_handle.clone();
                move |hover, window, cx| {
                    if *hover {
                        window.focus(&focus_handle, cx);
                    }
                }
            })
            .track_scroll(&self.scroll_handle)
            .overflow_y_scroll()
            .children(self.children)
    }
}

impl ParentElement for Pane {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn scroll_by_page(handle: &ScrollHandle, direction: f32, window: &mut Window) {
    scroll_by(handle, handle.bounds().size.height * direction, window);
}

/// Positive `delta` scrolls down, negative scrolls up.
fn scroll_by(handle: &ScrollHandle, delta: Pixels, window: &mut Window) {
    let max = handle.max_offset();
    let mut offset = handle.offset();

    // Offsets are negative when scrolled down, so clamp to [-max, 0].
    offset.y = (offset.y - delta).min(px(0.)).max(-max.y);

    handle.set_offset(offset);
    window.refresh();
}

fn scroll_to_top(handle: &ScrollHandle, window: &mut Window) {
    let mut offset = handle.offset();
    offset.y = px(0.);
    handle.set_offset(offset);
    window.refresh();
}

fn scroll_to_bottom(handle: &ScrollHandle, window: &mut Window) {
    let max = handle.max_offset();
    let mut offset = handle.offset();
    offset.y = -max.y; // offsets are negative when scrolled down
    handle.set_offset(offset);
    window.refresh();
}
