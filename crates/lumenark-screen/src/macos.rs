//! macOS converts colors from the color space of each window to that of the screen it is on.

#![allow(unsafe_code)]

use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSApplication;
use objc2_core_graphics::{CGColorSpace, kCGColorSpaceDisplayP3};
use objc2_quartz_core::{CALayer, CAMetalLayer};

pub fn mark_windows_as_display_p3() -> bool {
    let Some(main_thread) = MainThreadMarker::new() else {
        return false;
    };
    // SAFETY: The constant exists since macOS 10.11.2, and nothing changes it.
    let name = unsafe { kCGColorSpaceDisplayP3 };
    let Some(display_p3) = CGColorSpace::with_name(Some(name)) else {
        return false;
    };
    let windows = NSApplication::sharedApplication(main_thread).windows();
    let layers = windows
        .iter()
        .filter_map(|window| window.contentView()?.layer())
        .filter_map(metal_layer);
    let mut has_any = false;
    for layer in layers {
        // Setting it again would be another change of the window.
        if layer.colorspace().as_deref() != Some(&*display_p3) {
            layer.setColorspace(Some(&display_p3));
        }
        has_any = true;
    }
    has_any
}

/// The layer that `wgpu` draws on. It adds one unless the view already has one.
fn metal_layer(layer: Retained<CALayer>) -> Option<Retained<CAMetalLayer>> {
    let layer = match layer.downcast::<CAMetalLayer>() {
        Ok(layer) => return Some(layer),
        Err(layer) => layer,
    };
    // SAFETY: The list is copied, and only the main thread changes the layers of a view.
    let layers = unsafe { layer.sublayers() }?;
    layers
        .iter()
        .find_map(|layer| layer.downcast::<CAMetalLayer>().ok())
}
