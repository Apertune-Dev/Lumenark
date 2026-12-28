//! Gettext-style process locale precedence on Linux.

/// Read the process locale without changing it. Invalid Unicode is treated as
/// an unavailable variable, and final tag validation happens in the resolver.
pub fn preferred_languages() -> Vec<String> {
    from_getter(|name| std::env::var(name).ok())
}

fn from_getter(mut get: impl FnMut(&str) -> Option<String>) -> Vec<String> {
    let base = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .find_map(|name| get(name).filter(|value| !value.trim().is_empty()));
    let Some(base) = base else {
        return Vec::new();
    };
    if is_neutral(&base) {
        return Vec::new();
    }
    if let Some(ordered) = get("LANGUAGE").filter(|value| !value.trim().is_empty()) {
        let languages: Vec<String> = ordered
            .split(':')
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .map(str::to_string)
            .collect();
        if !languages.is_empty() {
            return languages;
        }
    }
    vec![base]
}

fn is_neutral(value: &str) -> bool {
    let value = value.trim();
    let end = value.find(['.', '@']).unwrap_or(value.len());
    let base = &value[..end];
    base.eq_ignore_ascii_case("c") || base.eq_ignore_ascii_case("posix")
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::from_getter;

    fn preferences(variables: &[(&str, &str)]) -> Vec<String> {
        let variables: HashMap<&str, &str> = variables.iter().copied().collect();
        from_getter(|name| variables.get(name).map(|value| (*value).to_string()))
    }

    #[test]
    fn base_locale_uses_gettext_precedence() {
        assert_eq!(
            preferences(&[
                ("LC_ALL", "de_DE.UTF-8"),
                ("LC_MESSAGES", "fr"),
                ("LANG", "it")
            ]),
            ["de_DE.UTF-8"]
        );
        assert_eq!(
            preferences(&[("LC_ALL", ""), ("LC_MESSAGES", "fr_FR"), ("LANG", "it")]),
            ["fr_FR"]
        );
        assert_eq!(preferences(&[("LANG", "pt_BR")]), ["pt_BR"]);
        assert!(preferences(&[("LANGUAGE", "de")]).is_empty());
    }

    #[test]
    fn language_supplies_an_ordered_list_except_for_neutral_base() {
        assert_eq!(
            preferences(&[("LANG", "de_DE"), ("LANGUAGE", "fr:it: pt_BR")]),
            ["fr", "it", "pt_BR"]
        );
        assert_eq!(
            preferences(&[("LANG", "de_DE"), ("LANGUAGE", "::")]),
            ["de_DE"]
        );
        for base in ["C", "C.UTF-8", "POSIX", "posix@calendar"] {
            assert!(
                preferences(&[("LC_ALL", base), ("LANGUAGE", "de:fr")]).is_empty(),
                "{base}"
            );
        }
        // A neutral higher-priority variable wins over a non-neutral fallback.
        assert!(
            preferences(&[
                ("LC_ALL", ""),
                ("LC_MESSAGES", "C.UTF-8"),
                ("LANG", "de_DE"),
                ("LANGUAGE", "fr"),
            ])
            .is_empty()
        );
    }
}
