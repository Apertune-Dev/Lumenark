//! Puts XMP into finished JPEG, PNG, and AVIF files, and color profiles into AVIF files, whose
//! encoders do not support it.

/// The namespace that marks XMP in JPEG files.
pub(crate) const JPEG_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const PNG_KEYWORD: &[u8] = b"XML:com.adobe.xmp";
const AVIF_TYPE: &[u8] = b"application/rdf+xml\0";

/// Returns `None` if the XMP does not fit into one segment, or if the file is damaged.
pub(crate) fn into_jpeg(file: &[u8], xmp: &[u8]) -> Option<Vec<u8>> {
    let length = u16::try_from(2 + JPEG_HEADER.len() + xmp.len()).ok()?;
    let segment = [&[0xff, 0xe1], &length.to_be_bytes()[..], JPEG_HEADER, xmp].concat();
    insert_segment(file, &segment)
}

/// Add a segment to a JPEG file. Returns `None` if it is damaged.
pub(crate) fn insert_segment(file: &[u8], segment: &[u8]) -> Option<Vec<u8>> {
    insert(file, end_of_metadata(file)?, segment)
}

/// The position after the segments for JFIF, EXIF, and XMP, which some readers expect first.
/// Returns `None` if the file is damaged.
pub(crate) fn end_of_metadata(file: &[u8]) -> Option<usize> {
    let mut position = 2;
    while let [0xff, 0xe0 | 0xe1, high, low] = *file.get(position..position + 4)? {
        position += 2 + usize::from(u16::from_be_bytes([high, low]));
    }
    Some(position)
}

/// Returns `None` if the file is damaged.
pub(crate) fn into_png(file: &[u8], xmp: &[u8]) -> Option<Vec<u8>> {
    /// Signature and header, which must be first.
    const START: usize = 8 + 12 + 13;
    // Not compressed, without a language and a translated keyword.
    let content = [b"iTXt", PNG_KEYWORD, &[0; 5], xmp].concat();
    let length = u32::try_from(content.len() - 4).ok()?;
    let chunk = [
        &length.to_be_bytes()[..],
        &content,
        &crc(&content).to_be_bytes(),
    ];
    insert(file, START, &chunk.concat())
}

fn insert(file: &[u8], position: usize, content: &[u8]) -> Option<Vec<u8>> {
    let (start, rest) = file.split_at_checked(position)?;
    Some([start, content, rest].concat())
}

