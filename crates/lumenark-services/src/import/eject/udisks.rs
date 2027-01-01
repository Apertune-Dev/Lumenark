//! Ejecting the medium of a drive on Linux, with the D-Bus interface of UDisks.
//!
//! File browsers still show a card that is only unmounted, as long as it is in its reader. They eject it in
//! the same way. `udisksctl` has no command for it.

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;

use tracing::{debug, warn};
use zbus::connection::Builder;
use zbus::{Connection, Message, OwnedObjectPath, OwnedVariant, Variant};

use super::no_reaction;

const SERVICE: &str = "org.freedesktop.UDisks2";
const MANAGER: &str = "/org/freedesktop/UDisks2/Manager";
/// The error while another volume of the same medium is mounted.
const BUSY: &str = "org.freedesktop.UDisks2.Error.DeviceBusy";

/// Eject the medium that the device file `device` is on, after its volume was unmounted.
///
/// Fails only if the medium must stay: something else on it is mounted, or its drive does not react within
/// `longest`. Otherwise everything is written, and it can be taken out even if its drive cannot eject it.
pub(super) fn eject_medium(device: &Path, longest: Duration) -> io::Result<()> {
    eject_within(longest, device, Builder::system)
}

fn eject_within(
    longest: Duration,
    device: &Path,
    connect: impl FnOnce() -> Builder<'static> + Send + 'static,
) -> io::Result<()> {
    let (sender, receiver) = mpsc::channel();
    let path = device.to_path_buf();
    // A thread of its own, because connecting has no time limit, and that of `zbus` is for each call.
    std::thread::Builder::new().spawn(move || {
        let result = zbus::block_on(async { eject_with(&connect().build().await?, &path).await });
        // Nobody waits any more after the time limit.
        let _ = sender.send(result);
    })?;
    match receiver.recv_timeout(longest) {
        Ok(Ok(true)) => Ok(()),
        Ok(Ok(false)) => {
            debug!(device = %device.display(), "The drive cannot eject its medium");
            Ok(())
        }
        Ok(Err(zbus::Error::MethodError(name, text, _))) if name.as_str() == BUSY => {
            Err(io::Error::other(text.unwrap_or_else(|| name.to_string())))
        }
        Ok(Err(e)) => {
            warn!(device = %device.display(), error = %e, "Unmounted a card, but could not eject it");
            Ok(())
        }
        Err(_) => Err(no_reaction()),
    }
}

/// Returns whether the drive can eject.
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

    #[derive(Debug, zbus::DBusError)]
    #[zbus(prefix = "org.freedesktop.UDisks2.Error")]
    enum Problem {
        DeviceBusy(String),
        Failed(String),
    }

    /// What a drive does when it is asked to eject.
    #[derive(Clone, Copy)]
    enum Reaction {
        Ejects,
        Busy,
        Fails,
        Hangs,
    }

    struct Drive {
        ejectable: bool,
        reaction: Reaction,
        calls: Arc<Mutex<Vec<&'static str>>>,
    }

    #[zbus::interface(name = "org.freedesktop.UDisks2.Drive")]
    impl Drive {
        #[zbus(property)]
        fn ejectable(&self) -> bool {
            self.ejectable
        }

        async fn eject(&self, options: HashMap<String, OwnedVariant>) -> Result<(), Problem> {
            assert!(options.contains_key("auth.no_user_interaction"));
            self.calls.lock().unwrap().push("Eject");
            match self.reaction {
                Reaction::Ejects => Ok(()),
                Reaction::Busy => Err(Problem::DeviceBusy("/dev/sdb2 is mounted".into())),
                Reaction::Fails => Err(Problem::Failed("No such command".into())),
                Reaction::Hangs => std::future::pending().await,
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
        reaction: Reaction,
    ) -> (io::Result<()>, Vec<&'static str>) {
        let calls = Arc::<Mutex<Vec<_>>>::default();
        let reader = Drive {
            ejectable,
            reaction,
            calls: calls.clone(),
        };
        let (ours, theirs) = UnixStream::pair().unwrap();
        // Answers until the tests end.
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
        let longest = match reaction {
            Reaction::Hangs => Duration::from_secs(1),
            _ => Duration::from_secs(60),
        };
        let connect = move || Builder::unix_stream(ours).p2p();
        let result = eject_within(longest, Path::new(device), connect);
        let calls = calls.lock().unwrap().clone();
        (result, calls)
    }

    #[test]
    fn test_the_medium_is_ejected_and_the_reader_stays() {
        let (result, calls) = eject("/dev/sdb1", DRIVE, true, Reaction::Ejects);
        result.unwrap();
        assert_eq!(calls, ["Eject"]);
    }

    #[test]
    fn test_drives_that_cannot_eject() {
        // A reader without this function, a volume without a drive, and a device that UDisks does not know.
        let cases = [
            ("/dev/sdb1", DRIVE, false),
            ("/dev/sdb1", "/", true),
            ("/dev/sdc1", DRIVE, true),
        ];
        for (device, drive, ejectable) in cases {
            let (result, calls) = eject(device, drive, ejectable, Reaction::Ejects);
            result.unwrap();
            assert!(calls.is_empty());
        }
        // Everything is written already, so the card can be taken out.
        let (result, calls) = eject("/dev/sdb1", DRIVE, true, Reaction::Fails);
        result.unwrap();
        assert_eq!(calls, ["Eject"]);
    }

    #[test]
    fn test_another_volume_of_the_medium_is_in_use() {
        let (result, calls) = eject("/dev/sdb1", DRIVE, true, Reaction::Busy);
        assert_eq!(result.unwrap_err().to_string(), "/dev/sdb2 is mounted");
        assert_eq!(calls, ["Eject"]);
    }

    #[test]
    fn test_ejecting_has_a_time_limit() {
        let (result, _) = eject("/dev/sdb1", DRIVE, true, Reaction::Hangs);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);

        // A bus that takes connections, but says nothing.
        let (ours, _silent) = UnixStream::pair().unwrap();
        let connect = move || Builder::unix_stream(ours).p2p();
        let short = Duration::from_millis(50);
        let result = eject_within(short, Path::new("/dev/sdb1"), connect);
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
