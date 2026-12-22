use gpui::SharedString;
use rust_i18n::t;

/// The languages on offer, with their own names.
pub const LANGUAGES: [(&str, &str); 2] = [("en", "English"), ("vi", "Tiếng Việt")];

/// Sets the active application locale.
pub fn init_i18n(locale: &str) {
    let normalized = if locale.trim().is_empty() {
        "en"
    } else {
        locale.trim()
    };
    rust_i18n::set_locale(normalized);
}

/// Translates a text without variables.
pub(crate) fn tr(key: &str) -> SharedString {
    t!(key).into_owned().into()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::LANGUAGES;

    fn keys(yaml: &str) -> BTreeSet<String> {
        let mut section = "";
        yaml.lines()
            .filter_map(|line| {
                let (key, _) = line.split_once(':')?;
                if line.starts_with(' ') {
                    return Some(format!("{section}.{}", key.trim()));
                }
                section = key;
                None
            })
            .collect()
    }

    #[test]
    fn languages_translate_the_same_texts() {
        let offered: Vec<_> = LANGUAGES.iter().map(|(code, _)| *code).collect();
        let mut found = rust_i18n::available_locales!();
        found.sort_unstable();
        assert_eq!(found, offered);
        let en = keys(include_str!("../../../assets/locales/en.yml"));
        assert!(en.contains("action.stop"));
        assert_eq!(en, keys(include_str!("../../../assets/locales/vi.yml")));
        for style in app_core::Style::ALL {
            assert!(en.contains(&format!("style.{}", style.key())));
        }
    }
}
