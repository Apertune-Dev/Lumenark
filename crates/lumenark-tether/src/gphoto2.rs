//! A safe interface for libgphoto2.
#![allow(unsafe_code)]

use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::fs::File;
use std::os::fd::{AsRawFd, IntoRawFd};
use std::ptr::null_mut;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use libloading::Library;
use tracing::{debug, info, warn};

use crate::camera::{
    CameraFile, CameraInfo, Captured, Event, Setting, SettingKind, TetherCamera, TetherError,
};
use crate::ffi::{self, Api};

/// Another file to load instead, for tests and unusual systems.
const LIBRARY_VARIABLE: &str = "LUMENARK_LIBGPHOTO2";

/// Homebrew and MacPorts use folders that macOS does not search.
#[cfg(target_os = "macos")]
const LIBRARIES: &[&str] = &[
    "libgphoto2.6.dylib",
    "/opt/homebrew/lib/libgphoto2.6.dylib",
    "/usr/local/lib/libgphoto2.6.dylib",
    "/opt/local/lib/libgphoto2.6.dylib",
];
#[cfg(not(target_os = "macos"))]
const LIBRARIES: &[&str] = &["libgphoto2.so.6"];

/// More choices of a range would not be useful in a menu.
const MAX_STEPS: f32 = 200.0;

static LOADED: Mutex<Option<&'static Api>> = Mutex::new(None);

/// Only one thread at a time may look for cameras, connect, and disconnect, because the library
/// loads and unloads its drivers then. Each camera has a thread of its own for all the rest.
static DRIVERS: Mutex<()> = Mutex::new(());

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // Nothing is left half done if a thread panics.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Load the library, or say why this is not possible. The user may install it while the app runs.
fn api() -> Result<&'static Api, TetherError> {
    let mut loaded = lock(&LOADED);
    if let Some(api) = *loaded {
        return Ok(api);
    }
    let custom = std::env::var_os(LIBRARY_VARIABLE);
    let names = match &custom {
        Some(path) => vec![path.as_os_str()],
        None => LIBRARIES.iter().map(|name| name.as_ref()).collect(),
    };
    let mut reason = String::new();
    for name in names {
        // SAFETY: the start and end of libgphoto2 have no requirements.
        let library = match unsafe { Library::new(name) } {
            Ok(library) => library,
            Err(e) => {
                // The first name has the best explanation.
                if reason.is_empty() {
                    reason = e.to_string();
                }
                continue;
            }
        };
        // It has drivers and threads that must never disappear.
        let library = Box::leak(Box::new(library));
        // SAFETY: the version is a part of the file name, and the library stays loaded.
        match unsafe { Api::new(library) } {
            Ok(api) => {
                info!(library = %name.display(), "Loaded libgphoto2");
                let api = Box::leak(Box::new(api));
                *loaded = Some(api);
                return Ok(api);
            }
            Err(e) => reason = e.to_string(),
        }
    }
    Err(TetherError::LibraryMissing(reason))
}

/// Whether cameras can be controlled on this computer.
pub fn check_library() -> Result<(), TetherError> {
    api().map(|_| ())
}

/// Copy a text of the library.
///
/// # Safety
///
/// `text` must be null or a valid C string.
unsafe fn copy_text(text: *const c_char) -> String {
    if text.is_null() {
        return String::new();
    }
    // SAFETY: the caller promises that it is a valid string.
    let text = unsafe { CStr::from_ptr(text) };
    text.to_string_lossy().into_owned()
}

fn c_text(text: &str) -> Result<CString, TetherError> {
    CString::new(text).map_err(|e| TetherError::Other(e.to_string()))
}

/// Frees an object of the library at the end.
struct Owned<T> {
    pointer: *mut T,
    free: unsafe extern "C" fn(*mut T) -> c_int,
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        // SAFETY: the object was created by the library, and is not used any more.
        unsafe { (self.free)(self.pointer) };
    }
}

/// Collects messages about errors.
struct Context {
    api: &'static Api,
    pointer: *mut ffi::Context,
    /// Has a fixed place, because the library knows it.
    message: Box<Mutex<String>>,
}

