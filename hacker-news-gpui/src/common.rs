//! Common functions.
use crate::{
    ApiClientState, CONFIG_FILE, Config, TokioRuntime, UrlHover, article::ArticleView,
    comment::CommentView, content::ContentEvent, theme::Theme,
};
use futures::{StreamExt as _, TryStreamExt as _};
use gpui::{
    App, AppContext, AsyncApp, ClickEvent, Div, Entity, Hsla, Image, SharedString, StyleRefinement,
    Window, div, http_client::Url, prelude::*, rems, rgb, svg,
};
use hacker_news_api::ItemKey;
use log::error;
use std::{
    borrow::Cow,
    sync::{Arc, LazyLock},
};

/// An embedded SVG comment image.
pub static COMMENT_IMAGE: LazyLock<Arc<Image>> = LazyLock::new(|| {
    Arc::new(Image::from_bytes(
        gpui::ImageFormat::Svg,
        include_bytes!("../assets/comment.svg").into(),
    ))
});

/// Create comment entities by fetching the remote comments and
/// creating a comment entity for each.
///
/// # Arguments
///
/// * `app` - A mutable reference to the asynchronous application.
/// * `article_entity` - The entity representing the article to which the comments belong.
///
/// # Returns
///
/// A vector of `Entity<CommentView>` representing the created comment entities.
///
pub async fn comment_entities(
    app: &mut AsyncApp,
    article_entity: Entity<ArticleView>,
    comment_ids: &[ItemKey],
) -> Vec<Entity<CommentView>> {
    let content_entity = app.read_entity(&article_entity, |article_view, _cx| {
        article_view.content_entity.clone()
    });
    app.update_entity(&content_entity, |_content_view, cx| {
        cx.emit(ContentEvent::Error(None));
    });
    let client = app.read_global(|client: &ApiClientState, _| client.0.clone());

    let item_stream = client
        .items(comment_ids)
        .into_stream()
        .filter_map(|comment_result| async move {
            match comment_result {
                Ok(comment) => Some(comment),
                Err(err) => {
                    error!("Failed to fetch comment: {err}");
                    None
                }
            }
        })
        .collect::<Vec<_>>();

    let tokio_runtime = app.read_global(|runtime: &TokioRuntime, _app: &App| runtime.runtime());
    let comment_items = tokio_runtime.spawn(item_stream).await.unwrap_or_default();

    comment_items
        .into_iter()
        .enumerate()
        .map(|(index, comment)| CommentView::new(app, comment, article_entity.clone(), index == 0))
        .collect()
}

/// Render the url with a unicode host if the url is using puny code.
pub fn url_punycode(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|parsed_url| {
            let host = parsed_url.host_str()?;
            let (host, result) = idna::domain_to_unicode(host);
            result.ok()?;

            Some(format!(
                "{}://{host}{}{}",
                parsed_url.scheme(),
                port_string(&parsed_url),
                parsed_url.path()
            ))
        })
        .unwrap_or_else(|| url.to_string())
}

/// Produce a port url part if the scheme and port combination are not standard.
fn port_string(parsed_url: &Url) -> Cow<'_, str> {
    let port: Cow<'_, str> = match parsed_url.port() {
        Some(80) if parsed_url.scheme() == "http" => "".into(),
        Some(443) if parsed_url.scheme() == "https" => "".into(),
        Some(port) => format!(":{port}").into(),
        None => "".into(),
    };
    port
}

pub fn hover_element(theme: Theme) -> impl Fn(StyleRefinement) -> StyleRefinement {
    move |style| style.text_color(brighten(theme.text_color().into(), 0.2))
}

pub fn save_config(config: Config) -> impl Future<Output = Result<(), anyhow::Error>> {
    hacker_news_config::save_config(config, CONFIG_FILE)
}

pub fn update_url(app: &mut App, url: Option<SharedString>) {
    let current_url = app.global::<UrlHover>();

    if url != current_url.0 {
        app.set_global(UrlHover(url));
    }
}

/// Brighten color
pub fn brighten(color: Hsla, amount: f32) -> Hsla {
    Hsla {
        l: (color.l + amount).clamp(0.0, 1.0),
        ..color
    }
}

// Comment header bar with close button
pub fn comment_close_bar(
    theme: Theme,
    click_handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .flex_row()
        .flex_1()
        .justify_end()
        .rounded_tl_md()
        .bg(theme.comment_border())
        .child(
            div()
                .flex()
                .m_1()
                .w(rems(1.2))
                .rounded_full()
                .border_x_1()
                .border_color(theme.comment_border())
                .cursor_pointer()
                .justify_center()
                .items_center()
                .bg(rgb(0x5e5c64))
                .hover(|style| style.bg(brighten(theme.comment_border().into(), 0.2)))
                .id("close-comments")
                .on_click(click_handler)
                .child(
                    svg()
                        .data(include_bytes!("../svg/close.svg"))
                        .size(rems(1.0))
                        .text_color(theme.text_color()),
                ),
        )
        .child("")
}
