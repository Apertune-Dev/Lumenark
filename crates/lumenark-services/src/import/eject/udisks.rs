//! Ejecting the medium of a drive on Linux, with the D-Bus interface of UDisks.
//!
//! File browsers still show a card that is only unmounted, as long as it is in its reader. They eject it in
//! the same way. `udisksctl` has no command for it.

use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use zbus::connection::Builder;
use zbus::{Connection, Message, OwnedObjectPath, OwnedVariant, Variant};

const SERVICE: &str = "org.freedesktop.UDisks2";
const MANAGER: &str = "/org/freedesktop/UDisks2/Manager";

/// Eject the medium that the device file `device` is on. Returns whether its drive can do that. UDisks
/// refuses it while anything else on the medium is mounted.
pub(super) fn eject_medium(device: &Path, longest: Duration) -> zbus::Result<bool> {
    zbus::block_on(async {
        let system = Builder::system().method_timeout(longest).build().await?;
        eject_with(&system, device).await
    })
}

async fn eject_with(system: &Connection, device: &Path) -> zbus::Result<bool> {
    let device = HashMap::from([("path", Variant::from(device.to_string_lossy().into_owned()))]);
    let body = (device, HashMap::<&str, Variant>::new());
    let blocks = call(system, MANAGER, "Manager", "ResolveDevice", &body).await?;
    let blocks: Vec<OwnedObjectPath> = blocks.body().deserialize()?;
    let Some(block) = blocks.first() else {
        return Ok(false);
    };
    let drive = property(system, block.as_str(), "Block", "Drive").await?;
    let drive = OwnedObjectPath::try_from(drive)?;
    // Encrypted volumes and disk images have no drive.
    if drive.as_str() == "/" {
        return Ok(false);
    }
    let ejectable = property(system, drive.as_str(), "Drive", "Ejectable").await?;
    if !bool::try_from(ejectable)? {
        return Ok(false);
    }
    let options = HashMap::from([("auth.no_user_interaction", Variant::from(true))]);
    // Not `PowerOff`, which would take the whole card reader away.
    call(system, drive.as_str(), "Drive", "Eject", &(options,)).await?;
    Ok(true)
}

async fn property(
    system: &Connection,
    path: &str,
    interface: &str,
    name: &str,
) -> zbus::Result<OwnedVariant> {
    let body = (format!("{SERVICE}.{interface}"), name);
    let properties = Some("org.freedesktop.DBus.Properties");
    let reply = system.call_method(Some(SERVICE), path, properties, "Get", &body);
    reply.await?.body().deserialize()
}

async fn call<B>(
    system: &Connection,
    path: &str,
    interface: &str,
    method: &str,
    body: &B,
) -> zbus::Result<Message>
where
    B: serde::Serialize + zbus::DynamicType,
{
    let interface = format!("{SERVICE}.{interface}");
    let interface = Some(interface.as_str());
    let reply = system.call_method(Some(SERVICE), path, interface, method, body);
    reply.await
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;
    use std::sync::{Arc, Mutex};

    use zbus::fdo;

    use super::*;

    const BLOCK: &str = "/org/freedesktop/UDisks2/block_devices/sdb1";
    const DRIVE: &str = "/org/freedesktop/UDisks2/drives/Reader";

    struct Manager;

    #[zbus::interface(name = "org.freedesktop.UDisks2.Manager")]
    impl Manager {
        fn resolve_device(
            &self,
            device: HashMap<String, OwnedVariant>,
            _options: HashMap<String, OwnedVariant>,
        ) -> Vec<OwnedObjectPath> {
            let path = Variant::from("/dev/sdb1").try_to_owned().unwrap();
            let is_known = device.get("path") == Some(&path);
            let found = is_known.then(|| BLOCK.try_into().unwrap());
            found.into_iter().collect()
        }
    }

    struct Block(&'static str);

    #[zbus::interface(name = "org.freedesktop.UDisks2.Block")]
    impl Block {
        #[zbus(property)]
        fn drive(&self) -> OwnedObjectPath {
            self.0.try_into().unwrap()
        }
    }

    struct Drive {
        ejectable: bool,
        busy: bool,
        calls: Arc<Mutex<Vec<&'static str>>>,
    }

    #[zbus::interface(name = "org.freedesktop.UDisks2.Drive")]
    impl Drive {
        #[zbus(property)]
        fn ejectable(&self) -> bool {
            self.ejectable
        }

        fn eject(&self, options: HashMap<String, OwnedVariant>) -> fdo::Result<()> {
            assert!(options.contains_key("auth.no_user_interaction"));
            self.calls.lock().unwrap().push("Eject");
            match self.busy {
                true => Err(fdo::Error::Failed("Device is mounted".into())),
                false => Ok(()),
            }
        }

        fn power_off(&self, _options: HashMap<String, OwnedVariant>) {
            self.calls.lock().unwrap().push("PowerOff");
        }
    }

    /// Eject `device` with a simulated UDisks, and return what its drive was asked to do.
    fn eject(
        device: &str,
        drive: &'static str,
        ejectable: bool,
        busy: bool,
    ) -> (zbus::Result<bool>, Vec<&'static str>) {
        let calls = Arc::<Mutex<Vec<_>>>::default();
        let reader = Drive {
            ejectable,
            busy,
            calls: calls.clone(),
        };
        let (ours, theirs) = UnixStream::pair().unwrap();
        // Answers until the test ends.
        std::thread::spawn(move || {
            zbus::block_on(async {
                let service = Builder::unix_stream(theirs)
                    .server(zbus::Guid::generate())
                    .p2p()
                    .serve_at(MANAGER, Manager)
                    .serve_at(BLOCK, Block(drive))
                    .serve_at(DRIVE, reader);
                let _service = service.build().await.unwrap();
                std::future::pending::<()>().await;
            });
        });
        let result = zbus::block_on(async {
            let client = Builder::unix_stream(ours).p2p().build().await?;
            eject_with(&client, Path::new(device)).await
        });
        let calls = calls.lock().unwrap().clone();
        (result, calls)
    }

    #[test]
    fn test_the_medium_is_ejected_and_the_reader_stays() {
        let (result, calls) = eject("/dev/sdb1", DRIVE, true, false);
        assert!(result.unwrap());
        assert_eq!(calls, ["Eject"]);
    }

    #[test]
    fn test_drives_that_cannot_eject() {
        // A reader without this function, a volume without a drive, and a device that UDisks does not know.
        let cases = [
            ("/dev/sdb1", DRIVE),
            ("/dev/sdb1", "/"),
            ("/dev/sdc1", DRIVE),
        ];
        for (device, drive) in cases {
            let is_ejectable = drive == "/" || device == "/dev/sdc1";
            let (result, calls) = eject(device, drive, is_ejectable, false);
            assert!(!result.unwrap());
            assert!(calls.is_empty());
        }
    }

    #[test]
    fn test_another_volume_of_the_medium_is_in_use() {
        let (result, calls) = eject("/dev/sdb1", DRIVE, true, true);
        assert!(result.unwrap_err().to_string().contains("mounted"));
        assert_eq!(calls, ["Eject"]);
    }
}
