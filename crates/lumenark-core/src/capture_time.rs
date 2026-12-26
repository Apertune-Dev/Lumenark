//! Capture-time zone details associated with an image's effective local time.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::CoreError;

/// Current serialized version of [`CaptureTimeDetails`].
pub const CAPTURE_TIME_DETAILS_VERSION: u32 = 1;
const SECONDS_PER_DAY: i32 = 24 * 60 * 60;

/// Where the effective capture-time value came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaptureTimeProvenance {
    Exif,
    Xmp,
    FileModified,
    User,
    Legacy,
}

/// The value read from the original file before a user edit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureTimeOriginal {
    pub local: NaiveDateTime,
    #[serde(default)]
    pub offset_seconds: Option<i32>,
    #[serde(default)]
    pub zone_name: Option<String>,
    pub provenance: CaptureTimeProvenance,
    pub has_capture_time: bool,
    /// The lexical source value, retained even when its offset is invalid or unknown.
    pub raw: String,
}

/// Additional capture-time information. The effective local value remains `ImageRef.captured_at`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaptureTimeDetails {
    #[serde(default = "current_version")]
    pub version: u32,
    #[serde(default)]
    pub offset_seconds: Option<i32>,
    #[serde(default)]
    pub zone_name: Option<String>,
    pub provenance: CaptureTimeProvenance,
    #[serde(default)]
    pub original: Option<CaptureTimeOriginal>,
}

const fn current_version() -> u32 {
    CAPTURE_TIME_DETAILS_VERSION
}

impl CaptureTimeDetails {
    pub fn new(provenance: CaptureTimeProvenance) -> Self {
        Self {
            version: CAPTURE_TIME_DETAILS_VERSION,
            offset_seconds: None,
            zone_name: None,
            provenance,
            original: None,
        }
    }

    /// Construct details for a value read from a file, retaining that value for a later reset.
    pub fn from_source(
        local: NaiveDateTime,
        has_capture_time: bool,
        offset_seconds: Option<i32>,
        zone_name: Option<String>,
        provenance: CaptureTimeProvenance,
        raw: String,
    ) -> Self {
        let original = CaptureTimeOriginal {
            local,
            offset_seconds,
            zone_name: zone_name.clone(),
            provenance,
            has_capture_time,
            raw,
        };
        Self {
            version: CAPTURE_TIME_DETAILS_VERSION,
            offset_seconds,
            zone_name,
            provenance,
            original: Some(original),
        }
    }

    /// Mark an effective value as user-edited, retaining its previous value if none was stored.
    pub fn mark_user(&mut self, local: NaiveDateTime, has_capture_time: bool) {
        if self.original.is_none() {
            self.original = Some(CaptureTimeOriginal {
                local,
                offset_seconds: self.offset_seconds,
                zone_name: self.zone_name.clone(),
                provenance: self.provenance,
                has_capture_time,
                raw: local.format("%Y-%m-%dT%H:%M:%S").to_string(),
            });
        }
        self.provenance = CaptureTimeProvenance::User;
    }

    /// Set the effective numeric offset. A fixed offset cannot validate a named zone.
    pub fn set_offset(&mut self, offset_seconds: Option<i32>) {
        self.offset_seconds = offset_seconds;
        self.zone_name = None;
        self.provenance = CaptureTimeProvenance::User;
    }

    /// Details after resetting to the original file value.
    pub fn reset(&self) -> Option<Self> {
        self.original.as_ref().map(|original| Self {
            version: CAPTURE_TIME_DETAILS_VERSION,
            offset_seconds: original.offset_seconds,
            zone_name: original.zone_name.clone(),
            provenance: original.provenance,
            original: Some(original.clone()),
        })
    }

    pub fn validate(&self) -> Result<(), CoreError> {
        if self.version != CAPTURE_TIME_DETAILS_VERSION {
            return Err(CoreError::UnsupportedCaptureTimeVersion {
                found: self.version,
                supported: CAPTURE_TIME_DETAILS_VERSION,
            });
        }
        validate_offset(self.offset_seconds)?;
        if let Some(original) = &self.original {
            validate_offset(original.offset_seconds)?;
        }
        Ok(())
    }

    pub fn to_json(&self) -> Result<String, CoreError> {
        self.validate()?;
        Ok(serde_json::to_string(self)?)
    }

    pub fn from_json(text: &str) -> Result<Self, CoreError> {
        let details: Self = serde_json::from_str(text)?;
        details.validate()?;
        Ok(details)
    }
}

