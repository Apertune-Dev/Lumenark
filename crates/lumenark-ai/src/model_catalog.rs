//! Compiled curated catalog of models approved for explicit download.
//!
//! Each entry has been reviewed for license, commercial-output permission,
//! security, and runtime compatibility. The catalog is compiled into the
//! binary; arbitrary URLs are never accepted. Entries are disabled until
//! their real-model dependencies (graph validation, adapter integration,
//! license review) pass.

use crate::{
    AiCapability, ChannelOrder, ColorEncoding, ColorPrimaries, ModelAdapter, ModelCatalogEntry,
    TensorLayout,
};

/// A catalog entry together with its enablement state.
///
/// An entry is `enabled` only when every real-model dependency has passed:
/// the actual ONNX graph was executed on CPU and wgpu, the adapter was
/// validated, fixed-spatial tiling was implemented where required, and the
/// commercial-output and software-distribution reviews are documented.
#[derive(Debug, Clone)]
pub struct CatalogEntry {
    /// The reviewed model metadata.
    pub entry: ModelCatalogEntry,
    /// Whether this entry may be offered for download in the UI.
    /// Disabled entries are visible but cannot be downloaded.
    pub enabled: bool,
    /// Reason the entry is disabled, shown in the UI. Empty when enabled.
    pub disabled_reason: String,
}

impl CatalogEntry {
    /// Creates an enabled catalog entry.
    pub fn enabled(entry: ModelCatalogEntry) -> Self {
        Self {
            entry,
            enabled: true,
            disabled_reason: String::new(),
        }
    }

    /// Creates a disabled catalog entry with a reason.
    pub fn disabled(entry: ModelCatalogEntry, reason: impl Into<String>) -> Self {
        Self {
            entry,
            enabled: false,
            disabled_reason: reason.into(),
        }
    }
}

/// The compiled curated catalog. Only these entries may be offered for
/// download; arbitrary user-supplied URLs are rejected by the workflow.
///
/// New entries require a full review: license evidence, commercial-output
/// permission, security audit of the source, exact byte length and BLAKE3
/// hash recorded from the actual file, and executable validation of the
/// real ONNX graph on every supported runtime.
pub fn curated_catalog() -> Vec<CatalogEntry> {
    vec![real_plksr_x2_entry()]
}

/// Returns a catalog entry by its stable ID, if present.
pub fn catalog_entry(id: &str) -> Option<CatalogEntry> {
    curated_catalog().into_iter().find(|e| e.entry.id == id)
}

/// RealPLKSR ×2 from Darktable's ONNX repository.
///
/// **Status: disabled.** The real graph still needs local validation on CPU
/// and wgpu, fixed-spatial tiling and provider integration, and its
/// commercial-output review must be completed and documented. The hash and
/// byte length below are placeholders until the actual file is obtained and
/// measured; a user-provided file is required because tool downloads are
/// blocked in the development environment.
fn real_plksr_x2_entry() -> CatalogEntry {
    let entry = ModelCatalogEntry {
        id: "real-plksr-x2".to_string(),
        name: "RealPLKSR ×2".to_string(),
        version: "2024-01".to_string(),
        capability: AiCapability::SuperResolution,
        file_name: "real-plksr-x2.onnx".to_string(),
        // Placeholder URL — the actual reviewed source URL is recorded here
        // after the file is obtained and its origin verified.
        source_url: "https://example.com/placeholder-real-plksr-x2.onnx".to_string(),
        // Placeholder values — replaced with the exact measured values from
        // the actual reviewed file before this entry can be enabled.
        expected_bytes: 1,
        blake3: [0; 32],
        max_redirects: 3,
        license_name: "MIT".to_string(),
        license_url: "https://example.com/placeholder-license".to_string(),
        commercial_output_review: "Pending: commercial-output review not yet completed".to_string(),
        commercial_output_approved: false,
        adapter: ModelAdapter {
            layout: TensorLayout::Nchw,
            channel_order: ChannelOrder::Rgb,
            encoding: ColorEncoding::SrgbEncoded,
            primaries: ColorPrimaries::Srgb,
            input_range: [0.0, 1.0],
            output_range: [0.0, 1.0],
            input_dimensions: None,
            tile_size: Some(128),
            halo: 8,
            expected_scale: 2,
        },
    };
    CatalogEntry::disabled(
        entry,
        "Real-model validation pending: graph execution, tiling, and license review required",
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_entries_have_unique_ids() {
        let catalog = curated_catalog();
        let mut ids: Vec<_> = catalog.iter().map(|e| e.entry.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), catalog.len(), "duplicate catalog IDs");
    }

    #[test]
    fn disabled_entries_have_a_reason() {
        for entry in curated_catalog() {
            if !entry.enabled {
                assert!(
                    !entry.disabled_reason.is_empty(),
                    "disabled entry {} has no reason",
                    entry.entry.id
                );
            }
        }
    }

    #[test]
    fn catalog_entry_lookup_by_id() {
        let entry = catalog_entry("real-plksr-x2");
        assert!(entry.is_some());
        assert!(catalog_entry("nonexistent").is_none());
    }

    #[test]
    fn placeholder_entry_is_disabled() {
        // The RealPLKSR entry must stay disabled until its real-model
        // dependencies pass. This test prevents accidental enablement.
        let entry = catalog_entry("real-plksr-x2").unwrap();
        assert!(!entry.enabled);
        assert!(!entry.entry.commercial_output_approved);
    }
}
