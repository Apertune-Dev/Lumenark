//! A photo in a HEIC or AVIF file, with everything that belongs to it.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use image::{DynamicImage, GenericImage, GenericImageView, ImageBuffer};

use crate::container::{Container, Kind, MOST_TILES};
use crate::single::single_picture;
use crate::yuv::Coding;
use crate::{HeifError, hevc, libheif};

const APPLE_GAIN_MAP: &[u8] = b"urn:com:apple:photo:2020:aux:hdrgainmap";
const TRANSPARENCY: [&[u8]; 2] = [
    b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha",
    b"urn:mpeg:hevc:2015:auxid:1",
];

/// More pixels than any camera has. Damaged files must not use all memory.
const MOST_PIXELS: u64 = 1 << 28;

/// Colors and curve of a picture, as the codes in ITU-T H.273.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cicp {
    pub primaries: u16,
    pub transfer: u16,
}

/// A decoded picture. It is not turned upright.
#[derive(Debug, Clone)]
pub struct Decoded {
    pub image: DynamicImage,
    /// Missing if nothing is known. A color profile has priority.
    pub cicp: Option<Cicp>,
}

/// A picture that tells how much brighter each part of the photo can get.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredGainMap {
    id: u32,
    pub format: GainMapFormat,
    /// Turns the picture upright, as the number that EXIF data uses.
    pub orientation: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GainMapFormat {
    /// The description in ISO 21496-1, and the color profile of the brighter photo.
    Iso {
        description: Vec<u8>,
        icc: Option<Vec<u8>>,
        cicp: Option<Cicp>,
    },
    /// The older one of iPhones, with its XMP data.
    Apple { xmp: Option<Vec<u8>> },
}

pub struct HeifPhoto<'a> {
    pub(crate) container: Container<'a>,
}

impl<'a> HeifPhoto<'a> {
    /// Read the structure of a file. This does not decode anything.
    pub fn open(file: &'a [u8]) -> Result<Self, HeifError> {
        let container = Container::parse(file).ok_or(HeifError::Damaged)?;
        Ok(Self { container })
    }

    /// Width and height, before turning the photo upright.
    pub fn size(&self) -> Option<(u32, u32)> {
        let id = self.container.primary();
        let size = self.stored_size(id)?;
        Some(self.crop(id, size).map_or(size, |[_, _, w, h]| (w, h)))
    }

    /// Turns the photo upright, as the number that EXIF data uses. The number in the EXIF data of
    /// the file does not count.
    pub fn orientation(&self) -> u8 {
        self.orientation_of(self.container.primary())
    }

    /// Without the header of the item.
    pub fn exif(&self) -> Option<Vec<u8>> {
        let mut content = self.description(self.container.primary(), |container, id| {
            container.item(id).is_some_and(|item| item.kind == *b"Exif")
        })?;
        // It starts with how many more bytes are before the data.
        let start = content.first_chunk().map(|n| u32::from_be_bytes(*n))?;
        let start = usize::try_from(start).ok()?.checked_add(4)?;
        (start < content.len()).then(|| content.split_off(start))
    }

    pub fn xmp(&self) -> Option<Vec<u8>> {
        self.xmp_of(self.container.primary())
    }

    /// The color profile.
    pub fn icc(&self) -> Option<Vec<u8>> {
        self.icc_of(self.container.primary())
    }

    /// Whether decoding needs [`check_heic_decoder`](crate::check_heic_decoder).
    pub fn is_heic(&self) -> bool {
        self.coding_kind(self.container.primary()) == Some(*b"hvc1")
    }

    /// Whether decoding needs [`check_avif_decoder`](crate::check_avif_decoder).
    pub fn is_avif(&self) -> bool {
        self.coding_kind(self.container.primary()) == Some(*b"av01")
    }

    pub fn decode(&self) -> Result<Decoded, HeifError> {
        let id = self.container.primary();
        let mut photo = self.decode_item(id)?;
        let mut others = self.container.references_to(id, b"auxl").into_iter();
        let transparency = others.find(|id| {
            let kind = self.auxiliary_kind(*id);
            kind.is_some_and(|kind| TRANSPARENCY.contains(&kind))
        });
        if let Some(id) = transparency {
            let alpha = self.decode_item(id)?.image;
            if alpha.dimensions() == photo.image.dimensions() {
                photo.image = with_alpha(&photo.image, &alpha);
            }
        }
        Ok(photo)
    }

