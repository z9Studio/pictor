//! Pure domain models, settings, and typed errors independent of UI and I/O.

pub mod error;
pub mod picture;
pub mod settings;

pub use error::CoreError;
pub use picture::{Goal, OPACITIES, Picture, PictureId, Style};
pub use primitive::{Format, Placed};
pub use settings::{AppConfig, ThemePreference, WindowGeometry};
