//! Showing and exporting the JPEG of a RAW and JPEG pair, which has no edits of its own (ADR-028).

use lumenark_core::{EditGraph, ImageRef};
use lumenark_image::{Photo, Renderer, decode_image};

use crate::develop::history::History;
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Read the JPEG that belongs to a RAW photo. This is slow.
///
/// The result has the ID and the information of the RAW photo, but the pixels of the JPEG without
/// any edits. It must not be saved.
pub fn open_camera_jpeg(renderer: &Renderer, raw: &ImageRef) -> Result<ImageSession, ServiceError> {
    let path = raw.companion.as_ref().ok_or(ServiceError::NoCameraJpeg)?;
    if !path.exists() {
        return Err(ServiceError::FileMissing(path.clone()));
    }
    let file = decode_image(path)?;
    let photo = Photo::new(file.image, file.look).with_gain_map(file.gain_map);
    let graph = EditGraph::new(raw.id);
    let history = History::fresh(&graph);
    let photo = renderer.upload(photo);
    Ok(ImageSession::new(
        raw.clone(),
        graph,
        photo,
        file.metadata,
        None,
        history,
    ))
}
