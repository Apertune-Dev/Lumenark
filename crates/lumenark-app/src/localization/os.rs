//! Operating-system UI language preferences, in descending preference order.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::preferred_languages;
#[cfg(target_os = "macos")]
pub use macos::preferred_languages;
#[cfg(windows)]
pub use windows::preferred_languages;

#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
pub fn preferred_languages() -> Vec<String> {
    Vec::new()
}

/// Parse the ordered, null-delimited UTF-16 list returned by Windows.
#[cfg(any(windows, test))]
fn parse_utf16_list(buffer: &[u16]) -> Vec<String> {
    buffer
        .split(|character| *character == 0)
        .filter(|part| !part.is_empty())
        .filter_map(|part| String::from_utf16(part).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_utf16_list;

    #[test]
    fn windows_lists_preserve_order_and_skip_empty_strings() {
        let buffer: Vec<u16> = "en-US\0de-DE\0\0fr-FR\0\0".encode_utf16().collect();
        assert_eq!(parse_utf16_list(&buffer), ["en-US", "de-DE", "fr-FR"]);
        assert!(parse_utf16_list(&[0, 0]).is_empty());
        // An unpaired surrogate invalidates only its own list entry.
        assert!(parse_utf16_list(&[0xd800, 0]).is_empty());
    }
}
