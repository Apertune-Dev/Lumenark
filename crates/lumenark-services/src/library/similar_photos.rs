//! Finds groups of similar photos. The user decides what happens to them.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;

use chrono::NaiveDateTime;
use lumenark_catalog::{Catalog, KeptContent, KeptPhotos};
use lumenark_core::{ImageId, ImageRef, PerceptualHash};
use lumenark_image::Sharpness;

use crate::error::ServiceError;
use crate::import::photo_import::ImportProgress;

/// How many similar photos are remembered for each photo. Thousands of photos of a time lapse are all
/// similar to each other, and their pairs would need too much memory.
const MAX_PARTNERS: usize = 32;
/// How many members of a group are remembered that are similar to all others.
const MAX_CENTERS: usize = 32;

/// Photos that look similar. At least one of them is similar to all others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimilarGroup {
    /// At least two. RAW photos come first, then those with the most pixels.
    pub photos: Vec<SimilarPhoto>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimilarPhoto {
    /// Virtual copies are not included, because they use the same file.
    pub id: ImageId,
    /// Whether another file of the group has exactly the same content.
    pub has_same_content: bool,
    /// Whether the user kept it next to another photo of the group before.
    pub was_kept: bool,
}

/// What [`find_similar_photos`] found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FoundSimilar {
    pub groups: Vec<SimilarGroup>,
    /// Photos that are in no group, only because the user decided to keep them and similar ones.
    pub kept: usize,
}

/// Find similar photos among `photos`, in their order. Only photos whose hash was calculated before
/// ([`crate::calculate_perceptual_hashes`]) and files with the same content are found. `None` if it
/// was cancelled.
///
/// Photos that the user wants to keep next to each other are not similar, unless `shows_kept`.
pub fn find_similar_photos(
    catalog: &Catalog,
    photos: &[ImageRef],
    shows_kept: bool,
    progress: &ImportProgress,
) -> Result<Option<FoundSimilar>, ServiceError> {
    let known = catalog.perceptual_hashes()?;
    let contents = contents(photos);
    let hashes: Vec<Option<PerceptualHash>> = contents
        .iter()
        .map(|content| known.get(&content[0].file_hash).copied().flatten())
        .collect();
    let decisions = catalog.kept_photos()?;
    let decisions: Vec<&[KeptContent]> = contents
        .iter()
        .map(|content| decisions.of(&content[0].file_hash))
        .collect();
    // Whether all of the identical files stay.
    let keeps_copies = |index: usize| {
        let count = contents[index].len();
        let mut kept = decisions[index].iter();
        count > 1 && kept.any(|kept| kept.files as usize >= count)
    };
    let was_left_out: Vec<_> = contents.iter().map(|_| AtomicBool::new(false)).collect();
    let is_kept = |a: usize, b: usize| {
        let is_kept = !shows_kept && share_decision(decisions[a], decisions[b]);
        if is_kept {
            for index in [a, b] {
                was_left_out[index].store(true, Ordering::Relaxed);
            }
        }
        is_kept
    };
    let Some(groups) = group(&hashes, is_kept, progress) else {
        return Ok(None);
    };

    let mut found = FoundSimilar::default();
    for group in groups {
        if let [index] = group[..] {
            let count = contents[index].len();
            let hides_copies = !shows_kept && keeps_copies(index);
            if count == 1 || hides_copies {
                let is_left_out = hides_copies || was_left_out[index].load(Ordering::Relaxed);
                found.kept += if is_left_out { count } else { 0 };
                continue;
            }
        }
        // How many contents of the group each decision is about.
        let mut shared = HashMap::<i64, usize>::new();
        for kept in group.iter().flat_map(|index| decisions[*index]) {
            *shared.entry(kept.decision).or_default() += 1;
        }
        let mut photos = Vec::new();
        for index in group {
            let files = &contents[index];
            let has_same_content = files.len() > 1;
            let mut kept = decisions[index].iter();
            // One of several identical files can be new.
            let was_kept = if has_same_content {
                keeps_copies(index)
            } else {
                kept.any(|kept| shared[&kept.decision] > 1)
            };
            photos.extend(files.iter().map(|photo| {
                let similar = SimilarPhoto {
                    id: photo.id,
                    has_same_content,
                    was_kept,
                };
                (*photo, similar)
            }));
        }
        photos.sort_by_key(|(photo, _)| {
            let pixels = u64::from(photo.width) * u64::from(photo.height);
            (Reverse(photo.format.is_raw()), Reverse(pixels))
        });
        let photos = photos.into_iter().map(|(_, similar)| similar).collect();
        found.groups.push(SimilarGroup { photos });
    }
    Ok(Some(found))
}

