//! Fail-closed validation for untrusted Fluent catalog source.
//!
//! The raw scanner runs before fluent-syntax's recursive parser. It recognizes
//! the supported Fluent subset rather than searching with regular expressions:
//! pattern text, expressions, select variants, comments, and string literals
//! have different escape and brace rules. The parsed AST must contain the same
//! string-literal slices in the same order, which makes lexer/parser disagreement
//! a hard error. No rejected input is rewritten or partially integrated.

use unicode_general_category::{GeneralCategory, get_general_category};

use super::catalog::{CatalogError, line_at};

/// Maximum raw catalog source size, measured before UTF-8 decoding or allocation.
pub(crate) const MAX_SOURCE_BYTES: usize = 4_194_304;
/// Maximum nested placeable depth in the raw scanner, AST walkers, and resolver.
pub(crate) const MAX_DEPTH: usize = 32;
/// Maximum summed AST static-pattern slices in one message.
pub(crate) const MAX_PATTERN_BYTES: usize = 65_536;
/// Maximum message, argument, or variant identifier size.
pub(crate) const MAX_IDENTIFIER_BYTES: usize = 128;

/// A bounded, control-safe catalog safety error. Fields never contain raw input.
#[derive(Debug, thiserror::Error)]
pub(crate) enum SafetyError {
    #[error("catalog source is {actual} bytes; the limit is {limit}")]
    SourceTooLarge { actual: usize, limit: usize },
    #[error("catalog source is not valid UTF-8 at byte {offset}")]
    InvalidUtf8 { offset: usize },
    #[error("catalog source starts with a Unicode byte-order mark")]
    ByteOrderMark,
    #[error("U+{codepoint:04X} ({category}) is forbidden at byte {offset}")]
    ForbiddenUnicode {
        offset: usize,
        codepoint: u32,
        category: &'static str,
    },
    #[error("bidirectional control U+{codepoint:04X} is forbidden at byte {offset}")]
    BidiControl { offset: usize, codepoint: u32 },
    #[error("noncharacter U+{codepoint:04X} is forbidden at byte {offset}")]
    Noncharacter { offset: usize, codepoint: u32 },
    #[error("invalid string escape at byte {offset}: {reason}")]
    InvalidEscape { offset: usize, reason: &'static str },
    #[error("metadata header line at byte {offset} is {actual} bytes; the limit is {limit}")]
    HeaderLineTooLong {
        offset: usize,
        actual: usize,
        limit: usize,
    },
    #[error("metadata header has more than {limit} fields")]
    TooManyHeaderFields { limit: usize },
    #[error("metadata `{field}` is {actual} bytes; the limit is {limit}")]
    MetadataTooLong {
        field: &'static str,
        actual: usize,
        limit: usize,
    },
    #[error("metadata `{field}` has {actual} Unicode scalar values; the limit is {limit}")]
    MetadataScalarsTooLong {
        field: &'static str,
        actual: usize,
        limit: usize,
    },
    #[error("metadata `{field}` has non-canonical whitespace at byte {offset}")]
    NonCanonicalMetadata { field: &'static str, offset: usize },
    #[error("nested placeable depth exceeds the limit of {limit}")]
    Depth { limit: usize },
    #[error("identifier is {actual} bytes; the limit is {limit}")]
    IdentifierTooLong { actual: usize, limit: usize },
    #[error("message static pattern is {actual} bytes; the limit is {limit}")]
    PatternTooLarge { actual: usize, limit: usize },
    #[error("lexer/parser string-literal disagreement at literal index {index}")]
    StringMismatch { index: usize },
    #[error("lexer found {lexer} string literals but the parser found {parser}")]
    StringCount { lexer: usize, parser: usize },
}

/// A lexical error that maps to an existing stable catalog error category.
#[derive(Debug)]
pub(crate) enum ScanError {
    Safety(SafetyError),
    Unsupported(&'static str),
    Syntax { offset: usize },
}

impl From<SafetyError> for ScanError {
    fn from(error: SafetyError) -> Self {
        Self::Safety(error)
    }
}

/// Convert a safety failure to the public catalog error without echoing input.
pub(crate) fn catalog_error(tag: &str, error: SafetyError) -> CatalogError {
    CatalogError::Safety {
        tag: tag.to_string(),
        reason: error.to_string(),
    }
}

/// Convert a raw-scanner failure to a stable public catalog error.
pub(crate) fn scan_error(tag: &str, source: &str, error: ScanError) -> CatalogError {
    match error {
        ScanError::Safety(error) => catalog_error(tag, error),
        ScanError::Unsupported(what) => CatalogError::UnsupportedEntry {
            tag: tag.to_string(),
            what,
        },
        ScanError::Syntax { offset } => CatalogError::MalformedFluent {
            tag: tag.to_string(),
            reason: format!("syntax error in line {}", line_at(source, offset)),
        },
    }
}

/// Decode and validate raw literal Unicode before any parser or source `String`.
pub(crate) fn decode_source(bytes: &[u8]) -> Result<&str, SafetyError> {
    if bytes.len() > MAX_SOURCE_BYTES {
        return Err(SafetyError::SourceTooLarge {
            actual: bytes.len(),
            limit: MAX_SOURCE_BYTES,
        });
    }
    let source = std::str::from_utf8(bytes).map_err(|error| SafetyError::InvalidUtf8 {
        offset: error.valid_up_to(),
    })?;
    if source.starts_with('\u{feff}') {
        return Err(SafetyError::ByteOrderMark);
    }
    validate_literal(source)?;
    Ok(source)
}

fn validate_literal(source: &str) -> Result<(), SafetyError> {
    let mut chars = source.char_indices().peekable();
    while let Some((offset, character)) = chars.next() {
        if character == '\r' {
            if matches!(chars.peek(), Some((_, '\n'))) {
                continue;
            }
            return Err(SafetyError::ForbiddenUnicode {
                offset,
                codepoint: character as u32,
                category: "Cc",
            });
        }
        validate_character(character, offset)?;
    }
    Ok(())
}

fn is_bidi_control(character: char) -> bool {
    matches!(
        character as u32,
        0x061c
            | 0x200e..=0x200f
            | 0x202a..=0x202e
            | 0x2066..=0x2069
    )
}

fn is_noncharacter(character: char) -> bool {
    let codepoint = character as u32;
    (0xfdd0..=0xfdef).contains(&codepoint)
        || codepoint & 0xffff == 0xfffe
        || codepoint & 0xffff == 0xffff
}

/// Validate one literal or decoded codepoint. Raw CR is handled by the caller
/// so only CRLF can pass; escaped CR always fails here.
fn validate_character(character: char, offset: usize) -> Result<(), SafetyError> {
    if character == '\n' || character == '\t' {
        return Ok(());
    }
    if character == '\r' {
        return Err(SafetyError::ForbiddenUnicode {
            offset,
            codepoint: character as u32,
            category: "Cc",
        });
    }
    if is_bidi_control(character) {
        return Err(SafetyError::BidiControl {
            offset,
            codepoint: character as u32,
        });
    }
    if is_noncharacter(character) {
        return Err(SafetyError::Noncharacter {
            offset,
            codepoint: character as u32,
        });
    }
    // ZWNJ and ZWJ are required for legitimate Persian, Arabic, Indic, and
    // other shaping. Other format controls remain forbidden.
    if matches!(character, '\u{200c}' | '\u{200d}') {
        return Ok(());
    }
    let category = get_general_category(character);
    if matches!(
        category,
        GeneralCategory::Control
            | GeneralCategory::Format
            | GeneralCategory::PrivateUse
            | GeneralCategory::Unassigned
            | GeneralCategory::LineSeparator
            | GeneralCategory::ParagraphSeparator
            | GeneralCategory::Surrogate
    ) {
        return Err(SafetyError::ForbiddenUnicode {
            offset,
            codepoint: character as u32,
            category: category.abbreviation(),
        });
    }
    Ok(())
}

/// Validate a raw metadata value in both registry and file-header paths.
/// `base_offset` is the value's source offset, or zero for a programmatic
/// registry value (making error offsets relative to that value). Metadata is
/// stricter than general catalog text: HTAB/CR/LF are forbidden anywhere and
/// surrounding Unicode whitespace is forbidden, while legitimate Unicode and
/// ZWNJ/ZWJ shaping characters remain valid.
pub(crate) fn validate_metadata_value(
    field: &'static str,
    value: &str,
    base_offset: usize,
) -> Result<(), SafetyError> {
    if let Some((relative, _)) = value
        .char_indices()
        .find(|(_, character)| matches!(character, '\t' | '\r' | '\n'))
    {
        return Err(SafetyError::NonCanonicalMetadata {
            field,
            offset: base_offset + relative,
        });
    }
    if value.chars().next().is_some_and(char::is_whitespace) {
        return Err(SafetyError::NonCanonicalMetadata {
            field,
            offset: base_offset,
        });
    }
    if let Some((relative, character)) = value.char_indices().last()
        && character.is_whitespace()
    {
        return Err(SafetyError::NonCanonicalMetadata {
            field,
            offset: base_offset + relative,
        });
    }
    for (relative, character) in value.char_indices() {
        validate_character(character, base_offset + relative)?;
    }
    Ok(())
}

/// String literals found by the raw scanner, in source order.
pub(crate) struct ScannedSource<'s> {
    pub(crate) strings: Vec<&'s str>,
}

/// Scan the supported Fluent subset before the recursive parser sees it.
pub(crate) fn scan_source(source: &str) -> Result<ScannedSource<'_>, ScanError> {
    Scanner::new(source).scan()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PatternRole {
    InitialLineStart,
    LineStart,
    Continuation,
}

struct Scanner<'s> {
    source: &'s str,
    bytes: &'s [u8],
    position: usize,
    strings: Vec<&'s str>,
}

impl<'s> Scanner<'s> {
    fn new(source: &'s str) -> Self {
        Self {
            source,
            bytes: source.as_bytes(),
            position: 0,
            strings: Vec::new(),
        }
    }

