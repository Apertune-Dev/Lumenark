//! Images and edits shared by the renderer tests.

use crate::error::ImageError;
use crate::plan::Plan;
use crate::source::Source;
use crate::view::View;
use image::{Rgba, RgbaImage};
use lumenark_core::{
    BlendMode, EditGraph, ImageId, Layer, Mask, MaskCombine, MaskComponent, MaskShape,
};

pub fn graph(layers: Vec<Layer>) -> EditGraph {
    let mut graph = EditGraph::new(ImageId::new());
    graph.layers = layers;
    graph
}

/// Edit an image on the CPU.
pub fn apply_edit_graph(image: &mut RgbaImage, graph: &EditGraph) -> Result<(), ImageError> {
    let plan = Plan::new(graph, None)?;
    *image = crate::cpu::render_full(&Source::new(image.clone()), &plan)?.to_rgba8();
    Ok(())
}

/// Render part of a photo on the CPU.
pub fn render_view(
    source: &Source,
    graph: &EditGraph,
    view: View,
) -> Result<RgbaImage, ImageError> {
    let plan = Plan::new(graph, None)?;
    Ok(crate::cpu::render_plan(source, &plan, view)?.to_rgba8())
}

/// A photo with different values everywhere.
pub fn photo(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        Rgba([
            (x * 255 / width) as u8,
            (y * 255 / height) as u8,
            ((x * 7 + y * 13) % 256) as u8,
            255,
        ])
    })
}

/// An edit that uses position, color, blending, and nesting.
pub fn complex_graph() -> EditGraph {
    let mut sky = Layer::exposure(-1.5);
    let mut mask = Mask::new(vec![
        MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.5, 0.1],
                end: [0.4, 0.8],
            },
        },
        MaskComponent {
            combine: MaskCombine::Subtract,
            shape: MaskShape::RadialGradient {
                center: [0.6, 0.4],
                radius: [0.2, 0.3],
                rotation_degrees: 30.0,
            },
        },
    ]);
    mask.feather = 0.3;
    sky.mask = Some(mask);

    let mut contrast = Layer::exposure(0.5);
    contrast.blend_mode = BlendMode::SoftLight;
    contrast.opacity = 0.7;

    let mut graph = graph(vec![Layer::group("Group", vec![sky, contrast])]);
    graph.base.light.exposure = 0.3;
    graph
}

/// A small DNG file with one color. `mosaic` has the values of a 2×2 block of the
/// sensor in the order red, green, green, blue.
pub(crate) fn sample_dng(width: u32, height: u32, orientation: u32, mosaic: [u16; 4]) -> Vec<u8> {
    sample_dng_with_balance(width, height, orientation, mosaic, [1; 3])
}

/// Like [`sample_dng`]. Red, green, and blue are multiplied with `balance`.
pub(crate) fn sample_dng_with_balance(
    width: u32,
    height: u32,
    orientation: u32,
    mosaic: [u16; 4],
    balance: [u32; 3],
) -> Vec<u8> {
    let pattern = ([2, 2], vec![0, 1, 1, 2]);
    let light = |x, y| mosaic[(y % 2 * 2 + x % 2) as usize];
    dng(
        [width, height],
        orientation,
        pattern,
        light,
        balance,
        Vec::new(),
    )
}

/// A DNG file with the sensor pattern of most Fujifilm cameras, where each pixel of a color has the same value.
pub(crate) fn sample_x_trans_dng(width: u32, height: u32, colors: [u16; 3]) -> Vec<u8> {
    let pattern = [
        [1, 2, 1, 1, 0, 1],
        [0, 1, 0, 2, 1, 2],
        [1, 2, 1, 1, 0, 1],
        [1, 0, 1, 1, 2, 1],
        [2, 1, 2, 0, 1, 0],
        [1, 0, 1, 1, 2, 1],
    ];
    let light = |x: u32, y: u32| colors[pattern[y as usize % 6][x as usize % 6] as usize];
    let pattern = ([6, 6], pattern.concat());
    dng([width, height], 1, pattern, light, [1; 3], Vec::new())
}

