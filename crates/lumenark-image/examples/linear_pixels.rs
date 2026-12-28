//! Develops a RAW file as the app does, and writes its linear light: `linear_pixels in.dng out.bin`.
//!
//! The result has the width and height as 32-bit numbers, and then red, green, blue, and alpha of all pixels with half
//! precision. The training of the noise reduction (`assets/denoise/`) uses it, so that the network
//! sees noise exactly as the app interpolates it. Many files can be given, always in pairs.

use std::error::Error;
use std::io::{BufWriter, Write};

fn main() -> Result<(), Box<dyn Error>> {
    let files: Vec<String> = std::env::args().skip(1).collect();
    for [input, output] in files.as_chunks::<2>().0 {
        let image = lumenark_image::decode_image(input.as_ref())?.image;
        let mut output = BufWriter::new(std::fs::File::create(output)?);
        let (width, height) = image.dimensions();
        output.write_all(&width.to_le_bytes())?;
        output.write_all(&height.to_le_bytes())?;
        for (y, x) in (0..height).flat_map(|y| (0..width).map(move |x| (y, x))) {
            for value in image.get(x, y) {
                output.write_all(&half::f16::from_f32(value).to_le_bytes())?;
            }
        }
        output.flush()?;
    }
    Ok(())
}