    fn scan(mut self) -> Result<ScannedSource<'s>, ScanError> {
        while self.position < self.bytes.len() {
            self.skip_blank_block();
            if self.position >= self.bytes.len() {
                break;
            }
            if self.byte() == Some(b'#') {
                self.skip_comment_line();
                continue;
            }
            let start = self.position;
            self.scan_pattern(PatternRole::InitialLineStart, 0)?;
            if self.position == start {
                return Err(ScanError::Syntax { offset: start });
            }
        }
        Ok(ScannedSource {
            strings: self.strings,
        })
    }

    fn byte(&self) -> Option<u8> {
        self.bytes.get(self.position).copied()
    }

    fn byte_at(&self, offset: usize) -> Option<u8> {
        self.bytes.get(self.position + offset).copied()
    }

    fn skip_spaces(&mut self) -> usize {
        let start = self.position;
        while self.byte() == Some(b' ') {
            self.position += 1;
        }
        self.position - start
    }

    fn skip_eol(&mut self) -> bool {
        match self.byte() {
            Some(b'\n') => {
                self.position += 1;
                true
            }
            Some(b'\r') if self.byte_at(1) == Some(b'\n') => {
                self.position += 2;
                true
            }
            _ => false,
        }
    }

    fn skip_blank(&mut self) {
        loop {
            match self.byte() {
                Some(b' ') | Some(b'\n') => self.position += 1,
                Some(b'\r') if self.byte_at(1) == Some(b'\n') => self.position += 2,
                _ => break,
            }
        }
    }

