//! Client for a [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub), a server that users
//! run themselves (ADR-056).
//!
//! This crate knows addresses, requests, and errors. What they are used for is in
//! `lumenark-services`, which also keeps the key in the keychain.

mod address;
mod certificate;
mod client;
mod error;
mod feedback;
mod files;
mod gallery;
mod project;

pub use address::{HubAddress, split_port};
pub use certificate::{CertificateInfo, TrustedCertificate};
pub use client::{Computer, Enrolled, HubClient, HubVersion, PairingCode, Recovered};
pub use error::{AddressProblem, ConnectionProblem, HubError};
pub use files::{FileRequests, MAX_FILE_BYTES, MAX_PREVIEW_BYTES, OpenFileRequest};
pub use gallery::{
    CreatedShare, MAX_PICTURE_BYTES, NewPhoto, NewShare, PictureFormat, Share, SharePicture,
};
pub use project::{
    ChangePage, HubEvent, HubEvents, HubMember, HubProject, MAX_CHANGE_BYTES, MAX_CHANGES, MAX_PAGE,
};
