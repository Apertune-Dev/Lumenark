//! What can go wrong with a Hub, in words for users.

use std::time::Duration;

/// Why a Hub cannot be used, or refused something. Never contains a key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HubError {
    /// What the user entered cannot be used.
    #[error("{0}")]
    Address(String),
    /// Nothing was sent, or nobody knows whether it arrived.
    #[error("{message}")]
    Connection {
        message: String,
        /// Whether the Hub may have received the request.
        may_have_arrived: bool,
    },
    /// Another server answered.
    #[error("There is no Lumenark Hub at {0}. Check the address and the port")]
    NotAHub(String),
    #[error("This Hub is too new for this version of Lumenark. Update Lumenark (Hub {0})")]
    HubIsNewer(String),
    #[error("This Hub is too old for this version of Lumenark. Update the Hub (Hub {0})")]
    HubIsOlder(String),
    /// The key was revoked, or is of another Hub.
    #[error("The Hub does not accept the key of this computer any more. Connect it again")]
    KeyRefused,
    #[error("This Hub is already set up. Add this computer with a code from a connected one")]
    AlreadySetUp,
    #[error("The code is wrong, was used, or has expired. Ask for a new one")]
    InvalidCode,
    /// Something for the owner of the Hub, or for members with more rights.
    #[error("You do not have the permission to do this. Ask the owner of the Hub")]
    NotAllowed,
    #[error("The Hub does not accept connections without HTTPS")]
    NeedsHttps,
    #[error("The Hub got too many requests. Try again in {} seconds", .0.as_secs())]
    Busy(Duration),
    /// It was deleted there, or belongs to somebody else.
    #[error("The Hub does not have this any more")]
    NotFound,
    /// Only this is a proof that the user cannot use a project any more.
    #[error("You have no access to this project any more")]
    AccessEnded,
    /// Nobody has sent the file yet.
    #[error("The file is not in the Hub yet")]
    NotReady,
    #[error("The Hub does not accept files of this size")]
    TooLarge,
    #[error("The Hub could not do this: {0}")]
    Refused(String),
    /// The Hub has a problem of its own, or its answer cannot be read.
    #[error("The Hub has a problem: {0}")]
    Hub(String),
    /// The keychain or something else on this computer.
    #[error("{0}")]
    Local(String),
}

impl HubError {
    /// Whether the Hub may have done what it was asked for, although there is no answer.
    pub fn is_uncertain(&self) -> bool {
        match self {
            Self::Connection {
                may_have_arrived, ..
            } => *may_have_arrived,
            Self::Hub(_) => true,
            _ => false,
        }
    }
}
