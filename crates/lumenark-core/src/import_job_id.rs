//! Identity of an import that can continue after a restart.

use std::fmt;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ImportJobId(pub Uuid);

impl ImportJobId {
    pub fn new() -> Self {
        Self(Uuid::new_v4())
    }
}

impl Default for ImportJobId {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Display for ImportJobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
