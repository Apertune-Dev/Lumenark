//! What visitors of galleries say, separate from the user's own ratings, labels, and comments.

use chrono::Utc;
use lumenark_catalog::Catalog;
use lumenark_core::{Contribution, FeedbackKind, Gallery};
use lumenark_hub::HubError;
use uuid::Uuid;

use super::connection::HubConnection;
use crate::error::ServiceError;

/// What the Hub answered about some galleries.
#[derive(Debug, Default)]
pub struct ReceivedFeedback {
    galleries: Vec<OfGallery>,
    /// Over, and the Hub does not know them any more.
    gone: Vec<Uuid>,
    /// Galleries that do not have to be asked about again soon.
    pub asked: Vec<Uuid>,
    /// Why the Hub was not asked about the others.
    pub problem: Option<HubError>,
}

#[derive(Debug)]
struct OfGallery {
    gallery: Gallery,
    feedback: Vec<Contribution>,
    is_complete: bool,
}

impl ReceivedFeedback {
    /// Returns how much is new for the user.
    pub fn store(&self, catalog: &Catalog) -> Result<usize, ServiceError> {
        let mut new = 0;
        for one in &self.galleries {
            let wanted = one.gallery.brings_back;
            let id = one.gallery.id;
            new += catalog.store_feedback(id, wanted, &one.feedback, one.is_complete)?;
        }
        for id in &self.gone {
            catalog.finish_feedback(*id)?;
        }
        Ok(new)
    }
}

impl HubConnection {
    /// Ask for the feedback of these galleries, until there is a problem. There are no events for
    /// it, so this is needed from time to time.
    pub async fn feedback(&self, galleries: Vec<Gallery>) -> ReceivedFeedback {
        let mut received = ReceivedFeedback::default();
        let client = match self.client().await {
            Ok(client) => client,
            Err(e) => {
                received.problem = Some(e);
                return received;
            }
        };
        for gallery in galleries {
            let Some(share) = gallery.share else {
                continue;
            };
            // Before the request, because the end can be during it.
            let is_complete = !gallery.is_open_for_feedback(Utc::now());
            let id = gallery.id;
            match client.feedback(share).await {
                Ok(feedback) => received.galleries.push(OfGallery {
                    gallery,
                    feedback,
                    is_complete,
                }),
                // What is here stays.
                Err(HubError::NotFound) if is_complete => received.gone.push(id),
                Err(HubError::NotFound) => {}
                Err(e) => {
                    received.problem = Some(e);
                    break;
                }
            }
            received.asked.push(id);
        }
        received
    }

    /// Hide something from all visitors, or show it again.
    pub async fn hide_feedback(
        &self,
        kind: FeedbackKind,
        id: Uuid,
        is_hidden: bool,
    ) -> Result<(), HubError> {
        let client = self.client().await?;
        client.hide_feedback(kind, id, is_hidden).await
    }
}
