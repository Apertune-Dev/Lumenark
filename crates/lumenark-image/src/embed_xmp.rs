//! Puts XMP into finished JPEG, PNG, and AVIF files, whose encoders do not support it.

/// The namespace that marks XMP in JPEG files.
const JPEG_HEADER: &[u8] = b"http://ns.adobe.com/xap/1.0/\0";
const PNG_KEYWORD: &[u8] = b"XML:com.adobe.xmp";
const AVIF_TYPE: &[u8] = b"application/rdf+xml\0";

/// Returns `None` if the XMP does not fit into one segment, or if the file is damaged.
pub(crate) fn into_jpeg(file: &[u8], xmp: &[u8]) -> Option<Vec<u8>> {
    let length = u16::try_from(2 + JPEG_HEADER.len() + xmp.len()).ok()?;
    // After the segments for JFIF and EXIF, which some readers expect first.
    let mut position = 2;
    while let [0xff, 0xe0 | 0xe1, high, low] = *file.get(position..position + 4)? {
        position += 2 + usize::from(u16::from_be_bytes([high, low]));
    }
    let segment = [&[0xff, 0xe1], &length.to_be_bytes()[..], JPEG_HEADER, xmp].concat();
    insert(file, position, &segment)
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
    // Only positions with 4 bytes, from the start of the file.
    let locations = content_of(b"iloc")?;
    if locations.get(..6)? != [0, 0, 0, 0, 0x44, 0] {
        return None;
    }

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

/// Add an entry to the count of a list of locations, and move all positions in it.
fn move_locations(content: &[u8], distance: u32) -> Option<Vec<u8>> {
    let mut changed = content.to_vec();
    let count = number(content, 6)?;
    changed[6..8].copy_from_slice(&count.checked_add(1)?.to_be_bytes());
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
    fn test_damaged_files_are_refused() {
        for file in [
            &b""[..],
            b"\xff\xd8\xff\xe1\xff\xff",
            b"\0\0\0\x08meta",
            &[0; 40],
        ] {
            assert!(into_avif(file, b"x").is_none());
        }
        assert!(into_jpeg(b"\xff\xd8\xff\xe1\xff\xff", b"x").is_none());
        assert!(into_jpeg(b"\xff\xd8\xff\xdb\0\x43", &[b' '; 65536]).is_none());
        assert!(into_png(b"\x89PNG", b"x").is_none());
    }
}
