//! Parsing for the small, explicit query language accepted by automation
//! frontends. Structured MCP filters remain available for everything else.

use chrono::NaiveDate;
use lumenark_core::{ColorLabel, Flag, PhotoFilter};

use crate::ServiceError;

/// Parse text and the supported `key:value` / `rating>=N` terms into a filter.
///
/// Unknown operators are errors rather than silently becoming text. In
/// particular, camera/lens terms are rejected until those EXIF fields are
/// persisted in the catalog.
pub fn parse_library_query(query: &str) -> Result<PhotoFilter, ServiceError> {
    let mut filter = PhotoFilter::default();
    let mut text = Vec::new();
    for term in query.split_whitespace() {
        if let Some(value) = term.strip_prefix("rating>=") {
            let rating = parse_number(value, "rating")?;
            if rating > 5 {
                return Err(invalid("rating must be between 0 and 5"));
            }
            filter.min_rating = rating;
        } else if let Some(value) = term
            .strip_prefix("label:")
            .or_else(|| term.strip_prefix("label="))
        {
            let label = ColorLabel::from_name(value)
                .ok_or_else(|| invalid(format!("unknown color label '{value}'")))?;
            if !filter.labels.contains(&label) {
                filter.labels.push(label);
            }
        } else if let Some(value) = term
            .strip_prefix("flag:")
            .or_else(|| term.strip_prefix("flag="))
        {
            filter.flag = Some(match value {
                "pick" => Flag::Pick,
                "reject" => Flag::Reject,
                "none" => Flag::None,
                _ => return Err(invalid(format!("unknown flag '{value}'"))),
            });
        } else if let Some(value) = term
            .strip_prefix("from:")
            .or_else(|| term.strip_prefix("from="))
        {
            filter.from = Some(parse_date(value)?);
        } else if let Some(value) = term
            .strip_prefix("to:")
            .or_else(|| term.strip_prefix("to="))
        {
            filter.to = Some(parse_date(value)?);
        } else if term.starts_with("camera:")
            || term.starts_with("camera=")
            || term.starts_with("lens:")
            || term.starts_with("lens=")
            || term.starts_with("keyword:")
            || term.starts_with("keyword=")
            || term.contains("<=")
            || term.starts_with("rating>")
            || term.starts_with("rating<")
            || term.contains("rating=")
        {
            return Err(invalid(format!(
                "unsupported query term '{term}'; use the structured filters supported by this phase"
            )));
        } else {
            text.push(term);
        }
    }
    filter.text = text.join(" ");
    Ok(filter)
}

fn parse_number(value: &str, name: &str) -> Result<u8, ServiceError> {
    value
        .parse::<u8>()
        .map_err(|_| invalid(format!("{name} must be an integer from 0 to 5")))
}

fn parse_date(value: &str) -> Result<NaiveDate, ServiceError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| invalid(format!("date '{value}' must use YYYY-MM-DD")))
}

fn invalid(message: impl Into<String>) -> ServiceError {
    ServiceError::InvalidParameter(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_spec_rating_example() {
        let filter = parse_library_query("sunset rating>=4").unwrap();
        assert_eq!(filter.text, "sunset");
        assert_eq!(filter.min_rating, 4);
    }

    #[test]
    fn parses_supported_structured_terms() {
        let filter =
            parse_library_query("label:green flag:pick from:2025-01-02 to=2025-02-03 portrait")
                .unwrap();
        assert_eq!(filter.labels, [ColorLabel::Green]);
        assert_eq!(filter.flag, Some(Flag::Pick));
        assert_eq!(filter.from.unwrap().to_string(), "2025-01-02");
        assert_eq!(filter.to.unwrap().to_string(), "2025-02-03");
        assert_eq!(filter.text, "portrait");
    }

    #[test]
    fn rejects_unknown_or_unavailable_terms() {
        for query in ["rating<=4", "camera:Canon", "lens=50mm", "keyword:sunset"] {
            assert!(parse_library_query(query).is_err(), "{query}");
        }
        assert!(parse_library_query("rating>=6").is_err());
        assert!(parse_library_query("from:yesterday").is_err());
    }
}
