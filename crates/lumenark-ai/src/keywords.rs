//! Asking models for keywords, and reading their answers.

use std::collections::HashSet;

/// What vision models are asked.
pub(crate) const PROMPT: &str = "List 3-5 descriptive keywords for this photo, comma-separated. \
                                 Only output the keywords, nothing else.";
/// More are no longer an answer to the question.
const MAX_KEYWORDS: usize = 20;
/// Longer texts are sentences.
const MAX_LENGTH: usize = 50;

/// The keywords in the answer of a model. Some models write lists, or a few words around them.
pub(crate) fn parse(answer: &str) -> Vec<String> {
    // Some models write down what they think first.
    let answer = answer.rsplit("</think>").next().unwrap_or(answer);
    let mut known = HashSet::new();
    answer
        .split([',', ';', '\n'])
        .map(clean)
        .filter(|keyword| !keyword.is_empty() && keyword.chars().count() <= MAX_LENGTH)
        .filter(|keyword| known.insert(keyword.to_lowercase()))
        .take(MAX_KEYWORDS)
        .map(str::to_string)
        .collect()
}

/// Without the signs of a list, quotation marks, and an introduction like `Keywords:`.
fn clean(part: &str) -> &str {
    let part = part.trim();
    let number = part.trim_start_matches(|c: char| c.is_ascii_digit());
    let part = match number.strip_prefix(['.', ')']) {
        Some(rest) if number.len() < part.len() && rest.starts_with(' ') => rest,
        _ => part,
    };
    let part = part.rsplit_once(':').map_or(part, |(_, rest)| rest);
    let is_mark = |c: char| c.is_whitespace() || "-*•#\"'`“”.[]".contains(c);
    part.trim_matches(is_mark)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_answers() {
        for (answer, expected) in [
            ("mountain, landscape, sunset", "mountain|landscape|sunset"),
            ("Mountain, mountain , , sea.", "Mountain|sea"),
            ("1. Red car\n2) Street\n- **Night**", "Red car|Street|Night"),
            (
                "Keywords: \"beach\", 1950s, black-and-white",
                "beach|1950s|black-and-white",
            ),
            ("Here are the keywords:\nbeach\ndog", "beach|dog"),
            ("<think>a cat, or a dog?</think>\ncat", "cat"),
            (
                "I am sorry that I cannot help you with the photo that you have sent me",
                "",
            ),
            ("", ""),
        ] {
            assert_eq!(parse(answer).join("|"), expected, "{answer}");
        }
        let many: Vec<_> = (0..100).map(|i| format!("a{i}")).collect();
        assert_eq!(parse(&many.join(",")).len(), MAX_KEYWORDS);
    }
}
