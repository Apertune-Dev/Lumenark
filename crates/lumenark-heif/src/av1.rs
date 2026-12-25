//! Decodes AV1 pictures with `rav1d`, which so far only has the interface of the C library.
#![allow(unsafe_code)]

use std::ffi::c_int;
use std::mem::MaybeUninit;
use std::ptr::NonNull;

use rav1d::include::dav1d::data::Dav1dData;
use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dSettings};
use rav1d::include::dav1d::headers::{
    DAV1D_PIXEL_LAYOUT_I400, DAV1D_PIXEL_LAYOUT_I420, DAV1D_PIXEL_LAYOUT_I422,
};
use rav1d::include::dav1d::picture::Dav1dPicture;
use rav1d::src::lib::{
    dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_get_picture,
    dav1d_open, dav1d_picture_unref, dav1d_send_data,
};

use crate::HeifError;
use crate::yuv::{Coding, Plane, Planes};

/// More pixels than any camera has. Damaged files must not use all memory.
const MOST_PIXELS: u32 = 1 << 28;

struct Decoder(Option<Dav1dContext>);

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: The context is from `dav1d_open`, and not used afterwards.
        unsafe { dav1d_close(Some(NonNull::from(&mut self.0))) };
    }
}

struct Data(Dav1dData);

impl Drop for Data {
    fn drop(&mut self) {
        // SAFETY: The data is from `dav1d_data_create`. What the decoder took is empty.
        unsafe { dav1d_data_unref(Some(NonNull::from(&mut self.0))) };
    }
}

struct Picture(Dav1dPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: The picture is from `dav1d_get_picture`, or empty.
        unsafe { dav1d_picture_unref(Some(NonNull::from(&mut self.0))) };
    }
}

fn failure(step: &str, code: c_int) -> HeifError {
    HeifError::Decoder(format!("AV1 decoder, {step}, error {code}"))
}

/// Decode a picture that consists of `content`.
pub fn decode(content: &[u8]) -> Result<Planes, HeifError> {
    if content.is_empty() {
        return Err(HeifError::Damaged);
    }
    let mut settings = MaybeUninit::<Dav1dSettings>::uninit();
    // SAFETY: The function writes all settings.
    let mut settings = unsafe {
        dav1d_default_settings(NonNull::from(&mut settings).cast());
        settings.assume_init()
    };
    // There is only one picture. If it is stored in several qualities, only the best one is used.
    settings.max_frame_delay = 1;
    settings.all_layers = 0;
    settings.frame_size_limit = MOST_PIXELS;

    let mut decoder = Decoder(None);
    // SAFETY: Both pointers are valid during the call.
    let result = unsafe {
        dav1d_open(
            Some(NonNull::from(&mut decoder.0)),
            Some(NonNull::from(&mut settings)),
        )
    };
    if result.0 != 0 {
        return Err(failure("start", result.0));
    }

    let mut data = Data(Dav1dData::default());
    // SAFETY: The pointer is valid. The result points to as many bytes as requested, or is null.
    unsafe {
        let target = dav1d_data_create(Some(NonNull::from(&mut data.0)), content.len());
        if target.is_null() {
            return Err(HeifError::Decoder("out of memory".to_string()));
        }
        target.copy_from_nonoverlapping(content.as_ptr(), content.len());
    }

    let mut best = None;
    loop {
        let has_data = data.0.sz > 0;
        if has_data {
            // SAFETY: The decoder is open, and the data is valid. The decoder takes what it uses.
            let result = unsafe { dav1d_send_data(decoder.0, Some(NonNull::from(&mut data.0))) };
            // The decoder can want its picture to be fetched first.
            if result.0 != 0 && data.0.sz == content.len() && best.is_some() {
                return Err(failure("reading", result.0));
            }
        }
        let mut picture = Picture(Dav1dPicture::default());
        // SAFETY: The decoder is open, and the picture is empty.
        let result = unsafe { dav1d_get_picture(decoder.0, Some(NonNull::from(&mut picture.0))) };
        if result.0 == 0 {
            best = Some(picture);
        } else if !has_data || best.is_none() && data.0.sz > 0 {
            // Nothing more to come.
            return match best {
                Some(picture) => planes(&picture.0),
                None => Err(failure("decoding", result.0)),
            };
        }
    }
}

fn planes(picture: &Dav1dPicture) -> Result<Planes, HeifError> {
    let parameters = &picture.p;
    let (Ok(width), Ok(height)) = (usize::try_from(parameters.w), usize::try_from(parameters.h))
    else {
        return Err(HeifError::Damaged);
    };
    // Width and height of the color, compared to the brightness.
    let is_half = match parameters.layout {
        DAV1D_PIXEL_LAYOUT_I400 => None,
        DAV1D_PIXEL_LAYOUT_I420 => Some([true, true]),
        DAV1D_PIXEL_LAYOUT_I422 => Some([true, false]),
        _ => Some([false, false]),
    };
    let bits = parameters.bpc as u32;
    let plane = |index: usize, width: usize, height: usize| {
        let data = picture.data[index].ok_or(HeifError::Damaged)?;
        let stride = picture.stride[index.min(1)];
        let mut numbers = Vec::with_capacity(width * height);
        for y in 0..height as isize {
            // SAFETY: The picture has `height` rows with `stride` bytes between them, and at
            // least `width` numbers in each. They have 1 byte, or 2 for more than 8 bits, and
            // are aligned. Nothing changes them while the picture exists.
            unsafe {
                let row = data.as_ptr().byte_offset(y * stride);
                if bits == 8 {
                    let row = std::slice::from_raw_parts(row.cast::<u8>(), width);
                    numbers.extend(row.iter().copied().map(u16::from));
                } else {
                    let row = std::slice::from_raw_parts(row.cast::<u16>(), width);
                    numbers.extend_from_slice(row);
                }
            }
        }
        Ok(Plane { width, numbers })
    };
    let color = match is_half {
        Some([narrow, low]) => {
            let width = if narrow { width.div_ceil(2) } else { width };
            let height = if low { height.div_ceil(2) } else { height };
            Some([plane(1, width, height)?, plane(2, width, height)?])
        }
        None => None,
    };
    let header = picture.seq_hdr.ok_or(HeifError::Damaged)?;
    // SAFETY: The header exists as long as the picture.
    let header = unsafe { header.as_ref() };
    Ok(Planes {
        height,
        bits,
        brightness: plane(0, width, height)?,
        color,
        coding: Coding {
            primaries: header.pri as u16,
            transfer: header.trc as u16,
            matrix: header.mtrx as u16,
            is_full_range: header.color_range != 0,
        },
    })
}