    /// Brighter highlights for a high dynamic range, in all formats that the file contains. The
    /// best one is first.
    pub fn gain_maps(&self) -> impl Iterator<Item = StoredGainMap> {
        self.iso_gain_map().into_iter().chain(self.apple_gain_map())
    }

    pub fn decode_gain_map(&self, map: &StoredGainMap) -> Result<DynamicImage, HeifError> {
        Ok(self.decode_item(map.id)?.image)
    }

    fn iso_gain_map(&self) -> Option<StoredGainMap> {
        let photo = self.container.primary();
        let mut items = self.container.items().iter();
        items.find_map(|item| {
            if item.kind != *b"tmap" {
                return None;
            }
            let [base, map] = *self.container.references_from(item.id, b"dimg") else {
                return None;
            };
            let content = self.container.content(item.id)?;
            // The version of the item is before the description.
            let (&0, description) = content.split_first()? else {
                return None;
            };
            (base == photo).then(|| StoredGainMap {
                id: map,
                format: GainMapFormat::Iso {
                    description: description.to_vec(),
                    icc: self.icc_of(item.id),
                    cicp: self.coding_of(item.id).map(Cicp::of),
                },
                orientation: self.orientation_of(map),
            })
        })
    }

    fn apple_gain_map(&self) -> Option<StoredGainMap> {
        let photo = self.container.primary();
        let mut others = self.container.references_to(photo, b"auxl").into_iter();
        let id = others.find(|id| self.auxiliary_kind(*id) == Some(APPLE_GAIN_MAP))?;
        Some(StoredGainMap {
            id,
            format: GainMapFormat::Apple {
                xmp: self.xmp_of(id),
            },
            orientation: self.orientation_of(id),
        })
    }

    fn decode_item(&self, id: u32) -> Result<Decoded, HeifError> {
        let coding = self.coding_of(id);
        let mut result = match self.coding_kind(id).as_ref() {
            Some(b"hvc1") => {
                let file = single_picture(&self.container, id).ok_or(HeifError::Damaged)?;
                Decoded {
                    image: hevc::decode(&file)?,
                    cicp: coding.map(Cicp::of),
                }
            }
            Some(b"av01") => self.decode_av1(id, coding)?,
            Some(kind) => {
                let kind = String::from_utf8_lossy(kind).into_owned();
                return Err(HeifError::Unsupported(kind));
            }
            None => return Err(HeifError::Damaged),
        };
        if let Some([x, y, width, height]) = self.crop(id, result.image.dimensions()) {
            result.image = result.image.crop_imm(x, y, width, height);
        }
        Ok(result)
    }

    /// `coding` is that of the file, which has priority.
    fn decode_av1(&self, id: u32, coding: Option<Coding>) -> Result<Decoded, HeifError> {
        let decode = |id: u32| {
            let file = single_picture(&self.container, id).ok_or(HeifError::Damaged)?;
            let image = libheif::decode_av1(&file)?;
            Ok::<_, HeifError>(Decoded {
                image,
                cicp: coding.map(Cicp::of),
            })
        };
        if self
            .container
            .item(id)
            .is_some_and(|item| item.kind == *b"av01")
        {
            return decode(id);
        }
        let grid = self.grid(id).ok_or(HeifError::Damaged)?;
        let tiles = self.container.references_from(id, b"dimg");
        // A tile must be a plain picture. An item with its own parts would hand those parts
        // to the decoder, which would run over them, and the tile cap does not count them.
        let derived = self.container.referencing(b"dimg");
        if tiles.iter().any(|tile| derived.contains(tile)) {
            return Err(HeifError::Damaged);
        }
        assemble_grid(&grid, &tiles, decode)
    }

    fn grid(&self, id: u32) -> Option<Grid> {
        let content = self.container.content(id)?;
        let &[_, flags, rows, columns, ref size @ ..] = content.as_slice() else {
            return None;
        };
        let number = |index: usize| -> Option<u32> {
            Some(if flags & 1 == 0 {
                u16::from_be_bytes(size.get(index * 2..index * 2 + 2)?.try_into().ok()?).into()
            } else {
                u32::from_be_bytes(size.get(index * 4..index * 4 + 4)?.try_into().ok()?)
            })
        };
        let (width, height) = (number(0)?, number(1)?);
        let pixels = u64::from(width) * u64::from(height);
        (1..=MOST_PIXELS).contains(&pixels).then_some(Grid {
            columns: u32::from(columns) + 1,
            rows: u32::from(rows) + 1,
            width,
            height,
        })
    }

