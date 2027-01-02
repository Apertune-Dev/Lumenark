//! Publishing photos to a gallery, and changing it later.
//!
//! The queue is in the catalog, so publishing goes on after a restart. The answer of the Hub to a
//! request can be lost, and creating a photo cannot be repeated there. A second try then leaves
//! an entry without a picture, which the Hub does not show.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use chrono::{DateTime, TimeDelta, Utc};
use lumenark_catalog::{Catalog, PhotoMetadata};
use lumenark_core::{
    ColorSpace, CustomMetadataSelection, ExportMetadata, Gallery, GalleryMetadata, GalleryPhoto,
    GalleryPhotoState, GalleryPictures, GalleryState, ImageFormat, MetadataChoice, MetadataParts,
    ResizeTarget, VisitorRights,
};
use lumenark_hub::{
    HubClient, HubError, MAX_PICTURE_BYTES, NewPhoto, NewShare, PictureFormat, Share, SharePicture,
};
use lumenark_image::{BitDepth, EncodeOptions, OutputColor, Renderer, Shot, format_shutter_speed};
use tokio::runtime::Handle;
use tokio::sync::watch;
use tracing::warn;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::export::{ExportDestination, ExportRun, OverwritePolicy, Picture};
use crate::hub::HubConnection;

/// How often to ask again if the Hub has a problem of its own.
const MAX_HUB_PROBLEMS: u32 = 5;
/// Between tries without a connection. Grows up to the last one.
const RETRY_DELAYS: [u64; 4] = [5, 15, 60, 300];
/// A Hub could ask for any time.
const MAX_BUSY: Duration = Duration::from_secs(15 * 60);
/// Requests of one computer that a new Hub accepts in a minute.
const REQUESTS_PER_MINUTE: usize = 600;

/// Names of metadata that visitors see below a photo.
const TAKEN: &str = "Taken";
const LOCATION: &str = "Location";
const CAMERA: [&str; 6] = [
    "Camera",
    "Lens",
    "Focal length",
    "Aperture",
    "Shutter speed",
    "ISO",
];

/// What publishing does right now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PublishStatus {
    pub gallery: Option<Uuid>,
    pub name: String,
    /// Finished photos, also those that failed, and all photos of this gallery.
    pub done: usize,
    pub total: usize,
    pub waiting: Option<PublishWait>,
    /// Changes when the catalog has something new.
    pub revision: u64,
}

/// Why nothing is sent at the moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishWait {
    pub reason: String,
    pub until: Instant,
}

/// Shared between publishing and the window.
pub struct PublishProgress {
    status: Mutex<PublishStatus>,
    is_cancelled: watch::Sender<bool>,
}

impl Default for PublishProgress {
    fn default() -> Self {
        Self {
            status: Mutex::default(),
            is_cancelled: watch::Sender::new(false),
        }
    }
}

impl PublishProgress {
    pub fn status(&self) -> PublishStatus {
        let status = self.status.lock().unwrap_or_else(PoisonError::into_inner);
        status.clone()
    }

    /// Stop now, also while something is sent. What waits stays in the queue.
    pub fn cancel(&self) {
        self.is_cancelled.send_replace(true);
    }

    pub fn is_cancelled(&self) -> bool {
        *self.is_cancelled.borrow()
    }

    fn change(&self, change: impl FnOnce(&mut PublishStatus)) {
        let mut status = self.status.lock().unwrap_or_else(PoisonError::into_inner);
        change(&mut status);
        status.revision += 1;
    }

    async fn cancelled(&self) {
        let mut receiver = self.is_cancelled.subscribe();
        // The sender lives as long as this, so there is no error.
        let _ = receiver.wait_for(|is_cancelled| *is_cancelled).await;
    }
}

/// How long publishing takes with the usual limit of a Hub.
pub fn publish_estimate(photos: usize) -> Duration {
    let requests = photos * 2 + 3;
    // The first ones are sent at once.
    let minutes = requests.div_ceil(REQUESTS_PER_MINUTE) - 1;
    Duration::from_secs(minutes as u64 * 60)
}