/// Called by the library to explain an error.
unsafe extern "C" fn keep_message(_: *mut ffi::Context, text: *const c_char, data: *mut c_void) {
    if data.is_null() {
        return;
    }
    // SAFETY: `data` is the message of the context, which lives longer than the context.
    let message = unsafe { &*data.cast::<Mutex<String>>() };
    // SAFETY: the library passes a valid string.
    *lock(message) = unsafe { copy_text(text) };
}

impl Context {
    fn new(api: &'static Api) -> Result<Self, TetherError> {
        // SAFETY: has no requirements.
        let pointer = unsafe { (api.gp_context_new)() };
        if pointer.is_null() {
            return Err(TetherError::Other("There is not enough memory".into()));
        }
        let message = Box::new(Mutex::new(String::new()));
        let data = (&raw const *message).cast_mut().cast::<c_void>();
        // SAFETY: the message exists until the context is gone.
        unsafe { (api.gp_context_set_error_func)(pointer, Some(keep_message), data) };
        Ok(Self {
            api,
            pointer,
            message,
        })
    }

    /// Convert a result of the library, where negative numbers are errors.
    fn check(&self, result: c_int) -> Result<c_int, TetherError> {
        let message = std::mem::take(&mut *lock(&self.message));
        if result >= 0 {
            return Ok(result);
        }
        // SAFETY: the function returns a constant for every number.
        let name = unsafe { copy_text((self.api.gp_result_as_string)(result)) };
        debug!(result, name, message, "Error of a camera");
        Err(match result {
            ffi::ERROR_USB_CLAIM | ffi::ERROR_IO_LOCK => TetherError::InUse,
            ffi::ERROR_IO
            | ffi::ERROR_IO_READ
            | ffi::ERROR_IO_WRITE
            | ffi::ERROR_USB_FIND
            | ffi::ERROR_MODEL_NOT_FOUND => TetherError::Disconnected,
            ffi::ERROR_CAMERA_BUSY => TetherError::Busy,
            ffi::ERROR_NOT_SUPPORTED => TetherError::NotSupported,
            _ if message.trim().is_empty() => TetherError::Other(name),
            _ => TetherError::Other(message.trim().to_string()),
        })
    }
}

impl Context {
    /// Create an object of the library with a function that writes a pointer to it.
    fn create<T>(
        &self,
        free: unsafe extern "C" fn(*mut T) -> c_int,
        create: impl FnOnce(*mut *mut T) -> c_int,
    ) -> Result<Owned<T>, TetherError> {
        let mut pointer = null_mut();
        self.check(create(&mut pointer))?;
        if pointer.is_null() {
            return Err(TetherError::Other("There is not enough memory".into()));
        }
        Ok(Owned { pointer, free })
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: it was created by the library, and is not used any more.
        unsafe { (self.api.gp_context_unref)(self.pointer) };
    }
}

/// A camera that is connected by USB.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FoundCamera {
    pub model: String,
    /// Where it is connected. Different after connecting it again.
    pub port: String,
}

/// Find the cameras that are connected by USB and known to the library.
pub fn find_cameras() -> Result<Vec<FoundCamera>, TetherError> {
    let api = api()?;
    let context = Context::new(api)?;
    let _guard = lock(&DRIVERS);
    let abilities = context.create(api.gp_abilities_list_free, |list| {
        // SAFETY: writes a pointer to the variable.
        unsafe { (api.gp_abilities_list_new)(list) }
    })?;
    // SAFETY: the objects are valid until the end of this function, like for the next calls.
    context.check(unsafe { (api.gp_abilities_list_load)(abilities.pointer, context.pointer) })?;
    let ports = load_ports(api, &context)?;
    // SAFETY: as above.
    let list = context.create(api.gp_list_unref, |list| unsafe { (api.gp_list_new)(list) })?;
    // SAFETY: as above.
    context.check(unsafe {
        (api.gp_abilities_list_detect)(
            abilities.pointer,
            ports.pointer,
            list.pointer,
            context.pointer,
        )
    })?;
    // SAFETY: as above.
    let count = context.check(unsafe { (api.gp_list_count)(list.pointer) })?;
    let mut cameras = Vec::new();
    for index in 0..count {
        let text = |get: unsafe extern "C" fn(_, _, *mut *const c_char) -> c_int| {
            let mut text = std::ptr::null();
            // SAFETY: the index exists, and the text is copied while the list exists.
            context.check(unsafe { get(list.pointer, index, &mut text) })?;
            // SAFETY: the function above succeeded.
            Ok::<_, TetherError>(unsafe { copy_text(text) })
        };
        let model = text(api.gp_list_get_name)?;
        let port = text(api.gp_list_get_value)?;
        // "usb:" stands for any camera. Memory cards are found as "disk:", and cannot take photos.
        if port.starts_with("usb:") && port != "usb:" {
            cameras.push(FoundCamera { model, port });
        }
    }
    Ok(cameras)
}

