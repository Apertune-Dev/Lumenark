//! The part of the C interface of libgphoto2 2.5 that is used. Its functions are looked up
//! when the library is loaded.
#![allow(unsafe_code)]

use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void};

use libloading::Library;

/// Types whose content is only known to the library.
macro_rules! opaque {
    ($($name:ident)*) => { $(#[repr(C)] pub struct $name { _private: [u8; 0] })* };
}

opaque! { AbilitiesList Camera CameraFile CameraList CameraWidget Context PortInfo PortInfoList }

#[repr(C)]
pub struct CameraFilePath {
    pub name: [c_char; 128],
    pub folder: [c_char; 1024],
}

pub const CAPTURE_IMAGE: c_int = 0;
pub const FILE_TYPE_NORMAL: c_int = 1;

pub const EVENT_UNKNOWN: c_int = 0;
pub const EVENT_TIMEOUT: c_int = 1;
pub const EVENT_FILE_ADDED: c_int = 2;
pub const EVENT_CAPTURE_COMPLETE: c_int = 4;

pub const WIDGET_TEXT: c_int = 2;
pub const WIDGET_RANGE: c_int = 3;
pub const WIDGET_TOGGLE: c_int = 4;
pub const WIDGET_RADIO: c_int = 5;
pub const WIDGET_MENU: c_int = 6;

pub const ERROR_NOT_SUPPORTED: c_int = -6;
pub const ERROR_IO: c_int = -7;
pub const ERROR_TIMEOUT: c_int = -10;
pub const ERROR_IO_READ: c_int = -34;
pub const ERROR_IO_WRITE: c_int = -35;
pub const ERROR_USB_FIND: c_int = -52;
pub const ERROR_USB_CLAIM: c_int = -53;
pub const ERROR_IO_LOCK: c_int = -60;
pub const ERROR_MODEL_NOT_FOUND: c_int = -105;
pub const ERROR_CAMERA_BUSY: c_int = -110;

pub type MessageFn = unsafe extern "C" fn(*mut Context, *const c_char, *mut c_void);

macro_rules! functions {
    ($($name:ident($($argument:ty),*) $(-> $result:ty)?;)*) => {
        /// The functions of the library.
        pub struct Api {
            $(pub $name: unsafe extern "C" fn($($argument),*) $(-> $result)?,)*
        }

        impl Api {
            /// # Safety
            ///
            /// `library` must be libgphoto2 with the interface of version 6 (since 2.5), and must
            /// stay loaded as long as the functions are used.
            pub unsafe fn new(library: &Library) -> Result<Self, libloading::Error> {
                Ok(Self {
                    // SAFETY: the caller promises that the functions have these types.
                    $($name: unsafe {
                        *library.get(concat!(stringify!($name), "\0").as_bytes())?
                    },)*
                })
            }
        }
    };
}

functions! {
    gp_result_as_string(c_int) -> *const c_char;

    gp_context_new() -> *mut Context;
    gp_context_unref(*mut Context);
    gp_context_set_error_func(*mut Context, Option<MessageFn>, *mut c_void);

    gp_list_new(*mut *mut CameraList) -> c_int;
    gp_list_unref(*mut CameraList) -> c_int;
    gp_list_count(*mut CameraList) -> c_int;
    gp_list_get_name(*mut CameraList, c_int, *mut *const c_char) -> c_int;
    gp_list_get_value(*mut CameraList, c_int, *mut *const c_char) -> c_int;

    gp_abilities_list_new(*mut *mut AbilitiesList) -> c_int;
    gp_abilities_list_free(*mut AbilitiesList) -> c_int;
    gp_abilities_list_load(*mut AbilitiesList, *mut Context) -> c_int;
    gp_abilities_list_detect(
        *mut AbilitiesList, *mut PortInfoList, *mut CameraList, *mut Context
    ) -> c_int;

    gp_port_info_list_new(*mut *mut PortInfoList) -> c_int;
    gp_port_info_list_free(*mut PortInfoList) -> c_int;
    gp_port_info_list_load(*mut PortInfoList) -> c_int;
    gp_port_info_list_lookup_path(*mut PortInfoList, *const c_char) -> c_int;
    gp_port_info_list_get_info(*mut PortInfoList, c_int, *mut *mut PortInfo) -> c_int;

    gp_camera_new(*mut *mut Camera) -> c_int;
    gp_camera_unref(*mut Camera) -> c_int;
    gp_camera_set_port_info(*mut Camera, *mut PortInfo) -> c_int;
    gp_camera_init(*mut Camera, *mut Context) -> c_int;
    gp_camera_exit(*mut Camera, *mut Context) -> c_int;
    gp_camera_get_single_config(
        *mut Camera, *const c_char, *mut *mut CameraWidget, *mut Context
    ) -> c_int;
    gp_camera_set_single_config(
        *mut Camera, *const c_char, *mut CameraWidget, *mut Context
    ) -> c_int;
    gp_camera_capture(*mut Camera, c_int, *mut CameraFilePath, *mut Context) -> c_int;
    gp_camera_trigger_capture(*mut Camera, *mut Context) -> c_int;
    gp_camera_capture_preview(*mut Camera, *mut CameraFile, *mut Context) -> c_int;
    gp_camera_wait_for_event(
        *mut Camera, c_int, *mut c_int, *mut *mut c_void, *mut Context
    ) -> c_int;
    gp_camera_file_get(
        *mut Camera, *const c_char, *const c_char, c_int, *mut CameraFile, *mut Context
    ) -> c_int;

    gp_file_new(*mut *mut CameraFile) -> c_int;
    gp_file_new_from_fd(*mut *mut CameraFile, c_int) -> c_int;
    gp_file_unref(*mut CameraFile) -> c_int;
    gp_file_get_data_and_size(*mut CameraFile, *mut *const c_char, *mut c_ulong) -> c_int;

    gp_widget_free(*mut CameraWidget) -> c_int;
    gp_widget_get_type(*mut CameraWidget, *mut c_int) -> c_int;
    gp_widget_get_value(*mut CameraWidget, *mut c_void) -> c_int;
    gp_widget_set_value(*mut CameraWidget, *const c_void) -> c_int;
    gp_widget_get_range(*mut CameraWidget, *mut f32, *mut f32, *mut f32) -> c_int;
    gp_widget_count_choices(*mut CameraWidget) -> c_int;
    gp_widget_get_choice(*mut CameraWidget, c_int, *mut *const c_char) -> c_int;
    gp_widget_get_readonly(*mut CameraWidget, *mut c_int) -> c_int;
}

/// The library uses `unsigned int` for enumerations, which has the size of an `int`.
const _: () = assert!(size_of::<c_uint>() == size_of::<c_int>());