    /// How a picture is compressed. For a grid, that of its first part.
    fn coding_kind(&self, id: u32) -> Option<Kind> {
        let kind = self.container.item(id)?.kind;
        if kind != *b"grid" {
            return Some(kind);
        }
        let part = *self.container.references_from(id, b"dimg").first()?;
        Some(self.container.item(part)?.kind)
    }

    fn auxiliary_kind(&self, id: u32) -> Option<&[u8]> {
        let content = self.container.property(id, b"auxC")?.get(4..)?;
        content.split(|byte| *byte == 0).next()
    }

    fn stored_size(&self, id: u32) -> Option<(u32, u32)> {
        let content = self.container.property(id, b"ispe")?.get(4..12)?;
        let (numbers, _) = content.as_chunks();
        let size = [numbers[0], numbers[1]].map(u32::from_be_bytes);
        (size[0] > 0 && size[1] > 0).then_some((size[0], size[1]))
    }

    /// The visible part: left, top, width, and height. `None` if everything is visible.
    fn crop(&self, id: u32, size: (u32, u32)) -> Option<[u32; 4]> {
        let content = self.container.property(id, b"clap")?;
        let (numbers, _) = content.as_chunks::<4>();
        let numbers: &[[u8; 4]; 8] = numbers.first_chunk()?;
        let fraction = |index: usize| {
            let above = i32::from_be_bytes(numbers[index * 2]);
            let below = i32::from_be_bytes(numbers[index * 2 + 1]);
            (below > 0).then(|| f64::from(above) / f64::from(below))
        };
        // The offset is that of the center.
        let side = |full: u32, length: f64, offset: f64| {
            let start = (f64::from(full) - length) / 2.0 + offset;
            let is_inside = length >= 1.0 && start >= 0.0 && start + length <= f64::from(full);
            is_inside.then_some((start.floor() as u32, length.floor() as u32))
        };
        let (x, width) = side(size.0, fraction(0)?, fraction(2)?)?;
        let (y, height) = side(size.1, fraction(1)?, fraction(3)?)?;
        ((width, height) != size).then_some([x, y, width, height])
    }

    fn orientation_of(&self, id: u32) -> u8 {
        /// The numbers of EXIF, as mirrored and then turned to the right by quarters.
        const NUMBERS: [[u8; 4]; 2] = [[1, 6, 3, 8], [2, 7, 4, 5]];

        let (mut is_mirrored, mut quarters) = (false, 0);
        for (kind, content) in self.container.properties(id) {
            let value = content.first().copied().unwrap_or_default();
            match kind {
                // The file counts to the left.
                b"irot" => quarters = (quarters + 4 - (value & 3)) % 4,
                b"imir" => {
                    is_mirrored = !is_mirrored;
                    // Mirroring reverses what was turned before. Exchanging top and bottom is the
                    // same as exchanging left and right, and half a turn.
                    let half = if value & 1 == 0 { 2 } else { 0 };
                    quarters = (4 - quarters + half) % 4;
                }
                _ => {}
            }
        }
        NUMBERS[usize::from(is_mirrored)][usize::from(quarters)]
    }

    /// The content of an item with metadata about the item `id`.
    fn description(&self, id: u32, is_wanted: impl Fn(&Container, u32) -> bool) -> Option<Vec<u8>> {
        let items = self.container.references_to(id, b"cdsc");
        let item = items
            .into_iter()
            .find(|id| is_wanted(&self.container, *id))?;
        self.container.content(item)
    }

    fn xmp_of(&self, id: u32) -> Option<Vec<u8>> {
        self.description(id, |container, id| {
            container.item(id).is_some_and(|item| {
                item.kind == *b"mime" && item.content_type == b"application/rdf+xml"
            })
        })
    }

    /// Pictures can have two descriptions of their colors.
    fn colors(&self, id: u32) -> impl Iterator<Item = (&Kind, &'a [u8])> {
        let properties = self.container.properties(id);
        properties
            .filter(|(kind, _)| **kind == *b"colr")
            .filter_map(|(_, content)| content.split_first_chunk())
    }

    fn icc_of(&self, id: u32) -> Option<Vec<u8>> {
        let mut colors = self.colors(id);
        colors
            .find_map(|(kind, content)| matches!(kind, b"prof" | b"rICC").then(|| content.to_vec()))
    }