/// A grey DNG file that describes its lens. Positions are multiplied by the sum of the factors in
/// `warp` for 1, r², r⁴, and r⁶, for each color. After that, brightness is multiplied by 1 and the
/// factors in `light` for r² and r⁴.
pub(crate) fn sample_dng_with_lens(
    size: [u32; 2],
    is_optional: bool,
    center: [f64; 2],
    warp: [[f64; 4]; 3],
    light: Option<[f64; 2]>,
) -> Vec<u8> {
    let bytes = |values: &[f64]| -> Vec<u8> {
        values
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect()
    };
    let mut operations = Vec::new();
    let mut warp_data = 3u32.to_be_bytes().to_vec();
    for [a, b, c, d] in warp {
        // The last two are for lenses that are not parallel to the sensor.
        warp_data.extend(bytes(&[a, b, c, d, 0.0, 0.0]));
    }
    warp_data.extend(bytes(&center));
    operations.push((1u32, warp_data));
    if let Some([a, b]) = light {
        operations.push((3, bytes(&[a, b, 0.0, 0.0, 0.0, center[0], center[1]])));
    }
    let mut list = (operations.len() as u32).to_be_bytes().to_vec();
    for (kind, data) in operations {
        let header = [kind, 0x0103_0000, u32::from(is_optional), data.len() as u32];
        list.extend(header.into_iter().flat_map(u32::to_be_bytes));
        list.extend(data);
    }
    let entry = (51022, 7, list.len() as u32, list);
    let pattern = ([2, 2], vec![0, 1, 1, 2]);
    dng(size, 1, pattern, |_, _| 20000, [1; 3], vec![entry])
}

/// Tag, type, number of values, and the values.
type Entry = (u16, u16, u32, Vec<u8>);

/// `pattern` has the size of the color filter and its colors, and `light` the value at a position. `more` has entries
/// with higher tags than all others.
fn dng(
    [width, height]: [u32; 2],
    orientation: u32,
    (pattern_size, pattern): ([u8; 2], Vec<u8>),
    light: impl Fn(u32, u32) -> u16,
    [red, green, blue]: [u32; 3],
    more: Vec<Entry>,
) -> Vec<u8> {
    const SHORT: u16 = 3;
    const LONG: u16 = 4;
    let pixels: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .flat_map(|(x, y)| light(x, y).to_le_bytes())
        .collect();
    let numbers = |values: &[u32]| {
        values
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>()
    };
    // An XYZ to camera matrix for a camera that sees sRGB.
    let matrix = [32406, -15372, -4986, -9689, 18758, 415, 557, -2040, 10570];
    let matrix: Vec<u8> = matrix
        .iter()
        .flat_map(|value: &i32| [value.to_le_bytes(), 10000i32.to_le_bytes()].concat())
        .collect();
    let mut entries: Vec<Entry> = vec![
        (254, LONG, 1, numbers(&[0])),
        (256, LONG, 1, numbers(&[width])),
        (257, LONG, 1, numbers(&[height])),
        (258, SHORT, 1, numbers(&[16])),
        (259, SHORT, 1, numbers(&[1])),
        (262, SHORT, 1, numbers(&[32803])), // Color filter array
        (271, 2, 5, b"Test\0".to_vec()),
        (272, 2, 5, b"Test\0".to_vec()),
        (273, LONG, 1, numbers(&[0])), // Offset of the pixels, set below
        (274, SHORT, 1, numbers(&[orientation])),
        (277, SHORT, 1, numbers(&[1])),
        (278, LONG, 1, numbers(&[height])),
        (279, LONG, 1, numbers(&[pixels.len() as u32])),
        (306, 2, 20, b"2025:03:14 19:12:05\0".to_vec()),
        (
            33421,
            SHORT,
            2,
            vec![pattern_size[0], 0, pattern_size[1], 0],
        ),
        (33422, 1, pattern.len() as u32, pattern),
        (50706, 1, 4, vec![1, 4, 0, 0]),
        (50708, 2, 5, b"Test\0".to_vec()),
        (50714, LONG, 1, numbers(&[0])),
        (50717, LONG, 1, numbers(&[65535])),
        (50721, 10, 9, matrix),
        (50728, 5, 3, numbers(&[1, red, 1, green, 1, blue])),
        (50778, SHORT, 1, numbers(&[21])),
    ];
    entries.extend(more);
    let data_start = 8 + 2 + entries.len() * 12 + 4;
    let data_size: usize = entries
        .iter()
        .map(|e| e.3.len())
        .filter(|len| *len > 4)
        .sum();
    entries[8].3 = numbers(&[(data_start + data_size) as u32]);

    let mut file = b"II\x2a\0\x08\0\0\0".to_vec();
    file.extend((entries.len() as u16).to_le_bytes());
    let mut data = Vec::new();
    for (tag, kind, count, mut value) in entries {
        file.extend([tag.to_le_bytes(), kind.to_le_bytes()].concat());
        file.extend(count.to_le_bytes());
        if value.len() <= 4 {
            value.resize(4, 0);
            file.extend(value);
        } else {
            file.extend(((data_start + data.len()) as u32).to_le_bytes());
            data.extend(value);
        }
    }
    file.extend([0; 4]);
    file.extend(data);
    file.extend(pixels);
    file
}
