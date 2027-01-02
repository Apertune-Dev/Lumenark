//! The graphics card that computes, chosen in Settings and applied at startup.
//!
//! The window keeps its automatically selected adapter. The saved choice
//! selects only the device that renders photos: the window's own device when
//! the choice is Automatic or names the window's card, and a second device
//! otherwise, whose renders are read back for display.

use lumenark_image::{AdapterIdentity, GraphicsSelection};
use wgpu::{AdapterInfo, DeviceType};

/// One hardware adapter that the Settings page can offer.
#[derive(Debug, Clone)]
pub(crate) struct GraphicsAdapterEntry {
    pub identity: AdapterIdentity,
    pub device_type: DeviceType,
}

impl GraphicsAdapterEntry {
    /// The entry of an adapter, or `None` for a software adapter, which is
    /// never an explicit choice.
    pub fn from_info(info: &AdapterInfo) -> Option<Self> {
        (info.device_type != DeviceType::Cpu).then(|| Self {
            identity: AdapterIdentity::from_info(info),
            device_type: info.device_type,
        })
    }

    /// The label in the Settings list: name, backend, device type, and the
    /// PCI bus ID when the backend supplies one, to tell similar names apart.
    pub fn label(&self, localization: &crate::localization::Localizer) -> String {
        let device_type = match self.device_type {
            DeviceType::DiscreteGpu => {
                localization.text(crate::localization::MessageId::GraphicsDeviceTypeDiscrete)
            }
            DeviceType::IntegratedGpu => {
                localization.text(crate::localization::MessageId::GraphicsDeviceTypeIntegrated)
            }
            _ => localization.text(crate::localization::MessageId::GraphicsDeviceTypeOther),
        };
        let backend = format!("{:?}", self.identity.backend);
        if self.identity.pci_bus_id.is_empty() {
            format!("{} ({backend}, {device_type})", self.identity.name)
        } else {
            format!(
                "{} ({backend}, {device_type}, {})",
                self.identity.name, self.identity.pci_bus_id
            )
        }
    }
}

/// What the startup selection means for the Settings page.
pub(crate) struct GraphicsState {
    /// The hardware adapters that the window's instance enumerated.
    pub inventory: Vec<GraphicsAdapterEntry>,
    /// What the startup selection did with the saved choice.
    pub selection: GraphicsSelection,
    /// The adapter that computes now. None when the CPU renders.
    pub active: Option<AdapterInfo>,
    /// The choice that was tried at startup and fell back. Settings explains
    /// the fallback only while this choice is still the saved one.
    pub failed: Option<AdapterIdentity>,
}

impl GraphicsState {
    /// The identity of the choice that is active now: none when the app
    /// computes like Automatic, the chosen card otherwise.
    pub fn active_choice(&self) -> Option<AdapterIdentity> {
        match &self.selection {
            GraphicsSelection::Automatic | GraphicsSelection::Fallback => None,
            GraphicsSelection::Shared | GraphicsSelection::Split(_) => {
                self.active.as_ref().map(AdapterIdentity::from_info)
            }
        }
    }

    /// Whether the saved choice differs from what computes now, so a restart
    /// is needed to apply it.
    pub fn is_pending(&self, saved: Option<&AdapterIdentity>) -> bool {
        saved.cloned() != self.active_choice()
    }
}
