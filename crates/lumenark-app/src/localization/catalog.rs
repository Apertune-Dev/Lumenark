//! Fluent catalogs: metadata, loading, and validation. `files.rs` finds the
//! catalogs that are files next to the app or of the user.
//!
//! Every catalog declares its metadata twice on purpose: in its
//! [`CatalogEntry`] registry metadata and in the file header (`# lumenark: ...`
//! lines). Loading cross-checks both declarations, so drift between code and
//! catalog fails loudly instead of shipping wrong metadata. The header
//! preserves the origin, review, and technical metadata of the catalog.
//!
//! Metadata has four independent axes: the permanent origin (`english-source`,
//! `ai-assisted`, `human`), the current native-review status (`unreviewed`,
//! `reviewed`), the current technical status (`unvalidated`, `validated`), and
//! the Unicode script with an optional variant and the ltr/rtl direction.
//! Only technically validated catalogs that load are available; unvalidated or
//! broken catalogs are hidden. Review never controls availability, only the
//! selector label ([`CatalogMetadata::selector_label_id`]), which covers the
//! complete origin/review matrix. The English source must be exactly
//! `reviewed` and `validated`; any other combination is invalid and rejected by
//! metadata validation.
//!
//! The kernel validates message IDs, duplicates, named-argument shapes, and
//! source-catalog completeness against the [`MessageRegistry`]. Terms,
//! attributes, numeric literals, and function, message, and term references are
//! rejected for now; the vertical slice does not need them. Numeric arguments
//! are supported, but numeric literals are excluded until Fluent has a checked
//! formatting path that cannot panic on extreme precision.

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use fluent_syntax::ast;
use unic_langid::LanguageIdentifier;

use super::messages::{ArgValue, MessageArgs, MessageId, MessageRegistry};
use super::resolve::{SOURCE_TAG, normalize_tag, valid_subtags};
use super::safety::{
    AstContext, SafetyError, ScannedSource, catalog_error, decode_source, scan_error, scan_source,
    validate_metadata_value,
};

/// The prefix of catalog metadata lines in a `.ftl` file.
const HEADER_PREFIX: &str = "# lumenark:";
const HEADER_LINE_PREFIX: &str = "# lumenark: ";
const MAX_HEADER_LINE_BYTES: usize = 512;
const MAX_HEADER_FIELDS: usize = 16;
const MAX_TAG_BYTES: usize = 64;
const MAX_AUTONYM_SCALARS: usize = 128;
const MAX_AUTONYM_BYTES: usize = 256;
const MAX_METADATA_VALUE_BYTES: usize = 64;

/// The text direction a catalog declares.
///
/// `Rtl` is exercised by tests and needed by the catalog increments; no
/// production catalog declares it yet.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Left-to-right text.
    Ltr,
    /// Right-to-left text.
    Rtl,
}

impl Direction {
    /// The metadata value of the direction.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Ltr => "ltr",
            Direction::Rtl => "rtl",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "ltr" => Some(Direction::Ltr),
            "rtl" => Some(Direction::Rtl),
            _ => None,
        }
    }
}

/// The permanent origin of a catalog.
///
/// `AiAssisted` and `Human` are exercised by tests and needed by the catalog
/// increments; the only production catalog is the English source.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The complete English source catalog.
    EnglishSource,
    /// An AI-assisted translation.
    AiAssisted,
    /// A human translation.
    Human,
}

impl Origin {
    /// The metadata value of the origin.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::EnglishSource => "english-source",
            Origin::AiAssisted => "ai-assisted",
            Origin::Human => "human",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "english-source" => Some(Origin::EnglishSource),
            "ai-assisted" => Some(Origin::AiAssisted),
            "human" => Some(Origin::Human),
            _ => None,
        }
    }
}

/// The current native-review status of a catalog. Review does not control
/// availability; it only selects the selector label.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Review {
    /// Not natively reviewed yet.
    Unreviewed,
    /// Natively reviewed.
    Reviewed,
}

impl Review {
    /// The metadata value of the review status.
    pub fn as_str(self) -> &'static str {
        match self {
            Review::Unreviewed => "unreviewed",
            Review::Reviewed => "reviewed",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "unreviewed" => Some(Review::Unreviewed),
            "reviewed" => Some(Review::Reviewed),
            _ => None,
        }
    }
}

/// The current technical status of a catalog. Only technically validated
/// catalogs that load are available; unvalidated or broken catalogs are hidden.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Technical {
    /// Not technically validated; the catalog is hidden.
    Unvalidated,
    /// Technically validated.
    Validated,
}

impl Technical {
    /// The metadata value of the technical status.
    pub fn as_str(self) -> &'static str {
        match self {
            Technical::Unvalidated => "unvalidated",
            Technical::Validated => "validated",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        match value {
            "unvalidated" => Some(Technical::Unvalidated),
            "validated" => Some(Technical::Validated),
            _ => None,
        }
    }
}

/// The metadata every catalog declares, in the registry entry and the header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogMetadata {
    /// The normalized BCP 47 tag of the catalog, e.g. `en`.
    pub tag: String,
    /// The language's own name, shown in the language selector.
    pub autonym: String,
    /// The Unicode script of the catalog as an ISO 15924 code, e.g. `Latn` or
    /// `Arab`. An orthography that is not a Unicode script, such as Shahmukhi,
    /// goes in `variant` instead.
    pub script: String,
    /// An optional variant of the script, e.g. `Shahmukhi` for Western Punjabi.
    pub variant: Option<String>,
    /// The text direction of the catalog.
    pub direction: Direction,
    /// The permanent origin of the catalog.
    pub origin: Origin,
    /// The current native-review status of the catalog.
    pub review: Review,
    /// The current technical status of the catalog.
    pub technical: Technical,
}

/// Errors of catalog metadata.
#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    /// The tag is not a normalized BCP 47 tag.
    #[error("catalog tag `{0}` is not a normalized BCP 47 language tag")]
    InvalidTag(String),
    /// The autonym is empty.
    #[error("catalog `{tag}` has an empty autonym")]
    EmptyAutonym {
        /// The catalog tag.
        tag: String,
    },
    /// The script is empty or not an ISO 15924 code shape.
    #[error("catalog `{tag}` has an empty or invalid script")]
    EmptyScript {
        /// The catalog tag.
        tag: String,
    },
    /// The variant is empty.
    #[error("catalog `{tag}` has an empty variant")]
    EmptyVariant {
        /// The catalog tag.
        tag: String,
    },
    /// A metadata value exceeds its byte limit.
    #[error("catalog metadata `{field}` is {actual} bytes; the limit is {limit}")]
    ValueTooLong {
        /// The metadata field.
        field: &'static str,
        /// The measured raw value size.
        actual: usize,
        /// The normative limit.
        limit: usize,
    },
    /// The autonym exceeds its Unicode scalar limit.
    #[error("catalog autonym has {actual} Unicode scalar values; the limit is {limit}")]
    AutonymTooLong {
        /// The measured scalar count.
        actual: usize,
        /// The normative limit.
        limit: usize,
    },
    /// A metadata value contains forbidden Unicode.
    #[error("catalog metadata `{field}` is unsafe: {reason}")]
    InvalidValue {
        /// The metadata field.
        field: &'static str,
        /// A bounded reason containing no raw value.
        reason: String,
    },
    /// A metadata value has forbidden surrounding whitespace.
    #[error("catalog metadata `{field}` has non-canonical whitespace")]
    NonCanonicalValue {
        /// The metadata field.
        field: &'static str,
    },
    /// The English source with a review or technical status other than
    /// `reviewed` and `validated`.
    #[error(
        "catalog `{tag}` has origin `english-source` with review `{review}` and technical `{technical}`; the English source must be `reviewed` and `validated`"
    )]
    InvalidEnglishSource {
        /// The catalog tag.
        tag: String,
        /// The declared review status.
        review: &'static str,
        /// The declared technical status.
        technical: &'static str,
    },
}

/// Render at most 32 scalar values with every non-ASCII/control value escaped.
/// This bounds registry-side diagnostics even when a caller constructed invalid
/// metadata programmatically rather than through the catalog loader.
fn diagnostic_text(value: &str) -> String {
    let mut output = String::new();
    for character in value.chars().take(32) {
        if character.is_ascii() && !character.is_ascii_control() {
            output.push(character);
        } else if write!(output, "\\u{{{:x}}}", character as u32).is_err() {
            break;
        }
    }
    output
}

fn validate_registry_value(field: &'static str, value: &str) -> Result<(), MetadataError> {
    validate_metadata_value(field, value, 0).map_err(|error| match error {
        SafetyError::NonCanonicalMetadata { .. } => MetadataError::NonCanonicalValue { field },
        other => MetadataError::InvalidValue {
            field,
            reason: other.to_string(),
        },
    })
}

