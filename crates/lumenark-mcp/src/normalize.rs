//! Preserve exact render-number semantics before rmcp parses JSON into `Value`.

use std::io;

use rmcp::transport::async_rw::DEFAULT_MAX_LINE_LENGTH;
use tokio::io::AsyncRead;
use tokio_util::bytes::{Bytes, BytesMut};
use tokio_util::codec::{Decoder, FramedRead};
use tokio_util::io::StreamReader;

use crate::dto::MAX_SEARCH_THUMBNAILS;
use crate::json_spans::{Fields, nested_fields, string, top_fields};

const UTF8_BOM: &[u8; 3] = b"\xEF\xBB\xBF";

/// Normalize render/search numbers in a byte stream while leaving framing and all
/// other messages to rmcp's existing `AsyncRwTransport`.
pub fn normalize_render_input<R>(read: R) -> impl AsyncRead + Send + Unpin + 'static
where
    R: AsyncRead + Send + Unpin + 'static,
{
    StreamReader::new(FramedRead::new(read, RenderNumberCodec::default()))
}

struct RenderNumberCodec {
    max_line_length: usize,
    passthrough: bool,
}

impl Default for RenderNumberCodec {
    fn default() -> Self {
        Self {
            max_line_length: DEFAULT_MAX_LINE_LENGTH,
            passthrough: false,
        }
    }
}

impl RenderNumberCodec {
    fn finish_line(&self, line: BytesMut) -> Result<Bytes, io::Error> {
        if line.len() <= self.max_line_length {
            match normalize_render_line(&line) {
                Ok(Some(normalized)) => return Ok(Bytes::from(normalized)),
                Ok(None) => {}
                Err(()) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "recognized tool input could not be validated",
                    ));
                }
            }
        }
        // Oversized and unrelated lines retain their original bytes. In particular,
        // rmcp remains responsible for enforcing its incoming-line limit.
        Ok(line.freeze())
    }
}

impl Decoder for RenderNumberCodec {
    type Item = Bytes;
    type Error = io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Bytes>, Self::Error> {
        if self.passthrough {
            if src.is_empty() {
                return Ok(None);
            }
            if let Some(index) = src.iter().position(|byte| *byte == b'\n') {
                let line = src.split_to(index + 1);
                self.passthrough = false;
                return Ok(Some(line.freeze()));
            }
            return Ok(Some(src.split().freeze()));
        }

        if let Some(index) = src.iter().position(|byte| *byte == b'\n') {
            let line = src.split_to(index + 1);
            return Ok(Some(self.finish_line(line)?));
        }
        if src.len() >= self.max_line_length {
            // Do not buffer an unbounded line here. Pass the prefix and tail through
            // so AsyncRwTransport applies its normal oversized-line handling.
            self.passthrough = true;
            return Ok(Some(src.split().freeze()));
        }
        Ok(None)
    }

    fn decode_eof(&mut self, src: &mut BytesMut) -> Result<Option<Bytes>, Self::Error> {
        if src.is_empty() {
            Ok(None)
        } else {
            // AsyncRwTransport ignores an incomplete trailing message at EOF.
            Ok(Some(src.split().freeze()))
        }
    }
}

fn json_exponent(text: &str) -> Option<i64> {
    let (negative, digits) = if let Some(digits) = text.strip_prefix('-') {
        (true, digits)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    };
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let value = digits.bytes().fold(0i64, |value, digit| {
        value
            .saturating_mul(10)
            .saturating_add(i64::from(digit - b'0'))
    });
    Some(if negative { -value } else { value })
}

fn accumulate_decimal(value: u32, digit: u8, maximum: u32) -> Option<u32> {
    if !digit.is_ascii_digit() {
        return None;
    }
    let next = value
        .checked_mul(10)?
        .checked_add(u32::from(digit - b'0'))?;
    (next <= maximum).then_some(next)
}