    fn coding_of(&self, id: u32) -> Option<Coding> {
        let find = |id: u32| {
            self.colors(id).find_map(|(kind, content)| {
                let (b"nclx", &[a, b, c, d, e, f, range, ..]) = (kind, content) else {
                    return None;
                };
                Some(Coding {
                    primaries: u16::from_be_bytes([a, b]),
                    transfer: u16::from_be_bytes([c, d]),
                    matrix: u16::from_be_bytes([e, f]),
                    is_full_range: range & 0x80 != 0,
                })
            })
        };
        // Some files describe only the parts of a grid.
        find(id).or_else(|| find(*self.container.references_from(id, b"dimg").first()?))
    }
}

/// Assembles the tiles of a grid into one image. `decode` decodes the item of one tile. A tile
/// that several cells refer to is decoded only once.
fn assemble_grid(
    grid: &Grid,
    tiles: &[u32],
    mut decode: impl FnMut(u32) -> Result<Decoded, HeifError>,
) -> Result<Decoded, HeifError> {
    if tiles.len() != grid.columns as usize * grid.rows as usize || tiles.len() > MOST_TILES {
        return Err(HeifError::Damaged);
    }
    let first = decode(tiles[0])?;
    let (width, height) = first.image.dimensions();
    let is_covered = u64::from(width) * u64::from(grid.columns) >= u64::from(grid.width)
        && u64::from(height) * u64::from(grid.rows) >= u64::from(grid.height);
    if !is_covered {
        return Err(HeifError::Damaged);
    }
    let mut image = DynamicImage::new(grid.width, grid.height, first.image.color());
    let cicp = first.cicp;
    // The cells of each tile, in the order in which the tiles first appear. Grouping them keeps
    // only one decoded tile in memory at a time, and decodes a repeated tile only once.
    let mut groups: Vec<(u32, Vec<u32>)> = Vec::new();
    let mut numbers: HashMap<u32, usize> = HashMap::new();
    for (index, tile) in tiles.iter().enumerate() {
        let group = match numbers.entry(*tile) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => {
                groups.push((*tile, Vec::new()));
                *entry.insert(groups.len() - 1)
            }
        };
        groups[group].1.push(index as u32);
    }
    let mut first = Some(first);
    // The first group is the tile of the first cell, which is already decoded.
    for (tile, cells) in groups {
        let tile = match first.take() {
            Some(first) => first.image,
            None => decode(tile)?.image,
        };
        if tile.dimensions() != (width, height) || tile.color() != image.color() {
            return Err(HeifError::Damaged);
        }
        for index in cells {
            let (x, y) = (index % grid.columns * width, index / grid.columns * height);
            if x < grid.width && y < grid.height {
                let visible = (width.min(grid.width - x), height.min(grid.height - y));
                let tile = tile.crop_imm(0, 0, visible.0, visible.1);
                paste(&mut image, &tile, x, y);
            }
        }
    }
    Ok(Decoded { image, cicp })
}

struct Grid {
    columns: u32,
    rows: u32,
    width: u32,
    height: u32,
}

impl Cicp {
    fn of(coding: Coding) -> Self {
        Self {
            primaries: coding.primaries,
            transfer: coding.transfer,
        }
    }
}

/// Both must have the same kind of pixels, and `tile` must fit.
fn paste(image: &mut DynamicImage, tile: &DynamicImage, x: u32, y: u32) {
    use DynamicImage::{ImageLuma8, ImageLuma16, ImageRgb8, ImageRgb16};

    let result = match (image, tile) {
        (ImageLuma8(image), ImageLuma8(tile)) => image.copy_from(tile, x, y),
        (ImageLuma16(image), ImageLuma16(tile)) => image.copy_from(tile, x, y),
        (ImageRgb8(image), ImageRgb8(tile)) => image.copy_from(tile, x, y),
        (ImageRgb16(image), ImageRgb16(tile)) => image.copy_from(tile, x, y),
        _ => Ok(()),
    };
    debug_assert!(result.is_ok());
}

