//! Certificates of a Hub: the ones that the operating system trusts, and the ones that the user
//! trusts by fingerprint (ADR-069).
//!
//! The client of a Hub is built with a configuration of its own, so that a certificate that the
//! system does not trust can be shown to the user before anything is sent, and can be accepted
//! later by its fingerprint.

use std::fmt;
use std::sync::{Arc, Mutex};

use chrono::DateTime;
use rustls::client::WebPkiServerVerifier;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{DigitallySignedStruct, Error as TlsError, SignatureScheme};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::HubError;

/// What the user should see before trusting the certificate of a Hub (ADR-069).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CertificateInfo {
    /// The common name of the subject, or the whole subject without one.
    pub subject: String,
    /// The common name of the issuer, or the whole issuer without one.
    pub issuer: String,
    /// The first day of the validity, as a date.
    pub valid_from: String,
    /// The last day of the validity, as a date.
    pub valid_until: String,
    /// SHA-256 of the DER certificate, in hexadecimal digits.
    pub fingerprint: String,
}

/// A certificate that the user trusts for one server (ADR-069). Not a secret, so it lives in the
/// settings, next to the address of the server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustedCertificate {
    /// Origin of the server, like `https://hub.example.com:8443`.
    pub server: String,
    /// SHA-256 of the DER certificate, in hexadecimal digits.
    pub fingerprint: String,
}

/// The SHA-256 fingerprint of a DER certificate, in hexadecimal digits.
pub fn fingerprint(der: &[u8]) -> String {
    Sha256::digest(der)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl CertificateInfo {
    /// Read what the user should see from a DER certificate. `None` if it cannot be parsed.
    pub fn from_der(der: &[u8]) -> Option<Self> {
        let (_, certificate) = x509_parser::parse_x509_certificate(der).ok()?;
        let name = |name: &x509_parser::x509::X509Name| {
            let common = name
                .iter_common_name()
                .next()
                .and_then(|common| common.as_str().ok());
            common.map_or_else(|| name.to_string(), str::to_string)
        };
        let day = |time: x509_parser::time::ASN1Time| {
            DateTime::from_timestamp(time.timestamp(), 0)
                .map(|date| date.format("%Y-%m-%d").to_string())
                .unwrap_or_default()
        };
        let validity = certificate.validity();
        Some(Self {
            subject: name(certificate.subject()),
            issuer: name(certificate.issuer()),
            valid_from: day(validity.not_before),
            valid_until: day(validity.not_after),
            fingerprint: fingerprint(der),
        })
    }
}

/// Accepts what the system trusts and what the user saved, and keeps the offered certificate
/// when it rejects one, so that the user can see it.
struct HubVerifier {
    /// What the system trusts. `None` if the system has no certificates at all, so that only
    /// the saved fingerprints count.
    inner: Option<Arc<WebPkiServerVerifier>>,
    /// For the signatures of the handshake. They must be checked even for a saved certificate,
    /// because only they prove that the server holds its key.
    algorithms: rustls::crypto::WebPkiSupportedAlgorithms,
    /// Fingerprints that the user trusts for this server.
    trusted: Vec<String>,
    /// The last certificate that was offered and rejected.
    offered: Arc<Mutex<Option<CertificateInfo>>>,
}

impl fmt::Debug for HubVerifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HubVerifier")
            .field("trusted", &self.trusted)
            .finish_non_exhaustive()
    }
}

impl ServerCertVerifier for HubVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, TlsError> {
        let verified = match &self.inner {
            Some(inner) => {
                inner.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now)
            }
            // The system trusts nothing, so only a saved fingerprint can accept the certificate.
            None => Err(TlsError::InvalidCertificate(
                rustls::CertificateError::UnknownIssuer,
            )),
        };
        match verified {
            Ok(verified) => Ok(verified),
            Err(error) => {
                // The user trusts this exact certificate for this server (ADR-069).
                if self
                    .trusted
                    .iter()
                    .any(|trusted| trusted == &fingerprint(end_entity.as_ref()))
                {
                    return Ok(ServerCertVerified::assertion());
                }
                if let Some(info) = CertificateInfo::from_der(end_entity.as_ref())
                    && let Ok(mut offered) = self.offered.lock()
                {
                    *offered = Some(info);
                }
                Err(error)
            }
        }
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls12_signature(message, certificate, signed, &self.algorithms)
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        certificate: &CertificateDer<'_>,
        signed: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, TlsError> {
        rustls::crypto::verify_tls13_signature(message, certificate, signed, &self.algorithms)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// The fingerprints that the user trusts for one server.
fn trusted_fingerprints(server: &str, trusted: &[TrustedCertificate]) -> Vec<String> {
    trusted
        .iter()
        .filter(|trusted| trusted.server == server)
        .map(|trusted| trusted.fingerprint.clone())
        .collect()
}

/// The provider that reqwest itself uses for its default client. Newer rustls deprecates the
/// ring provider because it has no post-quantum key exchange; reqwest still uses it, so this
/// keeps exactly the algorithms that the default client used before.
#[allow(deprecated)]
pub(crate) fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}

/// A client configuration that trusts the certificates of the system and the saved fingerprints
/// of the user for this server. Reading the certificates of the system can take a moment, so the
/// caller does it off the UI thread.
pub fn client_config(
    server: &str,
    trusted: &[TrustedCertificate],
    offered: Arc<Mutex<Option<CertificateInfo>>>,
) -> Result<rustls::ClientConfig, HubError> {
    let failed = || HubError::Local("This computer cannot make secure connections".into());
    let provider = provider();
    let mut roots = rustls::RootCertStore::empty();
    for certificate in rustls_native_certs::load_native_certs().certs {
        // A damaged certificate in the store of the system must not stop the others.
        let _ = roots.add(certificate);
    }
    let inner = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone())
        .build()
        // Without any certificate of the system, only saved fingerprints count.
        .ok();
    let verifier = HubVerifier {
        inner,
        algorithms: provider.signature_verification_algorithms,
        trusted: trusted_fingerprints(server, trusted),
        offered,
    };
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(rustls::DEFAULT_VERSIONS)
        .map_err(|_| failed())?
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(verifier))
        .with_no_client_auth();
    // Like the default client of reqwest, without HTTP/2.
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(config)
}

#[cfg(test)]
mod tests;
