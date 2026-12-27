//! Working with a Lumenark Hub, a server that users run themselves (ADR-056).
//!
//! The requests are in `lumenark-hub`. Nothing here runs unless the user turned the Hub on, which
//! the frontend checks.

mod connection;

pub use connection::{HubCheck, HubConnection, HubSetup, HubStatus, NewConnection, find_own_key};