/// Find all places where cameras can be connected. Needs the lock for drivers.
fn load_ports(
    api: &'static Api,
    context: &Context,
) -> Result<Owned<ffi::PortInfoList>, TetherError> {
    let ports = context.create(api.gp_port_info_list_free, |list| {
        // SAFETY: writes a pointer to the variable.
        unsafe { (api.gp_port_info_list_new)(list) }
    })?;
    // SAFETY: the list was created above.
    context.check(unsafe { (api.gp_port_info_list_load)(ports.pointer) })?;
    Ok(ports)
}

/// A connected camera. Other programs cannot use it meanwhile.
///
/// It stays on the thread that connected it.
pub struct Gphoto2Camera {
    api: &'static Api,
    context: Context,
    camera: Owned<ffi::Camera>,
    /// The camera list has the name that the library uses, which can be a similar model.
    model: String,
}

impl Gphoto2Camera {
    pub fn connect(found: &FoundCamera) -> Result<Self, TetherError> {
        let api = api()?;
        let context = Context::new(api)?;
        let guard = lock(&DRIVERS);
        let ports = load_ports(api, &context)?;
        let port = c_text(&found.port)?;
        // SAFETY: the list and the text are valid.
        let index = unsafe { (api.gp_port_info_list_lookup_path)(ports.pointer, port.as_ptr()) };
        if index < 0 {
            return Err(TetherError::Disconnected);
        }
        let mut info = null_mut();
        // SAFETY: the index was returned for this list. Writes a pointer to the variable.
        let result = unsafe { (api.gp_port_info_list_get_info)(ports.pointer, index, &mut info) };
        context.check(result)?;
        let camera = context.create(api.gp_camera_unref, |camera| {
            // SAFETY: writes a pointer to the variable.
            unsafe { (api.gp_camera_new)(camera) }
        })?;
        // SAFETY: the camera copies the information, so the list may be freed later.
        context.check(unsafe { (api.gp_camera_set_port_info)(camera.pointer, info) })?;
        // SAFETY: the port of the camera is set, so the library finds the driver itself.
        context.check(unsafe { (api.gp_camera_init)(camera.pointer, context.pointer) })?;
        drop(ports);
        drop(guard);
        Ok(Self {
            api,
            context,
            camera,
            model: found.model.clone(),
        })
    }

    /// Get a setting by its name in the library.
    fn widget(&self, name: &str) -> Option<Widget> {
        let c_name = c_text(name).ok()?;
        // Most cameras do not have all settings.
        let widget = self
            .context
            .create(self.api.gp_widget_free, |widget| {
                // SAFETY: camera, name, and context are valid. Writes a pointer to the variable.
                unsafe {
                    (self.api.gp_camera_get_single_config)(
                        self.camera.pointer,
                        c_name.as_ptr(),
                        widget,
                        self.context.pointer,
                    )
                }
            })
            .ok()?;
        let mut kind = -1;
        // SAFETY: the widget is valid, and an enumeration has the size of an integer.
        unsafe { (self.api.gp_widget_get_type)(widget.pointer, &mut kind) };
        Some(Widget {
            api: self.api,
            name: c_name,
            widget,
            kind,
        })
    }

    /// Find a setting. Different cameras use different names for the same.
    fn setting_widget(&self, kind: SettingKind) -> Option<Widget> {
        let widgets = names(kind).iter().filter_map(|name| self.widget(name));
        widgets.into_iter().find(Widget::has_choices)
    }

