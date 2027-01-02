//! Choosing the graphics card that computes, independently of the window.
//!
//! The desktop app saves the identity of a chosen card in its settings and
//! applies it at the next start. The window keeps its own automatically
//! selected adapter; only the device that renders photos follows the choice.

use wgpu::{Adapter, AdapterInfo, Backend, DeviceType};

/// The stable identity of a graphics card, as saved in the settings.
///
/// The PCI bus ID identifies a card when the backend supplies one. Without
/// one, the name is the discriminator, so a driver update that changes the
/// name falls back to automatic selection instead of matching the wrong
/// card. Driver name and driver info are deliberately not part of the
/// identity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterIdentity {
    /// The display name, kept for the Settings list.
    pub name: String,
    pub backend: Backend,
    pub vendor: u32,
    pub device: u32,
    /// The PCI bus ID, empty when the backend does not supply one.
    pub pci_bus_id: String,
}

impl AdapterIdentity {
    /// The identity of an adapter.
    pub fn from_info(info: &AdapterInfo) -> Self {
        Self {
            name: info.name.clone(),
            backend: info.backend,
            vendor: info.vendor,
            device: info.device,
            pci_bus_id: info.device_pci_bus_id.clone(),
        }
    }

    /// Whether this identity describes the adapter of `info`.
    pub fn matches(&self, info: &AdapterInfo) -> bool {
        self.backend == info.backend
            && self.vendor == info.vendor
            && self.device == info.device
            && if self.pci_bus_id.is_empty() {
                self.name == info.name
            } else {
                self.pci_bus_id == info.device_pci_bus_id
            }
    }
}

/// Whether two adapters are the same physical card.
pub fn same_card(a: &AdapterInfo, b: &AdapterInfo) -> bool {
    AdapterIdentity::from_info(a).matches(b)
}

/// What the startup selection did with the saved choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphicsSelection {
    /// No saved choice: the renderer shares the window's device.
    Automatic,
    /// The saved choice is the window's own card: share its device.
    Shared,
    /// The saved choice is another card: compute on a second device.
    Split(AdapterIdentity),
    /// The saved choice matched no unique hardware adapter. Compute like
    /// `Automatic` and inform the user; the saved choice is kept.
    Fallback,
}

/// Decide the rendering mode from the saved choice, the window's adapter,
/// and the adapters that a new instance enumerates. Software adapters never
/// match a saved choice.
pub fn select_graphics(
    choice: Option<&AdapterIdentity>,
    window: &AdapterInfo,
    available: &[AdapterInfo],
) -> GraphicsSelection {
    let Some(choice) = choice else {
        return GraphicsSelection::Automatic;
    };
    let mut matches = available
        .iter()
        .filter(|info| info.device_type != DeviceType::Cpu && choice.matches(info));
    let Some(first) = matches.next() else {
        return GraphicsSelection::Fallback;
    };
    if matches.next().is_some() {
        // No unique stable identity: fall back instead of guessing.
        return GraphicsSelection::Fallback;
    }
    if same_card(first, window) {
        GraphicsSelection::Shared
    } else {
        GraphicsSelection::Split(choice.clone())
    }
}

/// The adapters that a new instance enumerates, to choose a compute device.
pub fn enumerate_adapters() -> Vec<Adapter> {
    let instance = wgpu::Instance::default();
    pollster::block_on(instance.enumerate_adapters(wgpu::Backends::all()))
}

/// The stable settings key of a backend.
pub fn backend_key(backend: Backend) -> &'static str {
    backend.to_str()
}