/// A photo that is not in the library yet.
pub(crate) struct NewPhoto {
    /// Position in the list of candidates.
    pub index: usize,
    pub file_hash: String,
    pub hash: Option<PerceptualHash>,
    pub is_raw: bool,
    /// The time in the file.
    pub captured_at: Option<NaiveDateTime>,
    pub sharpness: Option<Sharpness>,
}

/// A photo of a group in [`crate::ScanUpdate::Grouped`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimilarNewPhoto {
    pub index: usize,
    /// The same number for files with exactly the same content.
    pub content: usize,
    /// Whether another file of the group has exactly the same content. An import adds only one of them,
    /// unless the user wants all.
    pub has_same_content: bool,
    /// The time in the file.
    pub captured_at: Option<NaiveDateTime>,
    /// Whether it is one of the sharpest photos of the group, and at least one other photo is clearly
    /// less sharp. This is only a hint: a photo with a sharp background can have a blurred subject.
    /// [`crate::ScanUpdate::Hints`] knows more, and comes later.
    pub is_sharpest: bool,
}

/// Find similar photos among new ones. RAW photos come first in a group, then the order is that of the
/// candidates. `None` if it was cancelled.
///
/// The RAW and JPEG file of the same shot (`is_pair`) are no group of their own, because the user wants
/// to import both as separate photos.
pub(crate) fn group_new_photos(
    photos: &[NewPhoto],
    kept: &KeptPhotos,
    is_pair: impl Fn(usize, usize) -> bool,
    progress: &ImportProgress,
) -> Option<Vec<Vec<SimilarNewPhoto>>> {
    let mut contents = Vec::<Vec<&NewPhoto>>::new();
    let mut positions = HashMap::new();
    for photo in photos {
        let position = *positions.entry(&photo.file_hash).or_insert(contents.len());
        if position == contents.len() {
            contents.push(Vec::new());
        }
        contents[position].push(photo);
    }
    let hashes: Vec<_> = contents.iter().map(|files| files[0].hash).collect();
    let decisions: Vec<_> = contents
        .iter()
        .map(|files| kept.of(&files[0].file_hash))
        .collect();
    let is_kept = |a: usize, b: usize| share_decision(decisions[a], decisions[b]);
    let groups = group(&hashes, is_kept, progress)?.into_iter().map(|group| {
        let mut files: Vec<_> = group
            .into_iter()
            .flat_map(|content| {
                let files = &contents[content];
                (files.iter()).map(move |photo| (*photo, content, files.len() > 1))
            })
            .collect();
        files.sort_by_key(|(photo, ..)| (Reverse(photo.is_raw), photo.index));
        let sharpness = (files.iter()).map(|(photo, ..)| (photo.is_raw, photo.sharpness.as_ref()));
        let are_sharpest = sharpest(&sharpness.collect::<Vec<_>>());
        let photos = (files.into_iter().zip(are_sharpest)).map(
            |((photo, content, has_same_content), is_sharpest)| SimilarNewPhoto {
                index: photo.index,
                content,
                has_same_content,
                captured_at: photo.captured_at,
                is_sharpest,
            },
        );
        photos.collect::<Vec<_>>()
    });
    let groups = groups.filter(|group| match group[..] {
        [_] => false,
        [a, b] => !is_pair(a.index, b.index),
        _ => true,
    });
    Some(groups.collect())
}

