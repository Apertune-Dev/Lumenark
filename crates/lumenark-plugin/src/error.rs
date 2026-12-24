//! Error types for lumenark-plugin.

use thiserror::Error;

#[derive(Error, Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    #[error("this is not a plugin for Lumenark")]
    NotAPlugin,

    #[error("the description of the plugin is wrong: {0}")]
    Manifest(String),

    #[error("the plugin needs a newer version of Lumenark")]
    TooNew,

    #[error("the plugin wants access to something that Lumenark does not allow: {0}")]
    Access(String),

    #[error("the plugin is incomplete: {0}")]
    Incomplete(String),

    #[error("the plugin is damaged: {0}")]
    Damaged(String),

    #[error("the plugin took too long")]
    TooSlow,

    #[error("the plugin stopped with an error: {0}")]
    Stopped(String),
}
