//! Article view.
use crate::{
    badge::{Badge, Location, badge},
    common::{hover_element, update_url, url_punycode},
    content::{ContentEvent, ContentView},
    rich_text::{ViewStyledText, parse_layout},
    theme::Theme,
};
use friendly_duration::parse_friendly_age;
use gpui::{
    Animation, AnimationExt, AnyElement, AppContext, AsyncApp, Div, Entity, Image, ImageFormat,
    Img, SharedString, StyleRefinement, Window, bounce, deferred, div, ease_in_out, green, img,
    prelude::*, pulsating_between, px, rems, rgb, svg,
};
use hacker_news_api::{Item, ItemKey};
use std::{
    rc::Rc,
    sync::{Arc, LazyLock},
    time::Duration,
};

/// Icon to show before title.
enum TitleIcon {
    /// AI topic
    AI,
    /// Rust topic
    Rust,
}

impl TitleIcon {
    fn image(&self) -> Img {
        match self {
            TitleIcon::AI => img(AI_ROBOT.clone()),
            TitleIcon::Rust => img(RUST.clone()),
        }
        .size(rems(1.0))
    }
}

// An article view is rendered for each article item.
pub struct ArticleView {
    /// The title of the article.
    title: SharedString,
    /// The author of the article, formatted as "by {author}".
    pub author: SharedString,
    /// The number of comments on the article, if available.
    comment_count: Option<SharedString>,
    /// The URL of the article, if available.
    url: Option<SharedString>,
    /// The label indicating the change in article order/rank.
    order_change_label: Option<SharedString>,
    /// The change in article order/rank.
    order_change: i64,
    /// The age of the article, formatted as a string.
    pub age: SharedString,
    /// The IDs of the comments for this article.
    pub comment_ids: Arc<Vec<ItemKey>>,
    /// The entity representing the content view associated with this article.
    pub content_entity: Entity<ContentView>,
    /// Whether the comments are currently loading.
    pub loading_comments: bool,
    /// The delta in comment count since the last update, if available.
    unread_count_label: Option<SharedString>,
    /// Article id
    pub id: ItemKey,
    /// Article body.
    pub article_text: Option<Rc<ViewStyledText>>,
    /// Unread comment count while idling.
    unread_count: usize,
    /// Title icon
    title_icon: Option<TitleIcon>,
}

impl ArticleView {
    /// Creates a new `ArticleView` entity for the given article item.
    ///
    /// # Arguments
    ///
    /// * `app` - The mutable reference to the async application context.
    /// * `content_entity` - The entity representing the content view.
    /// * `item` - The Hacker News article item to render.
    ///
    /// # Returns
    ///
    /// An entity representing the newly created `ArticleView`.
    pub fn new(
        app: &mut AsyncApp,
        content_entity: Entity<ContentView>,
        item: Item,
    ) -> Entity<Self> {
        app.new(|_cx| Self {
            title_icon: item.title.as_deref().and_then(maybe_icon),
            title: item.title.unwrap_or_default().into(),
            author: format!("by {}", item.by.clone()).into(),
            comment_count: item
                .descendants
                .filter(|&n| n > 0)
                .map(|n| format!("{n}"))
                .map(Into::into),
            url: item.url.as_deref().map(url_punycode).map(Into::into),
            order_change_label: None,
            order_change: 0,
            age: parse_friendly_age(item.time).unwrap_or_default().into(),
            comment_ids: Arc::new(item.kids),
            content_entity,
            loading_comments: false,
            unread_count_label: None,
            id: item.id,
            article_text: item
                .text
                .as_deref()
                .map(parse_layout)
                .map(Into::into)
                .map(Rc::new),
            unread_count: 0,
        })
    }

    /// Render the comments cell. This shows the total number of comments next
    /// to an actionable comment icon.
    ///
    /// # Arguments
    ///
    /// * `hover_element` - A function that takes a `StyleRefinement` and returns a refined style, used for hover effects.
    /// * `article_entity` - The entity representing the article view.
    /// * `div` - The div element to render the comments cell into.
    /// * `comments` - The shared string representing the number of comments.
    ///
    /// # Returns
    ///
    /// Returns a [`gpui::Stateful<gpui::Div>`] containing the rendered comments cell.
    fn render_comments_cell(
        &self,
        theme: Theme,
        hover_element: impl Fn(StyleRefinement) -> StyleRefinement,
        article_entity: Entity<ArticleView>,
        div: gpui::Stateful<gpui::Div>,
        comments: &SharedString,
    ) -> gpui::Stateful<gpui::Div> {
        div.flex()
            .cursor_pointer()
            .rounded_md()
            .on_click(self.fetch_comments_call_back(article_entity))
            .hover(|style| hover_element(style).bg(theme.button()))
            .active(|style| style.opacity(0.8))
            .flex_row()
            .p_1()
            .child(
                gpui::div()
                    .text_size(rems(0.75))
                    .px(rems(0.1))
                    .child(comments.clone()),
            )
            .child(
                gpui::div()
                    .child(
                        svg()
                            .data(include_bytes!("../svg/comment-bubble.svg"))
                            .size(rems(1.0))
                            .text_color(theme.comment_bubble()),
                    )
                    .when(self.loading_comments, |this| {
                        gpui::div().child(
                            this.with_animation(
                                "comment-loading",
                                Animation::new(Duration::from_secs(1))
                                    .repeat()
                                    .with_easing(pulsating_between(0.1, 0.8)),
                                |label, delta| label.opacity(delta),
                            ),
                        )
                    }),
            )
    }

