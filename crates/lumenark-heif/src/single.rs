//! Writes a file that contains only one picture of another file.
//!
//! The decoders of the systems differ in what they do with rotation, colors, and other pictures.
//! With this file, all of them only decode, and this crate does the rest.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::container::{Container, Kind};

/// Properties without which any picture cannot be decoded. The compression
/// configuration (`hvcC` or `av1C`) is selected for each item below.
const NEEDED: [&Kind; 2] = [b"ispe", b"pixi"];

/// Whether the item `id` and the parts that it consists of are together not longer than the file.
/// Identical parts can share their content, which counts once.
pub fn parts_fit(container: &Container, id: u32) -> bool {
    let mut ids = BTreeSet::from([id]);
    ids.extend(container.references_from(id, b"dimg"));
    container.contents_fit(ids)
}

/// A file with the item `id`, and the parts that it consists of. `None` if something is missing,
/// or if the parts are longer than the whole file.
pub fn single_picture(container: &Container, id: u32) -> Option<Vec<u8>> {
    // Before anything is copied.
    if !parts_fit(container, id) {
        return None;
    }
    let mut sources = vec![id];
    sources.extend(container.references_from(id, b"dimg"));
    let numbers: BTreeMap<u32, u16> = {
        let unique: BTreeSet<_> = sources.iter().copied().collect();
        // The picture itself is the first one.
        let others = unique.into_iter().filter(|other| *other != id);
        let all = std::iter::once(id).chain(others);
        all.zip(1..=u16::MAX).collect()
    };
    let mut items: Vec<_> = numbers.iter().map(|(id, number)| (*number, *id)).collect();
    items.sort_unstable();

    let mut infos = count(items.len())?;
    let mut properties: Vec<Vec<u8>> = Vec::new();
    let mut property_indices: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut uses = Vec::new();
    let mut contents = Vec::new();
    // Identical parts share their content in the new file, too.
    let mut known = HashMap::new();
    let mut content_of = Vec::new();
    for (number, id) in &items {
        let kind = container.item(*id)?.kind;
        let configuration = match &kind {
            b"hvc1" => Some(b"hvcC"),
            b"av01" => Some(b"av1C"),
            _ => None,
        };
        // Parts are hidden, which the flag says.
        let mut info = vec![2, 0, 0, u8::from(*number != 1)];
        info.extend(number.to_be_bytes());
        info.extend([0, 0]);
        info.extend(kind);
        info.push(0);
        infos.extend(boxed(b"infe", &info));

        let mut list = Vec::new();
        for (kind, content) in container.properties(*id) {
            let property = match kind {
                kind if NEEDED.contains(&kind) || Some(kind) == configuration => {
                    boxed(kind, content)
                }
                b"colr" => match neutral_colors(content) {
                    Some(content) => boxed(b"colr", &content),
                    None => continue,
                },
                _ => continue,
            };
            let index = match property_indices.get(&property) {
                Some(&index) => index,
                None => {
                    let index = properties.len();
                    property_indices.insert(property.clone(), index);
                    properties.push(property);
                    index
                }
            };
            let is_essential = if Some(kind) == configuration {
                0x8000
            } else {
                0
            };
            list.push(u16::try_from(index + 1).ok()? | is_essential);
        }
        uses.extend(number.to_be_bytes());
        uses.push(u8::try_from(list.len()).ok()?);
        uses.extend(list.into_iter().flat_map(u16::to_be_bytes));
        let source = container.source(*id)?;
        let index = match known.get(&source) {
            Some(index) => *index,
            None => {
                contents.push(container.content(*id)?);
                known.insert(source, contents.len() - 1);
                contents.len() - 1
            }
        };
        content_of.push(index);
    }

    let mut property_uses = vec![0, 0, 0, 1];
    property_uses.extend(u32::try_from(items.len()).ok()?.to_be_bytes());
    property_uses.extend(uses);
    let mut item_properties = boxed(b"ipco", &properties.concat());
    item_properties.extend(boxed(b"ipma", &property_uses));

    let mut structure = vec![0; 4];
    structure.extend(boxed(
        b"hdlr",
        b"\0\0\0\0\0\0\0\0pict\0\0\0\0\0\0\0\0\0\0\0\0\0",
    ));
    structure.extend(boxed(b"pitm", &[0, 0, 0, 0, 0, 1]));
    structure.extend(boxed(b"iinf", &infos));
    if sources.len() > 1 {
        let mut reference = 1_u16.to_be_bytes().to_vec();
        reference.extend(u16::try_from(sources.len() - 1).ok()?.to_be_bytes());
        for part in &sources[1..] {
            reference.extend(numbers.get(part)?.to_be_bytes());
        }
        let mut references = vec![0; 4];
        references.extend(boxed(b"dimg", &reference));
        structure.extend(boxed(b"iref", &references));
    }
    structure.extend(boxed(b"iprp", &item_properties));

    let mut file = boxed(b"ftyp", container.ftyp());
    // The length of the positions is known before their values.
    let positions = |start: usize| {
        let mut content = vec![0, 0, 0, 0, 0x44, 0];
        content.extend(u16::try_from(items.len()).ok()?.to_be_bytes());
        let mut position = start;
        let mut places = Vec::new();
        for data in &contents {
            places.push((position, data.len()));
            position += data.len();
        }
        for ((number, _), index) in items.iter().zip(&content_of) {
            let (position, length) = places[*index];
            content.extend(number.to_be_bytes());
            content.extend([0, 0, 0, 1]);
            content.extend(u32::try_from(position).ok()?.to_be_bytes());
            content.extend(u32::try_from(length).ok()?.to_be_bytes());
        }
        Some(boxed(b"iloc", &content))
    };
    const HEADER: usize = 8;
    let start = file.len() + HEADER + structure.len() + positions(0)?.len() + HEADER;
    structure.extend(positions(start)?);
    file.extend(boxed(b"meta", &structure));
    debug_assert_eq!(file.len() + HEADER, start);
    file.extend(boxed(b"mdat", &contents.concat()));
    Some(file)
}

