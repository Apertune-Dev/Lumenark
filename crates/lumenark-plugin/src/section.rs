//! Finds the manifest in a WebAssembly file without running or compiling it.

/// The content of a custom section, or `None` if there is no such section.
///
/// See <https://webassembly.github.io/spec/core/binary/modules.html>.
pub fn custom_section<'a>(wasm: &'a [u8], wanted: &str) -> Option<&'a [u8]> {
    const HEADER: &[u8] = b"\0asm\x01\0\0\0";
    const CUSTOM: u8 = 0;

    let mut rest = wasm.strip_prefix(HEADER)?;
    while let Some((id, after)) = rest.split_first() {
        let (size, content) = read_size(after)?;
        let (section, next) = content.split_at_checked(size)?;
        if *id == CUSTOM {
            let (length, content) = read_size(section)?;
            let (name, data) = content.split_at_checked(length)?;
            if name == wanted.as_bytes() {
                return Some(data);
            }
        }
        rest = next;
    }
    None
}

/// Read a number in the LEB128 format.
fn read_size(bytes: &[u8]) -> Option<(usize, &[u8])> {
    /// Sizes have 32 bits, and each byte contains 7 of them.
    const MAX_BYTES: usize = 5;

    let mut size = 0;
    for (index, byte) in bytes.iter().take(MAX_BYTES).enumerate() {
        size |= u64::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return Some((usize::try_from(size).ok()?, &bytes[index + 1..]));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_section() {
        let long = "x".repeat(300);
        let text = format!(
            r#"(module (func (export "f")) (@custom "other" "1") (@custom "plugin" "{long}"))"#
        );
        let wasm = wat::parse_str(text).unwrap();
        assert_eq!(custom_section(&wasm, "plugin"), Some(long.as_bytes()));
        assert_eq!(custom_section(&wasm, "missing"), None);
        // Damaged files must not cause a panic.
        for length in 0..wasm.len() {
            custom_section(&wasm[..length], "plugin");
        }
        for index in 0..wasm.len() {
            let mut damaged = wasm.clone();
            damaged[index] = 0xff;
            custom_section(&damaged, "plugin");
        }
    }
}
