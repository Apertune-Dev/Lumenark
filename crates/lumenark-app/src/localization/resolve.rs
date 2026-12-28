//! Pure language-tag normalization and catalog resolution.
//!
//! The resolver matches ordered language preferences (from the OS, later from
//! the Settings preference) against the available catalogs: exact match first,
//! then registered aliases, then progressive rightmost-subtag truncation.
//! English is only the final fallback after every preference has failed; it can
//! also match normally, for example when `en-US` truncates to `en`.

use std::collections::{HashMap, HashSet};

use unic_langid::LanguageIdentifier;

/// The tag of the English source catalog and final fallback.
pub const SOURCE_TAG: &str = "en";

/// Normalize an OS-provided language tag for comparison.
///
/// Replaces `_` with `-`, removes codeset (`.UTF-8`) and modifier (`@euro`)
/// suffixes, and lowercases, because matching is case-insensitive. Returns
/// `None` for empty or malformed tags and the neutral `C`/`POSIX` locales,
/// which the OS reports when no language is configured.
pub fn normalize_tag(raw: &str) -> Option<String> {
    let tag = raw.trim();
    if tag.is_empty() {
        return None;
    }
    // A codeset or modifier starts at the first `.` or `@`.
    let end = tag.find(['.', '@']).unwrap_or(tag.len());
    let tag = tag[..end].replace('_', "-");
    if tag.eq_ignore_ascii_case("c") || tag.eq_ignore_ascii_case("posix") {
        return None;
    }
    let normalized = tag.to_ascii_lowercase();
    valid_subtags(&normalized).then_some(normalized)
}

/// Check variant syntax and uniqueness in their BCP 47 positions.
///
/// `unic-langid` 0.9 accepts a four-letter variant even though BCP 47 requires
/// a four-character variant to start with a digit, and its parser deduplicates
/// repeated variants instead of rejecting them. Script and region subtags are
/// skipped before checking variants so `en-abcd` remains a valid script tag
/// while `en-US-abcd` is rejected as a malformed variant.
fn valid_variants(tag: &str) -> bool {
    let subtags: Vec<&str> = tag.split('-').collect();
    let mut position = 1;
    if subtags.get(position).is_some_and(|subtag| {
        subtag.len() == 4 && subtag.bytes().all(|byte| byte.is_ascii_alphabetic())
    }) {
        position += 1;
    }
    if subtags.get(position).is_some_and(|subtag| {
        (subtag.len() == 2 && subtag.bytes().all(|byte| byte.is_ascii_alphabetic()))
            || (subtag.len() == 3 && subtag.bytes().all(|byte| byte.is_ascii_digit()))
    }) {
        position += 1;
    }
    let mut variants: Vec<&str> = Vec::new();
    for subtag in &subtags[position..] {
        let valid_shape = ((5..=8).contains(&subtag.len())
            || (subtag.len() == 4 && subtag.as_bytes()[0].is_ascii_digit()))
            && subtag.bytes().all(|byte| byte.is_ascii_alphanumeric());
        if !valid_shape
            || variants
                .iter()
                .any(|seen| seen.eq_ignore_ascii_case(subtag))
        {
            return false;
        }
        variants.push(subtag);
    }
    true
}

/// Whether a tag is a valid Unicode language identifier, the BCP 47 profile
/// accepted by Fluent's `LanguageIdentifier`.
///
/// The parser enforces the language, script, region, and variant grammar,
/// supplemented by [`valid_variants`] for the variant cases it accepts too
/// loosely. One- and four-letter language subtags and incomplete extensions
/// are rejected. Extensions and private-use-only tags are outside the kernel's
/// supported profile. Underscores are OS locale separators, not BCP 47
/// separators, and are normalized by [`normalize_tag`] before validation.
pub fn valid_subtags(tag: &str) -> bool {
    !tag.is_empty()
        && tag
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        && valid_variants(tag)
        && tag.parse::<LanguageIdentifier>().is_ok()
}

/// How the resolved catalog relates to the preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchKind {
    /// The complete normalized preference matched a catalog.
    Exact,
    /// A registered alias target matched, with or without truncation.
    Alias,
    /// A progressively less specific tag matched, without an alias.
    Truncated,
    /// No preference matched; English is the final fallback.
    FinalFallback,
}

/// The outcome of resolving preferences against the available catalogs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    /// The normalized tag of the resolved catalog.
    pub tag: String,
    /// How the resolution matched.
    pub kind: MatchKind,
}