impl CatalogMetadata {
    /// Check normalized tags, canonical raw values, and all normative metadata
    /// limits. Direction, origin, review, and technical status are typed.
    pub fn validate(&self) -> Result<(), MetadataError> {
        if self.tag.len() > MAX_TAG_BYTES {
            return Err(MetadataError::ValueTooLong {
                field: "tag",
                actual: self.tag.len(),
                limit: MAX_TAG_BYTES,
            });
        }
        let normalized = normalize_tag(&self.tag);
        if normalized.as_deref() != Some(self.tag.as_str()) || !valid_subtags(&self.tag) {
            return Err(MetadataError::InvalidTag(diagnostic_text(&self.tag)));
        }
        if self.autonym.len() > MAX_AUTONYM_BYTES {
            return Err(MetadataError::ValueTooLong {
                field: "autonym",
                actual: self.autonym.len(),
                limit: MAX_AUTONYM_BYTES,
            });
        }
        let autonym_scalars = self.autonym.chars().count();
        if autonym_scalars > MAX_AUTONYM_SCALARS {
            return Err(MetadataError::AutonymTooLong {
                actual: autonym_scalars,
                limit: MAX_AUTONYM_SCALARS,
            });
        }
        if self.autonym.trim().is_empty() {
            return Err(MetadataError::EmptyAutonym {
                tag: self.tag.clone(),
            });
        }
        validate_registry_value("autonym", &self.autonym)?;
        if self.script.len() > MAX_METADATA_VALUE_BYTES {
            return Err(MetadataError::ValueTooLong {
                field: "script",
                actual: self.script.len(),
                limit: MAX_METADATA_VALUE_BYTES,
            });
        }
        if self.script.len() != 4 || !self.script.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(MetadataError::EmptyScript {
                tag: self.tag.clone(),
            });
        }
        validate_registry_value("script", &self.script)?;
        if let Some(variant) = &self.variant {
            if variant.len() > MAX_METADATA_VALUE_BYTES {
                return Err(MetadataError::ValueTooLong {
                    field: "variant",
                    actual: variant.len(),
                    limit: MAX_METADATA_VALUE_BYTES,
                });
            }
            if variant.trim().is_empty() {
                return Err(MetadataError::EmptyVariant {
                    tag: self.tag.clone(),
                });
            }
            validate_registry_value("variant", variant)?;
        }
        // The English source is exactly reviewed and validated; any other
        // review or technical combination is invalid, not merely hidden.
        if self.origin == Origin::EnglishSource
            && (self.review != Review::Reviewed || self.technical != Technical::Validated)
        {
            return Err(MetadataError::InvalidEnglishSource {
                tag: self.tag.clone(),
                review: self.review.as_str(),
                technical: self.technical.as_str(),
            });
        }
        Ok(())
    }

    /// The registered message that labels the autonym in the language
    /// selector. Only technically validated catalogs are visible; unvalidated
    /// catalogs are hidden and have no label. Review never controls availability.
    ///
    /// The complete matrix of visible states:
    ///
    /// - english-source + reviewed: `Source`
    /// - ai-assisted + unreviewed: `AI draft`
    /// - ai-assisted + reviewed: `AI-assisted · reviewed`
    /// - human + unreviewed: `Unreviewed`
    /// - human + reviewed: `Reviewed`
    ///
    /// english-source with any other review status is invalid and rejected by
    /// [`CatalogMetadata::validate`], so it never reaches the selector.
    pub fn selector_label_id(&self) -> Option<MessageId> {
        if self.technical != Technical::Validated {
            return None;
        }
        match (self.origin, self.review) {
            (Origin::EnglishSource, Review::Reviewed) => Some(MessageId::CatalogLabelSource),
            (Origin::AiAssisted, Review::Unreviewed) => Some(MessageId::CatalogLabelAiDraft),
            (Origin::AiAssisted, Review::Reviewed) => {
                Some(MessageId::CatalogLabelAiAssistedReviewed)
            }
            (Origin::Human, Review::Unreviewed) => Some(MessageId::CatalogLabelUnreviewed),
            (Origin::Human, Review::Reviewed) => Some(MessageId::CatalogLabelReviewed),
            (Origin::EnglishSource, Review::Unreviewed) => None,
        }
    }
}

/// A registered catalog: its metadata, aliases, and Fluent source.
#[derive(Clone)]
pub struct CatalogEntry {
    /// The declared metadata of the catalog.
    pub metadata: CatalogMetadata,
    /// Registered aliases that resolve to this catalog, e.g. `no` for `nb`.
    pub aliases: &'static [&'static str],
    /// The bytes of the catalog: embedded for English, read from a file for
    /// every other language. Invalid UTF-8 is rejected when loading.
    pub source: Cow<'static, [u8]>,
}

/// Errors of a catalog registry.
#[derive(Debug, thiserror::Error)]
pub enum CatalogRegistryError {
    /// Two entries share one tag.
    #[error("duplicate catalog tag `{0}`")]
    DuplicateTag(String),
    /// An entry's metadata is invalid.
    #[error("catalog metadata: {0}")]
    Metadata(#[from] MetadataError),
    /// An alias exceeds the normative byte limit.
    #[error("alias of catalog `{tag}` is {actual} bytes; the limit is {limit}")]
    AliasTooLong {
        /// The catalog tag.
        tag: String,
        /// The measured alias size.
        actual: usize,
        /// The normative limit.
        limit: usize,
    },
    /// An alias is not normalized.
    #[error("alias `{alias}` of catalog `{tag}` is not a normalized language tag")]
    InvalidAlias {
        /// The catalog tag.
        tag: String,
        /// The alias.
        alias: String,
    },
    /// An alias points to its own catalog.
    #[error("alias `{alias}` of catalog `{tag}` points to itself")]
    AliasPointsToSelf {
        /// The catalog tag.
        tag: String,
        /// The alias.
        alias: String,
    },
    /// An alias collides with a registered catalog tag.
    #[error("alias `{alias}` of catalog `{tag}` collides with a catalog tag")]
    AliasCollidesWithTag {
        /// The catalog tag.
        tag: String,
        /// The alias.
        alias: String,
    },
    /// Two entries register the same alias name.
    #[error("alias `{0}` is registered by more than one catalog")]
    DuplicateAlias(String),
    /// The English source catalog is missing or registered twice.
    #[error(
        "the English source catalog (`en`, origin `english-source`) must be registered exactly once"
    )]
    MissingSource,
    /// A catalog other than `en` claims the English-source origin.
    #[error("catalog `{0}` has origin `english-source`, but only `en` is the source catalog")]
    WrongSourceTag(String),
}

/// The registered catalogs of the app.
pub struct CatalogRegistry {
    entries: Vec<CatalogEntry>,
}

impl CatalogRegistry {
    /// Build a registry, validating metadata, tags, and aliases. Exactly one
    /// entry must be the English source catalog.
    pub fn new(entries: Vec<CatalogEntry>) -> Result<Self, CatalogRegistryError> {
        let mut tags = HashSet::new();
        let mut sources = 0;
        for entry in &entries {
            let tag = &entry.metadata.tag;
            entry.metadata.validate()?;
            if !tags.insert(tag.clone()) {
                return Err(CatalogRegistryError::DuplicateTag(tag.clone()));
            }
            if entry.metadata.origin == Origin::EnglishSource {
                sources += 1;
                if tag != SOURCE_TAG {
                    return Err(CatalogRegistryError::WrongSourceTag(tag.clone()));
                }
            }
        }
        if sources != 1 {
            return Err(CatalogRegistryError::MissingSource);
        }
        // Aliases are checked against the complete tag set, in a second pass.
        let mut aliases = HashSet::new();
        for entry in &entries {
            let tag = &entry.metadata.tag;
            for alias in entry.aliases {
                if alias.len() > MAX_TAG_BYTES {
                    return Err(CatalogRegistryError::AliasTooLong {
                        tag: tag.clone(),
                        actual: alias.len(),
                        limit: MAX_TAG_BYTES,
                    });
                }
                if normalize_tag(alias).as_deref() != Some(*alias) || !valid_subtags(alias) {
                    return Err(CatalogRegistryError::InvalidAlias {
                        tag: tag.clone(),
                        alias: diagnostic_text(alias),
                    });
                }
                if *alias == tag.as_str() {
                    return Err(CatalogRegistryError::AliasPointsToSelf {
                        tag: tag.clone(),
                        alias: (*alias).to_string(),
                    });
                }
                if tags.contains(*alias) {
                    return Err(CatalogRegistryError::AliasCollidesWithTag {
                        tag: tag.clone(),
                        alias: (*alias).to_string(),
                    });
                }
                if !aliases.insert((*alias).to_string()) {
                    return Err(CatalogRegistryError::DuplicateAlias((*alias).to_string()));
                }
            }
        }
        Ok(Self { entries })
    }

    /// Build the startup registry without letting an invalid optional catalog
    /// discard the valid English source or other valid catalogs.
    ///
    /// Automated catalog checks must use [`CatalogRegistry::new`], which stays
    /// strict and fails on every invalid entry. This startup variant accepts
    /// only entries that pass the same complete-registry validation, logging
    /// and skipping each invalid non-source entry. An invalid or missing
    /// English source, or any additional claim to its tag or origin, remains a
    /// hard error independent of entry order.
    pub fn new_skipping_invalid(entries: Vec<CatalogEntry>) -> Result<Self, CatalogRegistryError> {
        // Every claim to the source tag or origin is validated as one strict
        // subset before any optional entry is considered. Duplicate sources,
        // wrong-source tags, and invalid source metadata are therefore hard
        // errors independent of input order, never silently skipped entries.
        let (source_entries, optional_entries): (Vec<_>, Vec<_>) =
            entries.into_iter().partition(|entry| {
                entry.metadata.tag == SOURCE_TAG || entry.metadata.origin == Origin::EnglishSource
            });
        let mut accepted = Self::new(source_entries)?.entries;
        for entry in optional_entries {
            let mut candidate = accepted.clone();
            candidate.push(entry);
            match Self::new(candidate) {
                Ok(registry) => accepted = registry.entries,
                Err(error) => {
                    tracing::error!(%error, "Invalid optional catalog registration; skipping");
                }
            }
        }
        Ok(Self { entries: accepted })
    }

    /// Every registered catalog entry.
    pub fn entries(&self) -> &[CatalogEntry] {
        &self.entries
    }
}

