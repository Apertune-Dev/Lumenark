use super::*;

/// A CA and a certificate for `hub.example.com`, signed by it.
fn ca_and_certificate() -> (rcgen::Certificate, rcgen::Certificate, rcgen::KeyPair) {
    let ca_key = rcgen::KeyPair::generate().unwrap();
    let mut ca_params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    ca_params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
    ca_params
        .key_usages
        .push(rcgen::KeyUsagePurpose::KeyCertSign);
    ca_params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "Test CA");
    let ca = ca_params.self_signed(&ca_key).unwrap();

    let key = rcgen::KeyPair::generate().unwrap();
    let mut params = rcgen::CertificateParams::new(vec!["hub.example.com".to_string()]).unwrap();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "Test Hub");
    params.not_before = rcgen::date_time_ymd(2020, 1, 1);
    params.not_after = rcgen::date_time_ymd(2049, 1, 1);
    let certificate = params.signed_by(&key, &ca, &ca_key).unwrap();
    (ca, certificate, key)
}

/// A self-signed certificate for `hub.example.com`, which no system trusts.
fn self_signed() -> rcgen::Certificate {
    let key = rcgen::KeyPair::generate().unwrap();
    let mut params = rcgen::CertificateParams::new(vec!["hub.example.com".to_string()]).unwrap();
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "Offered Hub");
    params.not_before = rcgen::date_time_ymd(2020, 1, 1);
    params.not_after = rcgen::date_time_ymd(2049, 1, 1);
    params.self_signed(&key).unwrap()
}

fn verifier(roots: rustls::RootCertStore, trusted: Vec<String>) -> HubVerifier {
    let crypto = provider();
    let inner = WebPkiServerVerifier::builder_with_provider(Arc::new(roots), crypto.clone())
        .build()
        .ok();
    HubVerifier {
        inner,
        algorithms: crypto.signature_verification_algorithms,
        trusted,
        offered: Arc::new(Mutex::new(None)),
    }
}

fn verify(
    verifier: &HubVerifier,
    certificate: &rcgen::Certificate,
) -> Result<ServerCertVerified, TlsError> {
    let name = ServerName::try_from("hub.example.com").unwrap();
    verifier.verify_server_cert(certificate.der(), &[], &name, &[], UnixTime::now())
}

#[test]
fn test_fingerprint_is_sha256_in_hex() {
    // The well-known SHA-256 of "abc".
    assert_eq!(
        fingerprint(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn test_info_reads_subject_issuer_validity_and_fingerprint() {
    let (ca, certificate, _) = ca_and_certificate();
    let der = certificate.der().as_ref();
    let info = CertificateInfo::from_der(der).unwrap();
    assert_eq!(info.subject, "Test Hub");
    assert_eq!(info.issuer, "Test CA");
    assert_eq!(info.valid_from, "2020-01-01");
    assert_eq!(info.valid_until, "2049-01-01");
    assert_eq!(info.fingerprint, fingerprint(der));
    assert_eq!(info.fingerprint.len(), 64);
    assert!(CertificateInfo::from_der(b"not a certificate").is_none());
    let _ = ca;
}

#[test]
fn test_certificate_of_the_system_is_accepted() {
    let (ca, certificate, _) = ca_and_certificate();
    let mut roots = rustls::RootCertStore::empty();
    roots.add(ca.der().clone()).unwrap();
    let verifier = verifier(roots, Vec::new());
    assert!(verify(&verifier, &certificate).is_ok());
    // Nothing was offered and rejected.
    assert!(verifier.offered.lock().unwrap().is_none());
}

#[test]
fn test_certificate_with_saved_fingerprint_is_accepted() {
    let certificate = self_signed();
    let trusted = vec![fingerprint(certificate.der().as_ref())];
    let verifier = verifier(rustls::RootCertStore::empty(), trusted);
    assert!(verify(&verifier, &certificate).is_ok());
}

#[test]
fn test_unknown_certificate_is_rejected_and_offered() {
    let certificate = self_signed();
    let verifier = verifier(rustls::RootCertStore::empty(), Vec::new());
    assert!(verify(&verifier, &certificate).is_err());
    let offered = verifier.offered.lock().unwrap().clone().unwrap();
    assert_eq!(offered.subject, "Offered Hub");
    assert_eq!(offered.fingerprint, fingerprint(certificate.der().as_ref()));
}

#[test]
fn test_different_certificate_than_the_saved_one_is_rejected() {
    let saved = self_signed();
    let offered = self_signed();
    let trusted = vec![fingerprint(saved.der().as_ref())];
    let verifier = verifier(rustls::RootCertStore::empty(), trusted);
    assert!(verify(&verifier, &offered).is_err());
    let info = verifier.offered.lock().unwrap().clone().unwrap();
    assert_eq!(info.fingerprint, fingerprint(offered.der().as_ref()));
}

#[test]
fn test_fingerprints_are_filtered_by_server() {
    let trusted = vec![
        TrustedCertificate {
            server: "https://hub.example.com".into(),
            fingerprint: "aa".into(),
        },
        TrustedCertificate {
            server: "https://other.example.com".into(),
            fingerprint: "bb".into(),
        },
    ];
    let config = client_config(
        "https://hub.example.com",
        &trusted,
        Arc::new(Mutex::new(None)),
    );
    assert!(config.is_ok());
    // The verifier only gets the fingerprints of its own server.
    let verifier = HubVerifier {
        inner: None,
        algorithms: provider().signature_verification_algorithms,
        trusted: trusted_fingerprints("https://hub.example.com", &trusted),
        offered: Arc::new(Mutex::new(None)),
    };
    assert_eq!(verifier.trusted, vec!["aa".to_string()]);
}
