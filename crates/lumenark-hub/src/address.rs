//! Where a Hub is.

use std::net::IpAddr;

use reqwest::Url;

use crate::HubError;

/// Of the Hub itself. Only used on this computer, because others need HTTPS.
const LOCAL_PORT: u16 = 8080;

/// The checked address of a Hub. It uses HTTPS, or is on this computer (ADR-056).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HubAddress {
    /// Without a slash at the end, like `https://hub.example.com:8443`.
    origin: String,
    is_local: bool,
}

impl HubAddress {
    /// Check what a user entered. Without a port, the usual one is used.
    pub fn parse(server: &str, port: Option<u16>) -> Result<Self, HubError> {
        let server = server.trim();
        if server.is_empty() {
            return Err(HubError::Address("Enter the address of the server".into()));
        }
        let invalid = || HubError::Address(format!("“{server}” is not the address of a server"));
        let has_scheme = server.contains("://");
        let text = if has_scheme {
            server.to_string()
        } else {
            format!("https://{server}")
        };
        let mut url = Url::parse(&text).map_err(|_| invalid())?;
        let host = url.host_str().ok_or_else(invalid)?.to_string();
        if !url.username().is_empty() || url.password().is_some() {
            let problem = "The address must not contain a user name or password";
            return Err(HubError::Address(problem.into()));
        }
        if url.path() != "/" || url.query().is_some() || url.fragment().is_some() {
            let problem =
                format!("Enter only the server, like {host}, without what comes after it");
            return Err(HubError::Address(problem));
        }
        let is_local = is_this_computer(&host);
        if !has_scheme && is_local {
            // Otherwise a Hub on this computer would need a certificate.
            url = Url::parse(&format!("http://{server}")).map_err(|_| invalid())?;
        }
        match url.scheme() {
            "https" => {}
            "http" if is_local => {}
            "http" => {
                let problem = "Lumenark only connects with HTTPS, because others in the network \
                               could read the key otherwise. The Hub needs a certificate";
                return Err(HubError::Address(problem.into()));
            }
            _ => return Err(invalid()),
        }
        let port = port.or(url.port());
        let port = port.or((url.scheme() == "http").then_some(LOCAL_PORT));
        if port == Some(0) {
            return Err(HubError::Address("The port must be from 1 to 65535".into()));
        }
        url.set_port(port).map_err(|()| invalid())?;
        Ok(Self {
            origin: url.origin().ascii_serialization(),
            is_local,
        })
    }

    /// Scheme, host, and port, like `https://hub.example.com:8443`. The usual port is left out.
    pub fn origin(&self) -> &str {
        &self.origin
    }

    /// Whether it is on the computer that the app runs on.
    pub fn is_local(&self) -> bool {
        self.is_local
    }
}

/// Take the port out of an address that a user pasted, for example `https://hub:8443`.
pub fn split_port(server: &str) -> Option<(String, u16)> {
    let server = server.trim().trim_end_matches('/');
    let (rest, port) = server.rsplit_once(':')?;
    let host = rest.split_once("://").map_or(rest, |(_, host)| host);
    // An IPv6 address contains colons as well, and only has a port after its brackets.
    let is_complete = !host.is_empty() && (!host.contains(':') || host.ends_with(']'));
    let port = port.parse().ok().filter(|port| *port != 0)?;
    is_complete.then(|| (rest.to_string(), port))
}

fn is_this_computer(host: &str) -> bool {
    let address = host.trim_matches(['[', ']']).parse::<IpAddr>();
    host == "localhost" || address.is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn origin(server: &str, port: Option<u16>) -> String {
        HubAddress::parse(server, port).unwrap().origin
    }

    #[test]
    fn test_addresses() {
        assert_eq!(origin("hub.example.com", None), "https://hub.example.com");
        assert_eq!(
            origin(" https://Hub.Example.com/ ", None),
            "https://hub.example.com"
        );
        assert_eq!(
            origin("hub.example.com", Some(443)),
            "https://hub.example.com"
        );
        let with_port = "https://hub.example.com:8443";
        assert_eq!(origin("hub.example.com", Some(8443)), with_port);
        assert_eq!(origin(with_port, None), with_port);
        assert_eq!(origin("192.168.1.10", None), "https://192.168.1.10");
    }

    #[test]
    fn test_this_computer() {
        for (server, expected) in [
            ("localhost", "http://localhost:8080"),
            ("http://localhost", "http://localhost:8080"),
            ("127.0.0.1", "http://127.0.0.1:8080"),
            ("[::1]", "http://[::1]:8080"),
            ("https://localhost", "https://localhost"),
        ] {
            let address = HubAddress::parse(server, None).unwrap();
            assert_eq!(address.origin(), expected);
            assert!(address.is_local());
        }
        assert_eq!(origin("localhost", Some(9000)), "http://localhost:9000");
        assert_eq!(origin("localhost:9000", None), "http://localhost:9000");
    }

    #[test]
    fn test_unencrypted_addresses_are_refused() {
        for server in [
            "http://192.168.1.10",
            "http://hub.example.com",
            "http://localhost.example.com",
            "http://127.0.0.1.example.com",
        ] {
            let e = HubAddress::parse(server, None).unwrap_err();
            assert!(e.to_string().contains("HTTPS"), "{server}: {e}");
        }
    }

    #[test]
    fn test_other_texts_are_refused() {
        for server in [
            "",
            "  ",
            "two words",
            "ftp://hub.example.com",
            "https://",
            "https://user:pass@hub.example.com",
            "https://hub.example.com/s/token",
            "hub.example.com?a=b",
            "file:///etc/passwd",
        ] {
            assert!(HubAddress::parse(server, None).is_err(), "{server}");
        }
        assert!(HubAddress::parse("hub.example.com", Some(0)).is_err());
    }

    #[test]
    fn test_port_of_a_pasted_address() {
        let split = |server| split_port(server).map(|(server, port)| format!("{server} {port}"));
        assert_eq!(
            split("https://hub.example.com:8443/").as_deref(),
            Some("https://hub.example.com 8443")
        );
        assert_eq!(split("hub:80").as_deref(), Some("hub 80"));
        assert_eq!(split("[::1]:8080").as_deref(), Some("[::1] 8080"));
        for server in [
            "https://hub.example.com",
            "hub",
            "[::1]",
            "::1",
            "hub:",
            ":80",
            "hub:0",
        ] {
            assert_eq!(split(server), None, "{server}");
        }
    }
}
