//! Simple themes
use gpui::{WindowAppearance, rgb};

mod light {
    pub const TEXT_COLOR: u32 = 0x444444;
    pub const TEXT_HOVER: u32 = 0x00000;
    pub const BACKGROUND_COLOR: u32 = 0xb3b3b3;
    pub const HOVER: u32 = 0xe0e4eb;
    pub const TEXT_INCREASING: u32 = 0x15803D;
    pub const TEXT_DECREASING: u32 = 0xd70000;
    pub const SURFACE: u32 = 0xf2f2f2;
    pub const BORDER: u32 = 0xb5bfc9;
    pub const COMMENT_BORDER: u32 = 0x8a9aa8;
    pub const ARTICLE_TEXT: u32 = 0xc6ebd9;
    pub const DIVIDER: u32 = 0xc0c4c8;
    pub const TITLE_BAR_BG: u32 = 0xcccccc;
    pub const POPOVER_BG: u32 = 0xffffff;
    pub const SELECTED: u32 = 0xcfe3fb;
    pub const COMMENT_BUBBLE: u32 = 0x336680;
    pub const BUTTON: u32 = 0xb3e6ff;
}

mod dark {
    pub const TEXT_COLOR: u32 = 0xbfbfbf;
    pub const TEXT_HOVER: u32 = 0xFFFFFF;
    pub const BACKGROUND_COLOR: u32 = 0x121212;
    pub const HOVER: u32 = 0x2A2A2A;
    pub const TEXT_INCREASING: u32 = 0x57e389;
    pub const TEXT_DECREASING: u32 = 0xed333b;
    pub const SURFACE: u32 = 0x1e1e1e;
    pub const BORDER: u32 = 0x3a3a3a;
    pub const COMMENT_BORDER: u32 = 0x4a4a4a;
    pub const ARTICLE_TEXT: u32 = 0x204060;
    pub const DIVIDER: u32 = 0x4f4f4f;
    pub const TITLE_BAR_BG: u32 = 0x262626;
    pub const POPOVER_BG: u32 = 0x808080;
    pub const SELECTED: u32 = 0x323232;
    pub const COMMENT_BUBBLE: u32 = 0xcc6699;
    pub const BUTTON: u32 = 0x1d3a49;
}

#[derive(Debug, Copy, Clone)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::BACKGROUND_COLOR,
            Theme::Light => light::BACKGROUND_COLOR,
        })
    }

    pub fn text_color(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::TEXT_COLOR,
            Theme::Light => light::TEXT_COLOR,
        })
    }

    pub fn hover(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::HOVER,
            Theme::Light => light::HOVER,
        })
    }

    pub fn text_increasing(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::TEXT_INCREASING,
            Theme::Light => light::TEXT_INCREASING,
        })
    }

    pub fn text_decreasing(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::TEXT_DECREASING,
            Theme::Light => light::TEXT_DECREASING,
        })
    }

    pub fn surface(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::SURFACE,
            Theme::Light => light::SURFACE,
        })
    }

    pub fn border(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::BORDER,
            Theme::Light => light::BORDER,
        })
    }

    pub fn comment_border(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::COMMENT_BORDER,
            Theme::Light => light::COMMENT_BORDER,
        })
    }

    pub fn article_text(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::ARTICLE_TEXT,
            Theme::Light => light::ARTICLE_TEXT,
        })
    }

    pub fn divider(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::DIVIDER,
            Theme::Light => light::DIVIDER,
        })
    }

    pub fn title_bar_bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::TITLE_BAR_BG,
            Theme::Light => light::TITLE_BAR_BG,
        })
    }

    pub fn popover_bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::POPOVER_BG,
            Theme::Light => light::POPOVER_BG,
        })
    }

    pub fn bg_selected(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::SELECTED,
            Theme::Light => light::SELECTED,
        })
    }

    pub fn text_hover(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::TEXT_HOVER,
            Theme::Light => light::TEXT_HOVER,
        })
    }

    pub fn comment_bubble(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::COMMENT_BUBBLE,
            Theme::Light => light::COMMENT_BUBBLE,
        })
    }

    pub fn button(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => dark::BUTTON,
            Theme::Light => light::BUTTON,
        })
    }
}

// impl Global for Theme {}

impl From<WindowAppearance> for Theme {
    fn from(appearance: WindowAppearance) -> Self {
        match appearance {
            WindowAppearance::Light => Self::Light,
            WindowAppearance::VibrantLight => Self::Light,
            WindowAppearance::Dark => Self::Dark,
            WindowAppearance::VibrantDark => Self::Dark,
        }
    }
}
