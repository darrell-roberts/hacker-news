/// Resizable window container.
use gpui::{
    AnyElement, App, Div, MouseButton, ResizeEdge, SharedString, Stateful, Window, div, prelude::*,
    px,
};

/// A window that can be resized.
#[derive(IntoElement, Default)]
pub struct ResizeWindow {
    children: Vec<AnyElement>,
}

impl RenderOnce for ResizeWindow {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .relative()
            .size_full()
            .children(self.children)
            // edges — thin strips along each side
            .child(
                resize_handle(ResizeEdge::Top)
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(4.)),
            )
            .child(
                resize_handle(ResizeEdge::Bottom)
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(4.)),
            )
            .child(
                resize_handle(ResizeEdge::Left)
                    .left_0()
                    .top_0()
                    .bottom_0()
                    .w(px(4.)),
            )
            .child(
                resize_handle(ResizeEdge::Right)
                    .right_0()
                    .top_0()
                    .bottom_0()
                    .w(px(4.)),
            )
            // corners — small squares so diagonal resize is reachable
            .child(
                resize_handle(ResizeEdge::TopLeft)
                    .top_0()
                    .left_0()
                    .size(px(8.)),
            )
            .child(
                resize_handle(ResizeEdge::TopRight)
                    .top_0()
                    .right_0()
                    .size(px(8.)),
            )
            .child(
                resize_handle(ResizeEdge::BottomLeft)
                    .bottom_0()
                    .left_0()
                    .size(px(8.)),
            )
            .child(
                resize_handle(ResizeEdge::BottomRight)
                    .bottom_0()
                    .right_0()
                    .size(px(8.)),
            )
    }
}

impl ParentElement for ResizeWindow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements)
    }
}

fn resize_handle(edge: ResizeEdge) -> Stateful<Div> {
    div()
        .id(SharedString::from(format!("resize-{edge:?}")))
        .absolute()
        .hover(|style| match edge {
            ResizeEdge::Top => style.cursor_n_resize(),
            ResizeEdge::TopRight => style.cursor_nesw_resize(),
            ResizeEdge::Right => style.cursor_e_resize(),
            ResizeEdge::BottomRight => style.cursor_nwse_resize(),
            ResizeEdge::Bottom => style.cursor_s_resize(),
            ResizeEdge::BottomLeft => style.cursor_nesw_resize(),
            ResizeEdge::Left => style.cursor_w_resize(),
            ResizeEdge::TopLeft => style.cursor_nwse_resize(),
        })
        .on_mouse_down(MouseButton::Left, move |_, window, _| {
            window.start_window_resize(edge);
        })
}

/// Resizing window element
pub fn resizing_window() -> ResizeWindow {
    ResizeWindow::default()
}