/// Find out which photos of a group are the sharpest ones. None if all are about as sharp. Each photo
/// has whether it is a RAW file, and its sharpness if that is known.
///
/// Only photos of the same kind as the first one count, because cameras sharpen their JPEG files.
pub(crate) fn sharpest(photos: &[(bool, Option<&Sharpness>)]) -> Vec<bool> {
    sharpest_by(photos.len(), |a, b| {
        let is_same_kind = photos[a].0 == photos[0].0;
        photos[a]
            .1
            .filter(|_| is_same_kind)?
            .compared_to(photos[b].1?)
    })
    .into_iter()
    .map(|is_sharpest| is_sharpest == Some(true))
    .collect()
}

/// The same for anything that can be compared: whether each one is among the sharpest or clearly less
/// sharp. `None` for those that could not be compared, or if all are about as sharp. `compare` says how much
/// sharper one is than another one.
pub(crate) fn sharpest_by(
    count: usize,
    compare: impl Fn(usize, usize) -> Option<f32>,
) -> Vec<Option<bool>> {
    let mut found = vec![None; count];
    let mut is_compared = vec![false; count];
    // Photos of another size are only compared with each other. Comparing all pairs would take too long for
    // large groups.
    for first in 0..count {
        // One that shows nothing to compare with itself does not help.
        if is_compared[first] || compare(first, first).is_none() {
            continue;
        }
        let differences_to = |other: usize, is_compared: &[bool]| {
            let others = (0..count).filter(|index| !is_compared[*index]);
            let differences = others.filter_map(|index| Some((index, compare(index, other)?)));
            differences.collect::<Vec<_>>()
        };
        let differences = differences_to(first, &is_compared);
        let best = differences.iter().max_by(|a, b| a.1.total_cmp(&b.1));
        let compared = differences_to(best.map_or(first, |best| best.0), &is_compared);
        let is_sharpest = |difference: f32| difference > -Sharpness::CLEAR_DIFFERENCE;
        let has_less_sharp = compared.iter().any(|(_, value)| !is_sharpest(*value));
        for (index, _) in differences {
            is_compared[index] = true;
        }
        for (index, value) in compared {
            is_compared[index] = true;
            found[index] = has_less_sharp.then(|| is_sharpest(value));
        }
    }
    found
}

/// Whether one decision is about both contents. Both lists are sorted.
fn share_decision(a: &[KeptContent], b: &[KeptContent]) -> bool {
    let (mut a, mut b) = (a.iter().peekable(), b.iter().peekable());
    while let (Some(first), Some(second)) = (a.peek(), b.peek()) {
        match first.decision.cmp(&second.decision) {
            std::cmp::Ordering::Less => a.next(),
            std::cmp::Ordering::Greater => b.next(),
            std::cmp::Ordering::Equal => return true,
        };
    }
    false
}

/// The files of each content. Only the first one of several virtual copies counts.
fn contents(photos: &[ImageRef]) -> Vec<Vec<&ImageRef>> {
    let mut contents = Vec::<Vec<&ImageRef>>::new();
    let mut positions = HashMap::new();
    let mut paths = HashMap::<_, [usize; 2]>::new();
    for photo in photos {
        if let Some([content, file]) = paths.get(&photo.path) {
            let known = &mut contents[*content][*file];
            if photo.variant < known.variant {
                *known = photo;
            }
            continue;
        }
        // Nothing is known about the content of a file without a hash.
        let position = match photo.file_hash.as_str() {
            "" => contents.len(),
            hash => *positions.entry(hash).or_insert(contents.len()),
        };
        if position == contents.len() {
            contents.push(Vec::new());
        }
        paths.insert(&photo.path, [position, contents[position].len()]);
        contents[position].push(photo);
    }
    contents
}

