//! Texts and the place that describe a photo.

use serde::{Deserialize, Serialize};

/// What people and cameras say about a photo. Other applications understand all of it.
///
/// `None` is unknown, so the photo or a sidecar can still provide a value. An empty text was
/// removed on purpose.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Description {
    pub title: Option<String>,
    pub caption: Option<String>,
    pub copyright: Option<String>,
    /// Several names are separated by semicolons.
    pub creator: Option<String>,
    /// Latitude and longitude in degrees.
    pub location: Option<[f64; 2]>,
    /// Whether the location was removed on purpose.
    pub location_is_removed: bool,
}

/// A text of a [`Description`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DescriptionText {
    Title,
    Caption,
    Creator,
    Copyright,
}

impl DescriptionText {
    pub const ALL: [Self; 4] = [Self::Title, Self::Caption, Self::Creator, Self::Copyright];

    pub fn name(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Caption => "Caption",
            Self::Creator => "Creator",
            Self::Copyright => "Copyright",
        }
    }
}

impl Description {
    /// Use the values of `other` for everything that is unknown.
    pub fn fill(&mut self, other: Self) {
        let fill = |value: &mut Option<String>, other| *value = value.take().or(other);
        fill(&mut self.title, other.title);
        fill(&mut self.caption, other.caption);
        fill(&mut self.copyright, other.copyright);
        fill(&mut self.creator, other.creator);
        if !self.location_is_removed {
            self.location = self.location.or(other.location);
        }
    }

    /// Empty if it is unknown or was removed.
    pub fn text(&self, text: DescriptionText) -> &str {
        let value = match text {
            DescriptionText::Title => &self.title,
            DescriptionText::Caption => &self.caption,
            DescriptionText::Creator => &self.creator,
            DescriptionText::Copyright => &self.copyright,
        };
        value.as_deref().unwrap_or_default()
    }

    /// Change a text, or remove it if `value` is empty.
    pub fn set_text(&mut self, text: DescriptionText, value: &str) {
        if self.text(text) == value.trim() {
            return;
        }
        let field = match text {
            DescriptionText::Title => &mut self.title,
            DescriptionText::Caption => &mut self.caption,
            DescriptionText::Creator => &mut self.creator,
            DescriptionText::Copyright => &mut self.copyright,
        };
        *field = Some(value.trim().to_string());
    }

    /// Change the location, or remove it.
    pub fn set_location(&mut self, location: Option<[f64; 2]>) {
        self.location = location;
        self.location_is_removed = location.is_none();
    }
}

/// Texts for photos that have none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DescriptionTemplate {
    pub creator: String,
    /// `{year}` stands for the year in which a photo was taken.
    pub copyright: String,
}

impl DescriptionTemplate {
    pub fn is_empty(&self) -> bool {
        self.creator.trim().is_empty() && self.copyright.trim().is_empty()
    }

    /// Fill in what is missing. Texts that were removed stay empty. Returns whether anything
    /// changed.
    pub fn apply(&self, description: &mut Description, year: Option<i32>) -> bool {
        let before = description.clone();
        let year = year.map(|year| year.to_string()).unwrap_or_default();
        let text = |text: &str| {
            let text = text.replace("{year}", &year);
            // Without a gap if the year is unknown.
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            (!text.is_empty()).then_some(text)
        };
        description.fill(Description {
            creator: text(&self.creator),
            copyright: text(&self.copyright),
            ..Description::default()
        });
        *description != before
    }
}

/// Whether two locations are the same, except for rounding in files. About 10 meters.
pub fn is_same_location([a, b]: [f64; 2], [c, d]: [f64; 2]) -> bool {
    const TOLERANCE: f64 = 1e-4;
    (a - c).abs() < TOLERANCE && (b - d).abs() < TOLERANCE
}

/// Latitude and longitude as maps show them.
pub fn format_location([latitude, longitude]: [f64; 2]) -> String {
    format!("{latitude:.6}, {longitude:.6}")
}