    fn save(&self, widget: &Widget) -> Result<(), TetherError> {
        // SAFETY: all objects are valid, and the widget came from this camera.
        let result = unsafe {
            (self.api.gp_camera_set_single_config)(
                self.camera.pointer,
                widget.name.as_ptr(),
                widget.widget.pointer,
                self.context.pointer,
            )
        };
        self.context.check(result).map(|_| ())
    }

    fn download_to(
        &self,
        photo: &CameraFile,
        target: &Owned<ffi::CameraFile>,
    ) -> Result<(), TetherError> {
        let folder = c_text(&photo.folder)?;
        let name = c_text(&photo.name)?;
        // SAFETY: all objects and texts are valid.
        let result = unsafe {
            (self.api.gp_camera_file_get)(
                self.camera.pointer,
                folder.as_ptr(),
                name.as_ptr(),
                ffi::FILE_TYPE_NORMAL,
                target.pointer,
                self.context.pointer,
            )
        };
        self.context.check(result).map(|_| ())
    }
}

/// The names of a setting in the library.
fn names(kind: SettingKind) -> &'static [&'static str] {
    match kind {
        // The second one is more exact on some cameras of Nikon, so it comes first.
        SettingKind::ShutterSpeed => &["shutterspeed2", "shutterspeed"],
        SettingKind::Aperture => &["aperture", "f-number"],
        SettingKind::Iso => &["iso"],
        SettingKind::ExposureCompensation => &["exposurecompensation"],
        SettingKind::WhiteBalance => &["whitebalance"],
        SettingKind::FocusMode => &["focusmode2", "focusmode"],
        SettingKind::Storage => &["capturetarget"],
    }
}

fn camera_file(path: &ffi::CameraFilePath) -> CameraFile {
    // SAFETY: the library ends the texts with a zero.
    let [folder, name] =
        [path.folder.as_ptr(), path.name.as_ptr()].map(|text| unsafe { copy_text(text) });
    CameraFile { folder, name }
}

impl TetherCamera for Gphoto2Camera {
    fn info(&mut self) -> CameraInfo {
        let text = |name| {
            let text = self.widget(name)?.text()?.trim().to_string();
            (!text.is_empty()).then_some(text)
        };
        CameraInfo {
            model: text("cameramodel").unwrap_or_else(|| self.model.clone()),
            firmware: text("deviceversion"),
        }
    }

    fn settings(&mut self) -> Vec<Setting> {
        let settings = SettingKind::ALL.into_iter().filter_map(|kind| {
            let widget = self.setting_widget(kind)?;
            Some(Setting {
                kind,
                value: widget.value()?,
                choices: widget.choices(),
                is_fixed: widget.is_fixed(),
            })
        });
        settings.collect()
    }

    fn change_setting(&mut self, kind: SettingKind, value: &str) -> Result<(), TetherError> {
        let widget = self.setting_widget(kind).ok_or(TetherError::NotSupported)?;
        self.context.check(widget.set(value)?)?;
        self.save(&widget)
    }

    fn capture(&mut self) -> Result<Captured, TetherError> {
        // SAFETY: camera and context are valid.
        let result = unsafe {
            (self.api.gp_camera_trigger_capture)(self.camera.pointer, self.context.pointer)
        };
        match self.context.check(result) {
            Ok(_) => return Ok(Captured::Soon),
            Err(TetherError::NotSupported) => {}
            Err(e) => return Err(e),
        }
        // Waits until the photo is taken, but works with more cameras.
        let mut path = ffi::CameraFilePath {
            name: [0; 128],
            folder: [0; 1024],
        };
        // SAFETY: camera and context are valid, and the path has the right type.
        let result = unsafe {
            (self.api.gp_camera_capture)(
                self.camera.pointer,
                ffi::CAPTURE_IMAGE,
                &mut path,
                self.context.pointer,
            )
        };
        self.context.check(result)?;
        Ok(Captured::File(camera_file(&path)))
    }