/// Evaluate an exact JSON decimal without an `f64` rounding step.
fn exact_json_integer(text: &str, maximum: u32) -> Option<u32> {
    let (mantissa, exponent) = if let Some(index) = text.find(['e', 'E']) {
        (&text[..index], json_exponent(&text[index + 1..])?)
    } else {
        (text, 0)
    };
    let (negative, mantissa) = mantissa
        .strip_prefix('-')
        .map_or((false, mantissa), |mantissa| (true, mantissa));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = || whole.bytes().chain(fraction.bytes());
    if digits().all(|digit| digit == b'0') {
        return Some(0);
    }
    if negative {
        return None;
    }

    let fraction_length = i64::try_from(fraction.len()).unwrap_or(i64::MAX);
    let scale = exponent.saturating_sub(fraction_length);
    if scale >= 0 {
        let mut value = digits().try_fold(0u32, |value, digit| {
            accumulate_decimal(value, digit, maximum)
        })?;
        for _ in 0..scale {
            value = accumulate_decimal(value, b'0', maximum)?;
        }
        return Some(value);
    }

    let discarded = usize::try_from(scale.unsigned_abs()).unwrap_or(usize::MAX);
    let total = whole.len().saturating_add(fraction.len());
    if discarded >= total {
        return None;
    }
    let kept = total - discarded;
    let mut value = 0u32;
    for (index, digit) in digits().enumerate() {
        if index < kept {
            value = accumulate_decimal(value, digit, maximum)?;
        } else if digit != b'0' {
            return None;
        }
    }
    Some(value)
}

/// Whether an exact JSON decimal is mathematically integral, without converting
/// it to a bounded integer or an `f64`.
fn exact_json_is_integer(text: &str) -> Option<bool> {
    let (mantissa, exponent) = if let Some(index) = text.find(['e', 'E']) {
        (&text[..index], json_exponent(&text[index + 1..])?)
    } else {
        (text, 0)
    };
    let mantissa = mantissa.strip_prefix('-').unwrap_or(mantissa);
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if whole.is_empty() {
        return None;
    }
    let digits = || whole.bytes().chain(fraction.bytes());
    if !digits().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    if digits().all(|digit| digit == b'0') {
        return Some(true);
    }

    let fraction_length = i64::try_from(fraction.len()).unwrap_or(i64::MAX);
    let scale = exponent.saturating_sub(fraction_length);
    if scale >= 0 {
        return Some(true);
    }
    let discarded = usize::try_from(scale.unsigned_abs()).unwrap_or(usize::MAX);
    let total = whole.len().saturating_add(fraction.len());
    if discarded >= total {
        return Some(false);
    }
    let kept = total - discarded;
    Some(digits().skip(kept).all(|digit| digit == b'0'))
}

fn search_thumbnail_replacement(
    line: &[u8],
    prefix_len: usize,
    json: &[u8],
    arguments: &Fields,
) -> Result<Option<(usize, usize, &'static str)>, ()> {
    let Some(span) = arguments.get("thumbnails") else {
        return Ok(None);
    };
    let Some(raw) = json.get(span.clone()) else {
        return Err(());
    };
    let Ok(lexeme) = std::str::from_utf8(raw) else {
        return Err(());
    };
    if !lexeme
        .as_bytes()
        .first()
        .is_some_and(|byte| *byte == b'-' || byte.is_ascii_digit())
        || exact_json_integer(lexeme, MAX_SEARCH_THUMBNAILS).is_some()
    {
        return Ok(None);
    }
    let replacement = if exact_json_is_integer(lexeme).ok_or(())? {
        "-1"
    } else {
        "[]"
    };
    if replacement == lexeme {
        return Ok(None);
    }
    let start = prefix_len.checked_add(span.start).ok_or(())?;
    let end = prefix_len.checked_add(span.end).ok_or(())?;
    if end > line.len() {
        return Err(());
    }
    Ok(Some((start, end, replacement)))
}