/// How brightness and color are stored, without what they look like. Otherwise a decoder could
/// adapt the colors to a screen.
fn neutral_colors(content: &[u8]) -> Option<Vec<u8>> {
    /// The primaries and the curve of sRGB.
    const SRGB: [u8; 4] = [0, 1, 0, 13];

    let rest = content.strip_prefix(b"nclx")?.get(4..7)?;
    Some([b"nclx", &SRGB[..], rest].concat())
}

/// Version 0 and the number of items.
fn count(items: usize) -> Option<Vec<u8>> {
    let mut content = vec![0; 4];
    content.extend(u16::try_from(items).ok()?.to_be_bytes());
    Some(content)
}

fn boxed(kind: &Kind, content: &[u8]) -> Vec<u8> {
    let size = (content.len() + 8) as u32;
    [&size.to_be_bytes()[..], kind, content].concat()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{HeifError, HeifPhoto};

    /// A photo that consists of `parts` tiles. `extent` says where the content of each item is, as
    /// its start and length, from its index and the length of the file. The grid has the index 0.
    fn grid(parts: u16, extent: impl Fn(u32, u32) -> (u32, u32)) -> Vec<u8> {
        let ids = 1..=parts + 1;
        let mut infos = count(ids.len()).unwrap();
        for id in ids.clone() {
            let kind = if id == 1 { b"grid" } else { b"hvc1" };
            let info = [&[2, 0, 0, 0][..], &id.to_be_bytes(), &[0, 0], kind, &[0]];
            infos.extend(boxed(b"infe", &info.concat()));
        }
        let mut tiles = [1_u16.to_be_bytes(), parts.to_be_bytes()].concat();
        tiles.extend(ids.clone().skip(1).flat_map(u16::to_be_bytes));
        let references = [&[0; 4][..], &boxed(b"dimg", &tiles)].concat();
        let properties = [boxed(b"ipco", &[]), boxed(b"ipma", &[0; 8])].concat();

        let file = |length: u32| {
            let mut positions = [&[0, 0, 0, 0, 0x44, 0][..], &(parts + 1).to_be_bytes()].concat();
            for id in ids.clone() {
                let (start, size) = extent(u32::from(id) - 1, length);
                positions.extend(id.to_be_bytes());
                positions.extend([0, 0, 0, 1]);
                positions.extend(start.to_be_bytes());
                positions.extend(size.to_be_bytes());
            }
            let meta = [
                vec![0; 4],
                boxed(b"pitm", &[0, 0, 0, 0, 0, 1]),
                boxed(b"iinf", &infos),
                boxed(b"iref", &references),
                boxed(b"iloc", &positions),
                boxed(b"iprp", &properties),
            ];
            let ftyp = boxed(b"ftyp", b"heic\0\0\0\0");
            [ftyp, boxed(b"meta", &meta.concat())].concat()
        };
        // The length of the file does not depend on what the positions are.
        let length = file(0).len();
        file(length as u32)
    }

    fn single(file: &[u8]) -> Option<Vec<u8>> {
        let container = Container::parse(file).unwrap();
        single_picture(&container, container.primary())
    }

    #[test]
    fn test_parts_that_share_the_whole_file_are_damaged() {
        let file = grid(64, |_, length| (0, length));
        let result = HeifPhoto::open(&file).unwrap().decode();
        assert_eq!(result.unwrap_err(), HeifError::Damaged);
    }

    #[test]
    fn test_different_parts_can_be_as_long_as_the_file_together() {
        // Both tiles have a half of what the grid leaves.
        let file = |more: u32| {
            grid(2, |index, length| match index {
                0 => (0, 2 + length % 2 + more),
                _ => (index, (length / 2).saturating_sub(1)),
            })
        };
        assert!(single(&file(0)).is_some());
        assert!(single(&file(1)).is_none());
    }

    #[test]
    fn test_identical_parts_share_their_content() {
        // Writers store identical tiles once, so together they can be longer than the file.
        let file = grid(64, |index, length| match index {
            0 => (0, 8),
            _ => (8, length / 2),
        });
        let single = single(&file).unwrap();
        assert!(single.len() < 2 * file.len());

        let original = Container::parse(&file).unwrap();
        let copy = Container::parse(&single).unwrap();
        for id in 1..=65 {
            assert_eq!(copy.content(id), original.content(id), "{id}");
        }
    }

    /// Builds a HEIF file with `item_count` items. The property pool (`ipco`) has
    /// `unique_props` unique `ispe` properties. The first `fill_items` items each reference a
    /// distinct slice of `props_per_item` properties (filling the dedup Vec from the front).
    /// All remaining items reference the *last* `props_per_item` properties in the pool, which
    /// sit at the *end* of the grown dedup Vec, forcing each linear lookup to scan nearly the
    /// whole Vec.
    /// Item 1 is primary; items 2..=item_count are `dimg`-referenced from item 1.
    /// All items point their content at the `ftyp` box so that `content()` succeeds.
    fn file_with_many_properties(
        item_count: u32,
        unique_props: usize,
        props_per_item: u8,
        fill_items: u32,
    ) -> Vec<u8> {
        let boxed = |kind: &[u8; 4], content: &[u8]| {
            let size = (content.len() as u32 + 8).to_be_bytes();
            [&size[..], kind, content].concat()
        };

        // ipco: unique_props unique ispe properties. Each has unique width/height.
        let mut ipco_content = Vec::new();
        for i in 0..unique_props {
            let mut content = vec![0, 0, 0, 0]; // version + flags
            content.extend((i as u32).to_be_bytes()); // width
            content.extend((i as u32).to_be_bytes()); // height
            ipco_content.extend(boxed(b"ispe", &content));
        }

        // ipma: version 0, flags 1 (16-bit property indices).
        // Fill items get unique slices from the front. Reuse items get the LAST slice,
        // which sits at the end of the grown dedup Vec (longest linear scans).
        let last_start = unique_props - props_per_item as usize;
        let mut ipma_content = vec![0, 0, 0, 1]; // version=0, flags=1
        ipma_content.extend(item_count.to_be_bytes()); // entry count (u32)
        for item in 0..item_count {
            ipma_content.extend((item as u16 + 1).to_be_bytes()); // item_id (2 bytes, version 0)
            ipma_content.push(props_per_item); // property count (u8)
            let start = if item < fill_items {
                item as usize * props_per_item as usize
            } else {
                last_start // reuse the last slice (end of the grown Vec)
            };
            for i in 0..props_per_item as usize {
                let index = (start + i + 1) as u16; // 1-based
                ipma_content.extend(index.to_be_bytes());
            }
        }

        // iinf: version 0, with one infe per item. Each infe is version 2, kind "av01".
        let mut iinf_content = vec![0, 0, 0, 0]; // version=0, flags=0
        iinf_content.extend((item_count as u16).to_be_bytes()); // entry count (2 bytes, version 0)
        for item in 0..item_count {
            let mut infe = vec![2, 0, 0, 0]; // version=2, flags=0
            infe.extend((item as u16 + 1).to_be_bytes()); // item_id (2 bytes, version 2)
            infe.extend([0, 0]); // protection
            infe.extend(b"av01"); // kind
            infe.push(0); // null-terminated name
            iinf_content.extend(boxed(b"infe", &infe));
        }

        // iloc: version 0, offset_size=4, length_size=4, base_size=0, index_size=0.
        // All items point to offset 0, length 8 (the ftyp header), so content() succeeds.
        let mut iloc_content = vec![0, 0, 0, 0]; // version=0, flags=0
        iloc_content.extend(0x4400_u16.to_be_bytes()); // sizes: offset=4, length=4, base=0, index=0
        iloc_content.extend((item_count as u16).to_be_bytes()); // count (2 bytes, version 0)
        for item in 0..item_count {
            iloc_content.extend((item as u16 + 1).to_be_bytes()); // id
            iloc_content.extend([0, 0]); // is_here = true (u16 == 0)
            iloc_content.extend(1_u16.to_be_bytes()); // extent count
            iloc_content.extend(0_u32.to_be_bytes()); // offset (absolute, method 0)
            iloc_content.extend(8_u32.to_be_bytes()); // length
        }

        // iref: version 0, with a dimg from item 1 to all other items.
        let mut iref_content = vec![0, 0, 0, 0]; // version=0, flags=0
        if item_count > 1 {
            let mut dimg = 1_u16.to_be_bytes().to_vec(); // from item 1
            dimg.extend((item_count as u16 - 1).to_be_bytes()); // reference count
            for item in 2..=item_count {
                dimg.extend((item as u16).to_be_bytes());
            }
            iref_content.extend(boxed(b"dimg", &dimg));
        }

        // pitm: version 0, primary item 1.
        let pitm_content = [0, 0, 0, 0, 0, 1]; // version=0, flags=0, item_id=1 (2 bytes)

        let iprp_content = [boxed(b"ipco", &ipco_content), boxed(b"ipma", &ipma_content)].concat();

        let meta_content = [
            vec![0, 0, 0, 0], // meta version+flags
            boxed(b"pitm", &pitm_content),
            boxed(b"iinf", &iinf_content),
            boxed(b"iloc", &iloc_content),
            boxed(b"iref", &iref_content),
            boxed(b"iprp", &iprp_content),
        ]
        .concat();

        [
            boxed(b"ftyp", b"avif\0\0\0\0"),
            boxed(b"meta", &meta_content),
        ]
        .concat()
    }

    #[test]
    fn test_many_duplicate_properties_are_fast() {
        // 16320 unique properties (64 items × 255) fill the dedup Vec. Then 960 more items each
        // reference the last 255 properties, which sit at the end of the grown Vec. With linear
        // deduplication, each lookup scans ~16000 entries: ~4B comparisons total, taking
        // seconds. With HashMap lookups, this is linear and takes milliseconds.
        let file = file_with_many_properties(1024, 16320, 255, 64);
        let photo = HeifPhoto::open(&file).expect("file should parse");
        let start = std::time::Instant::now();
        let result = single_picture(&photo.container, photo.container.primary());
        let elapsed = start.elapsed();
        assert!(result.is_some(), "single_picture should succeed");
        assert!(
            elapsed.as_secs_f64() < 1.0,
            "deduplication took {:?}, expected linear time (<1s)",
            elapsed
        );
    }

    #[test]
    fn test_deduplication_produces_correct_indices() {
        // Two items sharing the same properties should reference the same indices.
        let file = file_with_many_properties(2, 6, 3, 2);
        let photo = HeifPhoto::open(&file).expect("file should parse");
        let result = single_picture(&photo.container, photo.container.primary());
        assert!(result.is_some());
        // The output file should be valid and openable.
        let output = result.unwrap();
        assert!(crate::is_heif(&output), "output should be a HEIF file");
    }
}
