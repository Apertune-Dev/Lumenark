//! Finds groups of similar photos. The user decides what happens to them.

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};
use std::thread;

use lumenark_catalog::Catalog;
use lumenark_core::{ImageId, ImageRef, PerceptualHash};

use crate::error::ServiceError;
use crate::photo_import::ImportProgress;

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
}

/// Find similar photos among `photos`, in their order. Only photos whose hash was calculated before
/// ([`crate::calculate_perceptual_hashes`]) and files with the same content are found. `None` if it
/// was cancelled.
pub fn find_similar_photos(
    catalog: &Catalog,
    photos: &[ImageRef],
    progress: &ImportProgress,
) -> Result<Option<Vec<SimilarGroup>>, ServiceError> {
    let known = catalog.perceptual_hashes()?;
    let contents = contents(photos);
    let hashes: Vec<Option<PerceptualHash>> = contents
        .iter()
        .map(|content| known.get(&content[0].file_hash).copied().flatten())
        .collect();
    let Some(groups) = group(&hashes, progress) else {
        return Ok(None);
    };
    let groups = groups.into_iter().filter_map(|group| {
        let mut photos: Vec<(&ImageRef, bool)> = group
            .iter()
            .flat_map(|index| {
                let files = &contents[*index];
                files.iter().map(|photo| (*photo, files.len() > 1))
            })
            .collect();
        photos.sort_by_key(|(photo, _)| {
            let pixels = u64::from(photo.width) * u64::from(photo.height);
            (Reverse(photo.format.is_raw()), Reverse(pixels))
        });
        let photos = photos
            .into_iter()
            .map(|(photo, has_same_content)| SimilarPhoto {
                id: photo.id,
                has_same_content,
            });
        let photos: Vec<_> = photos.collect();
        (photos.len() > 1).then_some(SimilarGroup { photos })
    });
    Ok(Some(groups.collect()))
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
/// Otherwise, a series of photos could connect two that have nothing in common.
fn group(hashes: &[Option<PerceptualHash>], progress: &ImportProgress) -> Option<Vec<Vec<usize>>> {
    let orientations: Vec<_> = hashes
        .iter()
        .map(|hash| hash.map(|hash| hash.orientations()))
        .collect();
    let distance = |a: usize, b: usize| hashes[a]?.similar_distance(orientations[b].as_ref()?);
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
