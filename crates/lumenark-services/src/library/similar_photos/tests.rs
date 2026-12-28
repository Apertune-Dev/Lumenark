use lumenark_core::ImageFormat;

use super::*;

/// A hash that differs from 0 in the bits of this range. The distance of two ranges is the number of
/// bits that only one of them has.
fn hash(bits: std::ops::Range<usize>) -> Option<PerceptualHash> {
    let is_set = |x: usize, y: usize| bits.contains(&(y * PerceptualHash::SIDE + x - 1));
    Some(PerceptualHash::from_waves(is_set))
}

fn groups(hashes: &[Option<PerceptualHash>]) -> Vec<Vec<usize>> {
    let found = group(hashes, |_, _| false, &ImportProgress::default()).unwrap();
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
    assert_eq!(
        group(&[hash(0..0), hash(0..1)], |_, _| false, &progress),
        None
    );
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
        let found = find_similar_photos(&catalog, photos, false, &progress)
            .unwrap()
            .unwrap();
        let photos = found.groups.into_iter().map(|group| group.photos);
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

#[test]
fn test_kept_photos_are_not_similar() {
    let catalog = Catalog::in_memory().unwrap();
    let burst = ["1.jpg", "2.jpg", "3.jpg"].map(|name| photo(&catalog, name, [6, 4], name));
    let same = ["a.jpg", "b.jpg"].map(|name| photo(&catalog, name, [6, 4], "same"));
    for (index, image) in burst.iter().enumerate() {
        let hash = hash(0..index);
        catalog.set_perceptual_hash(&image.file_hash, hash).unwrap();
    }
    let keep = |photos: &[&ImageRef], earlier: &[&ImageRef]| {
        let ids = |photos: &[&ImageRef]| photos.iter().map(|photo| photo.id).collect();
        let group = lumenark_catalog::KeptGroup {
            photos: ids(photos),
            earlier: ids(earlier),
        };
        catalog.resolve_similar(&[], &[], &[group]).unwrap();
    };
    // Whether each photo of the groups was kept before, and the number of photos that are left out.
    let find = |photos: &[ImageRef], shows_kept: bool| {
        let progress = ImportProgress::default();
        let found = find_similar_photos(&catalog, photos, shows_kept, &progress);
        let found = found.unwrap().unwrap();
        let groups = found.groups.into_iter().map(|group| {
            let photos = group.photos.into_iter();
            photos
                .map(|photo| (photo.id, photo.was_kept))
                .collect::<Vec<_>>()
        });
        (groups.collect::<Vec<_>>(), found.kept)
    };
    let all: Vec<_> = burst.iter().chain(&same).cloned().collect();
    let [one, two, three] = &burst;

    keep(&[one, two], &[]);
    assert_eq!(find(&all[..2], false), (vec![], 2));
    // A new photo is compared with both, and one decision is enough for all of them.
    let group = vec![(one.id, true), (two.id, true), (three.id, false)];
    assert_eq!(find(&all[..3], false), (vec![group], 0));
    keep(&[one, three], &[two]);
    assert_eq!(find(&all[..3], false), (vec![], 3));
    let everything = burst.iter().map(|photo| (photo.id, true)).collect();
    assert_eq!(find(&all[..3], true), (vec![everything], 0));

    keep(&[&same[0], &same[1]], &[]);
    assert_eq!(find(&all, false), (vec![], 5));
    let third = photo(&catalog, "c.jpg", [6, 4], "same");
    let copies = [same[0].clone(), same[1].clone(), third];
    let (groups, _) = find(&copies, false);
    assert!(groups[0].iter().all(|(_, was_kept)| !was_kept));
    assert_eq!(groups[0].len(), 3);
}

#[test]
fn test_new_photos() {
    let library_photo = photo;
    let time = |index| chrono::DateTime::from_timestamp(i64::try_from(index).ok()?, 0);
    let time = |index: usize| time(index).map(|time| time.naive_utc());
    let photo = |index, file_hash: &str, bits, is_raw| NewPhoto {
        index,
        file_hash: file_hash.into(),
        hash: hash(bits),
        is_raw,
        captured_at: time(index),
        sharpness: None,
    };
    let photos = [
        photo(0, "jpeg", 0..3, false),
        photo(1, "raw", 0..0, true),
        photo(2, "other", 100..250, false),
        photo(3, "small", 0..20, false),
        photo(5, "other", 100..250, false),
        photo(6, "alone", 60..200, false),
    ];
    let progress = ImportProgress::default();
    let kept = KeptPhotos::default();
    let is_pair = |a: usize, b: usize| [a.min(b), a.max(b)] == [0, 1];
    let find = |photos: &[NewPhoto], kept| {
        let groups = group_new_photos(photos, kept, is_pair, &progress).unwrap();
        let groups = groups.into_iter().map(|group| {
            let photos = group.into_iter();
            photos
                .map(|photo| (photo.index, photo.has_same_content))
                .collect::<Vec<_>>()
        });
        groups.collect::<Vec<_>>()
    };
    let similar = vec![(1, false), (0, false), (3, false)];
    assert_eq!(find(&photos, &kept), [similar, vec![(2, true), (5, true)]]);
    let groups = group_new_photos(&photos, &kept, is_pair, &progress).unwrap();
    let is_same = |group: &[SimilarNewPhoto]| group[0].content == group[1].content;
    assert_eq!([is_same(&groups[0]), is_same(&groups[1])], [false, true]);
    let mut all = groups.iter().flatten();
    assert!(all.all(|photo| photo.captured_at == time(photo.index) && !photo.is_sharpest));
    // Both files of a shot without anything else are no question.
    assert!(find(&photos[..3], &kept).is_empty());

    // The user decided about these contents before, and removed them from the library.
    let catalog = Catalog::in_memory().unwrap();
    let ids = ["jpeg", "small"].map(|hash| {
        let name = format!("{hash}.jpg");
        library_photo(&catalog, &name, [6, 4], hash).id
    });
    let group = lumenark_catalog::KeptGroup {
        photos: ids.to_vec(),
        earlier: Vec::new(),
    };
    catalog.resolve_similar(&[], &[], &[group]).unwrap();
    let known = catalog.kept_photos().unwrap();
    let both = [
        photo(0, "jpeg", 0..3, false),
        photo(3, "small", 0..20, false),
    ];
    assert_eq!(find(&both, &kept).len(), 1);
    assert!(find(&both, &known).is_empty());

    progress.cancel();
    assert!(group_new_photos(&both, &kept, is_pair, &progress).is_none());
}

#[test]
fn test_the_sharpest_new_photos() {
    // Stripes with soft or hard edges.
    let sharpness = |blur: f32| {
        let photo = image::RgbaImage::from_fn(600, 400, |x, y| {
            let stripe = (x % 24) as f32 + (y % 7) as f32 / 7.0;
            let edge = ((stripe - 12.0).abs() - 6.0) / blur;
            let light = (40.0 + 160.0 * (0.5 + edge).clamp(0.0, 1.0)) as u8;
            image::Rgba([light, light, light, 255])
        });
        Sharpness::new(&photo.into())
    };
    let [sharp, soft] = [1.0, 9.0].map(sharpness);
    let photos = |photos: &[(bool, &Option<Sharpness>)]| {
        let photos = photos.iter().enumerate();
        let photos = photos.map(|(index, (is_raw, sharpness))| NewPhoto {
            index,
            file_hash: index.to_string(),
            hash: hash(0..3),
            is_raw: *is_raw,
            captured_at: None,
            sharpness: (*sharpness).clone(),
        });
        let photos: Vec<_> = photos.collect();
        sharpest(photos.iter())
    };
    let [jpeg, raw] = [false, true];
    let found = photos(&[(jpeg, &soft), (jpeg, &sharp), (jpeg, &soft), (jpeg, &sharp)]);
    assert_eq!(found, [false, true, false, true]);
    assert_eq!(photos(&[(jpeg, &sharp), (jpeg, &sharp)]), [false; 2]);
    // The JPEG file of a RAW photo was sharpened by the camera.
    assert_eq!(photos(&[(raw, &soft), (jpeg, &sharp)]), [false; 2]);
    let found = photos(&[(raw, &soft), (raw, &sharp), (jpeg, &sharp)]);
    assert_eq!(found, [false, true, false]);
    assert_eq!(photos(&[(jpeg, &None), (jpeg, &sharp)]), [false; 2]);
    assert_eq!(
        photos(&[(jpeg, &sharp), (jpeg, &None), (jpeg, &soft)]),
        [true, false, false]
    );
}