/// Read a location that was copied from a map, like `48.505, 2.26` or `48°30'18"N 2°15'36"E`.
/// `None` if it is not one.
pub fn parse_location(text: &str) -> Option<[f64; 2]> {
    let mut numbers: Vec<Vec<f64>> = vec![Vec::new()];
    let mut directions = Vec::new();
    let is_separator = |c: char| c.is_whitespace() || ",;°º'’′\"”″".contains(c);
    // Letters can touch the numbers.
    let mut spaced = String::new();
    for c in text.chars() {
        if c.is_ascii_alphabetic() {
            spaced.extend([' ', c.to_ascii_uppercase(), ' ']);
        } else {
            spaced.push(c);
        }
    }
    for part in spaced.split(is_separator).filter(|part| !part.is_empty()) {
        if ["N", "S", "E", "W"].contains(&part) {
            directions.push(part.to_string());
            numbers.push(Vec::new());
        } else {
            numbers.last_mut()?.push(part.parse().ok()?);
        }
    }
    let location = if directions.is_empty() {
        <[f64; 2]>::try_from(numbers.pop()?).ok()?
    } else {
        // The letters are after the numbers or before them.
        if numbers.first()?.is_empty() {
            numbers.remove(0);
        } else if numbers.last()?.is_empty() {
            numbers.pop();
        }
        let ([latitude, longitude], [north, east]) = (&*numbers, &*directions) else {
            return None;
        };
        if !matches!((&**north, &**east), ("N" | "S", "E" | "W")) {
            return None;
        }
        let sign = |is_negative| if is_negative { -1.0 } else { 1.0 };
        [
            sign(north == "S") * to_degrees(latitude)?,
            sign(east == "W") * to_degrees(longitude)?,
        ]
    };
    let [latitude, longitude] = location;
    (latitude.abs() <= 90.0 && longitude.abs() <= 180.0).then_some(location)
}

/// Degrees with optional minutes and seconds.
fn to_degrees(units: &[f64]) -> Option<f64> {
    let (degrees, smaller) = units.split_first()?;
    let is_valid = |unit: &f64| (0.0..60.0).contains(unit);
    if smaller.len() > 2 || *degrees < 0.0 || !smaller.iter().all(is_valid) {
        return None;
    }
    let parts = smaller.iter().zip([60.0, 3600.0]);
    Some(degrees + parts.map(|(value, unit)| value / unit).sum::<f64>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_locations_of_maps() {
        for text in [
            "48.505, -2.26",
            "48.505 -2.26",
            "48°30'18\"N 2°15'36\"W",
            "48° 30.3′ n, 2° 15.6′ w",
            "N 48.505 W 2.26",
            "N48.505, W2.26",
        ] {
            let location = parse_location(text).expect(text);
            assert!(is_same_location(location, [48.505, -2.26]), "{text}");
        }
        for text in [
            "",
            "48.5",
            "1, 2, 3",
            "91, 0",
            "0, 181",
            "48N",
            "2E 48N",
            "N",
            "NaN, 1",
            "48 61 N 2 E",
            "-48N 2E",
            "48N 2E 5",
            "Paris",
            "inf, 0",
        ] {
            assert_eq!(parse_location(text), None, "{text}");
        }
        let location = [-33.856_784, 151.215_297];
        assert_eq!(parse_location(&format_location(location)), Some(location));
    }

    #[test]
    fn test_templates_only_fill_what_is_unknown() {
        let template = DescriptionTemplate {
            creator: "Someone".into(),
            copyright: "© {year} Someone".into(),
        };
        let mut description = Description::default();
        description.set_text(DescriptionText::Creator, "");
        assert_eq!(description, Description::default(), "nothing to remove");
        assert!(template.apply(&mut description, Some(2024)));
        assert_eq!(
            description.text(DescriptionText::Copyright),
            "© 2024 Someone"
        );
        description.set_text(DescriptionText::Creator, " ");
        assert!(!template.apply(&mut description, None));
        assert_eq!(description.creator.as_deref(), Some(""));
        let mut unknown_year = Description::default();
        template.apply(&mut unknown_year, None);
        assert_eq!(unknown_year.copyright.as_deref(), Some("© Someone"));
    }
}
