//! Render implementation for content view.
use super::ContentView;
use crate::{common::brighten, pane::Pane, theme::Theme};
use gpui::{
    App, AppContext, DefiniteLength, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Window, div, prelude::*, px, rems,
};

impl Render for ContentView {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let theme: Theme = window.appearance().into();

        let articles_scrollbar_dragging =
            cx.read_entity(&self.articles_scrollbar, |sb, _| sb.is_dragging());
        let comments_scrollbar_dragging =
            cx.read_entity(&self.comments_scrollbar, |sb, _| sb.is_dragging());
        let scrollbar_dragging = articles_scrollbar_dragging || comments_scrollbar_dragging;

        div()
            .id("content")
            .flex()
            .flex_row()
            .flex_shrink_0()
            .h_full()
            .min_h_0()
            // Only listen to move/up at the container level when actively dragging
            .when(self.is_dragging_divider, |div| {
                div.on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
                    this.articles_width =
                        (event.position.x - this.divider_drag_offset).max(px(100.0));
                    cx.notify();
                }))
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|this, _event, _window, cx| {
                        this.is_dragging_divider = false;
                        cx.notify();
                    }),
                )
                .cursor_col_resize()
            })
            // Handle scrollbar drags at the container level so they work
            // even when the mouse leaves the narrow scrollbar track.
            .when(scrollbar_dragging, |div| {
                div.on_mouse_move({
                    let articles_scrollbar = self.articles_scrollbar.clone();
                    let comments_scrollbar = self.comments_scrollbar.clone();
                    move |event: &MouseMoveEvent, _window: &mut Window, app: &mut App| {
                        if articles_scrollbar_dragging {
                            articles_scrollbar.update(app, |sb, cx| {
                                sb.handle_drag_move(event, cx);
                            });
                        }
                        if comments_scrollbar_dragging {
                            comments_scrollbar.update(app, |sb, cx| {
                                sb.handle_drag_move(event, cx);
                            });
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let articles_scrollbar = self.articles_scrollbar.clone();
                    let comments_scrollbar = self.comments_scrollbar.clone();
                    move |_event: &MouseUpEvent, _window: &mut Window, app: &mut App| {
                        if articles_scrollbar_dragging {
                            articles_scrollbar.update(app, |sb, cx| {
                                sb.handle_drag_end(cx);
                            });
                        }
                        if comments_scrollbar_dragging {
                            comments_scrollbar.update(app, |sb, cx| {
                                sb.handle_drag_end(cx);
                            });
                        }
                    }
                })
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .h_full()
                    .w(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(
                        self.articles_width,
                    )))
                    .child(
                        Pane::new(
                            "articles",
                            self.articles_focus_handle.clone(),
                            self.articles_scroll_handle.clone(),
                        )
                        .children(
                            self.articles
                                .iter()
                                .map(|article| div().w_full().m_1().child(article.clone())),
                        ),
                    )
                    .child(self.articles_scrollbar.clone()),
            )
            .child(self.render_divider(cx, theme))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .h_full()
                    .flex_1()
                    .mr_1()
                    .min_w_0()
                    .child(
                        Pane::new(
                            "comments",
                            self.comments_focus_handle.clone(),
                            self.comments_scroll_handle.clone(),
                        )
                        .child(
                            div()
                                .when(self.fetching_comments, |div| {
                                    div.flex()
                                        .h_full()
                                        .w_full()
                                        .justify_center()
                                        .items_center()
                                        .text_size(rems(1.5))
                                        .child("Fetching comments...")
                                })
                                .when(!self.fetching_comments, |div| {
                                    div.child(self.render_comments(cx, theme))
                                }),
                        ),
                    )
                    .when(!self.comment_entities.is_empty(), |div| {
                        div.child(self.comments_scrollbar.clone())
                    }),
            )
    }
}

impl ContentView {
    /// Renders opened comments.
    ///
    /// # Arguments
    ///
    /// * `cx` - Content view context.
    /// * `theme` - The current theme to use for styling.
    /// * `el` - The div element to render the comments into.
    ///
    /// Returns a [`gpui::Stateful<gpui::Div>`] containing the rendered comments section.
    fn render_comments(&self, cx: &mut gpui::Context<ContentView>, theme: Theme) -> gpui::Div {
        // If we don't have either an article body or any comments to show then we have nothing
        // to render.
        if self.article_body_view.is_none() && self.comment_entities.is_empty() {
            return div();
        }

        div()
            .flex()
            .flex_col()
            .bg(theme.bg())
            .rounded_tl_md()
            .pb_2()
            .child(
                div()
                    .text_size(rems(0.75))
                    .bg(theme.comment_border())
                    .rounded_tl_md()
                    .cursor_pointer()
                    .hover(|style| style.bg(brighten(theme.comment_border().into(), 0.2)))
                    .id("close-comments")
                    .on_click({
                        let content_entity = cx.entity();
                        move |_event, _window, app| {
                            // Clear any open comments for another article
                            content_entity.update(app, |content_view, cx| {
                                content_view.comment_entities.clear();
                                content_view.viewing_article_id = None;
                                content_view.article_body_view = None;
                                cx.notify();
                            });
                        }
                    })
                    .child(""),
            )
            .when_some(self.article_body_view.as_ref(), |div, view_styled_text| {
                div.child(view_styled_text.clone())
            })
            .children(self.comment_entities.clone())
    }

    /// Render the divider to resize window panes
    fn render_divider(&self, cx: &mut Context<Self>, theme: Theme) -> impl IntoElement {
        div()
            .id("divider")
            .h_full()
            .ml_1()
            .w_1()
            .flex_shrink_0()
            .cursor_col_resize()
            .bg(theme.divider())
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _window, cx| {
                    this.divider_drag_offset = event.position.x - this.articles_width;
                    this.is_dragging_divider = true;
                    cx.notify();
                }),
            )
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _window, cx| {
                if this.is_dragging_divider {
                    this.articles_width =
                        (event.position.x - this.divider_drag_offset).max(px(100.0));
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _event, _window, cx| {
                    this.is_dragging_divider = false;
                    cx.notify();
                }),
            )
    }
}