/// Replace invalid render/search number lexemes in tool arguments. Valid
/// integers remain byte-for-byte unchanged. Every replacement is no longer than
/// the original number, so rmcp's input limit is never made stricter.
fn normalize_render_line(line: &[u8]) -> Result<Option<Vec<u8>>, ()> {
    let (prefix, json) = if let Some(rest) = line.strip_prefix(UTF8_BOM) {
        (&UTF8_BOM[..], rest)
    } else {
        (&[][..], line)
    };
    let json = json.strip_suffix(b"\n").unwrap_or(json);
    let json = json.strip_suffix(b"\r").unwrap_or(json);
    let Some(top) = top_fields(json) else {
        return if contains_validated_tool_name(json) {
            Err(())
        } else {
            Ok(None)
        };
    };
    let Some(method_span) = top.get("method") else {
        return Ok(None);
    };
    let Some(method) = string(json, method_span.clone()) else {
        return Ok(None);
    };
    if method != "tools/call" {
        return Ok(None);
    }
    let Some(params_span) = top.get("params") else {
        return Ok(None);
    };
    let Some(params) = nested_fields(json, params_span.clone()) else {
        return Ok(None);
    };
    let Some(name_span) = params.get("name") else {
        return Ok(None);
    };
    let Some(name) = string(json, name_span.clone()) else {
        return Ok(None);
    };
    if name != "develop_export_render" && name != "library_search" {
        return Ok(None);
    }
    let Some(arguments_span) = params.get("arguments") else {
        return Ok(None);
    };
    if json.get(arguments_span.start) != Some(&b'{') {
        // rmcp rejects non-object arguments before a tool DTO exists.
        return Ok(None);
    }
    let Some(arguments) = nested_fields(json, arguments_span.clone()) else {
        return Err(());
    };

    let mut replacements = Vec::new();
    if name == "library_search" {
        if let Some(replacement) =
            search_thumbnail_replacement(line, prefix.len(), json, &arguments)?
        {
            replacements.push(replacement);
        }
    } else {
        for (field, maximum) in [("max_edge", 2048), ("quality", 100)] {
            let Some(span) = arguments.get(field) else {
                continue;
            };
            let Some(raw) = json.get(span.clone()) else {
                return Err(());
            };
            let Ok(lexeme) = std::str::from_utf8(raw) else {
                return Err(());
            };
            if !lexeme
                .as_bytes()
                .first()
                .is_some_and(|byte| *byte == b'-' || byte.is_ascii_digit())
            {
                continue;
            }
            if exact_json_integer(lexeme, maximum)
                .is_some_and(|value| (1..=maximum).contains(&value))
            {
                continue;
            }
            // Zero is the only invalid one-byte JSON number. Every other invalid
            // number has room for -1; both are rejected by the existing DTO/policy.
            let replacement = if lexeme.len() == 1 { "0" } else { "-1" };
            if replacement == lexeme {
                continue;
            }
            let start = prefix.len().checked_add(span.start).ok_or(())?;
            let end = prefix.len().checked_add(span.end).ok_or(())?;
            if end > line.len() {
                return Err(());
            }
            replacements.push((start, end, replacement));
        }
    }
    if replacements.is_empty() {
        return Ok(None);
    }

    replacements.sort_unstable_by_key(|(start, _, _)| *start);
    let mut output = Vec::with_capacity(line.len());
    let mut cursor = 0;
    for (start, end, replacement) in replacements {
        if start < cursor {
            return Err(());
        }
        let Some(bytes) = line.get(cursor..start) else {
            return Err(());
        };
        output.extend_from_slice(bytes);
        output.extend_from_slice(replacement.as_bytes());
        cursor = end;
    }
    let Some(bytes) = line.get(cursor..) else {
        return Err(());
    };
    output.extend_from_slice(bytes);
    debug_assert!(output.len() <= line.len());
    Ok(Some(output))
}

fn contains_validated_tool_name(json: &[u8]) -> bool {
    const NAMES: &[&[u8]] = &[b"develop_export_render", b"library_search"];
    NAMES
        .iter()
        .any(|name| json.windows(name.len()).any(|window| window == *name))
}

#[cfg(test)]
pub(crate) fn decode_normalized_arguments(literal: &str) -> serde_json::Value {
    let line = format!(
        r#"{{"jsonrpc":"2.0","id":"test","method":"tools/call","params":{{"name":"develop_export_render","arguments":{literal}}}}}"#
    );
    let normalized = match normalize_render_line(line.as_bytes()) {
        Ok(Some(normalized)) => normalized,
        Ok(None) => line.into_bytes(),
        Err(()) => panic!("render input must be valid in this test"),
    };
    let value: serde_json::Value = serde_json::from_slice(&normalized).unwrap();
    value.pointer("/params/arguments").unwrap().clone()
}

