//! Compares names of lenses, which cameras write differently than the database.

use std::collections::HashSet;

/// Different versions of a lens have different optics.
const VERSIONS: [&str; 8] = ["ii", "iii", "iv", "v", "vi", "g2", "gen2", "macro"];
/// Below this, two names with the same numbers are probably not the same lens.
const LEAST_SCORE: f32 = 0.6;

/// The parts of a lens name.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LensName {
    /// Shortest and longest focal length.
    focal: Option<[f32; 2]>,
    /// Aperture at both.
    aperture: Option<[f32; 2]>,
    words: HashSet<String>,
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    /// The second value tells whether it follows a dash.
    Number(f32, bool),
    Word(String),
}

impl LensName {
    /// Read a name. Words of `maker` are left out, because cameras often do so.
    pub fn new(name: &str, maker: &str) -> Self {
        let maker = words(maker);
        let tokens = tokens(name);
        let mut result = Self::default();
        let mut index = 0;
        while index < tokens.len() {
            match &tokens[index] {
                Token::Number(value, _) => {
                    let (range, next) = range(&tokens, index);
                    if tokens.get(next) == Some(&Token::Word("mm".into())) {
                        result.focal = result.focal.or(Some(range));
                        index = next + 1;
                        continue;
                    }
                    result.words.insert(value.to_string());
                }
                Token::Word(word) if word == "f" => {
                    if let Some(Token::Number(..)) = tokens.get(index + 1) {
                        let (range, next) = range(&tokens, index + 1);
                        result.aperture = result.aperture.or(Some(range));
                        index = next;
                        continue;
                    }
                }
                Token::Word(word) => {
                    if !maker.contains(word) {
                        result.words.insert(word.clone());
                    }
                }
            }
            index += 1;
        }
        result
    }

    /// Whether there is nothing but the focal length and the aperture. Some cameras store
    /// no more than that.
    pub fn is_only_numbers(&self) -> bool {
        self.words.is_empty() && self.focal.is_some()
    }

    /// How similar two names are, from 0 to 1. `None` if it cannot be the same lens.
    pub fn score(&self, other: &Self) -> Option<f32> {
        let differs =
            |a: Option<[f32; 2]>, b: Option<[f32; 2]>| a.zip(b).is_some_and(|(a, b)| a != b);
        if differs(self.focal, other.focal) || differs(self.aperture, other.aperture) {
            return None;
        }
        if self.is_only_numbers() && other.focal.is_some() {
            return Some(LEAST_SCORE);
        }
        let is_other_version =
            |version: &&str| self.words.contains(*version) != other.words.contains(*version);
        if VERSIONS.iter().any(is_other_version) {
            return None;
        }
        let common = self.words.intersection(&other.words).count() as f32;
        let score = 2.0 * common / (self.words.len() + other.words.len()).max(1) as f32;
        (score >= LEAST_SCORE).then_some(score)
    }
}

/// One or two numbers with a dash in between, and the index after them.
fn range(tokens: &[Token], index: usize) -> ([f32; 2], usize) {
    match (&tokens[index], tokens.get(index + 1)) {
        (Token::Number(from, _), Some(Token::Number(to, true))) => ([*from, *to], index + 2),
        (Token::Number(value, _), _) => ([*value; 2], index + 1),
        (Token::Word(_), _) => ([0.0; 2], index + 1),
    }
}

/// All words of a text in lower case.
pub fn words(text: &str) -> HashSet<String> {
    let separated = text.split(|c: char| !c.is_alphanumeric());
    separated
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn tokens(name: &str) -> Vec<Token> {
    // Apertures are also written as "1:2.8".
    let name = name.to_lowercase().replace("1:", "f/");
    let mut rest = name.as_str();
    let mut tokens = Vec::new();
    let mut follows_dash = false;
    while let Some(first) = rest.chars().next() {
        let is_digit = first.is_ascii_digit();
        let is_same_kind = |c: char| {
            if is_digit {
                c.is_ascii_digit() || c == '.'
            } else {
                c.is_alphabetic()
            }
        };
        let length = rest.find(|c| !is_same_kind(c)).unwrap_or(rest.len());
        if length == 0 {
            follows_dash = first == '-' || first == '–';
            rest = &rest[first.len_utf8()..];
            continue;
        }
        let (run, after) = rest.split_at(length);
        rest = after;
        if is_digit {
            if let Ok(value) = run.trim_end_matches('.').parse() {
                tokens.push(Token::Number(value, follows_dash));
            }
        } else if let Some(more) = run.strip_prefix("mm") {
            tokens.push(Token::Word("mm".into()));
            if !more.is_empty() {
                tokens.push(Token::Word(more.into()));
            }
        } else {
            tokens.push(Token::Word(run.into()));
        }
        follows_dash = false;
    }
    tokens
}

#[cfg(test)]
mod tests {
    use super::*;

    fn score(camera: &str, database: &str, maker: &str) -> Option<f32> {
        LensName::new(camera, maker).score(&LensName::new(database, maker))
    }

    #[test]
    fn test_same_lens_with_different_spelling() {
        for (camera, database, maker) in [
            (
                "EF-M18-55mm f/3.5-5.6 IS STM",
                "Canon EF-M 18-55mm f/3.5-5.6 IS STM",
                "Canon",
            ),
            ("EF50mm f/1.8 STM", "Canon EF 50mm f/1.8 STM", "Canon"),
            (
                "XF18-55mmF2.8-4 R LM OIS",
                "XF 18-55mm f/2.8-4 R LM OIS",
                "Fujifilm",
            ),
            (
                "18.0-55.0 mm f/3.5-5.6",
                "Nikon AF-S 18-55mm f/3.5-5.6G ED",
                "Nikon",
            ),
            ("NIKKOR Z 24-70mm f/4 S", "Nikkor Z 24-70mm f/4 S", "Nikon"),
        ] {
            assert!(score(camera, database, maker).is_some(), "{camera}");
        }
    }

    #[test]
    fn test_different_lenses() {
        for (camera, database) in [
            ("FE 24-70mm F2.8 GM II", "FE 24-70mm f/2.8 GM"),
            ("FE 24-70mm F2.8 GM", "FE 24-70mm f/4 GM"),
            ("FE 24-70mm F2.8 GM", "FE 24-105mm f/2.8 GM"),
            ("FE 50mm F1.8", "Planar T* 50mm f/1.8 ZA Something Else"),
        ] {
            assert_eq!(score(camera, database, "Sony"), None, "{camera}");
        }
    }

    #[test]
    fn test_strange_names_do_not_panic() {
        for name in ["", "----", "f/", "mm", "1.2.3mm", "f", "–5", "35", "é1"] {
            LensName::new(name, "").score(&LensName::new("Nikon 35mm f/2", ""));
        }
    }
}