/// Why publishing ended early.
enum Stop {
    Cancelled,
    /// The user or something else changed the gallery.
    Changed,
    /// The user has to do something before it can go on.
    Problem(String),
    Failed(ServiceError),
}

impl<E: Into<ServiceError>> From<E> for Stop {
    fn from(e: E) -> Self {
        Self::Failed(e.into())
    }
}

/// Why a photo has no picture in the gallery. The others are still published.
enum PhotoProblem {
    Photo(String),
    Stop(Stop),
}

impl<E: Into<Stop>> From<E> for PhotoProblem {
    fn from(e: E) -> Self {
        Self::Stop(e.into())
    }
}

impl HubConnection {
    /// Send everything that waits for this Hub. This is slow and must run on a thread for
    /// blocking work. Problems of a gallery are stored there.
    pub fn publish(
        &self,
        catalog: &Catalog,
        renderer: &Renderer,
        runtime: &Handle,
        progress: &PublishProgress,
    ) -> Result<(), ServiceError> {
        while !progress.is_cancelled()
            && let Some(gallery) = catalog.next_gallery(self.server())?
        {
            let mut publisher = Publisher {
                hub: self,
                client: None,
                catalog,
                renderer,
                runtime,
                progress,
            };
            match publisher.publish(&gallery) {
                Ok(()) | Err(Stop::Changed) => {}
                Err(Stop::Cancelled) => break,
                Err(Stop::Problem(problem)) => {
                    warn!(problem, "Publishing a gallery is paused");
                    catalog.pause_gallery(gallery.id, Some(&problem))?;
                }
                Err(Stop::Failed(e)) => {
                    // It would fail again at once.
                    catalog.pause_gallery(gallery.id, Some(&e.to_string()))?;
                    return Err(e);
                }
            }
            progress.change(|status| status.waiting = None);
        }
        Ok(())
    }

    /// Change what visitors may do, and when the link ends.
    pub async fn change_share(
        &self,
        share: Uuid,
        rights: VisitorRights,
        expires_at: DateTime<Utc>,
    ) -> Result<(), HubError> {
        let client = self.client().await?;
        client.change_share(share, rights, expires_at).await
    }

    /// End a link that this computer knows nothing else about.
    pub async fn end_share(&self, share: Uuid) -> Result<(), HubError> {
        self.client().await?.end_share(share).await
    }

    /// End all links of a gallery, also one whose address was lost.
    pub async fn end_gallery(&self, collection: Uuid) -> Result<(), HubError> {
        end_shares(&self.client().await?, collection).await
    }

    pub async fn take_out_of_gallery(&self, photo: Uuid) -> Result<(), HubError> {
        self.client().await?.delete_photo(photo).await
    }

    /// The links of all computers of the user.
    pub async fn shares(&self) -> Result<Vec<Share>, HubError> {
        self.client().await?.shares().await
    }
}

async fn end_shares(client: &HubClient, collection: Uuid) -> Result<(), HubError> {
    for share in client.shares().await? {
        if share.collection == collection {
            client.end_share(share.id).await?;
        }
    }
    Ok(())
}

struct Publisher<'a> {
    hub: &'a HubConnection,
    client: Option<HubClient>,
    catalog: &'a Catalog,
    renderer: &'a Renderer,
    runtime: &'a Handle,
    progress: &'a PublishProgress,
}

