//! "Advanced Color" of Windows, which is on for screens with HDR or automatic color management.
//! Windows then treats the content of ordinary windows as sRGB.
//!
//! <https://learn.microsoft.com/windows/win32/wcs/advanced-color-icc-profiles>

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::mem::size_of;

use windows_sys::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO, DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
    DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO,
    DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
    DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QDC_ONLY_ACTIVE_PATHS,
    QueryDisplayConfig,
};
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW, MonitorFromWindow,
};

/// `advancedColorEnabled` in `DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO`.
const ENABLED: u32 = 1 << 1;

/// `false` if Windows does not know.
pub fn has_advanced_color(window: isize) -> bool {
    let Some(name) = screen_name(window) else {
        return false;
    };
    // One screen can be shown by several devices.
    active_paths()
        .iter()
        .filter(|path| source_name(path) == Some(name))
        .any(is_enabled)
}

/// The name of the screen that shows most of a window, for example `\\.\DISPLAY1`.
fn screen_name(window: isize) -> Option<[u16; 32]> {
    // SAFETY: Any value is allowed for the window. The nearest screen is used for unknown ones.
    let monitor = unsafe { MonitorFromWindow(window as *mut c_void, MONITOR_DEFAULTTONEAREST) };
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