/// Errors of loading and validating one catalog.
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    /// The registry metadata is invalid.
    #[error("invalid catalog metadata: {source}")]
    InvalidMetadata {
        /// The metadata error.
        source: MetadataError,
    },
    /// A metadata header line is malformed.
    #[error("catalog `{tag}`: malformed metadata header at byte {offset}")]
    MalformedHeader {
        /// The catalog tag.
        tag: String,
        /// The raw line offset.
        offset: usize,
    },
    /// A required metadata field is missing from the file header.
    #[error("catalog `{tag}`: the file header lacks the `{field}` metadata")]
    MissingHeaderField {
        /// The catalog tag.
        tag: String,
        /// The field.
        field: &'static str,
    },
    /// The file header declares an unknown metadata field.
    #[error("catalog `{tag}`: unknown metadata field at byte {offset}")]
    UnknownHeaderField {
        /// The catalog tag.
        tag: String,
        /// The raw line offset.
        offset: usize,
    },
    /// The file header declares one metadata field twice.
    #[error("catalog `{tag}`: the file header declares `{field}` twice")]
    DuplicateHeaderField {
        /// The catalog tag.
        tag: String,
        /// The field.
        field: String,
    },
    /// A metadata field has an invalid value.
    #[error("catalog `{tag}`: invalid value for metadata `{field}` at byte {offset}")]
    InvalidHeaderValue {
        /// The catalog tag.
        tag: String,
        /// The field.
        field: &'static str,
        /// The raw line offset.
        offset: usize,
    },
    /// A metadata field differs between the registry and the file header.
    #[error("catalog `{tag}`: metadata `{field}` differs between registry and header")]
    MetadataMismatch {
        /// The catalog tag.
        tag: String,
        /// The field.
        field: &'static str,
    },
    /// The Fluent syntax is malformed.
    #[error("catalog `{tag}`: malformed Fluent syntax: {reason}")]
    MalformedFluent {
        /// The catalog tag.
        tag: String,
        /// The parser errors.
        reason: String,
    },
    /// A message ID appears twice.
    #[error("catalog `{tag}`: duplicate message ID `{message}`")]
    DuplicateMessageId {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
    },
    /// A message ID is not registered.
    #[error("catalog `{tag}`: unknown message ID `{message}`")]
    UnknownMessageId {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
    },
    /// The source catalog omits a registered message.
    #[error("catalog `{tag}`: the source catalog lacks the registered message `{message}`")]
    MissingSourceMessage {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
    },
    /// A message references an argument that is not registered for it.
    #[error("catalog `{tag}`: message `{message}` uses the unregistered argument `{argument}`")]
    UnknownArgument {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
        /// The argument name.
        argument: String,
    },
    /// A message omits a registered argument.
    #[error("catalog `{tag}`: message `{message}` omits the required argument `{argument}`")]
    MissingArgument {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
        /// The argument name.
        argument: String,
    },
    /// A message has no value.
    #[error("catalog `{tag}`: message `{message}` has no value")]
    MissingValue {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
    },
    /// A select expression does not have exactly one default variant.
    #[error(
        "catalog `{tag}`: message `{message}` has a select expression without exactly one default variant"
    )]
    InvalidSelect {
        /// The catalog tag.
        tag: String,
        /// The message ID.
        message: String,
    },
    /// An entry kind the kernel does not support yet.
    #[error("catalog `{tag}`: {what} are not supported by the localization kernel yet")]
    UnsupportedEntry {
        /// The catalog tag.
        tag: String,
        /// What is unsupported.
        what: &'static str,
    },
    /// The bundle rejected the catalog.
    #[error("catalog `{tag}`: cannot load the bundle: {reason}")]
    Bundle {
        /// The catalog tag.
        tag: String,
        /// The reason.
        reason: String,
    },
    /// Untrusted source failed a bounded safety check.
    #[error("catalog `{tag}`: safety validation failed: {reason}")]
    Safety {
        /// The catalog tag.
        tag: String,
        /// A bounded reason containing no raw catalog input.
        reason: String,
    },
}

/// A catalog that passed validation and is available for formatting.
pub struct LoadedCatalog {
    metadata: CatalogMetadata,
    bundle: FluentBundle<FluentResource>,
    messages: HashSet<String>,
    skipped: usize,
}

impl LoadedCatalog {
    /// The declared metadata of the catalog.
    pub fn metadata(&self) -> &CatalogMetadata {
        &self.metadata
    }

    /// The number of messages that the catalog translates.
    pub fn message_count(&self) -> usize {
        self.messages.len()
    }

    /// The number of messages that do not fit this version of the app, so that
    /// English is used for them. Always 0 with [`Strictness::Complete`].
    pub fn skipped(&self) -> usize {
        self.skipped
    }

    /// Whether the catalog contains a message that can be used.
    pub fn has_message(&self, id: &str) -> bool {
        self.messages.contains(id)
    }

    /// Format a message of this catalog with its own locale's rules, so plural
    /// and select expressions follow the catalog that supplies the text.
    /// Returns `None` when the catalog does not contain the message or Fluent
    /// reports any formatting error, so the caller can use English rather than
    /// expose partial or otherwise invalid active-catalog text.
    pub fn format(&self, id: &str, args: &MessageArgs) -> Option<String> {
        if !self.has_message(id) {
            return None;
        }
        let message = self.bundle.get_message(id)?;
        let pattern = message.value()?;
        let mut fluent_args = FluentArgs::new();
        for (name, value) in args.entries() {
            match value {
                ArgValue::Text(text) => fluent_args.set(name, text),
                ArgValue::Number(number) => fluent_args.set(name, number),
            }
        }
        let mut errors = Vec::new();
        let text = self
            .bundle
            .format_pattern(pattern, Some(&fluent_args), &mut errors);
        if errors.is_empty() {
            Some(text.into_owned())
        } else {
            for error in errors {
                tracing::warn!(%error, %id, tag = %self.metadata.tag, "Formatting failed; trying English fallback");
            }
            None
        }
    }
}

/// The metadata declared in a catalog file header.
struct Header {
    metadata: CatalogMetadata,
}

fn known_header_field(key: &str) -> Option<&'static str> {
    match key {
        "tag" => Some("tag"),
        "autonym" => Some("autonym"),
        "script" => Some("script"),
        "variant" => Some("variant"),
        "direction" => Some("direction"),
        "origin" => Some("origin"),
        "review" => Some("review"),
        "technical" => Some("technical"),
        _ => None,
    }
}

fn malformed_header(tag: &str, offset: usize) -> CatalogError {
    CatalogError::MalformedHeader {
        tag: tag.to_string(),
        offset,
    }
}

/// Iterate raw lines with their byte offsets, excluding LF/CRLF terminators
/// from the line measurement required by the canonical header grammar.
fn raw_header_lines(source: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut offset = 0;
    source.split_inclusive('\n').map(move |line| {
        let start = offset;
        offset += line.len();
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        (start, content)
    })
}

/// Collect and bound metadata candidates before key or duplicate validation.
/// At most 17 lines are retained before the deterministic fail-fast error.
fn header_candidate_lines<'a>(
    tag: &str,
    source: &'a str,
) -> Result<Vec<(usize, &'a str, bool)>, CatalogError> {
    let mut lines = Vec::new();
    for (offset, line) in raw_header_lines(source) {
        let content = line.trim_start_matches([' ', '\t']);
        let indented_lookalike = content.len() != line.len() && content.starts_with(HEADER_PREFIX);
        if !line.starts_with(HEADER_PREFIX) && !indented_lookalike {
            continue;
        }
        if line.len() > MAX_HEADER_LINE_BYTES {
            return Err(catalog_error(
                tag,
                super::safety::SafetyError::HeaderLineTooLong {
                    offset,
                    actual: line.len(),
                    limit: MAX_HEADER_LINE_BYTES,
                },
            ));
        }
        lines.push((offset, line, indented_lookalike));
        if lines.len() > MAX_HEADER_FIELDS {
            return Err(catalog_error(
                tag,
                super::safety::SafetyError::TooManyHeaderFields {
                    limit: MAX_HEADER_FIELDS,
                },
            ));
        }
    }
    Ok(lines)
}

/// Validate one raw header value without trimming or copying it into errors.
fn validate_header_value(
    tag: &str,
    field: &'static str,
    value: &str,
    offset: usize,
) -> Result<(), CatalogError> {
    if value.is_empty() {
        return Err(CatalogError::InvalidHeaderValue {
            tag: tag.to_string(),
            field,
            offset,
        });
    }
    validate_metadata_value(field, value, offset).map_err(|error| catalog_error(tag, error))?;
    let limit = match field {
        "tag" => MAX_TAG_BYTES,
        "autonym" => MAX_AUTONYM_BYTES,
        _ => MAX_METADATA_VALUE_BYTES,
    };
    if value.len() > limit {
        return Err(catalog_error(
            tag,
            super::safety::SafetyError::MetadataTooLong {
                field,
                actual: value.len(),
                limit,
            },
        ));
    }
    if field == "autonym" {
        let scalars = value.chars().count();
        if scalars > MAX_AUTONYM_SCALARS {
            return Err(catalog_error(
                tag,
                super::safety::SafetyError::MetadataScalarsTooLong {
                    field,
                    actual: scalars,
                    limit: MAX_AUTONYM_SCALARS,
                },
            ));
        }
    }
    Ok(())
}

/// Parse the canonical `# lumenark: key = value` lines without trimming or
/// echoing untrusted input. Raw literal Unicode has already been validated.
fn parse_header(tag: &str, source: &str) -> Result<Header, CatalogError> {
    let lines = header_candidate_lines(tag, source)?;
    let mut fields: HashMap<&'static str, (String, usize)> = HashMap::new();
    for (offset, line, indented_lookalike) in lines {
        if indented_lookalike {
            return Err(malformed_header(tag, offset));
        }
        let Some(rest) = line.strip_prefix(HEADER_LINE_PREFIX) else {
            return Err(malformed_header(tag, offset));
        };
        let Some((key, value)) = rest.split_once(" = ") else {
            return Err(malformed_header(tag, offset));
        };
        if key.is_empty()
            || key.len() > MAX_TAG_BYTES
            || !key
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic() || byte == b'-')
        {
            return Err(malformed_header(tag, offset));
        }
        let Some(field) = known_header_field(key) else {
            return Err(CatalogError::UnknownHeaderField {
                tag: tag.to_string(),
                offset,
            });
        };
        let value_offset = offset + line.len() - value.len();
        validate_header_value(tag, field, value, value_offset)?;
        if fields.insert(field, (value.to_string(), offset)).is_some() {
            return Err(CatalogError::DuplicateHeaderField {
                tag: tag.to_string(),
                field: field.to_string(),
            });
        }
    }

    let field = |name: &'static str| -> Result<(String, usize), CatalogError> {
        fields
            .get(name)
            .cloned()
            .ok_or(CatalogError::MissingHeaderField {
                tag: tag.to_string(),
                field: name,
            })
    };
    let invalid = |name: &'static str, offset: usize| CatalogError::InvalidHeaderValue {
        tag: tag.to_string(),
        field: name,
        offset,
    };
    let (header_tag, tag_offset) = field("tag")?;
    if normalize_tag(&header_tag).as_deref() != Some(header_tag.as_str())
        || !valid_subtags(&header_tag)
    {
        return Err(invalid("tag", tag_offset));
    }
    let (autonym, autonym_offset) = field("autonym")?;
    if autonym.is_empty() {
        return Err(invalid("autonym", autonym_offset));
    }
    let (script, script_offset) = field("script")?;
    if script.len() != 4 || !script.chars().all(|c| c.is_ascii_alphabetic()) {
        return Err(invalid("script", script_offset));
    }
    // The variant is optional; an orthography that is not a Unicode script,
    // such as Shahmukhi, is declared here rather than as the script.
    let variant = fields.get("variant").map(|(value, _)| value.clone());
    if let Some(variant) = &variant
        && variant.is_empty()
    {
        let offset = fields.get("variant").map_or(0, |(_, offset)| *offset);
        return Err(invalid("variant", offset));
    }
    let (direction, direction_offset) = field("direction")?;
    let direction =
        Direction::parse(&direction).ok_or_else(|| invalid("direction", direction_offset))?;
    let (origin, origin_offset) = field("origin")?;
    let origin = Origin::parse(&origin).ok_or_else(|| invalid("origin", origin_offset))?;
    let (review, review_offset) = field("review")?;
    let review = Review::parse(&review).ok_or_else(|| invalid("review", review_offset))?;
    let (technical, technical_offset) = field("technical")?;
    let technical =
        Technical::parse(&technical).ok_or_else(|| invalid("technical", technical_offset))?;
    Ok(Header {
        metadata: CatalogMetadata {
            tag: header_tag,
            autonym,
            script,
            variant,
            direction,
            origin,
            review,
            technical,
        },
    })
}

