//! The profile that is set for a screen in the settings of Windows, and "Advanced Color", which is
//! on for screens with HDR or automatic color management. Windows then treats the content of ordinary windows as sRGB.
//!
//! <https://learn.microsoft.com/windows/win32/wcs/advanced-color-icc-profiles>

#![allow(unsafe_code)]

use std::mem::size_of;
use std::path::PathBuf;

use windows_sys::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER,
    DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO,
    DISPLAYCONFIG_SOURCE_DEVICE_NAME, DISPLAYCONFIG_TARGET_DEVICE_NAME, DisplayConfigGetDeviceInfo,
    GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, POINT};
use windows_sys::Win32::Graphics::Gdi::{
    CreateDCW, DeleteDC, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW,
    MonitorFromPoint,
};
use windows_sys::Win32::UI::ColorSystem::GetICMProfileW;
use windows_sys::core::w;

use crate::{Colors, Screen};

/// `advancedColorEnabled` in `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO`.
const ENABLED: u32 = 1 << 1;

/// Windows says this if no profile is set. It is not exactly sRGB as the app defines it.
const NO_PROFILE: &str = "sRGB Color Space Profile.icm";

pub fn screen_at(middle: Option<[i32; 2]>) -> Screen {
    // The main screen contains the origin.
    let Some(device) = device_name(middle.unwrap_or_default()) else {
        return Screen::unknown("unknown", Colors::Unchanged(None));
    };
    // One device can be shown on several screens.
    let mut paths = active_paths();
    paths.retain(|path| source_name(path) == Some(device));
    let colors = if paths.iter().any(is_enabled) {
        Colors::FromSrgb
    } else {
        let path = profile_path(&device).filter(|path| {
            let name = path.file_name().unwrap_or_default();
            !name.eq_ignore_ascii_case(NO_PROFILE)
        });
        // A missing file is the same as none, because Windows also ignores it.
        Colors::Unchanged(path.and_then(|path| {
            std::fs::read(&path)
                .inspect_err(|e| {
                    tracing::warn!(path = %path.display(), error = %e, "No profile of the screen");
                })
                .ok()
        }))
    };
    let device = text(&device);
    let (id, name) = paths.first().and_then(target_name).unwrap_or_default();
    let or_device = |text: String| {
        if text.is_empty() {
            device.clone()
        } else {
            text
        }
    };
    Screen {
        id: or_device(id),
        // `\\.\DISPLAY1` for screens that do not tell their name.
        name: or_device(name).trim_start_matches(r"\\.\").to_string(),
        colors,
    }
}

/// Text from Windows, which ends at the first zero.
fn text(content: &[u16]) -> String {
    let end = content.iter().position(|unit| *unit == 0);
    String::from_utf16_lossy(&content[..end.unwrap_or(content.len())])
}

/// The ICC file that is set for a screen, or for all of them.
fn profile_path(device: &[u16; 32]) -> Option<PathBuf> {
    // SAFETY: Both names end with a zero, and the other pointers can be null for screens.
    let context = unsafe {
        CreateDCW(
            w!("DISPLAY"),
            device.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if context.is_null() {
        return None;
    }
    let mut path = [0; 1024];
    let mut length = path.len() as u32;
    // SAFETY: The list has as many entries as the number says.
    let is_known = unsafe { GetICMProfileW(context, &mut length, path.as_mut_ptr()) };
    // SAFETY: It was created above and is not used any more.
    unsafe { DeleteDC(context) };
    (is_known != 0).then(|| text(&path).into())
}

/// The name of the device that shows a point of the desktop, for example `\\.\DISPLAY1`.
fn device_name([x, y]: [i32; 2]) -> Option<[u16; 32]> {
    // SAFETY: Any point is allowed. The nearest screen is used for those outside.
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST) };
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    // SAFETY: `cbSize` tells Windows that this is the larger structure, which starts with the
    // smaller one.
    let is_known = unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast()) };
    (is_known != 0).then_some(info.szDevice)
}

/// The connections between graphics cards and screens that are in use.
fn active_paths() -> Vec<DISPLAYCONFIG_PATH_INFO> {
    let (mut path_count, mut mode_count) = (0, 0);
    // SAFETY: Both numbers can be written.
    let result = unsafe {
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count)
    };
    if result != ERROR_SUCCESS {
        return Vec::new();
    }
    let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
    let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
    // SAFETY: The lists have as many entries as the numbers say, and the last pointer must be
    // null for active paths.
    let result = unsafe {
        QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            std::ptr::null_mut(),
        )
    };
    // Fails if a screen was connected in between. The next check notices it.
    if result != ERROR_SUCCESS {
        return Vec::new();
    }
    paths.truncate(path_count as usize);
    paths
}

fn source_name(path: &DISPLAYCONFIG_PATH_INFO) -> Option<[u16; 32]> {
    let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
            adapterId: path.sourceInfo.adapterId,
            id: path.sourceInfo.id,
        },
        ..Default::default()
    };
    // SAFETY: The header contains the type and the size of the structure it belongs to.
    let result = unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) };
    (result == 0).then_some(name.viewGdiDeviceName)
}

/// The ID and the name of a screen. Both can be empty.
fn target_name(path: &DISPLAYCONFIG_PATH_INFO) -> Option<(String, String)> {
    let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
            adapterId: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        },
        ..Default::default()
    };
    // SAFETY: The header contains the type and the size of the structure it belongs to.
    let result = unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) };
    let names = || {
        (
            text(&name.monitorDevicePath),
            text(&name.monitorFriendlyDeviceName),
        )
    };
    (result == 0).then(names)
}

fn is_enabled(path: &DISPLAYCONFIG_PATH_INFO) -> bool {
    let mut info = DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
            size: size_of::<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>() as u32,
            adapterId: path.targetInfo.adapterId,
            id: path.targetInfo.id,
        },
        ..Default::default()
    };
    // SAFETY: The header contains the type and the size of the structure it belongs to.
    let result = unsafe { DisplayConfigGetDeviceInfo((&raw mut info).cast()) };
    // SAFETY: Every value of the bits is a valid number.
    result == 0 && unsafe { info.Anonymous.value } & ENABLED != 0
}