impl Publisher<'_> {
    fn publish(&mut self, gallery: &Gallery) -> Result<(), Stop> {
        let id = gallery.id;
        self.progress.change(|status| {
            status.gallery = Some(id);
            status.name.clone_from(&gallery.name);
            (status.done, status.total) = (0, 0);
        });
        let mut done = 0;
        let collection = loop {
            let gallery = self.current(id)?;
            let collection = match gallery.collection {
                Some(collection) => collection,
                None => self.create_collection(&gallery)?,
            };
            let mut photos = self.catalog.gallery_photos(id)?;
            photos.retain(|photo| photo.state == GalleryPhotoState::Waiting);
            self.progress.change(|status| {
                (status.done, status.total) = (done, done + photos.len());
            });
            let Some(photo) = photos.first() else {
                break collection;
            };
            let problem = match self.send_photo(&gallery, collection, photo) {
                Ok(()) => None,
                Err(PhotoProblem::Photo(problem)) => Some(problem),
                Err(PhotoProblem::Stop(stop)) => return Err(stop),
            };
            (self.catalog).finish_gallery_photo(id, photo, problem.as_deref())?;
            done += 1;
        };
        // The link is created last, so that it never shows half a gallery.
        if self.current(id)?.share.is_none() {
            let photos = self.catalog.gallery_photos(id)?;
            if !photos.iter().any(|photo| photo.is_shown) {
                let text = "No photo could be sent, so there is no link";
                return Err(Stop::Problem(text.into()));
            }
            self.create_share(id, collection)?;
        }
        self.catalog.finish_gallery(id)?;
        Ok(())
    }

    /// The gallery as it is now. The user can change it at any time.
    fn current(&self, id: Uuid) -> Result<Gallery, Stop> {
        let gallery = self.catalog.gallery(id)?;
        gallery
            .filter(|gallery| gallery.state == GalleryState::Publishing)
            .ok_or(Stop::Changed)
    }

    fn create_collection(&mut self, gallery: &Gallery) -> Result<Uuid, Stop> {
        let name = &gallery.name;
        let collection = self.ask(async |client| client.create_collection(name).await)?;
        let collection = collection.map_err(problem)?;
        (self.catalog).set_gallery_collection(gallery.id, collection)?;
        Ok(collection)
    }

    fn create_share(&mut self, id: Uuid, collection: Uuid) -> Result<(), Stop> {
        let gallery = self.current(id)?;
        if gallery.expires_at <= Utc::now() {
            let text = "The link would have ended already. Choose another end";
            return Err(Stop::Problem(text.into()));
        }
        let share = NewShare {
            collection,
            rights: gallery.rights,
            expires_at: gallery.expires_at,
            allows_location: gallery.metadata.location,
            fields: visible_fields(gallery.metadata),
        };
        let created = self.ask(async |client| {
            // The Hub does not repeat the link of an earlier try whose answer was lost.
            end_shares(client, collection).await?;
            client.create_share(&share).await
        })?;
        let created = created.map_err(problem)?;
        (self.catalog).set_gallery_link(id, created.id, &created.link)?;
        Ok(())
    }

    fn send_photo(
        &mut self,
        gallery: &Gallery,
        collection: Uuid,
        photo: &GalleryPhoto,
    ) -> Result<(), PhotoProblem> {
        let run = ExportRun {
            watermark: photo.watermark.clone(),
            ..export_run(&gallery.pictures, gallery.metadata)
        };
        let (picture, shot) = run
            .picture(self.catalog, self.renderer, photo.image, &|| {
                !self.progress.is_cancelled()
            })
            .map_err(|e| match e {
                ServiceError::Cancelled => Stop::Cancelled.into(),
                e => PhotoProblem::Photo(e.to_string()),
            })?;
        // Rendering took a while.
        self.current(gallery.id)?;
        let details = details_for_visitors(&picture.known, &shot, gallery.metadata);
        let picture = encoded(picture, gallery.pictures.format)?;
        let mut known = photo.photo;
        loop {
            let is_new = known.is_none();
            let hub_photo = match known {
                Some(hub_photo) => hub_photo,
                None => {
                    let created =
                        self.ask(async |client| client.create_photo(collection, &details).await)?;
                    let created = created.map_err(photo_problem)?;
                    let catalog = self.catalog;
                    catalog.set_gallery_photo_id(gallery.id, photo.image, Some(created))?;
                    created
                }
            };
            match self.ask(async |client| client.put_picture(hub_photo, &picture).await)? {
                Ok(()) => return Ok(()),
                // Somebody deleted it there. It gets a new entry, once.
                Err(HubError::NotFound) if !is_new => {
                    (self.catalog).set_gallery_photo_id(gallery.id, photo.image, None)?;
                    known = None;
                }
                Err(HubError::TooLarge) => return Err(too_large(&picture)),
                Err(e) => return Err(photo_problem(e)),
            }
        }
    }

    /// Ask the Hub until there is an answer. Waits if it is busy or cannot be reached.
    fn ask<T>(
        &mut self,
        request: impl AsyncFn(&HubClient) -> Result<T, HubError>,
    ) -> Result<Result<T, HubError>, Stop> {
        let (mut losses, mut hub_problems) = (0, 0);
        loop {
            let result = self.wait_for(async |client: Option<HubClient>, hub| {
                let client = match client {
                    Some(client) => client,
                    None => hub.client().await?,
                };
                let answer = request(&client).await;
                Ok::<_, HubError>((client, answer))
            })?;
            let result = match result {
                Ok((client, answer)) => {
                    self.client = Some(client);
                    answer
                }
                Err(e) => Err(e),
            };
            let delay = match &result {
                Err(HubError::Busy(delay)) => (*delay).clamp(Duration::from_secs(1), MAX_BUSY),
                Err(HubError::Connection { .. }) => {
                    losses += 1;
                    retry_delay(losses)
                }
                Err(HubError::Hub(_)) if hub_problems < MAX_HUB_PROBLEMS => {
                    hub_problems += 1;
                    retry_delay(hub_problems)
                }
                _ => return Ok(result),
            };
            let reason = match result {
                Err(HubError::Busy(_)) => "The Hub limits the number of requests".to_string(),
                Err(e) => e.to_string(),
                Ok(_) => String::new(),
            };
            self.wait(reason, delay)?;
        }
    }

    fn wait(&mut self, reason: String, delay: Duration) -> Result<(), Stop> {
        let until = Instant::now() + delay;
        let waiting = PublishWait { reason, until };
        self.progress
            .change(|status| status.waiting = Some(waiting));
        self.wait_for(async |_, _| tokio::time::sleep(delay).await)?;
        self.progress.change(|status| status.waiting = None);
        Ok(())
    }

    /// Run something that the user can cancel at any time.
    fn wait_for<T>(
        &self,
        work: impl AsyncFnOnce(Option<HubClient>, &HubConnection) -> T,
    ) -> Result<T, Stop> {
        self.runtime.block_on(async {
            tokio::select! {
                biased;
                () = self.progress.cancelled() => Err(Stop::Cancelled),
                result = work(self.client.clone(), self.hub) => Ok(result),
            }
        })
    }
}