/// Cross-check the file header against the registry metadata without copying
/// untrusted values into an error message.
fn cross_check(entry: &CatalogEntry, header: &Header) -> Result<(), CatalogError> {
    let tag = &entry.metadata.tag;
    let registry = &entry.metadata;
    let declared = &header.metadata;
    let fields: [(&'static str, bool); 8] = [
        ("tag", registry.tag == declared.tag),
        ("autonym", registry.autonym == declared.autonym),
        ("script", registry.script == declared.script),
        ("variant", registry.variant == declared.variant),
        ("direction", registry.direction == declared.direction),
        ("origin", registry.origin == declared.origin),
        ("review", registry.review == declared.review),
        ("technical", registry.technical == declared.technical),
    ];
    for (field, matches) in fields {
        if !matches {
            return Err(CatalogError::MetadataMismatch {
                tag: tag.clone(),
                field,
            });
        }
    }
    Ok(())
}

/// Collect the variable references of a pattern, rejecting unsupported
/// expressions.
fn collect_arguments(
    tag: &str,
    message: &str,
    pattern: &ast::Pattern<&str>,
    referenced: &mut HashSet<String>,
    context: &mut AstContext<'_, '_>,
    depth: usize,
) -> Result<(), CatalogError> {
    for element in &pattern.elements {
        match element {
            ast::PatternElement::TextElement { value } => context.text(value)?,
            ast::PatternElement::Placeable { expression } => {
                let child_depth = depth + 1;
                context.depth(child_depth)?;
                collect_expression(tag, message, expression, referenced, context, child_depth)?;
            }
        }
    }
    Ok(())
}

fn collect_expression(
    tag: &str,
    message: &str,
    expression: &ast::Expression<&str>,
    referenced: &mut HashSet<String>,
    context: &mut AstContext<'_, '_>,
    depth: usize,
) -> Result<(), CatalogError> {
    match expression {
        ast::Expression::Inline(inline) => {
            collect_inline(tag, message, inline, referenced, context, depth)
        }
        ast::Expression::Select { selector, variants } => {
            collect_inline(tag, message, selector, referenced, context, depth)?;
            if variants.iter().filter(|variant| variant.default).count() != 1 {
                return Err(CatalogError::InvalidSelect {
                    tag: tag.to_string(),
                    message: message.to_string(),
                });
            }
            for variant in variants {
                match &variant.key {
                    ast::VariantKey::Identifier { name } => context.variant_identifier(name)?,
                    ast::VariantKey::NumberLiteral { .. } => {
                        return Err(CatalogError::UnsupportedEntry {
                            tag: tag.to_string(),
                            what: "numeric literals",
                        });
                    }
                }
                collect_arguments(tag, message, &variant.value, referenced, context, depth)?;
            }
            Ok(())
        }
    }
}

fn collect_inline(
    tag: &str,
    message: &str,
    inline: &ast::InlineExpression<&str>,
    referenced: &mut HashSet<String>,
    context: &mut AstContext<'_, '_>,
    depth: usize,
) -> Result<(), CatalogError> {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            context.argument_identifier(id.name)?;
            referenced.insert(id.name.to_string());
            Ok(())
        }
        ast::InlineExpression::Placeable { expression } => {
            let child_depth = depth + 1;
            context.depth(child_depth)?;
            collect_expression(tag, message, expression, referenced, context, child_depth)
        }
        ast::InlineExpression::StringLiteral { value } => context.string(value),
        // fluent-bundle 0.16 derives plural operands from numeric literals with
        // infallible conversions internally. Extreme precision can overflow or
        // panic there, so the kernel rejects every numeric literal until it has
        // a checked formatting path. Numeric *arguments* remain supported.
        ast::InlineExpression::NumberLiteral { .. } => Err(CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what: "numeric literals",
        }),
        ast::InlineExpression::FunctionReference { .. } => Err(CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what: "function references",
        }),
        ast::InlineExpression::MessageReference { .. } => Err(CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what: "message references",
        }),
        ast::InlineExpression::TermReference { .. } => Err(CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what: "term references",
        }),
    }
}

/// The number of the line at a byte offset, as text editors count.
pub(super) fn line_at(source: &str, offset: usize) -> usize {
    let before = &source.as_bytes()[..offset.min(source.len())];
    before.iter().filter(|byte| **byte == b'\n').count() + 1
}

/// What happens to messages that do not fit the registry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strictness {
    /// The whole catalog is rejected. For English and automated checks.
    Complete,
    /// English is used for them. For files, which can be older or newer than
    /// the app. Safety checks still cover the complete file.
    SkipUnfitting,
}

/// The IDs of the messages that can be used, and the number of others.
struct ValidMessages {
    present: HashSet<String>,
    skipped: usize,
}

/// Check one message against its registered shape.
fn validate_message(
    tag: &str,
    message: &ast::Message<&str>,
    messages: &MessageRegistry,
    context: &mut AstContext<'_, '_>,
) -> Result<Result<(), CatalogError>, CatalogError> {
    let id = message.id.name;
    let mut referenced = HashSet::new();
    // This also checks the safety of messages that are not used, so its errors
    // always reject the catalog.
    if let Some(pattern) = &message.value {
        collect_arguments(tag, id, pattern, &mut referenced, context, 0)?;
    }
    if !message.attributes.is_empty() {
        return Err(CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what: "message attributes",
        });
    }
    let Some(shape) = messages.get(id) else {
        return Ok(Err(CatalogError::UnknownMessageId {
            tag: tag.to_string(),
            message: id.to_string(),
        }));
    };
    if message.value.is_none() {
        return Ok(Err(CatalogError::MissingValue {
            tag: tag.to_string(),
            message: id.to_string(),
        }));
    }
    for argument in &referenced {
        if !shape.arguments.contains(argument) {
            return Ok(Err(CatalogError::UnknownArgument {
                tag: tag.to_string(),
                message: id.to_string(),
                argument: argument.clone(),
            }));
        }
    }
    for argument in &shape.arguments {
        if !referenced.contains(argument) {
            return Ok(Err(CatalogError::MissingArgument {
                tag: tag.to_string(),
                message: id.to_string(),
                argument: argument.clone(),
            }));
        }
    }
    Ok(Ok(()))
}

/// Validate the messages of a parsed catalog against the registry, and return
/// the IDs the catalog contains.
fn validate_messages<'a>(
    tag: &str,
    body: impl IntoIterator<Item = &'a ast::Entry<&'a str>>,
    messages: &MessageRegistry,
    source_catalog: bool,
    strictness: Strictness,
    scanned: &ScannedSource<'_>,
) -> Result<ValidMessages, CatalogError> {
    let mut present = HashSet::new();
    let mut unfitting = HashSet::new();
    let mut context = AstContext::new(tag, scanned);
    for entry in body {
        match entry {
            ast::Entry::Message(message) => {
                let id = message.id.name;
                context.start_message();
                context.message_identifier(id)?;
                if !present.insert(id.to_string()) {
                    return Err(CatalogError::DuplicateMessageId {
                        tag: tag.to_string(),
                        message: id.to_string(),
                    });
                }
                if let Err(error) = validate_message(tag, message, messages, &mut context)? {
                    if strictness == Strictness::Complete {
                        return Err(error);
                    }
                    tracing::warn!(%error, "Using English for a message that does not fit");
                    unfitting.insert(id.to_string());
                }
            }
            ast::Entry::Term(_) => {
                return Err(CatalogError::UnsupportedEntry {
                    tag: tag.to_string(),
                    what: "terms",
                });
            }
            ast::Entry::Junk { .. } => {
                return Err(CatalogError::MalformedFluent {
                    tag: tag.to_string(),
                    reason: "parser produced an invalid entry".to_string(),
                });
            }
            _ => {}
        }
    }
    if source_catalog {
        for id in messages.ids() {
            if !present.contains(id) {
                return Err(CatalogError::MissingSourceMessage {
                    tag: tag.to_string(),
                    message: id.to_string(),
                });
            }
        }
    }
    context.finish_catalog()?;
    present.retain(|id| !unfitting.contains(id));
    Ok(ValidMessages {
        present,
        skipped: unfitting.len(),
    })
}

/// Load and validate one registered catalog.
///
/// A catalog that fails validation is unavailable; the caller logs the error
/// and skips it, so a broken non-English catalog never prevents startup.
pub fn load_catalog(
    entry: &CatalogEntry,
    messages: &MessageRegistry,
) -> Result<LoadedCatalog, CatalogError> {
    load_catalog_with(entry, messages, Strictness::Complete)
}