    fn skip_blank_block(&mut self) {
        loop {
            let start = self.position;
            self.skip_spaces();
            if !self.skip_eol() {
                self.position = start;
                break;
            }
        }
    }

    fn skip_comment_line(&mut self) {
        while let Some(byte) = self.byte() {
            if byte == b'\n' || byte == b'\r' {
                break;
            }
            self.position += 1;
        }
        self.skip_eol();
    }

    fn expect(&mut self, expected: u8) -> Result<(), ScanError> {
        if self.byte() != Some(expected) {
            return Err(ScanError::Syntax {
                offset: self.position,
            });
        }
        self.position += 1;
        Ok(())
    }

    /// Port the line-boundary rules of fluent-syntax's pattern parser. Quotes
    /// and backslashes in this context are ordinary pattern text.
    fn scan_pattern(&mut self, initial: PatternRole, depth: usize) -> Result<(), ScanError> {
        self.skip_spaces();
        let mut role = if self.skip_eol() {
            self.skip_blank_block();
            PatternRole::LineStart
        } else {
            initial
        };

        while self.position < self.bytes.len() {
            if self.byte() == Some(b'{') {
                self.position += 1;
                self.scan_placeable(depth + 1)?;
                role = PatternRole::Continuation;
                continue;
            }

            let slice_start = self.position;
            if role == PatternRole::LineStart {
                let indent = self.skip_spaces();
                if let Some(byte) = self.byte() {
                    if indent == 0 {
                        if byte != b'\r' && byte != b'\n' {
                            break;
                        }
                    } else if matches!(byte, b'.' | b'}' | b'[' | b'*') {
                        self.position = slice_start;
                        break;
                    }
                } else {
                    break;
                }
            }

            let mut terminated = false;
            while let Some(byte) = self.byte() {
                match byte {
                    b'\n' => {
                        self.position += 1;
                        role = PatternRole::LineStart;
                        terminated = true;
                        break;
                    }
                    b'\r' if self.byte_at(1) == Some(b'\n') => {
                        self.position += 2;
                        role = PatternRole::LineStart;
                        terminated = true;
                        break;
                    }
                    b'{' => {
                        role = PatternRole::Continuation;
                        terminated = true;
                        break;
                    }
                    b'}' => {
                        return Err(ScanError::Syntax {
                            offset: self.position,
                        });
                    }
                    _ => self.position += 1,
                }
            }
            if !terminated {
                break;
            }
        }
        Ok(())
    }

