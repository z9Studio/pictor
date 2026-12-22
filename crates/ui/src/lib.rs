//! Pure GPUI presentation layer: embedded assets, localization, theme, widgets, and the studio.

rust_i18n::i18n!("../../assets/locales", fallback = "en");

mod artboard;
pub mod assets;
pub mod i18n;
pub mod menu;
mod popover;
mod sidebar;
mod slider;
pub mod studio;
mod studio_actions;
mod studio_files;
mod studio_library;
mod studio_painting;
mod studio_render;
pub mod text_input;
mod text_input_ime;
mod text_input_render;
pub mod theme;
mod toolbar;
mod widgets;

pub use assets::EmbeddedAssets;
pub use i18n::init_i18n;
pub use menu::install_menu;
pub use studio::Studio;
pub use theme::apply_theme;