    fn fetch_comments_call_back(
        &self,
        article_entity: Entity<ArticleView>,
    ) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static {
        let content_entity = self.content_entity.clone();

        move |_, _, app| {
            let article_entity = article_entity.clone();

            article_entity.update(app, |article_view: &mut ArticleView, cx| {
                article_view.loading_comments = true;
                // Reset the unread count once comments are opened.
                article_view.update_unread_count(0);
                cx.notify();
            });

            content_entity.update(app, |_content_view: &mut ContentView, cx| {
                cx.emit(ContentEvent::OpenComments(article_entity))
            });
        }
    }

    /// Update the unread comment count.
    fn update_unread_count(&mut self, unread_count: usize) {
        self.unread_count = unread_count;
        self.unread_count_label =
            (unread_count != 0).then(|| format!("{}", self.unread_count).into());
    }

    /// Update the view from updated item.
    pub fn update_from_item(&mut self, cx: &mut Context<Self>, item: Item, index: usize) {
        if self.comment_ids.len() != item.kids.len() {
            self.comment_ids = Arc::new(item.kids);
        }

        self.age = parse_friendly_age(item.time).unwrap_or_default().into();
        self.article_text = item
            .text
            .as_deref()
            .map(parse_layout)
            .map(Into::into)
            .map(Rc::new);

        let comment_count_change = self
            .content_entity
            .read(cx)
            .comment_count_change(item.id, item.descendants.unwrap_or(0) as i64);

        if comment_count_change != 0 {
            // Update unread count notification badge.
            let unread_count = i64::try_from(self.unread_count)
                .unwrap_or(0)
                .saturating_add(comment_count_change);
            self.update_unread_count(usize::try_from(unread_count).unwrap_or(0));

            self.comment_count = item
                .descendants
                .filter(|&n| n > 0)
                .map(|n| format!("{n}").into());

            // Show the label for 5 seconds.
            cx.spawn(async |this, cx| {
                cx.background_executor().timer(Duration::from_secs(5)).await;
                this.update(cx, |this, cx| {
                    this.unread_count_label = None;
                    cx.notify();
                })
                .ok();
            })
            .detach();
        }

        let order_change = self
            .content_entity
            .read_with(cx, |content, _| content.order_change(item.id, index));

        if let Some(order_change) = order_change {
            self.order_change = order_change;
            self.order_change_label = (order_change != 0).then(|| {
                format!("{}{order_change}", if order_change > 0 { "+" } else { "" }).into()
            });

            if order_change != 0 {
                // Show the label for 4 seconds.
                cx.spawn(async |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(4)).await;
                    this.update(cx, |this, cx| {
                        this.order_change_label = None;
                        this.order_change = 0;
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
        }

        if Some(self.title.as_ref()) != item.title.as_deref() {
            self.title = item.title.unwrap_or_default().into();
        }
    }

    fn render_title(&mut self, cx: &mut Context<'_, Self>, theme: Theme) -> Div {
        let comments_col = div().id("comments").map(|this| {
            if let Some(comments) = self.comment_count.as_ref() {
                self.render_comments_cell(theme, hover_element(theme), cx.entity(), this, comments)
                    .into_any()
            } else if self.article_text.is_some() {
                // The article has a body but no comments. In place of the comment count
                // we'll add a character and click handler.
                this.id("text-open")
                    .cursor_pointer()
                    .hover(hover_element(theme))
                    .on_click(self.fetch_comments_call_back(cx.entity()))
                    .text_align(gpui::TextAlign::Center)
                    .rounded_md()
                    .child("*")
                    .into_any()
            } else {
                this.into_any()
            }
        });

        let url = self.url.clone();
        let load_comments_cb = (self.article_text.is_some() && url.is_none())
            .then(|| self.fetch_comments_call_back(cx.entity()));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .id("title")
                    .pl_1()
                    .min_w_0()
                    .when(self.order_change > 2, |this| {
                        this.text_color(theme.text_increasing())
                    })
                    .when(self.order_change < -2, |this| {
                        this.text_color(theme.text_decreasing())
                    })
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .w_full()
                            .gap_1()
                            .items_center()
                            .when_some(self.title_icon.as_ref(), |this, icon| {
                                this.child(div().flex_none().child(icon.image()))
                            })
                            .child(div().flex_1().min_w_0().child(self.title.clone())),
                    )
                    .cursor_pointer()
                    .on_click(move |event, window, app| {
                        if let Some(url) = url.as_deref() {
                            app.open_url(url.as_ref());
                        } else if let Some(cb) = &load_comments_cb {
                            cb(event, window, app);
                        };
                    })
                    .on_hover({
                        let article_entity = cx.entity();
                        move |hover, _window, app| {
                            update_url(
                                app,
                                hover
                                    .then(|| article_entity.read(app).url.clone())
                                    .flatten(),
                            )
                        }
                    })
                    .hover(|style| style.text_color(theme.text_hover()).underline()),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .pl_1()
                    .pb_1()
                    .italic()
                    .text_size(rems(0.75))
                    .child(self.author.clone())
                    .child(self.age.clone())
                    .child(comments_col)
                    .gap_x(rems(0.1)),
            )
    }
}

impl Render for ArticleView {
    fn render(
        &mut self,
        window: &mut Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        let theme: Theme = window.appearance().into();
        let viewing_article = self
            .content_entity
            .read(cx)
            .viewing_article_id
            .map(|id| id == self.id)
            .unwrap_or(false);

        div()
            .flex()
            .flex_row()
            .rounded_md()
            .shadow_md()
            .bg(theme.surface())
            .mr_1()
            .ml_1()
            .border_color(theme.border())
            .when(viewing_article, |this| this.bg(theme.bg_selected()))
            .when_some(self.order_change_label.as_ref(), |this, label| {
                this.child(deferred(
                    badge(label.clone())
                        .location(if self.order_change.is_positive() {
                            Location::TopLeft
                        } else {
                            Location::BottomLeft
                        })
                        .color(if self.order_change.is_positive() {
                            green().into()
                        } else {
                            rgb(0xEF4444)
                        })
                        .ring_color(theme.surface())
                        .map(|this| match self.order_change {
                            1.. => {
                                animate_order_change(theme, |el, val| el.top(px(val * 40.)), this)
                            }
                            ..=-1 => animate_order_change(
                                theme,
                                |el, val| el.bottom(px(val * 40.)),
                                this,
                            ),
                            _ => this.into_any_element(),
                        }),
                ))
            })
            .when_some(self.unread_count_label.as_ref(), |this, label| {
                this.child(
                    badge(label.clone())
                        .location(Location::TopRight)
                        .ring_color(theme.surface())
                        .animate(true),
                )
            })
            .child(self.render_title(cx, theme))
    }
}

fn animate_order_change(
    theme: Theme,
    animator: impl Fn(Div, f32) -> Div + 'static,
    this: Badge,
) -> AnyElement {
    div()
        .text_color(theme.text_increasing())
        .with_animation(
            "bounce",
            Animation::new(Duration::from_secs(1)).with_easing(bounce(ease_in_out)),
            animator,
        )
        .child(this)
        .into_any_element()
}

const AI_WORDS: &[&str] = &[
    "AI",
    "GPT",
    "Gemini",
    "Llama",
    "Sonnet",
    "Claude",
    "Anthropic",
    "DeepSeek",
    "Gemini",
    "Mistral",
    "OpenRouter",
    "Kimi",
    "ChatGPT",
    "ARTEX",
    "Inference",
    "Grok",
    "Codex",
    "Opus",
    "Gemma",
    "Muse",
    "MiMo",
    "Nemotron",
    "Fable",
    "GLM",
    "Ergo",
    "Neon",
    "Qwen",
    "MiniMax",
    "Apertus",
    "Inkling",
    "Laguna",
    "TRELLIS",
    "Agentic",
];

fn split_words(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
        .flat_map(|w| w.split('\''))
        .flat_map(|w| w.split('.'))
        .flat_map(|w| w.split(','))
        .flat_map(|w| w.split(':'))
        .flat_map(|w| w.split('?'))
        .flat_map(|w| w.split('"'))
        .flat_map(|w| w.split('\''))
        .flat_map(|w| w.split('-'))
}

fn any_with_next<I: IntoIterator>(
    iter: I,
    mut pred: impl FnMut(I::Item, Option<&I::Item>) -> bool,
) -> bool {
    let mut it = iter.into_iter().peekable();
    while let Some(current) = it.next() {
        if pred(current, it.peek()) {
            return true;
        }
    }
    false
}

fn is_ai_topic(text: &str) -> bool {
    any_with_next(split_words(text), |current, next| {
        match (current, next.copied()) {
            (c, _) if AI_WORDS.contains(&c) => true,
            ("open", Some("weight")) => true,
            ("language", Some("model")) => true,
            ("vibe", Some(n)) if n.starts_with("code") => true,
            (c, _) if c.starts_with("LLM") => true,
            _ => false,
        }
    })
}

fn is_rust_topic(text: &str) -> bool {
    split_words(text).any(|word| word == "Rust")
}

static AI_ROBOT: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        include_bytes!("../svg/robot.svg").to_vec(),
    ))
});

static RUST: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        ImageFormat::Png,
        include_bytes!("../../assets/rust-logo-32x32.png").to_vec(),
    ))
});

fn maybe_icon(text: &str) -> Option<TitleIcon> {
    if is_ai_topic(text) {
        Some(TitleIcon::AI)
    } else if is_rust_topic(text) {
        Some(TitleIcon::Rust)
    } else {
        None
    }
}