    fn scan_placeable(&mut self, depth: usize) -> Result<(), ScanError> {
        if depth > MAX_DEPTH {
            return Err(SafetyError::Depth { limit: MAX_DEPTH }.into());
        }
        self.skip_blank();
        self.scan_expression(depth)?;
        self.skip_spaces();
        self.expect(b'}')
    }

    fn scan_expression(&mut self, depth: usize) -> Result<(), ScanError> {
        self.scan_inline(depth)?;
        self.skip_blank();
        if self.byte() == Some(b'-') && self.byte_at(1) == Some(b'>') {
            self.position += 2;
            self.skip_spaces();
            if !self.skip_eol() {
                return Err(ScanError::Syntax {
                    offset: self.position,
                });
            }
            self.skip_blank();
            self.scan_variants(depth)?;
        }
        Ok(())
    }

    fn scan_inline(&mut self, depth: usize) -> Result<(), ScanError> {
        match self.byte() {
            Some(b'"') => self.scan_string(),
            Some(b'$') => {
                self.position += 1;
                self.scan_identifier()?;
                Ok(())
            }
            Some(b'{') => {
                self.position += 1;
                self.scan_placeable(depth + 1)
            }
            Some(b'0'..=b'9') => Err(ScanError::Unsupported("numeric literals")),
            Some(b'-') => {
                if matches!(self.byte_at(1), Some(b'a'..=b'z' | b'A'..=b'Z')) {
                    Err(ScanError::Unsupported("term references"))
                } else {
                    Err(ScanError::Unsupported("numeric literals"))
                }
            }
            Some(b'a'..=b'z' | b'A'..=b'Z') => {
                self.scan_identifier()?;
                self.skip_blank();
                if self.byte() == Some(b'(') {
                    Err(ScanError::Unsupported("function references"))
                } else {
                    Err(ScanError::Unsupported("message references"))
                }
            }
            _ => Err(ScanError::Syntax {
                offset: self.position,
            }),
        }
    }

