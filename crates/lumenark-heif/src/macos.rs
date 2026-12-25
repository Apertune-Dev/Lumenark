//! Decodes HEVC pictures with ImageIO, which is part of macOS.
#![allow(unsafe_code)]

use std::ffi::c_void;

use image::{DynamicImage, ImageBuffer};
use objc2_core_foundation::{CFData, CGPoint, CGRect, CGSize};
use objc2_core_graphics::{
    CGBitmapContextCreate, CGColorSpace, CGContext, CGImage, CGImageAlphaInfo,
    CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_image_io::CGImageSource;

use crate::HeifError;

/// All supported versions of macOS have the decoder.
pub fn check() -> Result<(), HeifError> {
    Ok(())
}

/// Decode the main picture of `file` with 16 bits per channel.
pub fn decode(file: &[u8]) -> Result<DynamicImage, HeifError> {
    let failure = |step: &str| HeifError::Decoder(format!("ImageIO, {step}"));
    let data = CFData::from_bytes(file);
    // SAFETY: The options are missing, which is allowed.
    let source = unsafe { CGImageSource::with_data(&data, None) };
    let source = source.ok_or_else(|| failure("reading"))?;
    // SAFETY: Like above. A picture with this number does not have to exist.
    let image = unsafe { source.image_at_index(0, None) };
    let image = image.ok_or_else(|| failure("decoding"))?;

    let (width, height) = (CGImage::width(Some(&image)), CGImage::height(Some(&image)));
    // SAFETY: The name is a constant of the system.
    let srgb = CGColorSpace::with_name(Some(unsafe { kCGColorSpaceSRGB }));
    let srgb = srgb.ok_or_else(|| failure("colors"))?;
    let space = CGImage::color_space(Some(&image));
    let is_grey = CGColorSpace::number_of_components(space.as_deref()) == 1;
    // The numbers must stay as they are, so pretend that source and target have the same colors.
    // Grey ones are only used for maps, whose light the caller calculates.
    let (space, channels, alpha) = if is_grey {
        let grey = CGColorSpace::new_device_gray();
        let grey = grey.ok_or_else(|| failure("colors"))?;
        (grey, 1, CGImageAlphaInfo::None)
    } else {
        (srgb, 4, CGImageAlphaInfo::NoneSkipLast)
    };
    let image = CGImage::new_copy_with_color_space(Some(&image), Some(&space));
    let image = image.ok_or_else(|| failure("colors"))?;

    let mut numbers = vec![0_u16; width * height * channels];
    // SAFETY: The memory has as many bytes as the size and the format need, and exists longer than
    // the context, which nobody else uses.
    let context = unsafe {
        CGBitmapContextCreate(
            numbers.as_mut_ptr().cast::<c_void>(),
            width,
            height,
            16,
            width * channels * 2,
            Some(&space),
            alpha.0 | CGImageByteOrderInfo::Order16Little.0,
        )
    };
    let context = context.ok_or_else(|| failure("memory"))?;
    let area = CGRect::new(
        CGPoint::new(0.0, 0.0),
        CGSize::new(width as f64, height as f64),
    );
    CGContext::draw_image(Some(&context), area, Some(&image));
    drop(context);

    let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height)) else {
        return Err(HeifError::Damaged);
    };
    let image = if is_grey {
        ImageBuffer::from_raw(width, height, numbers).map(DynamicImage::ImageLuma16)
    } else {
        let (pixels, _) = numbers.as_chunks::<4>();
        let colors = pixels.iter().flat_map(|&[r, g, b, _]| [r, g, b]).collect();
        ImageBuffer::from_raw(width, height, colors).map(DynamicImage::ImageRgb16)
    };
    image.ok_or(HeifError::Damaged)
}