#[cfg(test)]
pub(crate) fn decode_normalized_search_arguments(literal: &str) -> serde_json::Value {
    let line = format!(
        r#"{{"jsonrpc":"2.0","id":"test","method":"tools/call","params":{{"name":"library_search","arguments":{literal}}}}}"#
    );
    let normalized = match normalize_render_line(line.as_bytes()) {
        Ok(Some(normalized)) => normalized,
        Ok(None) => line.into_bytes(),
        Err(()) => panic!("search input must be valid in this test"),
    };
    let value: serde_json::Value = serde_json::from_slice(&normalized).unwrap();
    value.pointer("/params/arguments").unwrap().clone()
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    #[test]
    fn exact_render_numbers_are_validated_before_value_parsing() {
        for (literal, expected_edge, expected_quality) in [
            (r#"{"max_edge":1024.0,"quality":85.0}"#, 1024.0, 85.0),
            (r#"{"max_edge":1e3,"quality":8.5e1}"#, 1000.0, 85.0),
            (
                r#"{"max_edge":1000e-3,"quality":100.0000000000000000}"#,
                1.0,
                100.0,
            ),
            (
                r#"{"max_edge":1.0000000000000001,"quality":100.0000000000000001}"#,
                -1.0,
                -1.0,
            ),
            (
                r#"{"max_edge":1e999999999999999999999,"quality":1e-999999999999999999999}"#,
                -1.0,
                -1.0,
            ),
            (
                r#"{"max_edge":2048.0000000000000001,"quality":85}"#,
                -1.0,
                85.0,
            ),
            (r#"{"max_edge":32,"quality":80}"#, 32.0, 80.0),
            (r#"{"max_edge":-0,"quality":-0.0}"#, -1.0, -1.0),
        ] {
            let arguments = decode_normalized_arguments(literal);
            assert_eq!(arguments["max_edge"].as_f64(), Some(expected_edge));
            assert_eq!(arguments["quality"].as_f64(), Some(expected_quality));
        }
    }

    #[test]
    fn exact_search_thumbnail_numbers_are_validated_before_value_parsing() {
        for (literal, expected) in [
            (r#"{"thumbnails":0}"#, 0.0),
            (r#"{"thumbnails":-0}"#, 0.0),
            (r#"{"thumbnails":-0.0}"#, 0.0),
            (r#"{"thumbnails":-0e10}"#, 0.0),
            (r#"{"thumbnails":12}"#, 12.0),
            (r#"{"thumbnails":12.0}"#, 12.0),
            (r#"{"thumbnails":1e1}"#, 10.0),
            (r#"{"thumbnails":20.0}"#, 20.0),
            (r#"{"thumbnails":1.0000000000000000}"#, 1.0),
        ] {
            let arguments = decode_normalized_search_arguments(literal);
            assert_eq!(
                arguments["thumbnails"].as_f64(),
                Some(expected),
                "{literal}"
            );
        }
        for (literal, expected) in [
            (
                r#"{"thumbnails":1.0000000000000001}"#,
                serde_json::json!([]),
            ),
            (r#"{"thumbnails":1.5}"#, serde_json::json!([])),
            (r#"{"thumbnails":-1.5}"#, serde_json::json!([])),
            (r#"{"thumbnails":21.5}"#, serde_json::json!([])),
            (
                r#"{"thumbnails":1e-999999999999999999999}"#,
                serde_json::json!([]),
            ),
            (r#"{"thumbnails":21}"#, serde_json::json!(-1)),
            (r#"{"thumbnails":-1}"#, serde_json::json!(-1)),
            (r#"{"thumbnails":4294967296}"#, serde_json::json!(-1)),
            (
                r#"{"thumbnails":1e999999999999999999999}"#,
                serde_json::json!(-1),
            ),
        ] {
            let arguments = decode_normalized_search_arguments(literal);
            assert_eq!(arguments["thumbnails"], expected, "{literal}");
        }
    }

    #[test]
    fn unrelated_and_wrong_typed_arguments_are_left_unchanged() {
        for line in [
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"library_search","arguments":{"max_edge":1.0}}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"develop_export_render","arguments":{"max_edge":"32","quality":null}}}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"develop_export_render","arguments":[]}}"#,
        ] {
            assert!(matches!(normalize_render_line(line.as_bytes()), Ok(None)));
        }
    }

    #[test]
    fn codec_normalizes_a_line_split_across_reads() {
        let line = format!(
            "{}\n",
            r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"develop_export_render","arguments":{"max_edge":1e3,"quality":85.0}}}"#
        );
        let split = 31;
        let mut codec = RenderNumberCodec::default();
        let mut src = BytesMut::from(&line.as_bytes()[..split]);
        assert!(codec.decode(&mut src).unwrap().is_none());
        src.extend_from_slice(&line.as_bytes()[split..]);
        let output = codec.decode(&mut src).unwrap().unwrap();
        let value: Value = serde_json::from_slice(&output).unwrap();
        assert_eq!(
            value
                .pointer("/params/arguments/max_edge")
                .and_then(Value::as_f64),
            Some(1000.0)
        );
        assert_eq!(
            value
                .pointer("/params/arguments/quality")
                .and_then(Value::as_f64),
            Some(85.0)
        );
    }

    #[test]
    fn special_metadata_keys_and_nested_decoys_do_not_bypass_validation() {
        let mut line = Vec::new();
        line.extend_from_slice(UTF8_BOM);
        line.extend_from_slice(
            br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"develop_export_render","_meta":{"$serde_json::private::RawValue":null,"nested":[{"max_edge":1.0000000000000001}]},"arguments":{"max_edge":1.0000000000000001,"quality":85.0}}}"#,
        );
        line.extend_from_slice(b"\r\n");
        let output = normalize_render_line(&line).unwrap().unwrap();
        assert!(output.len() < line.len());
        assert!(output.starts_with(UTF8_BOM));
        assert!(output.ends_with(b"\r\n"));
        let value: Value =
            serde_json::from_slice(&output[UTF8_BOM.len()..output.len() - 2]).unwrap();
        assert_eq!(
            value
                .pointer("/params/arguments/max_edge")
                .and_then(Value::as_i64),
            Some(-1)
        );
        assert_eq!(
            value
                .pointer("/params/arguments/quality")
                .and_then(Value::as_f64),
            Some(85.0)
        );
        assert_eq!(
            value
                .pointer("/params/_meta/nested/0/max_edge")
                .and_then(Value::as_f64),
            Some(1.0),
            "the nested decoy must remain byte-for-byte untouched"
        );
        assert_eq!(
            value.pointer("/params/_meta/$serde_json::private::RawValue"),
            Some(&Value::Null)
        );
    }

    #[test]
    fn recognized_invalid_input_fails_closed() {
        let line = br#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"develop_export_render","arguments":{"max_edge":01}}}
"#;
        assert!(matches!(normalize_render_line(line), Err(())));
        let mut codec = RenderNumberCodec::default();
        let mut src = BytesMut::from(&line[..]);
        assert!(codec.decode(&mut src).is_err());
    }

    #[test]
    fn exact_limit_valid_line_is_not_grown() {
        let prefix = br#"{"jsonrpc":"2.0","id":""#;
        let suffix = br#"","method":"tools/call","params":{"name":"develop_export_render","arguments":{"max_edge":1e3}}}"#;
        let id_length = DEFAULT_MAX_LINE_LENGTH - 1 - prefix.len() - suffix.len();
        let mut line = Vec::with_capacity(DEFAULT_MAX_LINE_LENGTH);
        line.extend_from_slice(prefix);
        line.extend(std::iter::repeat_n(b'x', id_length));
        line.extend_from_slice(suffix);
        line.push(b'\n');
        assert_eq!(line.len(), DEFAULT_MAX_LINE_LENGTH);

        let mut codec = RenderNumberCodec::default();
        let mut src = BytesMut::from(&line[..]);
        let output = codec.decode(&mut src).unwrap().unwrap();
        assert_eq!(output.len(), DEFAULT_MAX_LINE_LENGTH);
        assert_eq!(&output[..], &line[..]);
    }

    #[test]
    fn codec_passes_oversized_lines_through_without_losing_the_next_line() {
        let mut codec = RenderNumberCodec {
            max_line_length: 16,
            passthrough: false,
        };
        let mut src = BytesMut::from(&b"1234567890123456"[..]);
        let first = codec.decode(&mut src).unwrap().unwrap();
        assert!(codec.passthrough);
        src.extend_from_slice(b"7890\n{}\n");
        let second = codec.decode(&mut src).unwrap().unwrap();
        assert!(!codec.passthrough);
        let third = codec.decode(&mut src).unwrap().unwrap();
        let output = [first, second, third].concat();
        assert_eq!(output, b"12345678901234567890\n{}\n");
    }
}