    fn scan_identifier(&mut self) -> Result<&'s str, ScanError> {
        let start = self.position;
        if !matches!(self.byte(), Some(b'a'..=b'z' | b'A'..=b'Z')) {
            return Err(ScanError::Syntax { offset: start });
        }
        self.position += 1;
        while matches!(
            self.byte(),
            Some(b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_')
        ) {
            self.position += 1;
        }
        let identifier = &self.source[start..self.position];
        if identifier.len() > MAX_IDENTIFIER_BYTES {
            return Err(SafetyError::IdentifierTooLong {
                actual: identifier.len(),
                limit: MAX_IDENTIFIER_BYTES,
            }
            .into());
        }
        Ok(identifier)
    }

    fn scan_variants(&mut self, depth: usize) -> Result<(), ScanError> {
        loop {
            if self.byte() == Some(b'*') {
                self.position += 1;
            }
            if self.byte() != Some(b'[') {
                break;
            }
            self.position += 1;
            self.skip_blank();
            if matches!(self.byte(), Some(b'0'..=b'9' | b'-')) {
                return Err(ScanError::Unsupported("numeric literals"));
            }
            self.scan_identifier()?;
            self.skip_blank();
            self.expect(b']')?;
            self.scan_pattern(PatternRole::InitialLineStart, depth)?;
            self.skip_blank();
        }
        Ok(())
    }

    fn scan_string(&mut self) -> Result<(), ScanError> {
        let opening = self.position;
        self.position += 1;
        let start = self.position;
        loop {
            match self.byte() {
                Some(b'"') => {
                    self.strings.push(&self.source[start..self.position]);
                    self.position += 1;
                    return Ok(());
                }
                Some(b'\\') => self.scan_escape()?,
                Some(b'\n' | b'\r') | None => {
                    return Err(ScanError::Syntax { offset: opening });
                }
                Some(_) => self.position += 1,
            }
        }
    }

    fn scan_escape(&mut self) -> Result<(), ScanError> {
        let offset = self.position;
        self.position += 1;
        match self.byte() {
            Some(b'\\' | b'"') => {
                self.position += 1;
                Ok(())
            }
            Some(b'u') => {
                self.position += 1;
                self.scan_unicode_escape(offset, 4)
            }
            Some(b'U') => {
                self.position += 1;
                self.scan_unicode_escape(offset, 6)
            }
            Some(b'{') => Err(SafetyError::InvalidEscape {
                offset,
                reason: "escaped opening brace has no faithful fluent-bundle 0.16 runtime decoding",
            }
            .into()),
            _ => Err(SafetyError::InvalidEscape {
                offset,
                reason: "unknown escape sequence",
            }
            .into()),
        }
    }

    fn scan_unicode_escape(&mut self, offset: usize, digits: usize) -> Result<(), ScanError> {
        let start = self.position;
        let end = start.saturating_add(digits);
        let valid = self.bytes.get(start..end).is_some_and(|sequence| {
            sequence.len() == digits && sequence.iter().all(u8::is_ascii_hexdigit)
        });
        if !valid {
            return Err(SafetyError::InvalidEscape {
                offset,
                reason: "malformed fixed-width hexadecimal escape",
            }
            .into());
        }
        let value = u32::from_str_radix(&self.source[start..end], 16).map_err(|_| {
            SafetyError::InvalidEscape {
                offset,
                reason: "malformed hexadecimal escape",
            }
        })?;
        self.position = end;
        let character = char::from_u32(value).ok_or(SafetyError::InvalidEscape {
            offset,
            reason: "escape is not a Unicode scalar value",
        })?;
        validate_character(character, offset)?;
        Ok(())
    }
}

/// Mutable AST checks shared by every catalog AST walker. String slices are
/// compared with the raw scanner in traversal order and measured before escape
/// decoding, exactly like the raw source limit.
pub(crate) struct AstContext<'a, 's> {
    tag: &'a str,
    scanned: &'a ScannedSource<'s>,
    next_string: usize,
    pattern_bytes: usize,
}