fn validate_offset(offset: Option<i32>) -> Result<(), CoreError> {
    if let Some(seconds) = offset
        && (seconds.unsigned_abs() >= SECONDS_PER_DAY as u32 || seconds % 60 != 0)
    {
        return Err(CoreError::InvalidCaptureTimeDetails(format!(
            "Invalid numeric UTC offset: {seconds} seconds"
        )));
    }
    Ok(())
}

/// Parse an ISO 8601 numeric offset. RFC 3339 `-00:00` means unknown, not UTC.
pub fn parse_utc_offset(text: &str) -> Option<i32> {
    let text = text.trim();
    if text.eq_ignore_ascii_case("z") {
        return Some(0);
    }
    let bytes = text.as_bytes();
    if bytes.len() != 6 || !matches!(bytes[0], b'+' | b'-') || bytes[3] != b':' {
        return None;
    }
    if !bytes[1..3]
        .iter()
        .chain(&bytes[4..6])
        .all(u8::is_ascii_digit)
    {
        return None;
    }
    let hours = text[1..3].parse::<i32>().ok()?;
    let minutes = text[4..6].parse::<i32>().ok()?;
    if hours > 23 || minutes > 59 || (hours == 0 && minutes == 0 && bytes[0] == b'-') {
        return None;
    }
    let seconds = (hours * 60 + minutes) * 60;
    Some(if bytes[0] == b'-' { -seconds } else { seconds })
}

/// Format a whole-minute numeric offset as `+HH:MM` or `-HH:MM`.
pub fn format_utc_offset(seconds: i32) -> Option<String> {
    validate_offset(Some(seconds)).ok()?;
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.unsigned_abs() / 60;
    Some(format!("{sign}{:02}:{:02}", minutes / 60, minutes % 60))
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    fn time() -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2025, 5, 1)
            .unwrap()
            .and_hms_opt(10, 30, 0)
            .unwrap()
    }

    #[test]
    fn offsets_are_parsed_and_formatted_without_inventing_utc() {
        assert_eq!(parse_utc_offset("+05:30"), Some(19_800));
        assert_eq!(parse_utc_offset("-04:00"), Some(-14_400));
        assert_eq!(parse_utc_offset("Z"), Some(0));
        assert_eq!(parse_utc_offset("-00:00"), None);
        assert_eq!(parse_utc_offset("+24:00"), None);
        assert_eq!(parse_utc_offset("+02:60"), None);
        assert_eq!(parse_utc_offset("   :  "), None);
        assert_eq!(format_utc_offset(19_800).as_deref(), Some("+05:30"));
        assert_eq!(format_utc_offset(-14_400).as_deref(), Some("-04:00"));
        assert_eq!(format_utc_offset(30), None);
    }

    #[test]
    fn json_is_versioned_and_backward_compatible() {
        let details = CaptureTimeDetails::from_source(
            time(),
            true,
            Some(7_200),
            Some("Europe/Helsinki".into()),
            CaptureTimeProvenance::Exif,
            "2025:05:01 10:30:00".into(),
        );
        let json = details.to_json().unwrap();
        assert_eq!(CaptureTimeDetails::from_json(&json).unwrap(), details);

        let without_version = json.replace("\"version\":1,", "");
        assert_eq!(
            CaptureTimeDetails::from_json(&without_version).unwrap(),
            details
        );
        assert!(CaptureTimeDetails::from_json("not json").is_err());
        assert!(matches!(
            CaptureTimeDetails::from_json(&json.replace("\"version\":1", "\"version\":2")),
            Err(CoreError::UnsupportedCaptureTimeVersion { found: 2, .. })
        ));
    }

    #[test]
    fn user_edit_and_reset_keep_the_original() {
        let original = CaptureTimeDetails::from_source(
            time(),
            true,
            Some(7_200),
            Some("Europe/Helsinki".into()),
            CaptureTimeProvenance::Exif,
            "raw".into(),
        );
        let mut edited = original.clone();
        edited.mark_user(time(), true);
        edited.set_offset(Some(3_600));
        assert_eq!(edited.provenance, CaptureTimeProvenance::User);
        assert_eq!(edited.zone_name, None);
        assert_eq!(edited.original, original.original);

        let reset = edited.reset().unwrap();
        assert_eq!(reset.offset_seconds, Some(7_200));
        assert_eq!(reset.zone_name.as_deref(), Some("Europe/Helsinki"));
        assert_eq!(reset.provenance, CaptureTimeProvenance::Exif);
        assert_eq!(reset.original.unwrap().local, time());
    }
}