fn retry_delay(tries: u32) -> Duration {
    let index = (tries as usize).clamp(1, RETRY_DELAYS.len()) - 1;
    // Tests would take too long.
    let unit = if cfg!(test) { 1 } else { 1000 };
    Duration::from_millis(RETRY_DELAYS[index] * unit)
}

fn problem(e: HubError) -> Stop {
    Stop::Problem(match e {
        HubError::NotFound => "The gallery does not exist on the Hub any more".into(),
        e => e.to_string(),
    })
}

/// Whether only this photo has a problem, or all of them would.
fn photo_problem(e: HubError) -> PhotoProblem {
    match e {
        HubError::Refused(_) => PhotoProblem::Photo(e.to_string()),
        e => PhotoProblem::Stop(problem(e)),
    }
}

fn too_large(picture: &SharePicture) -> PhotoProblem {
    let megabytes = picture.bytes.len() as f64 / (1024.0 * 1024.0);
    PhotoProblem::Photo(format!(
        "The picture is too large for the Hub ({megabytes:.1} MB). Publish it with a smaller size \
         or a lower quality in a new gallery"
    ))
}

fn encoded(picture: Picture, format: ImageFormat) -> Result<SharePicture, PhotoProblem> {
    let picture = SharePicture {
        format: match format {
            ImageFormat::Webp => PictureFormat::Webp,
            _ => PictureFormat::Jpeg,
        },
        size: picture.size,
        bytes: picture.bytes,
    };
    if picture.bytes.len() > MAX_PICTURE_BYTES {
        return Err(too_large(&picture));
    }
    Ok(picture)
}

