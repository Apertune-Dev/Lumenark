//! Ordered UI languages from the Windows multilingual user interface API.

#![allow(unsafe_code)] // Only the small, documented Win32 wrappers in this file.

use windows_sys::Win32::Foundation::{ERROR_INSUFFICIENT_BUFFER, GetLastError};
use windows_sys::Win32::Globalization::{
    GetThreadPreferredUILanguages, GetUserDefaultUILanguage, LCIDToLocaleName, MUI_LANGUAGE_NAME,
};
use windows_sys::core::{BOOL, PWSTR};

use super::parse_utf16_list;

type GetLanguages = unsafe extern "system" fn(u32, *mut u32, PWSTR, *mut u32) -> BOOL;

/// Read thread preferences first, then the user default UI language. The
/// resolver validates every returned tag and applies final English fallback.
pub fn preferred_languages() -> Vec<String> {
    // SAFETY: `query_languages` upholds the buffer contract of this exact API.
    let languages = unsafe { query_languages(GetThreadPreferredUILanguages) };
    if !languages.is_empty() {
        return languages;
    }
    user_default_language().into_iter().collect()
}

/// Call a `Get*PreferredUILanguages` function with its documented two-call
/// buffer protocol. If the list grows between calls, retry the size query a
/// bounded number of times rather than discarding valid thread preferences.
///
/// # Safety
/// `get` must be a Win32 function with the `GetLanguages` signature and the
/// buffer semantics of `GetThreadPreferredUILanguages`.
unsafe fn query_languages(get: GetLanguages) -> Vec<String> {
    const MAX_BUFFER_ATTEMPTS: usize = 3;

    for _ in 0..MAX_BUFFER_ATTEMPTS {
        let mut count = 0_u32;
        let mut size = 0_u32;
        // SAFETY: The null buffer and zero size are the documented size query;
        // `count` and `size` are valid writable pointers for the duration of call.
        let result = unsafe {
            get(
                MUI_LANGUAGE_NAME,
                &mut count,
                std::ptr::null_mut(),
                &mut size,
            )
        };
        if result == 0 {
            // SAFETY: `GetLastError` has no pointer or buffer preconditions.
            let error = unsafe { GetLastError() };
            if error != ERROR_INSUFFICIENT_BUFFER || size < 2 {
                return Vec::new();
            }
        }
        if size < 2 {
            return Vec::new();
        }
        let mut buffer = vec![0_u16; size as usize];
        let mut written = size;
        // SAFETY: `buffer` is writable for `written` UTF-16 code units, and the
        // count/size pointers remain valid. The API writes only within that buffer.
        let result = unsafe {
            get(
                MUI_LANGUAGE_NAME,
                &mut count,
                buffer.as_mut_ptr(),
                &mut written,
            )
        };
        if result != 0 {
            if written < 2 || written as usize > buffer.len() {
                return Vec::new();
            }
            return parse_utf16_list(&buffer[..written as usize]);
        }
        // SAFETY: Read the error immediately after the failed buffer call,
        // before any other Win32 call can overwrite it.
        let error = unsafe { GetLastError() };
        if error != ERROR_INSUFFICIENT_BUFFER {
            return Vec::new();
        }
        // The list grew. Repeat the size query with a fresh, larger buffer.
    }
    Vec::new()
}

/// Convert the fallback LANGID without maintaining a language-ID map.
fn user_default_language() -> Option<String> {
    // The Windows SDK's `LOCALE_NAME_MAX_LENGTH`, including the terminator.
    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    // SAFETY: This getter has no pointer or buffer preconditions.
    let language = unsafe { GetUserDefaultUILanguage() };
    if language == 0 {
        return None;
    }
    let mut buffer = [0_u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: `buffer` is writable for its full length. With `SORT_DEFAULT`
    // (zero), `MAKELCID(language, SORT_DEFAULT)` is exactly `language as u32`;
    // the flags value zero is the documented default conversion.
    let length = unsafe {
        LCIDToLocaleName(
            u32::from(language),
            buffer.as_mut_ptr(),
            buffer.len() as i32,
            0,
        )
    };
    if length <= 0 || length as usize > buffer.len() {
        return None;
    }
    let written = &buffer[..length as usize];
    let end = written
        .iter()
        .position(|character| *character == 0)
        .unwrap_or(written.len());
    String::from_utf16(&written[..end]).ok()
}