/// Load and validate a catalog, and choose what happens to messages that do not
/// fit this version of the app.
pub fn load_catalog_with(
    entry: &CatalogEntry,
    messages: &MessageRegistry,
    strictness: Strictness,
) -> Result<LoadedCatalog, CatalogError> {
    let tag = entry.metadata.tag.clone();
    if let Err(source) = entry.metadata.validate() {
        return Err(CatalogError::InvalidMetadata { source });
    }
    // The raw byte limit and UTF-8/Unicode checks run before any source String
    // allocation or recursive parser call.
    let source = decode_source(&entry.source).map_err(|error| catalog_error(&tag, error))?;
    let scanned = scan_source(source).map_err(|error| scan_error(&tag, source, error))?;
    let header = parse_header(&tag, source)?;
    cross_check(entry, &header)?;

    // Parse exactly once. The validated runtime AST below belongs to this same
    // resource, which is then moved into the bundle.
    let resource = FluentResource::try_new(source.to_string()).map_err(|(_, errors)| {
        let reason = errors.first().map_or_else(
            || "parser rejected the catalog".to_string(),
            |error| {
                let line = line_at(source, error.pos.start);
                format!("parser rejected syntax in line {line}")
            },
        );
        CatalogError::MalformedFluent {
            tag: tag.clone(),
            reason,
        }
    })?;
    let valid = validate_messages(
        &tag,
        resource.entries(),
        messages,
        entry.metadata.origin == Origin::EnglishSource,
        strictness,
        &scanned,
    )?;
    let langid = tag
        .parse::<LanguageIdentifier>()
        .map_err(|_| CatalogError::Bundle {
            tag: tag.clone(),
            reason: "invalid language identifier".to_string(),
        })?;
    let mut bundle = FluentBundle::new_concurrent(vec![langid]);
    // No Unicode isolation marks around arguments: the English output stays
    // byte-identical to the previous literals. Bidirectional isolation belongs
    // to the right-to-left increment of the multilingual change.
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|_| CatalogError::Bundle {
            tag: tag.clone(),
            reason: "bundle rejected the validated resource".to_string(),
        })?;
    Ok(LoadedCatalog {
        metadata: entry.metadata.clone(),
        bundle,
        messages: valid.present,
        skipped: valid.skipped,
    })
}

/// Read the metadata of a catalog file from its header. The file is its only
/// declaration, so there is nothing to compare it with.
pub(super) fn entry_from_file(name: &str, source: Vec<u8>) -> Result<CatalogEntry, CatalogError> {
    let text = decode_source(&source).map_err(|error| catalog_error(name, error))?;
    let metadata = parse_header(name, text)?.metadata;
    Ok(CatalogEntry {
        metadata,
        aliases: &[],
        source: Cow::Owned(source),
    })
}

/// The catalog that is part of the program. English is the complete source
/// catalog and always available; other languages are files (see `files.rs`).
fn app_catalog_entries() -> Vec<CatalogEntry> {
    vec![CatalogEntry {
        metadata: CatalogMetadata {
            tag: SOURCE_TAG.to_string(),
            autonym: "English".to_string(),
            script: "Latn".to_string(),
            variant: None,
            direction: Direction::Ltr,
            origin: Origin::EnglishSource,
            review: Review::Reviewed,
            technical: Technical::Validated,
        },
        aliases: &[],
        source: Cow::Borrowed(include_bytes!("../locales/en.ftl")),
    }]
}

/// The strictly validated app registry, for automated catalog checks.
#[cfg_attr(not(test), allow(dead_code))]
pub fn app_catalog_registry() -> Result<CatalogRegistry, CatalogRegistryError> {
    CatalogRegistry::new(app_catalog_entries())
}