fn crc(content: &[u8]) -> u32 {
    let step = |crc: u32, _| (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
    let add = |crc: u32, byte: &u8| (0..8).fold(crc ^ u32::from(*byte), step);
    !content.iter().fold(u32::MAX, add)
}

/// Add an item with XMP. Returns `None` if the file has another structure than those of the
/// encoder.
pub(crate) fn into_avif(file: &[u8], xmp: &[u8]) -> Option<Vec<u8>> {
    let start = find(file, b"meta")?;
    let (meta, rest) = split_box(file.get(start..)?)?;
    // The boxes follow the header and the version.
    let boxes = split_boxes(meta.get(12..)?)?;
    let content_of = |kind: &[u8; 4]| {
        let found = boxes.iter().find(|content| content[4..8] == *kind)?;
        found.get(8..)
    };
    let image = number(content_of(b"pitm")?, 4)?;
    let count = number(content_of(b"iinf")?, 4)?;
    let highest = split_boxes(content_of(b"iinf")?.get(6..)?)?
        .iter()
        .map(|item| number(item, 12))
        .collect::<Option<Vec<_>>>()?;
    let id = highest.into_iter().max()?.checked_add(1)?.to_be_bytes();

    let item = [&[2, 0, 0, 0], &id[..], &[0, 0], b"mime\0", AVIF_TYPE].concat();
    let item = to_box(b"infe", &item)?;
    let reference = [&id[..], &[0, 1], &image.to_be_bytes()].concat();
    let reference = to_box(b"cdsc", &reference)?;
    /// Of an entry in the list of locations.
    const LOCATION: usize = 14;
    let has_references = content_of(b"iref").is_some();
    let header = if has_references { 0 } else { 12 };
    let growth = item.len() + reference.len() + header + LOCATION;

    let mut new = meta.get(8..12)?.to_vec();
    for content in &boxes {
        let (kind, content) = (content.get(4..8)?, content.get(8..)?);
        let changed = match kind {
            b"iinf" => {
                let count = count.checked_add(1)?.to_be_bytes();
                [&content[..4], &count, &content[6..], &item].concat()
            }
            b"iref" => [content, &reference].concat(),
            b"iloc" => {
                let end = u32::try_from(file.len() + growth + 8).ok()?;
                let mut changed = move_locations(content, u32::try_from(growth).ok()?)?;
                let count = number(content, 6)?.checked_add(1)?;
                changed[6..8].copy_from_slice(&count.to_be_bytes());
                let length = u32::try_from(xmp.len()).ok()?;
                changed.extend([&id[..], &[0, 0, 0, 1]].concat());
                changed.extend(end.to_be_bytes());
                changed.extend(length.to_be_bytes());
                changed
            }
            _ => content.to_vec(),
        };
        new.extend(to_box(kind.try_into().ok()?, &changed)?);
    }
    if !has_references {
        let content = [&[0; 4], &reference[..]].concat();
        new.extend(to_box(b"iref", &content)?);
    }
    let new = to_box(b"meta", &new)?;
    debug_assert_eq!(new.len(), meta.len() + growth);
    // Everything after it moves, and the XMP goes to the end.
    Some([&file[..start], &new, rest, &to_box(b"mdat", xmp)?].concat())
}

/// Add an ICC profile to the image. Returns `None` if the file has another structure than those
/// of the encoder.
pub(crate) fn profile_into_avif(file: &[u8], profile: &[u8]) -> Option<Vec<u8>> {
    let start = find(file, b"meta")?;
    let (meta, rest) = split_box(file.get(start..)?)?;
    let boxes = split_boxes(meta.get(12..)?)?;
    let content_of = |boxes: &[&[u8]], kind: &[u8; 4]| {
        let found = boxes.iter().find(|content| content[4..8] == *kind)?;
        Some(found[8..].to_vec())
    };
    let image = number(&content_of(&boxes, b"pitm")?, 4)?;

    // The list of properties, and which items have them.
    let previous = boxes.iter().find(|content| content[4..8] == *b"iprp")?;
    let properties = split_boxes(&previous[8..])?;
    let mut list = content_of(&properties, b"ipco")?;
    // Counted from 1, and the highest bit has another meaning.
    let index = u8::try_from(split_boxes(&list)?.len() + 1).ok()?;
    list.extend(to_box(b"colr", &[b"prof", profile].concat())?);
    let owners = add_property(content_of(&properties, b"ipma")?, image, index)?;
    let properties = [to_box(b"ipco", &list)?, to_box(b"ipma", &owners)?].concat();
    let properties = to_box(b"iprp", &properties)?;

    let growth = u32::try_from(properties.len().checked_sub(previous.len())?).ok()?;
    let mut new = meta.get(8..12)?.to_vec();
    for content in &boxes {
        match &content[4..8] {
            b"iprp" => new.extend(&properties),
            b"iloc" => new.extend(to_box(b"iloc", &move_locations(&content[8..], growth)?)?),
            _ => new.extend(*content),
        }
    }
    Some([&file[..start], &to_box(b"meta", &new)?, rest].concat())
}

/// Give an item one more property.
fn add_property(mut owners: Vec<u8>, item: u16, index: u8) -> Option<Vec<u8>> {
    // Only short numbers of items and properties.
    if index > 0x7f || owners.get(..4)? != [0; 4] {
        return None;
    }
    let mut position = 8;
    while number(&owners, position)? != item {
        position += 3 + usize::from(*owners.get(position + 2)?);
    }
    let count = owners.get_mut(position + 2)?;
    let end = position + 3 + usize::from(*count);
    *count = count.checked_add(1)?;
    if end > owners.len() {
        return None;
    }
    owners.insert(end, index);
    Some(owners)
}

/// Move all positions in a list of locations.
fn move_locations(content: &[u8], distance: u32) -> Option<Vec<u8>> {
    // Only positions with 4 bytes, from the start of the file.
    if content.get(..6)? != [0, 0, 0, 0, 0x44, 0] {
        return None;
    }
    let mut changed = content.to_vec();
    let count = number(content, 6)?;
    let mut position = 8;
    for _ in 0..count {
        let parts = number(content, position + 4)?;
        position += 6;
        for _ in 0..parts {
            let bytes = changed.get_mut(position..position + 4)?;
            let offset = u32::from_be_bytes((&*bytes).try_into().ok()?);
            bytes.copy_from_slice(&offset.checked_add(distance)?.to_be_bytes());
            position += 8;
        }
    }
    (position == content.len()).then_some(changed)
}

fn number(content: &[u8], position: usize) -> Option<u16> {
    let bytes = content.get(position..position + 2)?;
    Some(u16::from_be_bytes(bytes.try_into().ok()?))
}

fn to_box(kind: &[u8; 4], content: &[u8]) -> Option<Vec<u8>> {
    let length = u32::try_from(content.len() + 8).ok()?;
    Some([&length.to_be_bytes()[..], kind, content].concat())
}

/// The first box, with its header, and everything after it.
fn split_box(content: &[u8]) -> Option<(&[u8], &[u8])> {
    let length = u32::from_be_bytes(content.get(..4)?.try_into().ok()?) as usize;
    if length < 8 {
        return None;
    }
    content.split_at_checked(length)
}

fn split_boxes(mut content: &[u8]) -> Option<Vec<&[u8]>> {
    let mut boxes = Vec::new();
    while !content.is_empty() {
        let (first, rest) = split_box(content)?;
        boxes.push(first);
        content = rest;
    }
    Some(boxes)
}

/// Where a box starts.
fn find(file: &[u8], kind: &[u8; 4]) -> Option<usize> {
    let mut start = 0;
    loop {
        let (first, _) = split_box(file.get(start..)?)?;
        if first[4..8] == *kind {
            return Some(start);
        }
        start += first.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc() {
        // The end of every PNG file.
        assert_eq!(crc(b"IEND"), 0xae42_6082);
    }

    #[test]
    fn test_properties_belong_to_the_right_item() {
        let owners = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 2, 1, 5, 0, 1, 2, 1, 0x82];
        let changed = add_property(owners.clone(), 1, 6).unwrap();
        assert_eq!(changed[8..], [0, 2, 1, 5, 0, 1, 3, 1, 0x82, 6]);
        let changed = add_property(owners.clone(), 2, 6).unwrap();
        assert_eq!(changed[8..], [0, 2, 2, 5, 6, 0, 1, 2, 1, 0x82]);
        assert_eq!(add_property(owners.clone(), 3, 6), None);
        assert_eq!(add_property(owners[..16].to_vec(), 1, 6), None);
    }

    #[test]
    fn test_damaged_files_are_refused() {
        for file in [
            &b""[..],
            b"\xff\xd8\xff\xe1\xff\xff",
            b"\0\0\0\x08meta",
            &[0; 40],
        ] {
            assert!(into_avif(file, b"x").is_none());
            assert!(profile_into_avif(file, b"x").is_none());
        }
        assert!(into_jpeg(b"\xff\xd8\xff\xe1\xff\xff", b"x").is_none());
        assert!(into_jpeg(b"\xff\xd8\xff\xdb\0\x43", &[b' '; 65536]).is_none());
        assert!(into_png(b"\x89PNG", b"x").is_none());
    }
}
