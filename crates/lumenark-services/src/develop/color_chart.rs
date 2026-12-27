//! Makes camera profiles from photos of a color chart, and uses its grey patches (ADR-053).

use std::sync::Arc;

use lumenark_core::{CameraProfile, LensCorrection, WhiteBalance};
use lumenark_image::{ChartArea, ChartProfile, ChartReading, Photo};

use crate::add_ons::LookLibrary;
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// Finds a color chart, which can run on another thread.
pub struct ChartSearch {
    photo: Arc<Photo>,
    lens: LensCorrection,
}

impl ChartSearch {
    /// Where the chart is. This is slow.
    pub fn run(self) -> Result<Option<ChartArea>, ServiceError> {
        Ok(self.photo.find_color_chart(&self.lens)?)
    }
}

/// What to do with the photo of a chart after its profile was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChartUse {
    /// Make the grey patches grey.
    pub white_balance: bool,
    /// Give the grey patches the light that they reflect.
    pub exposure: bool,
}

impl ImageSession {
    /// Prepare to find a color chart in this photo.
    pub fn chart_search(&self) -> ChartSearch {
        ChartSearch {
            photo: Arc::clone(&self.photo),
            lens: self.graph.lens.clone(),
        }
    }

    /// Measure the colors of a chart.
    pub fn read_chart(&self, area: &ChartArea) -> Result<ChartReading, ServiceError> {
        Ok(self.photo.read_color_chart(area, &self.graph.lens)??)
    }

    /// Make a profile for the camera of this photo, without storing it.
    pub fn chart_profile(
        &self,
        reading: &ChartReading,
        name: &str,
    ) -> Result<ChartProfile, ServiceError> {
        let shot = self.shot();
        let maker = shot.camera_maker.as_deref().unwrap_or_default();
        let camera = shot.camera.as_deref().map(|camera| {
            // Only some cameras start with the name of the maker.
            let first = maker.split_whitespace().next().unwrap_or_default();
            let has_maker = camera.to_lowercase().starts_with(&first.to_lowercase());
            if has_maker {
                camera.to_string()
            } else {
                format!("{first} {camera}")
            }
        });
        let profile = self.photo.chart_profile(reading, name, camera.as_deref())?;
        Ok(profile)
    }

    /// Store a profile that was made from a chart, and use it for this photo. It does not become
    /// the default for new photos. Returns its name, which can have a number.
    pub fn use_chart_profile(
        &mut self,
        library: &mut LookLibrary,
        made: &ChartProfile,
        choice: ChartUse,
    ) -> Result<CameraProfile, ServiceError> {
        let profile = library.add_made_profile(&made.file)?;
        self.set_camera_profile(profile.clone());
        let base = &mut self.graph.base;
        let mut has_balance = false;
        if let Some([temperature, tint]) = made.white_balance.filter(|_| choice.white_balance) {
            base.white_balance = WhiteBalance { temperature, tint };
            has_balance = true;
        }
        // The brightness of grey depends on the white balance.
        if let Some(exposure) = made.exposure.filter(|_| choice.exposure && has_balance) {
            base.light.exposure = exposure;
        }
        Ok(profile)
    }
}