/// The same steps as for files. Originals are never sent, because the format is always a
/// picture.
fn export_run(pictures: &GalleryPictures, metadata: GalleryMetadata) -> ExportRun {
    let format = match pictures.format {
        ImageFormat::Webp => ImageFormat::Webp,
        _ => ImageFormat::Jpeg,
    };
    ExportRun {
        // There is no file.
        destination: ExportDestination::Folder,
        folder: Default::default(),
        overwrite_policy: OverwritePolicy::Error,
        options: EncodeOptions {
            color: OutputColor::Standard(ColorSpace::Srgb),
            jpeg_quality: pictures.quality,
            is_lossless: false,
            bit_depth: BitDepth::Eight,
            is_hdr: false,
        },
        format,
        uses_camera_jpeg: pictures.uses_camera_jpeg,
        resize: Some(ResizeTarget::LongEdge(pictures.long_edge)),
        enlarges: false,
        output_sharpening: pictures.sharpening,
        watermark: None,
        metadata: file_metadata(metadata),
    }
}

/// The metadata inside of the pictures, which visitors can download. The parts of files are
/// coarser, so one is left out unless everything in it was chosen.
fn file_metadata(chosen: GalleryMetadata) -> ExportMetadata {
    ExportMetadata {
        choice: MetadataChoice::Custom,
        custom: MetadataParts {
            camera: chosen.camera && chosen.capture_time,
            description: chosen.title && chosen.caption,
            copyright: chosen.copyright,
            location: chosen.location,
            ..MetadataParts::NONE
        },
        custom_fields: CustomMetadataSelection {
            include: false,
            ..CustomMetadataSelection::default()
        },
    }
}

/// The names that the Hub may show. It hides everything else.
fn visible_fields(chosen: GalleryMetadata) -> Vec<String> {
    let camera = CAMERA.iter().filter(|_| chosen.camera);
    let others = [(TAKEN, chosen.capture_time), (LOCATION, chosen.location)];
    let others = others.iter().filter(|(_, is_chosen)| *is_chosen);
    camera
        .chain(others.map(|(name, _)| name))
        .map(ToString::to_string)
        .collect()
}

/// Only what the user chose, because the Hub would store everything.
fn details_for_visitors(known: &PhotoMetadata, shot: &Shot, chosen: GalleryMetadata) -> NewPhoto {
    let description = &known.description;
    let text = |is_chosen: bool, text: &Option<String>| {
        let text = text.as_deref().filter(|_| is_chosen);
        text.unwrap_or_default().trim().to_string()
    };
    let mut metadata = BTreeMap::new();
    let mut capture_time = None;
    if chosen.capture_time
        && !known.capture_time_is_estimated
        && let Some(time) = known.captured_at
    {
        let details = known.capture_time_details.as_ref();
        match details.and_then(|details| details.offset_seconds) {
            // The Hub shows it in UTC.
            Some(offset) => {
                capture_time = Some((time - TimeDelta::seconds(offset.into())).and_utc());
            }
            None => {
                let time = time.format("%Y-%m-%d %H:%M").to_string();
                metadata.insert(TAKEN.to_string(), time);
            }
        }
    }
    if chosen.camera {
        let values = [
            shot.camera.clone(),
            shot.lens.clone(),
            shot.focal_length.map(|value| format!("{value} mm")),
            shot.aperture.map(|value| format!("f/{value}")),
            shot.shutter_speed.map(format_shutter_speed),
            shot.iso.map(|value| format!("{value:.0}")),
        ];
        for (name, value) in CAMERA.into_iter().zip(values) {
            if let Some(value) = value {
                metadata.insert(name.to_string(), value);
            }
        }
    }
    if chosen.location
        && !description.location_is_removed
        && let Some([latitude, longitude]) = description.location
    {
        let location = format!("{latitude:.5}, {longitude:.5}");
        metadata.insert(LOCATION.to_string(), location);
    }
    NewPhoto {
        title: text(chosen.title, &description.title),
        caption: text(chosen.caption, &description.caption),
        capture_time,
        metadata,
    }
}

#[cfg(test)]
mod tests;