/// The startup registry, which skips invalid optional entries while preserving
/// English. The strict registry above remains the automated validation gate.
pub(super) fn app_catalog_registry_for_startup() -> Result<CatalogRegistry, CatalogRegistryError> {
    CatalogRegistry::new_skipping_invalid(app_catalog_entries())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::messages::{MessageId, MessageShape};
    use crate::localization::safety::{MAX_DEPTH, MAX_IDENTIFIER_BYTES, MAX_PATTERN_BYTES};

    /// Test fixtures live here, not in production catalogs.
    fn messages() -> MessageRegistry {
        MessageRegistry::new([
            MessageShape::new("fixture-hello", &[]),
            MessageShape::new("fixture-count", &["count"]),
            MessageShape::new("fixture-wrapped", &["details"]),
        ])
        .unwrap()
    }

    fn metadata(
        tag: &str,
        origin: Origin,
        review: Review,
        technical: Technical,
    ) -> CatalogMetadata {
        CatalogMetadata {
            tag: tag.to_string(),
            autonym: format!("Autonym {tag}"),
            script: "Latn".to_string(),
            variant: None,
            direction: Direction::Ltr,
            origin,
            review,
            technical,
        }
    }

    fn header(meta: &CatalogMetadata) -> String {
        let mut header = format!(
            "# lumenark: tag = {}\n\
             # lumenark: autonym = {}\n\
             # lumenark: script = {}\n",
            meta.tag, meta.autonym, meta.script
        );
        if let Some(variant) = &meta.variant {
            header.push_str(&format!("# lumenark: variant = {variant}\n"));
        }
        header.push_str(&format!(
            "# lumenark: direction = {}\n\
             # lumenark: origin = {}\n\
             # lumenark: review = {}\n\
             # lumenark: technical = {}\n\n",
            meta.direction.as_str(),
            meta.origin.as_str(),
            meta.review.as_str(),
            meta.technical.as_str()
        ));
        header
    }

    fn source(text: String) -> Cow<'static, [u8]> {
        text.into_bytes().into()
    }

    fn make_entry(meta: CatalogMetadata, body: &str) -> CatalogEntry {
        CatalogEntry {
            source: source(format!("{}{body}", header(&meta))),
            metadata: meta,
            aliases: &[],
        }
    }

    fn en_meta() -> CatalogMetadata {
        metadata(
            "en",
            Origin::EnglishSource,
            Review::Reviewed,
            Technical::Validated,
        )
    }

    fn en_entry(body: &str) -> CatalogEntry {
        make_entry(en_meta(), body)
    }

    fn draft_meta(tag: &str) -> CatalogMetadata {
        metadata(
            tag,
            Origin::AiAssisted,
            Review::Unreviewed,
            Technical::Validated,
        )
    }

    const COMPLETE_BODY: &str = "fixture-hello = Hello\n\
         fixture-count = { $count ->\n    [one] One photo\n   *[other] { $count } photos\n}\n\
         fixture-wrapped = Wrapped: { $details }\n";

    #[test]
    fn loads_a_complete_source_catalog() {
        let catalog = load_catalog(&en_entry(COMPLETE_BODY), &messages()).unwrap();
        assert_eq!(catalog.metadata().tag, "en");
        assert!(catalog.has_message("fixture-hello"));
        assert!(catalog.has_message("fixture-count"));
        assert!(catalog.has_message("fixture-wrapped"));
        let args = MessageArgs::new().with("count", 2_i64);
        assert_eq!(
            catalog.format("fixture-count", &args).as_deref(),
            Some("2 photos")
        );
        let args = MessageArgs::new().with("count", 1_i64);
        assert_eq!(
            catalog.format("fixture-count", &args).as_deref(),
            Some("One photo")
        );
        assert_eq!(catalog.format("fixture-missing", &MessageArgs::new()), None);
    }

    #[test]
    fn loads_a_partial_non_source_catalog() {
        // A non-English catalog may omit messages; they fall back per message.
        let catalog = load_catalog(
            &make_entry(draft_meta("de"), "fixture-hello = Hallo\n"),
            &messages(),
        )
        .unwrap();
        assert!(catalog.has_message("fixture-hello"));
        assert!(!catalog.has_message("fixture-count"));
    }

    #[test]
    fn rejects_malformed_fluent() {
        let error = load_catalog(
            &en_entry("fixture-hello = Hello { $unclosed\n"),
            &messages(),
        )
        .err()
        .unwrap();
        assert!(
            matches!(error, CatalogError::MalformedFluent { .. }),
            "{error}"
        );
    }

    #[test]
    fn rejects_duplicate_message_ids() {
        let body = "fixture-hello = Hello\nfixture-hello = Again\nfixture-count = { $count }\nfixture-wrapped = { $details }\n";
        let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::DuplicateMessageId { ref message, .. } if message == "fixture-hello"),
            "{error}"
        );
    }

    #[test]
    fn rejects_unknown_message_ids() {
        let body = "fixture-hello = Hello\nfixture-unknown = Unknown\nfixture-count = { $count }\nfixture-wrapped = { $details }\n";
        let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::UnknownMessageId { ref message, .. } if message == "fixture-unknown"),
            "{error}"
        );
    }

    #[test]
    fn rejects_an_incomplete_source_catalog() {
        // The source catalog must contain every registered message.
        let error = load_catalog(&en_entry("fixture-hello = Hello\n"), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(error, CatalogError::MissingSourceMessage { .. }),
            "{error}"
        );
    }

    #[test]
    fn rejects_unknown_and_omitted_arguments() {
        // A translation that invents an argument name.
        let body = "fixture-hello = Hello\nfixture-count = { $count }\nfixture-wrapped = Wrapped: { $detail }\n";
        let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::UnknownArgument { ref argument, .. } if argument == "detail"),
            "{error}"
        );
        // A translation that omits a required argument.
        let body = "fixture-hello = Hello\nfixture-count = { $count }\nfixture-wrapped = Wrapped\n";
        let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::MissingArgument { ref argument, .. } if argument == "details"),
            "{error}"
        );
        // Arguments inside select variants count as referenced.
        let body = "fixture-hello = Hello\nfixture-count = { $count ->\n    [one] One\n   *[other] { $count } many\n}\nfixture-wrapped = { $details }\n";
        assert!(load_catalog(&en_entry(body), &messages()).is_ok());
    }

    #[test]
    fn rejects_unsupported_entries() {
        let cases: [(&str, &str); 4] = [
            (
                "fixture-hello = Hello\n    .tooltip = Tip\nfixture-count = { $count }\nfixture-wrapped = { $details }\n",
                "message attributes",
            ),
            (
                "-fixture-term = Term\nfixture-hello = Hello\nfixture-count = { $count }\nfixture-wrapped = { $details }\n",
                "terms",
            ),
            (
                "fixture-hello = { NUMBER($count) }\nfixture-count = { $count }\nfixture-wrapped = { $details }\n",
                "function references",
            ),
            (
                "fixture-hello = { fixture-count }\nfixture-count = { $count }\nfixture-wrapped = { $details }\n",
                "message references",
            ),
        ];
        for (body, what) in cases {
            let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
            assert!(
                matches!(error, CatalogError::UnsupportedEntry { what: found, .. } if found == what),
                "{error}"
            );
        }
    }

    #[test]
    fn rejects_numeric_literals_before_fluent_can_panic() {
        // Locked fluent-bundle 0.16.0 derives plural operands with internal
        // `expect` and unchecked exponentiation. This precision must be a
        // recoverable catalog error, never a panic during formatting.
        let extreme_precision = "fixture-hello = { 1.000000000000000000000000000000 ->\n    [one] one\n   *[other] other\n}\n";
        let numeric_variant_key =
            "fixture-count = { $count ->\n    [1] one\n   *[other] other\n}\n";
        for body in [extreme_precision, numeric_variant_key] {
            let error = load_catalog(&make_entry(draft_meta("de"), body), &messages())
                .err()
                .unwrap();
            assert!(
                matches!(
                    error,
                    CatalogError::UnsupportedEntry {
                        what: "numeric literals",
                        ..
                    }
                ),
                "{error}"
            );
        }
    }

    #[test]
    fn rejects_a_select_without_exactly_one_default_variant() {
        let body = "fixture-hello = Hello\nfixture-count = { $count ->\n    [one] One\n    [other] Other\n}\nfixture-wrapped = { $details }\n";
        let error = load_catalog(&en_entry(body), &messages()).err().unwrap();
        assert!(
            matches!(
                error,
                CatalogError::InvalidSelect { .. } | CatalogError::MalformedFluent { .. }
            ),
            "{error}"
        );
    }

    #[test]
    fn validates_metadata() {
        let mut invalid = en_meta();
        invalid.tag = "EN_us".to_string();
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::InvalidTag(_))
        ));
        for tag in ["a", "abcd", "en-a", "en-us-abcd", "en-1996-1996"] {
            let invalid = draft_meta(tag);
            assert!(
                matches!(invalid.validate(), Err(MetadataError::InvalidTag(_))),
                "{tag}"
            );
        }
        let mut invalid = en_meta();
        invalid.autonym = "  ".to_string();
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::EmptyAutonym { .. })
        ));
        let mut invalid = en_meta();
        invalid.script = String::new();
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::EmptyScript { .. })
        ));
        // The script is an ISO 15924 code, not a display name.
        let mut invalid = en_meta();
        invalid.script = "Latin".to_string();
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::EmptyScript { .. })
        ));
        let mut invalid = en_meta();
        invalid.variant = Some("  ".to_string());
        assert!(matches!(
            invalid.validate(),
            Err(MetadataError::EmptyVariant { .. })
        ));
        // Shahmukhi is a variant of the Arab script, not a script itself.
        let mut punjabi = draft_meta("pnb");
        punjabi.script = "Arab".to_string();
        punjabi.variant = Some("Shahmukhi".to_string());
        punjabi.direction = Direction::Rtl;
        assert!(punjabi.validate().is_ok());
        assert!(
            metadata(
                "pt-br",
                Origin::Human,
                Review::Reviewed,
                Technical::Validated
            )
            .validate()
            .is_ok()
        );
        // Human + unreviewed is allowed.
        assert!(
            metadata(
                "pt-br",
                Origin::Human,
                Review::Unreviewed,
                Technical::Validated
            )
            .validate()
            .is_ok()
        );
        // The English source must be exactly reviewed and validated; any other
        // review or technical combination is invalid.
        for (review, technical) in [
            (Review::Unreviewed, Technical::Validated),
            (Review::Reviewed, Technical::Unvalidated),
            (Review::Unreviewed, Technical::Unvalidated),
        ] {
            let invalid = metadata("en", Origin::EnglishSource, review, technical);
            assert!(
                matches!(
                    invalid.validate(),
                    Err(MetadataError::InvalidEnglishSource { .. })
                ),
                "{review:?} {technical:?}"
            );
        }
    }

    #[test]
    fn selector_labels_cover_the_complete_matrix() {
        let mut meta = draft_meta("de");
        // ai-assisted + unreviewed + validated
        assert_eq!(
            meta.selector_label_id(),
            Some(MessageId::CatalogLabelAiDraft)
        );
        // ai-assisted + reviewed + validated
        meta.review = Review::Reviewed;
        assert_eq!(
            meta.selector_label_id(),
            Some(MessageId::CatalogLabelAiAssistedReviewed)
        );
        // human + reviewed + validated
        meta.origin = Origin::Human;
        assert_eq!(
            meta.selector_label_id(),
            Some(MessageId::CatalogLabelReviewed)
        );
        // human + unreviewed + validated is allowed and visible
        meta.review = Review::Unreviewed;
        assert_eq!(
            meta.selector_label_id(),
            Some(MessageId::CatalogLabelUnreviewed)
        );
        // english-source + reviewed + validated
        let source = en_meta();
        assert_eq!(
            source.selector_label_id(),
            Some(MessageId::CatalogLabelSource)
        );
        // Any origin + review + unvalidated is hidden and has no label.
        for origin in [Origin::EnglishSource, Origin::AiAssisted, Origin::Human] {
            for review in [Review::Unreviewed, Review::Reviewed] {
                let mut hidden = metadata("de", origin, review, Technical::Unvalidated);
                hidden.tag = "de".to_string();
                assert_eq!(hidden.selector_label_id(), None, "{origin:?} {review:?}");
            }
        }
        // Review never controls availability: only the technical status and
        // loading do, which the localizer tests cover.
        assert_eq!(meta.technical, Technical::Validated);
    }

    #[test]
    fn rejects_missing_and_invalid_header_fields() {
        // No direction metadata in the file header.
        let meta = en_meta();
        let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
        entry.source = source(
            "# lumenark: tag = en\n# lumenark: autonym = Autonym en\n# lumenark: script = Latn\n# lumenark: origin = english-source\n# lumenark: review = reviewed\n# lumenark: technical = validated\n\nfixture-hello = Hello\nfixture-count = { $count }\nfixture-wrapped = { $details }\n"
                .to_string(),
        );
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(
            matches!(
                error,
                CatalogError::MissingHeaderField {
                    field: "direction",
                    ..
                }
            ),
            "{error}"
        );
        // An unknown header field.
        let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
        entry.source = source(format!("# lumenark: colour = blue\n{}", header(&meta)));
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::UnknownHeaderField { .. }),
            "{error}"
        );
        // A duplicated header field.
        let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
        entry.source = source(format!("# lumenark: tag = en\n{}", header(&meta)));
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::DuplicateHeaderField { .. }),
            "{error}"
        );
        // An invalid direction value.
        let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
        entry.source = source(header(&meta).replace("direction = ltr", "direction = sideways"));
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(
            matches!(
                error,
                CatalogError::InvalidHeaderValue {
                    field: "direction",
                    ..
                }
            ),
            "{error}"
        );
        // Syntactically plausible but invalid language tags fail in the header
        // itself, before registry/header cross-checking.
        for tag in ["a", "abcd", "en-a", "en-us-abcd", "en-1996-1996"] {
            let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
            entry.source = source(format!(
                "{}{COMPLETE_BODY}",
                header(&meta).replace("tag = en", &format!("tag = {tag}"))
            ));
            let error = load_catalog(&entry, &messages()).err().unwrap();
            assert!(
                matches!(error, CatalogError::InvalidHeaderValue { field: "tag", .. }),
                "{tag}: {error}"
            );
        }
        // An invalid origin, review, or technical value.
        for (key, value) in [
            ("origin", "machine"),
            ("review", "maybe"),
            ("technical", "broken"),
        ] {
            let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
            let declared = header(&meta);
            let line = declared
                .lines()
                .find(|line| line.contains(&format!("{key} = ")))
                .unwrap()
                .to_string();
            entry.source = source(declared.replace(&line, &format!("# lumenark: {key} = {value}")));
            let error = load_catalog(&entry, &messages()).err().unwrap();
            assert!(
                matches!(error, CatalogError::InvalidHeaderValue { field, .. } if field == key),
                "{error}"
            );
        }
        // A malformed header line.
        let mut entry = make_entry(meta.clone(), COMPLETE_BODY);
        entry.source = source(format!("# lumenark: tag\n{}", header(&meta)));
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(
            matches!(error, CatalogError::MalformedHeader { .. }),
            "{error}"
        );
    }

    #[test]
    fn rejects_metadata_mismatch_between_registry_and_header() {
        // The header must preserve origin, review, and technical metadata.
        for (field, mutate) in [
            (
                "autonym",
                (|m: &mut CatalogMetadata| m.autonym = "Other".to_string())
                    as fn(&mut CatalogMetadata),
            ),
            ("origin", |m: &mut CatalogMetadata| m.origin = Origin::Human),
            ("review", |m: &mut CatalogMetadata| {
                m.review = Review::Unreviewed
            }),
            ("technical", |m: &mut CatalogMetadata| {
                m.technical = Technical::Unvalidated
            }),
            ("script", |m: &mut CatalogMetadata| {
                m.script = "Arab".to_string()
            }),
            ("variant", |m: &mut CatalogMetadata| {
                m.variant = Some("Shahmukhi".to_string())
            }),
            ("direction", |m: &mut CatalogMetadata| {
                m.direction = Direction::Rtl
            }),
        ] {
            let mut meta = en_meta();
            mutate(&mut meta);
            // The registry entry keeps the original metadata; only the header
            // declares the mutated value.
            let mut entry = make_entry(en_meta(), COMPLETE_BODY);
            entry.source = source(format!("{}{COMPLETE_BODY}", header(&meta)));
            let error = load_catalog(&entry, &messages()).err().unwrap();
            assert!(
                matches!(error, CatalogError::MetadataMismatch { field: found, .. } if found == field),
                "field {field}: {error}"
            );
        }
    }

    #[test]
    fn validates_the_catalog_registry() {
        let en = || en_entry(COMPLETE_BODY);
        // Duplicate tags.
        let error = CatalogRegistry::new(vec![en(), en()]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::DuplicateTag(_)),
            "{error}"
        );
        // No source catalog.
        let de = make_entry(draft_meta("de"), "fixture-hello = Hallo\n");
        let error = CatalogRegistry::new(vec![de]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::MissingSource),
            "{error}"
        );
        // A non-English catalog claiming the English-source origin.
        let wrong = make_entry(
            metadata(
                "de",
                Origin::EnglishSource,
                Review::Reviewed,
                Technical::Validated,
            ),
            "fixture-hello = Hallo\n",
        );
        let error = CatalogRegistry::new(vec![en(), wrong]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::WrongSourceTag(_)),
            "{error}"
        );
        // Registry metadata uses the same strict language-tag parser.
        for tag in ["a", "abcd", "en-a", "en-us-abcd", "en-1996-1996"] {
            let invalid = make_entry(draft_meta(tag), "fixture-hello = Hallo\n");
            let error = CatalogRegistry::new(vec![en(), invalid]).err().unwrap();
            assert!(
                matches!(
                    error,
                    CatalogRegistryError::Metadata(MetadataError::InvalidTag(_))
                ),
                "{tag}: {error}"
            );
        }
        // The English source with any other review or technical combination is
        // invalid, even when the header agrees with the registry.
        let invalid_source = make_entry(
            metadata(
                "en",
                Origin::EnglishSource,
                Review::Unreviewed,
                Technical::Validated,
            ),
            COMPLETE_BODY,
        );
        let error = CatalogRegistry::new(vec![invalid_source]).err().unwrap();
        assert!(
            matches!(
                error,
                CatalogRegistryError::Metadata(MetadataError::InvalidEnglishSource { .. })
            ),
            "{error}"
        );
        // An alias that collides with a catalog tag, even a later one.
        let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
        nb.aliases = &["no"];
        let no = make_entry(draft_meta("no"), "fixture-hello = Hallo\n");
        let error = CatalogRegistry::new(vec![en(), nb, no]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::AliasCollidesWithTag { .. }),
            "{error}"
        );
        // An alias registered twice.
        let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
        nb.aliases = &["no"];
        let mut nn = make_entry(draft_meta("nn"), "fixture-hello = Hallo\n");
        nn.aliases = &["no"];
        let error = CatalogRegistry::new(vec![en(), nb, nn]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::DuplicateAlias(_)),
            "{error}"
        );
        // An alias that is not normalized, and one that points to itself.
        let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
        nb.aliases = &["NO"];
        let error = CatalogRegistry::new(vec![en(), nb]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::InvalidAlias { .. }),
            "{error}"
        );
        for alias in ["a", "abcd", "en-a", "en-us-abcd", "en-1996-1996"] {
            let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
            nb.aliases = Box::leak(vec![alias].into_boxed_slice());
            let error = CatalogRegistry::new(vec![en(), nb]).err().unwrap();
            assert!(
                matches!(error, CatalogRegistryError::InvalidAlias { .. }),
                "{alias}: {error}"
            );
        }
        let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
        nb.aliases = &["nb"];
        let error = CatalogRegistry::new(vec![en(), nb]).err().unwrap();
        assert!(
            matches!(error, CatalogRegistryError::AliasPointsToSelf { .. }),
            "{error}"
        );
        // A valid registry with an alias.
        let mut nb = make_entry(draft_meta("nb"), "fixture-hello = Hallo\n");
        nb.aliases = &["no"];
        let registry = CatalogRegistry::new(vec![en(), nb]).unwrap();
        assert_eq!(registry.entries().len(), 2);
    }

    #[test]
    fn startup_registry_skips_invalid_optional_entries_and_preserves_english() {
        let mut invalid_metadata = make_entry(draft_meta("de"), "fixture-hello = Hallo\n");
        invalid_metadata.metadata.autonym.clear();
        let mut invalid_alias = make_entry(draft_meta("nb"), "fixture-hello = Hei\n");
        invalid_alias.aliases = &["en-a"];
        let valid_fr = make_entry(draft_meta("fr"), "fixture-hello = Bonjour\n");
        let registry = CatalogRegistry::new_skipping_invalid(vec![
            invalid_metadata,
            en_entry(COMPLETE_BODY),
            invalid_alias,
            valid_fr,
        ])
        .unwrap();
        let tags: Vec<&str> = registry
            .entries()
            .iter()
            .map(|entry| entry.metadata.tag.as_str())
            .collect();
        assert_eq!(tags, ["en", "fr"]);
        let english = load_catalog(&registry.entries()[0], &messages()).unwrap();
        assert_eq!(
            english
                .format("fixture-hello", &MessageArgs::new())
                .as_deref(),
            Some("Hello")
        );
    }

    #[test]
    fn startup_registry_rejects_every_additional_source_claim() {
        let duplicate = CatalogRegistry::new_skipping_invalid(vec![
            en_entry(COMPLETE_BODY),
            en_entry(COMPLETE_BODY),
        ])
        .err()
        .unwrap();
        assert!(matches!(duplicate, CatalogRegistryError::DuplicateTag(_)));

        let wrong_source = || {
            make_entry(
                metadata(
                    "de",
                    Origin::EnglishSource,
                    Review::Reviewed,
                    Technical::Validated,
                ),
                "fixture-hello = Hallo\n",
            )
        };
        // Source claims are rejected in either input order.
        for entries in [
            vec![en_entry(COMPLETE_BODY), wrong_source()],
            vec![wrong_source(), en_entry(COMPLETE_BODY)],
        ] {
            let error = CatalogRegistry::new_skipping_invalid(entries)
                .err()
                .unwrap();
            assert!(
                matches!(error, CatalogRegistryError::WrongSourceTag(_)),
                "{error}"
            );
        }

        // Claiming the source tag with a non-source origin is not optional either.
        let tag_claim = make_entry(draft_meta("en"), "fixture-hello = Hello\n");
        let error = CatalogRegistry::new_skipping_invalid(vec![en_entry(COMPLETE_BODY), tag_claim])
            .err()
            .unwrap();
        assert!(matches!(error, CatalogRegistryError::DuplicateTag(_)));

        let invalid_source = make_entry(
            metadata(
                "en",
                Origin::EnglishSource,
                Review::Unreviewed,
                Technical::Validated,
            ),
            COMPLETE_BODY,
        );
        let error = CatalogRegistry::new_skipping_invalid(vec![invalid_source])
            .err()
            .unwrap();
        assert!(matches!(
            error,
            CatalogRegistryError::Metadata(MetadataError::InvalidEnglishSource { .. })
        ));
    }

    #[test]
    fn the_app_registry_loads_the_bundled_english_catalog() {
        let registry = app_catalog_registry().unwrap();
        assert_eq!(registry.entries().len(), 1);
        let entry = &registry.entries()[0];
        assert_eq!(entry.metadata.tag, "en");
        assert_eq!(entry.metadata.origin, Origin::EnglishSource);
        assert_eq!(entry.metadata.technical, Technical::Validated);
        let app_messages = crate::localization::messages::app_message_registry();
        let catalog = load_catalog(entry, &app_messages).unwrap();
        for id in MessageId::ALL {
            assert!(catalog.has_message(id.as_str()), "missing {}", id.as_str());
        }
    }

    fn assert_bounded_display(error: &impl std::fmt::Display) {
        let display = error.to_string();
        assert!(display.len() <= 512, "unbounded error: {display}");
        assert!(
            !display.chars().any(char::is_control),
            "control character in error: {display:?}"
        );
    }

    fn nested_body(depth: usize) -> String {
        let mut body = String::from("fixture-hello = ");
        for _ in 0..depth {
            body.push_str("{ ");
        }
        body.push_str("\"x\"");
        for _ in 0..depth {
            body.push_str(" }");
        }
        body.push('\n');
        body
    }

    #[test]
    fn accepted_escapes_match_actual_fluent_formatting() {
        let cases = [
            (r#"fixture-hello = { "\u0041" }"#, "A"),
            (r#"fixture-hello = { "\U01F600" }"#, "😀"),
            (r#"fixture-hello = { "\\u0041" }"#, r"\u0041"),
            (r#"fixture-hello = { "a\\b\"c" }"#, r#"a\b"c"#),
            (r#"fixture-hello = { "a\u000Ab" }"#, "a\nb"),
            (r#"fixture-hello = { "a\u0009b" }"#, "a\tb"),
            (r#"fixture-hello = { "\u200C\u200D" }"#, "\u{200c}\u{200d}"),
        ];
        for (body, expected) in cases {
            let catalog = load_catalog(&make_entry(draft_meta("de"), body), &messages()).unwrap();
            assert_eq!(
                catalog
                    .format("fixture-hello", &MessageArgs::new())
                    .as_deref(),
                Some(expected),
                "{body}"
            );
        }
    }

    #[test]
    fn pattern_and_identifier_limits_are_exact() {
        let accepted = format!("fixture-hello = {}\n", "a".repeat(MAX_PATTERN_BYTES));
        assert!(load_catalog(&make_entry(draft_meta("de"), &accepted), &messages()).is_ok());
        let oversized = format!("fixture-hello = {}\n", "a".repeat(MAX_PATTERN_BYTES + 1));
        let error = load_catalog(&make_entry(draft_meta("de"), &oversized), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("static pattern"))
        );
        assert_bounded_display(&error);

        let identifier = "a".repeat(MAX_IDENTIFIER_BYTES);
        let body = format!("{identifier} = Hello\n");
        let error = load_catalog(&make_entry(draft_meta("de"), &body), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::UnknownMessageId { message, .. } if message == &identifier)
        );
        let identifier = "a".repeat(MAX_IDENTIFIER_BYTES + 1);
        let body = format!("{identifier} = Hello\n");
        let error = load_catalog(&make_entry(draft_meta("de"), &body), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("identifier"))
        );

        let argument = "a".repeat(MAX_IDENTIFIER_BYTES);
        let body = format!("fixture-hello = {{ ${argument} }}\n");
        let error = load_catalog(&make_entry(draft_meta("de"), &body), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::UnknownArgument { argument: found, .. } if found == &argument)
        );
        let argument = "a".repeat(MAX_IDENTIFIER_BYTES + 1);
        let body = format!("fixture-hello = {{ ${argument} }}\n");
        let error = load_catalog(&make_entry(draft_meta("de"), &body), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("identifier"))
        );

        let variant = "a".repeat(MAX_IDENTIFIER_BYTES);
        let body =
            format!("fixture-count = {{ $count ->\n    [{variant}] One\n   *[other] Other\n}}\n");
        assert!(load_catalog(&make_entry(draft_meta("de"), &body), &messages()).is_ok());
        let variant = "a".repeat(MAX_IDENTIFIER_BYTES + 1);
        let body =
            format!("fixture-count = {{ $count ->\n    [{variant}] One\n   *[other] Other\n}}\n");
        let error = load_catalog(&make_entry(draft_meta("de"), &body), &messages())
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("identifier"))
        );
    }

    #[test]
    fn depth_limit_applies_to_loading_and_formatting() {
        let catalog = load_catalog(
            &make_entry(draft_meta("de"), &nested_body(MAX_DEPTH)),
            &messages(),
        )
        .unwrap();
        assert_eq!(
            catalog
                .format("fixture-hello", &MessageArgs::new())
                .as_deref(),
            Some("x")
        );
        let error = load_catalog(
            &make_entry(draft_meta("de"), &nested_body(MAX_DEPTH + 1)),
            &messages(),
        )
        .err()
        .unwrap();
        assert!(matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("depth")));
        assert_bounded_display(&error);
    }

    #[test]
    fn metadata_limits_and_surrounding_whitespace_are_enforced() {
        let tag64 = format!(
            "de-{}-{}-{}-{}-{}-{}-{}",
            "aaaaaaaa", "bbbbbbbb", "cccccccc", "dddddddd", "eeeeeeee", "ffffffff", "ggggggg"
        );
        assert_eq!(tag64.len(), MAX_TAG_BYTES);
        let mut meta = draft_meta("de");
        meta.tag = tag64.clone();
        assert!(meta.validate().is_ok());
        meta.tag = format!("{tag64}g");
        assert!(matches!(
            meta.validate(),
            Err(MetadataError::ValueTooLong { field: "tag", .. })
        ));

        let mut meta = draft_meta("de");
        meta.autonym = "a".repeat(MAX_AUTONYM_SCALARS);
        assert!(meta.validate().is_ok());
        meta.autonym = "a".repeat(MAX_AUTONYM_SCALARS + 1);
        assert!(matches!(
            meta.validate(),
            Err(MetadataError::AutonymTooLong { .. })
        ));
        meta.autonym = format!("{}a", "€".repeat(85));
        assert_eq!(meta.autonym.len(), MAX_AUTONYM_BYTES);
        assert!(meta.validate().is_ok());
        meta.autonym.push('a');
        assert!(matches!(
            meta.validate(),
            Err(MetadataError::ValueTooLong {
                field: "autonym",
                ..
            })
        ));
        for autonym in [" English", "English "] {
            meta.autonym = autonym.to_string();
            assert!(matches!(
                meta.validate(),
                Err(MetadataError::NonCanonicalValue { field: "autonym" })
            ));
        }
        meta.autonym = "Norsk bokmål".to_string();
        assert!(meta.validate().is_ok());
        meta.variant = Some("v".repeat(MAX_METADATA_VALUE_BYTES));
        assert!(meta.validate().is_ok());
        meta.variant = Some("v".repeat(MAX_METADATA_VALUE_BYTES + 1));
        assert!(matches!(
            meta.validate(),
            Err(MetadataError::ValueTooLong {
                field: "variant",
                ..
            })
        ));
    }

    #[test]
    fn canonical_header_grammar_and_boundaries_are_enforced() {
        let malformed = [
            " # lumenark: tag = en\n",
            "\t# lumenark: tag = en\n",
            "# lumenark:  tag = en\n",
            "# lumenark: tag  = en\n",
            "# lumenark: tag =  en\n",
            "# lumenark: tag = en \n",
            "# lumenark: tag = en\t\n",
            "# lumenark: tag = \n",
            "# lumenark: tag/en\n",
        ];
        for line in malformed {
            let error = parse_header("en", line).err().unwrap();
            assert_bounded_display(&error);
        }

        let prefix = "# lumenark: colour = ";
        let line = format!("{prefix}{}\n", "x".repeat(512 - prefix.len()));
        assert!(matches!(
            parse_header("en", &line),
            Err(CatalogError::UnknownHeaderField { .. })
        ));
        let line = format!("{prefix}{}\n", "x".repeat(513 - prefix.len()));
        let error = parse_header("en", &line).err().unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("metadata header line"))
        );
        assert_bounded_display(&error);

        let line = "# lumenark: tag = en\n";
        assert!(matches!(
            parse_header("en", &line.repeat(MAX_HEADER_FIELDS)),
            Err(CatalogError::DuplicateHeaderField { .. })
        ));
        let error = parse_header("en", &line.repeat(MAX_HEADER_FIELDS + 1))
            .err()
            .unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("more than 16"))
        );

        let mut meta = draft_meta("de");
        meta.autonym = format!("{}a", "€".repeat(85));
        assert!(parse_header("de", &header(&meta)).is_ok());
        meta.autonym.push('a');
        let error = parse_header("de", &header(&meta)).err().unwrap();
        assert!(
            matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("autonym"))
        );
        assert_bounded_display(&error);
    }

    #[test]
    fn registry_metadata_rejects_unsafe_values_even_when_unvalidated() {
        let dangerous = [
            "a\tb",
            "a\nb",
            "a\rb",
            "a\u{202e}b",
            "a\u{e000}b",
            "a\u{378}b",
            "a\u{fdd0}b",
        ];
        for technical in [Technical::Validated, Technical::Unvalidated] {
            for field in ["autonym", "variant"] {
                for value in dangerous {
                    let mut meta =
                        metadata("de", Origin::AiAssisted, Review::Unreviewed, technical);
                    if field == "autonym" {
                        meta.autonym = value.to_string();
                    } else {
                        meta.variant = Some(value.to_string());
                    }
                    let error = meta.validate().err().unwrap();
                    assert_bounded_display(&error);
                    let entry = make_entry(meta, "fixture-hello = Hello\n");
                    let error = CatalogRegistry::new(vec![en_entry(COMPLETE_BODY), entry])
                        .err()
                        .unwrap();
                    assert_bounded_display(&error);
                }
            }
        }

        let mut legitimate = draft_meta("de");
        legitimate.autonym = "فارسی\u{200c}आزمایش\u{200d}".to_string();
        legitimate.variant = Some("Shahmukhi".to_string());
        assert!(legitimate.validate().is_ok());
    }

    #[test]
    fn alias_limit_is_exact_and_its_error_is_bounded() {
        let tag64 = format!(
            "de-{}-{}-{}-{}-{}-{}-{}",
            "aaaaaaaa", "bbbbbbbb", "cccccccc", "dddddddd", "eeeeeeee", "ffffffff", "ggggggg"
        );
        let alias64: &'static str = Box::leak(tag64.clone().into_boxed_str());
        let aliases: &'static [&'static str] = Box::leak(vec![alias64].into_boxed_slice());
        let mut entry = make_entry(draft_meta("de"), "fixture-hello = Hallo\n");
        entry.aliases = aliases;
        assert!(CatalogRegistry::new(vec![en_entry(COMPLETE_BODY), entry]).is_ok());

        let alias65: &'static str = Box::leak(format!("{tag64}g").into_boxed_str());
        let aliases: &'static [&'static str] = Box::leak(vec![alias65].into_boxed_slice());
        let mut entry = make_entry(draft_meta("de"), "fixture-hello = Hallo\n");
        entry.aliases = aliases;
        let error = CatalogRegistry::new(vec![en_entry(COMPLETE_BODY), entry])
            .err()
            .unwrap();
        assert!(matches!(error, CatalogRegistryError::AliasTooLong { .. }));
        assert_bounded_display(&error);
    }

    #[test]
    fn diagnostics_do_not_echo_untrusted_values() {
        let mut declared = en_meta();
        declared.autonym = "HeaderSecret".to_string();
        let mut entry = make_entry(en_meta(), COMPLETE_BODY);
        entry.source = source(format!("{}{COMPLETE_BODY}", header(&declared)));
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(matches!(
            &error,
            CatalogError::MetadataMismatch {
                field: "autonym",
                ..
            }
        ));
        let display = error.to_string();
        assert!(!display.contains("HeaderSecret"));
        assert!(!display.contains("Autonym en"));
        assert_bounded_display(&error);

        let mut meta = draft_meta("de");
        meta.tag = "\u{202e}".repeat(16);
        let entry = make_entry(meta, "fixture-hello = Hello\n");
        let error = load_catalog(&entry, &messages()).err().unwrap();
        let display = error.to_string();
        assert!(!display.contains('\u{202e}'));
        assert!(display.contains("\\u{202e}"));
        assert_bounded_display(&error);

        let prefix = "# lumenark: direction = ";
        let line = format!("{prefix}{}\n", "X".repeat(1024));
        let error = parse_header("en", &line).err().unwrap();
        assert!(!error.to_string().contains(&"X".repeat(64)));
        assert_bounded_display(&error);
    }

    #[test]
    fn invalid_utf8_is_a_runtime_catalog_error() {
        let mut entry = make_entry(draft_meta("de"), "fixture-hello = Hallo\n");
        entry.source = Cow::Borrowed(&[0xff]);
        let error = load_catalog(&entry, &messages()).err().unwrap();
        assert!(matches!(&error, CatalogError::Safety { reason, .. } if reason.contains("UTF-8")));
        assert_bounded_display(&error);
    }

    #[test]
    fn legitimate_mixed_script_crlf_and_select_prose_load_unchanged() {
        let body = r#"fixture-count = { $count ->
    [one] One
   *[other] He said "hello \u0041" and { "nested" } plus \u0000
}
"#;
        let catalog = load_catalog(&make_entry(draft_meta("de"), body), &messages()).unwrap();
        let args = MessageArgs::new().with("count", 2_i64);
        assert_eq!(
            catalog.format("fixture-count", &args).as_deref(),
            Some(r#"He said "hello \u0041" and nested plus \u0000"#)
        );

        let mut entry = make_entry(
            draft_meta("de"),
            "fixture-hello = سلام five ا\u{200c} क्ष e\u{301} 写真 ❤️\n",
        );
        let text = String::from_utf8(entry.source.to_vec())
            .unwrap()
            .replace('\n', "\r\n");
        entry.source = source(text);
        let catalog = load_catalog(&entry, &messages()).unwrap();
        assert_eq!(
            catalog
                .format("fixture-hello", &MessageArgs::new())
                .as_deref(),
            Some("سلام five ا\u{200c} क्ष e\u{301} 写真 ❤️")
        );
    }
}