impl<'a, 's> AstContext<'a, 's> {
    pub(crate) fn new(tag: &'a str, scanned: &'a ScannedSource<'s>) -> Self {
        Self {
            tag,
            scanned,
            next_string: 0,
            pattern_bytes: 0,
        }
    }

    pub(crate) fn start_message(&mut self) {
        self.pattern_bytes = 0;
    }

    fn safety(&self, error: SafetyError) -> CatalogError {
        catalog_error(self.tag, error)
    }

    fn add_pattern(&mut self, bytes: usize) -> Result<(), CatalogError> {
        self.pattern_bytes = self.pattern_bytes.saturating_add(bytes);
        if self.pattern_bytes > MAX_PATTERN_BYTES {
            return Err(self.safety(SafetyError::PatternTooLarge {
                actual: self.pattern_bytes,
                limit: MAX_PATTERN_BYTES,
            }));
        }
        Ok(())
    }

    pub(crate) fn depth(&self, depth: usize) -> Result<(), CatalogError> {
        if depth > MAX_DEPTH {
            return Err(self.safety(SafetyError::Depth { limit: MAX_DEPTH }));
        }
        Ok(())
    }

    pub(crate) fn message_identifier(&mut self, identifier: &str) -> Result<(), CatalogError> {
        self.identifier(identifier, false)
    }

    pub(crate) fn argument_identifier(&mut self, identifier: &str) -> Result<(), CatalogError> {
        self.identifier(identifier, true)
    }

    pub(crate) fn variant_identifier(&mut self, identifier: &str) -> Result<(), CatalogError> {
        self.identifier(identifier, true)
    }

    fn identifier(&mut self, identifier: &str, in_pattern: bool) -> Result<(), CatalogError> {
        if identifier.len() > MAX_IDENTIFIER_BYTES {
            return Err(self.safety(SafetyError::IdentifierTooLong {
                actual: identifier.len(),
                limit: MAX_IDENTIFIER_BYTES,
            }));
        }
        if in_pattern {
            self.add_pattern(identifier.len())?;
        }
        Ok(())
    }

    pub(crate) fn text(&mut self, text: &str) -> Result<(), CatalogError> {
        self.add_pattern(text.len())
    }

    pub(crate) fn string(&mut self, value: &str) -> Result<(), CatalogError> {
        let index = self.next_string;
        let Some(expected) = self.scanned.strings.get(index) else {
            return Err(self.safety(SafetyError::StringCount {
                lexer: self.scanned.strings.len(),
                parser: index + 1,
            }));
        };
        if *expected != value {
            return Err(self.safety(SafetyError::StringMismatch { index }));
        }
        // Recheck the exact AST slice. Offset is relative to this literal; the
        // raw scanner has already checked its absolute source offset.
        validate_string_fragment(value).map_err(|error| self.safety(error))?;
        self.next_string += 1;
        self.add_pattern(value.len())
    }

    pub(crate) fn finish_catalog(&self) -> Result<(), CatalogError> {
        if self.next_string != self.scanned.strings.len() {
            return Err(self.safety(SafetyError::StringCount {
                lexer: self.scanned.strings.len(),
                parser: self.next_string,
            }));
        }
        Ok(())
    }
}

/// Revalidate an AST string-literal slice without its surrounding quotes.
fn validate_string_fragment(value: &str) -> Result<(), SafetyError> {
    let bytes = value.as_bytes();
    let mut position = 0;
    while position < bytes.len() {
        match bytes[position] {
            b'\\' => {
                let offset = position;
                position += 1;
                match bytes.get(position).copied() {
                    Some(b'\\' | b'"') => position += 1,
                    Some(b'u') => {
                        position += 1;
                        validate_unicode_fragment(value, &mut position, offset, 4)?;
                    }
                    Some(b'U') => {
                        position += 1;
                        validate_unicode_fragment(value, &mut position, offset, 6)?;
                    }
                    Some(b'{') => {
                        return Err(SafetyError::InvalidEscape {
                            offset,
                            reason: "escaped opening brace has no faithful fluent-bundle 0.16 runtime decoding",
                        });
                    }
                    _ => {
                        return Err(SafetyError::InvalidEscape {
                            offset,
                            reason: "unknown escape sequence",
                        });
                    }
                }
            }
            b'"' | b'\n' | b'\r' => {
                return Err(SafetyError::InvalidEscape {
                    offset: position,
                    reason: "unescaped quote or line ending in a string literal",
                });
            }
            _ => {
                let character =
                    value[position..]
                        .chars()
                        .next()
                        .ok_or(SafetyError::InvalidEscape {
                            offset: position,
                            reason: "invalid UTF-8 boundary in string literal",
                        })?;
                validate_character(character, position)?;
                position += character.len_utf8();
            }
        }
    }
    Ok(())
}