/// `alpha` must have the same size.
fn with_alpha(image: &DynamicImage, alpha: &DynamicImage) -> DynamicImage {
    fn combine<T: image::Primitive>(colors: &[T], alpha: &[T]) -> Vec<T> {
        let (colors, _) = colors.as_chunks::<3>();
        let pixels = colors.iter().zip(alpha);
        pixels.flat_map(|(&[r, g, b], a)| [r, g, b, *a]).collect()
    }

    let (width, height) = image.dimensions();
    let is_small = image.color().bytes_per_pixel() == image.color().channel_count();
    let result = if is_small {
        let pixels = combine(&image.to_rgb8(), &alpha.to_luma8());
        ImageBuffer::from_raw(width, height, pixels).map(DynamicImage::ImageRgba8)
    } else {
        let pixels = combine(&image.to_rgb16(), &alpha.to_luma16());
        ImageBuffer::from_raw(width, height, pixels).map(DynamicImage::ImageRgba16)
    };
    result.unwrap_or_else(|| image.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A file with an empty photo that has these properties.
    fn file(properties: &[(&[u8; 4], &[u8])]) -> Vec<u8> {
        let boxed = |kind: &[u8; 4], content: &[u8]| {
            let size = (content.len() as u32 + 8).to_be_bytes();
            [&size[..], kind, content].concat()
        };
        let list: Vec<u8> = properties.iter().flat_map(|(k, c)| boxed(k, c)).collect();
        let mut uses = vec![0, 0, 0, 0, 0, 0, 0, 1, 0, 1, properties.len() as u8];
        uses.extend(1..=properties.len() as u8);
        let properties = [boxed(b"ipco", &list), boxed(b"ipma", &uses)].concat();
        let info = boxed(b"infe", b"\x02\0\0\0\0\x01\0\0av01\0");
        let meta = [
            b"\0\0\0\0".to_vec(),
            boxed(b"pitm", &[0, 0, 0, 0, 0, 1]),
            boxed(b"iinf", &[&[0, 0, 0, 0, 0, 1][..], &info].concat()),
            boxed(b"iloc", &[0; 8]),
            boxed(b"iprp", &properties),
        ];
        [
            boxed(b"ftyp", b"avif\0\0\0\0"),
            boxed(b"meta", &meta.concat()),
        ]
        .concat()
    }

    #[test]
    fn test_turns_and_mirrors_become_one_orientation() {
        let orientation = |properties: &[(&[u8; 4], &[u8])]| {
            HeifPhoto::open(&file(properties)).unwrap().orientation()
        };
        // The file counts quarters to the left, and EXIF describes how to turn it to the right.
        assert_eq!(orientation(&[]), 1);
        for (quarters, expected) in [(0, 1), (1, 8), (2, 3), (3, 6)] {
            assert_eq!(orientation(&[(b"irot", &[quarters])]), expected);
        }
        // Top and bottom, then left and right.
        assert_eq!(orientation(&[(b"imir", &[0])]), 4);
        assert_eq!(orientation(&[(b"imir", &[1])]), 2);
        // Their order matters.
        assert_eq!(orientation(&[(b"irot", &[3]), (b"imir", &[1])]), 5);
        assert_eq!(orientation(&[(b"imir", &[1]), (b"irot", &[3])]), 7);
        assert_eq!(orientation(&[(b"imir", &[1]), (b"imir", &[0])]), 3);
    }

    #[test]
    fn test_only_the_visible_part_counts() {
        let numbers = |values: &[i32]| -> Vec<u8> {
            values
                .iter()
                .flat_map(|value| value.to_be_bytes())
                .collect()
        };
        let size = numbers(&[0, 100, 80]);
        let size_with = |crop: &[u8]| {
            let file = file(&[(b"ispe", &size), (b"clap", crop)]);
            let photo = HeifPhoto::open(&file).unwrap();
            (photo.size(), photo.crop(1, (100, 80)))
        };
        // 60×40 pixels, 10 to the left of the center and 5 below it.
        assert_eq!(
            size_with(&numbers(&[60, 1, 40, 1, -10, 1, 5, 1])),
            (Some((60, 40)), Some([10, 25, 60, 40]))
        );
        // Outside of the photo, and not a number.
        for wrong in [[60, 1, 40, 1, -30, 1, 0, 1], [60, 0, 40, 1, 0, 1, 0, 1]] {
            assert_eq!(size_with(&numbers(&wrong)), (Some((100, 80)), None));
        }
    }

    #[test]
    fn test_pictures_without_content_are_damaged() {
        let file = file(&[]);
        let result = HeifPhoto::open(&file).unwrap().decode();
        assert_eq!(result.unwrap_err(), HeifError::Damaged);
    }

    /// A decoded tile of 2×2 pixels, all red with this value.
    fn tile(red: u8) -> Decoded {
        Decoded {
            image: DynamicImage::ImageRgb8(ImageBuffer::from_pixel(2, 2, image::Rgb([red, 0, 0]))),
            cicp: None,
        }
    }

    fn small_grid() -> Grid {
        Grid {
            columns: 2,
            rows: 2,
            width: 4,
            height: 4,
        }
    }

    #[test]
    fn test_repeated_tiles_are_decoded_once() {
        let mut runs = 0;
        let decode = |id: u32| -> Result<Decoded, HeifError> {
            runs += 1;
            Ok(tile(id as u8))
        };
        // All four cells refer to the same tile.
        let result = assemble_grid(&small_grid(), &[7, 7, 7, 7], decode).unwrap();
        assert_eq!(runs, 1);
        assert_eq!(result.image.dimensions(), (4, 4));
        assert_eq!(result.image.get_pixel(0, 0), image::Rgba([7, 0, 0, 255]));
        assert_eq!(result.image.get_pixel(3, 3), image::Rgba([7, 0, 0, 255]));
    }

    #[test]
    fn test_tiles_that_repeat_are_decoded_once_each() {
        let mut runs = 0;
        let decode = |id: u32| -> Result<Decoded, HeifError> {
            runs += 1;
            Ok(tile(id as u8))
        };
        // The cells show the tiles 1 and 2, each twice.
        let result = assemble_grid(&small_grid(), &[1, 2, 1, 2], decode).unwrap();
        assert_eq!(runs, 2);
        assert_eq!(result.image.get_pixel(0, 0), image::Rgba([1, 0, 0, 255]));
        assert_eq!(result.image.get_pixel(2, 0), image::Rgba([2, 0, 0, 255]));
        assert_eq!(result.image.get_pixel(0, 2), image::Rgba([1, 0, 0, 255]));
        assert_eq!(result.image.get_pixel(2, 2), image::Rgba([2, 0, 0, 255]));
    }

    #[test]
    fn test_distinct_tiles_are_each_decoded_once() {
        let mut runs = 0;
        let decode = |id: u32| -> Result<Decoded, HeifError> {
            runs += 1;
            Ok(tile(id as u8))
        };
        let result = assemble_grid(&small_grid(), &[1, 2, 3, 4], decode).unwrap();
        assert_eq!(runs, 4);
        assert_eq!(result.image.get_pixel(0, 0), image::Rgba([1, 0, 0, 255]));
        assert_eq!(result.image.get_pixel(3, 3), image::Rgba([4, 0, 0, 255]));
    }

    #[test]
    fn test_a_grid_with_too_many_tiles_is_damaged_before_decoding() {
        // 65 × 65 cells, one row and column more than MOST_TILES allows (64 × 64).
        let grid = Grid {
            columns: 65,
            rows: 65,
            width: 130,
            height: 130,
        };
        let tiles = vec![1; 65 * 65];
        assert!(tiles.len() > MOST_TILES);
        let mut runs = 0;
        let decode = |_: u32| -> Result<Decoded, HeifError> {
            runs += 1;
            Ok(tile(1))
        };
        let result = assemble_grid(&grid, &tiles, decode);
        assert_eq!(result.unwrap_err(), HeifError::Damaged);
        assert_eq!(runs, 0);
    }

    #[test]
    fn test_a_grid_with_the_most_tiles_is_allowed() {
        // 64 × 64 cells, exactly MOST_TILES, each with its own tile.
        let grid = Grid {
            columns: 64,
            rows: 64,
            width: 128,
            height: 128,
        };
        let tiles: Vec<u32> = (0..64 * 64).collect();
        assert_eq!(tiles.len(), MOST_TILES);
        let mut runs = 0;
        let decode = |id: u32| -> Result<Decoded, HeifError> {
            runs += 1;
            Ok(tile(id as u8))
        };
        let result = assemble_grid(&grid, &tiles, decode).unwrap();
        assert_eq!(runs, MOST_TILES);
        assert_eq!(result.image.dimensions(), (128, 128));
    }

    #[test]
    fn test_a_tile_with_the_wrong_size_is_damaged() {
        let decode = |id: u32| -> Result<Decoded, HeifError> {
            let size = if id == 1 { 2 } else { 3 };
            Ok(Decoded {
                image: DynamicImage::ImageRgb8(ImageBuffer::from_pixel(
                    size,
                    size,
                    image::Rgb([id as u8, 0, 0]),
                )),
                cicp: None,
            })
        };
        let result = assemble_grid(&small_grid(), &[1, 2, 3, 4], decode);
        assert_eq!(result.unwrap_err(), HeifError::Damaged);
    }

    /// A file whose primary item is a grid of two cells: a plain AV1 tile (item 2) and a grid
    /// that itself refers to that tile (item 3). The tile is a real 64×64 AV1 picture, so
    /// that without the guard in `decode_av1` the whole file decodes to 128×64.
    fn nested_grid_file() -> Vec<u8> {
        let boxed = |kind: &[u8; 4], content: &[u8]| {
            let size = (content.len() as u32 + 8).to_be_bytes();
            [&size[..], kind, content].concat()
        };
        // A 64×64 red AV1 picture and its properties, as ffmpeg writes them.
        const PAYLOAD: &[u8] = &[
            0x0a, 0x0a, 0x00, 0x00, 0x00, 0x02, 0xaf, 0xff, 0x9b, 0x5f, 0x20, 0x08, 0x32, 0x14,
            0x10, 0x00, 0xc0, 0x00, 0x00, 0x02, 0x80, 0x00, 0x00, 0x0a, 0x05, 0x79, 0x52, 0x6e,
            0x43, 0xd9, 0x3a, 0x46, 0x02, 0x28,
        ];
        const AV1C: &[u8] = &[0x81, 0x00, 0x0c, 0x00];
        const PIXI: &[u8] = &[0, 0, 0, 0, 3, 8, 8, 8];
        const FTYP: &[u8] = b"avif\0\0\0\0avifmif1miafMA1B";
        let ispe = |width: u32, height: u32| {
            let mut content = vec![0, 0, 0, 0];
            content.extend(width.to_be_bytes());
            content.extend(height.to_be_bytes());
            content
        };
        // The grid descriptors: version, flags, rows − 1, columns − 1, width, height (u16).
        let outer = [0, 0, 0, 1, 0, 128, 0, 64];
        let inner = [0, 0, 0, 0, 0, 64, 0, 64];

        let infe = |id: u16, kind: &[u8; 4]| {
            let mut content = vec![2, 0, 0, 0];
            content.extend(id.to_be_bytes());
            content.extend([0, 0]);
            content.extend(kind);
            content.push(0);
            boxed(b"infe", &content)
        };
        let iinf = boxed(
            b"iinf",
            &[
                vec![0, 0, 0, 0],
                3_u16.to_be_bytes().to_vec(),
                infe(1, b"grid"),
                infe(2, b"av01"),
                infe(3, b"grid"),
            ]
            .concat(),
        );
        let pitm = boxed(b"pitm", &[0, 0, 0, 0, 0, 1]);

        // The property pool: ispe 128×64, ispe 64×64, pixi, av1C.
        let ipco = boxed(
            b"ipco",
            &[
                boxed(b"ispe", &ispe(128, 64)),
                boxed(b"ispe", &ispe(64, 64)),
                boxed(b"pixi", PIXI),
                boxed(b"av1C", AV1C),
            ]
            .concat(),
        );
        // ipma, version 0: item 1 → ispe 128×64; item 2 → ispe 64×64, pixi, av1C; item 3 → ispe 64×64.
        let mut ipma_content = vec![0, 0, 0, 0];
        ipma_content.extend(3_u32.to_be_bytes());
        for (id, properties) in [(1_u16, &[1][..]), (2, &[2, 3, 4][..]), (3, &[2][..])] {
            ipma_content.extend(id.to_be_bytes());
            ipma_content.push(properties.len() as u8);
            ipma_content.extend(properties.iter().copied());
        }
        let iprp = boxed(b"iprp", &[ipco, boxed(b"ipma", &ipma_content)].concat());

        // Two dimg boxes: the outer grid refers to the tile and the inner grid, the inner
        // grid refers to the tile.
        let dimg = |from: u16, to: &[u16]| {
            let mut content = from.to_be_bytes().to_vec();
            content.extend((to.len() as u16).to_be_bytes());
            for id in to {
                content.extend(id.to_be_bytes());
            }
            boxed(b"dimg", &content)
        };
        let iref = boxed(
            b"iref",
            &[vec![0, 0, 0, 0], dimg(1, &[2, 3]), dimg(3, &[2])].concat(),
        );

        let make_iloc = |offsets: [u32; 3]| {
            let lengths = [outer.len(), PAYLOAD.len(), inner.len()];
            let mut content = vec![0, 0, 0, 0, 0x44, 0];
            content.extend(3_u16.to_be_bytes());
            for (index, id) in [1_u16, 2, 3].iter().enumerate() {
                content.extend(id.to_be_bytes());
                content.extend([0, 0]);
                content.extend(1_u16.to_be_bytes());
                content.extend(offsets[index].to_be_bytes());
                content.extend((lengths[index] as u32).to_be_bytes());
            }
            boxed(b"iloc", &content)
        };
        let make_meta = |iloc: Vec<u8>| {
            boxed(
                b"meta",
                &[
                    vec![0, 0, 0, 0],
                    pitm.clone(),
                    iinf.clone(),
                    iloc,
                    iref.clone(),
                    iprp.clone(),
                ]
                .concat(),
            )
        };

        let ftyp = boxed(b"ftyp", FTYP);
        let contents = [&outer[..], PAYLOAD, &inner[..]].concat();
        // The offsets are absolute, so the meta box is built twice: once to measure it.
        let meta = make_meta(make_iloc([0, 0, 0]));
        let start = (ftyp.len() + meta.len() + 8) as u32;
        let offsets = [start, start + 8, start + 8 + PAYLOAD.len() as u32];
        let meta = make_meta(make_iloc(offsets));
        [ftyp, meta, boxed(b"mdat", &contents)].concat()
    }

    #[test]
    fn test_a_tile_with_its_own_parts_is_damaged() {
        let file = nested_grid_file();
        let photo = HeifPhoto::open(&file).unwrap();
        // The second cell's tile is a grid with its own reference. Without the guard in
        // `decode_av1`, the decoder would decode that inner grid as a whole and the file
        // would open as 128×64.
        assert_eq!(photo.decode().unwrap_err(), HeifError::Damaged);
    }

    /// A HEIC file whose primary item is a grid that refers to one hvc1 tile `count` times.
    /// Both items point their content at the `ftyp` box so that `content()` succeeds.
    fn heic_grid_with_repeated_parts(count: u16) -> Vec<u8> {
        let boxed = |kind: &[u8; 4], content: &[u8]| {
            let size = (content.len() as u32 + 8).to_be_bytes();
            [&size[..], kind, content].concat()
        };
        let mut ispe = vec![0, 0, 0, 0];
        ispe.extend(64_u32.to_be_bytes());
        ispe.extend(64_u32.to_be_bytes());
        let ipco = boxed(b"ipco", &boxed(b"ispe", &ispe));
        let mut ipma_content = vec![0, 0, 0, 0];
        ipma_content.extend(2_u32.to_be_bytes());
        for id in 1..=2_u16 {
            ipma_content.extend(id.to_be_bytes());
            ipma_content.push(1);
            ipma_content.push(1);
        }
        let iprp = boxed(b"iprp", &[ipco, boxed(b"ipma", &ipma_content)].concat());

        let infe = |id: u16, kind: &[u8; 4]| {
            let mut content = vec![2, 0, 0, 0];
            content.extend(id.to_be_bytes());
            content.extend([0, 0]);
            content.extend(kind);
            content.push(0);
            boxed(b"infe", &content)
        };
        let iinf = boxed(
            b"iinf",
            &[
                vec![0, 0, 0, 0],
                2_u16.to_be_bytes().to_vec(),
                infe(1, b"grid"),
                infe(2, b"hvc1"),
            ]
            .concat(),
        );

        let mut iloc_content = vec![0, 0, 0, 0, 0x44, 0];
        iloc_content.extend(2_u16.to_be_bytes());
        for id in 1..=2_u16 {
            iloc_content.extend(id.to_be_bytes());
            iloc_content.extend([0, 0]);
            iloc_content.extend(1_u16.to_be_bytes());
            iloc_content.extend(0_u32.to_be_bytes());
            iloc_content.extend(8_u32.to_be_bytes());
        }
        let iloc = boxed(b"iloc", &iloc_content);

        let mut dimg = 1_u16.to_be_bytes().to_vec();
        dimg.extend(count.to_be_bytes());
        for _ in 0..count {
            dimg.extend(2_u16.to_be_bytes());
        }
        let iref = boxed(b"iref", &[vec![0, 0, 0, 0], boxed(b"dimg", &dimg)].concat());

        let pitm = boxed(b"pitm", &[0, 0, 0, 0, 0, 1]);
        let meta = boxed(
            b"meta",
            &[vec![0, 0, 0, 0], pitm, iinf, iloc, iref, iprp].concat(),
        );
        [boxed(b"ftyp", b"heic\0\0\0\0"), meta].concat()
    }

    #[test]
    fn test_a_heic_grid_with_too_many_parts_is_damaged() {
        let file = heic_grid_with_repeated_parts(MOST_TILES as u16 + 1);
        let photo = HeifPhoto::open(&file).unwrap();
        // The hvc1 branch hands the grid to `single_picture`, which refuses it before the
        // system decoder is called. Without that cap, the decoder would be called and the
        // error would not be Damaged.
        assert_eq!(photo.decode().unwrap_err(), HeifError::Damaged);
    }
}
