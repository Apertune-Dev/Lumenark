//! Metadata of photos in files that other applications understand, and the fields of the user.
//!
//! [`xmp`] reads and writes the text without access to files. [`sidecar`] finds, reads, and writes
//! the files next to photos. The catalog always wins (ADR-027). What a new photo says about itself
//! is collected in `crate::import::photo_metadata`. [`custom_metadata`] has the fields and templates
//! that the user defines.

pub(crate) mod custom_metadata;
pub(crate) mod sidecar;
pub(crate) mod xmp;

pub use custom_metadata::{
    CustomMetadataBatchReport, CustomMetadataFailure, CustomMetadataFailureKind,
    apply_custom_metadata_template, create_custom_field, create_custom_template,
    custom_field_definitions, custom_field_values, custom_metadata_projection,
    custom_metadata_templates, delete_custom_field, delete_custom_template,
    fill_custom_field_values, rename_custom_field, rename_custom_template, set_custom_field_values,
};
pub use sidecar::{
    DevelopReimportPreview, DevelopReimportPreviewReport, ReimportReport, SavedSidecars,
    SidecarNaming, SidecarReport, SidecarSettings, preview_develop_reimport, reimport_sidecars,
    reimport_sidecars_confirmed, save_sidecars, write_sidecars,
};
