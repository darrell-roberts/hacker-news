//! Simple themes
use gpui::{WindowAppearance, rgb};

#[derive(Debug, Copy, Clone)]
pub enum Theme {
    Dark,
    Light,
}

impl Theme {
    pub fn bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x121212,
            Theme::Light => 0xB3B3B3,
        })
    }

    pub fn text_color(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0xBFBFBF,
            Theme::Light => 0,
        })
    }

    pub fn hover(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x2A2A2A,
            Theme::Light => 0xE0E4EB,
        })
    }

    pub fn text_increasing(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x57E389,
            Theme::Light => 0x15803D,
        })
    }

    pub fn text_decreasing(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0xED333B,
            Theme::Light => 0xD70000,
        })
    }

    pub fn surface(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x1E1E1E,
            Theme::Light => 0xF2F2F2,
        })
    }

    pub fn border(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x3A3A3A,
            Theme::Light => 0xB5BFC9,
        })
    }

    pub fn comment_border(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x4A4A4A,
            Theme::Light => 0x8A9AA8,
        })
    }

    pub fn article_text(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x204060,
            Theme::Light => 0xC6EBD9,
        })
    }

    pub fn divider(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x4F4F4F,
            Theme::Light => 0xC0C4C8,
        })
    }

    pub fn title_bar_bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x262626,
            Theme::Light => 0xCCCCCC,
        })
    }

    pub fn popover_bg(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x808080,
            Theme::Light => 0xFFFFFF,
        })
    }

    pub fn bg_selected(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x323232,
            Theme::Light => 0xCFE3FB,
        })
    }

    pub fn text_hover(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0xFFFFFF,
            Theme::Light => 0,
        })
    }

    pub fn comment_bubble(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0xCC6699,
            Theme::Light => 0x336680,
        })
    }

    pub fn button(&self) -> gpui::Rgba {
        rgb(match self {
            Theme::Dark => 0x1D3A49,
            Theme::Light => 0xB3E6FF,
        })
    }
}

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
