use app_core::ThemePreference;
use gpui::{App, Global, Hsla, WindowAppearance, rgb};

/// Semantic color palette for the pure-GPUI interface.
#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub background: Hsla,
    pub sidebar: Hsla,
    /// Popovers and other things that float above the background.
    pub surface: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    pub border: Hsla,
    pub foreground: Hsla,
    pub muted_foreground: Hsla,
    pub accent: Hsla,
    pub accent_foreground: Hsla,
}

impl ThemeColors {
    /// Default light color palette.
    #[must_use]
    pub fn light() -> Self {
        Self {
            background: rgb(0x00FF_FFFF).into(),
            sidebar: rgb(0x00F6_F7F9).into(),
            surface: rgb(0x00FF_FFFF).into(),
            hover: rgb(0x00ED_EFF2).into(),
            selected: rgb(0x00E1_E5EA).into(),
            border: rgb(0x00E3_E6EA).into(),
            foreground: rgb(0x0024_272C).into(),
            muted_foreground: rgb(0x006A_7079).into(),
            accent: rgb(0x001A_6FE8).into(),
            accent_foreground: rgb(0x00FF_FFFF).into(),
        }
    }

    /// Default dark color palette.
    #[must_use]
    pub fn dark() -> Self {
        Self {
            background: rgb(0x0022_2529).into(),
            sidebar: rgb(0x001B_1D21).into(),
            surface: rgb(0x002C_3036).into(),
            hover: rgb(0x002A_2D33).into(),
            selected: rgb(0x0036_3B43).into(),
            border: rgb(0x0039_3E46).into(),
            foreground: rgb(0x00EC_EEF0).into(),
            muted_foreground: rgb(0x009C_A2AB).into(),
            accent: rgb(0x003D_8BFF).into(),
            accent_foreground: rgb(0x00FF_FFFF).into(),
        }
    }
}

/// Global GPUI theme state.
#[derive(Debug, Clone, Copy)]
pub struct AppTheme {
    pub colors: ThemeColors,
}

impl Global for AppTheme {}

/// Returns the active theme colors from GPUI global state.
#[must_use]
pub fn theme(cx: &App) -> ThemeColors {
    cx.try_global::<AppTheme>()
        .map_or_else(ThemeColors::dark, |t| t.colors)
}

/// Applies the user's [`ThemePreference`] to the global GPUI theme.
pub fn apply_theme(pref: ThemePreference, cx: &mut App) {
    let colors = match pref {
        ThemePreference::Light => ThemeColors::light(),
        ThemePreference::Dark => ThemeColors::dark(),
        ThemePreference::System => match cx.window_appearance() {
            WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeColors::light(),
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeColors::dark(),
        },
    };
    cx.set_global(AppTheme { colors });
}
