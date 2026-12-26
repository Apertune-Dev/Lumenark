use lumenark_core::ImageFormat;

use super::*;

/// A hash that differs from 0 in the bits of this range. The distance of two ranges is the number of
/// bits that only one of them has.
fn hash(bits: std::ops::Range<usize>) -> Option<PerceptualHash> {
    let is_set = |x: usize, y: usize| bits.contains(&(y * PerceptualHash::SIDE + x - 1));
    Some(PerceptualHash::from_waves(is_set))
}

fn groups(hashes: &[Option<PerceptualHash>]) -> Vec<Vec<usize>> {
    let found = group(hashes, &ImportProgress::default()).unwrap();
    let all: usize = found.iter().map(Vec::len).sum();
    assert_eq!(all, hashes.len(), "every hash is in one group");
    found.into_iter().filter(|group| group.len() > 1).collect()
}

#[test]
fn test_groups() {
    let limit = PerceptualHash::SIMILAR_DISTANCE as usize;
    let photos = [
        hash(0..0),
        hash(100..250),
        hash(0..limit),
        hash(100..240),
        None,
        None,
    ];
    assert_eq!(groups(&photos), [vec![0, 2], vec![1, 3]]);
    assert!(groups(&[hash(0..0), hash(0..limit + 1)]).is_empty());
    assert!(groups(&[]).is_empty());
}

#[test]
fn test_turned_photo_is_similar() {
    let photo = hash(30..170).unwrap();
    for turned in photo.orientations() {
        assert_eq!(groups(&[Some(photo), Some(turned)]), [vec![0, 1]]);
    }
}

/// Each photo is similar to the next one, but the first and the last one have nothing in common.
#[test]
fn test_no_long_chains() {
    let chain: Vec<_> = (0..5).map(|index| hash(0..index * 50)).collect();
    let found = groups(&chain);
    assert_eq!(found.len(), 2);
    for group in found {
        let is_center = |center: &usize| group.iter().all(|other| center.abs_diff(*other) <= 1);
        assert!(group.iter().any(is_center), "{group:?}");
    }
}

/// Two copies belong together, even if a third photo is a bit similar to one of them.
#[test]
fn test_most_similar_photos_are_combined_first() {
    // The first one is similar to the second one, but not to the third one.
    let photos = [hash(0..0), hash(0..70), hash(0..74), hash(4..70)];
    assert_eq!(groups(&photos), [vec![0, 1, 2, 3]]);
    let photos = [hash(0..0), hash(0..70), hash(0..140), hash(0..143)];
    assert_eq!(groups(&photos), [vec![0, 1], vec![2, 3]]);
}

/// A time lapse has more similar photos than are remembered.
#[test]
fn test_many_similar_photos() {
    let photos: Vec<_> = (0..500).map(|index| hash(0..index % 40)).collect();
    let found = groups(&photos);
    assert_eq!(found, [(0..500).collect::<Vec<_>>()]);
}

#[test]
fn test_cancel() {
    let progress = ImportProgress::default();
    progress.cancel();
    assert_eq!(group(&[hash(0..0), hash(0..1)], &progress), None);
}

fn photo(catalog: &Catalog, name: &str, size: [u32; 2], file_hash: &str) -> ImageRef {
    let format = ImageFormat::from_extension(name.rsplit_once('.').unwrap().1).unwrap();
    let path = format!("/photos/{name}").into();
    let image = ImageRef::new(path, size[0], size[1], format, file_hash.into());
    catalog.insert_image(&image).unwrap();
    image
}

#[test]
fn test_photos_of_the_library() {
    let catalog = Catalog::in_memory().unwrap();
    let small = photo(&catalog, "small.jpg", [60, 40], "small");
    let large = photo(&catalog, "large.jpg", [600, 400], "large");
    let raw = photo(&catalog, "raw.dng", [300, 200], "raw");
    let same = photo(&catalog, "same.jpg", [60, 40], "small");
    let other = photo(&catalog, "other.jpg", [60, 40], "other");
    let videos = ["a.mp4", "b.mp4"].map(|name| photo(&catalog, name, [0, 0], "video"));
    let unknown = ["c.jpg", "d.jpg"].map(|name| photo(&catalog, name, [6, 4], ""));
    let copy = catalog.create_variant(large.id).unwrap();
    for (name, hash) in [
        ("small", hash(0..5)),
        ("large", hash(0..0)),
        ("raw", hash(0..60)),
        ("other", hash(100..250)),
    ] {
        catalog.set_perceptual_hash(name, hash).unwrap();
    }

    let find = |photos: &[ImageRef]| {
        let progress = ImportProgress::default();
        let groups = find_similar_photos(&catalog, photos, &progress)
            .unwrap()
            .unwrap();
        let photos = groups.into_iter().map(|group| group.photos);
        let ids = photos.map(|photos| {
            let ids = photos
                .iter()
                .map(|photo| (photo.id, photo.has_same_content));
            ids.collect::<Vec<_>>()
        });
        ids.collect::<Vec<_>>()
    };
    // The virtual copy is shown first, but the original counts.
    let mut photos = vec![copy.clone(), small.clone(), large.clone(), raw.clone()];
    photos.extend([same.clone(), other.clone()]);
    photos.extend(videos.clone());
    photos.extend(unknown);
    let similar = vec![
        (raw.id, false),
        (large.id, false),
        (small.id, true),
        (same.id, true),
    ];
    // Identical files are found without a perceptual hash.
    let identical = vec![(videos[0].id, true), (videos[1].id, true)];
    assert_eq!(find(&photos), [similar, identical]);

    // Only among the given photos.
    assert_eq!(find(&[copy.clone(), other.clone()]), Vec::<Vec<_>>::new());
    assert_eq!(
        find(&[copy.clone(), raw.clone()]),
        [[(raw.id, false), (copy.id, false)]]
    );
}
