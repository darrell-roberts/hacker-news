//! Simple hacker news view.
use crate::{common::save_config, main_window::MainWindow};
use anyhow::Context as _;
use gpui::{
    Bounds, Global, Pixels, SharedString, WindowBounds, WindowDecorations, WindowKind,
    WindowOptions, point, px, size,
};
use gpui_platform::application;
use hacker_news_api::{ApiClient, ArticleType};
use hacker_news_config::{init_logger, load_config};
use log::error;
use platform_settings::FontData;
use serde::{Deserialize, Serialize};
use std::{ops::Deref, sync::Arc};
use tokio::runtime::{Handle, Runtime};

mod article;
mod article_body;
mod badge;
mod comment;
mod common;
mod content;
mod footer;
mod main_window;
mod pane;
mod resize_window;
mod rich_text;
mod scrollbar;
mod theme;
mod title_bar;

const CONFIG_FILE: &str = "hacker-news-dashboard.config";

#[derive(Clone)]
/// Wrapper for ApiClient so we can put it in global gpui app state.
pub struct ApiClientState(Arc<ApiClient>);

impl Deref for ApiClientState {
    type Target = ApiClient;

    fn deref(&self) -> &Self::Target {
        self.0.as_ref()
    }
}

impl Global for ApiClientState {}

#[derive(Debug, Copy, Clone, Serialize, Deserialize)]
/// The current selection for article category and total
pub struct ArticleSelection {
    /// Article category.
    pub viewing_article_type: ArticleType,
    /// Total articles to view.
    pub viewing_article_total: usize,
}

impl Default for ArticleSelection {
    fn default() -> Self {
        Self {
            viewing_article_type: Default::default(),
            viewing_article_total: 25,
        }
    }
}

// impl Global for ArticleSelection {}

/// Global state of url hover.
pub struct UrlHover(pub Option<SharedString>);

impl Global for UrlHover {}

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct Config {
    font_size: f32,
    selection: ArticleSelection,
}

impl Global for Config {}

#[derive(Debug)]
/// A font selection
pub struct Font {
    family_name: SharedString,
    size: Pixels,
}

impl From<FontData> for Font {
    fn from(font: FontData) -> Self {
        Self {
            family_name: font.family_name.into(),
            size: font.size.map(f32::from).unwrap_or_else(|| 12.0).into(),
        }
    }
}

#[derive(Debug)]
/// User defined system fonts
pub struct DefaultFonts {
    system_ui: Font,
    monospace: Font,
}

impl Global for DefaultFonts {}

/// Tokio runtime for async tasks that use tokio
pub struct TokioRuntime(Arc<Runtime>);

impl TokioRuntime {
    /// Get the runtime handle
    pub fn handle(&self) -> &Handle {
        self.0.handle()
    }

    /// Get a reference counted runtime.
    pub fn runtime(&self) -> Arc<Runtime> {
        self.0.clone()
    }
}

impl Global for TokioRuntime {}

fn main() -> anyhow::Result<()> {
    init_logger("hacker-news-dashboard")?;
    let config = load_config::<Config>(CONFIG_FILE).ok();
    let client = Arc::new(hacker_news_api::ApiClient::new()?);
    let tokio_runtime = TokioRuntime(Arc::new(tokio_runtime()?));

    application().run(move |app| {
        app.set_global(tokio_runtime);
        app.set_global(ApiClientState(client));
        app.set_global(UrlHover(None));
        app.set_global(default_system_fonts(config.as_ref()));
        app.set_global(config.unwrap_or(Config {
            font_size: 12.0,
            selection: Default::default(),
        }));
        app.activate(true);

        app.on_window_closed(|app, _window_id| {
            app.quit();
        })
        .detach();

        // Write back changes made to config to disk.
        app.observe_global::<Config>(|cx| {
            let config = *cx.global::<Config>();
            let tokio_runtime = cx.global::<TokioRuntime>().handle();
            tokio_runtime.spawn(async move {
                if let Err(err) = save_config(config).await {
                    error!("Failed to save config: {err}");
                }
            });
        })
        .detach();

        // Clamp the preferred window size to the primary display so the window
        // never opens larger than (and therefore partially outside of) the
        // visible desktop.
        let preferred = size(px(1900.), px(1200.));
        let window_size = app.primary_display().map_or(preferred, |display| {
            let available = display.bounds().size;
            size(
                preferred.width.min(available.width),
                preferred.height.min(available.height),
            )
        });

        app.open_window(
            WindowOptions {
                titlebar: Some(gpui::TitlebarOptions {
                    title: Some("Hacker News Live".into()),
                    traffic_light_position: Some(point(px(9.), px(9.))),
                    appears_transparent: true,
                }),
                window_decorations: Some(WindowDecorations::Client),
                window_min_size: Some(size(px(400.), px(800.))),
                is_movable: true,
                window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                    None,
                    window_size,
                    app,
                ))),
                show: true,
                focus: true,
                kind: WindowKind::Normal,
                app_id: Some("io.github.darrellroberts.hacker-news-dashboard".into()),
                ..Default::default()
            },
            MainWindow::new,
        )
        .detach();
    });

    Ok(())
}

#[cfg(target_os = "linux")]
fn default_system_fonts(config: Option<&Config>) -> DefaultFonts {
    use platform_settings::SystemFonts;

    let SystemFonts {
        default_ui,
        monospace,
    } = platform_settings::system_fonts();

    let default_font_size = 12.0.into();

    let mut system_ui = default_ui.map(Into::into).unwrap_or_else(|| Font {
        family_name: ".SystemUIFont".into(),
        size: default_font_size,
    });

    let mut monospace = monospace.map(Into::into).unwrap_or_else(|| Font {
        family_name: ".ZedMono".into(),
        size: default_font_size,
    });

    if let Some(user_font_size) = config.map(|c| c.font_size) {
        system_ui.size = user_font_size.into();
        monospace.size = user_font_size.into();
    }

    DefaultFonts {
        system_ui,
        monospace,
    }
}

#[cfg(not(target_os = "linux"))]
fn default_system_fonts(config: Option<&Config>) -> DefaultFonts {
    DefaultFonts {
        system_ui: Font {
            family_name: ".SystemUIFont".into(),
            size: config.map(|c| c.font_size).unwrap_or(14.0).into(),
        },
        monospace: Font {
            family_name: ".ZedMono".into(),
            size: config.map(|c| c.font_size).unwrap_or(14.0).into(),
        },
    }
}

fn tokio_runtime() -> anyhow::Result<Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .name("api runtime")
        .enable_all()
        .build()
        .context("Failed to create tokio runtime")
}