fn validate_unicode_fragment(
    value: &str,
    position: &mut usize,
    offset: usize,
    digits: usize,
) -> Result<(), SafetyError> {
    let start = *position;
    let end = start.saturating_add(digits);
    let valid = value.as_bytes().get(start..end).is_some_and(|sequence| {
        sequence.len() == digits && sequence.iter().all(u8::is_ascii_hexdigit)
    });
    if !valid {
        return Err(SafetyError::InvalidEscape {
            offset,
            reason: "malformed fixed-width hexadecimal escape",
        });
    }
    let scalar =
        u32::from_str_radix(&value[start..end], 16).map_err(|_| SafetyError::InvalidEscape {
            offset,
            reason: "malformed hexadecimal escape",
        })?;
    *position = end;
    let character = char::from_u32(scalar).ok_or(SafetyError::InvalidEscape {
        offset,
        reason: "escape is not a Unicode scalar value",
    })?;
    validate_character(character, offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan(text: &str) -> Result<ScannedSource<'_>, ScanError> {
        let source = decode_source(text.as_bytes()).expect("literal-safe test source");
        scan_source(source)
    }

    fn nested(depth: usize) -> String {
        let mut text = String::from("fixture = ");
        for _ in 0..depth {
            text.push_str("{ ");
        }
        text.push_str("\"x\"");
        for _ in 0..depth {
            text.push_str(" }");
        }
        text.push('\n');
        text
    }

    #[test]
    fn source_limit_utf8_and_bom_are_checked_before_parsing() {
        let exact = vec![b' '; MAX_SOURCE_BYTES];
        assert!(decode_source(&exact).is_ok());
        let oversized = vec![b' '; MAX_SOURCE_BYTES + 1];
        assert!(matches!(
            decode_source(&oversized),
            Err(SafetyError::SourceTooLarge { actual, limit })
                if actual == MAX_SOURCE_BYTES + 1 && limit == MAX_SOURCE_BYTES
        ));
        assert!(matches!(
            decode_source(&[b'f', 0xff]),
            Err(SafetyError::InvalidUtf8 { offset: 1 })
        ));
        assert!(matches!(
            decode_source("\u{feff}fixture = Hello\n".as_bytes()),
            Err(SafetyError::ByteOrderMark)
        ));
    }

    #[test]
    fn literal_dangerous_unicode_is_rejected_with_bounded_errors() {
        let dangerous = [
            '\u{0000}',
            '\u{0007}',
            '\u{00ad}',
            '\u{061c}',
            '\u{200e}',
            '\u{200f}',
            '\u{200b}',
            '\u{202a}',
            '\u{202e}',
            '\u{2028}',
            '\u{2029}',
            '\u{2066}',
            '\u{2069}',
            '\u{378}',
            '\u{e000}',
            '\u{fdd0}',
            '\u{feff}',
            '\u{1fffe}',
        ];
        for character in dangerous {
            let text = format!("fixture = a{character}b\n");
            let error = decode_source(text.as_bytes()).err().unwrap();
            assert!(
                matches!(
                    &error,
                    SafetyError::ForbiddenUnicode { .. }
                        | SafetyError::BidiControl { .. }
                        | SafetyError::Noncharacter { .. }
                ),
                "U+{:04X}: {error}",
                character as u32
            );
            assert!(error.to_string().len() <= 512);
        }
        assert!(decode_source("fixture = a\rb\n".as_bytes()).is_err());
    }

    #[test]
    fn legitimate_unicode_and_intentional_whitespace_are_preserved() {
        let accepted = [
            "fixture = LF\n\tTab\n",
            "fixture = CRLF\r\nNext\r\n",
            "fixture = سلام پنجابی\n",
            "fixture = क्ष त्र ज्ञान\n",
            "fixture = فارسی\u{200c}آزمایش और क्ष\u{200d}\n",
            "fixture = e\u{301} 写真 ❤️\n",
        ];
        for text in accepted {
            assert!(scan(text).is_ok(), "{text:?}");
        }
    }

    #[test]
    fn escaped_dangerous_unicode_is_rejected() {
        let escapes = [
            r"\u0000",
            r"\u000D",
            r"\u00AD",
            r"\u0378",
            r"\u061C",
            r"\u200B",
            r"\u200E",
            r"\u202E",
            r"\u2028",
            r"\u2066",
            r"\uFEFF",
            r"\uFDD0",
            r"\U00E000",
            r"\U01FFFE",
        ];
        for escape in escapes {
            let text = format!("fixture = {{ \"{escape}\" }}\n");
            assert!(matches!(scan(&text), Err(ScanError::Safety(_))), "{escape}");
        }
    }

    #[test]
    fn malformed_ambiguous_and_non_scalar_escapes_are_rejected() {
        let escapes = [
            r"\u12",
            r"\u12G4",
            r"\uD800",
            r"\uDFFF",
            r"\U110000",
            r"\q",
            r"\{",
        ];
        for escape in escapes {
            let text = format!("fixture = {{ \"{escape}\" }}\n");
            assert!(
                matches!(
                    scan(&text),
                    Err(ScanError::Safety(_) | ScanError::Syntax { .. })
                ),
                "{escape}"
            );
        }
        assert!(scan("fixture = { \"unterminated\\\" }\n").is_err());
    }

    #[test]
    fn backslash_parity_is_contextual_and_decoding_is_not_recursive() {
        // Two source backslashes decode to one literal backslash; the following
        // `u0000` is ordinary text, not a second escape.
        assert!(scan(r#"fixture = { "\\u0000" }"#).is_ok());
        assert!(scan(r#"fixture = { "\u0000" }"#).is_err());
        assert!(scan(r#"fixture = { "\\\u0000" }"#).is_err());
        let scanned = scan(r#"fixture = { "\\u0041" }"#).unwrap();
        assert_eq!(scanned.strings, vec![r"\\u0041"]);
    }

    #[test]
    fn nesting_limit_is_exact_and_excludes_strings_and_comments() {
        assert!(scan(&nested(MAX_DEPTH)).is_ok());
        assert!(matches!(
            scan(&nested(MAX_DEPTH + 1)),
            Err(ScanError::Safety(SafetyError::Depth { limit: MAX_DEPTH }))
        ));
        let braces_in_string = format!("fixture = {{ \"{}\" }}\n", "{".repeat(MAX_DEPTH + 1));
        assert!(scan(&braces_in_string).is_ok());
        let braces_in_comment = format!("# {}\nfixture = Hello\n", "{".repeat(100));
        assert!(scan(&braces_in_comment).is_ok());
    }

    #[test]
    fn select_variant_prose_is_not_a_string_literal_context() {
        let text = r#"fixture-count = { $count ->
    [one] One
   *[other] He said "hello \u0041" and { "nested" } plus \u0000
}
"#;
        let scanned = scan(text).unwrap();
        assert_eq!(scanned.strings, vec!["nested"]);
    }

    #[test]
    fn unsupported_expressions_fail_during_the_raw_scan() {
        let cases = [
            (r#"fixture = { NUMBER($count) }"#, "function references"),
            (r#"fixture = { other }"#, "message references"),
            (r#"fixture = { -term }"#, "term references"),
            (r#"fixture = { 1 }"#, "numeric literals"),
        ];
        for (text, expected) in cases {
            assert!(
                matches!(scan(text), Err(ScanError::Unsupported(what)) if what == expected),
                "{text}"
            );
        }
    }
}
