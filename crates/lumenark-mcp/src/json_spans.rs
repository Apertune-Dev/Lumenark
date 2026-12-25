//! Minimal JSON object-span lexer used before serde_json converts numbers.

use std::collections::HashMap;
use std::ops::Range;

pub(crate) type Span = Range<usize>;
pub(crate) type Fields = HashMap<String, Span>;

pub(crate) fn top_fields(input: &[u8]) -> Option<Fields> {
    let (fields, end) = fields_at(input, 0)?;
    let mut scanner = Scanner { input, pos: end };
    scanner.whitespace();
    (scanner.pos == input.len()).then_some(fields)
}

pub(crate) fn nested_fields(input: &[u8], span: Span) -> Option<Fields> {
    let (fields, end) = fields_at(input, span.start)?;
    (end == span.end).then_some(fields)
}

pub(crate) fn string(input: &[u8], span: Span) -> Option<String> {
    serde_json::from_slice(input.get(span)?).ok()
}

fn fields_at(input: &[u8], start: usize) -> Option<(Fields, usize)> {
    let mut scanner = Scanner { input, pos: start };
    let fields = scanner.fields(0)?;
    Some((fields, scanner.pos))
}

struct Scanner<'a> {
    input: &'a [u8],
    pos: usize,
}

impl Scanner<'_> {
    fn fields(&mut self, depth: usize) -> Option<Fields> {
        let input = self.input;
        let mut fields = HashMap::new();
        self.object(depth, |key, value| {
            let key = string(input, key)?;
            fields.insert(key, value);
            Some(())
        })?;
        Some(fields)
    }

    fn object(
        &mut self,
        depth: usize,
        mut on_field: impl FnMut(Span, Span) -> Option<()>,
    ) -> Option<()> {
        self.whitespace();
        self.expect(b'{')?;
        self.whitespace();
        if self.consume(b'}') {
            return Some(());
        }
        loop {
            let key = self.string_span()?;
            self.whitespace();
            self.expect(b':')?;
            self.whitespace();
            let start = self.pos;
            self.skip_value(depth + 1)?;
            let end = self.pos;
            on_field(key, start..end)?;
            self.whitespace();
            if self.consume(b'}') {
                return Some(());
            }
            self.expect(b',')?;
            self.whitespace();
        }
    }

    fn skip_object(&mut self, depth: usize) -> Option<()> {
        self.object(depth, |_, _| Some(()))
    }

    fn skip_array(&mut self, depth: usize) -> Option<()> {
        self.whitespace();
        self.expect(b'[')?;
        self.whitespace();
        if self.consume(b']') {
            return Some(());
        }
        loop {
            self.skip_value(depth + 1)?;
            self.whitespace();
            if self.consume(b']') {
                return Some(());
            }
            self.expect(b',')?;
            self.whitespace();
        }
    }

    fn skip_value(&mut self, depth: usize) -> Option<()> {
        if depth > 128 {
            return None;
        }
        self.whitespace();
        match self.peek()? {
            b'"' => {
                self.string_span()?;
                Some(())
            }
            b'{' => self.skip_object(depth),
            b'[' => self.skip_array(depth),
            b't' => self.literal(b"true"),
            b'f' => self.literal(b"false"),
            b'n' => self.literal(b"null"),
            b'-' | b'0'..=b'9' => self.number(),
            _ => None,
        }
    }

    fn string_span(&mut self) -> Option<Span> {
        self.whitespace();
        self.expect(b'"')?;
        let start = self.pos - 1;
        loop {
            match self.next()? {
                b'"' => {
                    let span = start..self.pos;
                    std::str::from_utf8(self.input.get(span.clone())?).ok()?;
                    return Some(span);
                }
                b'\\' => match self.next()? {
                    b'"' | b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' => {}
                    b'u' => {
                        for _ in 0..4 {
                            if !self.next()?.is_ascii_hexdigit() {
                                return None;
                            }
                        }
                    }
                    _ => return None,
                },
                0..=0x1f => return None,
                _ => {}
            }
        }
    }

    fn number(&mut self) -> Option<()> {
        self.whitespace();
        self.consume(b'-');
        match self.next()? {
            b'0' => {
                if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                    return None;
                }
            }
            b'1'..=b'9' => self.digits(),
            _ => return None,
        }
        if self.consume(b'.') {
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return None;
            }
            self.digits();
        }
        if self.peek().is_some_and(|byte| matches!(byte, b'e' | b'E')) {
            self.pos += 1;
            if self.peek().is_some_and(|byte| matches!(byte, b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return None;
            }
            self.digits();
        }
        if let Some(byte) = self.peek()
            && !is_whitespace(byte)
            && !matches!(byte, b',' | b']' | b'}')
        {
            return None;
        }
        Some(())
    }

    fn digits(&mut self) {
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.pos += 1;
        }
    }

    fn literal(&mut self, literal: &[u8]) -> Option<()> {
        if self.input.get(self.pos..)?.starts_with(literal) {
            self.pos += literal.len();
            Some(())
        } else {
            None
        }
    }

    fn whitespace(&mut self) {
        while self.peek().is_some_and(is_whitespace) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, expected: u8) -> Option<()> {
        self.consume(expected).then_some(())
    }

    fn consume(&mut self, expected: u8) -> bool {
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }
}

fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_cover_nested_values_and_special_keys() {
        let input = br#" {"method":"tools/call","params":{"name":"develop_export_render","_meta":{"$serde_json::private::RawValue":null,"nested":[1,{"x":true}]},"arguments":{"max_edge":1e3}}} "#;
        let top = top_fields(input).unwrap();
        let params = nested_fields(input, top["params"].clone()).unwrap();
        assert_eq!(
            string(input, params["name"].clone()).as_deref(),
            Some("develop_export_render")
        );
        let arguments = nested_fields(input, params["arguments"].clone()).unwrap();
        assert_eq!(&input[arguments["max_edge"].clone()], b"1e3");
        assert!(params.contains_key("_meta"));
    }

    #[test]
    fn invalid_numbers_and_excess_depth_are_rejected() {
        assert!(top_fields(br#"{"x":01}"#).is_none());
        assert!(top_fields(br#"{"x":1.}"#).is_none());
        assert!(top_fields(br#"{"x":1e}"#).is_none());
        let deep = format!("{{\"x\":{}0{}}}", "[".repeat(129), "]".repeat(129));
        assert!(top_fields(deep.as_bytes()).is_none());
    }
}