    fn next_event(&mut self, timeout: Duration) -> Result<Event, TetherError> {
        let mut kind = ffi::EVENT_TIMEOUT;
        let mut data = null_mut();
        // SAFETY: camera and context are valid. Writes to the variables.
        let result = unsafe {
            (self.api.gp_camera_wait_for_event)(
                self.camera.pointer,
                timeout.as_millis().try_into().unwrap_or(c_int::MAX),
                &mut kind,
                &mut data,
                self.context.pointer,
            )
        };
        let event = if result < 0 || data.is_null() {
            match kind {
                ffi::EVENT_TIMEOUT => Event::Nothing,
                ffi::EVENT_CAPTURE_COMPLETE => Event::CaptureComplete,
                _ => Event::Other,
            }
        } else {
            match kind {
                ffi::EVENT_FILE_ADDED => {
                    // SAFETY: the data of this event is a path.
                    Event::NewFile(camera_file(unsafe { &*data.cast::<ffi::CameraFilePath>() }))
                }
                // SAFETY: the data of this event is a text.
                ffi::EVENT_UNKNOWN => match unsafe { copy_text(data.cast()) } {
                    text if text.contains("Property") => Event::SettingChanged,
                    _ => Event::Other,
                },
                ffi::EVENT_TIMEOUT => Event::Nothing,
                ffi::EVENT_CAPTURE_COMPLETE => Event::CaptureComplete,
                _ => Event::Other,
            }
        };
        if !data.is_null() {
            // SAFETY: the library allocated it with `malloc`, and leaves freeing it to the caller.
            unsafe { libc::free(data) };
        }
        if result == ffi::ERROR_TIMEOUT {
            return Ok(Event::Nothing);
        }
        self.context.check(result)?;
        Ok(event)
    }

    fn download(&mut self, photo: &CameraFile, file: &File) -> Result<(), TetherError> {
        let error = |e: std::io::Error| TetherError::Other(e.to_string());
        // The library closes its own number of the file.
        let number = file.try_clone().map_err(error)?.into_raw_fd();
        let target = self.context.create(self.api.gp_file_unref, |target| {
            // SAFETY: the number is valid. Writes a pointer to the variable.
            unsafe { (self.api.gp_file_new_from_fd)(target, number) }
        });
        let target = target.inspect_err(|_| {
            // SAFETY: nobody else has this number.
            unsafe { libc::close(number) };
        })?;
        self.download_to(photo, &target)?;
        drop(target);
        // Notices errors while writing, for example a full drive.
        // SAFETY: the file is open.
        if unsafe { libc::fsync(file.as_raw_fd()) } != 0 {
            return Err(error(std::io::Error::last_os_error()));
        }
        Ok(())
    }

    fn preview(&mut self) -> Result<Vec<u8>, TetherError> {
        let file = self.context.create(self.api.gp_file_unref, |file| {
            // SAFETY: writes a pointer to the variable.
            unsafe { (self.api.gp_file_new)(file) }
        })?;
        // SAFETY: all objects are valid.
        self.context.check(unsafe {
            (self.api.gp_camera_capture_preview)(
                self.camera.pointer,
                file.pointer,
                self.context.pointer,
            )
        })?;
        let mut data = std::ptr::null();
        let mut size = 0;
        // SAFETY: the file is valid. Writes to the variables.
        self.context.check(unsafe {
            (self.api.gp_file_get_data_and_size)(file.pointer, &mut data, &mut size)
        })?;
        if data.is_null() || size == 0 {
            return Err(TetherError::Busy);
        }
        let size = size.try_into().map_err(|_| TetherError::Busy)?;
        // SAFETY: the data has this size, and is copied before the file is freed.
        Ok(unsafe { std::slice::from_raw_parts(data.cast::<u8>(), size) }.to_vec())
    }

    fn end_previews(&mut self) {
        let Some(widget) = self.widget("viewfinder") else {
            return;
        };
        let result = widget
            .set("0")
            .and_then(|result| self.context.check(result))
            .and_then(|_| self.save(&widget));
        if let Err(e) = result {
            warn!(error = %e, "Failed to end live view");
        }
    }
}

impl Drop for Gphoto2Camera {
    fn drop(&mut self) {
        let _guard = lock(&DRIVERS);
        // SAFETY: camera and context are valid. The camera itself is freed afterwards.
        unsafe { (self.api.gp_camera_exit)(self.camera.pointer, self.context.pointer) };
    }
}