/// Errors of a catalog index.
#[derive(Debug, thiserror::Error)]
pub enum CatalogIndexError {
    /// A tag is not in normalized form.
    #[error("catalog tag `{0}` is not a normalized language tag")]
    InvalidTag(String),
    /// An alias is not in normalized form.
    #[error("alias `{0}` is not a normalized language tag")]
    InvalidAlias(String),
    /// An alias target is not in normalized form.
    #[error("target `{target}` of alias `{alias}` is not a normalized language tag")]
    InvalidAliasTarget {
        /// The alias whose target is invalid.
        alias: String,
        /// The invalid target.
        target: String,
    },
    /// An alias points to itself.
    #[error("alias `{0}` points to its own tag")]
    AliasPointsToSelf(String),
    /// An alias collides with an available catalog tag.
    #[error("alias `{0}` collides with a catalog tag")]
    AliasCollidesWithTag(String),
    /// Two entries register the same alias name.
    #[error("alias `{0}` is registered twice")]
    DuplicateAlias(String),
}

/// The catalogs available for resolution: loaded tags and registered aliases.
///
/// Alias targets may name catalogs that are not available (registered but not
/// loaded); they simply never match.
#[derive(Clone, Debug, Default)]
pub struct CatalogIndex {
    available: HashSet<String>,
    aliases: HashMap<String, String>,
}