/// The backend of a stable settings key, or `None` if the key is unknown.
pub fn backend_from_key(key: &str) -> Option<Backend> {
    Some(match key {
        "noop" => Backend::Noop,
        "vulkan" => Backend::Vulkan,
        "metal" => Backend::Metal,
        "dx12" => Backend::Dx12,
        "gl" => Backend::Gl,
        "webgpu" => Backend::BrowserWebGpu,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(
        name: &str,
        backend: Backend,
        vendor: u32,
        device: u32,
        bus: &str,
        device_type: DeviceType,
    ) -> AdapterInfo {
        let mut info = AdapterInfo::new(device_type, backend);
        info.name = name.to_string();
        info.vendor = vendor;
        info.device = device;
        info.device_pci_bus_id = bus.to_string();
        info
    }

    fn discrete(name: &str, bus: &str) -> AdapterInfo {
        info(
            name,
            Backend::Vulkan,
            0x10de,
            0x2504,
            bus,
            DeviceType::DiscreteGpu,
        )
    }

    #[test]
    fn identity_matches_the_same_card() {
        let saved = AdapterIdentity::from_info(&discrete("GPU", "0000:01:00.0"));
        assert!(saved.matches(&discrete("GPU", "0000:01:00.0")));
    }

    #[test]
    fn pci_bus_id_tolerates_a_driver_rename() {
        let saved = AdapterIdentity::from_info(&discrete("GPU", "0000:01:00.0"));
        assert!(saved.matches(&discrete("GPU renamed", "0000:01:00.0")));
    }

    #[test]
    fn pci_bus_id_rejects_another_card_with_the_same_name() {
        let saved = AdapterIdentity::from_info(&discrete("GPU", "0000:01:00.0"));
        assert!(!saved.matches(&discrete("GPU", "0000:02:00.0")));
    }

    #[test]
    fn without_a_bus_id_the_name_discriminates() {
        let saved = AdapterIdentity::from_info(&discrete("GPU", ""));
        assert!(saved.matches(&discrete("GPU", "")));
        // The saved name is the discriminator, even if the adapter now
        // reports a bus ID.
        assert!(saved.matches(&discrete("GPU", "0000:01:00.0")));
        // A driver update that changes the name falls back, not guesses.
        assert!(!saved.matches(&discrete("GPU renamed", "")));
    }

    #[test]
    fn backend_vendor_and_device_must_match() {
        let saved = AdapterIdentity::from_info(&discrete("GPU", "0000:01:00.0"));
        let other_backend = info(
            "GPU",
            Backend::Dx12,
            0x10de,
            0x2504,
            "0000:01:00.0",
            DeviceType::DiscreteGpu,
        );
        assert!(!saved.matches(&other_backend));
        let other_vendor = info(
            "GPU",
            Backend::Vulkan,
            0x1002,
            0x2504,
            "0000:01:00.0",
            DeviceType::DiscreteGpu,
        );
        assert!(!saved.matches(&other_vendor));
        let other_device = info(
            "GPU",
            Backend::Vulkan,
            0x10de,
            0x2505,
            "0000:01:00.0",
            DeviceType::DiscreteGpu,
        );
        assert!(!saved.matches(&other_device));
    }

    #[test]
    fn same_card_compares_two_adapters() {
        let a = discrete("GPU", "0000:01:00.0");
        assert!(same_card(&a, &discrete("GPU renamed", "0000:01:00.0")));
        assert!(!same_card(&a, &discrete("GPU", "0000:02:00.0")));
    }

    #[test]
    fn no_choice_is_automatic() {
        let window = discrete("GPU", "0000:01:00.0");
        assert_eq!(
            select_graphics(None, &window, std::slice::from_ref(&window)),
            GraphicsSelection::Automatic
        );
    }

    #[test]
    fn a_unique_match_on_the_window_card_shares_its_device() {
        let window = discrete("GPU", "0000:01:00.0");
        let choice = AdapterIdentity::from_info(&window);
        assert_eq!(
            select_graphics(Some(&choice), &window, std::slice::from_ref(&window)),
            GraphicsSelection::Shared
        );
    }

    #[test]
    fn a_unique_match_on_another_card_splits() {
        let window = discrete("GPU", "0000:01:00.0");
        let other = discrete("GPU", "0000:02:00.0");
        let choice = AdapterIdentity::from_info(&other);
        assert_eq!(
            select_graphics(Some(&choice), &window, &[window.clone(), other]),
            GraphicsSelection::Split(choice.clone())
        );
    }

    #[test]
    fn a_missing_card_falls_back() {
        let window = discrete("GPU", "0000:01:00.0");
        let gone = discrete("GPU", "0000:09:00.0");
        let choice = AdapterIdentity::from_info(&gone);
        assert_eq!(
            select_graphics(Some(&choice), &window, std::slice::from_ref(&window)),
            GraphicsSelection::Fallback
        );
    }

    #[test]
    fn two_matches_fall_back_instead_of_guessing() {
        let window = discrete("GPU", "0000:01:00.0");
        // Two identical cards without a bus ID cannot be told apart.
        let twin_a = discrete("GPU", "");
        let twin_b = discrete("GPU", "");
        let choice = AdapterIdentity::from_info(&twin_a);
        assert_eq!(
            select_graphics(Some(&choice), &window, &[twin_a, twin_b]),
            GraphicsSelection::Fallback
        );
    }

    #[test]
    fn a_software_adapter_never_matches() {
        let window = discrete("GPU", "0000:01:00.0");
        // A software adapter beside the hardware one is skipped, so the
        // hardware adapter still matches uniquely.
        let software = info(
            "GPU",
            Backend::Vulkan,
            0x10de,
            0x2504,
            "0000:01:00.0",
            DeviceType::Cpu,
        );
        let choice = AdapterIdentity::from_info(&window);
        assert_eq!(
            select_graphics(
                Some(&choice),
                &window,
                &[software, discrete("GPU", "0000:01:00.0")]
            ),
            GraphicsSelection::Shared
        );
        // A choice that only a software adapter matches falls back.
        let llvmpipe = info("llvmpipe", Backend::Gl, 0, 0, "", DeviceType::Cpu);
        let software_choice = AdapterIdentity::from_info(&llvmpipe);
        assert_eq!(
            select_graphics(
                Some(&software_choice),
                &window,
                &[llvmpipe, discrete("GPU", "0000:01:00.0")]
            ),
            GraphicsSelection::Fallback
        );
    }

    #[test]
    fn backend_keys_round_trip() {
        for backend in Backend::ALL {
            assert_eq!(backend_from_key(backend_key(backend)), Some(backend));
        }
        assert_eq!(backend_from_key("beos"), None);
    }
}
