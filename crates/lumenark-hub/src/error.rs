//! What can go wrong with a Hub, in words for users.

use std::fmt;
use std::time::Duration;

use crate::CertificateInfo;

/// Why a user-entered Hub address cannot be used. The app maps the stable
/// [`AddressProblem::key`] to a catalog message at its boundary; raw values
/// stay raw and are never matched as English display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressProblem {
    /// Nothing was entered.
    Empty,
    /// The text is not a server address. Carries the raw entered text.
    Invalid(String),
    /// The address contains a user name or password.
    HasCredentials,
    /// The address has a path, query, or fragment. Carries the raw host.
    HasExtra(String),
    /// Plain HTTP to a server that is not on this computer.
    NeedsHttps,
    /// The port is zero.
    InvalidPort,
}

impl AddressProblem {
    /// Stable, language-neutral key for app-boundary display mapping.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Invalid(_) => "invalid",
            Self::HasCredentials => "has-credentials",
            Self::HasExtra(_) => "has-extra",
            Self::NeedsHttps => "needs-https",
            Self::InvalidPort => "invalid-port",
        }
    }

    /// The raw entered server text, only for the `Invalid` case.
    pub fn server(&self) -> Option<&str> {
        match self {
            Self::Invalid(server) => Some(server),
            _ => None,
        }
    }

    /// The raw host, only for the `HasExtra` case.
    pub fn host(&self) -> Option<&str> {
        match self {
            Self::HasExtra(host) => Some(host),
            _ => None,
        }
    }
}

impl fmt::Display for AddressProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "Enter the address of the server"),
            Self::Invalid(server) => write!(f, "“{server}” is not the address of a server"),
            Self::HasCredentials => {
                write!(f, "The address must not contain a user name or password")
            }
            Self::HasExtra(host) => {
                write!(
                    f,
                    "Enter only the server, like {host}, without what comes after it"
                )
            }
            Self::NeedsHttps => write!(
                f,
                "Lumenark only connects with HTTPS, because others in the network \
                 could read the key otherwise. The Hub needs a certificate"
            ),
            Self::InvalidPort => write!(f, "The port must be from 1 to 65535"),
        }
    }
}

/// Why a Hub connection failed. The app maps the stable
/// [`ConnectionProblem::key`] to a catalog message at its boundary; the server
/// origin stays a raw value and is never matched as English display text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionProblem {
    /// The Hub closed a connection that should stay open. Carries the raw
    /// server origin.
    Disconnected { server: String },
    /// This computer does not trust the certificate of the server. Carries the
    /// raw server origin, and the offered certificate if one was seen, so that
    /// the user can look at it before deciding (ADR-069). Boxed, so that the
    /// error stays small.
    Certificate {
        server: String,
        certificate: Option<Box<CertificateInfo>>,
    },
    /// The server did not answer in time. Carries the raw server origin.
    Timeout { server: String },
    /// The server cannot be reached. Carries the raw server origin.
    Unreachable { server: String },
    /// An unstructured diagnostic that is not classified above.
    Raw(String),
}

impl ConnectionProblem {
    /// Stable, language-neutral key for app-boundary display mapping.
    pub fn key(&self) -> &'static str {
        match self {
            Self::Disconnected { .. } => "disconnected",
            Self::Certificate { .. } => "certificate",
            Self::Timeout { .. } => "timeout",
            Self::Unreachable { .. } => "unreachable",
            Self::Raw(_) => "raw",
        }
    }

    /// The raw server origin, except for the `Raw` case.
    pub fn server(&self) -> Option<&str> {
        match self {
            Self::Disconnected { server }
            | Self::Certificate { server, .. }
            | Self::Timeout { server }
            | Self::Unreachable { server } => Some(server),
            Self::Raw(_) => None,
        }
    }

    /// The raw diagnostic text, only for the `Raw` case.
    pub fn raw_text(&self) -> Option<&str> {
        match self {
            Self::Raw(text) => Some(text),
            _ => None,
        }
    }
}

impl fmt::Display for ConnectionProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Disconnected { server } => write!(f, "{server} has ended the connection"),
            Self::Certificate { server, .. } => write!(
                f,
                "This computer does not trust the certificate of {server}. Install the \
                 certificate in the operating system, or check the address"
            ),
            Self::Timeout { server } => write!(f, "{server} did not answer in time"),
            Self::Unreachable { server } => {
                write!(
                    f,
                    "{server} cannot be reached. Check the address and the connection"
                )
            }
            Self::Raw(text) => write!(f, "{text}"),
        }
    }
}

/// Why a Hub cannot be used, or refused something. Never contains a key.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HubError {
    /// What the user entered cannot be used.
    #[error("{0}")]
    Address(AddressProblem),
    /// Nothing was sent, or nobody knows whether it arrived.
    #[error("{problem}")]
    Connection {
        problem: ConnectionProblem,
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
    /// The Hub refused with an unstructured reason.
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
