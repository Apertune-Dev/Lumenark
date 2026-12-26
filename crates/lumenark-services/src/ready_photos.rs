//! Photos that are read before the user opens them, so that going through a shoot is fast.

use std::path::{Path, PathBuf};

use crate::open_photo::LoadedPhoto;

/// How much memory the photos may need, apart from the open one.
const MEMORY: u64 = 1 << 30;
/// Every pixel has four numbers with 16 bits.
const BYTES_PER_PIXEL: u64 = 8;

/// A photo that the user could open next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub path: PathBuf,
    /// Width and height.
    pub size: [u32; 2],
}

/// Keeps the open photo and those next to it in memory. Not on the graphics card, whose memory
/// can be small.
#[derive(Default)]
pub struct ReadyPhotos {
    photos: Vec<LoadedPhoto>,
    running: Option<PathBuf>,
    /// Photos that cannot be read are not tried over and over.
    failed: Vec<PathBuf>,
}

impl ReadyPhotos {
    /// A photo that is ready. Check whether it [is current](LoadedPhoto::is_current).
    pub fn get(&self, path: &Path) -> Option<LoadedPhoto> {
        let photo = self.photos.iter().find(|photo| photo.path() == path)?;
        Some(photo.in_memory())
    }

    /// Whether this photo is being read.
    pub fn is_reading(&self, path: &Path) -> bool {
        self.running.as_deref() == Some(path)
    }

    /// Whether any read-ahead photo is being read.
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Keep a photo until others are more likely to be opened.
    pub fn keep(&mut self, photo: &LoadedPhoto) {
        self.photos.retain(|other| other.path() != photo.path());
        self.photos.push(photo.in_memory());
    }

    /// Choose what to read next, and forget what is not needed any more. `open` is the open
    /// photo, and `candidates` starts with the most likely one.
    ///
    /// Call [`finish`](Self::finish) when the returned photo was read. Until then, there is no
    /// other one.
    pub fn next(&mut self, open: &Path, candidates: &[Candidate]) -> Option<PathBuf> {
        let mut free = MEMORY;
        let mut wanted: Vec<&Path> = Vec::new();
        for Candidate { path, size } in candidates {
            let needed = size.iter().map(|side| u64::from(*side)).product::<u64>();
            let needed = needed * BYTES_PER_PIXEL;
            // Virtual copies have the same file.
            let is_new = path != open && !wanted.contains(&path.as_path());
            if is_new && needed <= free {
                free -= needed;
                wanted.push(path);
            }
        }
        let is_wanted = |path: &Path| path == open || wanted.contains(&path);
        self.photos.retain(|photo| is_wanted(photo.path()));
        self.failed.retain(|path| is_wanted(path));
        if self.running.is_some() {
            return None;
        }
        let is_ready = |path: &Path| self.photos.iter().any(|photo| photo.path() == path);
        let next = wanted
            .into_iter()
            .find(|path| !is_ready(path) && !self.failed.iter().any(|failed| failed == path))?;
        self.running = Some(next.to_path_buf());
        self.running.clone()
    }

    /// Keep a photo that was read, or `None` if that failed.
    pub fn finish(&mut self, path: PathBuf, photo: Option<&LoadedPhoto>) {
        self.running = None;
        match photo {
            Some(photo) => self.keep(photo),
            None => self.failed.push(path),
        }
    }

    /// Free the memory.
    pub fn clear(&mut self) {
        self.photos.clear();
        self.failed.clear();
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_image::Renderer;

    use super::*;
    use crate::open_photo::{load_photo, open_loaded, read_photo};

    fn write(path: &Path, light: u8, width: u32) {
        let image = RgbImage::from_pixel(width, 4, Rgb([light; 3]));
        image.save(path).unwrap();
    }

    #[test]
    fn test_reads_the_neighbors_and_forgets_others() {
        let dir = tempfile::tempdir().unwrap();
        let photo = |index: u32| {
            let path = dir.path().join(format!("{index}.png"));
            write(&path, 100, 6);
            Candidate { path, size: [6, 4] }
        };
        let photos: Vec<_> = (0..5).map(photo).collect();
        let around = |index: usize| [photos[index + 1].clone(), photos[index - 1].clone()];
        let mut ready = ReadyPhotos::default();
        let read = |ready: &mut ReadyPhotos, index: usize| {
            let path = ready.next(&photos[index].path, &around(index))?;
            assert!(ready.is_reading(&path));
            // One at a time.
            assert_eq!(ready.next(&photos[index].path, &around(index)), None);
            let photo = read_photo(&path).unwrap();
            ready.finish(path.clone(), Some(&photo));
            Some(path)
        };
        assert_eq!(read(&mut ready, 1).as_ref(), Some(&photos[2].path));
        assert_eq!(read(&mut ready, 1).as_ref(), Some(&photos[0].path));
        assert_eq!(read(&mut ready, 1), None);
        assert!(ready.get(&photos[2].path).is_some());

        // The photo that was open is not read again.
        ready.keep(&read_photo(&photos[1].path).unwrap());
        assert_eq!(read(&mut ready, 2).as_ref(), Some(&photos[3].path));
        assert_eq!(read(&mut ready, 2), None);
        assert!(ready.get(&photos[0].path).is_none());

        // Damaged photos are tried once.
        std::fs::write(&photos[4].path, "damaged").unwrap();
        let next = ready.next(&photos[3].path, &around(3)).unwrap();
        assert!(read_photo(&next).is_err());
        ready.finish(next, None);
        assert_eq!(ready.next(&photos[3].path, &around(3)), None);

        ready.clear();
        assert!(ready.get(&photos[3].path).is_none());
    }

    #[test]
    fn test_large_photos_do_not_fill_the_memory() {
        let candidate = |name: &str, side: u32| Candidate {
            path: name.into(),
            size: [side, side],
        };
        let mut ready = ReadyPhotos::default();
        // 800 MB each.
        let large = ["a", "b"].map(|name| candidate(name, 10_000));
        let open = Path::new("open");
        assert_eq!(ready.next(open, &large), Some("a".into()));
        ready.finish("a".into(), None);
        assert_eq!(ready.next(open, &large), None);
        assert_eq!(ready.next(open, &[candidate("c", 20_000)]), None);
        // The open photo, for example as another virtual copy.
        assert_eq!(ready.next(open, &[candidate("open", 10)]), None);
    }

    #[test]
    fn test_ready_photos_open_like_others_until_the_file_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        write(&path, 100, 6);
        let renderer = Renderer::cpu();
        let mut ready = ReadyPhotos::default();
        ready.keep(&read_photo(&path).unwrap());

        let photo = ready.get(&path).unwrap();
        assert!(photo.is_current());
        let session = open_loaded(None, photo.prepare(&renderer), None).unwrap();
        let other = open_loaded(None, load_photo(&renderer, &path).unwrap(), None).unwrap();
        assert_eq!(session.size(), other.size());
        assert_eq!(session.image_ref().file_hash, other.image_ref().file_hash);

        write(&path, 200, 8);
        assert!(!ready.get(&path).unwrap().is_current());
        std::fs::remove_file(&path).unwrap();
        assert!(!ready.get(&path).unwrap().is_current());
    }
}