/// A setting of a camera in the library.
struct Widget {
    api: &'static Api,
    name: CString,
    widget: Owned<ffi::CameraWidget>,
    kind: c_int,
}

impl Widget {
    /// Whether the user can choose a value from a list.
    fn has_choices(&self) -> bool {
        matches!(
            self.kind,
            ffi::WIDGET_RADIO | ffi::WIDGET_MENU | ffi::WIDGET_RANGE
        )
    }

    fn text(&self) -> Option<String> {
        if ![ffi::WIDGET_TEXT, ffi::WIDGET_RADIO, ffi::WIDGET_MENU].contains(&self.kind) {
            return None;
        }
        let mut text: *const c_char = std::ptr::null();
        // SAFETY: the value of these types is a pointer to a text.
        let result =
            unsafe { (self.api.gp_widget_get_value)(self.widget.pointer, (&raw mut text).cast()) };
        // SAFETY: the function wrote a text that exists as long as the widget.
        (result >= 0 && !text.is_null()).then(|| unsafe { copy_text(text) })
    }

    fn value(&self) -> Option<String> {
        if self.kind != ffi::WIDGET_RANGE {
            return self.text();
        }
        let mut value = 0_f32;
        // SAFETY: the value of a range is a `float`.
        let result =
            unsafe { (self.api.gp_widget_get_value)(self.widget.pointer, (&raw mut value).cast()) };
        (result >= 0).then(|| step_text(value))
    }

    fn choices(&self) -> Vec<String> {
        if self.kind == ffi::WIDGET_RANGE {
            return self.steps();
        }
        // SAFETY: the widget is valid and has choices.
        let count = unsafe { (self.api.gp_widget_count_choices)(self.widget.pointer) };
        let choices = (0..count).filter_map(|index| {
            let mut text = std::ptr::null();
            // SAFETY: the index exists. Writes a pointer to the variable.
            let result =
                unsafe { (self.api.gp_widget_get_choice)(self.widget.pointer, index, &mut text) };
            // SAFETY: the text exists as long as the widget.
            (result >= 0).then(|| unsafe { copy_text(text) })
        });
        choices.collect()
    }

    /// The choices of a range.
    fn steps(&self) -> Vec<String> {
        let (mut min, mut max, mut step) = (0_f32, 0_f32, 0_f32);
        // SAFETY: the widget is a range. Writes to the variables.
        let result = unsafe {
            (self.api.gp_widget_get_range)(self.widget.pointer, &mut min, &mut max, &mut step)
        };
        let count = (max - min) / step;
        if result < 0 || !(0.0..=MAX_STEPS).contains(&count) {
            return Vec::new();
        }
        let steps = 0..=count.round() as u16;
        steps
            .map(|index| step_text(min + f32::from(index) * step))
            .collect()
    }

    fn is_fixed(&self) -> bool {
        let mut is_fixed = 0;
        // SAFETY: the widget is valid. Writes to the variable.
        unsafe { (self.api.gp_widget_get_readonly)(self.widget.pointer, &mut is_fixed) };
        is_fixed != 0
    }

    /// Change the value here. The camera gets it by saving the setting.
    fn set(&self, value: &str) -> Result<c_int, TetherError> {
        let wrong = |_| TetherError::Other(format!("The camera does not know \"{value}\""));
        let pointer = self.widget.pointer;
        let set = self.api.gp_widget_set_value;
        Ok(match self.kind {
            ffi::WIDGET_RANGE => {
                let number: f32 = value.parse().map_err(wrong)?;
                // SAFETY: the value of a range is a `float`, which is copied.
                unsafe { set(pointer, (&raw const number).cast()) }
            }
            ffi::WIDGET_TOGGLE => {
                let number = c_int::from(value != "0");
                // SAFETY: the value of a switch is an `int`, which is copied.
                unsafe { set(pointer, (&raw const number).cast()) }
            }
            _ => {
                let text = c_text(value)?;
                // SAFETY: the value of the other types is a text, which is copied.
                unsafe { set(pointer, text.as_ptr().cast()) }
            }
        })
    }
}

fn step_text(value: f32) -> String {
    // Adding steps is not exact.
    let value = (f64::from(value) * 1000.0).round() / 1000.0;
    value.to_string()
}
