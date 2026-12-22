/// Sets the active application locale.
pub fn init_i18n(locale: &str) {
    let normalized = if locale.trim().is_empty() {
        "en"
    } else {
        locale.trim()
    };
    rust_i18n::set_locale(normalized);
}

#[cfg(test)]
mod tests {
    use rust_i18n::t;

    use super::init_i18n;

    #[test]
    fn test_default_locale_translations_load() {
        init_i18n("");
        assert_eq!(rust_i18n::available_locales!(), vec!["en"]);
        assert_eq!(t!("app.title"), "Rust GPUI Boilerplate");
        assert_eq!(
            t!("app.subtitle"),
            "Fast, lightweight, native desktop workspace"
        );
        assert_eq!(t!("sidebar.notes"), "Notes");
        assert_eq!(t!("sidebar.settings"), "Settings");
        assert_eq!(t!("notes.add"), "Add Note");
        assert_eq!(t!("notes.empty_error"), "Note title cannot be empty");
        assert_eq!(t!("theme.system"), "System");
        assert_eq!(t!("command.open_palette"), "Command Palette (Cmd+K)");
        assert_eq!(t!("settings.title"), "Preferences");

        init_i18n("fr");
        assert_eq!(t!("app.title"), "Rust GPUI Boilerplate");
        init_i18n("en");
    }
}
