//! Correcting converging lines, by lines that are found or that the user drew.

use std::sync::Arc;

use lumenark_core::{EditGraph, Geometry, Upright};
use lumenark_image::Photo;

use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Finds the angle and perspective for a photo, which can run on another thread.
pub struct UprightSearch {
    photo: Arc<Photo>,
    graph: EditGraph,
    upright: Upright,
}

impl UprightSearch {
    /// The geometry with a new angle and perspective, and the same crop, which can reach
    /// beyond the photo now. This is slow.
    pub fn run(self) -> Result<Geometry, ServiceError> {
        let found = self.photo.find_upright(&self.graph, self.upright);
        found?.ok_or(ServiceError::NoLines)
    }
}

impl ImageSession {
    /// Prepare to straighten the photo by its lines.
    pub fn upright_search(&self, upright: Upright) -> UprightSearch {
        UprightSearch {
            photo: Arc::clone(&self.photo),
            graph: self.graph.clone(),
            upright,
        }
    }
}