/// Put similar hashes into groups, and every other one into a group of its own. Both are in the order of
/// the hashes. `None` if it was cancelled.
///
/// The most similar ones are combined first. A group needs one member that is similar to all others.
/// Otherwise, a series of photos could connect two that have nothing in common. Pairs with `is_kept`
/// are not similar.
fn group(
    hashes: &[Option<PerceptualHash>],
    is_kept: impl Fn(usize, usize) -> bool + Sync,
    progress: &ImportProgress,
) -> Option<Vec<Vec<usize>>> {
    let orientations: Vec<_> = hashes
        .iter()
        .map(|hash| hash.map(|hash| hash.orientations()))
        .collect();
    let distance = |a: usize, b: usize| {
        let distance = hashes[a]?.similar_distance(orientations[b].as_ref()?);
        distance.filter(|_| !is_kept(a, b))
    };
    let mut pairs = similar_pairs(hashes.len(), distance, progress)?;
    pairs.sort_unstable();

    // Groups get a new number whenever they change, so that a failed attempt is not repeated.
    let mut group_of: Vec<usize> = (0..hashes.len()).collect();
    let mut groups: Vec<Group> = (0..hashes.len()).map(Group::new).collect();
    let mut separate = HashSet::new();
    for (_, a, b) in pairs {
        if progress.is_cancelled() {
            return None;
        }
        let [a, b] = [group_of[a], group_of[b]];
        let key = [a.min(b), a.max(b)];
        if a == b || separate.contains(&key) {
            continue;
        }
        let is_similar = |a: usize, b: usize| distance(a, b).is_some();
        let centers = groups[a].common_centers(&groups[b], is_similar);
        if centers.is_empty() {
            separate.insert(key);
            continue;
        }
        let mut members = std::mem::take(&mut groups[a].members);
        members.append(&mut std::mem::take(&mut groups[b].members));
        for member in &members {
            group_of[*member] = groups.len();
        }
        groups.push(Group { members, centers });
    }
    let groups = groups.into_iter().map(|group| group.members);
    let mut groups: Vec<_> = groups.filter(|members| !members.is_empty()).collect();
    groups
        .iter_mut()
        .for_each(|members| members.sort_unstable());
    groups.sort_unstable();
    Some(groups)
}

struct Group {
    members: Vec<usize>,
    /// Members that are similar to all others, up to [`MAX_CENTERS`].
    centers: Vec<usize>,
}

impl Group {
    fn new(member: usize) -> Self {
        Self {
            members: vec![member],
            centers: vec![member],
        }
    }

    /// The centers of both groups together. Only a center of one of them can be one.
    fn common_centers(
        &self,
        other: &Self,
        is_similar: impl Fn(usize, usize) -> bool,
    ) -> Vec<usize> {
        let is_center = |center: &usize, others: &Self| {
            others
                .members
                .iter()
                .all(|member| is_similar(*center, *member))
        };
        let own = self
            .centers
            .iter()
            .filter(|center| is_center(center, other));
        let others = other
            .centers
            .iter()
            .filter(|center| is_center(center, self));
        own.chain(others).take(MAX_CENTERS).copied().collect()
    }
}

/// Compare everything. The nearest partners of each photo that come after it, with their distance.
fn similar_pairs(
    count: usize,
    distance: impl Fn(usize, usize) -> Option<u32> + Sync,
    progress: &ImportProgress,
) -> Option<Vec<(u32, usize, usize)>> {
    progress.done.store(0, Ordering::Relaxed);
    progress.total.store(count, Ordering::Relaxed);
    let pairs = Mutex::new(Vec::new());
    let next = AtomicUsize::new(0);
    let work = || {
        let mut found = Vec::new();
        while !progress.is_cancelled() {
            let a = next.fetch_add(1, Ordering::Relaxed);
            if a >= count {
                break;
            }
            let partners = (a + 1..count).filter_map(|b| Some((distance(a, b)?, a, b)));
            let mut partners: Vec<_> = partners.collect();
            if partners.len() > MAX_PARTNERS {
                partners.select_nth_unstable(MAX_PARTNERS);
                partners.truncate(MAX_PARTNERS);
            }
            found.extend(partners);
            progress.done.fetch_add(1, Ordering::Relaxed);
        }
        pairs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(found);
    };
    thread::scope(|scope| {
        for _ in 0..thread::available_parallelism().map_or(1, usize::from) {
            scope.spawn(work);
        }
    });
    let pairs = pairs.into_inner().unwrap_or_else(PoisonError::into_inner);
    (!progress.is_cancelled()).then_some(pairs)
}

#[cfg(test)]
mod tests;