impl CatalogIndex {
    /// Build an index of available normalized tags and `alias -> target` pairs.
    pub fn new(
        available: impl IntoIterator<Item = String>,
        aliases: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Self, CatalogIndexError> {
        let mut available_set = HashSet::new();
        for tag in available {
            if normalize_tag(&tag).as_deref() != Some(tag.as_str()) || !valid_subtags(&tag) {
                return Err(CatalogIndexError::InvalidTag(tag));
            }
            available_set.insert(tag);
        }
        let mut alias_map = HashMap::new();
        for (alias, target) in aliases {
            if normalize_tag(&alias).as_deref() != Some(alias.as_str()) || !valid_subtags(&alias) {
                return Err(CatalogIndexError::InvalidAlias(alias));
            }
            if normalize_tag(&target).as_deref() != Some(target.as_str()) || !valid_subtags(&target)
            {
                return Err(CatalogIndexError::InvalidAliasTarget { alias, target });
            }
            if alias == target {
                return Err(CatalogIndexError::AliasPointsToSelf(alias));
            }
            if available_set.contains(&alias) {
                return Err(CatalogIndexError::AliasCollidesWithTag(alias));
            }
            if alias_map.insert(alias.clone(), target).is_some() {
                return Err(CatalogIndexError::DuplicateAlias(alias));
            }
        }
        Ok(Self {
            available: available_set,
            aliases: alias_map,
        })
    }

    /// Whether a catalog with this normalized tag is available.
    pub fn is_available(&self, tag: &str) -> bool {
        self.available.contains(tag)
    }

    /// The registered alias target of a tag, if any.
    pub fn alias_target(&self, tag: &str) -> Option<&str> {
        self.aliases.get(tag).map(String::as_str)
    }
}

/// Resolve ordered language preferences to an available catalog.
///
/// For each preference in order, try its registered alias target and the
/// complete tag, then remove the rightmost subtag and repeat. The first
/// preference with a matching catalog wins. Only after every preference fails
/// is English (`en`) the final fallback; English is never inserted as a
/// candidate between preferences.
pub fn resolve_catalog(preferences: &[&str], index: &CatalogIndex) -> Resolution {
    for raw in preferences {
        let Some(preference) = normalize_tag(raw) else {
            continue;
        };
        let mut current = preference.as_str();
        let mut truncated = false;
        loop {
            // Registered alias first, then the tag itself.
            let alias = index.alias_target(current);
            for candidate in alias.into_iter().chain(std::iter::once(current)) {
                if index.is_available(candidate) {
                    let kind = if !truncated && candidate == preference {
                        MatchKind::Exact
                    } else if Some(candidate) == alias {
                        MatchKind::Alias
                    } else {
                        MatchKind::Truncated
                    };
                    return Resolution {
                        tag: candidate.to_string(),
                        kind,
                    };
                }
            }
            match current.rsplit_once('-') {
                Some((head, _)) if !head.is_empty() => {
                    current = head;
                    truncated = true;
                }
                _ => break,
            }
        }
    }
    Resolution {
        tag: SOURCE_TAG.to_string(),
        kind: MatchKind::FinalFallback,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_index(available: &[&str], aliases: &[(&str, &str)]) -> CatalogIndex {
        CatalogIndex::new(
            available.iter().map(|tag| (*tag).to_string()),
            aliases
                .iter()
                .map(|(alias, target)| ((*alias).to_string(), (*target).to_string())),
        )
        .unwrap()
    }

    fn resolve(preferences: &[&str], index: &CatalogIndex) -> Resolution {
        resolve_catalog(preferences, index)
    }

    #[test]
    fn normalizes_os_tags() {
        assert_eq!(normalize_tag("de_DE.UTF-8@euro").as_deref(), Some("de-de"));
        assert_eq!(normalize_tag("EN_us").as_deref(), Some("en-us"));
        assert_eq!(normalize_tag("pt-BR").as_deref(), Some("pt-br"));
        assert_eq!(normalize_tag("  fr  ").as_deref(), Some("fr"));
        assert_eq!(normalize_tag("sr_RS@latin").as_deref(), Some("sr-rs"));
    }

    #[test]
    fn ignores_neutral_and_empty_tags() {
        assert_eq!(normalize_tag("C"), None);
        assert_eq!(normalize_tag("C.UTF-8"), None);
        assert_eq!(normalize_tag("POSIX"), None);
        assert_eq!(normalize_tag("posix"), None);
        assert_eq!(normalize_tag(""), None);
        assert_eq!(normalize_tag("   "), None);
        assert_eq!(normalize_tag(".UTF-8"), None);
        assert_eq!(normalize_tag("de--AT"), None);
    }

    #[test]
    fn validates_subtag_shape() {
        assert!(valid_subtags("en"));
        assert!(valid_subtags("pt-br"));
        assert!(valid_subtags("zh-hans"));
        assert!(valid_subtags("es-419"));
        assert!(valid_subtags("en-abcd")); // Four-letter script, not a variant.
        assert!(valid_subtags("en-1996")); // Digit-first four-character variant.
        assert!(valid_subtags("sl-rozaj-biske"));
        assert!(!valid_subtags(""));
        assert!(!valid_subtags("-en"));
        assert!(!valid_subtags("en-"));
        assert!(!valid_subtags("e1"));
        assert!(!valid_subtags("en-toolongsubtag"));
        assert!(!valid_subtags("en_us"));
        // These have plausible characters but invalid language, extension, or
        // variant grammar. unic-langid alone accepts the malformed variant cases.
        for tag in [
            "a",
            "abcd",
            "en-a",
            "de-at!",
            "en-US-abcd",
            "en-1996-1996",
            "en-US-1996-1996",
        ] {
            assert!(!valid_subtags(tag), "{tag}");
            assert_eq!(normalize_tag(tag), None, "{tag}");
        }
    }

    #[test]
    fn exact_match_wins() {
        let index = make_index(&["en", "pt-br", "pt"], &[]);
        let resolution = resolve(&["pt-BR"], &index);
        assert_eq!(resolution.tag, "pt-br");
        assert_eq!(resolution.kind, MatchKind::Exact);
    }

    #[test]
    fn truncates_rightmost_subtags() {
        let index = make_index(&["en", "de"], &[]);
        let resolution = resolve(&["de-AT"], &index);
        assert_eq!(resolution.tag, "de");
        assert_eq!(resolution.kind, MatchKind::Truncated);

        let index = make_index(&["en", "zh"], &[]);
        let resolution = resolve(&["zh-Hans-CN"], &index);
        assert_eq!(resolution.tag, "zh");
        assert_eq!(resolution.kind, MatchKind::Truncated);
    }

    #[test]
    fn registered_aliases_match_before_truncation() {
        let index = make_index(
            &["en", "nb", "zh", "ro"],
            &[("no", "nb"), ("cmn", "zh"), ("mo", "ro")],
        );
        for (preference, expected) in [("no", "nb"), ("cmn", "zh"), ("mo", "ro")] {
            let resolution = resolve(&[preference], &index);
            assert_eq!(resolution.tag, expected, "preference {preference}");
            assert_eq!(resolution.kind, MatchKind::Alias);
        }
        // An alias also applies after truncation of the preference.
        let resolution = resolve(&["cmn-Hans"], &index);
        assert_eq!(resolution.tag, "zh");
        assert_eq!(resolution.kind, MatchKind::Alias);
        // And with a regional tag that truncates to the aliased language.
        let resolution = resolve(&["ro-MD"], &index);
        assert_eq!(resolution.tag, "ro");
        assert_eq!(resolution.kind, MatchKind::Truncated);
    }

    #[test]
    fn alias_to_unavailable_catalog_does_not_match() {
        let index = make_index(&["en"], &[("no", "nb")]);
        let resolution = resolve(&["no"], &index);
        assert_eq!(resolution.tag, "en");
        assert_eq!(resolution.kind, MatchKind::FinalFallback);
    }

    #[test]
    fn ordered_preferences_with_english_installed() {
        // English is installed but must not short-circuit the list: the second
        // preference still selects German.
        let index = make_index(&["en", "de"], &[]);
        let resolution = resolve(&["fr-CA", "de-DE"], &index);
        assert_eq!(resolution.tag, "de");
        assert_eq!(resolution.kind, MatchKind::Truncated);
    }

    #[test]
    fn malformed_preferences_are_ignored_before_truncation() {
        let index = make_index(&["en", "de", "fr"], &[]);
        for preference in [
            "a",
            "abcd",
            "en-a",
            "de-AT!",
            "en-US-abcd",
            "en-1996-1996",
            "en-US-1996-1996",
        ] {
            // None may truncate to a valid prefix and beat the later preference.
            let resolution = resolve(&[preference, "fr-FR"], &index);
            assert_eq!(resolution.tag, "fr", "{preference}");
            assert_eq!(resolution.kind, MatchKind::Truncated, "{preference}");
            let resolution = resolve(&[preference], &index);
            assert_eq!(resolution.tag, "en", "{preference}");
            assert_eq!(resolution.kind, MatchKind::FinalFallback, "{preference}");
        }
    }

    #[test]
    fn english_is_only_the_final_fallback() {
        let index = make_index(&["en", "de"], &[]);
        // No preference matches: final fallback.
        let resolution = resolve(&["fr-CA", "es-MX"], &index);
        assert_eq!(resolution.tag, "en");
        assert_eq!(resolution.kind, MatchKind::FinalFallback);
        // English can also match normally through truncation.
        let resolution = resolve(["en-US"].as_slice(), &index);
        assert_eq!(resolution.tag, "en");
        assert_eq!(resolution.kind, MatchKind::Truncated);
        // A later preference can still match English normally.
        let resolution = resolve(&["xx", "en-US"], &index);
        assert_eq!(resolution.tag, "en");
        assert_eq!(resolution.kind, MatchKind::Truncated);
        // No preferences at all, or only neutral ones: final fallback.
        for preferences in [&[][..], &["C", "POSIX"][..]] {
            let resolution = resolve(preferences, &index);
            assert_eq!(resolution.tag, "en");
            assert_eq!(resolution.kind, MatchKind::FinalFallback);
        }
    }

    #[test]
    fn first_matching_preference_wins() {
        let index = make_index(&["en", "de", "fr"], &[]);
        let resolution = resolve(&["de-DE", "fr-FR"], &index);
        assert_eq!(resolution.tag, "de");
    }

    #[test]
    fn index_rejects_invalid_registration() {
        assert!(matches!(
            CatalogIndex::new(["EN".to_string()], []),
            Err(CatalogIndexError::InvalidTag(_))
        ));
        assert!(matches!(
            CatalogIndex::new(["en".to_string()], [("NO".to_string(), "en".to_string())]),
            Err(CatalogIndexError::InvalidAlias(_))
        ));
        for tag in ["a", "abcd", "en-a", "en-us-abcd", "en-1996-1996"] {
            assert!(matches!(
                CatalogIndex::new([tag.to_string()], []),
                Err(CatalogIndexError::InvalidTag(_))
            ));
            assert!(matches!(
                CatalogIndex::new(["en".to_string()], [(tag.to_string(), "en".to_string())]),
                Err(CatalogIndexError::InvalidAlias(_))
            ));
            assert!(matches!(
                CatalogIndex::new(["en".to_string()], [("no".to_string(), tag.to_string())]),
                Err(CatalogIndexError::InvalidAliasTarget { .. })
            ));
        }
        assert!(matches!(
            CatalogIndex::new(["en".to_string()], [("no".to_string(), "no".to_string())]),
            Err(CatalogIndexError::AliasPointsToSelf(_))
        ));
        assert!(matches!(
            CatalogIndex::new(
                ["en".to_string(), "no".to_string()],
                [("no".to_string(), "en".to_string())]
            ),
            Err(CatalogIndexError::AliasCollidesWithTag(_))
        ));
        assert!(matches!(
            CatalogIndex::new(
                ["en".to_string()],
                [
                    ("no".to_string(), "en".to_string()),
                    ("no".to_string(), "en".to_string())
                ]
            ),
            Err(CatalogIndexError::DuplicateAlias(_))
        ));
    }
}
